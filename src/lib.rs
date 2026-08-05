#![cfg_attr(not(feature = "std"), no_std)]

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[cfg(feature = "async")]
mod async_feature;

pub struct ShutdownStage {
    complete: AtomicBool,

    counter: AtomicU32,

    #[cfg(feature = "async")]
    wakers: async_feature::ShutdownStageWakers,

    next: Option<&'static ShutdownStage>,
}

impl ShutdownStage {
    pub const fn new() -> Self {
        Self {
            complete: AtomicBool::new(false),
            counter: AtomicU32::new(0),
            #[cfg(feature = "async")]
            wakers: async_feature::ShutdownStageWakers::new(),
            next: None,
        }
    }

    pub const fn chain(&'static self) -> Self {
        let mut stage = Self::new();

        stage.next = Some(self);

        stage
    }

    pub fn is_complete(&self) -> bool {
        self.complete.load(Ordering::Relaxed)
    }

    pub fn get_guard(&'static self) -> ShutdownGuard {
        ShutdownGuard::new(self)
    }

    pub fn trigger(&self) {
        let counter = self.counter.load(Ordering::Relaxed);

        if counter == 0 {
            self.shutdown();
        }
    }

    fn acquire_counter(&self) {
        self.counter.fetch_add(1, Ordering::Relaxed);
    }

    fn release_counter(&self) {
        let counter = self.counter.fetch_sub(1, Ordering::Relaxed);

        if counter == 1 {
            self.shutdown();
        }
    }

    fn shutdown(&self) {
        let already = self.complete.swap(true, Ordering::Relaxed);

        if already {
            return;
        }

        #[cfg(feature = "async")]
        self.wakers.wake();

        if let Some(stage) = self.next {
            stage.trigger();
        }
    }
}

impl Default for ShutdownStage {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ShutdownGuard {
    stage: &'static ShutdownStage,
}

impl ShutdownGuard {
    pub fn new(stage: &'static ShutdownStage) -> Self {
        stage.acquire_counter();

        Self { stage }
    }
}

impl Clone for ShutdownGuard {
    fn clone(&self) -> Self {
        Self::new(self.stage)
    }
}

impl Drop for ShutdownGuard {
    fn drop(&mut self) {
        self.stage.release_counter();
    }
}
