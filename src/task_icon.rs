use crate::win32::wide;
use alttabio::process_identity::ProcessIdentity;
use alttabio::task_query_budget::{IconQueryBudget, can_query_snapshot};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::rc::{Rc, Weak};
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::UI::Shell::PropertiesSystem::{
    IPropertyStore, PSGetPropertyKeyFromName, SHGetPropertyStoreForWindow,
};
use windows::Win32::UI::Shell::{
    BHID_SFUIObject, ExtractIconExW, IExtractIconW, IShellItem, SHCreateItemFromParsingName,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CopyIcon, DestroyIcon, GCLP_HICON, GCLP_HICONSM, GetClassLongPtrW, HICON, ICON_BIG, ICON_SMALL,
    ICON_SMALL2, IsWindow, SMTO_ABORTIFHUNG, SMTO_BLOCK, SendMessageTimeoutW, WM_GETICON,
};
use windows::core::{BSTR, Error, PCWSTR, Result, w};

const MAX_CACHED_WINDOW_ICONS: usize = 256;
const MAX_CACHED_FILE_ICONS: usize = 128;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct WindowCacheKey {
    hwnd: isize,
    process_identity: ProcessIdentity,
}

enum CachedWindowIcon {
    Owned(TaggedIcon),
    Executable(String),
    PackagedApp(String),
}

struct CachedWindowEntry {
    icon: CachedWindowIcon,
    last_seen: u64,
}

struct TaggedIcon {
    id: u64,
    icon: OwnedIcon,
}

impl TaggedIcon {
    fn handle(&self) -> isize {
        self.icon.0.0 as isize
    }
}

enum WindowIconQuery {
    Found(OwnedIcon),
    Absent,
    TimedOut,
    BudgetSkipped,
}

/// Owns task icons for the active task list and caches live window icons across openings.
pub struct TaskIcons {
    started: Instant,
    message_budget: IconQueryBudget,
    identity: Rc<()>,
    next_icon_id: u64,
    prune_generation: u64,
    snapshot_generation: u64,
    handle_ids: HashMap<isize, u64>,
    live_ids: HashSet<u64>,
    #[cfg(test)]
    window_icons: Vec<TaggedIcon>,
    window_cache: HashMap<WindowCacheKey, CachedWindowEntry>,
    icons: HashMap<String, Option<TaggedIcon>>,
    app_icons: HashMap<String, Option<TaggedIcon>>,
    window_app_ids: HashMap<isize, String>,
}

impl Default for TaskIcons {
    fn default() -> Self {
        Self::new(Instant::now())
    }
}

impl TaskIcons {
    pub(crate) fn new(started: Instant) -> Self {
        Self {
            started,
            message_budget: IconQueryBudget::default(),
            identity: Rc::default(),
            next_icon_id: 1,
            prune_generation: 0,
            snapshot_generation: 0,
            handle_ids: HashMap::new(),
            live_ids: HashSet::new(),
            #[cfg(test)]
            window_icons: Vec::new(),
            window_cache: HashMap::new(),
            icons: HashMap::new(),
            app_icons: HashMap::new(),
            window_app_ids: HashMap::new(),
        }
    }

    pub(crate) fn begin_snapshot(&mut self, started: Instant) {
        self.started = started;
        self.message_budget = IconQueryBudget::default();
        self.snapshot_generation = self.snapshot_generation.wrapping_add(1);
        if self.snapshot_generation == 0 {
            self.snapshot_generation = 1;
        }
    }

