//! A nonactivating, per-pixel-alpha query display. It owns no switcher state or input focus.

mod paint;
mod text;

use crate::app_messages::{FilterPointerAction, WM_CLEAR_FILTER, WM_FILTER_POINTER};
use crate::win32::{module_instance, point_from_lparam, rect_from_native, set_window_user_data};
use alttabio::dialog_layout::Rect;
use alttabio::filter_feedback::popup_bounds;
use alttabio::overlay_layout::ListStyle;
use alttabio::text_edit::QueryText;
use alttabio::theme::ResolvedTheme;
use paint::Painter;
use std::cell::Cell;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MK_SHIFT};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CREATESTRUCTW, CS_DBLCLKS, CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA,
    GetWindowLongPtrW, GetWindowRect, IDC_ARROW, LoadCursorW, MA_NOACTIVATE, PostMessageW,
    RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCCREATE, WM_NCDESTROY, WNDCLASSEXW,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::{Error, Result, w};

const CLASS_NAME: windows::core::PCWSTR = w!("AltTabioFilterFeedback");

#[derive(PartialEq)]
struct Frame {
    query: String,
    caret: usize,
    selection: std::ops::Range<usize>,
    bounds: Rect,
    dpi: u16,
    theme: ResolvedTheme,
    style: ListStyle,
}

impl Frame {
    fn matches_editor(&self, editor: &QueryText, theme: ResolvedTheme, style: ListStyle) -> bool {
        self.query == editor.text()
            && self.caret == editor.caret()
            && self.selection == editor.selection()
            && self.theme == theme
            && self.style == style
    }
}

struct Events {
    owner: HWND,
    clear_start: Cell<bool>,
    selecting: Cell<bool>,
    clear_width: Cell<i32>,
    hovering: Cell<bool>,
    post_failure: Cell<Option<Error>>,
    destroyed: Cell<bool>,
}

pub(crate) struct FilterPopup {
    hwnd: HWND,
    events: Option<Box<Events>>,
    painter: Painter,
    frame: Option<Frame>,
    shown: Cell<bool>,
}

impl FilterPopup {
    pub fn new(owner: HWND) -> Result<Self> {
        let instance = module_instance()?;
        let cursor = unsafe {
            // SAFETY: IDC_ARROW is a shared cursor; no ownership transfers.
            LoadCursorW(None, IDC_ARROW)
        }?;
        let class = WNDCLASSEXW {
            style: CS_DBLCLKS,
            cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or_default(),
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: cursor,
            lpszClassName: CLASS_NAME,
            ..WNDCLASSEXW::default()
        };
        if unsafe {
            // SAFETY: the initialized class and its static name outlive the synchronous call.
            RegisterClassExW(&raw const class)
        } == 0
        {
            let error = Error::from_thread();
            if error.code() != ERROR_CLASS_ALREADY_EXISTS.to_hresult() {
                return Err(error);
            }
        }
        let painter = Painter::new()?;
        let mut events = Box::new(Events {
            owner,
            clear_start: Cell::new(false),
            selecting: Cell::new(false),
            clear_width: Cell::new(0),
            hovering: Cell::new(false),
            post_failure: Cell::new(None),
            destroyed: Cell::new(false),
        });
        let hwnd = unsafe {
            // SAFETY: the Box allocation remains stable, moves into this owner after creation,
            // and is freed only after DestroyWindow has removed every callback reference.
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                CLASS_NAME,
                w!("AltTabio filter"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                Some(owner),
                None,
                Some(instance),
                Some((&raw mut *events).cast()),
            )
        }?;
        Ok(Self {
            hwnd,
            events: Some(events),
            painter,
            frame: None,
            shown: Cell::new(false),
        })
    }

