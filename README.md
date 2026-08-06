# leaffall

Lightweight library for staged graceful shutdown.

### How to use

Add:

```sh
leaffall = { version = "<VERSION>", features = ["async"] }
```

Declare `ShutdownRequest` static field:

```rust
static SHUTDOWN: ShutdownRequest = ShutdownRequest::new();
```

Check:

```rust
let complete = SHUTDOWN.is_complete();

SHUTDOWN.wait_complete().await;
```

Trigger:

```rust
SHUTDOWN.trigger();
```

Guard:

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

Chain:

Note that stages chained in reverse order.

```rust
static SHUTDOWN_REQUEST: ShutdownRequest = SHUTDOWN_SERVER.request(); // First stage. Trigger this.

static SHUTDOWN_SERVER: ShutdownStage = SHUTDOWN_DATABASE.chain(); // After SHUTDOWN_REQUEST, but before SHUTDOWN_DATABASE.

static SHUTDOWN_DATABASE: ShutdownStage = ShutdownStage::new(); // Last stage;
```
