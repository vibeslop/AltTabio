use crate::process_info::{ProcessInfo, ProcessInfoCache};
use crate::settings_dialog;
use crate::task_icon::{TaskIcons, has_window_class_icon};
use alttabio::process_identity::ProcessIdentity;
use alttabio::settings::Settings;
use alttabio::switcher::{SwitchTask, WindowCloaking, WindowEligibility, is_switchable_window};
use alttabio::task_query_budget::{
    MAX_CHILD_WINDOWS, MAX_CHILDREN_PER_FRAME, MAX_TASKS, MAX_TOP_LEVEL_WINDOWS,
    can_query_snapshot, title_buffer_capacity,
};
use std::ffi::c_void;
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DWM_CLOAKED_APP, DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetShellWindow, GetWindow,
    GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, Error, Result};

#[cfg(test)]
pub struct EnumeratedTasks {
    pub tasks: Vec<SwitchTask>,
    _icons: TaskIcons,
}

#[cfg(test)]
pub fn enumerate_switchable_windows(settings: &Settings) -> Result<EnumeratedTasks> {
    let mut icons = TaskIcons::default();
    let mut processes = ProcessInfoCache::default();
    let tasks = enumerate_switchable_windows_with_cache(settings, &mut icons, &mut processes)?;
    Ok(EnumeratedTasks {
        tasks,
        _icons: icons,
    })
}

pub fn enumerate_switchable_windows_with_cache(
    settings: &Settings,
    icons: &mut TaskIcons,
    processes: &mut ProcessInfoCache,
) -> Result<Vec<SwitchTask>> {
    let budget = SnapshotQuery::new();
    let current_monitor = if settings.monitor.use_current_monitor_filter {
        Some(crate::win32::monitor_near_cursor()?)
    } else {
        None
    };
    let mut collection = WindowCollection::new(MAX_TOP_LEVEL_WINDOWS);
    let enumerated = unsafe {
        // SAFETY: EnumWindows is synchronous, so `collection` remains exclusively borrowed and live
        // for every invocation of enum_window.
        EnumWindows(
            Some(enum_window),
            LPARAM((&raw mut collection).cast::<c_void>() as isize),
        )
    };
    collection.finish(enumerated)?;
    let shell = unsafe {
        // SAFETY: GetShellWindow has no preconditions and returns a borrowed HWND.
        GetShellWindow()
    };
    let current_process_id = std::process::id();
    icons.begin_snapshot(budget.started);
    processes.begin_snapshot();
    let mut snapshot = SnapshotContext {
        shell,
        current_process_id,
        current_monitor,
        icons,
        processes,
        title_buffer: Vec::new(),
        budget,
    };
    let mut tasks = Vec::with_capacity(32);
    let mut pending_icons = Vec::new();
    for hwnd in collection.handles {
        if tasks.len() == MAX_TASKS || !snapshot.budget.can_query() {
            break;
        }
        if let Some((task, pending_icon)) = create_switch_task(hwnd, tasks.len(), &mut snapshot) {
            tasks.push(task);
            if let Some(pending_icon) = pending_icon {
                pending_icons.push(pending_icon);
            }
        }
    }
    resolve_pending_icons(&mut tasks, pending_icons, &mut snapshot);
    snapshot.icons.finish_snapshot();
    snapshot.processes.prune_unused();
    Ok(tasks)
}

struct PendingWindowIcon {
    task_index: usize,
    hwnd: HWND,
    class_name: String,
    process_identity: ProcessIdentity,
    executable: PathBuf,
    has_class_icon: bool,
}

fn resolve_pending_icons(
    tasks: &mut [SwitchTask],
    mut pending_icons: Vec<PendingWindowIcon>,
    snapshot: &mut SnapshotContext<'_>,
) {
    pending_icons.sort_by_key(|pending| pending.has_class_icon);
    for pending in pending_icons {
        let (icon_executable, allow_fallback_cache) = match hosted_app_executable(
            pending.hwnd,
            &pending.class_name,
            &mut snapshot.budget,
            Some(snapshot.processes),
        ) {
            HostedAppLookup::Resolved(executable) => (executable, true),
            HostedAppLookup::NotHosted | HostedAppLookup::Missing => (pending.executable, true),
            HostedAppLookup::BudgetExhausted => (pending.executable, false),
        };
        if let Some(task) = tasks.get_mut(pending.task_index) {
            task.icon_handle = snapshot.icons.resolve_uncached_for_window(
                pending.hwnd,
                pending.process_identity,
                &icon_executable.to_string_lossy(),
                allow_fallback_cache,
            );
        }
    }
}

