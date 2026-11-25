//! Recommends a donut below 10 donuts and a salad otherwise, using a workflow if/else.
use littlehorse::{ClientConfig, LittleHorseValue, Variable, Workflow, worker::Worker};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-conditionals", |thread| {
        let donuts = thread.declare(
            Variable::typed::<i64>("number-of-donuts").default_value(3_i64.to_lh().unwrap()),
        );
        let message = thread.declare_str("recommendation");
        thread.if_else(
            donuts.expression().less_than(10),
            |thread| {
                thread.assign(&message, "Have another donut!".into());
                Ok(())
            },
            |thread| {
                thread.assign(&message, "Have a salad!".into());
                Ok(())
            },
        )?;
        let output = thread.execute("rust-conditionals-recommend", [message.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed(
        "rust-conditionals-recommend",
        |message: String, _| async move {
            println!("{message}");
            Ok(message)
        },
    )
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
    println!("Registered rust-conditionals. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
