//! Handles an event in an interrupt thread while the main thread is waiting.
use littlehorse::{
    ClientConfig, EventOptions, LittleHorseValue, Variable, Workflow,
    proto::{PutExternalEventDefRequest, ReturnType, VariableMutationType},
    worker::Worker,
};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-interrupt-handler", |thread| {
        let count = thread.declare(
            Variable::typed::<i64>("interrupt-count").default_value(0_i64.to_lh().unwrap()),
        );
        thread.interrupt("rust-interrupt", "on-interrupt", |handler| {
            handler.execute("rust-interrupt-notify", ["Interrupted!".into()]);
            handler.mutate(&count, VariableMutationType::Add, 1.into());
            Ok(())
        })?;
        thread.wait_for_condition(count.expression().greater_than(0));
        thread.wait_for_event(EventOptions::new("rust-interrupt-finish").timeout(60.into()));
        thread.return_value(count.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed("rust-interrupt-notify", |message: String, _| async move {
        println!("{message}");
        Ok(message)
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

    for (name, content_type) in [
        ("rust-interrupt", String::type_definition()),
        ("rust-interrupt-finish", bool::type_definition()),
    ] {
        client
            .put_external_event_def(PutExternalEventDefRequest {
                name: name.into(),
                content_type: Some(ReturnType {
                    return_type: Some(content_type),
                }),
                ..Default::default()
            })
            .await?;
    }
    let worker = worker();
    worker
        .register_typed::<String, String>(&mut client, "message")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-interrupt-handler. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
