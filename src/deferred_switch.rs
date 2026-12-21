//! Retain a switch gesture while the shell dismisses its foreground menu.

use crate::input::InputAction;
use std::time::Duration;

const MAX_ACTIONS: usize = 32;
const FOCUS_SETTLE_TIME: Duration = Duration::from_millis(32);
const RETRY_AFTER: Duration = Duration::from_millis(150);
const TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug, PartialEq)]
pub enum DeferredSwitchPoll {
    Wait,
    RetryDismissal,
    Ready(Vec<InputAction>),
    Cancel,
}

pub struct DeferredSwitch {
    actions: Vec<InputAction>,
    shell_released_at: Option<Duration>,
    retried: bool,
    cancelled: bool,
}

impl DeferredSwitch {
    #[must_use]
    pub fn pending_openings(&self) -> usize {
        self.actions
            .iter()
            .filter(|action| {
                matches!(
                    action,
                    InputAction::Switch(_) | InputAction::MouseWheel(_, _)
                )
            })
            .count()
    }

    #[must_use]
    pub fn new(first: InputAction) -> Self {
        Self {
            actions: vec![first],
            shell_released_at: None,
            retried: false,
            cancelled: false,
        }
    }

    /// False cancels the pending opening, including a Windows-key or Escape dismissal.
    #[must_use]
    pub fn push(&mut self, action: InputAction) -> bool {
        if self.cancelled
            || action == InputAction::DismissOverlay
            || self.actions.len() == MAX_ACTIONS
        {
            self.actions.clear();
            self.cancelled = true;
            return false;
        }
        self.actions.push(action);
        true
    }

    /// Display and navigate immediately, but preserve ordering once an action needs focus.
    pub fn take_preview_actions(&mut self) -> Vec<InputAction> {
        let count = self
            .actions
            .iter()
            .take_while(|action| {
                matches!(
                    action,
                    InputAction::Switch(_)
                        | InputAction::CycleSelection(_)
                        | InputAction::SearchNavigation { .. }
                        | InputAction::MouseWheel(_, _)
                        | InputAction::OverlayWheel(_, _)
                        | InputAction::Navigate(_)
                        | InputAction::SelectFirst
                        | InputAction::SelectLast
                        | InputAction::AppendSearchCharacter(_)
                        | InputAction::BackspaceSearch
                )
            })
            .count();
        self.actions.drain(..count).collect()
    }

    /// Start and Search can briefly restore the previous app after disappearing.
    /// Timer messages can arrive close together, so measure how long focus has
    /// stayed away before focusing the preview or activating a selection.
    #[must_use]
    pub fn poll(&mut self, shell_has_focus: bool, elapsed: Duration) -> DeferredSwitchPoll {
        if self.cancelled || elapsed >= TIMEOUT {
            self.actions.clear();
            self.cancelled = true;
            return DeferredSwitchPoll::Cancel;
        }
        if !shell_has_focus {
            let released_at = *self.shell_released_at.get_or_insert(elapsed);
            if elapsed.saturating_sub(released_at) < FOCUS_SETTLE_TIME {
                return DeferredSwitchPoll::Wait;
            }
            return DeferredSwitchPoll::Ready(core::mem::take(&mut self.actions));
        }
        self.shell_released_at = None;
        if !self.retried && elapsed >= RETRY_AFTER {
            self.retried = true;
            DeferredSwitchPoll::RetryDismissal
        } else {
            DeferredSwitchPoll::Wait
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::switcher::{SwitchTask, SwitcherEffect, SwitcherSession, SwitcherSessionSettings};

    fn release_shell_focus(deferred: &mut DeferredSwitch) -> Vec<InputAction> {
        assert_eq!(
            deferred.poll(false, Duration::from_millis(16)),
            DeferredSwitchPoll::Wait
        );
        let DeferredSwitchPoll::Ready(actions) = deferred.poll(false, Duration::from_millis(48))
        else {
            panic!("queued input must resume after the shell releases focus");
        };
        actions
    }

    #[test]
    fn preview_waits_for_stable_focus_even_when_polls_arrive_together() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert_eq!(deferred.take_preview_actions(), [InputAction::Switch(1)]);
        for (elapsed, shell_has_focus) in [
            (16, false),
            (17, false),
            (32, true),
            (48, false),
            (79, false),
        ] {
            assert_eq!(
                deferred.poll(shell_has_focus, Duration::from_millis(elapsed)),
                DeferredSwitchPoll::Wait
            );
        }
        assert_eq!(
            deferred.poll(false, Duration::from_millis(80)),
            DeferredSwitchPoll::Ready(Vec::new())
        );
    }

    #[test]
    fn release_during_the_focus_transition_still_completes_the_switch() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert_eq!(deferred.take_preview_actions(), [InputAction::Switch(1)]);
        assert_eq!(
            deferred.poll(false, Duration::from_millis(16)),
            DeferredSwitchPoll::Wait
        );
        assert!(deferred.push(InputAction::AltReleased));
        assert_eq!(
            deferred.poll(false, Duration::from_millis(32)),
            DeferredSwitchPoll::Wait
        );
        assert_eq!(
            deferred.poll(false, Duration::from_millis(48)),
            DeferredSwitchPoll::Ready(vec![InputAction::AltReleased])
        );
    }

