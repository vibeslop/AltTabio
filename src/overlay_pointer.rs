//! Pointer interaction with the overlay's task rows, close button and query field.

use crate::close_button::CloseButtonVisualState;
use crate::filter_feedback::FilterPress;
use crate::overlay_layout::layout_scale;
use crate::switcher::{Switcher, WindowTarget};
use crate::task_list_hit::TaskListHit;
use crate::window_command::WindowCommand;

/// A button release must still point at the window that received the press, even if a refresh
/// moved another task into its row or a query was cleared during the gesture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OverlayPress {
    Filter(FilterPress),
    Task(WindowTarget),
}

impl OverlayPress {
    #[must_use]
    pub fn task(switcher: &Switcher, hit: Option<TaskListHit>) -> Option<Self> {
        let TaskListHit::Task(position) = hit? else {
            return None;
        };
        switcher
            .target_at_visible_position(position)
            .map(Self::Task)
    }

    #[must_use]
    pub fn released_task(self, switcher: &Switcher, hit: Option<TaskListHit>) -> Option<usize> {
        let hit = hit?;
        (Self::task(switcher, Some(hit)) == Some(self)).then_some(hit.position())
    }
}

/// Wheel input owns selection until the pointer moves at least four logical pixels.
#[derive(Default)]
pub struct HoverSelection {
    previous: Option<(i32, i32)>,
    wheel_anchor: Option<(i32, i32)>,
}

impl HoverSelection {
    pub fn reset(&mut self, position: Option<(i32, i32)>) {
        self.previous = position;
        self.wheel_anchor = None;
    }

    pub fn after_wheel(&mut self, position: (i32, i32)) {
        self.previous = Some(position);
        self.wheel_anchor = Some(position);
    }

    /// Tiny movements after scrolling must not retarget the row now under the pointer.
    #[must_use]
    pub fn pointer_moved(&mut self, position: (i32, i32), window_dpi: u32) -> bool {
        let moved = self.previous.is_some_and(|previous| previous != position);
        self.previous = Some(position);
        if let Some(anchor) = self.wheel_anchor {
            let dx = f64::from(position.0) - f64::from(anchor.0);
            let dy = f64::from(position.1) - f64::from(anchor.1);
            if dx.hypot(dy) < 4.0 * f64::from(layout_scale(window_dpi)) {
                return false;
            }
            self.wheel_anchor = None;
        }
        moved
    }
}

/// A close press must still refer to the same window and process when the button is released.
#[derive(Default)]
pub struct CloseButtonInteraction {
    pointer_in_list: bool,
    hovered_target: Option<WindowTarget>,
    pressed_target: Option<WindowTarget>,
}

impl CloseButtonInteraction {
    #[must_use]
    pub fn visual_state(
        &self,
        selected_target: Option<WindowTarget>,
    ) -> Option<CloseButtonVisualState> {
        let selected_target = selected_target.filter(|_| self.pointer_in_list)?;
        if self.pressed_target == Some(selected_target)
            && self.hovered_target == Some(selected_target)
        {
            Some(CloseButtonVisualState::Pressed)
        } else if self.hovered_target == Some(selected_target) {
            Some(CloseButtonVisualState::Hovered)
        } else {
            Some(CloseButtonVisualState::Normal)
        }
    }

    /// Returns whether entering or leaving the pane changed the button's visibility.
    pub fn update_pointer_in_list(&mut self, in_list: bool) -> bool {
        let changed = self.pointer_in_list != in_list;
        self.pointer_in_list = in_list;
        if !in_list {
            self.hovered_target = None;
        }
        changed
    }

    /// Returns whether the hover changed and the button needs a redraw.
    pub fn update_hover(&mut self, target: Option<WindowTarget>) -> bool {
        if self.hovered_target == target {
            return false;
        }
        self.hovered_target = target;
        true
    }

    pub fn press(&mut self, target: WindowTarget) {
        self.pointer_in_list = true;
        self.hovered_target = Some(target);
        self.pressed_target = Some(target);
    }

    pub fn release(&mut self, target: Option<WindowTarget>) -> Option<WindowCommand> {
        let pressed_target = self.pressed_target.take();
        self.hovered_target = target;
        (pressed_target.is_some() && pressed_target == target).then_some(WindowCommand::Close)
    }