    pub(crate) fn finish_snapshot(&mut self) {
        let current = self.snapshot_generation;
        let over_window_cap = self.window_cache.len() > MAX_CACHED_WINDOW_ICONS;
        let mut removed_any = false;
        self.window_cache.retain(|key, entry| {
            let keep = entry.last_seen == current
                || (!over_window_cap && is_live_window(HWND(key.hwnd as *mut c_void)));
            if !keep && let CachedWindowIcon::Owned(tagged) = &entry.icon {
                self.handle_ids.remove(&tagged.handle());
                self.live_ids.remove(&tagged.id);
                removed_any = true;
            }
            keep
        });
        self.window_app_ids
            .retain(|hwnd, _| is_live_window(HWND(*hwnd as *mut c_void)));
        if self.icons.len() > MAX_CACHED_FILE_ICONS {
            let referenced: HashSet<&str> = self
                .window_cache
                .values()
                .filter_map(|entry| match &entry.icon {
                    CachedWindowIcon::Executable(path) => Some(path.as_str()),
                    _ => None,
                })
                .collect();
            let mut to_remove = Vec::new();
            for key in self.icons.keys() {
                if !referenced.contains(key.as_str()) {
                    to_remove.push(key.clone());
                }
            }
            for key in to_remove {
                if let Some(Some(tagged)) = self.icons.remove(&key) {
                    self.handle_ids.remove(&tagged.handle());
                    self.live_ids.remove(&tagged.id);
                    removed_any = true;
                }
            }
        }
        if self.app_icons.len() > MAX_CACHED_FILE_ICONS {
            let referenced: HashSet<&str> = self
                .window_cache
                .values()
                .filter_map(|entry| match &entry.icon {
                    CachedWindowIcon::PackagedApp(app_id) => Some(app_id.as_str()),
                    _ => None,
                })
                .collect();
            let mut to_remove = Vec::new();
            for key in self.app_icons.keys() {
                if !referenced.contains(key.as_str()) {
                    to_remove.push(key.clone());
                }
            }
            for key in to_remove {
                if let Some(Some(tagged)) = self.app_icons.remove(&key) {
                    self.handle_ids.remove(&tagged.handle());
                    self.live_ids.remove(&tagged.id);
                    removed_any = true;
                }
            }
        }
        if removed_any {
            self.prune_generation = self.prune_generation.wrapping_add(1);
        }
    }

    /// Keeping a weak identity prevents an expired snapshot's address from being reused by a cache.
    pub(crate) fn identity(&self) -> Weak<()> {
        Rc::downgrade(&self.identity)
    }

    pub(crate) const fn prune_generation(&self) -> u64 {
        self.prune_generation
    }

    pub(crate) fn icon_id(&self, handle: isize) -> Option<u64> {
        self.handle_ids.get(&handle).copied()
    }

    pub(crate) fn contains_icon_id(&self, id: u64) -> bool {
        self.live_ids.contains(&id)
    }

    fn tag_icon(&mut self, icon: OwnedIcon) -> TaggedIcon {
        let id = self.next_icon_id;
        self.next_icon_id = self.next_icon_id.wrapping_add(1).max(1);
        let tagged = TaggedIcon { id, icon };
        self.handle_ids.insert(tagged.handle(), id);
        self.live_ids.insert(id);
        tagged
    }

    pub(crate) fn cached_window_icon(
        &mut self,
        hwnd: HWND,
        process_identity: ProcessIdentity,
    ) -> Option<isize> {
        let key = WindowCacheKey {
            hwnd: hwnd.0 as isize,
            process_identity,
        };
        let entry = self.window_cache.get_mut(&key)?;
        entry.last_seen = self.snapshot_generation;
        match &entry.icon {
            CachedWindowIcon::Owned(tagged) => Some(tagged.handle()),
            CachedWindowIcon::Executable(path) => self
                .icons
                .get(path)
                .and_then(Option::as_ref)
                .map(TaggedIcon::handle),
            CachedWindowIcon::PackagedApp(app_id) => self
                .app_icons
                .get(app_id)
                .and_then(Option::as_ref)
                .map(TaggedIcon::handle),
        }
    }

    pub fn resolve_for_window(
        &mut self,
        hwnd: HWND,
        process_identity: ProcessIdentity,
        executable: &str,
    ) -> isize {
        if let Some(handle) = self.cached_window_icon(hwnd, process_identity) {
            return handle;
        }
        let key = WindowCacheKey {
            hwnd: hwnd.0 as isize,
            process_identity,
        };

        let query = window_icon_query(hwnd, &mut self.message_budget, self.started);
        if let WindowIconQuery::Found(icon) = query {
            let tagged = self.tag_icon(icon);
            let handle = tagged.handle();
            self.window_cache.insert(
                key,
                CachedWindowEntry {
                    icon: CachedWindowIcon::Owned(tagged),
                    last_seen: self.snapshot_generation,
                },
            );
            return handle;
        }
        let cacheable_fallback =
            matches!(query, WindowIconQuery::Absent | WindowIconQuery::TimedOut);
        let extracted = self.resolve_executable_icon(executable);
        if extracted != 0 {
            if cacheable_fallback {
                self.window_cache.insert(
                    key,
                    CachedWindowEntry {
                        icon: CachedWindowIcon::Executable(executable.to_owned()),
                        last_seen: self.snapshot_generation,
                    },
                );
            }
            return extracted;
        }
        let (app_id, packaged) = self.resolve_packaged_icon(hwnd);
        if packaged != 0 {
            if cacheable_fallback && let Some(app_id) = app_id {
                self.window_cache.insert(
                    key,
                    CachedWindowEntry {
                        icon: CachedWindowIcon::PackagedApp(app_id),
                        last_seen: self.snapshot_generation,
                    },
                );
            }
            return packaged;
        }
        0
    }

