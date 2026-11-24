use event_listener::Event;

use crate::ShutdownStage;

impl ShutdownStage {
    /// Wait for stage completion (until `is_complete()` becomes `true`).
    ///
    /// # Examples
    ///
    /// ```
    /// SHUTDOWN.wait_complete().await;
    ///
    /// assert_eq!(SHUTDOWN.is_complete(), true);
    /// ```
    pub async fn wait_complete(&self) {
        if self.is_complete() {
            return;
        }

        let listener = self.event.event.listen();

        if self.is_complete() {
            return;
        }

        listener.await;
    }
}

pub struct ShutdownStageEvent {
    event: Event,
}

impl ShutdownStageEvent {
    pub const fn new() -> Self {
        Self {
            event: Event::new(),
        }
    }

    pub fn shutdown(&self) {
        self.event.notify_relaxed(usize::MAX);
    }
}
