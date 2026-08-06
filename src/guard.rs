use core::sync::atomic::{AtomicBool, Ordering};

use crate::ShutdownStage;

impl ShutdownStage {
    pub fn get_drop_guard(&'static self) -> DropGuard {
        DropGuard::new(self)
    }

    pub fn get_atomic_guard(&'static self) -> AtomicGuard {
        AtomicGuard::new(self)
    }
}

pub struct DropGuard {
    stage: &'static ShutdownStage,
}

impl DropGuard {
    fn new(stage: &'static ShutdownStage) -> Self {
        stage.acquire_counter();

        Self { stage }
    }
}

impl Clone for DropGuard {
    fn clone(&self) -> Self {
        Self::new(self.stage)
    }
}

impl Drop for DropGuard {
    fn drop(&mut self) {
        self.stage.release_counter();
    }
}

pub struct AtomicGuard {
    stage: &'static ShutdownStage,

    triggered: AtomicBool,
}

impl AtomicGuard {
    fn new(stage: &'static ShutdownStage) -> Self {
        stage.acquire_counter();

        Self {
            stage,
            triggered: AtomicBool::new(false),
        }
    }

    pub fn release(&self) {
        let already = self.triggered.swap(true, Ordering::Relaxed);

        if !already {
            self.stage.release_counter();
        }
    }
}

impl Drop for AtomicGuard {
    fn drop(&mut self) {
        if !*self.triggered.get_mut() {
            self.stage.release_counter();
        }
    }
}
