//! A minimal greeting workflow:
//! 1. Declare a "name" variable of type String.
//! 2. Pass that variable into the "rust-basic-greet" task and return its output.
use littlehorse::{ClientConfig, LittleHorseValue, Variable, Workflow, worker::Worker};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-basic", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("name").default_value("world".to_string().to_lh().unwrap()),
        );
        let greeting = thread.execute("rust-basic-greet", [name.expression()]);
        thread.return_value(greeting.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-basic-greet", |name: String, context| async move {
        let greeting = format!("Hello, {name}!");
        context.log(&greeting);
        println!("{greeting}");
        Ok(greeting)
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
    println!("Registered rust-basic. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