    #[test]
    fn ordinary_wheel_previews_only_before_a_focus_dependent_action() {
        let mut deferred = DeferredSwitch::new(InputAction::MouseWheel(1, (0, 0)));
        assert!(deferred.push(InputAction::OverlayWheel(-120, (0, 0))));
        assert!(deferred.push(InputAction::MouseWheelReleased));
        assert!(deferred.push(InputAction::OverlayWheel(-120, (0, 0))));
        assert_eq!(
            deferred.take_preview_actions(),
            [
                InputAction::MouseWheel(1, (0, 0)),
                InputAction::OverlayWheel(-120, (0, 0))
            ]
        );
        assert!(deferred.take_preview_actions().is_empty());
        assert_eq!(
            release_shell_focus(&mut deferred),
            [
                InputAction::MouseWheelReleased,
                InputAction::OverlayWheel(-120, (0, 0))
            ]
        );
    }

    #[test]
    fn preview_cycles_before_shell_releases_focus_but_activation_waits() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        for action in deferred.take_preview_actions() {
            let SwitcherEffect::Open { selection_delta } = session.handle_input(action) else {
                panic!("the first Tab must open before shell dismissal finishes");
            };
            session.open(
                [
                    SwitchTask::new(1, 10, "First", "first"),
                    SwitchTask::new(2, 20, "Second", "second"),
                    SwitchTask::new(3, 30, "Third", "third"),
                ],
                selection_delta,
            );
        }
        assert!(session.is_visible());
        assert!(deferred.push(InputAction::Switch(-1)));
        for action in deferred.take_preview_actions() {
            assert_eq!(session.handle_input(action), SwitcherEffect::Redraw);
        }
        assert_eq!(
            session
                .switcher()
                .selected_task()
                .map(|task| task.window_handle),
            Some(10)
        );
        assert_eq!(
            deferred.poll(true, Duration::ZERO),
            DeferredSwitchPoll::Wait
        );
        assert!(deferred.push(InputAction::AltReleased));
        assert!(deferred.take_preview_actions().is_empty());
        assert!(session.is_visible());
        let actions = release_shell_focus(&mut deferred);
        assert_eq!(actions, [InputAction::AltReleased]);
        assert_eq!(
            session.handle_input(actions[0]),
            SwitcherEffect::Activate(10)
        );
    }

    #[test]
    fn preview_preserves_order_after_release_and_cancels_without_replay() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert!(deferred.push(InputAction::AltReleased));
        assert!(deferred.push(InputAction::Switch(-1)));
        assert_eq!(deferred.take_preview_actions(), [InputAction::Switch(1)]);
        assert!(deferred.take_preview_actions().is_empty());
        assert_eq!(
            deferred.poll(false, Duration::from_millis(16)),
            DeferredSwitchPoll::Wait
        );
        assert!(!deferred.push(InputAction::DismissOverlay));
        assert!(deferred.take_preview_actions().is_empty());
        assert_eq!(
            deferred.poll(false, Duration::from_millis(32)),
            DeferredSwitchPoll::Cancel
        );
    }

    #[test]
    fn quick_release_and_reverse_cycles_survive_shell_dismissal() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert!(deferred.push(InputAction::Switch(1)));
        assert!(deferred.push(InputAction::Switch(-1)));
        assert!(deferred.push(InputAction::AltReleased));
        assert_eq!(
            deferred.poll(true, Duration::ZERO),
            DeferredSwitchPoll::Wait
        );
        let actions = release_shell_focus(&mut deferred);
        let mut session = SwitcherSession::new(SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        });
        let mut activation = None;
        for action in actions {
            match session.handle_input(action) {
                SwitcherEffect::Open { selection_delta } => session.open(
                    [
                        SwitchTask::new(1, 10, "First", "first"),
                        SwitchTask::new(2, 20, "Second", "second"),
                        SwitchTask::new(3, 30, "Third", "third"),
                    ],
                    selection_delta,
                ),
                SwitcherEffect::Activate(target) => activation = Some(target),
                SwitcherEffect::Redraw => {}
                effect => panic!("unexpected effect: {effect:?}"),
            }
        }
        assert_eq!(activation, Some(20));
        assert!(!session.is_visible());
    }

    #[test]
    fn cancellation_never_reopens_a_queued_gesture() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert!(!deferred.push(InputAction::DismissOverlay));
        assert_eq!(
            deferred.poll(false, Duration::ZERO),
            DeferredSwitchPoll::Cancel
        );
    }

    #[test]
    fn shell_timeout_and_input_backlog_are_bounded() {
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        assert_eq!(
            deferred.poll(true, RETRY_AFTER),
            DeferredSwitchPoll::RetryDismissal
        );
        assert_eq!(deferred.poll(true, RETRY_AFTER), DeferredSwitchPoll::Wait);
        assert_eq!(deferred.poll(true, TIMEOUT), DeferredSwitchPoll::Cancel);
        assert_eq!(deferred.poll(false, TIMEOUT), DeferredSwitchPoll::Cancel);
        let mut deferred = DeferredSwitch::new(InputAction::Switch(1));
        for _ in 1..MAX_ACTIONS {
            assert!(deferred.push(InputAction::Switch(1)));
        }
        assert!(!deferred.push(InputAction::AltReleased));
        assert_eq!(
            deferred.poll(false, Duration::ZERO),
            DeferredSwitchPoll::Cancel
        );
    }
}
