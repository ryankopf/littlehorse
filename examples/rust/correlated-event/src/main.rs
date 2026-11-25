//! Waits for a callback correlated by a business key instead of the workflow run ID.
use littlehorse::{
    ClientConfig, EventOptions, LittleHorseValue, Variable, Workflow,
    proto::{CorrelatedEventConfig, PutExternalEventDefRequest, ReturnType},
};
use std::path::PathBuf;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-correlated-event", |thread| {
        let key = thread.declare(
            Variable::typed::<String>("order-id")
                .default_value("order-123".to_string().to_lh().unwrap()),
        );
        let paid = thread.wait_for_event(
            EventOptions::new("rust-order-paid")
                .correlation(key.expression(), false)
                .timeout(60.into()),
        );
        thread.return_value(paid.expression());
        Ok(())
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
    let mut client = config()?.connect().await?;

    client
        .put_external_event_def(PutExternalEventDefRequest {
            name: "rust-order-paid".into(),
            content_type: Some(ReturnType {
                return_type: Some(bool::type_definition()),
            }),
            correlated_event_config: Some(CorrelatedEventConfig {
                delete_after_first_correlation: true,
                ..Default::default()
            }),
            ..Default::default()
        })
        .await?;
    workflow()?.register(&mut client).await?;
    println!(
        "Registered rust-correlated-event. It has no task workers, so nothing else needs to run."
    );
    Ok(())
}