    #[cfg(test)]
    pub fn resolve(&mut self, hwnd: HWND, executable: &str) -> isize {
        if let Some(icon) = window_icon(hwnd, &mut self.message_budget, self.started) {
            let tagged = self.tag_icon(icon);
            let handle = tagged.handle();
            self.window_icons.push(tagged);
            return handle;
        }
        let extracted = self.resolve_executable_icon(executable);
        if extracted != 0 {
            return extracted;
        }
        self.resolve_packaged_icon(hwnd).1
    }

    fn resolve_executable_icon(&mut self, executable: &str) -> isize {
        if !self.icons.contains_key(executable) && can_query_snapshot(self.started.elapsed()) {
            let extracted = extract_icon(executable).map(|icon| self.tag_icon(icon));
            self.icons.insert(executable.to_owned(), extracted);
        }
        self.icons
            .get(executable)
            .and_then(Option::as_ref)
            .map_or(0, TaggedIcon::handle)
    }

    fn resolve_packaged_icon(&mut self, hwnd: HWND) -> (Option<String>, isize) {
        let window_key = hwnd.0 as isize;
        let app_id = if let Some(app_id) = self.window_app_ids.get(&window_key) {
            app_id.clone()
        } else {
            if !can_query_snapshot(self.started.elapsed()) {
                return (None, 0);
            }
            let Ok(app_id) = window_app_id(hwnd) else {
                return (None, 0);
            };
            if app_id.is_empty() {
                return (None, 0);
            }
            self.window_app_ids.insert(window_key, app_id.clone());
            app_id
        };
        if !self.app_icons.contains_key(&app_id) {
            if !can_query_snapshot(self.started.elapsed()) {
                return (Some(app_id), 0);
            }
            let loaded = match shell_app_icon(&app_id) {
                Ok(icon) => icon.map(|icon| self.tag_icon(icon)),
                Err(error) => {
                    eprintln!("Could not load a packaged task icon: {error}");
                    None
                }
            };
            self.app_icons.insert(app_id.clone(), loaded);
        }
        let handle = self
            .app_icons
            .get(&app_id)
            .and_then(Option::as_ref)
            .map_or(0, TaggedIcon::handle);
        (Some(app_id), handle)
    }
}

fn is_live_window(hwnd: HWND) -> bool {
    unsafe {
        // SAFETY: IsWindow safely validates a borrowed HWND scalar without dereferencing it.
        IsWindow(Some(hwnd)).as_bool()
    }
}

struct OwnedIcon(HICON);

impl OwnedIcon {
    fn copy_borrowed(icon: usize) -> Option<Self> {
        if icon == 0 {
            return None;
        }
        // SAFETY: this scalar handle comes from WM_GETICON or the window class. CopyIcon
        // validates it and creates an independent owned icon without taking the source's ownership.
        match unsafe { CopyIcon(HICON(icon as *mut _)) } {
            Ok(copy) => Some(Self(copy)),
            Err(_) => None,
        }
    }
}

impl Drop for OwnedIcon {
    fn drop(&mut self) {
        // SAFETY: this guard uniquely owns a copied or extracted icon, never its borrowed source.
        if let Err(error) = unsafe { DestroyIcon(self.0) } {
            eprintln!("Could not release a task icon: {error}");
        }
    }
}

fn extract_icon(executable: &str) -> Option<OwnedIcon> {
    if executable.is_empty() || executable.contains('\0') {
        return None;
    }
    let path = wide(executable);
    let mut icon = HICON::default();
    // SAFETY: path is terminated and live; icon is writable for the one requested large icon.
    let count = unsafe { ExtractIconExW(PCWSTR(path.as_ptr()), 0, Some(&raw mut icon), None, 1) };
    let error = (count == u32::MAX).then(Error::from_thread);
    let owned = if icon.is_invalid() {
        None
    } else {
        Some(OwnedIcon(icon))
    };
    if let Some(error) = error {
        eprintln!("Could not extract a task icon: {error}");
        return None;
    }
    if count == 0 {
        return None;
    }
    owned
}

