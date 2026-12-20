use super::App;
use super::activation::{acquire_foreground_window, resolve_activation_target};
use super::display::position_on_cursor_monitor;
use crate::app_messages::WM_HOOK_ACTION;
use crate::preview::DwmPreview;
use crate::renderer::RenderOptions;
use crate::task_query::enumerate_switchable_windows_with_cache;
use alttabio::switcher::foreground_task;
use std::ffi::c_void;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT, ValidateRect,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    GW_OWNER, GetForegroundWindow, GetWindow, IsWindowVisible, MSG, PM_NOREMOVE, PeekMessageW,
    SW_HIDE, SW_SHOW, SW_SHOWNA, ShowWindow, WM_CHAR, WM_KEYDOWN, WM_MOUSEWHEEL,
};
use windows::core::Error;

impl App {
    pub(super) fn show_overlay(&mut self, selection_delta: Option<i32>) {
        if self.dialog_state().blocks_switcher() {
            return;
        }
        self.overlay_focus.reset();
        self.hide_filter_feedback();
        let foreground = unsafe {
            // SAFETY: this read-only query returns a borrowed HWND.
            GetForegroundWindow()
        };
        let foreground_windows = capture_foreground_windows(foreground);
        match enumerate_switchable_windows_with_cache(
            &self.settings,
            &mut self.task_icons,
            &mut self.process_cache,
        ) {
            Ok(tasks) => {
                let anchor = foreground_task(&tasks, &foreground_windows);
                self.session
                    .open_relative_to(tasks, selection_delta, anchor, |handle| {
                        !foreground.is_invalid()
                            && resolve_activation_target(HWND(handle as *mut c_void)) == foreground
                    });
            }
            Err(error) => {
                eprintln!("Could not enumerate windows: {error}");
                self.hide_overlay();
                return;
            }
        }
        if !self.session.is_visible() {
            self.hide_overlay();
            return;
        }
        self.reset_mouse_selection();
        let bounds_changed = match position_on_cursor_monitor(self.hwnd) {
            Ok(changed) => changed,
            Err(error) => {
                eprintln!("Could not position the overlay: {error}");
                true
            }
        };
        if bounds_changed {
            self.sync_content_size();
        }
        self.sync_hook_overlay();
        self.sync_filter_popup();
        self.sync_preview();
        unsafe {
            // SAFETY: the HWND is live and owned by this UI thread.
            let _was_visible = ShowWindow(
                self.hwnd,
                if self.pending_shell.is_some() {
                    SW_SHOWNA
                } else {
                    SW_SHOW
                },
            );
        }
        if self.pending_shell.is_none() {
            self.focus_overlay();
        }
        self.draw_and_validate();
    }

    pub(super) fn focus_overlay(&mut self) {
        if !acquire_foreground_window(self.hwnd) {
            eprintln!("Could not bring the overlay to the foreground");
        }
        // SAFETY: the HWND is live and owned by this UI thread.
        unsafe {
            if let Err(error) = SetFocus(Some(self.hwnd)) {
                eprintln!("Could not focus the overlay: {error}");
            }
            let _lost = self
                .overlay_focus
                .observe(GetForegroundWindow() == self.hwnd);
        }
    }

    pub(super) fn hide_overlay(&mut self) {
        self.reset_hook_gestures();
        self.hide_overlay_contents();
    }

    /// Successful selection must preserve independent gestures already queued by the hook.
    pub(super) fn finish_overlay(&mut self) {
        if let Some(hooks) = &self.hooks {
            hooks.complete_overlay();
        }
        self.hide_overlay_contents();
    }

    fn hide_overlay_contents(&mut self) {
        self.overlay_focus.reset();
        self.hide_filter_feedback();
        self.stop_shell_dismissal();
        self.stop_task_refresh();
        self.session.hide();
        if let Some(preview) = &mut self.preview {
            preview.clear();
        }
        if self.close_button.is_pressed() {
            self.close_button.reset();
            let result = unsafe {
                // SAFETY: this UI thread owns capture only while its close button is pressed.
                ReleaseCapture()
            };
            if let Err(error) = result {
                eprintln!("Could not release close-button mouse capture while hiding: {error}");
            }
        } else {
            self.close_button.reset();
        }
        self.mouse_leave_tracked = false;
        unsafe {
            // SAFETY: the HWND is live and owned by this UI thread.
            let _was_visible = ShowWindow(self.hwnd, SW_HIDE);
        }
        if self.exit_when_hidden {
            self.request_close("the preview window");
        }
    }

