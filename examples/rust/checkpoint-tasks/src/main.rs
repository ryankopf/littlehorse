use example_support::{Case, Demo, Error};
use littlehorse::{
    TaskOptions, Workflow,
    worker::{TaskFailure, Worker},
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let executions = Arc::new(AtomicUsize::new(0));
    let workflow = Workflow::define("rust-checkpoint-tasks", |thread| {
        let output = thread
            .execute_with(TaskOptions::new("rust-checkpoint-greet", ["Ada".into()]).retries(1));
        thread.return_value(output.expression());
        Ok(())
    })?;
    let worker = Worker::typed("rust-checkpoint-greet", {
        let executions = executions.clone();
        move |name: String, mut context| {
            let executions = executions.clone();
            async move {
                let first = context
                    .checkpoint_typed(|| async {
                        executions.fetch_add(1, Ordering::SeqCst);
                        println!("Executing first checkpoint");
                        Ok(format!("hello {name}"))
                    })
                    .await?;
                if context.task.attempt_number == 0 {
                    return Err(TaskFailure::Error("failure after persistence".into()));
                }
                let second = context
                    .checkpoint_typed(|| async { Ok(", second checkpoint complete".to_string()) })
                    .await?;
                Ok(first + &second)
            }
        }
    });
    Demo::new(workflow)
        .worker::<String, String>(worker, "name")
        .case(Case::new(
            "hello Ada, second checkpoint complete".to_string(),
        ))
        .run()
        .await?;
    if std::env::args().any(|arg| arg == "--smoke") {
        assert_eq!(
            executions.load(Ordering::SeqCst),
            1,
            "persisted checkpoint must be replayed"
        );
    }
    Ok(())
}
