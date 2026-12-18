//! Geometry shared by the search prompt, native query editor and its mouse targets.

use crate::dialog_layout::{Rect, scale};
use crate::overlay_layout::OverlayLayout;

/// Translate a case-insensitive match back to the original UTF-16 coordinates.
#[must_use]
pub fn match_range(text: &str, query: &str) -> Option<std::ops::Range<u32>> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    let needle = query.to_lowercase();
    let start = text.to_lowercase().find(&needle)?;
    let mut bytes = 0;
    let mut units = 0;
    let mut first = None;
    for c in text.chars() {
        if bytes <= start {
            first = Some(units);
        }
        bytes += c.to_lowercase().map(char::len_utf8).sum::<usize>();
        units += c.len_utf16();
        if bytes >= start + needle.len() {
            let first = first?;
            return Some(u32::try_from(first).ok()?..u32::try_from(units).ok()?);
        }
    }
    None
}

/// Align the query with row titles while leaving a pointer target for the search icon.
pub const QUERY_INSET: f32 = 48.0;

/// Reserve space for the localized keyboard hint only on wider lists.
#[must_use]
pub fn hint_width(width: f32) -> f32 {
    if width >= 400.0 { 150.0 } else { 0.0 }
}

/// Place the editor entirely inside the panel, aligned with the task rows. Work-area edges do
/// not affect its visibility because it never extends outside the panel.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "monitor dimensions and rounded on-screen coordinates fit i32 and f32"
)]
pub fn popup_bounds(panel: Rect, layout: OverlayLayout) -> Option<Rect> {
    let dpi = u32::from(layout.dpi);
    let factor = layout.scale();
    let client_width = panel.width as f32 / factor;
    let list_width = layout.list_width(client_width, factor);
    let left = layout.text_left() - QUERY_INSET;
    let width = ((list_width - left - hint_width(list_width)) * factor).round() as i32;
    let height = scale(40, dpi);
    if width < scale(100, dpi) || height > panel.height {
        return None;
    }
    Some(Rect::new(
        panel.x.saturating_add((left * factor).round() as i32),
        panel.y.saturating_add(scale(12, dpi)),
        width,
        height,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay_layout::ListStyle;
    use crate::overlay_window::overlay_bounds;

    #[test]
    fn search_icon_and_query_share_the_task_columns_at_every_zoom() {
        for compact in [true, false] {
            for zoom in crate::settings::ListScale::ALL {
                let panel = Rect::new(0, 0, 1136, 468);
                let layout = ListStyle {
                    numbers: true,
                    compact,
                    scale: zoom,
                    preview: true,
                    search: true,
                }
                .resolve(96, (panel.width, panel.height));
                let icon = layout.icon_bounds(0, true);
                let center = f32::midpoint(icon.left, icon.right);
                assert!((layout.text_left() - QUERY_INSET + 16.0 - center).abs() < 0.01);
                assert!(popup_bounds(panel, layout).is_some());
            }
        }
    }

    #[test]
    fn search_highlights_original_utf16_spans_after_case_expansion() {
        assert_eq!(match_range("🦀 AltTabio", "TAB"), Some(6..9));
        assert_eq!(match_range("İstanbul", "stan"), Some(1..5));
        assert_eq!(match_range("Документы", "  ДОК "), Some(0..3));
        assert_eq!(match_range("文件", "件"), Some(1..2));
        assert_eq!(match_range("A", "   "), None);
        assert_eq!(match_range("A", "B"), None);
    }

    #[test]
    fn an_active_query_never_becomes_an_invisible_filter() {
        use crate::input::InputAction;
        use crate::switcher::{SwitchTask, SwitcherSession, SwitcherSessionSettings};
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        session.open([SwitchTask::new(1, 10, "Editor", "editor")], None);
        let _effect = session.handle_input(InputAction::AppendSearchCharacter('z'));
        assert_eq!(session.switcher().visible_task_count(), 0);
        assert!(session.filter_visible());
        let _effect = session.handle_input(InputAction::Navigate(1));
        assert!(session.filter_visible());
        session.clear_filter();
        assert!(!session.filter_visible());
        assert_eq!(session.switcher().visible_task_count(), 1);
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        reason = "fixture rectangles are bounded monitor pixel coordinates"
    )]
    fn editor_stays_above_every_hit_target_even_at_negative_monitor_origins() {
        for dpi in [96, 120, 144, 168, 192] {
            for compact in [false, true] {
                for preview in [false, true] {
                    for scale in crate::settings::ListScale::ALL {
                        let panel = overlay_bounds(Rect::new(-1024, -720, 1024, 720), dpi, preview);
                        let layout = ListStyle {
                            numbers: false,
                            compact,
                            scale,
                            preview,
                            search: true,
                        }
                        .resolve(dpi, (panel.width, panel.height));
                        let bounds = popup_bounds(panel, layout).unwrap_or_default();
                        assert!(
                            bounds.width > 0
                                && bounds.x > panel.x
                                && bounds.right() < panel.right()
                        );
                        let bottom = (bounds.bottom() - panel.y) as f32 / layout.scale();
                        assert!(bottom < layout.list_top());
                        assert_eq!(
                            layout.visible_row_at(panel.height as f32 / layout.scale(), bottom),
                            None
                        );
                    }
                }
            }
        }
    }
}