    pub(super) fn paint(&mut self) {
        self.sync_preview();
        let mut paint = PAINTSTRUCT::default();
        let dc = unsafe {
            // SAFETY: the HWND is live during WM_PAINT and `paint` is a writable PAINTSTRUCT.
            BeginPaint(self.hwnd, &raw mut paint)
        };
        let begin_failed = dc.is_invalid();
        if begin_failed {
            if self.begin_paint_failures.fail() {
                eprintln!("Could not begin painting the overlay");
            }
        } else {
            self.begin_paint_failures.succeed();
        }
        self.draw_overlay();
        if begin_failed {
            return;
        }
        unsafe {
            // SAFETY: paint was filled by the successful BeginPaint above for this hwnd.
            // EndPaint is documented to always return nonzero, so there is no failure to handle.
            let _always_nonzero = EndPaint(self.hwnd, &raw const paint);
        }
    }

    fn paint_now(&mut self) {
        self.sync_preview();
        self.draw_and_validate();
    }

    fn draw_and_validate(&mut self) {
        self.draw_overlay();
        let _validated = unsafe {
            // SAFETY: the HWND is live and its complete client area was just presented via Direct2D.
            ValidateRect(Some(self.hwnd), None)
        };
    }

    fn draw_overlay(&mut self) {
        self.refresh_close_button_visibility();
        let render_options = RenderOptions::from(&self.settings.appearance);
        let switcher = self.session.switcher();
        let selected_target = switcher.selected_task().map(|task| task.window_handle);
        if let Err(error) = self.renderer.draw(
            self.hwnd,
            switcher,
            &self.task_icons,
            self.preview.as_ref().and_then(DwmPreview::frame),
            render_options,
            self.close_button.visual_state(selected_target),
        ) {
            eprintln!("Could not render the overlay: {error}");
        }
    }

    fn sync_preview(&mut self) {
        let source = self
            .session
            .switcher()
            .selected_task()
            .map(|task| HWND(task.window_handle as *mut c_void));
        if let Some(preview) = &mut self.preview
            && let Err(error) = preview.set_source(source)
        {
            eprintln!("Could not update the DWM preview: {error}");
        }
    }

    pub(super) fn request_redraw(&mut self) {
        self.sync_hook_overlay();
        self.sync_filter_popup();
        if self.is_visible() && is_window_visible(self.hwnd) && !has_pending_input(self.hwnd) {
            self.paint_now();
            return;
        }
        let invalidated = unsafe {
            // SAFETY: the HWND is live; a null rectangle invalidates the complete client area.
            InvalidateRect(Some(self.hwnd), None, false)
        };
        if !invalidated.as_bool() {
            eprintln!("Could not invalidate the overlay: {}", Error::from_thread());
        }
    }
}

fn is_window_visible(hwnd: HWND) -> bool {
    unsafe {
        // SAFETY: hwnd is the live overlay window owned by this UI thread.
        IsWindowVisible(hwnd).as_bool()
    }
}

fn has_pending_input(hwnd: HWND) -> bool {
    let mut message = MSG::default();
    unsafe {
        // SAFETY: `message` is writable and `hwnd` is owned by this UI thread. PM_NOREMOVE only
        // inspects queued messages without dispatching or removing them.
        PeekMessageW(
            &raw mut message,
            Some(hwnd),
            WM_HOOK_ACTION,
            WM_HOOK_ACTION,
            PM_NOREMOVE,
        )
        .as_bool()
            || PeekMessageW(
                &raw mut message,
                Some(hwnd),
                WM_KEYDOWN,
                WM_CHAR,
                PM_NOREMOVE,
            )
            .as_bool()
            || PeekMessageW(
                &raw mut message,
                Some(hwnd),
                WM_MOUSEWHEEL,
                WM_MOUSEWHEEL,
                PM_NOREMOVE,
            )
            .as_bool()
    }
}

