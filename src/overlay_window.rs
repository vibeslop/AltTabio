//! Where the overlay window sits on its monitor and how it takes focus.

use crate::dialog_layout::{Rect, Size};

/// Foreground ownership for one opening. Failed activation is not a loss of owned focus.
#[derive(Debug, Default)]
pub struct OverlayFocus {
    acquired: bool,
}

impl OverlayFocus {
    pub fn reset(&mut self) {
        self.acquired = false;
    }

    /// Records a foreground observation and reports a loss only after ownership was acquired.
    #[must_use]
    pub fn observe(&mut self, owns_foreground: bool) -> bool {
        if owns_foreground {
            self.acquired = true;
            false
        } else {
            self.acquired
        }
    }
}

#[must_use]
pub fn overlay_bounds(work_area: Rect, dpi: u32, preview: bool) -> Rect {
    let dpi = u32::from(crate::overlay_layout::layout_dpi(dpi));
    let target = Size::new(if preview { 1136 } else { 502 }, 468).scaled(dpi);
    let size = Size::new(
        target.width.min(work_area.width.saturating_mul(9) / 10),
        target.height.min(work_area.height.saturating_mul(9) / 10),
    );
    let origin = work_area.centered(size);
    Rect::new(origin.x, origin.y, size.width, size.height)
}

/// Center on the display, shifting only enough to clear the taskbar or a docked toolbar.
#[must_use]
pub fn display_bounds(display: Rect, work: Rect, dpi: u32, preview: bool) -> Rect {
    let mut bounds = overlay_bounds(work, dpi, preview);
    let point = display.centered(Size::new(bounds.width, bounds.height));
    bounds.x = point.x.clamp(
        work.x,
        work.right().saturating_sub(bounds.width).max(work.x),
    );
    bounds.y = point.y.clamp(
        work.y,
        work.bottom().saturating_sub(bounds.height).max(work.y),
    );
    bounds
}

/// DWM dark-mode attribute supported by the running Windows build.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DarkModeAttribute {
    /// `DWMWA_USE_IMMERSIVE_DARK_MODE` (20), supported starting on Windows 10 20H1 (build 19041).
    Modern,
    /// Pre-20H1 `DWMWA_USE_IMMERSIVE_DARK_MODE` (19), supported on Windows 10 1809–1909.
    Legacy,
}

impl DarkModeAttribute {
    #[must_use]
    pub const fn dwm_attribute(self) -> u32 {
        match self {
            Self::Modern => 20,
            Self::Legacy => 19,
        }
    }
}

const WINDOWS_10_1809_BUILD: u32 = 17_763;
const WINDOWS_10_20H1_BUILD: u32 = 19_041;
const WINDOWS_11_BUILD: u32 = 22_000;
const E_INVALIDARG_HRESULT: i32 = 0x8007_0057_u32.cast_signed();

/// Returns which DWM dark-mode attribute ID applies on `windows_build`, if any.
#[must_use]
pub const fn dark_mode_attribute(windows_build: Option<u32>) -> Option<DarkModeAttribute> {
    match windows_build {
        None | Some(WINDOWS_10_20H1_BUILD..) => Some(DarkModeAttribute::Modern),
        Some(WINDOWS_10_1809_BUILD..WINDOWS_10_20H1_BUILD) => Some(DarkModeAttribute::Legacy),
        Some(..WINDOWS_10_1809_BUILD) => None,
    }
}

/// Rounded corners (`DWMWA_WINDOW_CORNER_PREFERENCE`) and compositor border colors
/// (`DWMWA_BORDER_COLOR`) require Windows 11 (build 22000 or later).
#[must_use]
pub const fn supports_window_frame_attributes(windows_build: Option<u32>) -> bool {
    matches!(windows_build, None | Some(WINDOWS_11_BUILD..))
}

