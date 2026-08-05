use std::{
    pin::Pin,
    sync::Mutex,
    task::{Context, Poll, Waker},
};

use crate::ShutdownStage;

impl ShutdownStage {
    pub fn wait_complete(&'static self) -> impl Future<Output = ()> {
        ShutdownFuture { stage: self }
    }

    pub fn on_complete<F: Future>(
        &'static self,
        stage: &'static ShutdownStage,
        future: F,
    ) -> impl Future<Output = ()> {
        let guard = stage.get_guard();

        async {
            self.wait_complete().await;

            future.await;

            drop(guard);
        }
    }

    pub fn spawn_guard<F: Future>(&'static self, future: F) -> impl Future<Output = ()> {
        let guard = self.get_guard();

        async {
            future.await;

            drop(guard);
        }
    }
}

pub struct ShutdownStageWakers {
    wakers: Mutex<Option<Vec<Waker>>>,
}

impl ShutdownStageWakers {
    pub const fn new() -> Self {
        Self {
            wakers: Mutex::new(Some(vec![])),
        }
    }

    pub fn wake(&self) {
        if let Some(wakers) = self.wakers.lock().unwrap().take() {
            wakers.into_iter().for_each(Waker::wake);
        }
    }
}

pub struct ShutdownFuture {
    stage: &'static ShutdownStage,
}

impl Future for ShutdownFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.stage.is_complete() {
            return Poll::Ready(());
        }

        match self.stage.wakers.wakers.lock().unwrap().as_mut() {
            None => Poll::Ready(()),
            Some(wakers) => {
                wakers.push(cx.waker().clone());

                Poll::Pending
            }
        }
    }
}
