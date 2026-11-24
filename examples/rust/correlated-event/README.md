# Rust correlated-event example

Correlate an external callback using a business key instead of a workflow ID.

Adapted from the [python example](../../python/correlated_event/example_correlated_event.py).
Requires Rust 1.89+, `lhctl`, and LittleHorse v1.3.1 or current source.
See the [shared setup and configuration](../README.md).

## Run

From the repository root:

```sh
lhctl whoami
cargo run --manifest-path examples/rust/correlated-event/Cargo.toml
```

Keep that terminal open; once registration is printed, use another terminal:

```sh
lhctl run rust-correlated-event order-id order-123
lhctl put correlatedEvent order-123 rust-order-paid BOOL true
```

The workflow completes with the callback boolean. Use a different order ID for independent concurrent runs; correlation consumes the event once.

Inspect the result with `lhctl get wfRun <workflow-id>`. Press Ctrl-C in the
example terminal to drain workers and exit.

## Verify

```sh
# Compile workflow graphs without connecting to a server:
cargo run --manifest-path examples/rust/correlated-event/Cargo.toml -- --check
# Register, start test runs, provide callbacks/approvals, assert outputs, and exit:
cargo run --manifest-path examples/rust/correlated-event/Cargo.toml -- --smoke
```

Smoke runs create example metadata and workflow runs on the configured server.
