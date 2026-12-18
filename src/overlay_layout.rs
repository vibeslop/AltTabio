//! Shared logical-pixel geometry for the task list and preview host.

use crate::dialog_layout::BASE_DPI;
use crate::settings::{ListScale, Settings};

const MAX_LAYOUT_DPI: u16 = 168;

#[must_use]
pub fn layout_dpi(window_dpi: u32) -> u16 {
    let bounded = window_dpi.clamp(BASE_DPI, u32::from(MAX_LAYOUT_DPI));
    u16::try_from(bounded).unwrap_or(MAX_LAYOUT_DPI)
}

#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "the base DPI of 96 is represented exactly as f32"
)]
pub fn layout_scale(window_dpi: u32) -> f32 {
    f32::from(layout_dpi(window_dpi)) / BASE_DPI as f32
}

/// A rectangle in logical pixels. It is `f32` with right and bottom edges, like the `D2D_RECT_F`
/// the Windows renderer draws it as, so every edge has the bits Direct2D would have computed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LogicalRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl LogicalRect {
    /// Whether the point is inside, counting the left and top edges but not the right and
    /// bottom ones.
    #[must_use]
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent user settings affect the row and preview geometry"
)]
pub struct ListStyle {
    pub numbers: bool,
    pub compact: bool,
    pub search: bool,
    pub preview: bool,
    pub scale: ListScale,
}

impl Settings {
    #[must_use]
    pub const fn list_style(&self) -> ListStyle {
        ListStyle {
            numbers: self.appearance.show_numbers,
            compact: self.appearance.compact_list,
            search: self.general.typed_search,
            preview: self.appearance.preview,
            scale: self.appearance.list_scale,
        }
    }
}

