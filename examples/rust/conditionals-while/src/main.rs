//! Eats donuts in a workflow loop until the counter reaches zero.
use littlehorse::{
    ClientConfig, LittleHorseValue, Variable, Workflow, proto::VariableMutationType, worker::Worker,
};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-conditionals-while", |thread| {
        let donuts = thread.declare(
            Variable::typed::<i64>("number-of-donuts").default_value(3_i64.to_lh().unwrap()),
        );
        thread.while_loop(donuts.expression().greater_than(0), |thread| {
            thread.mutate(&donuts, VariableMutationType::Subtract, 1.into());
            thread.execute("rust-eating-donut", [donuts.expression()]);
            Ok(())
        })?;
        thread.return_value(donuts.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-eating-donut", |remaining: i64, _| async move {
        println!("Donuts left: {remaining}");
        Ok(remaining)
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
        .register_typed::<i64, i64>(&mut client, "remaining")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-conditionals-while. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
