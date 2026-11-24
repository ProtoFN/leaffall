use std::{io, thread, time::Duration};

use leaffall::ShutdownRequest;

static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();

fn main() {
    SHUTDOWN.add_hook(Box::new(|| {
        println!("hook");
    }));

    thread::spawn(|| {
        io::stdin().lines().next();

        SHUTDOWN.trigger();
    });

    while !SHUTDOWN.is_complete() {
        thread::sleep(Duration::from_millis(500));

        println!("working...");
    }

    println!("shutting down...");
}