impl ListStyle {
    /// Apply the user's zoom after display scaling, keeping space for a row and the search header.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "monitor widths are represented exactly as f32"
    )]
    pub fn resolve(self, window_dpi: u32, client: (i32, i32)) -> OverlayLayout {
        let mut layout = for_compact_list(self.compact);
        let base = layout_dpi(window_dpi);
        layout.dpi = base;
        layout.numbers = self.numbers;
        if self.scale != ListScale::Normal {
            let requested = (base * self.scale as u16 + 50) / 100;
            let fit = |pixels: i32, logical: i32| {
                u16::try_from(pixels.max(0).saturating_mul(96) / logical).unwrap_or(u16::MAX)
            };
            layout.dpi = requested
                .min(fit(client.0, 260))
                .min(fit(client.1, 152))
                .max(base);
            let zoom = f32::from(layout.dpi) / f32::from(base);
            layout.outer_padding /= zoom;
            layout.list_width_fraction = (layout.list_width_fraction * zoom).min(0.62);
            layout.minimum_list_pixel_width = (layout.minimum_list_pixel_width * zoom)
                .max(200.0 * layout.scale())
                .min(client.0 as f32 * 0.78);
        }
        if !self.preview {
            layout.list_width_fraction = 1.0;
        }
        if !self.search {
            layout.header_height = layout.outer_padding;
        }
        layout
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayLayout {
    numbers: bool,
    pub dpi: u16,
    pub outer_padding: f32,
    pub list_width_fraction: f32,
    pub minimum_list_pixel_width: f32,
    pub row_height: f32,
    pub row_gap: f32,
    pub header_height: f32,
    pub icon_slot_width: f32,
    pub icon_text_gap: f32,
    pub large_icon_size: f32,
    pub small_icon_size: f32,
    pub selection_radius: f32,
    pub close_button_size: f32,
    pub close_button_inset: f32,
    pub close_button_gap: f32,
}

impl OverlayLayout {
    #[must_use]
    pub fn scale(self) -> f32 {
        f32::from(self.dpi) / 96.0
    }

    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "a display height is exact in f32"
    )]
    pub fn visible_rows(self, pixel_height: i32) -> usize {
        self.visible_row_count(pixel_height as f32 / self.scale())
    }

    /// Keep the density of the original snapshot throughout a search.
    #[must_use]
    pub fn for_tasks(mut self, count: usize, pixel_height: i32) -> Self {
        if count <= 5 && self.row_height > 60.0 {
            let spacious = Self {
                row_height: 72.0,
                row_gap: 8.0,
                ..self
            };
            if spacious.visible_rows(pixel_height) >= count {
                self = spacious;
            }
        }
        self
    }

    #[must_use]
    pub fn list_width(self, client_width: f32, scale: f32) -> f32 {
        let available = (client_width - self.outer_padding.max(12.0)).max(0.0);
        if self.list_width_fraction >= 1.0 {
            return available;
        }
        let proportional = (client_width * self.list_width_fraction * scale).round() / scale;
        proportional
            .max(self.minimum_list_pixel_width / scale)
            .max(192.0)
            .min(available * 0.78)
    }

    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the clamped positive client height yields a small on-screen row count"
    )]
    pub fn visible_row_count(self, client_height: f32) -> usize {
        let available_height = (client_height - self.list_top() - self.outer_padding).max(0.0);
        ((available_height + self.row_gap) / (self.row_height + self.row_gap)) as usize
    }

    #[must_use]
    pub(crate) const fn list_top(self) -> f32 {
        self.header_height
    }

    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the bounded nonnegative list offset maps to a small on-screen row index"
    )]
    pub(crate) fn visible_row_at(self, client_height: f32, y: f32) -> Option<usize> {
        let row_offset = y - self.list_top();
        if row_offset < 0.0 {
            return None;
        }
        let stride = self.row_height + self.row_gap;
        let row = (row_offset / stride) as usize;
        (row < self.visible_row_count(client_height) && row_offset % stride < self.row_height)
            .then_some(row)
    }

    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "a visible row index is a small integer represented exactly as f32"
    )]
    fn row_top(self, row: usize) -> f32 {
        self.list_top() + (row as f32 * (self.row_height + self.row_gap))
    }

    #[must_use]
    pub fn row_bounds(self, row: usize, list_width: f32) -> LogicalRect {
        let top = self.row_top(row);
        LogicalRect {
            left: self.outer_padding,
            top,
            right: list_width,
            bottom: top + self.row_height,
        }
    }

    /// The thumb stays in the gap between the last clickable pixel and the preview.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "window snapshots are capped at 256 tasks"
    )]
    pub fn scroll_thumb(
        self,
        list_width: f32,
        range: std::ops::Range<usize>,
        total: usize,
    ) -> Option<LogicalRect> {
        let shown = range.len();
        if shown == 0 || shown >= total {
            return None;
        }
        let track = self.row_bounds(shown - 1, list_width).bottom - self.list_top();
        let length = (track * shown as f32 / total as f32).round().max(20.0);
        let gutter_center = if self.list_width_fraction >= 1.0 {
            6.0
        } else {
            10.0
        };
        let top = self.list_top()
            + ((track - length) * range.start as f32 / (total - shown) as f32).round();
        Some(LogicalRect {
            left: list_width + gutter_center - 1.0,
            right: list_width + gutter_center + 1.0,
            top,
            bottom: top + length,
        })
    }

    #[must_use]
    pub fn row_controls(
        self,
        row: LogicalRect,
        position: usize,
        query: &str,
    ) -> (Option<LogicalRect>, LogicalRect) {
        let shortcut =
            (self.numbers && position <= 9 && query.is_empty()).then(|| Self::shortcut_bounds(row));
        let end = shortcut.map_or(row.right, |key| key.left);
        let close = self.close_button_bounds(LogicalRect { right: end, ..row });
        (shortcut, close)
    }

    #[must_use]
    fn shortcut_bounds(row: LogicalRect) -> LogicalRect {
        let top = f32::midpoint(row.top, row.bottom) - 10.0;
        LogicalRect {
            left: row.right - 35.0,
            right: row.right - 14.0,
            top,
            bottom: top + 20.0,
        }
    }

    #[must_use]
    pub const fn icon_size(self, large_icons: bool) -> f32 {
        if large_icons {
            self.large_icon_size
        } else {
            self.small_icon_size
        }
    }

    #[must_use]
    pub fn icon_bounds(self, row: usize, large_icons: bool) -> LogicalRect {
        let size = self.icon_size(large_icons);
        let left = self.outer_padding + ((self.icon_slot_width - size) / 2.0);
        let top = self.row_top(row) + ((self.row_height - size) / 2.0);
        LogicalRect {
            left,
            top,
            right: left + size,
            bottom: top + size,
        }
    }

    #[must_use]
    pub fn text_left(self) -> f32 {
        self.outer_padding + self.icon_slot_width + self.icon_text_gap
    }

    /// Leave room for either a shortcut or the selected row’s close button.
    #[must_use]
    pub fn text_right(self, row_bounds: LogicalRect, trailing: Option<LogicalRect>) -> f32 {
        trailing.map_or(row_bounds.right - 12.0, |button| {
            button.left - self.close_button_gap
        })
    }

    #[must_use]
    pub(crate) fn close_button_bounds(self, row_bounds: LogicalRect) -> LogicalRect {
        let top = f32::midpoint(row_bounds.top, row_bounds.bottom) - self.close_button_size / 2.0;
        LogicalRect {
            left: row_bounds.right - self.close_button_inset - self.close_button_size,
            top,
            right: row_bounds.right - self.close_button_inset,
            bottom: top + self.close_button_size,
        }
    }
}

