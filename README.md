# leaffall

Lightweight library for staged graceful shutdown.

[Crate](https://crates.io/crates/leaffall) | [Docs](https://docs.rs/leaffall/latest/leaffall/) | [Changelog](https://github.com/ProtoFN/leaffall/blob/master/CHANGELOG.md) | [License](https://github.com/ProtoFN/leaffall/blob/master/LICENSE.txt)

### How to use

Add dependency:

```toml
leaffall = { version = "<VERSION>", features = ["event"] }
```

Declare `ShutdownRequest` static field:

```rust
static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();
```

Add hooks:

```rust
SHUTDOWN.add_hook(Box::new(|| {
    println!("hook");
}));
```

Check stage for completion:

```rust
let complete = SHUTDOWN.is_complete();

SHUTDOWN.wait_complete().await;
```

Trigger first stage:

```rust
SHUTDOWN.trigger();
```

Guard stage from completion:

```rust
let guard = SHUTDOWN.get_guard();

SHUTDOWN.trigger(); // Defer trigger until all guards dropped.

drop(guard); // SHUTDOWN will be triggered here.
```

Guard futures:

```rust
let future = tokio::time::sleep(Duration::from_secs(5));

let guarded_future = SHUTDOWN.guard_future(future);

tokio::spawn(guarded_future); // Don't forget to spawn.
```

Chain stages:

Note that stages chained in reverse order.

```rust
// First stage. Trigger this.
static SHUTDOWN_REQUEST: ShutdownRequest = SHUTDOWN_SERVER.request();

// After SHUTDOWN_REQUEST, but before SHUTDOWN_DATABASE.
static SHUTDOWN_SERVER: ShutdownStage = SHUTDOWN_DATABASE.chain();

// Last stage.
static SHUTDOWN_DATABASE: ShutdownStage = ShutdownStage::new();
```
