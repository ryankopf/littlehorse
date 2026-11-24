# Rust conditionals example

Choose a donut or salad with a workflow if/else.

Adapted from the [go example](../../go/conditionals/ifelse/workflow.go).
Requires Rust 1.89+, `lhctl`, and LittleHorse v1.3.1 or current source.
See the [shared setup and configuration](../README.md).

## Run

From the repository root:

```sh
lhctl whoami
cargo run --manifest-path examples/rust/conditionals/Cargo.toml
```

Keep that terminal open; once registration is printed, use another terminal:

```sh
lhctl run rust-conditionals number-of-donuts 3
lhctl run rust-conditionals number-of-donuts 12
```

The output is `Have another donut!` below 10 donuts and `Have a salad!` otherwise. Smoke mode checks both branches.

Inspect the result with `lhctl get wfRun <workflow-id>`. Press Ctrl-C in the
example terminal to drain workers and exit.

## Verify

```sh
# Compile workflow graphs without connecting to a server:
cargo run --manifest-path examples/rust/conditionals/Cargo.toml -- --check
# Register, start test runs, provide callbacks/approvals, assert outputs, and exit:
cargo run --manifest-path examples/rust/conditionals/Cargo.toml -- --smoke
```

Smoke runs create example metadata and workflow runs on the configured server.
