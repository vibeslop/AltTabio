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
            144,
            u32::from(alttabio::overlay_layout::layout_dpi(dpi)),
        );
        let bounds = RECT {
            left: panel.left - pad,
            right: panel.right + pad,
            top: panel.top - pad,
            bottom: panel.bottom + pad,
        };
        self.shadow
            .show(parent, (bounds, dpi, theme, borders), |surface| {
                paint_shadow(surface, scale, pad, theme, borders);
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
/// Blend the translucent line against the panel once, so the app's own outline
/// cannot darken the straight edges or show through the rounded corners.
fn paint_preview(surface: &mut Surface, radius: f32, theme: ResolvedTheme, borders: bool) {
    let width = surface.size.cx as usize;
    let height = surface.size.cy as usize;
    let pixels = surface.pixels_mut();
    pixels.fill([0; 4]);
    let palette = theme.palette();
    let bg = palette.background;
    let tint = palette.preview_border;
    let tint_alpha = if borders { palette.preview_alpha } else { 0 };
    let blend = |base: u8, ink: u8| {
        (f32::from(base) + (f32::from(ink) - f32::from(base)) * f32::from(tint_alpha) / 255.)
            .round() as u8
    };
    let ring = [
        blend(bg.blue, tint.blue),
        blend(bg.green, tint.green),
        blend(bg.red, tint.red),
        255,
    ];
    for line in pixels.chunks_exact_mut(width) {
        line[0] = ring;
        line[width - 1] = ring;
    }
    pixels[..width].fill(ring);
    pixels[(height - 1) * width..].fill(ring);
    let radius = radius + 1.;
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
                channel(bg.blue, ring[0]),
                channel(bg.green, ring[1]),
                channel(bg.red, ring[2]),
                (255. * alpha).round() as u8,
            ];
            for row in [y, height - 1 - y] {
                pixels[row * width + x] = pixel;
                pixels[row * width + width - 1 - x] = pixel;
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Shadow {
    color: [u8; 4],
    offset: f32,
    blur: f32,
    spread: f32,
}

impl Shadow {
    const fn new(rgba: u32, offset: f32, blur: f32, spread: f32) -> Self {
        Self {
            color: rgba.to_be_bytes(),
            offset,
            blur,
            spread,
        }
    }

    /// Approximate the Gaussian integral for a straight edge. Compute the profiles once
    /// per axis so painting a cached shadow takes no per-pixel exponentials.
    fn coverage(self, offset: f32) -> f32 {
        let z = (offset + self.spread) * 2.0 / self.blur;
        0.5 + 0.5 * (0.797_884_6 * (z + 0.044_715 * z * z * z)).tanh()
    }
}

fn layers(theme: ResolvedTheme) -> ([Shadow; 3], [u8; 4]) {
    match theme {
        ResolvedTheme::Dark => (
            [
                Shadow::new(0x0608_0C66, 5., 14., -2.),
                Shadow::new(0x0306_10A3, 24., 72., -8.),
                Shadow::new(0x0408_1533, 6., 100., 0.),
            ],
            [255, 255, 255, 48],
        ),
        ResolvedTheme::Light => (
            [
                Shadow::new(0x0916_2738, 4., 12., -2.),
                Shadow::new(0x0A16_2B55, 24., 72., -8.),
                Shadow::new(0x101D_391F, 6., 96., 0.),
            ],
            [19, 38, 58, 38],
        ),
    }
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "premultiplied components are bounded by the 8-bit source alpha"
)]
fn composite(
    layers: [Shadow; 3],
    x: [f32; 3],
    y: [f32; 3],
    rim: [u8; 4],
    distance: f32,
) -> [u8; 4] {
    let mut result = [0.0; 4];
    let mut over = |[r, g, b, a]: [u8; 4], coverage: f32| {
        let weight = (1.0 - result[3] / 255.0) * f32::from(a) * coverage / 255.;
        for (out, channel) in result.iter_mut().zip([b, g, r, 255]) {
            *out += weight * f32::from(channel);
        }
    };
    over(rim, (1.5 - distance).clamp(0., 1.));
    for (i, shadow) in layers.iter().enumerate() {
        over(shadow.color, x[i] * y[i]);
    }
    let coverage = (distance + 0.5).clamp(0., 1.);
    result.map(|c| (coverage * c).round() as u8)
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "bounded on-screen coordinates"
)]
fn paint_shadow(
    surface: &mut Surface,
    scale: f32,
    padding: i32,
    theme: ResolvedTheme,
    borders: bool,
) {
    let width = surface.size.cx as usize;
    let height = surface.size.cy as usize;
    let pixels = surface.pixels_mut();
    let radius = super::PANEL_RADIUS;
    let (layers, mut rim) = layers(theme);
    if !borders {
        rim[3] = 0;
    }
    let offset = |n: usize| (n as f32 + 0.5 - padding as f32) / scale;
    let span = (2 * padding as usize).min(width.div_ceil(2));
    let samples = (0..span)
        .map(|i| {
            let x = offset(i);
            let far = offset(width - 1 - i);
            (x, layers.map(|s| s.coverage(x) * s.coverage(far)))
        })
        .collect::<Vec<_>>();
    for (row, line) in pixels.chunks_exact_mut(width).enumerate() {
        let top = offset(row);
        let bottom = offset(height - row - 1);
        let y = top.min(bottom);
        let vertical = layers.map(|s| s.coverage(top - s.offset) * s.coverage(bottom + s.offset));
        line.fill(if y > 0. {
            [0; 4]
        } else {
            composite(layers, [1.; 3], vertical, rim, -y * scale)
        });
        for (i, &(x, horizontal)) in samples.iter().enumerate() {
            let distance = if x < 0. && y >= radius {
                -x
            } else if y >= radius || (x >= radius && y > 0.) {
                break;
            } else if x >= radius {
                -y
            } else {
                let dx = radius - x;
                let dy = radius - y;
                (dx * dx + dy * dy).sqrt() - radius
            };
            let pixel = composite(layers, horizontal, vertical, rim, distance * scale);
            line[i] = pixel;
            line[width - i - 1] = pixel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_shadow_fades_continuously_across_the_corner_join() -> Result<()> {
        for theme in [ResolvedTheme::Light, ResolvedTheme::Dark] {
            let mut surface = Surface::new(768, 480)?;
            paint_shadow(&mut surface, 1., 144, theme, true);
            for row in [125, 356] {
                let line = &surface.pixels_mut()[row * 768..][..768];
                assert!(line[144][3] < line[384][3]);
                assert!(line.windows(2).all(|p| p[0][3].abs_diff(p[1][3]) <= 3));
                assert!(line.iter().eq(line.iter().rev()));
            }
        }
        Ok(())
    }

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
                    let line = match (theme, borders) {
                        (_, false) => [bg.blue, bg.green, bg.red, 255],
                        (ResolvedTheme::Dark, true) => [86, 78, 74, 255],
                        (ResolvedTheme::Light, true) => [223, 216, 211, 255],
                    };
                    for row in pixels.chunks_exact(160) {
                        assert_eq!(row[0][3], 255);
                        assert!(row.iter().eq(row.iter().rev()));
                    }
                    assert!(pixels[..160].iter().all(|pixel| pixel[3] == 255));
                    assert_eq!(&pixels[..160], &pixels[95 * 160..]);
                    assert_eq!(pixels[80], line);
                    assert_eq!(pixels[48 * 160], line);
                    assert_eq!(pixels[160 + 80], [0; 4]);
                    assert_eq!(pixels[48 * 160 + 1], [0; 4]);
                    assert_eq!(pixels[48 * 160 + 80], [0; 4]);
                    assert!(pixels.iter().any(|p| p[3] > 0 && p[3] < 255));
                    assert!(pixels.iter().all(|p| p[..3].iter().all(|c| *c <= p[3])));
                }
            }
            let mut shadow = Surface::new(400, 300)?;
            paint_shadow(&mut shadow, factor, pad, ResolvedTheme::Dark, true);
            let pixels = shadow.pixels_mut();
            let y = usize::try_from(pad).unwrap_or_default();
            assert!(pixels[0][3] < 16);
            assert_eq!(pixels[150 * 400 + 200], [0; 4]);
            assert!(pixels[y * 400 + y][3] > 0);
            assert!(pixels[(300 - y) * 400 + 200][3] > pixels[(y - 1) * 400 + 200][3]);
            assert!(pixels[(y - 1) * 400 + 200][3] > pixels[(y - 10) * 400 + 200][3]);
        }
        Ok(())
    }
}
