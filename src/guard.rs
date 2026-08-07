//! Contains implementation of `get_guard()` for `ShutdownStage`.
//!
//! # Examples
//!
//! ```
//! let guard = SHUTDOWN.get_guard();
//!
//! SHUTDOWN.trigger(); // Defer trigger until all guards dropped.
//!
//! drop(guard); // SHUTDOWN will be triggered here.
//! ```

use crate::ShutdownStage;

impl ShutdownStage {
    /// Get shutdown guard from this `ShutdownStage`.
    ///
    /// Creates new `ShutdownGuard` struct and returns it.
    /// Stage can not be complete until all active guards are dropped.
    ///
    /// If you call this method after `ShutdownStage` completes
    /// guard will be inactive and will not change state of stage.
    ///
    /// # Examples
    ///
    /// ```
    /// let guard = SHUTDOWN.get_guard();
    ///
    /// SHUTDOWN.trigger(); // Defer trigger until all guards dropped.
    ///
    /// drop(guard); // SHUTDOWN will be triggered here.
    /// ```
    pub fn get_guard(&'static self) -> ShutdownGuard {
        ShutdownGuard::new(self)
    }

    /// Wrap future in guard.
    ///
    /// Creates new `ShutdownGuard` that will be dropped on future completes.
    /// Note that it will not spawn future. You need to use your runtime for it.
    ///
    /// # Examples
    ///
    /// ```
    /// let future = tokio::time::sleep(Duration::from_secs(5));
    ///
    /// let guarded_future = SHUTDOWN.guard_future(future);
    ///
    /// tokio::spawn(guarded_future); // Don't forget to spawn.
    /// ```
    pub fn guard_future<F: Future>(&'static self, future: F) -> impl Future<Output = ()> {
        let guard = self.get_guard();

        async {
            future.await;

            drop(guard);
        }
    }
}

/// Guard struct for `ShutdownStage`.
///
/// To obtain it use `ShutdownStage::get_guard()`.
///
/// `clone()` creates new distinct guard.
pub struct ShutdownGuard {
    stage: &'static ShutdownStage,
}

impl ShutdownGuard {
    fn new(stage: &'static ShutdownStage) -> Self {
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
