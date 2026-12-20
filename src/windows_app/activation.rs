use super::App;
use alttabio::activation::{
    AltActivationOutcome, ForegroundAcquirer, acquire_foreground, activate_target_window,
    activation_target, can_attach_foreground_thread,
};
use alttabio::input::InputAction;
use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetLastActivePopup, GetWindowThreadProcessId, IsHungAppWindow, IsIconic,
    IsWindowVisible, SMTO_ABORTIFHUNG, SMTO_BLOCK, SW_RESTORE, SendMessageTimeoutW,
    SetForegroundWindow, ShowWindowAsync, WM_NULL,
};

const FOREGROUND_RESPONSIVENESS_TIMEOUT_MS: u32 = 50;

impl App {
    pub(super) fn activate_target(&mut self, target: isize, action: InputAction) {
        let target = HWND(target as *mut c_void);
        let overlay = self.hwnd;
        let overlay_visible = self.is_visible()
            && unsafe {
                // SAFETY: self.hwnd is the live overlay window owned by this UI thread.
                IsWindowVisible(overlay).as_bool()
            };
        if !activate_and_hide(overlay, overlay_visible, target, || {
            if action.completes_selection() {
                self.finish_overlay();
            } else {
                self.hide_overlay();
            }
        }) {
            eprintln!("Could not activate the selected window");
        }
    }
}

pub(super) fn acquire_foreground_window(window: HWND) -> bool {
    let mut acquirer = NativeForegroundAcquirer::live();
    acquire_foreground(window, &mut acquirer)
}

fn request_foreground(window: HWND) -> bool {
    // SAFETY: window is a borrowed overlay or selected application HWND.
    unsafe { SetForegroundWindow(window).as_bool() }
}

fn activate_and_hide(
    overlay: HWND,
    overlay_visible: bool,
    target: HWND,
    hide: impl FnOnce(),
) -> bool {
    let mut acquirer = NativeForegroundAcquirer::live();
    activate_and_hide_with(overlay, overlay_visible, target, &mut acquirer, hide)
}

fn activate_and_hide_with(
    overlay: HWND,
    overlay_visible: bool,
    target: HWND,
    acquirer: &mut impl ForegroundAcquirer<HWND>,
    hide: impl FnOnce(),
) -> bool {
    let activated = activate_window_with(overlay, overlay_visible, target, acquirer);
    hide();
    activated
}

pub(super) fn resolve_activation_target(owner: HWND) -> HWND {
    let popup = unsafe {
        // SAFETY: owner is a borrowed HWND selected from the current EnumWindows snapshot.
        GetLastActivePopup(owner)
    };
    let popup_is_visible = popup != HWND::default()
        && popup != owner
        && unsafe {
            // SAFETY: popup is the borrowed HWND returned by GetLastActivePopup.
            IsWindowVisible(popup).as_bool()
        };
    activation_target(owner, popup, popup_is_visible)
}

fn activate_window_with(
    overlay: HWND,
    overlay_visible: bool,
    owner: HWND,
    acquirer: &mut impl ForegroundAcquirer<HWND>,
) -> bool {
    let target = resolve_activation_target(owner);
    let minimized = unsafe {
        // SAFETY: target is a borrowed top-level or owned-popup HWND.
        IsIconic(target).as_bool()
    };
    activate_target_window(
        overlay,
        overlay_visible,
        target,
        minimized,
        || {
            let restore_posted = unsafe {
                // SAFETY: target is a borrowed HWND; ShowWindowAsync does not transfer ownership.
                ShowWindowAsync(target, SW_RESTORE)
            };
            if !restore_posted.as_bool() {
                eprintln!("Could not restore the minimized window before activating it");
            }
        },
        acquirer,
    )
}

struct NativeForegroundAcquirer {
    allow_alt_input: bool,
}

impl NativeForegroundAcquirer {
    const fn live() -> Self {
        Self {
            allow_alt_input: true,
        }
    }

    #[cfg(test)]
    const fn isolated() -> Self {
        Self {
            allow_alt_input: false,
        }
    }
}

impl ForegroundAcquirer<HWND> for NativeForegroundAcquirer {
    fn current_foreground(&mut self) -> HWND {
        // SAFETY: GetForegroundWindow has no preconditions and returns a borrowed window.
        unsafe { GetForegroundWindow() }
    }

    fn request_foreground(&mut self, window: HWND) -> bool {
        request_foreground(window)
    }

