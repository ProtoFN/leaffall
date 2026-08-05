#![cfg_attr(not(feature = "std"), no_std)]

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[cfg(feature = "async")]
mod async_feature;

#[cfg(feature = "async")]
pub use async_feature::shutdown_after;
#[cfg(feature = "async")]
pub use async_feature::wait_for_shutdown_complete;
#[cfg(feature = "async")]
pub use async_feature::wait_for_shutdown_request;

static SHUTDOWN_REQUESTED: AtomicBool = AtomicBool::new(false);

static SHUTDOWN_COMPLETE: AtomicBool = AtomicBool::new(false);

static COUNTER: AtomicU32 = AtomicU32::new(1);

fn release_counter() {
    let counter = COUNTER.fetch_sub(1, Ordering::Relaxed);

    if counter == 1 {
        complete_shutdown();
    }
}

pub fn request_shutdown() {
    let already = SHUTDOWN_REQUESTED.swap(true, Ordering::Relaxed);

    if already {
        return;
    }

    #[cfg(feature = "async")]
    async_feature::shutdown_request();

    release_counter();
}

fn complete_shutdown() {
    SHUTDOWN_COMPLETE.store(true, Ordering::Relaxed);

    #[cfg(feature = "async")]
    async_feature::shutdown_complete();
}

pub fn is_shutdown_requested() -> bool {
    SHUTDOWN_REQUESTED.load(Ordering::Relaxed)
}

pub struct ShutdownGuard(());

impl ShutdownGuard {
    pub fn new() -> Self {
        COUNTER.fetch_add(1, Ordering::Relaxed);

        Self(())
    }
}

impl Clone for ShutdownGuard {
    fn clone(&self) -> Self {
        Self::new()
    }
}

impl Drop for ShutdownGuard {
    fn drop(&mut self) {
        release_counter();
    }
}
