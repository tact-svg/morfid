use crate::config::Config;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

/// State shared between the GUI, the click engine and the hotkey listeners.
pub struct Shared {
    pub config: Mutex<Config>,
    pub running: AtomicBool,
    /// Click cycles completed in the current run.
    pub clicks: AtomicU64,
    pub quit: AtomicBool,
    /// True while the GUI waits for the user to press the new hotkey.
    pub binding: AtomicBool,
    /// Number of keyboard devices currently being listened to.
    pub keyboards: AtomicUsize,
    /// Latest user-visible warning/error.
    pub notice: Mutex<Option<String>>,
}

impl Shared {
    pub fn new(cfg: Config) -> Self {
        Self {
            config: Mutex::new(cfg),
            running: AtomicBool::new(false),
            clicks: AtomicU64::new(0),
            quit: AtomicBool::new(false),
            binding: AtomicBool::new(false),
            keyboards: AtomicUsize::new(0),
            notice: Mutex::new(None),
        }
    }

    pub fn start(&self) {
        if !self.running.load(Ordering::SeqCst) {
            self.clicks.store(0, Ordering::SeqCst);
            self.running.store(true, Ordering::SeqCst);
        }
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn set_notice(&self, msg: impl Into<String>) {
        *self.notice.lock().unwrap() = Some(msg.into());
    }

    pub fn clear_notice(&self) {
        *self.notice.lock().unwrap() = None;
    }
}
