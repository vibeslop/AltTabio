//! Which row of the overlay's task list, or which close button, a point lands on.

use crate::overlay_layout::{ListStyle, LogicalRect, OverlayLayout};
use crate::switcher::{Switcher, WheelBehavior};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TaskListHit {
    Task(usize),
    CloseButton(usize),
}

impl TaskListHit {
    #[must_use]
    pub const fn position(self) -> usize {
        match self {
            Self::Task(position) | Self::CloseButton(position) => position,
        }
    }
}

/// The whole left pane, including row gaps and padding up to the preview divider.
#[must_use]
pub fn pointer_in_list_pixels(
    client_pixels: (i32, i32),
    point_pixels: (i32, i32),
    window_dpi: u32,
    style: ListStyle,
) -> bool {
    pane_contains(client_pixels, point_pixels, window_dpi, style, false)
}

/// Keep window controls out of the way while the user edits or clears a query.
#[must_use]
pub fn pointer_in_rows_pixels(
    client_pixels: (i32, i32),
    point_pixels: (i32, i32),
    window_dpi: u32,
    style: ListStyle,
) -> bool {
    pane_contains(client_pixels, point_pixels, window_dpi, style, true)
}

#[allow(
    clippy::cast_precision_loss,
    reason = "Win32 client coordinates and DPI values are small integers represented as f32"
)]
fn pane_contains(
    client_pixels: (i32, i32),
    point_pixels: (i32, i32),
    window_dpi: u32,
    style: ListStyle,
    rows_only: bool,
) -> bool {
    let layout = style.resolve(window_dpi, client_pixels);
    let scale = layout.scale();
    LogicalRect {
        left: 0.0,
        top: if rows_only { layout.list_top() } else { 0.0 },
        right: (layout.list_width(client_pixels.0 as f32 / scale, scale) + layout.outer_padding)
            .min(client_pixels.0 as f32 / scale),
        bottom: client_pixels.1 as f32 / scale,
    }
    .contains(point_pixels.0 as f32 / scale, point_pixels.1 as f32 / scale)
}

/// The list scrolls; every other pointer location navigates the selected window.
#[must_use]
pub fn wheel_behavior_at_pixels(
    client_pixels: (i32, i32),
    point_pixels: (i32, i32),
    window_dpi: u32,
    style: ListStyle,
) -> WheelBehavior {
    if pointer_in_list_pixels(client_pixels, point_pixels, window_dpi, style) {
        WheelBehavior::ScrollList
    } else {
        WheelBehavior::SelectWindow
    }
}

#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "Win32 client coordinates and DPI values are small integers represented as f32"
)]
pub fn hit_test_pixels(
    switcher: &mut Switcher,
    client_pixels: (i32, i32),
    point_pixels: (i32, i32),
    window_dpi: u32,
    style: ListStyle,
) -> Option<TaskListHit> {
    let layout = style.resolve(window_dpi, client_pixels);
    let scale = layout.scale();
    let layout = layout.for_tasks(switcher.task_count(), client_pixels.1);
    let logical_scale = 1.0 / scale;
    hit_test_at_scale(
        switcher,
        client_pixels.0 as f32 * logical_scale,
        client_pixels.1 as f32 * logical_scale,
        point_pixels.0 as f32 * logical_scale,
        point_pixels.1 as f32 * logical_scale,
        layout,
    )
}

