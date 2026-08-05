use core::{marker::PhantomData, sync::atomic::AtomicBool};
use std::{
    pin::Pin,
    sync::{Mutex, atomic::Ordering},
    task::{Context, Poll, Waker},
};

use crate::{SHUTDOWN_COMPLETE, SHUTDOWN_REQUESTED, ShutdownGuard};

static SHUTDOWN_REQUESTED_STAGE: ShutdownStage = ShutdownStage::new();

static SHUTDOWN_COMPLETE_STAGE: ShutdownStage = ShutdownStage::new();

struct ShutdownStage {
    wakers: Mutex<Option<Vec<Waker>>>,
}

impl ShutdownStage {
    const fn new() -> Self {
        Self {
            wakers: Mutex::new(Some(vec![])),
        }
    }

    fn wake(&self) {
        if let Some(wakers) = self.wakers.lock().unwrap().take() {
            wakers.into_iter().for_each(Waker::wake);
        }
    }
}

trait ShutdownStageGetter {
    fn get_atomic() -> &'static AtomicBool;

    fn get_stage() -> &'static ShutdownStage;
}

struct RequestStage;

impl ShutdownStageGetter for RequestStage {
    fn get_atomic() -> &'static AtomicBool {
        &SHUTDOWN_REQUESTED
    }

    fn get_stage() -> &'static ShutdownStage {
        &SHUTDOWN_REQUESTED_STAGE
    }
}

struct CompleteStage;

impl ShutdownStageGetter for CompleteStage {
    fn get_atomic() -> &'static AtomicBool {
        &SHUTDOWN_COMPLETE
    }

    fn get_stage() -> &'static ShutdownStage {
        &SHUTDOWN_COMPLETE_STAGE
    }
}

pub fn shutdown_request() {
    SHUTDOWN_REQUESTED_STAGE.wake();
}

pub fn shutdown_complete() {
    SHUTDOWN_COMPLETE_STAGE.wake();
}

pub fn wait_for_shutdown_request() -> impl Future<Output = ()> {
    ShutdownFuture {
        stage: PhantomData::<RequestStage>,
    }
}

pub fn wait_for_shutdown_complete() -> impl Future<Output = ()> {
    ShutdownFuture {
        stage: PhantomData::<CompleteStage>,
    }
}

pub fn shutdown_after<F: Future>(future: F) -> impl Future<Output = ()> {
    let shutdown = ShutdownGuard::new();

    async {
        wait_for_shutdown_request().await;

        future.await;

        drop(shutdown);
    }
}

pub struct ShutdownFuture<ShutdownStageGetter> {
    stage: PhantomData<ShutdownStageGetter>,
}

impl<T: ShutdownStageGetter> Future for ShutdownFuture<T> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if T::get_atomic().load(Ordering::Relaxed) {
            return Poll::Ready(());
        }

        match T::get_stage().wakers.lock().unwrap().as_mut() {
            None => Poll::Ready(()),
            Some(wakers) => {
                wakers.push(cx.waker().clone());

                Poll::Pending
            }
        }
    }
}
