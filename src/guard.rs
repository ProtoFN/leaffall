use crate::ShutdownStage;

impl ShutdownStage {
    pub fn get_guard(&'static self) -> ShutdownGuard {
        ShutdownGuard::new(self)
    }

    pub fn guard_future<F: Future>(&'static self, future: F) -> impl Future<Output = ()> {
        let guard = self.get_guard();

        async {
            future.await;

            drop(guard);
        }
    }
}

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