fn hit_test_at_scale(
    switcher: &mut Switcher,
    client_width: f32,
    client_height: f32,
    x: f32,
    y: f32,
    layout: OverlayLayout,
) -> Option<TaskListHit> {
    let scale = layout.scale();
    let list_width = layout.list_width(client_width, scale);
    if x < layout.outer_padding || x >= list_width || y < layout.list_top() {
        return None;
    }

    let visible_rows = layout.visible_row_count(client_height);
    let start = switcher.visible_range(visible_rows).start;
    let row = layout.visible_row_at(client_height, y)?;
    let position = start + row + 1;
    if position > switcher.visible_task_count() {
        return None;
    }
    switcher.pin_visible_range(visible_rows);

    let selected_position = switcher.selected_visible_index().map(|index| index + 1);
    if selected_position == Some(position)
        && layout
            .row_controls(
                layout.row_bounds(row, list_width),
                row + 1,
                switcher.filter(),
            )
            .1
            .contains(x, y)
    {
        Some(TaskListHit::CloseButton(position))
    } else {
        Some(TaskListHit::Task(position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay_layout::{for_compact_list, layout_scale};
    use crate::switcher::SwitchTask;
    use TaskListHit::{CloseButton, Task};
    fn style(compact: bool) -> ListStyle {
        ListStyle {
            numbers: false,
            compact,
            search: true,
            preview: true,
            scale: crate::settings::ListScale::Normal,
        }
    }

    #[test]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the fixed test client and its pane boundaries fit inside i32"
    )]
    fn pane_hover_includes_gaps_and_padding_but_excludes_the_preview_and_outside() {
        for compact in [false, true] {
            for dpi in [96, 120, 144, 192] {
                let client = (1_200, 900);
                let scale = layout_scale(dpi);
                let layout = for_compact_list(compact);
                let divider = ((layout.list_width(1_200.0 / scale, scale) + layout.outer_padding)
                    * scale)
                    .ceil() as i32;
                let gap_y = ((layout.list_top() + layout.row_height + 0.5) * scale) as i32;
                for point in [(0, 0), (20, gap_y), (divider - 1, 899), (20, 899)] {
                    assert!(pointer_in_list_pixels(client, point, dpi, style(compact)));
                    assert_eq!(
                        wheel_behavior_at_pixels(client, point, dpi, style(compact)),
                        WheelBehavior::ScrollList
                    );
                }
                for point in [(divider, 20), (1_199, 899)] {
                    assert_eq!(
                        wheel_behavior_at_pixels(client, point, dpi, style(compact)),
                        WheelBehavior::SelectWindow
                    );
                }
                for point in [(-1, 20), (20, -1), (1_200, 20), (20, 900)] {
                    assert_eq!(
                        wheel_behavior_at_pixels(client, point, dpi, style(compact)),
                        WheelBehavior::SelectWindow
                    );
                }
                for point in [(-1, 20), (20, -1), (divider, 20), (1_200, 20), (20, 900)] {
                    assert!(!pointer_in_list_pixels(client, point, dpi, style(compact)));
                }
            }
        }
    }

    #[test]
    fn search_header_scrolls_the_list_without_revealing_the_window_close_button() {
        let client = (1136, 468);
        for compact in [true, false] {
            for dpi in [96, 120, 144, 192] {
                for scale in crate::settings::ListScale::ALL {
                    let style = ListStyle {
                        scale,
                        ..style(compact)
                    };
                    let query = (60, 40);
                    assert!(!pointer_in_rows_pixels(client, query, dpi, style));
                    assert_eq!(
                        wheel_behavior_at_pixels(client, query, dpi, style),
                        WheelBehavior::ScrollList
                    );
                    assert!(pointer_in_rows_pixels(client, (60, 240), dpi, style));
                    assert!(!pointer_in_rows_pixels(client, (1000, 240), dpi, style));
                }
            }
        }
    }

    fn hit_test_task_list(
        switcher: &mut Switcher,
        client_width: f32,
        client_height: f32,
        x: f32,
        y: f32,
        compact_list: bool,
    ) -> Option<TaskListHit> {
        hit_test_at_scale(
            switcher,
            client_width,
            client_height,
            x,
            y,
            for_compact_list(compact_list),
        )
    }

    #[test]
    fn double_size_moves_the_wheel_boundary_and_hits_the_drawn_row_and_close_button() {
        let style = ListStyle {
            numbers: false,
            compact: true,
            search: true,
            preview: true,
            scale: crate::settings::ListScale::Double,
        };
        let mut switcher = switcher_with_tasks(12);
        let client = (1200, 645);
        assert_eq!(
            wheel_behavior_at_pixels(client, (650, 200), 96, style),
            WheelBehavior::ScrollList
        );
        assert_eq!(
            wheel_behavior_at_pixels(client, (670, 200), 96, style),
            WheelBehavior::SelectWindow
        );
        for (point, expected) in [
            ((600, 172), Some(CloseButton(1))),
            ((300, 172), Some(Task(1))),
            ((300, 218), None),
            ((300, 264), Some(Task(2))),
            ((300, 630), None),
        ] {
            assert_eq!(
                hit_test_pixels(&mut switcher, client, point, 96, style),
                expected,
                "{point:?}"
            );
        }
    }

    #[test]
    fn hovering_never_turns_a_shortcut_into_a_close_target() {
        let style = crate::settings::Settings::default().list_style();
        let mut switcher = switcher_with_tasks(15);
        assert!(switcher.select_visible_position(12));
        let start = switcher.visible_range(6).start;
        let y = 95 + i32::try_from(11 - start).unwrap_or_default() * 66;
        let mut hit = |x| hit_test_pixels(&mut switcher, (1136, 468), (x, y), 96, style);
        for x in 455..476 {
            assert_eq!(hit(x), Some(Task(12)));
        }
        assert_eq!(hit(432), Some(CloseButton(12)));
    }

    #[test]
    fn hit_test_prioritizes_only_the_selected_rows_close_button() {
        let mut switcher = switcher_with_tasks(3);

        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 600.0, 365.0, 95.0, false),
            Some(TaskListHit::CloseButton(1))
        );
        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 600.0, 315.0, 95.0, false),
            Some(TaskListHit::Task(1))
        );
        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 600.0, 365.0, 161.0, false),
            Some(TaskListHit::Task(2))
        );
        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 600.0, 365.0, 128.0, false),
            None
        );

        assert!(switcher.select_visible_position(2));
        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 600.0, 365.0, 161.0, false),
            Some(TaskListHit::CloseButton(2))
        );
    }

    #[test]
    fn hit_test_keeps_the_scrolled_selected_close_button_on_its_visible_row() {
        let mut switcher = switcher_with_tasks(10);
        assert!(switcher.select_visible_position(8));

        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 210.0, 365.0, 161.0, false),
            Some(TaskListHit::CloseButton(8))
        );
        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 210.0, 365.0, 95.0, false),
            Some(TaskListHit::Task(7))
        );
    }

    #[test]
    fn hover_selection_does_not_move_the_task_under_a_stationary_cursor() {
        let mut switcher = switcher_with_tasks(10);
        assert!(switcher.select_visible_position(8));

        let hit = hit_test_task_list(&mut switcher, 900.0, 210.0, 315.0, 95.0, false);
        assert_eq!(hit, Some(TaskListHit::Task(7)));
        assert!(hit.is_some_and(|hit| switcher.select_visible_position(hit.position())));

        assert_eq!(
            hit_test_task_list(&mut switcher, 900.0, 210.0, 315.0, 95.0, false),
            Some(TaskListHit::Task(7))
        );
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "screen coordinates are bounded"
    )]
    fn drawn_rows_match_hits_across_search_density_zoom_and_fractional_dpi() {
        for dpi in [96, 120, 144, 168, 192] {
            for scale in crate::settings::ListScale::ALL {
                for compact in [true, false] {
                    for count in [5, 6, 15, 30] {
                        for search in [false, true] {
                            let style = ListStyle {
                                numbers: false,
                                compact,
                                scale,
                                search,
                                preview: true,
                            };
                            let client = (1420, 585);
                            let layout = style.resolve(dpi, client).for_tasks(count, client.1);
                            let zoom = layout.scale();
                            let width = layout.list_width(client.0 as f32 / zoom, zoom);
                            let mut switcher = switcher_with_tasks(count);
                            if search {
                                switcher.append_filter_character('t');
                            }
                            assert!(switcher.select_visible_position(count));
                            let range = switcher.visible_range(layout.visible_rows(client.1));
                            assert!(range.contains(&(count - 1)));
                            for (index, position) in range.enumerate() {
                                let row = layout.row_bounds(index, width);
                                let close = layout.close_button_bounds(row);
                                let y = (f32::midpoint(row.top, row.bottom) * zoom) as i32;
                                let x = (f32::midpoint(close.left, close.right) * zoom) as i32;
                                let mut hit = |x, y| {
                                    hit_test_pixels(&mut switcher, client, (x, y), dpi, style)
                                };
                                assert_eq!(hit(110, y), Some(Task(position + 1)));
                                let expected = if position + 1 == count {
                                    CloseButton(count)
                                } else {
                                    Task(position + 1)
                                };
                                assert_eq!(hit(x, y), Some(expected));
                                assert_eq!(hit(x, (row.bottom * zoom).ceil() as i32), None);
                                if search {
                                    assert_eq!(hit(x, (32.0 * zoom) as i32), None);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn mouse_hit_pins_viewport_until_keyboard_navigation_recenters() {
        let mut switcher = switcher_with_tasks(10);
        assert!(switcher.select_visible_position(8));
        assert_eq!(switcher.visible_range(2), 6..8);

        let hit = hit_test_task_list(&mut switcher, 900.0, 210.0, 315.0, 95.0, false);
        assert_eq!(hit, Some(TaskListHit::Task(7)));
        assert!(hit.is_some_and(|hit| switcher.select_visible_position(hit.position())));
        assert_eq!(switcher.visible_range(2), 6..8);

        switcher.select_bounded(-1);
        assert_eq!(switcher.visible_range(2), 4..6);
    }

    #[test]
    fn first_and_last_selection_stay_inside_the_rendered_range() {
        let mut switcher = switcher_with_tasks(10);
        let visible_rows = 3;

        switcher.select_first();
        let first_range = switcher.visible_range(visible_rows);
        assert!(first_range.contains(&switcher.selected_visible_index().unwrap_or_default()));

        switcher.select_last();
        let last_range = switcher.visible_range(visible_rows);
        assert!(last_range.contains(&switcher.selected_visible_index().unwrap_or_default()));
    }

    fn switcher_with_tasks(count: usize) -> Switcher {
        let mut switcher = Switcher::default();
        switcher.set_tasks((1..=count).map(|number| {
            let title = format!("Task {number}");
            SwitchTask::new(
                number,
                isize::try_from(number).unwrap_or_default(),
                &title,
                "app",
            )
        }));
        switcher
    }
}
