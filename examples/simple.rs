use std::{io, thread, time::Duration};

use shutted::ShutdownRequest;

static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();

fn main() {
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
