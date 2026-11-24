# Rust wait-for-condition example

Wait for a shared counter to reach zero; interrupt events decrement it.

Adapted from the [python example](../../python/wait_for_condition/wait_for_condition.py).
Requires Rust 1.89+, `lhctl`, and LittleHorse v1.3.1 or current source.
See the [shared setup and configuration](../README.md).

## Run

From the repository root:

```sh
lhctl whoami
cargo run --manifest-path examples/rust/wait-for-condition/Cargo.toml
```

Keep that terminal open; once registration is printed, use another terminal:

```sh
lhctl run rust-wait-for-condition
lhctl postEvent <workflow-id> rust-subtract BOOL true
lhctl postEvent <workflow-id> rust-subtract BOOL true
```

The run stays active after the first event and completes with output `0` after the second.

Inspect the result with `lhctl get wfRun <workflow-id>`. Press Ctrl-C in the
example terminal to drain workers and exit.

## Verify

```sh
# Compile workflow graphs without connecting to a server:
cargo run --manifest-path examples/rust/wait-for-condition/Cargo.toml -- --check
# Register, start test runs, provide callbacks/approvals, assert outputs, and exit:
cargo run --manifest-path examples/rust/wait-for-condition/Cargo.toml -- --smoke
```

Smoke runs create example metadata and workflow runs on the configured server.
