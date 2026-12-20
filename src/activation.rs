//! Which window takes activation when the user picks a task, and how foreground ownership is
//! acquired without flashing taskbar buttons or blocking on hung threads.

/// The owned popup the user last worked in, such as a modal dialog, takes activation in place of
/// its owner. `W::default()` is the null window handle.
#[must_use]
pub fn activation_target<W: Copy + Default + PartialEq>(
    owner: W,
    popup: W,
    popup_is_visible: bool,
) -> W {
    if popup != W::default() && popup != owner && popup_is_visible {
        popup
    } else {
        owner
    }
}

/// Result of attempting foreground activation while temporarily holding Left Alt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AltActivationOutcome {
    /// The activation callback ran while Alt was held and returned whether foreground succeeded.
    Attempted(bool),
    /// Alt-key retry could not run, for example because a system modifier is already forwarded.
    Unavailable,
}

/// Platform operations needed to acquire foreground ownership for a window.
pub trait ForegroundAcquirer<W: Copy + Default + PartialEq> {
    fn current_foreground(&mut self) -> W;
    fn request_foreground(&mut self, window: W) -> bool;
    fn request_foreground_with_alt(&mut self, window: W) -> AltActivationOutcome;
    fn request_foreground_with_foreground_thread(&mut self, window: W) -> bool;
}

/// Acquires foreground ownership for `window` using bounded escalation:
/// direct request, held-and-masked Alt retry, then responsive foreground-thread attachment.
pub fn acquire_foreground<W: Copy + Default + PartialEq>(
    window: W,
    acquirer: &mut impl ForegroundAcquirer<W>,
) -> bool {
    if window == W::default() {
        return false;
    }
    if acquirer.current_foreground() == window {
        return true;
    }
    if acquirer.request_foreground(window) || acquirer.current_foreground() == window {
        return true;
    }
    if matches!(
        acquirer.request_foreground_with_alt(window),
        AltActivationOutcome::Attempted(true)
    ) || acquirer.current_foreground() == window
    {
        return true;
    }
    acquirer.request_foreground_with_foreground_thread(window)
        || acquirer.current_foreground() == window
}

/// Activates `target` while preventing taskbar flashing. When the visible overlay does not yet
/// hold foreground, foreground ownership is acquired on the overlay first so `SetForegroundWindow`
/// on `target` runs with foreground permission instead of flashing `target`'s taskbar button.
pub fn activate_target_window<W: Copy + Default + PartialEq>(
    overlay: W,
    overlay_visible: bool,
    target: W,
    target_minimized: bool,
    mut restore_target: impl FnMut(),
    acquirer: &mut impl ForegroundAcquirer<W>,
) -> bool {
    if target == W::default() {
        return false;
    }
    if !target_minimized && acquirer.current_foreground() == target {
        return true;
    }
    if overlay_visible && overlay != W::default() && overlay != target {
        let _overlay_acquired = acquire_foreground(overlay, acquirer);
    }
    if target_minimized {
        restore_target();
    }
    acquire_foreground(target, acquirer)
}