fn capture_foreground_windows(foreground: HWND) -> Vec<isize> {
    const MAX_FOREGROUND_WINDOWS: usize = 32;
    let mut windows = Vec::with_capacity(MAX_FOREGROUND_WINDOWS);
    let mut current = foreground;
    while !current.is_invalid()
        && windows.len() < MAX_FOREGROUND_WINDOWS
        && !windows.contains(&(current.0 as isize))
    {
        windows.push(current.0 as isize);
        let owner = unsafe {
            // SAFETY: current is a borrowed HWND; the query retains no references. Capture
            // each owner before enumeration or revealing the overlay can change focus.
            GetWindow(current, GW_OWNER)
        };
        match owner {
            Ok(owner) => current = owner,
            Err(_) => break,
        }
    }
    windows
}

#[cfg(test)]
mod tests {
    use super::*;
    use alttabio::input::InputAction;
    use alttabio::switcher::{
        SwitchTask, SwitcherEffect, SwitcherSession, SwitcherSessionSettings,
    };

    struct FixtureWindow(HWND);

    impl FixtureWindow {
        fn new(owner: Option<HWND>, app_window: bool) -> Self {
            use windows::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, WINDOW_EX_STYLE, WS_EX_APPWINDOW, WS_POPUP,
            };
            use windows::core::w;

            let window = unsafe {
                // SAFETY: STATIC is a system class; strings are static and terminated.
                // This thread owns each hidden fixture and its supplied owner. No window
                // is shown or activated, and no user focus is changed.
                CreateWindowExW(
                    if app_window {
                        WS_EX_APPWINDOW
                    } else {
                        WINDOW_EX_STYLE::default()
                    },
                    w!("STATIC"),
                    w!("AltTabio ownership fixture"),
                    WS_POPUP,
                    0,
                    0,
                    10,
                    10,
                    owner,
                    None,
                    None,
                    None,
                )
            }
            .unwrap_or_else(|error| panic!("could not create ownership fixture: {error}"));
            Self(window)
        }
    }

    impl Drop for FixtureWindow {
        fn drop(&mut self) {
            // SAFETY: fixtures are destroyed on their owning thread in child-to-owner order.
            unsafe { windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.0) }
                .unwrap_or_else(|error| panic!("could not destroy ownership fixture: {error}"));
        }
    }

    #[test]
    fn native_popup_uses_nearest_listed_owner_for_initial_cycling() {
        let root = FixtureWindow::new(None, true);
        let app = FixtureWindow::new(Some(root.0), true);
        let popup = FixtureWindow::new(Some(app.0), false);
        let other = FixtureWindow::new(None, true);
        let candidates = capture_foreground_windows(popup.0);
        assert_eq!(
            candidates,
            [popup.0.0 as isize, app.0.0 as isize, root.0.0 as isize]
        );
        let tasks = vec![
            SwitchTask::new(1, app.0.0 as isize, "Application", "app"),
            SwitchTask::new(2, root.0.0 as isize, "Root", "app"),
            SwitchTask::new(3, other.0.0 as isize, "Other", "other"),
        ];
        let anchor = foreground_task(&tasks, &candidates);
        assert_eq!(
            anchor,
            Some(app.0.0 as isize),
            "the root owner displaced a nearer listed task"
        );
        for (direction, expected) in [(1, root.0), (-1, other.0)] {
            let mut session = SwitcherSession::new(SwitcherSessionSettings {
                typed_search: true,
                release_alt_switches: true,
            });
            session.open_relative_to(tasks.clone(), Some(direction), anchor, |_| false);
            assert_eq!(
                session.handle_input(InputAction::AltReleased),
                SwitcherEffect::Activate(expected.0 as isize)
            );
        }
        assert_eq!(
            foreground_task(&tasks, &capture_foreground_windows(app.0)),
            Some(app.0.0 as isize),
            "a listed foreground must remain ahead of every owner",
        );
    }
}
