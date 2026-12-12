use windows::{
    core::{w, Error},
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE},
        System::Threading::CreateMutexW,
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
