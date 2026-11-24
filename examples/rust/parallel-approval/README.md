# Rust parallel-approval example

Fan out one human approval thread per reviewer, then join all threads.

Adapted from the [python example](../../python/parallel_approvals/parallel_approvals.py).
Requires Rust 1.89+, `lhctl`, and LittleHorse v1.3.1 or current source.
See the [shared setup and configuration](../README.md).

## Run

From the repository root:

```sh
lhctl whoami
cargo run --manifest-path examples/rust/parallel-approval/Cargo.toml
```

Keep that terminal open; once registration is printed, use another terminal:

```sh
lhctl run rust-parallel-approval
lhctl list userTaskRun <workflow-id>
```

Two tasks are assigned to alice and bob. Complete each using its GUID from the list:

```sh
lhctl execute userTaskRun <workflow-id> <user-task-guid>
```

Enter the assigned user ID (`alice` or `bob`), then `true` or `false` for `approved`.
Repeat for the other task. Output is `true` only if both approve. Smoke mode checks
all-approved and all-rejected runs.

The form uses primitive boolean fields for v1.3.1 compatibility.

Inspect the result with `lhctl get wfRun <workflow-id>`. Press Ctrl-C in the
example terminal to drain workers and exit.

## Verify

```sh
# Compile workflow graphs without connecting to a server:
cargo run --manifest-path examples/rust/parallel-approval/Cargo.toml -- --check
# Register, start test runs, provide callbacks/approvals, assert outputs, and exit:
cargo run --manifest-path examples/rust/parallel-approval/Cargo.toml -- --smoke
```

Smoke runs create example metadata and workflow runs on the configured server.