fn window_app_id(hwnd: HWND) -> Result<String> {
    // SAFETY: hwnd is borrowed; the UI thread has initialized COM. The returned store and
    // property value own their resources and release them on this same thread.
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd)?;
        let mut key = PROPERTYKEY::default();
        PSGetPropertyKeyFromName(w!("System.AppUserModel.ID"), &raw mut key)?;
        let value = store.GetValue(&raw const key)?;
        Ok(BSTR::try_from(&value)?.display().to_string())
    }
}

fn shell_app_icon(app_id: &str) -> Result<Option<OwnedIcon>> {
    if app_id.is_empty() || app_id.contains('\0') {
        return Ok(None);
    }
    let path = wide(&format!("shell:AppsFolder\\{app_id}"));
    // SAFETY: COM is initialized on this thread and path is a live terminated string.
    let item: IShellItem = unsafe { SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None) }?;
    // SAFETY: item is a live COM interface; this handler supplies the Shell's icon extractor.
    let extractor: IExtractIconW = unsafe { item.BindToHandler(None, &BHID_SFUIObject) }?;
    let mut location = vec![0_u16; 32768];
    let mut index = 0;
    let mut flags = 0;
    // SAFETY: all outputs are writable for this synchronous COM call.
    unsafe { extractor.GetIconLocation(0, &mut location, &raw mut index, &raw mut flags) }?;
    let mut icon = HICON::default();
    // SAFETY: location is terminated, extractor is live, and icon is writable. The returned
    // icon is owned, including when the extractor reports an error after allocating it.
    let result = unsafe {
        extractor.Extract(
            PCWSTR(location.as_ptr()),
            index.cast_unsigned(),
            Some(&raw mut icon),
            None,
            48,
        )
    };
    let owned = if icon.is_invalid() {
        None
    } else {
        Some(OwnedIcon(icon))
    };
    result?;
    Ok(owned)
}

#[cfg(test)]
fn window_icon(hwnd: HWND, budget: &mut IconQueryBudget, started: Instant) -> Option<OwnedIcon> {
    match window_icon_query(hwnd, budget, started) {
        WindowIconQuery::Found(icon) => Some(icon),
        WindowIconQuery::Absent | WindowIconQuery::TimedOut | WindowIconQuery::BudgetSkipped => {
            None
        }
    }
}

fn window_icon_query(
    hwnd: HWND,
    budget: &mut IconQueryBudget,
    started: Instant,
) -> WindowIconQuery {
    let mut timed_out = false;
    let mut budget_skipped = false;
    for size in [ICON_BIG, ICON_SMALL2, ICON_SMALL] {
        if !can_query_snapshot(started.elapsed()) {
            budget_skipped = true;
            break;
        }
        let Some(timeout_ms) = budget.next_timeout_ms() else {
            budget_skipped = true;
            break;
        };
        let mut icon = 0_usize;
        let sent_at = Instant::now();
        let sent = unsafe {
            // SAFETY: hwnd is borrowed and icon is writable for this bounded query.
            SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(size as usize),
                LPARAM(0),
                SMTO_BLOCK | SMTO_ABORTIFHUNG,
                timeout_ms,
                Some(&raw mut icon),
            )
        };
        budget.record_elapsed(sent_at.elapsed());
        if sent.0 == 0 {
            timed_out = true;
            break;
        }
        if let Some(copy) = OwnedIcon::copy_borrowed(icon) {
            return WindowIconQuery::Found(copy);
        }
    }
    for class_index in [GCLP_HICON, GCLP_HICONSM] {
        let icon = unsafe {
            // SAFETY: hwnd is borrowed; class icons remain owned by the registered class.
            GetClassLongPtrW(hwnd, class_index)
        };
        if let Some(copy) = OwnedIcon::copy_borrowed(icon) {
            return WindowIconQuery::Found(copy);
        }
    }
    if timed_out {
        WindowIconQuery::TimedOut
    } else if budget_skipped {
        WindowIconQuery::BudgetSkipped
    } else {
        WindowIconQuery::Absent
    }
}