    pub fn cancel_press(&mut self) -> bool {
        self.pressed_target.take().is_some()
    }

    #[must_use]
    pub const fn is_pressed(&self) -> bool {
        self.pressed_target.is_some()
    }

    pub fn reset(&mut self) {
        self.pointer_in_list = false;
        self.hovered_target = None;
        self.pressed_target = None;
    }
}

/// Returns whether hovering moved the selection, so resting on one row does not redraw.
pub fn select_hovered_position(switcher: &mut Switcher, position: usize) -> bool {
    let previous = switcher.selected_visible_index();
    switcher.select_visible_position(position) && switcher.selected_visible_index() != previous
}

#[must_use]
pub fn close_target_for_hit(switcher: &Switcher, hit: Option<TaskListHit>) -> Option<WindowTarget> {
    let TaskListHit::CloseButton(position) = hit? else {
        return None;
    };
    let selected_position = switcher.selected_visible_index()?.checked_add(1)?;
    if position != selected_position {
        return None;
    }
    switcher.selected_target()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::switcher::SwitchTask;

    #[test]
    fn release_must_match_the_pressed_window_across_refreshes() {
        use crate::process_identity::ProcessIdentity;
        let mut switcher = Switcher::default();
        let first = SwitchTask::new(1, 10, "Alpha", "editor")
            .with_process_identity(ProcessIdentity::new(17, 100));
        let second = SwitchTask::new(2, 20, "Beta", "browser");
        switcher.refresh_tasks([first.clone(), second.clone()]);
        let row = Some(TaskListHit::Task(1));
        let Some(press) = OverlayPress::task(&switcher, row) else {
            panic!("first row must be clickable");
        };
        assert_eq!(press.released_task(&switcher, row), Some(1));
        assert_eq!(
            press.released_task(&switcher, Some(TaskListHit::Task(2))),
            None
        );
        assert_eq!(
            press.released_task(&switcher, Some(TaskListHit::CloseButton(1))),
            None
        );
        assert_eq!(press.released_task(&switcher, None), None);
        assert_eq!(
            OverlayPress::Filter(FilterPress::Clear).released_task(&switcher, row),
            None
        );
        switcher.refresh_tasks([second, first.clone()]);
        assert_eq!(press.released_task(&switcher, row), None);
        switcher.refresh_tasks([first.with_process_identity(ProcessIdentity::new(17, 200))]);
        assert_eq!(press.released_task(&switcher, row), None);
    }

    #[test]
    fn wheel_blocks_stationary_and_jittering_hover_until_deliberate_motion() {
        for dpi in [96, 120, 144, 192] {
            let mut hover = HoverSelection::default();
            hover.reset(Some((-500, 100)));
            assert!(!hover.pointer_moved((-500, 100), dpi));
            assert!(hover.pointer_moved((-499, 100), dpi));
            hover.after_wheel((-500, 100));
            for point in [(-500, 100), (-499, 100), (-500, 102), (-502, 101)] {
                assert!(!hover.pointer_moved(point, dpi));
            }
            assert!(hover.pointer_moved((-480, 100), dpi));
            assert!(hover.pointer_moved((-479, 100), dpi));
            assert!(!hover.pointer_moved((-479, 100), dpi));
        }
    }

    #[test]
    fn every_wheel_event_reanchors_hover_including_partial_notches() {
        let mut hover = HoverSelection::default();
        hover.after_wheel((100, 100));
        assert!(!hover.pointer_moved((102, 100), 96));
        hover.after_wheel((102, 100));
        assert!(!hover.pointer_moved((104, 100), 96));
        assert!(hover.pointer_moved((106, 100), 96));
        hover.after_wheel((106, 100));
        hover.reset(Some((106, 100)));
        assert!(hover.pointer_moved((107, 100), 96));
    }

    fn target(handle: isize) -> WindowTarget {
        WindowTarget::from_task(&SwitchTask::new(1, handle, "", ""))
    }

    #[test]
    fn close_hit_resolves_only_for_the_current_selected_window() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(vec![
            SwitchTask::new(1, 10, "First", "first"),
            SwitchTask::new(2, 20, "Second", "second"),
        ]);

        assert_eq!(
            close_target_for_hit(&switcher, Some(TaskListHit::CloseButton(1))),
            Some(target(10))
        );
        assert_eq!(
            close_target_for_hit(&switcher, Some(TaskListHit::CloseButton(2))),
            None
        );
        assert_eq!(
            close_target_for_hit(&switcher, Some(TaskListHit::Task(1))),
            None
        );
    }

    #[test]
    fn closing_a_window_cannot_follow_a_reused_handle_to_a_new_process() {
        use crate::process_identity::ProcessIdentity;
        let task = |started| {
            SwitchTask::new(1, 10, "First", "first")
                .with_process_identity(ProcessIdentity::new(17, started))
        };
        let mut switcher = Switcher::default();
        switcher.set_tasks([task(100)]);
        let hit = Some(TaskListHit::CloseButton(1));
        let Some(pressed) = close_target_for_hit(&switcher, hit) else {
            panic!("the selected row has a close button");
        };
        let mut interaction = CloseButtonInteraction::default();
        interaction.press(pressed);

        switcher.refresh_tasks([task(200)]);
        let released = close_target_for_hit(&switcher, hit);
        assert!(released.is_some());
        assert_eq!(interaction.release(released), None);
    }

    #[test]
    fn hover_selection_requests_redraw_only_when_the_item_changes() {
        let mut switcher = Switcher::default();
        switcher.set_tasks(vec![
            SwitchTask::new(1, 10, "First", "first"),
            SwitchTask::new(2, 20, "Second", "second"),
        ]);

        for _ in 0..1_000 {
            assert!(!select_hovered_position(&mut switcher, 1));
        }
        assert!(select_hovered_position(&mut switcher, 2));
        for _ in 0..1_000 {
            assert!(!select_hovered_position(&mut switcher, 2));
        }
        assert!(!select_hovered_position(&mut switcher, 3));
    }

    #[test]
    fn close_button_visual_state_tracks_hover_press_and_leave() {
        let mut interaction = CloseButtonInteraction::default();

        assert_eq!(interaction.visual_state(Some(target(10))), None);
        assert!(interaction.update_pointer_in_list(true));
        assert_eq!(
            interaction.visual_state(Some(target(10))),
            Some(CloseButtonVisualState::Normal)
        );
        assert!(interaction.update_hover(Some(target(10))));
        assert_eq!(
            interaction.visual_state(Some(target(10))),
            Some(CloseButtonVisualState::Hovered)
        );
        interaction.press(target(10));
        assert_eq!(
            interaction.visual_state(Some(target(10))),
            Some(CloseButtonVisualState::Pressed)
        );
        assert!(interaction.update_hover(None));
        assert_eq!(
            interaction.visual_state(Some(target(10))),
            Some(CloseButtonVisualState::Normal)
        );
        assert!(interaction.cancel_press());
        assert!(interaction.update_pointer_in_list(false));
        assert_eq!(interaction.visual_state(Some(target(10))), None);
    }

    #[test]
    fn leaving_the_list_hides_the_button_and_reentry_does_not_restore_a_stale_highlight() {
        let mut interaction = CloseButtonInteraction::default();
        interaction.press(target(10));
        assert!(interaction.update_pointer_in_list(false));
        assert_eq!(interaction.visual_state(Some(target(10))), None);
        assert_eq!(interaction.release(None), None);

        assert!(interaction.update_pointer_in_list(true));
        assert_eq!(
            interaction.visual_state(Some(target(20))),
            Some(CloseButtonVisualState::Normal)
        );
        assert!(!interaction.update_pointer_in_list(true));
        assert_eq!(interaction.visual_state(None), None);

        interaction.reset();
        assert_eq!(interaction.visual_state(Some(target(20))), None);
    }

    #[test]
    fn close_button_release_emits_only_the_existing_safe_close_command() {
        let mut interaction = CloseButtonInteraction::default();
        interaction.press(target(10));

        assert_eq!(
            interaction.release(Some(target(10))),
            Some(WindowCommand::Close)
        );
        assert!(!interaction.is_pressed());

        interaction.press(target(10));
        assert_eq!(interaction.release(None), None);

        interaction.press(target(10));
        assert_eq!(interaction.release(Some(target(20))), None);
    }
}