struct SnapshotContext<'a> {
    shell: HWND,
    current_process_id: u32,
    current_monitor: Option<HMONITOR>,
    icons: &'a mut TaskIcons,
    processes: &'a mut ProcessInfoCache,
    title_buffer: Vec<u16>,
    budget: SnapshotQuery,
}

struct SnapshotQuery {
    started: Instant,
    remaining_children: usize,
}

impl SnapshotQuery {
    fn new() -> Self {
        Self {
            started: Instant::now(),
            remaining_children: MAX_CHILD_WINDOWS,
        }
    }

    fn can_query(&self) -> bool {
        can_query_snapshot(self.started.elapsed())
    }
}

/// Preallocate outside callbacks. The callback only appends borrowed handles up to this fixed cap.
struct WindowCollection {
    handles: Vec<HWND>,
    limit: usize,
    panicked: bool,
}

impl WindowCollection {
    fn new(limit: usize) -> Self {
        Self {
            handles: Vec::with_capacity(limit),
            limit,
            panicked: false,
        }
    }

    fn is_full(&self) -> bool {
        self.handles.len() >= self.limit
    }

    fn check(&self) -> Result<()> {
        if self.panicked {
            return Err(Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                "Window collection callback panicked",
            ));
        }
        Ok(())
    }

    fn finish(&self, enumerated: Result<()>) -> Result<()> {
        self.check()?;
        if self.is_full() { Ok(()) } else { enumerated }
    }
}

unsafe extern "system" fn enum_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let context = unsafe {
        // SAFETY: the caller passes an exclusive live WindowCollection for synchronous enumeration.
        (lparam.0 as *mut WindowCollection).as_mut()
    };
    let Some(context) = context else {
        return false.into();
    };

    let result = catch_unwind(AssertUnwindSafe(|| {
        if !context.is_full() {
            context.handles.push(hwnd);
        }
    }));
    context.panicked = result.is_err();
    (result.is_ok() && !context.is_full()).into()
}

fn create_switch_task(
    hwnd: HWND,
    index: usize,
    snapshot: &mut SnapshotContext<'_>,
) -> Option<(SwitchTask, Option<PendingWindowIcon>)> {
    let is_visible = unsafe {
        // SAFETY: HWND is borrowed from EnumWindows; a vanished window is not visible.
        IsWindowVisible(hwnd).as_bool()
    };
    if !is_visible || hwnd == snapshot.shell {
        return None;
    }
    let extended_style = unsafe {
        // SAFETY: HWND is supplied by EnumWindows and GWL_EXSTYLE requests a scalar style value.
        GetWindowLongPtrW(hwnd, GWL_EXSTYLE)
    };
    let is_tool_window =
        (extended_style & isize::try_from(WS_EX_TOOLWINDOW.0).unwrap_or_default()) != 0;
    if is_tool_window {
        return None;
    }
    let is_app_window =
        (extended_style & isize::try_from(WS_EX_APPWINDOW.0).unwrap_or_default()) != 0;
    let has_owner = unsafe {
        // SAFETY: HWND is supplied by EnumWindows; a missing owner is represented as an error/null.
        GetWindow(hwnd, GW_OWNER).is_ok()
    };
    if has_owner && !is_app_window {
        return None;
    }
    let matches_monitor_filter = snapshot.current_monitor.is_none_or(|current_monitor| {
        (unsafe {
            // SAFETY: HWND is supplied by EnumWindows and nearest-monitor fallback is requested.
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
        }) == current_monitor
    });
    if !matches_monitor_filter {
        return None;
    }
    let title = window_title(hwnd, &mut snapshot.title_buffer);
    if title.trim().is_empty() {
        return None;
    }
    let class_name = window_class_name(hwnd);
    let mut process_id = 0;
    unsafe {
        // SAFETY: `process_id` is writable and HWND is supplied by EnumWindows.
        GetWindowThreadProcessId(hwnd, Some(&raw mut process_id));
    }
    let is_current_process =
        excludes_current_process_window(process_id, snapshot.current_process_id, &class_name);
    if is_current_process {
        return None;
    }
    let eligibility = WindowEligibility {
        title: &title,
        class_name: &class_name,
        is_visible,
        is_current_process,
        cloaking: window_cloaking(hwnd),
        is_tool_window,
        has_owner,
        is_app_window,
        matches_monitor_filter,
    };
    if !is_switchable_window(&eligibility) {
        return None;
    }
    if !snapshot.budget.can_query() {
        return None;
    }

    let process = snapshot.processes.query(process_id);
    let (icon_handle, pending_icon) =
        if let Some(cached) = snapshot.icons.cached_window_icon(hwnd, process.identity) {
            (cached, None)
        } else {
            let pending = PendingWindowIcon {
                task_index: index,
                hwnd,
                class_name,
                process_identity: process.identity,
                executable: process.executable.clone(),
                has_class_icon: has_window_class_icon(hwnd),
            };
            (0, Some(pending))
        };
    Some((
        SwitchTask::new(
            index + 1,
            hwnd.0 as isize,
            &title,
            process.executable_stem(),
        )
        .with_process_identity(process.identity)
        .with_icon_handle(icon_handle),
        pending_icon,
    ))
}

