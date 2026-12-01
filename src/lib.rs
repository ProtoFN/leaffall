//! Lightweight library for staged graceful shutdown.
//!
//! Declare `ShutdownRequest` static field:
//!
//! ```
//! static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();
//! ```
//!
//! You can `trigger()` it to invoke shutdown.
//!
//! To delay shutdown you can use `get_guard()`.
//! Shutdown will not be complete until all guards are dropped.
//! If you create guard of complete shutdown, it will not affect its state.
//!
//! Also you can chain stages. Use `ShutdownStage::new()` to create last stage,
//! use `chain()` to create middle stage, and `request()` to create initial stage.
//!
//! ```
//! // First stage. Trigger this.
//! static SHUTDOWN_REQUEST: ShutdownRequest = SHUTDOWN_SERVER.request();
//!
//! // After SHUTDOWN_REQUEST, but before SHUTDOWN_DATABASE.
//! static SHUTDOWN_SERVER: ShutdownStage = SHUTDOWN_DATABASE.chain();
//!
//! // Last stage.
//! static SHUTDOWN_DATABASE: ShutdownStage = ShutdownStage::new();
//! ```
//!
//! Note that stages are chained in reverse order.
//!
//! # Futures
//!
//! You can use API for futures.
//! `guard_future()` will wrap your future.
//! Stage will be guarded until future will not complete.
//! Note that that will not spawn future. Use your runtime for it.
//!
//! If you have `event` feature enabled, you can use `wait_complete()`.
//! For `event` feature is stronly recommended to also enable `std` or `critical_section`.
//!
//! # Features
//!
//! - `event` - provides `ShutdownStage::wait_complete())`. It's strongly recommended to also enable `std` or `critical-section`.
//! - `std` *(default)* - use `std` for `event` implementation.
//! - `critical-section` - use `critical-section` crate for `event` implementation.

#![cfg_attr(not(feature = "std"), no_std)]

use core::{
    ops::Deref,
    sync::atomic::{AtomicBool, AtomicU32, Ordering},
};

pub use guard::ShutdownGuard;

mod guard;

#[cfg(feature = "std")]
mod hook;

#[cfg(feature = "event")]
mod event;

/// Stage of shutdown.
pub struct ShutdownStage {
    complete: AtomicBool,

    counter: AtomicU32,

    #[cfg(feature = "std")]
    hook: hook::ShutdownStageHook,

    #[cfg(feature = "event")]
    event: event::ShutdownStageEvent,

    next: Option<&'static ShutdownStage>,
}

impl ShutdownStage {
    /// Creates new `ShutdownStage`.
    ///
    /// Intended to create last stage.
    ///
    /// # Examples
    ///
    /// ```
    /// static SHUTDOWN_END: ShutdownStage = ShutdownStage::new();
    /// ```
    pub const fn new() -> Self {
        Self {
            complete: AtomicBool::new(false),
            counter: AtomicU32::new(1),
            #[cfg(feature = "std")]
            hook: hook::ShutdownStageHook::new(),
            #[cfg(feature = "event")]
            event: event::ShutdownStageEvent::new(),
            next: None,
        }
    }

    /// Creates new `ShutdownStage` that will trigger `self` stage on complete.
    ///
    /// Intended to create previous stage.
    ///
    /// Note that stages must be chained in reverse order.
    ///
    /// # Examples
    ///
    /// ```
    /// static SHUTDOWN_MIDDLE: ShutdownStage = SHUTDOWN_END.chain();
    ///
    /// static SHUTDOWN_END: ShutdownStage = ShutdownStage::new();
    /// ```
    pub const fn chain(&'static self) -> Self {
        let mut stage = Self::new();

        stage.next = Some(self);

        stage
    }

    /// Creates new `ShutdownRequest` that will trigger `self` stage on complete.
    ///
    /// Intended to create first stage.
    ///
    /// Note that stages must be chained in reverse order.
    ///
    /// # Examples
    ///
    /// ```
    /// static SHUTDOWN: ShutdownRequest = SHUTDOWN_END.request();
    /// ```
    pub const fn request(&'static self) -> ShutdownRequest {
        ShutdownRequest::from(self.chain())
    }

    /// Checks for stage completion.
    pub fn is_complete(&self) -> bool {
        self.complete.load(Ordering::Relaxed)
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

        #[cfg(feature = "std")]
        self.hook.shutdown();

        #[cfg(feature = "event")]
        self.event.shutdown();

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

/// `ShutdownStage` that can be triggered.
///
/// Intended to use as first stage.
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

    /// Creates new `ShutdownRequest`.
    ///
    /// Intended to create single stage.
    ///
    /// # Examples
    ///
    /// ```
    /// static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();
    /// ```
    pub const fn new() -> Self {
        Self::from(ShutdownStage::new())
    }

    /// Will trigger this stage.
    ///
    /// If no guards are exist it will trigger this stage immediatly.
    /// If guards exist stage will be triggered on drop of last guard.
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