/// Only attach to a distinct, nonzero foreground thread that is never the activation target's
/// thread, so activating a hung target stays asynchronous.
#[must_use]
pub const fn can_attach_foreground_thread(
    current_thread: u32,
    foreground_thread: u32,
    target_thread: u32,
) -> bool {
    current_thread != 0
        && foreground_thread != 0
        && foreground_thread != current_thread
        && foreground_thread != target_thread
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Eq, PartialEq)]
    enum Step {
        Direct(isize),
        Alt(isize),
        ThreadAttach(isize),
        Restore(isize),
    }

    struct MockAcquirer {
        foreground: isize,
        direct_succeeds_when_foreground_is: Option<isize>,
        alt_outcome: AltActivationOutcome,
        alt_sets_foreground: bool,
        thread_attach_succeeds: bool,
        steps: Vec<Step>,
    }

    impl MockAcquirer {
        fn new(foreground: isize) -> Self {
            Self {
                foreground,
                direct_succeeds_when_foreground_is: None,
                alt_outcome: AltActivationOutcome::Attempted(false),
                alt_sets_foreground: false,
                thread_attach_succeeds: false,
                steps: Vec::new(),
            }
        }
    }

    impl ForegroundAcquirer<isize> for MockAcquirer {
        fn current_foreground(&mut self) -> isize {
            self.foreground
        }

        fn request_foreground(&mut self, window: isize) -> bool {
            self.steps.push(Step::Direct(window));
            let granted = self.direct_succeeds_when_foreground_is == Some(self.foreground);
            if granted {
                self.foreground = window;
            }
            granted
        }

        fn request_foreground_with_alt(&mut self, window: isize) -> AltActivationOutcome {
            self.steps.push(Step::Alt(window));
            if self.alt_sets_foreground
                || matches!(self.alt_outcome, AltActivationOutcome::Attempted(true))
            {
                self.foreground = window;
            }
            self.alt_outcome
        }

        fn request_foreground_with_foreground_thread(&mut self, window: isize) -> bool {
            self.steps.push(Step::ThreadAttach(window));
            if self.thread_attach_succeeds {
                self.foreground = window;
            }
            self.thread_attach_succeeds
        }
    }

    #[test]
    fn activation_targets_the_visible_last_active_owned_popup() {
        let owner = 100_isize;
        let popup = 200_isize;

        assert_eq!(activation_target(owner, popup, true), popup);
    }

    #[test]
    fn activation_keeps_the_owner_for_an_unusable_popup() {
        let owner = 100_isize;
        let popup = 200_isize;

        assert_eq!(activation_target(owner, popup, false), owner);
        assert_eq!(activation_target(owner, 0, true), owner);
        assert_eq!(activation_target(owner, owner, true), owner);
    }

    #[test]
    fn fast_switch_reacquires_overlay_foreground_before_touching_target() {
        let overlay = 10;
        let other = 20;
        let target = 30;
        let mut acquirer = MockAcquirer::new(other);
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);
        acquirer.alt_outcome = AltActivationOutcome::Attempted(true);

        assert!(activate_target_window(
            overlay,
            true,
            target,
            false,
            || {},
            &mut acquirer
        ));
        assert_eq!(
            acquirer.steps,
            [
                Step::Direct(overlay),
                Step::Alt(overlay),
                Step::Direct(target),
            ],
            "overlay must acquire foreground before SetForegroundWindow runs on target"
        );
        assert_eq!(acquirer.foreground, target);
    }

    #[test]
    fn forwarded_modifier_falls_through_to_foreground_thread_attachment() {
        let overlay = 10;
        let other = 20;
        let target = 30;
        let mut acquirer = MockAcquirer::new(other);
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);
        acquirer.alt_outcome = AltActivationOutcome::Unavailable;
        acquirer.thread_attach_succeeds = true;

        assert!(activate_target_window(
            overlay,
            true,
            target,
            false,
            || {},
            &mut acquirer
        ));
        assert_eq!(
            acquirer.steps,
            [
                Step::Direct(overlay),
                Step::Alt(overlay),
                Step::ThreadAttach(overlay),
                Step::Direct(target),
            ]
        );
        assert_eq!(acquirer.foreground, target);
    }

    #[test]
    fn owned_overlay_activates_target_directly_without_retries() {
        let overlay = 10;
        let target = 30;
        let mut acquirer = MockAcquirer::new(overlay);
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);

        assert!(activate_target_window(
            overlay,
            true,
            target,
            false,
            || {},
            &mut acquirer
        ));
        assert_eq!(acquirer.steps, [Step::Direct(target)]);
    }

    #[test]
    fn minimized_target_restores_after_overlay_acquires_foreground() {
        let overlay = 10;
        let other = 20;
        let target = 30;
        let mut acquirer = MockAcquirer::new(other);
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);
        acquirer.alt_outcome = AltActivationOutcome::Attempted(true);
        let mut restored = false;

        assert!(activate_target_window(
            overlay,
            true,
            target,
            true,
            || {
                restored = true;
            },
            &mut acquirer
        ));
        assert!(restored);
        assert_eq!(
            acquirer.steps,
            [
                Step::Direct(overlay),
                Step::Alt(overlay),
                Step::Direct(target),
            ]
        );
    }

    #[test]
    fn target_already_foreground_skips_activation_unless_minimized() {
        let overlay = 10;
        let target = 30;
        let mut acquirer = MockAcquirer::new(target);

        assert!(activate_target_window(
            overlay,
            true,
            target,
            false,
            || panic!("non-minimized foreground target must not restore"),
            &mut acquirer
        ));
        assert!(acquirer.steps.is_empty());

        let mut restored = false;
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);
        acquirer.alt_outcome = AltActivationOutcome::Attempted(true);
        assert!(activate_target_window(
            overlay,
            true,
            target,
            true,
            || restored = true,
            &mut acquirer
        ));
        assert!(restored);
        assert_eq!(acquirer.foreground, target);
    }

    #[test]
    fn hidden_overlay_escalates_directly_for_target() {
        let overlay = 10;
        let other = 20;
        let target = 30;
        let mut acquirer = MockAcquirer::new(other);
        acquirer.alt_outcome = AltActivationOutcome::Attempted(false);
        acquirer.thread_attach_succeeds = true;

        assert!(activate_target_window(
            overlay,
            false,
            target,
            false,
            || {},
            &mut acquirer
        ));
        assert_eq!(
            acquirer.steps,
            [
                Step::Direct(target),
                Step::Alt(target),
                Step::ThreadAttach(target),
            ]
        );
    }

    #[test]
    fn thread_attachment_never_joins_current_zero_or_target_threads() {
        assert!(can_attach_foreground_thread(10, 20, 30));
        assert!(can_attach_foreground_thread(10, 20, 10));
        assert!(!can_attach_foreground_thread(0, 20, 30));
        assert!(!can_attach_foreground_thread(10, 0, 30));
        assert!(!can_attach_foreground_thread(10, 10, 30));
        assert!(!can_attach_foreground_thread(10, 30, 30));
    }

    #[test]
    fn null_window_handles_fail_closed() {
        let mut acquirer = MockAcquirer::new(20);
        assert!(!acquire_foreground(0, &mut acquirer));
        assert!(!activate_target_window(
            10,
            true,
            0,
            false,
            || {},
            &mut acquirer
        ));
        assert!(acquirer.steps.is_empty());
    }

    #[test]
    fn restore_step_enum_variant_is_used_when_recording_sequence() {
        let overlay = 10;
        let target = 30;
        let mut log = Vec::new();
        let mut acquirer = MockAcquirer::new(overlay);
        acquirer.direct_succeeds_when_foreground_is = Some(overlay);
        assert!(activate_target_window(
            overlay,
            true,
            target,
            true,
            || log.push(Step::Restore(target)),
            &mut acquirer
        ));
        assert_eq!(log, [Step::Restore(target)]);
    }
}