fn excludes_current_process_window(
    process_id: u32,
    current_process_id: u32,
    class_name: &str,
) -> bool {
    process_id == current_process_id && class_name != settings_dialog::WINDOW_CLASS_NAME
}

#[derive(Debug, Eq, PartialEq)]
enum HostedAppLookup {
    NotHosted,
    Resolved(PathBuf),
    Missing,
    BudgetExhausted,
}

fn hosted_app_executable(
    hwnd: HWND,
    class_name: &str,
    budget: &mut SnapshotQuery,
    mut processes: Option<&mut ProcessInfoCache>,
) -> HostedAppLookup {
    if class_name != "ApplicationFrameWindow" {
        return HostedAppLookup::NotHosted;
    }
    if budget.remaining_children == 0 || !budget.can_query() {
        return HostedAppLookup::BudgetExhausted;
    }
    let mut children = WindowCollection::new(budget.remaining_children.min(MAX_CHILDREN_PER_FRAME));
    unsafe {
        // SAFETY: children is exclusively borrowed for synchronous callbacks. EnumChildWindows'
        // return value is documented as unused; the callback only collects borrowed handles.
        let _unused = EnumChildWindows(
            Some(hwnd),
            Some(enum_window),
            LPARAM((&raw mut children).cast::<c_void>() as isize),
        );
    }
    budget.remaining_children -= children.handles.len();
    if let Err(error) = children.check() {
        eprintln!("Could not collect hosted app windows: {error}");
        return HostedAppLookup::Missing;
    }
    let truncated_children = children.is_full();
    for child in children.handles {
        if !budget.can_query() {
            return HostedAppLookup::BudgetExhausted;
        }
        if window_class_name(child) != "Windows.UI.Core.CoreWindow" {
            continue;
        }
        let mut process_id = 0;
        unsafe {
            // SAFETY: child is borrowed; process_id is writable for this synchronous query.
            GetWindowThreadProcessId(child, Some(&raw mut process_id));
        }
        let executable = if let Some(cache) = processes.as_deref_mut() {
            let info = cache.query(process_id);
            (!info.executable.as_os_str().is_empty()).then_some(info.executable)
        } else {
            ProcessInfo::query(process_id)
                .ok()
                .map(|process| process.executable)
        };
        if let Some(executable) = executable {
            return HostedAppLookup::Resolved(executable);
        }
    }
    if truncated_children {
        HostedAppLookup::BudgetExhausted
    } else {
        HostedAppLookup::Missing
    }
}

fn window_title(hwnd: HWND, buffer: &mut Vec<u16>) -> String {
    let length = unsafe {
        // SAFETY: HWND is supplied by EnumWindows.
        GetWindowTextLengthW(hwnd)
    };
    if length <= 0 {
        return String::new();
    }
    let capacity = title_buffer_capacity(length);
    buffer.resize(capacity, 0);
    let written = unsafe {
        // SAFETY: `buffer` is writable and HWND is supplied by EnumWindows.
        GetWindowTextW(hwnd, buffer)
    };
    utf16_prefix(buffer, written)
}

pub fn window_class_name(hwnd: HWND) -> String {
    let mut buffer = [0_u16; 256];
    let written = unsafe {
        // SAFETY: `buffer` is writable and HWND is supplied by EnumWindows.
        GetClassNameW(hwnd, &mut buffer)
    };
    utf16_prefix(&buffer, written)
}

