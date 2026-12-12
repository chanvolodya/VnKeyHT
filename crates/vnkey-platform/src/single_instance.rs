use windows::{
    core::{w, Error, BOOL},
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsIconic, SetForegroundWindow,
            ShowWindow, SW_RESTORE, SW_SHOW,
        },
    },
};

use crate::PlatformError;

/// Keeps the named Windows mutex for the life of the application.
pub struct InstanceGuard(HANDLE);

impl InstanceGuard {
    /// Return a guard for this process, or None if VnKeyHT is already running in this session.
    pub fn acquire() -> Result<Option<Self>, PlatformError> {
        // SAFETY: The name has static storage, default security is used, and we do not
        // request mutex ownership. The handle alone keeps the named object alive.
        let handle = unsafe { CreateMutexW(None, false, w!("Local\\io.VnKeyHT.VnKeyHT")) }
            .map_err(|error: Error| PlatformError::Native {
                operation: "CreateMutexW",
                detail: error.to_string(),
            })?;
        // SAFETY: Read the thread's last error immediately after the successful native call.
        let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        let guard = Self(handle);
        Ok((!already_exists).then_some(guard))
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        // SAFETY: The guard owns this handle and closes it exactly once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Show or restore the settings window of another running VnKeyHT instance.
///
/// Returns whether a window was found. Windows controls whether it can receive focus.
pub fn activate_existing_instance() -> bool {
    activate_window(WindowOwner::Other(std::process::id()))
}

/// Show or restore this process's settings window from the UI thread.
///
/// Returns whether a window was found. Windows controls whether it can receive focus.
pub fn activate_current_instance() -> bool {
    activate_window(WindowOwner::Current(std::process::id()))
}

enum WindowOwner {
    Current(u32),
    Other(u32),
}

impl WindowOwner {
    fn matches(&self, pid: u32, process_name: impl FnOnce(u32) -> Option<String>) -> bool {
        match *self {
            Self::Current(current_pid) => pid == current_pid,
            Self::Other(current_pid) => {
                pid != current_pid
                    && process_name(pid).is_some_and(|name| name.eq_ignore_ascii_case("vnkey.exe"))
            }
        }
    }
}

struct WindowSearch {
    owner: WindowOwner,
    window: Option<HWND>,
}

fn activate_window(owner: WindowOwner) -> bool {
    let mut search = WindowSearch {
        owner,
        window: None,
    };
    // SAFETY: EnumWindows calls find_window synchronously. The search lives until it returns.
    let _ = unsafe { EnumWindows(Some(find_window), LPARAM(&mut search as *mut _ as isize)) };
    let Some(window) = search.window else {
        return false;
    };

    // SAFETY: The handle came from EnumWindows. These calls tolerate a window
    // disappearing between enumeration and activation.
    unsafe {
        let command = if IsIconic(window).as_bool() {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        let _ = ShowWindow(window, command);
        let _ = SetForegroundWindow(window);
    }
    true
}

extern "system" fn find_window(window: HWND, data: LPARAM) -> BOOL {
    // SAFETY: activate_window passes a unique, live WindowSearch for this enumeration.
    let search = unsafe { &mut *(data.0 as *mut WindowSearch) };
    // Leave room beyond the expected title so a longer title cannot match by truncation.
    let mut title = [0; 32];
    // SAFETY: The window comes from EnumWindows and the title buffer is writable.
    let len = unsafe { GetWindowTextW(window, &mut title) };
    if !title[..len as usize]
        .iter()
        .copied()
        .eq("VnKeyHT".encode_utf16())
    {
        return true.into();
    }
    let mut pid = 0;
    // SAFETY: The PID out pointer refers to a writable u32 for the duration of the call.
    let thread = unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    if thread == 0 || !search.owner.matches(pid, crate::native::process_name) {
        return true.into();
    }
    search.window = Some(window);
    false.into()
}

#[cfg(test)]
mod tests {
    use super::WindowOwner;

    #[test]
    fn settings_window_owner_must_match_pid_and_executable() {
        const CURRENT_PID: u32 = 42;
        for (owner, pid, name, expected) in [
            (WindowOwner::Current(CURRENT_PID), CURRENT_PID, None, true),
            (
                WindowOwner::Current(CURRENT_PID),
                73,
                Some("vnkey.exe"),
                false,
            ),
            (
                WindowOwner::Other(CURRENT_PID),
                CURRENT_PID,
                Some("vnkey.exe"),
                false,
            ),
            (WindowOwner::Other(CURRENT_PID), 73, Some("vnkey.exe"), true),
            (WindowOwner::Other(CURRENT_PID), 73, Some("VNKEY.EXE"), true),
            (
                WindowOwner::Other(CURRENT_PID),
                73,
                Some("other.exe"),
                false,
            ),
            (WindowOwner::Other(CURRENT_PID), 73, None, false),
        ] {
            assert_eq!(
                owner.matches(pid, |queried_pid| {
                    assert_eq!(queried_pid, pid);
                    name.map(str::to_owned)
                }),
                expected,
                "PID {pid}, executable {name:?}",
            );
        }
    }
}
