use crate::layered_surface::Surface;
use alttabio::overlay_layout::layout_scale;
use alttabio::theme::ResolvedTheme;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetWindowRect, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{Result, w};

/// Windows destroys both click-through popups with the switcher. DWM composites the live
/// thumbnail above Direct2D, so its curved edge needs a separate layer. Cache the larger
/// shadow independently so switching previews never repaints it.
#[derive(Default)]
pub(crate) struct Edges {
    shadow: Layer,
    preview: Layer,
}

impl Edges {
    pub fn hide(&mut self) {
        self.preview.hide();
        self.shadow.hide();
    }

    pub fn sync(
        &mut self,
        parent: HWND,
        frame: Option<RECT>,
        theme: ResolvedTheme,
        borders: bool,
    ) -> Result<()> {
        let mut panel = RECT::default();
        // SAFETY: parent is the live overlay. Its client and window origins coincide.
        let dpi = unsafe {
            GetWindowRect(parent, &raw mut panel)?;
            GetDpiForWindow(parent)
        };
        let scale = layout_scale(dpi);
        let pad = alttabio::dialog_layout::scale(
            48,
            u32::from(alttabio::overlay_layout::layout_dpi(dpi)),
        );
        let bounds = RECT {
            left: panel.left - pad,
            right: panel.right + pad,
            top: panel.top - pad,
            bottom: panel.bottom + pad,
        };
        self.shadow
            .show(parent, (bounds, dpi, theme, false), |surface| {
                paint_shadow(surface, scale, pad);
            })?;
        let Some(rect) = frame.filter(|r| r.right > r.left && r.bottom > r.top) else {
            self.preview.hide();
            return Ok(());
        };
        let rect = RECT {
            left: rect.left + panel.left,
            right: rect.right + panel.left,
            top: rect.top + panel.top,
            bottom: rect.bottom + panel.top,
        };
        self.preview
            .show(parent, (rect, dpi, theme, borders), |surface| {
                paint_preview(surface, super::PREVIEW_RADIUS * scale, theme, borders);
            })
    }
}

#[derive(Default)]
struct Layer {
    popup: Option<HWND>,
    cached: Option<(RECT, u32, ResolvedTheme, bool)>,
    visible: bool,
}

impl Layer {
    fn hide(&mut self) {
        if self.visible
            && let Some(popup) = self.popup
        {
            // SAFETY: the owner still exists and owns this popup.
            unsafe {
                let _was_visible = ShowWindow(popup, SW_HIDE);
            }
            self.visible = false;
        }
    }

