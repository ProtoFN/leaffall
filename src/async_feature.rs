use std::{
    pin::Pin,
    sync::{Mutex, atomic::Ordering},
    task::{Context, Poll, Waker},
};

use crate::SHUTDOWN;

static WAKERS: Mutex<Option<Vec<Waker>>> = Mutex::new(Some(vec![]));

pub fn shutdown() {
    if let Some(wakers) = WAKERS.lock().unwrap().take() {
        wakers.into_iter().for_each(Waker::wake);
    }
}

pub struct ShutdownFuture;

impl Future for ShutdownFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if SHUTDOWN.load(Ordering::Relaxed) {
            return Poll::Ready(());
        }

        match WAKERS.lock().unwrap().as_mut() {
            None => Poll::Ready(()),
            Some(wakers) => {
                wakers.push(cx.waker().clone());

                Poll::Pending
            }
        }
    }
}
