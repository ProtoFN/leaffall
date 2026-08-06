use event_listener::Event;

use crate::ShutdownStage;

impl ShutdownStage {
    pub async fn wait_complete(&'static self) {
        if self.is_complete() {
            return;
        }

        let listener = self.event.event.listen();

        if self.is_complete() {
            return;
        }

        listener.await;
    }

    pub fn guard_future<F: Future>(&'static self, future: F) -> impl Future<Output = ()> {
        let guard = self.get_guard();

        async {
            future.await;

            drop(guard);
        }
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

    pub fn notify(&self) {
        self.event.notify_relaxed(usize::MAX);
    }
}
