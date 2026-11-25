//! Casts a string input to a double, then casts the double task output to an integer.
use littlehorse::{ClientConfig, LittleHorseValue, Variable, Workflow, worker::Worker};
use std::path::PathBuf;
use tokio::{sync::watch, task::JoinSet};

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-casting", |thread| {
        let text = thread.declare(
            Variable::typed::<String>("string-number")
                .default_value("3.14".to_string().to_lh().unwrap()),
        );
        let discounted = thread.execute(
            "rust-casting-discount",
            [text.expression().cast(f64::type_definition())],
        );
        let doubled = thread.execute(
            "rust-casting-double",
            [discounted.expression().cast(i64::type_definition())],
        );
        thread.return_value(doubled.expression());
        Ok(())
    })
}

fn discount_worker() -> Worker {
    Worker::typed("rust-casting-discount", |value: f64, _| async move {
        Ok(value * 0.9)
    })
}

fn double_worker() -> Worker {
    Worker::typed("rust-casting-double", |value: i64, _| async move {
        Ok(value * 2)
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

    let discount = discount_worker();
    let double = double_worker();
    discount
        .register_typed::<f64, f64>(&mut client, "value")
        .await?;
    double
        .register_typed::<i64, i64>(&mut client, "value")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-casting. Press Ctrl-C to stop the workers.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    let mut running = JoinSet::new();
    for worker in [discount, double] {
        let (config, stop) = (config.clone(), stop.clone());
        running.spawn(async move { worker.run_cluster(config, stop).await });
    }
    while let Some(result) = running.join_next().await {
        result??;
    }
    Ok(())
}
