use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use crate::PlatformError;

/// Delivers notifications from the UI thread when its event loop calls dispatch_pending.
pub struct MainThreadNotifier {
    callback: RefCell<Box<dyn FnMut()>>,
    handle: NotifyHandle,
}

/// A cloneable cross-thread handle for waking the UI thread.
#[derive(Clone)]
pub struct NotifyHandle(Arc<Wake>);

struct Wake {
    pending: AtomicBool,
    repaint: Box<dyn Fn() + Send + Sync>,
}

impl MainThreadNotifier {
    /// Create on the UI thread. The wake function schedules a turn of the UI loop.
    pub fn new(
        callback: impl FnMut() + 'static,
        wake_fallback: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, PlatformError> {
        Ok(Self {
            callback: RefCell::new(Box::new(callback)),
            handle: NotifyHandle(Arc::new(Wake {
                pending: AtomicBool::new(false),
                repaint: Box::new(wake_fallback),
            })),
        })
    }

    /// Return a handle that can wake the UI thread from any thread.
    pub fn handle(&self) -> NotifyHandle {
        self.handle.clone()
    }

    /// Run the callback for pending notifications on the owning thread.
    pub fn dispatch_pending(&self) {
        if let Ok(mut callback) = self.callback.try_borrow_mut() {
            while self.handle.0.pending.swap(false, Ordering::AcqRel) {
                callback();
            }
        }
    }
}

impl NotifyHandle {
    /// Schedule the callback through the UI loop's wake function.
    pub fn notify(&self) {
        if !self.0.pending.swap(true, Ordering::AcqRel) {
            (self.0.repaint)();
        }
    }
}
