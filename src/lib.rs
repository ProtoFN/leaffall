#![cfg_attr(not(feature = "std"), no_std)]

use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(feature = "async")]
mod async_feature;

static SHUTDOWN: AtomicBool = AtomicBool::new(false);

#[cfg(not(feature = "async"))]
pub fn shutdown() {
    SHUTDOWN.store(true, Ordering::Relaxed);
}

#[cfg(feature = "async")]
pub fn shutdown() {
    let already = SHUTDOWN.swap(true, Ordering::Relaxed);

    if !already {
        async_feature::shutdown();
    }
}

pub fn is_shutdown_requested() -> bool {
    SHUTDOWN.load(Ordering::Relaxed)
}

#[cfg(feature = "async")]
pub fn wait_for_shutdown() -> impl Future<Output = ()> {
    async_feature::ShutdownFuture
}
