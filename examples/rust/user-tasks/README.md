# Rust user-tasks example

Assign a human approval to alice and return the submitted boolean.

Adapted from the [python example](../../python/user_tasks/user_tasks.py).
Requires Rust 1.89+, `lhctl`, and LittleHorse v1.3.1 or current source.
See the [shared setup and configuration](../README.md).

## Run

From the repository root:

```sh
lhctl whoami
cargo run --manifest-path examples/rust/user-tasks/Cargo.toml
```

Keep that terminal open; once registration is printed, use another terminal:

```sh
lhctl run rust-user-tasks
lhctl list userTaskRun <workflow-id>
```

Use the returned user-task GUID to complete alice's task:

```sh
lhctl execute userTaskRun <workflow-id> <user-task-guid>
```

Enter `alice` when prompted for the user ID, then `true` or `false` for `approved`.
The workflow returns that boolean. Smoke mode completes tasks programmatically
and checks both approval and rejection.

This example uses the legacy primitive form supported by v1.3.1 and current source; see the SDK README for struct-backed forms.

Inspect the result with `lhctl get wfRun <workflow-id>`. Press Ctrl-C in the
example terminal to drain workers and exit.

## Verify

```sh
# Compile workflow graphs without connecting to a server:
cargo run --manifest-path examples/rust/user-tasks/Cargo.toml -- --check
# Register, start test runs, provide callbacks/approvals, assert outputs, and exit:
cargo run --manifest-path examples/rust/user-tasks/Cargo.toml -- --smoke
```

Smoke runs create example metadata and workflow runs on the configured server.