    fn show(
        &mut self,
        parent: HWND,
        key: (RECT, u32, ResolvedTheme, bool),
        draw: impl FnOnce(&mut Surface),
    ) -> Result<()> {
        let rect = key.0;
        let popup = if let Some(popup) = self.popup {
            popup
        } else {
            // SAFETY: STATIC has no application callback. Windows destroys this popup with
            // its owner. Layered transparency passes pointer input through to the switcher.
            let popup = unsafe {
                CreateWindowExW(
                    WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    w!("STATIC"),
                    None,
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    Some(parent),
                    None,
                    None,
                    None,
                )?
            };
            self.popup = Some(popup);
            popup
        };
        if self.cached != Some(key) {
            let mut surface = Surface::new(rect.right - rect.left, rect.bottom - rect.top)?;
            draw(&mut surface);
            surface.present(
                popup,
                POINT {
                    x: rect.left,
                    y: rect.top,
                },
            )?;
            self.cached = Some(key);
        }
        if !self.visible {
            // SAFETY: the live popup has its bitmap and must never take focus.
            unsafe {
                let _was_visible = ShowWindow(popup, SW_SHOWNOACTIVATE);
            }
        }
        self.visible = true;
        Ok(())
    }
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "bounded on-screen coordinates and clamped antialias coverage"
)]
fn paint_preview(surface: &mut Surface, radius: f32, theme: ResolvedTheme, borders: bool) {
    let width = surface.size.cx as usize;
    let height = surface.size.cy as usize;
    let pixels = surface.pixels_mut();
    pixels.fill([0; 4]);
    let palette = theme.palette();
    let bg = palette.background;
    let edge = if borders { palette.preview_border } else { bg };
    let span = (radius.ceil() as usize + 1).min(width / 2).min(height / 2);
    for y in 0..span {
        for x in 0..span {
            let distance = (radius - x as f32 - 0.5)
                .max(0.)
                .hypot((radius - y as f32 - 0.5).max(0.))
                - radius;
            let outside = (distance + 0.5).clamp(0., 1.);
            let alpha = (distance + 1.5).clamp(0., 1.);
            let channel = |base: u8, line: u8| {
                (f32::from(base) * outside + f32::from(line) * (alpha - outside)).round() as u8
            };
            let pixel = [
                channel(bg.blue, edge.blue),
                channel(bg.green, edge.green),
                channel(bg.red, edge.red),
                (255. * alpha).round() as u8,
            ];
            for row in [y, height - 1 - y] {
                pixels[row * width + x] = pixel;
                pixels[row * width + width - 1 - x] = pixel;
            }
        }
    }
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "bounded on-screen coordinates and clamped shadow coverage"
)]
fn paint_shadow(surface: &mut Surface, scale: f32, padding: i32) {
    let width = surface.size.cx as usize;
    let height = surface.size.cy as usize;
    let pixels = surface.pixels_mut();
    let radius = super::PANEL_RADIUS;
    let span = padding as usize + (radius * scale).ceil() as usize;
    let alpha = |x: f32, y: f32| {
        let distance = (radius - x).max(0.).hypot((radius - y).max(0.)) - radius;
        let soft = (1.0 - distance / 48.0).clamp(0., 1.);
        let near = (1.0 - distance / 9.0).clamp(0., 1.);
        [
            0,
            0,
            0,
            ((58. * soft * soft + 22. * near * near) * (distance + 0.5).clamp(0., 1.)).round()
                as u8,
        ]
    };
    let offset = |n: usize| (n as f32 + 0.5 - padding as f32) / scale;
    for (row, line) in pixels.chunks_exact_mut(width).enumerate() {
        let y = offset(row.min(height - row - 1));
        line.fill(alpha(radius, y));
        for x in 0..span.min(width / 2) {
            let pixel = alpha(offset(x), y);
            line[x] = pixel;
            line[width - 1 - x] = pixel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_layers_leave_content_clear_and_follow_each_theme() -> Result<()> {
        for (factor, pad) in [(1.0, 48), (1.25, 60), (1.5, 72), (1.75, 84)] {
            for theme in [ResolvedTheme::Dark, ResolvedTheme::Light] {
                for borders in [false, true] {
                    let mut surface = Surface::new(160, 96)?;
                    paint_preview(
                        &mut surface,
                        super::super::PREVIEW_RADIUS * factor,
                        theme,
                        borders,
                    );
                    let bg = theme.palette().background;
                    let pixels = surface.pixels_mut();
                    for i in [0, 159, 95 * 160, 96 * 160 - 1] {
                        assert_eq!(pixels[i], [bg.blue, bg.green, bg.red, 255]);
                    }
                    let edge = if borders {
                        theme.palette().preview_border
                    } else {
                        bg
                    };
                    let straight = usize::try_from(pad / 6).unwrap_or_default();
                    assert_eq!(pixels[straight], [edge.blue, edge.green, edge.red, 255]);
                    assert_eq!(pixels[48 * 160 + 80], [0; 4]);
                    assert!(pixels.iter().any(|p| p[3] > 0 && p[3] < 255));
                    assert!(pixels.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])));
                }
            }
            let mut shadow = Surface::new(400, 300)?;
            paint_shadow(&mut shadow, factor, pad);
            let pixels = shadow.pixels_mut();
            let y = usize::try_from(pad).unwrap_or_default();
            assert_eq!(pixels[0], [0; 4]);
            assert_eq!(pixels[150 * 400 + 200], [0; 4]);
            assert!(pixels[y * 400 + y][3] > 0);
            assert!(pixels[(y - 1) * 400 + 200][3] > pixels[(y - 10) * 400 + 200][3]);
        }
        Ok(())
    }
}
