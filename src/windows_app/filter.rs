use super::App;
use alttabio::filter_feedback::FilterPress;
use alttabio::input::InputAction;
use alttabio::switcher::SwitcherSession;
use alttabio::text_edit::TextCommand;
use windows::core::Result;

impl App {
    pub(super) fn handle_outside_pointer(&mut self, x: i32, y: i32) {
        if !self.is_visible()
            || self.pending_shell.is_some()
            || self.dialog_state().blocks_switcher()
        {
            return;
        }
        let mut panel = windows::Win32::Foundation::RECT::default();
        if let Err(error) = unsafe {
            // SAFETY: the live overlay owns this initialized output for a synchronous read.
            windows::Win32::UI::WindowsAndMessaging::GetWindowRect(self.hwnd, &raw mut panel)
        } {
            eprintln!("Could not check an outside click: {error}");
            return;
        }
        let point = alttabio::dialog_layout::Point::new(x, y);
        if !crate::win32::rect_from_native(panel).contains_point(point) {
            self.hide_overlay();
        }
    }

    pub(super) fn clear_filter(&mut self) {
        if self.session.search_active() && !self.dialog_state().blocks_switcher() {
            self.session.clear_filter();
            self.request_redraw();
        }
    }

    pub(super) fn handle_filter_pointer(&mut self, x: i32, press: FilterPress) {
        if !self.session.filter_visible() || self.dialog_state().blocks_switcher() {
            return;
        }
        match press {
            FilterPress::SelectAll => {
                let _effect = self
                    .session
                    .handle_input(InputAction::EditSearch(TextCommand::SelectAll));
            }
            FilterPress::Caret { extend } => {
                let editor = self.session.switcher().filter_editor();
                match self.renderer.filter.position(x, editor.text()) {
                    Ok(Some(position)) => {
                        if editor.caret() == position && (extend || editor.selection().is_empty()) {
                            return;
                        }
                        self.session.select_filter_position(position, extend);
                    }
                    Ok(None) => return,
                    Err(error) => {
                        eprintln!("Could not position the filter caret: {error}");
                        return;
                    }
                }
            }
            FilterPress::Clear => return,
        }
        self.request_redraw();
    }

    pub(super) fn handle_clipboard_command(&mut self, command: TextCommand) {
        let owner = self.hwnd;
        if let Err(error) = clipboard_command(
            &mut self.session,
            command,
            || crate::clipboard::read(owner),
            |text| crate::clipboard::write(owner, text),
        ) {
            eprintln!("Could not edit the filter through the clipboard: {error}");
        }
        self.request_redraw();
    }
}

