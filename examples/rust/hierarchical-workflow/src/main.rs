//! A parent workflow exposes a public variable; a separately started child workflow
//! inherits and reads it.
use littlehorse::{
    ClientConfig, EventOptions, LittleHorseValue, Variable, Workflow,
    proto::{PutExternalEventDefRequest, ReturnType, WfRunVariableAccessLevel},
    worker::Worker,
};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn parent_workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-hierarchical-workflow", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("input-name")
                .default_value("Ada".to_string().to_lh().unwrap())
                .access(WfRunVariableAccessLevel::PublicVar),
        );
        thread.wait_for_event(EventOptions::new("rust-hierarchy-finished").timeout(60.into()));
        thread.return_value(name.expression());
        Ok(())
    })
}

fn child_workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Ok(Workflow::define("rust-hierarchical-child", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("input-name").access(WfRunVariableAccessLevel::InheritedVar),
        );
        let output = thread.execute("rust-hierarchy-greet", [name.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })?
    .parent("rust-hierarchical-workflow", 0))
}

fn worker() -> Worker {
    Worker::typed("rust-hierarchy-greet", |name: String, _| async move {
        Ok(format!("Hello, {name}!"))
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

    client
        .put_external_event_def(PutExternalEventDefRequest {
            name: "rust-hierarchy-finished".into(),
            content_type: Some(ReturnType {
                return_type: Some(bool::type_definition()),
            }),
            ..Default::default()
        })
        .await?;
    let worker = worker();
    worker
        .register_typed::<String, String>(&mut client, "name")
        .await?;
    // Register the parent first; the child inherits its public variable.
    parent_workflow()?.register(&mut client).await?;
    child_workflow()?.register(&mut client).await?;
    println!("Registered rust-hierarchical-workflow. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