#[cfg(test)]
#[path = "task_icon/latency_tests.rs"]
mod latency_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::win32::ComApartment;
    use windows::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, HDC};
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::UI::WindowsAndMessaging::{
        CopyIcon, CreateWindowExW, DI_NORMAL, DestroyWindow, DrawIconEx, IDI_APPLICATION,
        LoadIconW, SendMessageW, WINDOW_EX_STYLE, WM_SETICON, WS_POPUP,
    };
    use windows::core::{Result, w};

    struct TestWindow(HWND, ComApartment);

    impl TestWindow {
        fn new() -> Result<Self> {
            let apartment = ComApartment::initialize()?;
            // SAFETY: STATIC is a built-in class, buffers are static, and this thread owns the
            // hidden test window until TestWindow::drop. No custom callback is installed.
            unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    w!("STATIC"),
                    w!("Icon test"),
                    WS_POPUP,
                    0,
                    0,
                    10,
                    10,
                    None,
                    None,
                    None,
                    None,
                )
                .map(|hwnd| Self(hwnd, apartment))
            }
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            // SAFETY: this thread uniquely owns the live hidden test window.
            if let Err(error) = unsafe { DestroyWindow(self.0) } {
                eprintln!("Could not destroy the icon test window: {error}");
            }
        }
    }

    struct MemoryDc(HDC);

    impl Drop for MemoryDc {
        fn drop(&mut self) {
            // SAFETY: this guard uniquely owns the memory DC, with no selected owned objects.
            assert!(unsafe { DeleteDC(self.0) }.as_bool());
        }
    }

    #[test]
    fn exhausted_message_budget_keeps_executable_fallback_and_its_owned_cache() -> Result<()> {
        let window = TestWindow::new()?;
        // SAFETY: the shared stock icon outlives the test-owned window. If the exhausted budget
        // accidentally sends WM_GETICON, this source would be copied instead of using the file.
        unsafe {
            let stock = LoadIconW(None, IDI_APPLICATION)?;
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        let executable = std::env::current_exe().map_err(|error| {
            Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                error.to_string(),
            )
        })?;
        let mut icons = TaskIcons::default();
        icons
            .message_budget
            .record_elapsed(std::time::Duration::MAX);
        let icon = icons.resolve(window.0, &executable.to_string_lossy());
        assert_ne!(icon, 0);
        assert!(icons.window_icons.is_empty());
        assert_eq!(icons.icons.len(), 1);
        let Some(expired) =
            Instant::now().checked_sub(alttabio::task_query_budget::SNAPSHOT_TIME_LIMIT)
        else {
            panic!("could not construct an expired snapshot clock");
        };
        icons.started = expired;
        assert_eq!(icons.resolve(window.0, &executable.to_string_lossy()), icon);
        assert_eq!(icons.resolve(window.0, "unqueried.exe"), 0);
        assert_eq!(icons.icons.len(), 1);
        Ok(())
    }

    #[test]
    fn expired_snapshot_reuses_cached_packaged_icon_without_a_process_path() -> Result<()> {
        let window = TestWindow::new()?;
        let app_id = "AltTabio.CachedIconRegression";
        // SAFETY: this fixture owns the hidden HWND and COM apartment. The store copies
        // the property value; no application or user settings are modified.
        unsafe {
            let store: IPropertyStore = SHGetPropertyStoreForWindow(window.0)?;
            let mut key = PROPERTYKEY::default();
            PSGetPropertyKeyFromName(w!("System.AppUserModel.ID"), &raw mut key)?;
            store.SetValue(&raw const key, &PROPVARIANT::from(app_id))?;
        }
        // SAFETY: the shared stock icon outlives this copy. The cache owns the copy once.
        let cached = OwnedIcon(unsafe { CopyIcon(LoadIconW(None, IDI_APPLICATION)?) }?);
        let expected = cached.0.0 as isize;
        let mut icons = TaskIcons::default();
        let cached = icons.tag_icon(cached);
        icons.app_icons.insert(app_id.to_owned(), Some(cached));
        assert_eq!(icons.resolve(window.0, ""), expected);
        let Some(expired) =
            Instant::now().checked_sub(alttabio::task_query_budget::SNAPSHOT_TIME_LIMIT)
        else {
            panic!("could not construct an expired snapshot clock");
        };
        icons.started = expired;
        assert_eq!(
            icons.resolve(window.0, ""),
            expected,
            "snapshot expiry must not discard an already resolved packaged icon"
        );
        assert_eq!(icons.resolve(window.0, "unqueried.exe"), expected);
        let unknown = TestWindow::new()?;
        assert_eq!(icons.resolve(unknown.0, "unqueried.exe"), 0);
        assert!(!icons.icons.contains_key("unqueried.exe"));
        assert_eq!(icons.app_icons.len(), 1);
        // SAFETY: the returned cache icon must remain live until the snapshot is dropped.
        drop(OwnedIcon(unsafe { CopyIcon(HICON(expected as *mut _)) }?));
        drop(icons);
        // SAFETY: no intervening icon allocation occurred; CopyIcon validates this stale value.
        assert!(unsafe { CopyIcon(HICON(expected as *mut _)) }.is_err());
        Ok(())
    }

    #[test]
    fn snapshot_icon_still_draws_after_window_replaces_and_destroys_source() -> Result<()> {
        let window = TestWindow::new()?;
        // SAFETY: the stock icon is shared; CopyIcon returns a separate, test-owned icon.
        let stock = unsafe { LoadIconW(None, IDI_APPLICATION) }?;
        let source = OwnedIcon(unsafe {
            // SAFETY: stock is a valid shared icon handle for this CopyIcon call.
            CopyIcon(stock)
        }?);
        // SAFETY: this thread owns the hidden window and keeps source alive until replacement.
        unsafe {
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(source.0.0 as isize)),
            );
        }
        let mut icons = TaskIcons::default();
        let snapshot = HICON(icons.resolve(window.0, "missing.exe") as *mut _);
        // SAFETY: None creates a private memory DC; the guard releases it after both paints.
        let dc = MemoryDc(unsafe { CreateCompatibleDC(None) });
        assert_ne!(dc.0, HDC::default());
        // SAFETY: the DC and the window's source icon are live for this first paint.
        unsafe { DrawIconEx(dc.0, 0, 0, snapshot, 32, 32, 0, None, DI_NORMAL) }?;
        // SAFETY: the hidden window is live and stock remains valid after source is destroyed.
        unsafe {
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        drop(source);
        assert!(
            unsafe {
                // SAFETY: DrawIconEx validates this scalar handle; no icon allocation has reused source.
                DrawIconEx(dc.0, 0, 0, snapshot, 32, 32, 0, None, DI_NORMAL)
            }
            .is_ok(),
            "the next Tab repaint must still draw the snapshot after the app destroys its icon"
        );
        Ok(())
    }

    #[test]
    fn small_window_icon_is_tried_when_the_large_icon_is_absent() -> Result<()> {
        let window = TestWindow::new()?;
        // SAFETY: this stock icon is shared and stays valid for the hidden window's lifetime.
        let stock = unsafe { LoadIconW(None, IDI_APPLICATION) }?;
        // SAFETY: this thread owns the hidden window; WM_SETICON borrows the shared icon.
        unsafe {
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_SMALL as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        let mut icons = TaskIcons::default();
        assert_ne!(icons.resolve(window.0, ""), 0);
        assert_eq!(icons.window_icons.len(), 1);
        assert!(
            icons.icons.is_empty(),
            "the window icon must win over fallbacks"
        );
        Ok(())
    }

    #[test]
    fn iconless_window_uses_executable_icon() -> Result<()> {
        let window = TestWindow::new()?;
        assert!(
            window_icon(window.0, &mut IconQueryBudget::default(), Instant::now()).is_none(),
            "fixture must have no window or class icon"
        );
        let executable = std::env::current_exe().map_err(|error| {
            windows::core::Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                error.to_string(),
            )
        })?;
        let mut icons = TaskIcons::default();
        let icon = icons.resolve(window.0, &executable.to_string_lossy());
        assert_ne!(
            icon, 0,
            "an iconless window must display the icon embedded in its executable"
        );
        assert_eq!(icons.resolve(window.0, &executable.to_string_lossy()), icon);
        assert_eq!(
            icons.icons.len(),
            1,
            "rows for the same executable share one owned icon"
        );
        // SAFETY: the cache owns this live icon. CopyIcon creates an independently owned copy.
        let copy = unsafe { CopyIcon(HICON(icon as *mut _)) }?;
        drop(OwnedIcon(copy));
        drop(icons);
        assert!(
            unsafe {
                // SAFETY: CopyIcon validates this stale scalar handle; nothing has reused it in between.
                CopyIcon(HICON(icon as *mut _))
            }
            .is_err(),
            "the replaced list must release its icons"
        );
        Ok(())
    }

    #[test]
    fn window_icon_copy_is_released_without_destroying_the_source() -> Result<()> {
        let window = TestWindow::new()?;
        // SAFETY: IDI_APPLICATION is a shared system icon; it must not be destroyed by this cache.
        let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }?;
        unsafe {
            // SAFETY: this thread owns window, and icon is a shared resource valid for its lifetime.
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
        let mut icons = TaskIcons::default();
        let snapshot = HICON(icons.resolve(window.0, "missing.exe") as *mut _);
        assert_ne!(snapshot, HICON::default());
        assert_ne!(snapshot, icon);
        assert_eq!(icons.window_icons.len(), 1);
        assert!(
            icons.icons.is_empty(),
            "a window icon must not need an executable fallback"
        );
        drop(icons);
        // SAFETY: CopyIcon validates the stale copy, with no intervening icon allocation.
        assert!(unsafe { CopyIcon(snapshot) }.is_err());
        // SAFETY: the shared icon must still be live after dropping the cache.
        let copy = unsafe { CopyIcon(icon) }?;
        drop(OwnedIcon(copy));
        Ok(())
    }

    #[test]
    fn destroyed_window_icon_uses_another_available_icon() -> Result<()> {
        let window = TestWindow::new()?;
        let executable = std::env::current_exe().map_err(|error| {
            Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                error.to_string(),
            )
        })?;
        // SAFETY: CopyIcon creates a test-owned icon from a live shared stock icon.
        let source = OwnedIcon(unsafe { CopyIcon(LoadIconW(None, IDI_APPLICATION)?) }?);
        // SAFETY: this thread owns the hidden window and source is still live during WM_SETICON.
        unsafe {
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(source.0.0 as isize)),
            );
        }
        drop(source);
        let mut icons = TaskIcons::default();
        let resolved = HICON(icons.resolve(window.0, &executable.to_string_lossy()) as *mut _);
        assert_ne!(resolved, HICON::default());
        // SAFETY: CopyIcon validates that an alternate source supplied a usable icon.
        drop(OwnedIcon(unsafe { CopyIcon(resolved) }?));
        Ok(())
    }

    #[test]
    fn unavailable_executable_leaves_no_owned_icon() -> Result<()> {
        let window = TestWindow::new()?;
        let mut icons = TaskIcons::default();
        assert_eq!(icons.resolve(window.0, ""), 0);
        let missing =
            std::env::temp_dir().join(format!("alttabio-missing-{}.exe", std::process::id()));
        assert_eq!(icons.resolve(window.0, &missing.to_string_lossy()), 0);
        assert!(icons.icons.values().all(Option::is_none));
        Ok(())
    }

    #[test]
    #[ignore = "requires an open Windows Security window"]
    fn running_security_has_task_icon() -> Result<()> {
        let _apartment = ComApartment::initialize()?;
        let tasks = crate::task_query::enumerate_switchable_windows(
            &alttabio::settings::Settings::default(),
        )?;
        let task = tasks
            .tasks
            .iter()
            .find(|task| task.title == "Windows Security")
            .ok_or_else(|| {
                Error::new(
                    windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                    "Open Windows Security first",
                )
            })?;
        assert_ne!(
            task.icon_handle, 0,
            "Windows Security must have a task icon"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires ALTTABIO_SECURITY_EXE pointing to installed Windows Security"]
    fn installed_security_supplies_icon_for_iconless_window() -> Result<()> {
        let window = TestWindow::new()?;
        let executable = std::env::var("ALTTABIO_SECURITY_EXE").map_err(|error| {
            Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                error.to_string(),
            )
        })?;
        // SAFETY: the test owns this window and COM apartment, and the store copies the value.
        unsafe {
            let store: IPropertyStore = SHGetPropertyStoreForWindow(window.0)?;
            let mut key = PROPERTYKEY::default();
            PSGetPropertyKeyFromName(w!("System.AppUserModel.ID"), &raw mut key)?;
            store.SetValue(
                &raw const key,
                &PROPVARIANT::from("Microsoft.SecHealthUI_8wekyb3d8bbwe!SecHealthUI"),
            )?;
        }
        assert!(
            extract_icon(&executable).is_none(),
            "fixture must lack an executable icon"
        );
        let mut icons = TaskIcons::default();
        let icon = icons.resolve(window.0, &executable);
        assert_ne!(icon, 0, "Windows Security must have a task icon");
        assert_eq!(
            icons.resolve(window.0, ""),
            icon,
            "an unavailable process path must still use the window's app identity"
        );
        assert_eq!(icons.app_icons.len(), 1);
        // SAFETY: the snapshot owns this live Shell icon; CopyIcon returns a new owned handle.
        drop(OwnedIcon(unsafe { CopyIcon(HICON(icon as *mut _)) }?));
        drop(icons);
        assert!(
            unsafe {
                // SAFETY: CopyIcon validates the stale scalar handle, with no intervening icon allocation.
                CopyIcon(HICON(icon as *mut _))
            }
            .is_err(),
            "replacing the snapshot must release Shell icons"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires the installed Windows Settings executable; run explicitly on Windows"]
    fn installed_settings_supplies_icon_for_iconless_window() -> Result<()> {
        let window = TestWindow::new()?;
        let windows_dir = std::env::var_os("WINDIR").ok_or_else(Error::from_thread)?;
        let executable =
            std::path::PathBuf::from(windows_dir).join("ImmersiveControlPanel/SystemSettings.exe");
        let mut icons = TaskIcons::default();
        assert_ne!(icons.resolve(window.0, &executable.to_string_lossy()), 0);
        Ok(())
    }

    #[test]
    fn persistent_window_cache_reuses_icon_without_requerying_and_prunes_closed_window()
    -> Result<()> {
        let window = TestWindow::new()?;
        let hwnd = window.0;
        let stock = unsafe {
            // SAFETY: IDI_APPLICATION is a shared stock icon valid for the process lifetime.
            LoadIconW(None, IDI_APPLICATION)?
        };
        unsafe {
            // SAFETY: this thread owns `window` and `stock` stays live for its lifetime.
            SendMessageW(
                hwnd,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        let identity = ProcessIdentity::new(std::process::id(), 12_345);
        let mut icons = TaskIcons::default();
        icons.begin_snapshot(Instant::now());
        let first = icons.resolve_for_window(hwnd, identity, "");
        icons.finish_snapshot();
        assert_ne!(first, 0);
        let Some(first_id) = icons.icon_id(first) else {
            panic!("cached icon must have a managed id");
        };
        assert!(icons.contains_icon_id(first_id));

        icons.begin_snapshot(Instant::now());
        icons
            .message_budget
            .record_elapsed(std::time::Duration::MAX);
        let second = icons.resolve_for_window(hwnd, identity, "");
        icons.finish_snapshot();
        assert_eq!(second, first);
        assert_eq!(icons.icon_id(second), Some(first_id));
        let generation_before_close = icons.prune_generation();

        drop(window);
        icons.begin_snapshot(Instant::now());
        icons.finish_snapshot();
        assert!(icons.prune_generation() > generation_before_close);
        assert!(!icons.contains_icon_id(first_id));
        assert_eq!(icons.icon_id(first), None);
        // SAFETY: no icon allocation occurred after pruning; CopyIcon validates the released handle.
        assert!(unsafe { CopyIcon(HICON(first as *mut _)) }.is_err());
        Ok(())
    }

    #[test]
    fn budget_skipped_window_retries_on_next_snapshot_instead_of_pinning_fallback() -> Result<()> {
        let window = TestWindow::new()?;
        let stock = unsafe {
            // SAFETY: IDI_APPLICATION is a shared stock icon valid for the process lifetime.
            LoadIconW(None, IDI_APPLICATION)?
        };
        unsafe {
            // SAFETY: this thread owns `window` and `stock` stays live for its lifetime.
            SendMessageW(
                window.0,
                WM_SETICON,
                Some(WPARAM(ICON_BIG as usize)),
                Some(LPARAM(stock.0 as isize)),
            );
        }
        let executable = std::env::current_exe().map_err(|error| {
            Error::new(
                windows::core::HRESULT(0x8000_4005_u32.cast_signed()),
                error.to_string(),
            )
        })?;
        let identity = ProcessIdentity::new(std::process::id(), 54_321);
        let mut icons = TaskIcons::default();
        icons.begin_snapshot(Instant::now());
        icons
            .message_budget
            .record_elapsed(std::time::Duration::MAX);
        let fallback = icons.resolve_for_window(window.0, identity, &executable.to_string_lossy());
        icons.finish_snapshot();
        assert_ne!(fallback, 0);
        assert!(icons.window_cache.is_empty());

        icons.begin_snapshot(Instant::now());
        let resolved = icons.resolve_for_window(window.0, identity, &executable.to_string_lossy());
        icons.finish_snapshot();
        assert_ne!(resolved, 0);
        assert_ne!(resolved, fallback);
        assert_eq!(icons.window_cache.len(), 1);
        Ok(())
    }
}