fn clipboard_command(
    session: &mut SwitcherSession,
    command: TextCommand,
    read: impl FnOnce() -> Result<String>,
    write: impl FnOnce(&str) -> Result<()>,
) -> Result<()> {
    if !session.search_active() || session.context_menu_open() {
        return Ok(());
    }
    match command {
        TextCommand::Copy | TextCommand::Cut => {
            let selected = session
                .switcher()
                .filter_editor()
                .selected_text()
                .to_owned();
            if !selected.is_empty() {
                write(&selected)?;
                if command == TextCommand::Cut {
                    session.replace_filter_selection("");
                }
            }
        }
        TextCommand::Paste => {
            let text = read()?;
            if !text.is_empty() {
                session.replace_filter_selection(&text);
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_io::SettingsStore;
    use crate::win32::{ComApartment, module_instance};
    use alttabio::filter_feedback::FilterGeometry;
    use alttabio::overlay_pointer::OverlayPress;
    use alttabio::switcher::SwitchTask;
    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardState, SetKeyboardState, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_MENU, VK_RMENU,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetWindowRect, WA_INACTIVE, WM_ACTIVATE, WM_CAPTURECHANGED,
        WM_CHAR, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
        WM_SYSKEYDOWN, WS_EX_TOOLWINDOW, WS_POPUP,
    };
    use windows::core::{Error, w};

    struct Owner(HWND);
    impl Drop for Owner {
        fn drop(&mut self) {
            // SAFETY: this test uniquely owns its hidden window on the creating thread.
            assert!(unsafe { DestroyWindow(self.0) }.is_ok());
        }
    }

    struct KeyboardState([u8; 256]);

    impl Drop for KeyboardState {
        fn drop(&mut self) {
            // SAFETY: this restores only this test thread's original input-queue key state.
            assert!(unsafe { SetKeyboardState(&self.0) }.is_ok());
        }
    }

    fn assert_altgr_preserves_the_query(app: &mut App) -> Result<()> {
        let mut original = KeyboardState([0; 256]);
        // SAFETY: the complete writable buffer belongs to this test thread.
        unsafe { GetKeyboardState(&mut original.0) }?;
        for (left_alt, right_alt) in [(false, false), (true, false), (false, true)] {
            let mut keys = [0; 256];
            for key in [VK_CONTROL, VK_LCONTROL] {
                keys[usize::from(key.0)] = 0x80;
            }
            if right_alt {
                for key in [VK_MENU, VK_RMENU] {
                    keys[usize::from(key.0)] = 0x80;
                }
            }
            if left_alt {
                for key in [VK_MENU, VK_LMENU] {
                    keys[usize::from(key.0)] = 0x80;
                }
            }
            app.session.clear_filter();
            app.apply_input_action(InputAction::AppendSearchCharacter('a'));
            let message = if right_alt { WM_SYSKEYDOWN } else { WM_KEYDOWN };
            // SAFETY: install this thread's synthetic modifiers after redraw work, immediately
            // before the key event whose GetKeyState snapshot the fixture controls.
            unsafe { SetKeyboardState(&keys) }?;
            let _handled = app.handle_message(message, WPARAM(0x41), LPARAM(0));
            if right_alt {
                let _handled = app.handle_message(WM_CHAR, WPARAM('ą' as usize), LPARAM(0));
                assert_eq!(app.session.switcher().filter(), "aą");
            } else {
                assert_eq!(app.session.switcher().filter_editor().selected_text(), "a");
            }
        }
        Ok(())
    }

    fn fixture() -> Result<(Owner, App)> {
        let owner = Owner(unsafe {
            // SAFETY: STATIC is a system class, and the test owns this hidden popup.
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("Query feedback app test"),
                WS_POPUP,
                300,
                250,
                900,
                600,
                None,
                None,
                Some(module_instance()?),
                None,
            )
        }?);
        let (store, settings) = SettingsStore::load_from(
            std::env::temp_dir().join(format!("alttabio-filter-test-{}.ini", std::process::id())),
        )
        .map_err(|error| {
            Error::new(windows::core::HRESULT(0x8000_4005_u32.cast_signed()), error)
        })?;
        let mut app = App::new(false, false, settings, store)?;
        app.hwnd = owner.0;
        app.session.open(
            [
                SwitchTask::new(1, 10, "Alpha", "editor"),
                SwitchTask::new(2, 20, "Beta", "browser"),
            ],
            None,
        );
        Ok((owner, app))
    }

    fn mouse_position(x: i32, y: i32) -> LPARAM {
        let packed = (y << 16) | (x & 0xffff);
        LPARAM(packed as isize)
    }

    fn paint_query(app: &mut App, text: &str) -> FilterGeometry {
        app.session.replace_filter_selection(text);
        app.paint();
        app.renderer
            .filter
            .geometry()
            .unwrap_or_else(|| panic!("query field missing from the first paint"))
    }

    fn filter_over_rows(app: &mut App) -> FilterGeometry {
        app.session.open(
            (1..=24).map(|i| SwitchTask::new(i, i.cast_signed(), "Alpha", "editor")),
            None,
        );
        paint_query(app, "a")
    }

    #[test]
    fn field_owns_the_pointer_until_release_even_when_dragged_over_a_task() -> Result<()> {
        use windows::Win32::System::SystemServices::{MK_LBUTTON, MK_SHIFT};
        use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;

        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        // SAFETY: this reads the borrowed focus HWND from the test thread's queue.
        let focus = unsafe { GetFocus() };
        let field = paint_query(&mut app, "Alpha");
        let bounds = field.bounds;
        let y = bounds.y + bounds.height / 2;
        let start = mouse_position(bounds.x + 1, y);
        let end = mouse_position(bounds.right() - bounds.height - 2, y);
        let clear = mouse_position(bounds.right() - 3, y);
        let task = mouse_position(100, 40);
        let left = WPARAM(MK_LBUTTON.0 as usize);
        let shift = WPARAM((MK_LBUTTON.0 | MK_SHIFT.0) as usize);
        let up = WPARAM(0);
        let _down = app.handle_message(WM_LBUTTONDOWN, left, start);
        assert_eq!(app.session.switcher().filter_editor().caret(), 0);
        let _drag = app.handle_message(WM_MOUSEMOVE, left, end);
        let _release = app.handle_message(WM_LBUTTONUP, up, task);
        assert!(app.is_visible());
        assert_eq!(
            app.session.switcher().filter_editor().selected_text(),
            "Alpha"
        );
        let _down = app.handle_message(WM_LBUTTONDOWN, left, start);
        let _release = app.handle_message(WM_LBUTTONUP, up, start);
        assert_eq!(app.session.switcher().filter_editor().selected_text(), "");
        let _down = app.handle_message(WM_LBUTTONDOWN, shift, end);
        let _release = app.handle_message(WM_LBUTTONUP, up, end);
        assert_eq!(
            app.session.switcher().filter_editor().selected_text(),
            "Alpha"
        );
        let _down = app.handle_message(WM_LBUTTONDOWN, left, start);
        let _release = app.handle_message(WM_LBUTTONUP, up, start);
        let _double = app.handle_message(WM_LBUTTONDBLCLK, left, start);
        let _release = app.handle_message(WM_LBUTTONUP, up, start);
        assert_eq!(
            app.session.switcher().filter_editor().selected_text(),
            "Alpha"
        );

        let _down = app.handle_message(WM_LBUTTONDOWN, left, clear);
        let _release = app.handle_message(WM_LBUTTONUP, up, task);
        assert!(app.is_visible());
        assert_eq!(app.session.switcher().filter(), "Alpha");
        let _down = app.handle_message(WM_LBUTTONDOWN, left, clear);
        assert_eq!(app.session.switcher().filter(), "Alpha");
        let _release = app.handle_message(WM_LBUTTONUP, up, clear);
        app.paint();
        assert_eq!(app.session.switcher().filter(), "");
        assert_eq!(app.session.switcher().visible_task_count(), 2);
        assert!(app.is_visible());
        assert!(app.renderer.filter.geometry().is_none());
        // SAFETY: GetFocus only queries this test thread's queue.
        assert_eq!(unsafe { GetFocus() }, focus);
        app.shutdown();
        Ok(())
    }

    #[test]
    fn cancelling_capture_or_hiding_cannot_clear_a_future_query() -> Result<()> {
        use windows::Win32::UI::Input::KeyboardAndMouse::GetCapture;

        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        let field = paint_query(&mut app, "Alpha");
        let clear = mouse_position(field.bounds.right() - 2, field.bounds.y + 2);
        let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), clear);
        assert_eq!(
            app.pointer_press,
            Some(OverlayPress::Filter(FilterPress::Clear))
        );
        let _lost = app.handle_message(WM_CAPTURECHANGED, WPARAM(0), LPARAM(0));
        let _release = app.handle_message(WM_LBUTTONUP, WPARAM(0), clear);
        assert_eq!(app.session.switcher().filter(), "Alpha");
        let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), clear);
        app.hide_overlay();
        // SAFETY: GetCapture returns a borrowed HWND for the calling test thread.
        assert_ne!(unsafe { GetCapture() }, app.hwnd);
        assert!(app.pointer_press.is_none());
        assert!(app.renderer.filter.geometry().is_none());
        app.session
            .open([SwitchTask::new(1, 10, "Alpha", "editor")], None);
        app.session.replace_filter_selection("editor");
        app.paint();
        let _release = app.handle_message(WM_LBUTTONUP, WPARAM(0), clear);
        assert_eq!(app.session.switcher().filter(), "editor");
        app.shutdown();
        Ok(())
    }

    #[test]
    fn losing_capture_or_reopening_cannot_turn_a_field_press_into_a_task_click() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        let row = mouse_position(100, 40);
        for reopen in [false, true] {
            app.session.clear_filter();
            let field = paint_query(&mut app, "Alpha");
            let press = mouse_position(field.bounds.x + 2, field.bounds.y + 2);
            let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), press);
            if reopen {
                app.hide_overlay();
                app.session
                    .open([SwitchTask::new(1, 10, "Alpha", "editor")], None);
                app.paint();
            } else {
                let _lost = app.handle_message(WM_CAPTURECHANGED, WPARAM(0), LPARAM(0));
            }
            let _up = app.handle_message(WM_LBUTTONUP, WPARAM(0), row);
            assert!(
                app.is_visible(),
                "release without a task press activated a row"
            );
        }
        app.shutdown();
        Ok(())
    }

    #[test]
    fn replacing_the_query_while_holding_clear_cancels_the_press() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        let field = paint_query(&mut app, "Alpha");
        let clear = mouse_position(field.bounds.right() - 3, field.bounds.y + 2);
        let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), clear);
        app.apply_input_action(InputAction::EditSearch(TextCommand::SelectAll));
        app.apply_input_action(InputAction::BackspaceSearch);
        app.paint();
        assert!(!app.session.filter_visible());
        for c in "Beta".chars() {
            app.apply_input_action(InputAction::AppendSearchCharacter(c));
        }
        app.paint();
        let _release = app.handle_message(WM_LBUTTONUP, WPARAM(0), clear);
        assert!(app.is_visible());
        assert_eq!(app.session.switcher().filter(), "Beta");
        app.shutdown();
        Ok(())
    }

    #[test]
    fn clicking_a_field_awaiting_repaint_does_not_activate_the_row_behind_it() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        let field = filter_over_rows(&mut app);
        app.apply_input_action(InputAction::BackspaceSearch);
        assert!(!app.session.filter_visible());
        assert_eq!(app.renderer.filter.geometry(), Some(field));
        let old_field = mouse_position(field.bounds.x + 82, field.bounds.y + 10);
        let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), old_field);
        let _up = app.handle_message(WM_LBUTTONUP, WPARAM(0), old_field);
        assert!(
            app.is_visible(),
            "the field still covered the newly available row"
        );
        app.shutdown();
        Ok(())
    }

    #[test]
    fn double_clicking_clear_does_not_activate_a_newly_exposed_row() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let (_owner, mut app) = fixture()?;
        let field = filter_over_rows(&mut app);
        let clear = mouse_position(
            field.bounds.right() - field.bounds.height / 2,
            field.bounds.y + field.bounds.height / 2,
        );
        let _down = app.handle_message(WM_LBUTTONDOWN, WPARAM(0), clear);
        let _up = app.handle_message(WM_LBUTTONUP, WPARAM(0), clear);
        app.paint();
        assert!(!app.session.filter_visible());
        let _double = app.handle_message(WM_LBUTTONDBLCLK, WPARAM(0), clear);
        let _up = app.handle_message(WM_LBUTTONUP, WPARAM(0), clear);
        assert!(
            app.is_visible(),
            "double-clicking the clear button selected a task"
        );
        app.shutdown();
        Ok(())
    }

    #[test]
    fn query_stays_visible_through_selection_and_empty_results_then_click_away_dismisses()
    -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let (owner, mut app) = fixture()?;
        let mut before = RECT::default();
        // SAFETY: the test window is live and before is writable for this query.
        unsafe {
            GetWindowRect(owner.0, &raw mut before)?;
        }
        app.apply_input_action(InputAction::AppendSearchCharacter('z'));
        assert!(app.session.filter_visible());
        assert_eq!(app.session.switcher().visible_task_count(), 0);
        app.paint();
        assert!(app.renderer.filter.geometry().is_some());
        app.apply_input_action(InputAction::EditSearch(TextCommand::SelectAll));
        assert_eq!(app.session.switcher().filter_editor().selected_text(), "z");
        app.request_redraw();
        assert!(app.session.filter_visible());
        app.apply_input_action(InputAction::AppendSearchCharacter('a'));
        assert_eq!(app.session.switcher().filter(), "a");
        for (key, character, expected) in
            [(0x31, '1', "a1"), (0x62, '2', "a12"), (0x33, '#', "a12#")]
        {
            let _handled = app.handle_message(WM_KEYDOWN, WPARAM(key), LPARAM(0));
            let _handled = app.handle_message(WM_CHAR, WPARAM(character as usize), LPARAM(0));
            assert_eq!(app.session.switcher().filter(), expected);
        }
        assert_altgr_preserves_the_query(&mut app)?;
        app.clear_filter();
        assert!(!app.session.filter_visible());
        assert_eq!(app.session.switcher().visible_task_count(), 2);
        let mut after = RECT::default();
        // SAFETY: the test window remains live and after is writable for the comparison.
        unsafe {
            GetWindowRect(owner.0, &raw mut after)?;
        }
        assert_eq!(before, after);
        app.handle_outside_pointer(before.left + 40, before.top + 40);
        assert!(app.session.is_visible());
        assert!(app.session.open_context_menu());
        app.handle_outside_pointer(before.left - 40, before.top);
        assert!(
            app.session.is_visible(),
            "an open context menu must retain the switcher"
        );
        let _effect = app.session.finish_context_menu(None);
        app.handle_outside_pointer(before.left - 40, before.top);
        assert!(!app.session.is_visible());
        app.session
            .open([SwitchTask::new(1, 10, "Alpha", "editor")], None);
        let _handled = app.handle_message(
            WM_ACTIVATE,
            WPARAM(usize::try_from(WA_INACTIVE).unwrap_or_default()),
            LPARAM(0),
        );
        assert!(
            app.session.is_visible(),
            "an opening that never acquired focus must remain usable"
        );
        let _lost = app.overlay_focus.observe(true);
        let _handled = app.handle_message(
            WM_ACTIVATE,
            WPARAM(usize::try_from(WA_INACTIVE).unwrap_or_default()),
            LPARAM(0),
        );
        assert!(!app.session.is_visible());
        app.shutdown();
        Ok(())
    }

    #[test]
    fn clipboard_copy_cut_paste_and_failed_cut_preserve_the_expected_text() -> Result<()> {
        let settings = alttabio::switcher::SwitcherSessionSettings {
            typed_search: true,
            release_alt_switches: true,
        };
        let mut session = SwitcherSession::new(settings);
        session.open([SwitchTask::new(1, 10, "Alpha", "editor")], None);
        session.replace_filter_selection("Документы 🦀");
        let _effect = session.handle_input(InputAction::EditSearch(TextCommand::SelectAll));
        clipboard_command(
            &mut session,
            TextCommand::Copy,
            || Ok(String::new()),
            |text| {
                assert_eq!(text, "Документы 🦀");
                Ok(())
            },
        )?;
        assert_eq!(session.switcher().filter(), "Документы 🦀");
        let failed = clipboard_command(
            &mut session,
            TextCommand::Cut,
            || Ok(String::new()),
            |_| {
                Err(Error::from_hresult(windows::core::HRESULT(
                    0x8000_4005_u32.cast_signed(),
                )))
            },
        );
        assert!(failed.is_err());
        assert_eq!(session.switcher().filter(), "Документы 🦀");
        clipboard_command(
            &mut session,
            TextCommand::Cut,
            || Ok(String::new()),
            |_| Ok(()),
        )?;
        assert_eq!(session.switcher().filter(), "");
        clipboard_command(
            &mut session,
            TextCommand::Paste,
            || Ok("browser".to_owned()),
            |_| Ok(()),
        )?;
        assert_eq!(session.switcher().filter(), "browser");
        let _effect = session.handle_input(InputAction::EditSearch(TextCommand::Undo));
        assert_eq!(session.switcher().filter(), "");
        Ok(())
    }
}
