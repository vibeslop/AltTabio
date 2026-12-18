mod canvas;
mod edges;
pub(crate) use edges::Edges;
const PANEL_RADIUS: f32 = 16.0;
const PREVIEW_RADIUS: f32 = 8.0;
mod icons;

#[cfg(test)]
mod first_frame_tests;

use crate::task_icon::TaskIcons;
use alttabio::close_button::CloseButtonVisualState;
use alttabio::failure_run::FailureRun;
use alttabio::overlay_layout::{ListStyle, layout_dpi};
use alttabio::settings::Settings;
use alttabio::switcher::Switcher;
use alttabio::theme::{ResolvedTheme, Rgb8};
use canvas::Canvas;
pub(crate) use canvas::draw_search_glyph;
use icons::{IconBitmaps, IconPassFailure};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{D2D_SIZE_U, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_IMMEDIATELY, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING,
    DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory,
    IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Gdi::{COLOR_BACKGROUND, GetSysColor};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows::core::{Result, w};

pub struct Renderer {
    d2d_factory: ID2D1Factory,
    write_factory: IDWriteFactory,
    roomy_text: TextFormats,
    compact_text: TextFormats,
    theme: ResolvedTheme,
    resources: Option<RenderResources>,
    utf16: Vec<u16>,
    icons: IconBitmaps,
    icon_draw_failures: FailureRun,
}

struct TextFormats {
    title: IDWriteTextFormat,
    selected_title: IDWriteTextFormat,
    search: IDWriteTextFormat,
    hint: IDWriteTextFormat,
    detail: IDWriteTextFormat,
    number: IDWriteTextFormat,
    number_offset: f32,
}

struct RenderResources {
    target: ID2D1HwndRenderTarget,
    metrics: RenderTargetMetrics,
    background: ID2D1SolidColorBrush,
    window_border_brush: ID2D1SolidColorBrush,
    preview_background_brush: ID2D1SolidColorBrush,
    preview_border_brush: ID2D1SolidColorBrush,
    selected_brush: ID2D1SolidColorBrush,
    close_hover_brush: ID2D1SolidColorBrush,
    close_pressed_brush: ID2D1SolidColorBrush,
    primary_brush: ID2D1SolidColorBrush,
    secondary_brush: ID2D1SolidColorBrush,
    selected_title_brush: ID2D1SolidColorBrush,
    selected_detail_brush: ID2D1SolidColorBrush,
    selected_shortcut_brush: ID2D1SolidColorBrush,
    shortcut_brush: ID2D1SolidColorBrush,
    scroll_brush: ID2D1SolidColorBrush,
    accent_brush: ID2D1SolidColorBrush,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RenderTargetMetrics {
    pixel_width: u32,
    pixel_height: u32,
    dpi: u16,
}

impl RenderTargetMetrics {
    fn for_window(hwnd: HWND, pixel_width: u32, pixel_height: u32) -> Self {
        let window_dpi = unsafe {
            // SAFETY: hwnd is the live overlay window and the call returns a scalar DPI value.
            GetDpiForWindow(hwnd)
        };
        Self {
            pixel_width,
            pixel_height,
            dpi: layout_dpi(window_dpi),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RenderTargetUpdate {
    Unchanged,
    Resize,
    Recreate,
}

const fn render_target_update(
    current: RenderTargetMetrics,
    next: RenderTargetMetrics,
) -> RenderTargetUpdate {
    if current.dpi != next.dpi {
        RenderTargetUpdate::Recreate
    } else if current.pixel_width != next.pixel_width || current.pixel_height != next.pixel_height {
        RenderTargetUpdate::Resize
    } else {
        RenderTargetUpdate::Unchanged
    }
}

#[derive(Clone, Copy)]
struct PreviewFrame {
    rect: RECT,
    scale: f32,
}

#[derive(Clone, Copy)]
pub struct RenderOptions {
    visible_borders: bool,
    show_app_names: bool,
    style: ListStyle,
    large_icons: bool,
}

impl From<&Settings> for RenderOptions {
    fn from(settings: &Settings) -> Self {
        Self {
            visible_borders: settings.appearance.visible_borders,
            show_app_names: settings.appearance.show_app_names,
            style: settings.list_style(),
            large_icons: settings.appearance.large_icons,
        }
    }
}

impl Renderer {
    pub fn new(theme: ResolvedTheme) -> Result<Self> {
        let d2d_factory = unsafe {
            // SAFETY: the requested COM interface type matches D2D1CreateFactory and the returned
            // windows-rs interface owns its reference count.
            D2D1CreateFactory::<ID2D1Factory>(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
        }?;
        let write_factory = unsafe {
            // SAFETY: the requested COM interface type matches DWriteCreateFactory and the returned
            // windows-rs interface owns its reference count.
            DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED)
        }?;
        let roomy_text = create_text_formats(&write_factory, 15.0, 13.0, 12.0)?;
        let compact_text = create_text_formats(&write_factory, 15.0, 12.0, 12.0)?;

        Ok(Self {
            d2d_factory,
            write_factory,
            roomy_text,
            compact_text,
            theme,
            resources: None,
            utf16: Vec::new(),
            icons: IconBitmaps::new()?,
            icon_draw_failures: FailureRun::default(),
        })
    }

    pub fn set_theme(&mut self, theme: ResolvedTheme) {
        if self.theme != theme {
            self.theme = theme;
            self.resources = None;
        }
    }

    pub fn resize(&mut self, hwnd: HWND, width: u32, height: u32) -> Result<()> {
        let next = RenderTargetMetrics::for_window(hwnd, width, height);
        let update = self
            .resources
            .as_ref()
            .map(|resources| render_target_update(resources.metrics, next));
        match update {
            Some(RenderTargetUpdate::Recreate) => self.resources = None,
            Some(RenderTargetUpdate::Resize) => {
                let resize_result = if let Some(resources) = &mut self.resources {
                    let result = unsafe {
                        // SAFETY: the render target is valid and the size contains no borrowed
                        // pointers.
                        resources.target.Resize(&D2D_SIZE_U { width, height })
                    };
                    if result.is_ok() {
                        resources.metrics = next;
                    }
                    result
                } else {
                    Ok(())
                };
                if resize_result.is_err() {
                    self.resources = None;
                }
                resize_result?;
            }
            Some(RenderTargetUpdate::Unchanged) | None => {}
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        hwnd: HWND,
        switcher: &Switcher,
        task_icons: &TaskIcons,
        preview_frame: Option<RECT>,
        options: RenderOptions,
        close_button_state: Option<CloseButtonVisualState>,
    ) -> Result<()> {
        self.prepare(hwnd)?;
        self.icons.for_snapshot(task_icons);
        let Some(resources) = &self.resources else {
            return Ok(());
        };

        let text = if options.style.compact {
            &self.compact_text
        } else {
            &self.roomy_text
        };
        let metrics = resources.metrics;
        let client = (
            i32::try_from(metrics.pixel_width).unwrap_or(i32::MAX),
            i32::try_from(metrics.pixel_height).unwrap_or(i32::MAX),
        );
        let layout = options
            .style
            .resolve(u32::from(metrics.dpi), client)
            .for_tasks(switcher.task_count(), client.1);
        let dpi = f32::from(layout.dpi);
        // SAFETY: the live target belongs to this UI thread and drawing has not begun.
        unsafe { resources.target.SetDpi(dpi, dpi) };
        let scale = layout.scale();
        let canvas = Canvas {
            write_factory: &self.write_factory,
            resources,
            text,
            layout,
            options,
            scale,
            close_button_state,
        };
        let draw_result = canvas.draw_switcher(
            switcher,
            preview_frame.map(|rect| PreviewFrame { rect, scale }),
            &mut self.utf16,
            &mut self.icons,
        );
        match draw_result {
            Ok(failure) => {
                self.record_icon_pass(failure);
                Ok(())
            }
            Err(error) => {
                self.resources = None;
                Err(error)
            }
        }
    }

    /// Initialize the drawing device while the overlay is hidden, before accepting input.
    pub fn prepare(&mut self, hwnd: HWND) -> Result<()> {
        if self.resources.is_none() {
            self.icons.clear();
            self.resources = Some(self.create_resources(hwnd)?);
        }
        Ok(())
    }

    fn record_icon_pass(&mut self, failure: Option<IconPassFailure>) {
        match failure {
            None => {
                self.icon_draw_failures.succeed();
            }
            Some(failure) => {
                if self.icon_draw_failures.fail() {
                    eprintln!("{failure}");
                }
            }
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "Windows DPI values are small integers represented exactly as f32"
    )]
    fn create_resources(&self, hwnd: HWND) -> Result<RenderResources> {
        let mut client = RECT::default();
        unsafe {
            // SAFETY: `client` is writable for the call and `hwnd` is the live overlay window.
            GetClientRect(hwnd, &raw mut client)?;
        }
        let width = u32::try_from(client.right.saturating_sub(client.left)).unwrap_or_default();
        let height = u32::try_from(client.bottom.saturating_sub(client.top)).unwrap_or_default();
        let window_dpi = unsafe {
            // SAFETY: `hwnd` is a live top-level window owned by this UI thread.
            GetDpiForWindow(hwnd)
        };
        let metrics = RenderTargetMetrics {
            pixel_width: width,
            pixel_height: height,
            dpi: layout_dpi(window_dpi),
        };
        let dpi = f32::from(metrics.dpi);
        let render_properties = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: windows::Win32::Graphics::Direct2D::Common::D2D1_PIXEL_FORMAT {
                format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode:
                    windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: dpi,
            dpiY: dpi,
            ..D2D1_RENDER_TARGET_PROPERTIES::default()
        };
        let hwnd_properties = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U { width, height },
            presentOptions: D2D1_PRESENT_OPTIONS_IMMEDIATELY,
        };
        let target = unsafe {
            // SAFETY: both property pointers remain valid for the call and `hwnd` remains owned by
            // the UI thread for the target lifetime.
            self.d2d_factory
                .CreateHwndRenderTarget(&raw const render_properties, &raw const hwnd_properties)
        }?;
        let palette = self.theme.palette();

        Ok(RenderResources {
            metrics,
            background: create_brush(&target, color_from_rgb8(palette.background))?,
            window_border_brush: create_brush(&target, color_from_rgb8(palette.window_border))?,
            preview_background_brush: create_brush(&target, windows_desktop_color())?,
            preview_border_brush: create_brush(&target, color_from_rgb8(palette.preview_border))?,
            selected_brush: create_brush(&target, color_from_rgb8(palette.selected))?,
            close_hover_brush: create_brush(&target, color_from_rgb8(palette.close_hover))?,
            close_pressed_brush: create_brush(&target, color_from_rgb8(palette.close_pressed))?,
            primary_brush: create_brush(&target, color_from_rgb8(palette.primary))?,
            secondary_brush: create_brush(&target, color_from_rgb8(palette.secondary))?,
            selected_title_brush: create_brush(&target, color_from_rgb8(palette.selected_title))?,
            selected_detail_brush: create_brush(&target, color_from_rgb8(palette.selected_detail))?,
            selected_shortcut_brush: create_brush(
                &target,
                color_from_rgb8(palette.selected_shortcut),
            )?,
            shortcut_brush: create_brush(&target, color_from_rgb8(palette.shortcut))?,
            scroll_brush: create_brush(&target, color_from_rgb8(palette.scroll))?,
            accent_brush: create_brush(&target, color_from_rgb8(palette.accent))?,
            target,
        })
    }
}

fn create_text_formats(
    factory: &IDWriteFactory,
    title_size: f32,
    detail_size: f32,
    number_size: f32,
) -> Result<TextFormats> {
    let number = create_text_format(
        factory,
        number_size,
        DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_FONT_WEIGHT_SEMI_BOLD,
    )?;
    let digits = "123456789".encode_utf16().collect::<Vec<_>>();
    // SAFETY: the format and UTF-16 run live through this measurement. One ink center for all
    // nine shortcuts keeps their baselines consistent, independent of the font's descenders.
    let ink = unsafe {
        factory
            .CreateTextLayout(&digits, &number, 160.0, 20.0)?
            .GetOverhangMetrics()?
    };
    let number_offset = (ink.top - ink.bottom) * 0.5;
    Ok(TextFormats {
        title: create_text_format(
            factory,
            title_size,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_FONT_WEIGHT_NORMAL,
        )?,
        selected_title: create_text_format(
            factory,
            title_size,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
        )?,
        search: create_text_format(
            factory,
            16.0,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_FONT_WEIGHT_NORMAL,
        )?,
        hint: create_text_format(
            factory,
            13.0,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_FONT_WEIGHT_NORMAL,
        )?,
        detail: create_text_format(
            factory,
            detail_size,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_FONT_WEIGHT_NORMAL,
        )?,
        number,
        number_offset,
    })
}

fn create_text_format(
    factory: &IDWriteFactory,
    size: f32,
    alignment: DWRITE_TEXT_ALIGNMENT,
    weight: DWRITE_FONT_WEIGHT,
) -> Result<IDWriteTextFormat> {
    let format = unsafe {
        // SAFETY: both string arguments are static null-terminated UTF-16 strings and the returned
        // windows-rs interface owns its reference count.
        factory.CreateTextFormat(
            w!("Segoe UI Variable Text"),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!("en-us"),
        )
    }?;
    unsafe {
        // SAFETY: the format is a valid DirectWrite interface created on this thread.
        format.SetTextAlignment(alignment)?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        let sign = factory.CreateEllipsisTrimmingSign(&format)?;
        let trimming = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            ..Default::default()
        };
        format.SetTrimming(&raw const trimming, &sign)?;
    }
    Ok(format)
}

fn create_brush(
    target: &ID2D1HwndRenderTarget,
    color: D2D1_COLOR_F,
) -> Result<ID2D1SolidColorBrush> {
    unsafe {
        // SAFETY: `color` remains valid for the call and the render target owns the created brush.
        target.CreateSolidColorBrush(&raw const color, None)
    }
}

const fn color(red: f32, green: f32, blue: f32, alpha: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: red,
        g: green,
        b: blue,
        a: alpha,
    }
}

fn color_from_rgb8(value: Rgb8) -> D2D1_COLOR_F {
    color(
        f32::from(value.red) / 255.0,
        f32::from(value.green) / 255.0,
        f32::from(value.blue) / 255.0,
        1.0,
    )
}

fn windows_desktop_color() -> D2D1_COLOR_F {
    let colorref = unsafe {
        // SAFETY: GetSysColor reads the process-independent Windows desktop color and has no
        // pointer or lifetime preconditions.
        GetSysColor(COLOR_BACKGROUND)
    };
    color_from_colorref(colorref)
}

fn color_from_colorref(colorref: u32) -> D2D1_COLOR_F {
    color(
        f32::from(u8::try_from(colorref & 0xFF).unwrap_or_default()) / 255.0,
        f32::from(u8::try_from((colorref >> 8) & 0xFF).unwrap_or_default()) / 255.0,
        f32::from(u8::try_from((colorref >> 16) & 0xFF).unwrap_or_default()) / 255.0,
        1.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_reconnect_recreates_target_when_dpi_changes_with_the_bounds() {
        let before = RenderTargetMetrics {
            pixel_width: 2_400,
            pixel_height: 1_350,
            dpi: 168,
        };
        let after = RenderTargetMetrics {
            pixel_width: 2_048,
            pixel_height: 1_152,
            dpi: 144,
        };

        assert_eq!(
            render_target_update(before, after),
            RenderTargetUpdate::Recreate
        );
    }

    #[test]
    fn orientation_change_resizes_target_when_dpi_is_unchanged() {
        let landscape = RenderTargetMetrics {
            pixel_width: 1_200,
            pixel_height: 675,
            dpi: 144,
        };
        let portrait = RenderTargetMetrics {
            pixel_width: 675,
            pixel_height: 1_200,
            dpi: 144,
        };

        assert_eq!(
            render_target_update(landscape, portrait),
            RenderTargetUpdate::Resize
        );
        assert_eq!(
            render_target_update(portrait, portrait),
            RenderTargetUpdate::Unchanged
        );
    }

    #[test]
    fn windows_desktop_color_preserves_colorref_channel_order() {
        let background = color_from_colorref(0x00_2F_2C_2D);

        assert_close(background.r, 45.0 / 255.0);
        assert_close(background.g, 44.0 / 255.0);
        assert_close(background.b, 47.0 / 255.0);
        assert_close(background.a, 1.0);
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < f32::EPSILON);
    }
}
