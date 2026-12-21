use super::App;
use super::activation::{acquire_foreground_window, resolve_activation_target};
use super::display::position_on_cursor_monitor;
use crate::app_messages::OPENING_REPAINT_TIMER_ID;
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
    GW_OWNER, GetForegroundWindow, GetQueueStatus, GetWindow, HWND_TOPMOST, IsWindowVisible,
    KillTimer, QS_KEY, QS_MOUSEBUTTON, QS_POSTMESSAGE, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SetTimer, SetWindowPos, ShowWindow,
};
use windows::core::Error;

const OPENING_REPAINT_DELAY_MS: u32 = 32;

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
            // SAFETY: the HWND is live and owned by this UI thread. Raising to HWND_TOPMOST
            // without activation lets the complete Direct2D frame present above sibling topmost
            // windows before cross-thread foreground handoff.
            if let Err(error) = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ) {
                eprintln!("Could not show the overlay: {error}");
            }
        }
        self.draw_and_validate();
        if self.pending_shell.is_none() {
            self.focus_overlay();
        }
    }

    pub(super) fn focus_overlay(&mut self) {
        if !acquire_foreground_window(self.hwnd) {
            eprintln!("Could not bring the overlay to the foreground");
        }
        // SAFETY: the HWND is live and owned by this UI thread.
        let foreground = unsafe {
            if let Err(error) = SetFocus(Some(self.hwnd)) {
                eprintln!("Could not focus the overlay: {error}");
            }
            GetForegroundWindow()
        };
        self.finish_opening(foreground);
    }

    /// The compositor can drop both the first Direct2D frame and an immediate
    /// `WM_PAINT`, leaving only the DWM thumbnail. Request one later paint
    /// without blocking activation or the next input.
    fn finish_opening(&mut self, foreground: HWND) {
        let _lost = self.overlay_focus.observe(foreground == self.hwnd);
        let timer = unsafe {
            // SAFETY: the live overlay owns this timer. No callback pointer is retained.
            SetTimer(
                Some(self.hwnd),
                OPENING_REPAINT_TIMER_ID,
                OPENING_REPAINT_DELAY_MS,
                None,
            )
        };
        if timer == 0 {
            self.invalidate_overlay();
        }
    }

    fn cancel_opening_repaint(&self) -> bool {
        // SAFETY: this ID belongs exclusively to the opening repaint on this UI thread.
        unsafe { KillTimer(Some(self.hwnd), OPENING_REPAINT_TIMER_ID).is_ok() }
    }

    pub(super) fn handle_opening_repaint(&self) {
        if self.cancel_opening_repaint() && self.is_visible() {
            self.invalidate_overlay();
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
        self.cancel_opening_repaint();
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
        if self.is_visible() {
            let _presented = self.draw_overlay();
        }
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
        if self.draw_overlay() {
            let _validated = unsafe {
                // SAFETY: the HWND is live and its complete client area was just presented via Direct2D.
                ValidateRect(Some(self.hwnd), None)
            };
        } else {
            self.invalidate_overlay();
        }
    }

    fn draw_overlay(&mut self) -> bool {
        match self.try_draw_overlay() {
            Ok(()) => true,
            Err(_) => match self.try_draw_overlay() {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("Could not render the overlay: {error}");
                    false
                }
            },
        }
    }

    fn try_draw_overlay(&mut self) -> windows::core::Result<()> {
        self.refresh_close_button_visibility();
        let render_options = RenderOptions::from(&self.settings.appearance);
        let switcher = self.session.switcher();
        let selected_target = switcher.selected_task().map(|task| task.window_handle);
        self.renderer.draw(
            self.hwnd,
            switcher,
            &self.task_icons,
            self.preview.as_ref().and_then(DwmPreview::frame),
            render_options,
            self.close_button.visual_state(selected_target),
        )
    }

    fn sync_preview(&mut self) {
        let source = self
            .is_visible()
            .then(|| {
                self.session
                    .switcher()
                    .selected_task()
                    .map(|task| HWND(task.window_handle as *mut c_void))
            })
            .flatten();
        if let Some(preview) = &mut self.preview
            && let Err(error) = preview.set_source(source)
        {
            eprintln!("Could not update the DWM preview: {error}");
        }
    }

    pub(super) fn request_redraw(&mut self) {
        self.sync_hook_overlay();
        self.sync_filter_popup();
        if self.is_visible() && is_window_visible(self.hwnd) && !has_pending_input() {
            self.paint_now();
            return;
        }
        self.invalidate_overlay();
    }

    fn invalidate_overlay(&self) {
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

fn has_pending_input() -> bool {
    let flags = QS_KEY | QS_MOUSEBUTTON | QS_POSTMESSAGE;
    let status = unsafe {
        // SAFETY: GetQueueStatus reads the calling UI thread's queue state without removing
        // queued messages or dispatching inbound cross-thread sent messages.
        GetQueueStatus(flags)
    };
    (status >> 16) != 0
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
    fn opening_repaints_once_after_focus_without_more_input() -> windows::core::Result<()> {
        use crate::settings_io::SettingsStore;
        use crate::win32::ComApartment;
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::Graphics::Gdi::GetUpdateRect;
        use windows::Win32::UI::WindowsAndMessaging::{SWP_NOZORDER, WM_TIMER};

        let _apartment = ComApartment::initialize()?;
        let window = FixtureWindow::new(None, false);
        let path = std::env::temp_dir().join(format!("alttabio-paint-{}.ini", std::process::id()));
        let (store, settings) = SettingsStore::load_from(path)
            .unwrap_or_else(|error| panic!("could not load test settings: {error}"));
        let mut app = App::new(false, false, settings, store)?;
        app.hwnd = window.0;
        app.session
            .open([SwitchTask::new(1, 10, "Alpha", "editor")], None);
        unsafe {
            // SAFETY: the fixture owns this off-screen popup and never takes foreground focus.
            SetWindowPos(
                window.0,
                None,
                -32000,
                -32000,
                640,
                240,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
        }
        let paint_pending = || unsafe {
            // SAFETY: the owned window stays live and this query does not change its update region.
            GetUpdateRect(window.0, None, false).as_bool()
        };
        let tick = |app: &mut App| {
            assert!(
                app.handle_message(WM_TIMER, WPARAM(OPENING_REPAINT_TIMER_ID), LPARAM(0))
                    .is_some()
            );
        };
        for foreground in [HWND::default(), window.0] {
            app.draw_and_validate();
            assert!(!paint_pending());
            app.finish_opening(foreground);
            assert!(
                !paint_pending(),
                "an immediate paint can miss the same frame"
            );
            tick(&mut app);
            assert!(paint_pending(), "the timer must request a recovery paint");
            app.paint();
            tick(&mut app);
            assert!(!paint_pending(), "the recovery paint must not repeat");
        }
        app.finish_opening(window.0);
        app.hide_overlay();
        assert!(
            !app.cancel_opening_repaint(),
            "hiding must cancel the timer"
        );
        Ok(())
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

    struct PendingInputProbe {
        hwnd: HWND,
        instance: windows::Win32::Foundation::HINSTANCE,
    }

    const WM_SENT_PROBE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_USER + 77;
    static SENT_PROBE_DISPATCHED: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);

    unsafe extern "system" fn pending_input_probe_proc(
        hwnd: HWND,
        message: u32,
        wparam: windows::Win32::Foundation::WPARAM,
        lparam: windows::Win32::Foundation::LPARAM,
    ) -> windows::Win32::Foundation::LRESULT {
        std::panic::catch_unwind(|| {
            if message == WM_SENT_PROBE {
                SENT_PROBE_DISPATCHED.store(true, std::sync::atomic::Ordering::SeqCst);
                return windows::Win32::Foundation::LRESULT(1);
            }
            // SAFETY: Windows supplies valid message parameters for DefWindowProcW.
            unsafe {
                windows::Win32::UI::WindowsAndMessaging::DefWindowProcW(
                    hwnd, message, wparam, lparam,
                )
            }
        })
        .unwrap_or_default()
    }

    impl PendingInputProbe {
        fn new() -> Self {
            use windows::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, RegisterClassExW, WINDOW_EX_STYLE, WNDCLASSEXW, WS_POPUP,
            };
            use windows::core::w;

            let instance = crate::win32::module_instance()
                .unwrap_or_else(|error| panic!("could not resolve module instance: {error}"));
            let class = WNDCLASSEXW {
                cbSize: u32::try_from(std::mem::size_of::<WNDCLASSEXW>()).unwrap_or_default(),
                lpfnWndProc: Some(pending_input_probe_proc),
                hInstance: instance,
                lpszClassName: w!("AltTabioPendingInputProbe"),
                ..Default::default()
            };
            // SAFETY: `class` has a static name and a panic-contained window procedure.
            assert_ne!(unsafe { RegisterClassExW(&raw const class) }, 0);
            // SAFETY: this thread owns the hidden probe window until Drop destroys it.
            let hwnd = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    class.lpszClassName,
                    w!("Pending input probe"),
                    WS_POPUP,
                    0,
                    0,
                    10,
                    10,
                    None,
                    None,
                    Some(instance),
                    None,
                )
            }
            .unwrap_or_else(|error| panic!("could not create probe window: {error}"));
            Self { hwnd, instance }
        }

        fn drain(&self) {
            use windows::Win32::UI::WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW};

            let mut msg = MSG::default();
            // SAFETY: `msg` is writable and `self.hwnd` belongs to this thread.
            while unsafe { PeekMessageW(&raw mut msg, Some(self.hwnd), 0, 0, PM_REMOVE) }.as_bool()
            {
            }
        }
    }

    impl Drop for PendingInputProbe {
        fn drop(&mut self) {
            use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, UnregisterClassW};
            use windows::core::w;

            // SAFETY: `self.hwnd` is owned by this thread and destroyed before unregistering its class.
            let destroyed = unsafe { DestroyWindow(self.hwnd) };
            if let Err(error) = destroyed {
                eprintln!("Could not destroy pending-input probe window: {error}");
            }
            // SAFETY: all windows using this probe class have been destroyed.
            let unregistered =
                unsafe { UnregisterClassW(w!("AltTabioPendingInputProbe"), Some(self.instance)) };
            if let Err(error) = unregistered {
                eprintln!("Could not unregister pending-input probe class: {error}");
            }
        }
    }

    #[test]
    fn has_pending_input_detects_queued_input_without_dispatching_sent_messages() {
        use crate::app_messages::WM_HOOK_ACTION;
        use std::sync::atomic::Ordering;
        use std::thread;
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            PostMessageW, SendNotifyMessageW, WM_CHAR, WM_KEYDOWN, WM_MOUSEWHEEL, WM_SYSKEYDOWN,
        };

        let probe = PendingInputProbe::new();
        probe.drain();
        assert!(!has_pending_input());

        for message in [
            WM_HOOK_ACTION,
            WM_KEYDOWN,
            WM_SYSKEYDOWN,
            WM_CHAR,
            WM_MOUSEWHEEL,
        ] {
            // SAFETY: `probe.hwnd` is live on this thread; posting input verifies detection.
            let posted = unsafe { PostMessageW(Some(probe.hwnd), message, WPARAM(0), LPARAM(0)) };
            assert!(posted.is_ok());
            assert!(
                has_pending_input(),
                "queued message {message:#x} must be detected as pending input"
            );
            probe.drain();
        }

        SENT_PROBE_DISPATCHED.store(false, Ordering::SeqCst);
        let raw_hwnd = probe.hwnd.0 as isize;
        let sender = thread::spawn(move || {
            // SAFETY: `raw_hwnd` stays live until after `sender.join()` below.
            unsafe {
                SendNotifyMessageW(
                    HWND(raw_hwnd as *mut c_void),
                    WM_SENT_PROBE,
                    WPARAM(0),
                    LPARAM(0),
                )
            }
        });
        let send_result = sender
            .join()
            .unwrap_or_else(|_| panic!("sender thread panicked"));
        assert!(send_result.is_ok());
        assert!(!has_pending_input());
        assert!(
            !SENT_PROBE_DISPATCHED.load(Ordering::SeqCst),
            "has_pending_input must not dispatch cross-thread sent messages while App is borrowed"
        );
        probe.drain();
        assert!(SENT_PROBE_DISPATCHED.load(Ordering::SeqCst));
    }
}
