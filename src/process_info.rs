use alttabio::process_identity::ProcessIdentity;
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, FILETIME, HANDLE};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::{PWSTR, Result};

const FAST_PATH_BUFFER_LEN: usize = 1_024;
const EXTENDED_PATH_BUFFER_LEN: usize = 32_768;
const MAX_CACHED_PROCESSES: usize = 256;

/// A process image path and the identity of the process that supplied it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessInfo {
    pub executable: PathBuf,
    pub identity: ProcessIdentity,
}

impl ProcessInfo {
    pub fn query(process_id: u32) -> Result<Self> {
        // SAFETY: the process id is a scalar, and this guard owns the returned query-only handle.
        let process = OwnedProcess(unsafe {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)
        }?);
        Ok(Self {
            executable: executable_path(process.0)?,
            identity: ProcessIdentity::new(process_id, process_started_at(process.0)?),
        })
    }

    /// Unqueryable processes stay visible, but cannot be targeted by identity-sensitive commands.
    pub fn unavailable(process_id: u32) -> Self {
        Self {
            executable: PathBuf::new(),
            identity: ProcessIdentity::new(process_id, 0),
        }
    }

    pub fn executable_stem(&self) -> &str {
        self.executable
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
    }
}

/// Bounded process metadata cache reused across task snapshots and verified by process start time.
#[derive(Default)]
pub struct ProcessInfoCache {
    generation: u64,
    entries: HashMap<u32, CachedProcess>,
}

struct CachedProcess {
    info: ProcessInfo,
    generation: u64,
}

impl ProcessInfoCache {
    pub fn begin_snapshot(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.entries.clear();
            self.generation = 1;
        }
    }

    pub fn query(&mut self, process_id: u32) -> ProcessInfo {
        self.query_with(process_id, query_native_process)
    }

    fn query_with(
        &mut self,
        process_id: u32,
        mut inspect: impl FnMut(u32, Option<&ProcessInfo>) -> ProcessInfo,
    ) -> ProcessInfo {
        if self.generation != 0
            && let Some(entry) = self.entries.get(&process_id)
            && entry.generation == self.generation
        {
            return entry.info.clone();
        }
        let cached = self.entries.get(&process_id).map(|entry| &entry.info);
        let info = inspect(process_id, cached);
        if self.entries.len() >= MAX_CACHED_PROCESSES && !self.entries.contains_key(&process_id) {
            self.prune_unused();
        }
        if self.entries.len() < MAX_CACHED_PROCESSES || self.entries.contains_key(&process_id) {
            self.entries.insert(
                process_id,
                CachedProcess {
                    info: info.clone(),
                    generation: self.generation,
                },
            );
        }
        info
    }

    pub fn prune_unused(&mut self) {
        let current = self.generation;
        self.entries.retain(|_, entry| entry.generation == current);
    }
}

fn query_native_process(process_id: u32, cached: Option<&ProcessInfo>) -> ProcessInfo {
    let Ok(handle) = (unsafe {
        // SAFETY: the process id is a scalar, and this guard owns the returned query-only handle.
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)
    }) else {
        return ProcessInfo::unavailable(process_id);
    };
    let process = OwnedProcess(handle);
    let Ok(started_at) = process_started_at(process.0) else {
        return ProcessInfo::unavailable(process_id);
    };
    let identity = ProcessIdentity::new(process_id, started_at);
    if started_at != 0
        && let Some(cached) = cached
        && cached.identity == identity
        && !cached.executable.as_os_str().is_empty()
    {
        return cached.clone();
    }
    match executable_path(process.0) {
        Ok(executable) => ProcessInfo {
            executable,
            identity,
        },
        Err(_) => ProcessInfo::unavailable(process_id),
    }
}

pub fn executable_path(process: HANDLE) -> Result<PathBuf> {
    let mut stack_buffer = [0_u16; FAST_PATH_BUFFER_LEN];
    let mut length = u32::try_from(FAST_PATH_BUFFER_LEN).unwrap_or(u32::MAX);
    // SAFETY: the caller borrows a live queryable process; both outputs are writable for the call.
    let result = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(stack_buffer.as_mut_ptr()),
            &raw mut length,
        )
    };
    match result {
        Ok(()) => {
            let length = usize::try_from(length)
                .unwrap_or_default()
                .min(stack_buffer.len());
            return Ok(PathBuf::from(OsString::from_wide(&stack_buffer[..length])));
        }
        Err(error) if error.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {}
        Err(error) => return Err(error),
    }

    let mut buffer = vec![0_u16; EXTENDED_PATH_BUFFER_LEN];
    let mut length = u32::try_from(EXTENDED_PATH_BUFFER_LEN).unwrap_or(u32::MAX);
    // SAFETY: the caller borrows a live queryable process; both outputs are writable for the call.
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &raw mut length,
        )?;
    }
    let length = usize::try_from(length)
        .unwrap_or_default()
        .min(buffer.len());
    Ok(PathBuf::from(OsString::from_wide(&buffer[..length])))
}

