//! Pure theme resolution and switcher palette definitions.

use crate::settings::Theme;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolvedTheme {
    Light,
    Dark,
}

impl ResolvedTheme {
    #[must_use]
    pub const fn palette(self) -> ThemePalette {
        match self {
            Self::Light => ThemePalette {
                background: Rgb8::new(243, 246, 251),
                window_border: Rgb8::new(195, 203, 216),
                preview_border: Rgb8::new(18, 32, 53),
                preview_alpha: 36,
                caret: Rgb8::new(0, 75, 133),
                selected: Rgb8::new(7, 94, 179),
                selected_title: Rgb8::new(255, 255, 255),
                selected_detail: Rgb8::new(236, 245, 255),
                close_hover: Rgb8::new(5, 77, 150),
                close_pressed: Rgb8::new(7, 65, 123),
                primary: Rgb8::new(22, 26, 32),
                secondary: Rgb8::new(57, 73, 93),
                shortcut: Rgb8::new(231, 236, 242),
                selected_shortcut: Rgb8::new(6, 82, 159),
                scroll: Rgb8::new(108, 124, 142),
                accent: Rgb8::new(0, 75, 133),
                query_selection: Rgb8::new(180, 216, 250),
            },
            Self::Dark => ThemePalette {
                background: Rgb8::new(34, 39, 49),
                window_border: Rgb8::new(76, 81, 89),
                preview_border: Rgb8::new(255, 255, 255),
                preview_alpha: 46,
                caret: Rgb8::new(135, 212, 255),
                selected: Rgb8::new(154, 216, 255),
                selected_title: Rgb8::new(9, 29, 44),
                selected_detail: Rgb8::new(29, 55, 73),
                close_hover: Rgb8::new(185, 228, 255),
                close_pressed: Rgb8::new(128, 196, 236),
                primary: Rgb8::new(246, 247, 251),
                secondary: Rgb8::new(217, 226, 239),
                shortcut: Rgb8::new(49, 55, 65),
                selected_shortcut: Rgb8::new(143, 202, 239),
                scroll: Rgb8::new(142, 159, 177),
                accent: Rgb8::new(168, 225, 255),
                query_selection: Rgb8::new(52, 90, 124),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb8 {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb8 {
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThemePalette {
    pub background: Rgb8,
    pub window_border: Rgb8,
    pub preview_border: Rgb8,
    pub preview_alpha: u8,
    pub caret: Rgb8,
    pub selected: Rgb8,
    pub selected_title: Rgb8,
    pub selected_detail: Rgb8,
    pub close_hover: Rgb8,
    pub close_pressed: Rgb8,
    pub primary: Rgb8,
    pub secondary: Rgb8,
    pub shortcut: Rgb8,
    pub selected_shortcut: Rgb8,
    pub scroll: Rgb8,
    pub accent: Rgb8,
    pub query_selection: Rgb8,
}

#[must_use]
pub const fn resolve(theme: Theme, windows_app_theme: ResolvedTheme) -> ResolvedTheme {
    match theme {
        Theme::Auto => windows_app_theme,
        Theme::Light => ResolvedTheme::Light,
        Theme::Dark => ResolvedTheme::Dark,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_follows_the_windows_app_theme() {
        assert_eq!(
            resolve(Theme::Auto, ResolvedTheme::Light),
            ResolvedTheme::Light
        );
        assert_eq!(
            resolve(Theme::Auto, ResolvedTheme::Dark),
            ResolvedTheme::Dark
        );
    }

    #[test]
    fn explicit_themes_override_the_windows_app_theme() {
        assert_eq!(
            resolve(Theme::Light, ResolvedTheme::Dark),
            ResolvedTheme::Light
        );
        assert_eq!(
            resolve(Theme::Dark, ResolvedTheme::Light),
            ResolvedTheme::Dark
        );
    }

    #[test]
    fn opaque_switcher_pairs_keep_their_contrast_in_both_themes() {
        fn luminance(rgb: Rgb8) -> f64 {
            let channel = |byte| {
                let x = f64::from(byte) / 255.0;
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(rgb.red) + 0.7152 * channel(rgb.green) + 0.0722 * channel(rgb.blue)
        }
        let contrast = |a, b| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for p in [
            ResolvedTheme::Light.palette(),
            ResolvedTheme::Dark.palette(),
        ] {
            for (text, fill) in [
                (p.primary, p.background),
                (p.secondary, p.background),
                (p.accent, p.background),
                (p.primary, p.query_selection),
                (p.secondary, p.shortcut),
                (p.selected_title, p.selected),
                (p.selected_detail, p.selected),
                (p.selected_title, p.selected_shortcut),
                (p.selected_title, p.close_hover),
                (p.selected_title, p.close_pressed),
            ] {
                assert!(contrast(text, fill) >= 4.5, "{text:?} on {fill:?}");
            }
            for indicator in [p.scroll, p.selected] {
                assert!(contrast(indicator, p.background) >= 3.0);
            }
        }
    }
}