    fn request_foreground_with_alt(&mut self, window: HWND) -> AltActivationOutcome {
        if !self.allow_alt_input {
            return AltActivationOutcome::Unavailable;
        }
        match crate::hook::with_activation_alt(|| request_foreground(window)) {
            Ok(accepted) => AltActivationOutcome::Attempted(accepted),
            Err(error) => {
                eprintln!("Could not retry foreground activation with Alt: {error}");
                AltActivationOutcome::Unavailable
            }
        }
    }

    fn request_foreground_with_foreground_thread(&mut self, window: HWND) -> bool {
        let foreground = self.current_foreground();
        if foreground == HWND::default() || foreground == window {
            return foreground == window;
        }
        let current_thread = unsafe {
            // SAFETY: GetCurrentThreadId has no preconditions.
            GetCurrentThreadId()
        };
        let foreground_thread = unsafe {
            // SAFETY: foreground is a borrowed HWND; expired handles return zero.
            GetWindowThreadProcessId(foreground, None)
        };
        let target_thread = unsafe {
            // SAFETY: window is a borrowed HWND; expired handles return zero.
            GetWindowThreadProcessId(window, None)
        };
        if !can_attach_foreground_thread(current_thread, foreground_thread, target_thread)
            || !window_is_responsive(foreground)
        {
            return false;
        }
        let Some(_attachment) = ThreadInputAttachment::attach(current_thread, foreground_thread)
        else {
            return false;
        };
        request_foreground(window)
    }
}

fn window_is_responsive(window: HWND) -> bool {
    if window == HWND::default() {
        return false;
    }
    if unsafe {
        // SAFETY: window is a borrowed HWND; IsHungAppWindow has no pointer preconditions.
        IsHungAppWindow(window).as_bool()
    } {
        return false;
    }
    let mut result = 0_usize;
    unsafe {
        // SAFETY: window is a borrowed HWND, result is writable for the call, and
        // SMTO_ABORTIFHUNG | SMTO_BLOCK bounds responsiveness probing to 50 ms.
        SendMessageTimeoutW(
            window,
            WM_NULL,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            FOREGROUND_RESPONSIVENESS_TIMEOUT_MS,
            Some(&raw mut result),
        ) != LRESULT(0)
    }
}

struct ThreadInputAttachment {
    source: u32,
    target: u32,
}

impl ThreadInputAttachment {
    fn attach(source: u32, target: u32) -> Option<Self> {
        let attached = unsafe {
            // SAFETY: both thread IDs are nonzero, distinct GUI threads checked by the caller.
            AttachThreadInput(source, target, true).as_bool()
        };
        if !attached {
            return None;
        }
        Some(Self { source, target })
    }
}

impl Drop for ThreadInputAttachment {
    fn drop(&mut self) {
        let detached = unsafe {
            // SAFETY: balances the single successful AttachThreadInput call on this UI thread.
            AttachThreadInput(self.source, self.target, false).as_bool()
        };
        if !detached {
            eprintln!("Could not detach temporary foreground input queue");
        }
    }
}

#[cfg(test)]
#[path = "activation_tests.rs"]
mod activation_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires two responsive desktop windows; changes foreground focus"]
    fn activation_switches_between_foreign_windows() {
        let handles = std::env::var("ALTTABIO_TEST_ACTIVATION_WINDOWS")
            .unwrap_or_else(|_| panic!("Set ALTTABIO_TEST_ACTIVATION_WINDOWS to two HWNDs"));
        let handles: Vec<isize> = handles
            .split(',')
            .map(|value| {
                value
                    .trim()
                    .parse()
                    .unwrap_or_else(|_| panic!("Invalid HWND"))
            })
            .collect();
        assert_eq!(handles.len(), 2);
        assert_ne!(handles[0], handles[1]);
        let mut acquirer = NativeForegroundAcquirer::live();
        for handle in handles.iter().cycle().take(10) {
            let window = HWND(*handle as *mut c_void);
            let mut process = 0;
            assert_ne!(
                unsafe {
                    // SAFETY: the supplied HWND is borrowed and the process output is writable.
                    GetWindowThreadProcessId(window, Some(&raw mut process))
                },
                0
            );
            assert_ne!(
                process,
                std::process::id(),
                "Use windows from other processes"
            );
            assert!(
                activate_window_with(HWND::default(), false, window, &mut acquirer),
                "Activation was rejected for {handle}"
            );
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
            loop {
                // SAFETY: this query has no preconditions and transfers no ownership.
                if unsafe { GetForegroundWindow() } == window {
                    break;
                }
                assert!(
                    std::time::Instant::now() < deadline,
                    "Window {handle} never became foreground"
                );
                #[allow(
                    clippy::disallowed_methods,
                    reason = "test polls foreground transition"
                )]
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }
}
