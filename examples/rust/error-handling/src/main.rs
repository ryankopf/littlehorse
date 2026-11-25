//! Handles technical task errors and named business exceptions separately.
use littlehorse::{
    ClientConfig, LittleHorseValue, Variable, Workflow,
    dsl::FailureFilter,
    proto::{LhErrorType, LhTaskException},
    worker::{TaskFailure, Worker},
};
use std::path::PathBuf;
use tokio::sync::watch;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-error-handling", |thread| {
        let kind = thread.declare(
            Variable::typed::<String>("kind")
                .default_value("technical".to_string().to_lh().unwrap()),
        );
        let result = thread.declare_str("result");
        let failed = thread.execute("rust-fail-task", [kind.expression()]);
        thread.handle(
            &failed,
            FailureFilter::Error(Some(LhErrorType::TaskError)),
            |handler| {
                handler.assign(&result, "technical error handled".into());
                Ok(())
            },
        )?;
        thread.handle(
            &failed,
            FailureFilter::Exception(Some("declined".into())),
            |handler| {
                handler.assign(&result, "business exception handled".into());
                Ok(())
            },
        )?;
        thread.return_value(result.expression());
        Ok(())
    })
}

fn worker() -> Worker {
    Worker::typed::<String, String, _, _>("rust-fail-task", |kind: String, _| async move {
        if kind == "business" {
            Err(TaskFailure::Exception(Box::new(LhTaskException {
                name: "declined".into(),
                message: "simulated business rejection".into(),
                ..Default::default()
            })))
        } else {
            Err(TaskFailure::Error("simulated technical failure".into()))
        }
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
        .register_typed::<String, String>(&mut client, "kind")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-error-handling. Press Ctrl-C to stop the worker.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    worker.run_cluster(config, stop).await?;
    Ok(())
}
