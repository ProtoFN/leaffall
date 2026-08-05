#![cfg_attr(not(feature = "std"), no_std)]

use core::{
    ops::Deref,
    sync::atomic::{AtomicBool, AtomicU32, Ordering},
};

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
            counter: AtomicU32::new(1),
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

    pub const fn request(&'static self) -> ShutdownRequest {
        ShutdownRequest::from(self.chain())
    }

    pub fn is_complete(&self) -> bool {
        self.complete.load(Ordering::Relaxed)
    }

    pub fn get_guard(&'static self) -> ShutdownGuard {
        ShutdownGuard::new(self)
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
            stage.release_counter();
        }
    }
}

impl Default for ShutdownStage {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ShutdownRequest {
    stage: ShutdownStage,

    triggered: AtomicBool,
}

impl ShutdownRequest {
    const fn from(stage: ShutdownStage) -> Self {
        Self {
            stage,
            triggered: AtomicBool::new(false),
        }
    }

    pub const fn new() -> Self {
        Self::from(ShutdownStage::new())
    }

    pub fn trigger(&self) {
        let already = self.triggered.swap(true, Ordering::Relaxed);

        if already {
            return;
        }

        self.release_counter();
    }
}

impl Default for ShutdownRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for ShutdownRequest {
    type Target = ShutdownStage;

    fn deref(&self) -> &Self::Target {
        &self.stage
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
