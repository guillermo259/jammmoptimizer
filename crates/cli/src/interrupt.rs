//! The signal handler only flips a flag. Workers drop their temporary files normally.
use std::sync::atomic::{AtomicBool, Ordering};
static CANCEL: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn stop(_: i32) {
    CANCEL.store(true, Ordering::Relaxed);
}

#[cfg(windows)]
unsafe extern "system" fn stop(kind: u32) -> i32 {
    if kind <= 1 {
        CANCEL.store(true, Ordering::Relaxed);
        1
    } else {
        0
    }
}

pub fn install() -> &'static AtomicBool {
    #[cfg(unix)]
    // SAFETY: a static C handler with the SIGINT signature, installed only in the CLI.
    unsafe {
        libc::signal(libc::SIGINT, stop as *const () as libc::sighandler_t);
    }
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn SetConsoleCtrlHandler(
                handler: unsafe extern "system" fn(u32) -> i32,
                add: i32,
            ) -> i32;
        }
        // SAFETY: the handler and flag live for the process lifetime.
        unsafe {
            SetConsoleCtrlHandler(stop, 1);
        }
    }
    &CANCEL
}
