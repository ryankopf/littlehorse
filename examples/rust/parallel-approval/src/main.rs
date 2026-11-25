//! Fans out one human approval thread per reviewer, then joins all threads.
use littlehorse::{
    ClientConfig, LittleHorseValue, Variable, Workflow,
    proto::{VariableMutationType, VariableType, WaitForThreadsStrategy},
    schema::UserTaskSchema,
    to_value,
};
use std::{collections::HashMap, path::PathBuf};

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, Error> {
    let reviewers = to_value(&serde_json::json!(["alice", "bob"]))?;
    Ok(Workflow::define("rust-parallel-approval", |thread| {
        let reviewers = thread.declare(
            Variable::primitive("reviewers", VariableType::JsonArr).default_value(reviewers),
        );
        let rejections = thread
            .declare(Variable::typed::<i64>("rejections").default_value(0_i64.to_lh().unwrap()));
        let approvals = thread.for_each(
            "one-approval",
            reviewers.expression(),
            HashMap::new(),
            |child| {
                // INPUT is the foreach element supplied by LittleHorse.
                let reviewer = child.declare(Variable::typed::<String>("INPUT"));
                let answer = child.user_task(
                    "rust-parallel-review",
                    Some(reviewer.expression()),
                    None,
                    Some("Approve this item?".into()),
                );
                child.do_if(
                    answer.expression().json_path("$.approved").equals(false),
                    |child| {
                        child.mutate(&rejections, VariableMutationType::Add, 1.into());
                        Ok(())
                    },
                )?;
                Ok(())
            },
        )?;
        thread.wait_for_thread_list(approvals.expression(), WaitForThreadsStrategy::WaitForAll);
        thread.return_value(rejections.expression().equals(0));
        Ok(())
    })?)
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
            UserTaskSchema::new("rust-parallel-review")
                .field(UserTaskSchema::typed_field::<bool>("approved", true)?)
                .compile()?,
        )
        .await?;
    workflow()?.register(&mut client).await?;
    println!(
        "Registered rust-parallel-approval. It has no task workers, so nothing else needs to run."
    );
    Ok(())
}