/// DWM returns `E_INVALIDARG` (`0x80070057`) for attributes the running Windows build does not
/// recognize, so optional compositor styling treats that code as unsupported rather than fatal.
#[must_use]
pub const fn is_unsupported_dwm_attribute_hresult(hresult: i32) -> bool {
    hresult == E_INVALIDARG_HRESULT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dwm_attributes_match_windows_10_and_windows_11_builds() {
        assert_eq!(dark_mode_attribute(Some(17_762)), None);
        assert!(!supports_window_frame_attributes(Some(17_762)));

        for build in [17_763, 18_362, 18_363, 19_040] {
            assert_eq!(
                dark_mode_attribute(Some(build)),
                Some(DarkModeAttribute::Legacy)
            );
            assert!(!supports_window_frame_attributes(Some(build)));
        }

        for build in [19_041, 19_044, 19_045, 21_999] {
            assert_eq!(
                dark_mode_attribute(Some(build)),
                Some(DarkModeAttribute::Modern)
            );
            assert!(!supports_window_frame_attributes(Some(build)));
        }

        for build in [22_000, 22_631, 26_100, 26_200] {
            assert_eq!(
                dark_mode_attribute(Some(build)),
                Some(DarkModeAttribute::Modern)
            );
            assert!(supports_window_frame_attributes(Some(build)));
        }

        assert_eq!(dark_mode_attribute(None), Some(DarkModeAttribute::Modern));
        assert!(supports_window_frame_attributes(None));
        assert_eq!(DarkModeAttribute::Legacy.dwm_attribute(), 19);
        assert_eq!(DarkModeAttribute::Modern.dwm_attribute(), 20);
        assert!(is_unsupported_dwm_attribute_hresult(
            0x8007_0057_u32.cast_signed()
        ));
        assert!(!is_unsupported_dwm_attribute_hresult(
            0x8007_0006_u32.cast_signed()
        ));
    }

    #[test]
    fn failed_activation_does_not_count_as_losing_foreground_ownership() {
        let mut focus = OverlayFocus::default();
        assert!(!focus.observe(false));
        assert!(!focus.observe(false));
        assert!(!focus.observe(true));
        assert!(focus.observe(false));
        focus.reset();
        assert!(!focus.observe(false));
    }

    #[test]
    fn taskbar_does_not_shift_the_switcher_unless_it_would_cover_it() {
        let screen = Rect::new(0, 0, 1920, 1080);
        for work in [
            Rect::new(0, 0, 1920, 1032),
            Rect::new(60, 0, 1860, 1080),
            Rect::new(0, 80, 1920, 1000),
        ] {
            assert_eq!(
                display_bounds(screen, work, 96, true),
                Rect::new(392, 306, 1136, 468)
            );
        }
        let work = Rect::new(-1024, 120, 1024, 600);
        let bounds = display_bounds(Rect::new(-1024, 0, 1024, 720), work, 144, true);
        assert!(work.contains(bounds));
        assert_eq!(bounds.y, work.y);
    }

    #[test]
    fn overlay_fits_portrait_displays_and_stays_centered_on_secondary_monitors() {
        for work in [
            Rect::from_edges(1920, 0, 4480, 1400),
            Rect::from_edges(0, 0, 1080, 1920),
            Rect::from_edges(-2560, -120, 0, 1280),
            Rect::new(0, 0, 1024, 720),
        ] {
            for dpi in [96, 120, 144, 168, 192] {
                for preview in [false, true] {
                    let r = overlay_bounds(work, dpi, preview);
                    assert!(r.width < work.width && r.height < work.height);
                    assert_eq!(r.x, work.x + (work.width - r.width) / 2);
                    assert_eq!(r.y, work.y + (work.height - r.height) / 2);
                }
            }
        }
        let desktop = Rect::new(0, 0, 1920, 1080);
        assert_eq!(
            overlay_bounds(desktop, 96, true),
            Rect::new(392, 306, 1136, 468)
        );
        assert_eq!(overlay_bounds(desktop, 96, false).width, 502);
    }
}