pub fn process_started_at(process: HANDLE) -> Result<u64> {
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: process is borrowed and queryable; all four outputs remain writable for this call.
    unsafe {
        GetProcessTimes(
            process,
            &raw mut creation,
            &raw mut exit,
            &raw mut kernel,
            &raw mut user,
        )?;
    }
    Ok((u64::from(creation.dwHighDateTime) << 32) | u64::from(creation.dwLowDateTime))
}

struct OwnedProcess(HANDLE);

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        // SAFETY: the guard owns this handle, which has not been closed or transferred.
        if let Err(error) = unsafe { CloseHandle(self.0) } {
            eprintln!("Could not close a process query handle: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alttabio::passthrough::is_remote_desktop_client;

    #[test]
    fn full_paths_preserve_the_remote_desktop_executable_fallback() {
        for name in ["mstsc", "msrdc", "msrdcw"] {
            let info = ProcessInfo {
                executable: PathBuf::from(format!(r"C:\Program Files\Remote Desktop\{name}.exe")),
                identity: ProcessIdentity::default(),
            };
            assert!(is_remote_desktop_client(
                "UnlistedWindowClass",
                info.executable_stem()
            ));
        }
        assert!(!is_remote_desktop_client(
            "UnlistedWindowClass",
            ProcessInfo::unavailable(42).executable_stem()
        ));
    }

    #[test]
    fn current_process_query_returns_its_path_and_stable_identity() -> Result<()> {
        let first = ProcessInfo::query(std::process::id())?;
        let second = ProcessInfo::query(std::process::id())?;
        assert_eq!(first.identity, second.identity);
        assert_ne!(first.identity.started_at, 0);
        assert!(first.executable.is_absolute());
        assert_eq!(first.executable, second.executable);
        assert!(!first.executable_stem().is_empty());
        Ok(())
    }

    #[test]
    fn process_info_cache_reuses_live_process_across_snapshots_and_prunes_unused() {
        let pid = std::process::id();
        let mut cache = ProcessInfoCache::default();
        cache.begin_snapshot();
        let first = cache.query(pid);
        let same_snapshot = cache.query(pid);
        assert_eq!(first, same_snapshot);
        assert!(!first.executable_stem().is_empty());

        cache.begin_snapshot();
        let second_snapshot = cache.query(pid);
        assert_eq!(first, second_snapshot);
        cache.prune_unused();
        assert_eq!(cache.entries.len(), 1);

        cache.begin_snapshot();
        cache.prune_unused();
        assert!(cache.entries.is_empty());
    }

    #[test]
    fn process_info_cache_handles_pid_reuse_transient_failures_and_capacity_cap() {
        let mut cache = ProcessInfoCache::default();
        let mut lookups = 0;

        let uninitialized_first = cache.query_with(10, |pid, _| {
            lookups += 1;
            ProcessInfo {
                executable: PathBuf::from(format!("first-{lookups}.exe")),
                identity: ProcessIdentity::new(pid, 100),
            }
        });
        let uninitialized_second = cache.query_with(10, |pid, _| {
            lookups += 1;
            ProcessInfo {
                executable: PathBuf::from(format!("second-{lookups}.exe")),
                identity: ProcessIdentity::new(pid, 100),
            }
        });
        assert_ne!(uninitialized_first, uninitialized_second);

        cache.begin_snapshot();
        lookups = 0;
        let first = cache.query_with(42, |pid, _| {
            lookups += 1;
            ProcessInfo {
                executable: PathBuf::from(r"C:\Apps\alpha.exe"),
                identity: ProcessIdentity::new(pid, 1_000),
            }
        });
        let same_snapshot = cache.query_with(42, |_, _| {
            lookups += 1;
            ProcessInfo::unavailable(42)
        });
        assert_eq!(first, same_snapshot);
        assert_eq!(lookups, 1);

        cache.begin_snapshot();
        let reused = cache.query_with(42, |pid, cached| {
            assert_eq!(cached.map(|info| info.identity.started_at), Some(1_000));
            ProcessInfo {
                executable: PathBuf::from(r"C:\Apps\beta.exe"),
                identity: ProcessIdentity::new(pid, 2_000),
            }
        });
        assert_eq!(reused.executable_stem(), "beta");
        assert_eq!(reused.identity.started_at, 2_000);

        let failed = cache.query_with(99, |pid, _| ProcessInfo::unavailable(pid));
        assert_eq!(failed.identity.started_at, 0);
        cache.begin_snapshot();
        let recovered = cache.query_with(99, |pid, _| ProcessInfo {
            executable: PathBuf::from(r"C:\Apps\recovered.exe"),
            identity: ProcessIdentity::new(pid, 3_000),
        });
        assert_eq!(recovered.executable_stem(), "recovered");

        cache.begin_snapshot();
        for pid in 1_000..1_000 + u32::try_from(MAX_CACHED_PROCESSES + 16).unwrap_or_default() {
            let _ = cache.query_with(pid, |id, _| ProcessInfo {
                executable: PathBuf::from(format!("p-{id}.exe")),
                identity: ProcessIdentity::new(id, u64::from(id)),
            });
        }
        assert!(cache.entries.len() <= MAX_CACHED_PROCESSES);
    }
}
