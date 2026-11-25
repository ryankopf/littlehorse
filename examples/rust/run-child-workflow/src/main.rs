//! Registers a separate child WfSpec, invokes it from a parent, and returns its result.
use littlehorse::{ClientConfig, Variable, Workflow, worker::Worker};
use std::{collections::HashMap, path::PathBuf};
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn child_workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-greeting-child-workflow", |thread| {
        let name = thread.declare(Variable::typed::<String>("name").required());
        let output = thread.execute("rust-child-workflow-greet", [name.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })
}

fn parent_workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-run-child-workflow", |thread| {
        let child = thread.run_workflow(
            "rust-greeting-child-workflow",
            0,
            HashMap::from([("name".into(), "Ada".into())]),
            None,
        );
        let output = thread.wait_for_child(&child);
        // An explicit result type also works with v1.3.1's output inference.
        let greeting = thread.declare_str("greeting");
        thread.assign(&greeting, output.expression());
        thread.return_value(greeting.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-child-workflow-greet", |name: String, _| async move {
        Ok(format!("Hello from child workflow, {name}!"))
    })
}

fn config() -> Result<ClientConfig, Error> {
    let path = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".config/littlehorse.config"));
    match path.filter(|path| path.is_file()) {
        Some(path) => ClientConfig::from_file(path),
        None => ClientConfig::from_env(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let config = config()?;
    let mut client = config.clone().connect().await?;

    let worker = worker();
    worker
        .register_typed::<String, String>(&mut client, "name")
        .await?;
    // Register the child first so the parent can reference it.
    child_workflow()?.register(&mut client).await?;
    parent_workflow()?.register(&mut client).await?;
    println!("Registered rust-run-child-workflow. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
