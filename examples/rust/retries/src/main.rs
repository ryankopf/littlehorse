//! Retries a technical task failure, using the per-run attempt number.
use littlehorse::{
    ClientConfig, TaskOptions, Workflow,
    worker::{TaskFailure, Worker},
};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-retries", |thread| {
        let output = thread.execute_with(
            TaskOptions::new("rust-retry-task", ["retry me".into()])
                .retries(2)
                .timeout(10),
        );
        thread.return_value(output.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-retry-task", |_: String, context| async move {
        let attempt = context.task.attempt_number;
        println!("Attempt {attempt}");
        if attempt == 0 {
            return Err(TaskFailure::Error("simulated transient failure".into()));
        }
        Ok(format!("Succeeded on attempt {attempt}"))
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
        .register_typed::<String, String>(&mut client, "message")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-retries. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
