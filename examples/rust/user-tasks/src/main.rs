//! Assigns a human approval to alice and returns the submitted boolean.
use littlehorse::{ClientConfig, Workflow, schema::UserTaskSchema};
use std::path::PathBuf;

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-user-tasks", |thread| {
        let answer = thread.user_task(
            "rust-review-request",
            Some("alice".into()),
            None,
            Some("Approve this request?".into()),
        );
        let approved = thread.declare_bool("approved");
        thread.assign(&approved, answer.expression().json_path("$.approved"));
        thread.return_value(approved.expression());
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
        .put_user_task_def(
            UserTaskSchema::new("rust-review-request")
                .field(UserTaskSchema::typed_field::<bool>("approved", true)?)
                .compile()?,
        )
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-user-tasks. It has no task workers, so nothing else needs to run.");
    Ok(())
}