#[must_use]
pub const fn for_compact_list(compact: bool) -> OverlayLayout {
    if compact {
        OverlayLayout {
            dpi: 96,
            numbers: false,
            outer_padding: 12.0,
            list_width_fraction: 0.27,
            minimum_list_pixel_width: 260.0,
            row_height: 44.0,
            row_gap: 2.0,
            header_height: 64.0,
            icon_slot_width: 48.0,
            icon_text_gap: 8.0,
            large_icon_size: 28.0,
            small_icon_size: 20.0,
            selection_radius: 5.0,
            close_button_size: 24.0,
            close_button_inset: 8.0,
            close_button_gap: 6.0,
        }
    } else {
        OverlayLayout {
            dpi: 96,
            numbers: false,
            outer_padding: 12.0,
            list_width_fraction: 490.0 / 1136.0,
            minimum_list_pixel_width: 320.0,
            row_height: 62.0,
            row_gap: 4.0,
            header_height: 64.0,
            icon_slot_width: 60.0,
            icon_text_gap: 2.0,
            large_icon_size: 32.0,
            small_icon_size: 20.0,
            selection_radius: 7.0,
            close_button_size: 30.0,
            close_button_inset: 8.0,
            close_button_gap: 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloseGlyphGeometry {
    pub bounds: LogicalRect,
    pub stroke_width: f32,
}

#[must_use]
pub fn close_glyph_geometry(
    hit_target: LogicalRect,
    compact_list: bool,
    scale: f32,
) -> CloseGlyphGeometry {
    let scale = scale.max(1.0);
    let nominal_extent = if compact_list { 8.0 } else { 10.0 };
    let extent = (nominal_extent * scale).round() / scale;
    let center_x = f32::midpoint(hit_target.left, hit_target.right);
    let center_y = f32::midpoint(hit_target.top, hit_target.bottom);
    let half_extent = extent / 2.0;
    CloseGlyphGeometry {
        bounds: LogicalRect {
            left: center_x - half_extent,
            top: center_y - half_extent,
            right: center_x + half_extent,
            bottom: center_y + half_extent,
        },
        stroke_width: 1.5,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowFrameGeometry {
    pub rect: LogicalRect,
    pub stroke_width: f32,
}

#[must_use]
pub fn window_frame_geometry(width: f32, height: f32, scale: f32) -> WindowFrameGeometry {
    let pixel = 0.5 / scale;
    WindowFrameGeometry {
        rect: LogicalRect {
            left: pixel,
            top: pixel,
            right: (width - pixel).max(pixel),
            bottom: (height - pixel).max(pixel),
        },
        stroke_width: 1.0 / scale,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskTextVerticalLayout {
    pub title_top: f32,
    pub title_bottom: f32,
    pub app_name: Option<(f32, f32)>,
}

#[must_use]
pub fn task_text_vertical_layout(
    row_top: f32,
    row_bottom: f32,
    show_app_names: bool,
    compact_list: bool,
) -> TaskTextVerticalLayout {
    if show_app_names {
        if compact_list {
            TaskTextVerticalLayout {
                title_top: row_top + 1.0,
                title_bottom: row_top + 26.0,
                app_name: Some((row_top + 22.0, row_bottom - 1.0)),
            }
        } else {
            TaskTextVerticalLayout {
                title_top: f32::midpoint(row_top, row_bottom) - 23.0,
                title_bottom: f32::midpoint(row_top, row_bottom) + 1.0,
                app_name: Some((
                    f32::midpoint(row_top, row_bottom) + 1.0,
                    f32::midpoint(row_top, row_bottom) + 21.0,
                )),
            }
        }
    } else {
        TaskTextVerticalLayout {
            title_top: row_top,
            title_bottom: row_bottom,
            app_name: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_mode_gives_more_width_to_the_preview() {
        let compact = for_compact_list(true);
        let roomy = for_compact_list(false);

        assert!((compact.list_width(1_920.0, 1.0) - 518.0).abs() < 0.01);
        assert!((roomy.list_width(1_920.0, 1.0) - 828.0).abs() < 0.01);
    }

    #[test]
    fn compact_list_width_keeps_its_physical_proportion_at_common_display_scales() {
        let layout = for_compact_list(true);
        let client_pixel_width = 1_260.0;
        let expected_list_right = 340.0;

        for window_dpi in [96, 120, 144, 168, 192] {
            let scale = layout_scale(window_dpi);
            let client_width = client_pixel_width / scale;
            let list_right = (layout.list_width(client_width, scale) * scale).round();

            assert!(
                (list_right - expected_list_right).abs() < f32::EPSILON,
                "compact list edge changed at {window_dpi} DPI: expected {expected_list_right}, got {list_right}"
            );
            let divider_right = (list_right + (layout.outer_padding * scale)) / client_pixel_width;
            assert!(
                (0.27..0.30).contains(&divider_right),
                "divider stopped occupying a little less than one third at {window_dpi} DPI"
            );
        }
    }

    #[test]
    fn list_zoom_scales_both_icon_sizes_and_preserves_a_readable_title_and_preview() {
        for compact in [true, false] {
            for dpi in [96, 120, 144, 168, 192] {
                for scale in ListScale::ALL {
                    let layout = ListStyle {
                        numbers: false,
                        compact,
                        scale,
                        search: true,
                        preview: true,
                    }
                    .resolve(dpi, (1_920, 1_080));
                    let expected = layout_scale(dpi) * f32::from(scale as u16) / 100.0;
                    assert_close(layout.scale(), expected);
                    let width = layout.list_width(1920.0 / expected, expected);
                    assert!(width * expected < 1300.0);
                    let row = layout.row_bounds(0, width);
                    let close = layout.close_button_bounds(row);
                    assert!(layout.text_right(row, Some(close)) - layout.text_left() > 60.0);
                    for large in [true, false] {
                        let icon = layout.icon_bounds(0, large);
                        assert_near(
                            (icon.right - icon.left) * layout.scale(),
                            expected * for_compact_list(compact).icon_size(large),
                        );
                        assert!(icon.right < layout.text_left());
                    }
                }
            }
        }
    }

    #[test]
    fn maximum_zoom_on_small_displays_keeps_a_filtered_row_visible() {
        for compact in [true, false] {
            let style = ListStyle {
                numbers: false,
                compact,
                scale: ListScale::Double,
                search: true,
                preview: true,
            };
            for client in [(640, 345), (800, 420), (1200, 645)] {
                let layout = style.resolve(192, client);
                assert!(layout.visible_rows(client.1) >= 1);
                assert!(layout.scale() >= layout_scale(192));
            }
        }
    }

    #[test]
    fn compact_mode_fits_more_rows() {
        let compact = for_compact_list(true);
        let roomy = for_compact_list(false);

        assert!(compact.visible_row_count(600.0) > roomy.visible_row_count(600.0));
    }

    #[test]
    fn shortcuts_share_the_row_center_for_every_visible_digit() {
        for compact in [true, false] {
            for count in [5, 6, 30] {
                let layout = for_compact_list(compact).for_tasks(count, 468);
                for i in 0..layout.visible_row_count(468.0).min(9) {
                    let row = layout.row_bounds(i, 490.);
                    let badge = OverlayLayout::shortcut_bounds(row);
                    assert_close(
                        f32::midpoint(row.top, row.bottom),
                        f32::midpoint(badge.top, badge.bottom),
                    );
                }
            }
        }
    }

    #[test]
    fn five_and_six_row_designs_share_the_preview_and_header() {
        for count in [5, 6, 15, 30] {
            let layout = for_compact_list(false).for_tasks(count, 468);
            let width = layout.list_width(1136.0, 1.0);
            assert_close(width, 490.0);
            assert_close(layout.list_top(), 64.0);
            assert_close(layout.text_left(), 74.0);
            assert_eq!(layout.visible_row_at(468.0, 63.0), None);
            let rows = layout.visible_rows(468);
            assert_eq!(rows, if count == 5 { 5 } else { 6 });
            let last = layout.row_bounds(rows - 1, width);
            assert_close(last.bottom, 456.0);
            let badge = OverlayLayout::shortcut_bounds(last);
            let icon = layout.icon_bounds(rows - 1, true);
            assert_close(icon.left, 26.0);
            assert_close(
                f32::midpoint(icon.top, icon.bottom),
                f32::midpoint(badge.top, badge.bottom),
            );
            assert_close(f32::midpoint(badge.left, badge.right), 465.5);
            assert!(layout.scroll_thumb(width, 0..rows, count).is_some() == (count > rows));
        }
    }

    #[test]
    fn scroll_thumb_tracks_every_viewport_without_crossing_a_row() {
        for compact in [true, false] {
            let layout = for_compact_list(compact);
            let rows = layout.visible_rows(468);
            let mut previous = 0.0;
            for start in 0..=30 - rows {
                let thumb = layout
                    .scroll_thumb(490.0, start..start + rows, 30)
                    .unwrap_or_default();
                assert!(thumb.left > 490.0 && thumb.right < 510.0 && thumb.top > previous);
                if start == 0 {
                    assert_close(thumb.top, layout.list_top());
                }
                if start == 30 - rows {
                    assert_close(thumb.bottom, layout.row_bounds(rows - 1, 490.0).bottom);
                }
                previous = thumb.top;
            }
        }
    }

    #[test]
    fn drawn_rows_are_the_rows_the_pointer_finds() {
        for compact in [false, true] {
            let layout = for_compact_list(compact);
            let rows = layout.visible_row_count(600.0);
            for row in 0..rows {
                let bounds = layout.row_bounds(row, 300.0);
                assert_eq!(layout.visible_row_at(600.0, bounds.top), Some(row));
                assert_eq!(layout.visible_row_at(600.0, bounds.bottom - 0.5), Some(row));
                assert_eq!(layout.visible_row_at(600.0, bounds.bottom), None);
            }
            assert_eq!(
                layout.visible_row_at(600.0, layout.row_bounds(rows, 300.0).top),
                None
            );
        }
    }

    #[test]
    fn text_stops_short_of_the_close_button_or_the_row_end() {
        let compact = for_compact_list(true);
        let row = compact.row_bounds(0, 260.0);
        let close_button = compact.close_button_bounds(row);
        assert_close(compact.text_right(row, None), 248.0);
        assert_close(compact.text_right(row, Some(close_button)), 222.0);

        let roomy = for_compact_list(false);
        let row = roomy.row_bounds(0, 414.0);
        let close_button = roomy.close_button_bounds(row);
        assert_close(roomy.text_right(row, None), 402.0);
        assert_close(roomy.text_right(row, Some(close_button)), 368.0);
    }

    #[test]
    fn title_uses_the_full_row_when_app_names_are_hidden() {
        let layout = task_text_vertical_layout(20.0, 78.0, false, false);

        assert_close(layout.title_top, 20.0);
        assert_close(layout.title_bottom, 78.0);
        assert_eq!(layout.app_name, None);
    }

    #[test]
    fn title_moves_up_when_app_names_are_shown() {
        let layout = task_text_vertical_layout(20.0, 78.0, true, false);

        assert_close(layout.title_top, 26.0);
        assert_close(layout.title_bottom, 50.0);
        assert!(layout.app_name.is_some());
        let (app_name_top, app_name_bottom) = layout.app_name.unwrap_or_default();
        assert_close(app_name_top, 50.0);
        assert_close(app_name_bottom, 70.0);
    }

    #[test]
    fn compact_app_names_fit_the_shorter_row() {
        let layout = task_text_vertical_layout(18.0, 62.0, true, true);

        assert_close(layout.title_top, 19.0);
        assert_close(layout.title_bottom, 44.0);
        assert_eq!(layout.app_name, Some((40.0, 61.0)));
    }

    #[test]
    fn window_border_aligns_to_one_physical_pixel_at_fractional_dpi() {
        let scale = 1.5;
        let frame = window_frame_geometry(1_600.0, 900.0, scale);

        assert_close(frame.rect.left * scale, 0.5);
        assert_close(frame.rect.top * scale, 0.5);
        assert_close(frame.stroke_width * scale, 1.0);
    }

    #[test]
    fn close_button_is_inset_and_centered_in_each_selected_row_style() {
        let roomy = for_compact_list(false);
        let roomy_bounds = roomy.close_button_bounds(LogicalRect {
            left: 20.0,
            top: 20.0,
            right: 414.0,
            bottom: 78.0,
        });
        assert_eq!(
            roomy_bounds,
            LogicalRect {
                left: 376.0,
                top: 34.0,
                right: 406.0,
                bottom: 64.0,
            }
        );

        let compact = for_compact_list(true);
        let compact_bounds = compact.close_button_bounds(LogicalRect {
            left: 18.0,
            top: 18.0,
            right: 260.0,
            bottom: 62.0,
        });
        assert_eq!(
            compact_bounds,
            LogicalRect {
                left: 228.0,
                top: 28.0,
                right: 252.0,
                bottom: 52.0,
            }
        );
    }

    #[test]
    fn close_glyph_is_smaller_and_centered_inside_each_hit_target() {
        for (compact, scale, expected_hit_extent, expected_dip_extent, expected_physical_extent) in [
            (false, 1.0, 30.0, 10.0, 10.0),
            (false, 1.25, 30.0, 10.4, 13.0),
            (false, 1.5, 30.0, 10.0, 15.0),
            (true, 1.0, 24.0, 8.0, 8.0),
            (true, 1.25, 24.0, 8.0, 10.0),
            (true, 1.5, 24.0, 8.0, 12.0),
        ] {
            let layout = for_compact_list(compact);
            let row_bounds = LogicalRect {
                left: layout.outer_padding,
                top: layout.outer_padding,
                right: layout.list_width(900.0, scale),
                bottom: layout.outer_padding + layout.row_height,
            };
            let hit_target = layout.close_button_bounds(row_bounds);
            let glyph = close_glyph_geometry(hit_target, compact, scale);

            let glyph_center_x = f32::midpoint(glyph.bounds.left, glyph.bounds.right);
            let glyph_center_y = f32::midpoint(glyph.bounds.top, glyph.bounds.bottom);
            let glyph_extent = glyph.bounds.right - glyph.bounds.left;
            let hit_extent = hit_target.right - hit_target.left;
            let hit_center_x = f32::midpoint(hit_target.left, hit_target.right);
            let hit_center_y = f32::midpoint(hit_target.top, hit_target.bottom);
            assert_near(glyph_center_x, hit_center_x);
            assert_near(glyph_center_y, hit_center_y);
            assert_near(glyph_center_x * scale, hit_center_x * scale);
            assert_near(glyph_center_y * scale, hit_center_y * scale);
            assert_near(hit_extent, expected_hit_extent);
            assert_near(hit_extent * scale, expected_hit_extent * scale);
            assert_near(glyph_extent, expected_dip_extent);
            assert_near(glyph_extent * scale, expected_physical_extent);
            assert!(glyph_extent < hit_extent);
            assert!(glyph_extent < hit_target.bottom - hit_target.top);
        }
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < f32::EPSILON);
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.001);
    }
}
