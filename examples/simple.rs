use std::{io, thread, time::Duration};

fn main() {
    thread::spawn(|| {
        io::stdin().lines().next();

        shutted::request_shutdown();
    });

    while !shutted::is_shutdown_requested() {
        thread::sleep(Duration::from_millis(500));

        println!("working...");
    }

    println!("shutting down...");
}