    pub fn update(
        &mut self,
        owner: HWND,
        editor: &QueryText,
        theme: ResolvedTheme,
        style: ListStyle,
    ) -> Result<()> {
        self.check_events()?;
        let hover = self
            .events
            .as_ref()
            .is_some_and(|events| events.hovering.get());
        if self.painter.hover_clear != hover {
            self.painter.hover_clear = hover;
            self.frame = None;
        }
        if self.shown.get()
            && !self
                .events
                .as_ref()
                .is_some_and(|events| events.destroyed.get())
            && self
                .frame
                .as_ref()
                .is_some_and(|frame| frame.matches_editor(editor, theme, style))
        {
            return Ok(());
        }
        let mut panel = RECT::default();
        let window_dpi = unsafe {
            // SAFETY: owner is the live borrowed overlay and panel is writable for the call.
            GetWindowRect(owner, &raw mut panel)?;
            GetDpiForWindow(owner)
        };
        let panel = rect_from_native(panel);
        let layout = style.resolve(window_dpi, (panel.width, panel.height));
        let Some(bounds) = popup_bounds(panel, layout) else {
            self.hide();
            return Ok(());
        };
        let frame = Frame {
            query: editor.text().to_owned(),
            caret: editor.caret(),
            selection: editor.selection(),
            bounds,
            dpi: layout.dpi,
            theme,
            style,
        };
        if self.frame.as_ref() != Some(&frame) {
            let surface =
                self.painter
                    .draw_editor(editor, bounds.width, bounds.height, frame.dpi, theme)?;
            let position = POINT {
                x: bounds.x,
                y: bounds.y,
            };
            surface.present(self.hwnd, position)?;
            if let Some(events) = &self.events {
                events.clear_width.set(i32::from(frame.dpi) * 32 / 96);
            }
            self.frame = Some(frame);
        }
        if !self.shown.replace(true) {
            unsafe {
                // SAFETY: the owned popup has valid layered contents and this show cannot activate
                // it. Its owner keeps it above the switcher without making it independently topmost.
                let _previous_visibility = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        Ok(())
    }

    pub fn hide(&self) {
        let was_shown = self.shown.replace(false);
        if let Some(events) = &self.events {
            events.clear_start.set(false);
            events.hovering.set(false);
            events.selecting.set(false);
            if events.destroyed.get() {
                return;
            }
        }
        if !was_shown {
            return;
        }
        unsafe {
            // SAFETY: the popup remains live until this wrapper is dropped.
            let _previous_visibility = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    /// Move, size, DPI, and work-area notifications invalidate the cached placement.
    pub fn invalidate_geometry(&mut self) {
        self.frame = None;
    }

    pub fn visible_bounds(&self) -> Option<Rect> {
        if self
            .events
            .as_ref()
            .is_some_and(|events| events.destroyed.get())
        {
            return None;
        }
        // SAFETY: the owned popup remains live and this only reads its visibility.
        if !unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(self.hwnd) }.as_bool()
        {
            return None;
        }
        self.frame.as_ref().map(|frame| frame.bounds)
    }

    pub fn hit_test(&self, x: i32) -> Result<usize> {
        let Some(frame) = &self.frame else {
            return Ok(0);
        };
        let position = self.painter.hit_test(x, frame.dpi)?;
        let mut utf16 = 0;
        for (byte, character) in frame.query.char_indices() {
            if utf16 >= position {
                return Ok(byte);
            }
            utf16 += u32::try_from(character.len_utf16()).unwrap_or(1);
        }
        Ok(frame.query.len())
    }

    pub fn check_events(&self) -> Result<()> {
        if let Some(error) = self
            .events
            .as_ref()
            .and_then(|events| events.post_failure.take())
        {
            Err(error)
        } else {
            Ok(())
        }
    }
}

impl Drop for FilterPopup {
    fn drop(&mut self) {
        if self
            .events
            .as_ref()
            .is_some_and(|events| events.destroyed.get())
        {
            return;
        }
        let result = unsafe {
            // SAFETY: this wrapper uniquely owns the popup HWND and its callback state is live.
            DestroyWindow(self.hwnd)
        };
        if let Err(error) = result {
            if let Some(events) = self.events.take() {
                let _retained = Box::leak(events);
            }
            eprintln!("Could not destroy the filter popup: {error}");
        }
        if let Err(error) = self.check_events() {
            eprintln!("Could not detach the filter popup: {error}");
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let handled = catch_unwind(AssertUnwindSafe(|| {
        handle_window_message(hwnd, message, wparam, lparam)
    }))
    .ok()
    .flatten();
    handled.unwrap_or_else(|| unsafe {
        // SAFETY: unhandled messages retain the original parameters required by DefWindowProcW.
        DefWindowProcW(hwnd, message, wparam, lparam)
    })
}

fn handle_window_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    if message == WM_MOUSEACTIVATE {
        return Some(LRESULT(isize::try_from(MA_NOACTIVATE).unwrap_or_default()));
    }
    if message == WM_NCCREATE {
        let create = unsafe {
            // SAFETY: WM_NCCREATE supplies this structure for the callback duration.
            (lparam.0 as *const CREATESTRUCTW).as_ref()
        }?;
        let attached = unsafe {
            // SAFETY: CreateWindowExW passed a stable Events Box whose owner outlives the HWND.
            set_window_user_data(hwnd, create.lpCreateParams as isize)
        };
        return Some(LRESULT(isize::from(attached.is_ok())));
    }
    let events = unsafe {
        // SAFETY: user data is either zero or the stable Events Box owned by FilterPopup.
        (GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Events).as_ref()
    }?;
    match message {
        WM_NCDESTROY => {
            events.destroyed.set(true);
            if let Err(error) = unsafe {
                // SAFETY: zero removes this procedure's reference to the Box before it is freed.
                set_window_user_data(hwnd, 0)
            } {
                events.post_failure.set(Some(error));
            }
            None
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let x = point_from_lparam(lparam).x;
            let clear = x < events.clear_width.get();
            events.clear_start.set(clear);
            events.selecting.set(!clear);
            if !clear {
                post_pointer(
                    events,
                    x,
                    if message == WM_LBUTTONDBLCLK {
                        FilterPointerAction::SelectAll
                    } else if wparam.0 & MK_SHIFT.0 as usize != 0 {
                        FilterPointerAction::ExtendSelection
                    } else {
                        FilterPointerAction::PlaceCaret
                    },
                );
            }
            Some(LRESULT(0))
        }
        WM_MOUSEMOVE if events.selecting.get() && wparam.0 & MK_LBUTTON.0 as usize != 0 => {
            post_pointer(
                events,
                point_from_lparam(lparam).x,
                FilterPointerAction::ExtendSelection,
            );
            Some(LRESULT(0))
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE => {
            let hot =
                message == WM_MOUSEMOVE && point_from_lparam(lparam).x < events.clear_width.get();
            if hot != events.hovering.replace(hot) {
                if hot {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: u32::try_from(size_of::<TRACKMOUSEEVENT>()).unwrap_or_default(),
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        ..Default::default()
                    };
                    // SAFETY: hwnd is the live popup receiving this mouse event.
                    if let Err(error) = unsafe { TrackMouseEvent(&raw mut track) } {
                        events.post_failure.set(Some(error));
                    }
                }
                post_pointer(events, 0, FilterPointerAction::HoverClear);
            }
            Some(LRESULT(0))
        }
        WM_LBUTTONUP => {
            events.selecting.set(false);
            if events.clear_start.replace(false)
                && point_from_lparam(lparam).x < events.clear_width.get()
                && let Err(error) = unsafe {
                    // SAFETY: the owner outlives its popup and the bounded event has no pointers.
                    PostMessageW(Some(events.owner), WM_CLEAR_FILTER, WPARAM(0), LPARAM(0))
                }
            {
                events.post_failure.set(Some(error));
            }
            Some(LRESULT(0))
        }
        _ => None,
    }
}

fn post_pointer(events: &Events, x: i32, action: FilterPointerAction) {
    if let Err(error) = unsafe {
        // SAFETY: the owner outlives this callback's popup. Coordinates and selection mode are
        // scalar values; text measurement and model changes happen later on the app thread.
        PostMessageW(
            Some(events.owner),
            WM_FILTER_POINTER,
            WPARAM(usize::try_from(x).unwrap_or_default()),
            LPARAM(action as isize),
        )
    } {
        events.post_failure.set(Some(error));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win32::ComApartment;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, SendMessageW,
    };

    fn style(compact: bool) -> ListStyle {
        ListStyle {
            numbers: false,
            compact,
            scale: alttabio::settings::ListScale::Normal,
            search: true,
            preview: true,
        }
    }

    struct Owner(HWND);

    impl Drop for Owner {
        fn drop(&mut self) {
            // SAFETY: the test uniquely owns this hidden window on its creating thread.
            assert!(unsafe { DestroyWindow(self.0) }.is_ok());
        }
    }

    #[test]
    fn unchanged_redraws_reuse_the_popup_until_editor_or_geometry_changes() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let mut popup = FilterPopup::new(HWND::default())?;
        let mut editor = QueryText::default();
        editor.insert("filter");
        popup.frame = Some(Frame {
            query: editor.text().to_owned(),
            caret: editor.caret(),
            selection: editor.selection(),
            bounds: Rect::new(0, 0, 200, 40),
            dpi: 96,
            theme: ResolvedTheme::Dark,
            style: style(true),
        });
        popup.shown.set(true);
        for _ in 0..10 {
            popup.update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))?;
        }
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Light, style(true))
                .is_err()
        );
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Dark, style(false))
                .is_err()
        );
        let _changed = editor.command(alttabio::text_edit::TextCommand::SelectAll);
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))
                .is_err()
        );
        let _changed = editor.command(alttabio::text_edit::TextCommand::End);
        let _changed = editor.command(alttabio::text_edit::TextCommand::Left);
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))
                .is_err()
        );
        editor.insert("new");
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))
                .is_err()
        );
        editor = QueryText::default();
        editor.insert("filter");
        popup.update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))?;
        popup.invalidate_geometry();
        assert!(
            popup
                .update(HWND::default(), &editor, ResolvedTheme::Dark, style(true))
                .is_err()
        );
        // SAFETY: the test owns this window and never asked Windows to show it.
        assert!(!unsafe { IsWindowVisible(popup.hwnd) }.as_bool());
        Ok(())
    }

    #[test]
    fn popup_keeps_owner_geometry_and_focus_and_posts_clear_as_an_event() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let owner = Owner(unsafe {
            // SAFETY: STATIC is a system class and the test owns this hidden popup.
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("Filter popup test"),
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
        let mut original = RECT::default();
        let foreground = unsafe {
            // SAFETY: the test owner is live and original is writable for this query.
            GetWindowRect(owner.0, &raw mut original)?;
            GetForegroundWindow()
        };
        let mut popup = FilterPopup::new(owner.0)?;
        let mut editor = alttabio::text_edit::QueryText::default();
        editor.insert("firefox");
        popup.update(owner.0, &editor, ResolvedTheme::Dark, style(true))?;
        let mut current = RECT::default();
        let mut bounds = RECT::default();
        unsafe {
            // SAFETY: both owned windows are live and the output rectangles remain writable.
            GetWindowRect(owner.0, &raw mut current)?;
            GetWindowRect(popup.hwnd, &raw mut bounds)?;
            assert!(IsWindowVisible(popup.hwnd).as_bool());
            assert_eq!(GetForegroundWindow(), foreground);
        }
        assert_eq!(current, original);
        assert!(bounds.left > original.left && bounds.right < original.right);
        assert!(bounds.top > original.top && bounds.bottom < original.bottom);
        // SAFETY: the owned fixture is still live and DPI is a scalar query.
        let dpi = unsafe { GetDpiForWindow(owner.0) };
        let expected = popup_bounds(
            rect_from_native(original),
            style(true).resolve(dpi, (900, 600)),
        );
        assert_eq!(expected, Some(rect_from_native(bounds)));
        let mut message = MSG::default();
        let click = |x: i32| {
            let point = LPARAM(
                isize::try_from((18_u32 << 16) | u32::try_from(x).unwrap_or_default())
                    .unwrap_or_default(),
            );
            unsafe {
                // SAFETY: these scalar mouse messages target only this test-owned popup.
                SendMessageW(popup.hwnd, WM_LBUTTONDOWN, Some(WPARAM(0)), Some(point));
                SendMessageW(popup.hwnd, WM_LBUTTONUP, Some(WPARAM(0)), Some(point));
            }
        };
        click(50);
        unsafe {
            // SAFETY: message is writable, and the filter restricts the read to our owner's event.
            assert!(
                !PeekMessageW(
                    &raw mut message,
                    Some(owner.0),
                    WM_CLEAR_FILTER,
                    WM_CLEAR_FILTER,
                    PM_REMOVE
                )
                .as_bool()
            );
        }
        click(10);
        unsafe {
            // SAFETY: the same writable output reads only the queued clear event for our owner.
            assert!(
                PeekMessageW(
                    &raw mut message,
                    Some(owner.0),
                    WM_CLEAR_FILTER,
                    WM_CLEAR_FILTER,
                    PM_REMOVE
                )
                .as_bool()
            );
        }
        popup.hide();
        // SAFETY: the popup is still owned and this only queries its visibility.
        assert!(!unsafe { IsWindowVisible(popup.hwnd) }.as_bool());
        drop(owner);
        assert!(
            popup
                .events
                .as_ref()
                .is_some_and(|events| events.destroyed.get())
        );
        Ok(())
    }
}