fn utf16_prefix(buffer: &[u16], written: i32) -> String {
    let length = usize::try_from(written).unwrap_or_default();
    String::from_utf16_lossy(buffer.get(..length).unwrap_or_default())
}

fn window_cloaking(hwnd: HWND) -> WindowCloaking {
    let mut cloaked = 0_u32;
    let result = unsafe {
        // SAFETY: `cloaked` is writable for its exact byte size and HWND is supplied by EnumWindows.
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            u32::try_from(size_of::<u32>()).unwrap_or_default(),
        )
    };
    if result.is_err() {
        return WindowCloaking::None;
    }
    classify_cloaking(cloaked)
}

fn classify_cloaking(flags: u32) -> WindowCloaking {
    match flags {
        0 => WindowCloaking::None,
        DWM_CLOAKED_APP => WindowCloaking::Application,
        _ => WindowCloaking::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{HINSTANCE, LRESULT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWM_CLOAKED_INHERITED, DWM_CLOAKED_SHELL};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassExW, WNDCLASSEXW, WS_POPUP,
    };
    use windows::core::{Error, w};

    #[test]
    fn enumeration_callback_stops_without_growing_either_handle_batch() {
        for limit in [MAX_TOP_LEVEL_WINDOWS, MAX_CHILDREN_PER_FRAME, 0] {
            let mut collection = WindowCollection::new(limit);
            let capacity = collection.handles.capacity();
            for index in 0..10_000 {
                // SAFETY: the synchronous callback only stores this scalar handle. The context
                // is live and exclusively borrowed, and no Windows API dereferences the handle.
                let keep_going = unsafe {
                    enum_window(
                        HWND((index + 1) as *mut _),
                        LPARAM((&raw mut collection).cast::<c_void>() as isize),
                    )
                };
                assert_eq!(keep_going.as_bool(), index + 1 < limit);
            }
            assert_eq!(collection.handles.len(), limit);
            assert_eq!(collection.handles.capacity(), capacity);
            assert!(collection.check().is_ok());
        }
    }

    #[test]
    fn deliberate_cap_stop_succeeds_but_native_errors_and_panics_do_not() {
        let failure = || Error::from(windows::core::HRESULT(0x8000_4005_u32.cast_signed()));
        let mut collection = WindowCollection::new(1);
        assert!(collection.finish(Err(failure())).is_err());
        collection.handles.push(HWND::default());
        assert!(collection.finish(Err(failure())).is_ok());
        collection.panicked = true;
        assert!(collection.finish(Err(failure())).is_err());
    }

    #[test]
    fn only_exclusively_application_cloaked_windows_are_recoverable_tasks() {
        assert_eq!(classify_cloaking(0), WindowCloaking::None);
        assert_eq!(
            classify_cloaking(DWM_CLOAKED_APP),
            WindowCloaking::Application
        );
        for flags in [
            DWM_CLOAKED_SHELL,
            DWM_CLOAKED_INHERITED,
            DWM_CLOAKED_APP | DWM_CLOAKED_SHELL,
            DWM_CLOAKED_APP | DWM_CLOAKED_INHERITED,
            DWM_CLOAKED_APP | DWM_CLOAKED_SHELL | DWM_CLOAKED_INHERITED,
            8,
            DWM_CLOAKED_APP | 8,
        ] {
            assert_eq!(classify_cloaking(flags), WindowCloaking::Other);
        }
    }
    #[test]
    fn hosted_frame_uses_core_window_executable() -> Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::{
            UnregisterClassW, WINDOW_EX_STYLE, WS_CHILD,
        };

        struct TestClass(HINSTANCE);
        impl Drop for TestClass {
            fn drop(&mut self) {
                if let Err(error) = unsafe {
                    // SAFETY: all windows of this test-owned class have been dropped first.
                    UnregisterClassW(w!("Windows.UI.Core.CoreWindow"), Some(self.0))
                } {
                    eprintln!("Could not unregister the test class: {error}");
                }
            }
        }
        struct TestWindow(HWND);
        impl Drop for TestWindow {
            fn drop(&mut self) {
                // SAFETY: the test owns this window on the current thread.
                if let Err(error) = unsafe { DestroyWindow(self.0) } {
                    eprintln!("Could not destroy the test window: {error}");
                }
            }
        }

        unsafe extern "system" fn test_proc(
            hwnd: HWND,
            message: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            catch_unwind(|| {
                // SAFETY: Windows supplies this procedure's arguments; no Rust window state exists.
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            })
            .unwrap_or_default()
        }
        let instance = crate::win32::module_instance()?;
        let class = WNDCLASSEXW {
            cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or_default(),
            lpfnWndProc: Some(test_proc),
            hInstance: instance,
            lpszClassName: w!("Windows.UI.Core.CoreWindow"),
            ..Default::default()
        };
        // SAFETY: the callback contains panics and forwards to Windows; the class name is static.
        if unsafe { RegisterClassExW(&raw const class) } == 0 {
            return Err(Error::from_thread());
        }
        let _class = TestClass(instance);
        // SAFETY: this thread owns both hidden windows; their guards destroy child before parent.
        let parent = TestWindow(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("Frame test"),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                Some(instance),
                None,
            )?
        });
        let query = |class| hosted_app_executable(parent.0, class, &mut SnapshotQuery::new(), None);
        assert_eq!(query("ApplicationFrameWindow"), HostedAppLookup::Missing);
        // SAFETY: parent is live; the child class is registered above and remains live until drop.
        let _child = TestWindow(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                class.lpszClassName,
                w!("App test"),
                WS_CHILD,
                0,
                0,
                10,
                10,
                Some(parent.0),
                None,
                Some(instance),
                None,
            )?
        });
        let executable = ProcessInfo::query(std::process::id())?.executable;
        assert!(!executable.as_os_str().is_empty());
        assert_eq!(
            query("ApplicationFrameWindow"),
            HostedAppLookup::Resolved(executable)
        );
        assert_eq!(query("OtherWindowClass"), HostedAppLookup::NotHosted);
        let mut exhausted = SnapshotQuery::new();
        exhausted.remaining_children = 0;
        assert_eq!(
            hosted_app_executable(parent.0, "ApplicationFrameWindow", &mut exhausted, None),
            HostedAppLookup::BudgetExhausted
        );
        Ok(())
    }

    #[test]
    fn own_visible_dialogs_are_not_excluded_from_switching() {
        let current_process_id = 42;

        assert!(!excludes_current_process_window(
            current_process_id,
            current_process_id,
            settings_dialog::WINDOW_CLASS_NAME,
        ));
        assert!(excludes_current_process_window(
            current_process_id,
            current_process_id,
            "AltTabioRustOverlay",
        ));
        assert!(!excludes_current_process_window(
            current_process_id + 1,
            current_process_id,
            "EditorWindow",
        ));
    }

    struct UnresponsiveClassWindow {
        hwnd: HWND,
        stop: std::sync::mpsc::SyncSender<()>,
        thread: Option<std::thread::JoinHandle<Result<()>>>,
    }

    impl UnresponsiveClassWindow {
        fn new() -> Self {
            use std::sync::mpsc;
            use std::time::Duration;
            use windows::Win32::UI::WindowsAndMessaging::{
                IDI_APPLICATION, LoadIconW, UnregisterClassW, WINDOW_EX_STYLE,
            };

            let (ready, window) = mpsc::sync_channel(1);
            let (stop, stopped) = mpsc::sync_channel(1);
            let thread = std::thread::spawn(move || -> Result<()> {
                let instance = crate::win32::module_instance()?;
                // SAFETY: this shared stock icon stays valid for the class lifetime.
                let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }?;
                let class = WNDCLASSEXW {
                    cbSize: u32::try_from(size_of::<WNDCLASSEXW>()).unwrap_or_default(),
                    lpfnWndProc: Some(busy_class_proc),
                    hInstance: instance,
                    hIcon: icon,
                    lpszClassName: w!("AltTabioTaskQueryBusyClassIconTest"),
                    ..Default::default()
                };
                // SAFETY: the class has a static name and panic-contained callback.
                if unsafe { RegisterClassExW(&raw const class) } == 0 {
                    return Err(Error::from_thread());
                }
                // SAFETY: this worker uniquely owns the hidden window.
                let created = unsafe {
                    CreateWindowExW(
                        WINDOW_EX_STYLE::default(),
                        class.lpszClassName,
                        w!("Busy class-icon window"),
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
                };
                if let Ok(hwnd) = created {
                    assert!(ready.send(hwnd.0 as isize).is_ok());
                    assert!(stopped.recv().is_ok());
                    // SAFETY: this worker destroys its window before unregistering its class.
                    unsafe { DestroyWindow(hwnd) }?;
                }
                // SAFETY: no surviving windows reference this class.
                unsafe { UnregisterClassW(class.lpszClassName, Some(instance)) }?;
                created.map(|_| ())
            });
            let hwnd = window
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or_else(|error| panic!("busy class fixture unavailable: {error}"));
            Self {
                hwnd: HWND(hwnd as *mut _),
                stop,
                thread: Some(thread),
            }
        }
    }

    impl Drop for UnresponsiveClassWindow {
        fn drop(&mut self) {
            assert!(self.stop.send(()).is_ok());
            if let Some(thread) = self.thread.take() {
                assert!(thread.join().is_ok_and(|result| result.is_ok()));
            }
        }
    }

    struct DynamicOnlyWindow(HWND);

    impl Drop for DynamicOnlyWindow {
        fn drop(&mut self) {
            // SAFETY: this thread uniquely owns the hidden test window.
            if let Err(error) = unsafe { DestroyWindow(self.0) } {
                eprintln!("Could not destroy dynamic test window: {error}");
            }
        }
    }

    unsafe extern "system" fn busy_class_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        catch_unwind(|| {
            // SAFETY: Windows supplies these arguments; no Rust window state exists.
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        })
        .unwrap_or_default()
    }

    #[test]
    fn slow_class_icon_window_does_not_starve_dynamic_only_window_icons() -> Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::{
            ICON_BIG, IDI_APPLICATION, LoadIconW, SendMessageW, WINDOW_EX_STYLE, WM_SETICON,
        };

        let busy = UnresponsiveClassWindow::new();
        let dynamic = DynamicOnlyWindow(unsafe {
            // SAFETY: STATIC has no class icon and this thread owns the hidden window.
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("Dynamic icon window"),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                None,
                None,
            )?
        });
        let stock = unsafe {
            // SAFETY: IDI_APPLICATION is a shared system icon valid for the process lifetime.
            LoadIconW(None, IDI_APPLICATION)?
        };
        unsafe {
            // SAFETY: this thread owns `dynamic` and `stock` stays live for its lifetime.
            SendMessageW(
                dynamic.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        assert!(has_window_class_icon(busy.hwnd));
        assert!(!has_window_class_icon(dynamic.0));

        let mut icons = TaskIcons::default();
        let mut processes = ProcessInfoCache::default();
        let budget = SnapshotQuery::new();
        icons.begin_snapshot(budget.started);
        processes.begin_snapshot();
        let mut snapshot = SnapshotContext {
            shell: HWND::default(),
            current_process_id: std::process::id(),
            current_monitor: None,
            icons: &mut icons,
            processes: &mut processes,
            title_buffer: Vec::new(),
            budget,
        };
        let mut tasks = vec![
            SwitchTask::new(1, busy.hwnd.0 as isize, "Busy 1", "busy"),
            SwitchTask::new(2, busy.hwnd.0 as isize, "Busy 2", "busy"),
            SwitchTask::new(3, busy.hwnd.0 as isize, "Busy 3", "busy"),
            SwitchTask::new(4, busy.hwnd.0 as isize, "Busy 4", "busy"),
            SwitchTask::new(5, dynamic.0.0 as isize, "Dynamic", "dynamic"),
        ];
        let mut pending: Vec<PendingWindowIcon> = (0..4)
            .map(|index| PendingWindowIcon {
                task_index: index,
                hwnd: busy.hwnd,
                class_name: String::from("AltTabioTaskQueryBusyClassIconTest"),
                process_identity: ProcessIdentity::new(
                    std::process::id(),
                    u64::try_from(index + 1).unwrap_or_default(),
                ),
                executable: PathBuf::new(),
                has_class_icon: has_window_class_icon(busy.hwnd),
            })
            .collect();
        pending.push(PendingWindowIcon {
            task_index: 4,
            hwnd: dynamic.0,
            class_name: String::from("STATIC"),
            process_identity: ProcessIdentity::new(std::process::id(), 5),
            executable: PathBuf::new(),
            has_class_icon: has_window_class_icon(dynamic.0),
        });
        resolve_pending_icons(&mut tasks, pending, &mut snapshot);
        snapshot.icons.finish_snapshot();

        for task in &tasks[..4] {
            assert_ne!(
                task.icon_handle, 0,
                "each slow class-icon window must still receive its class icon"
            );
        }
        assert_ne!(
            tasks[4].icon_handle, 0,
            "a dynamic-only window behind slow class-icon windows must not lose its icon"
        );
        Ok(())
    }
}
