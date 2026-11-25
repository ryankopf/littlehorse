//! Spawns a child thread with an input, waits for it, and returns the variable it set.
use littlehorse::{
    ClientConfig, Variable, Workflow, proto::WaitForThreadsStrategy, worker::Worker,
};
use std::{collections::HashMap, path::PathBuf};
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-child-thread", |thread| {
        let result = thread.declare_str("result");
        let child = thread.spawn(
            "greeting-child",
            HashMap::from([("name".into(), "Ada".into())]),
            |child| {
                let name = child.declare(Variable::typed::<String>("name"));
                let output = child.execute("rust-child-greet", [name.expression()]);
                child.assign(&result, output.expression());
                Ok(())
            },
        )?;
        thread.wait_for_threads(&[child], WaitForThreadsStrategy::WaitForAll);
        thread.return_value(result.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-child-greet", |name: String, _| async move {
        Ok(format!("Hello from child, {name}!"))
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
    workflow()?.register(&mut client).await?;
    println!("Registered rust-child-thread. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
