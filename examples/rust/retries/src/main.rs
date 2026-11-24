use example_support::{Case, Demo, Error};
use littlehorse::{
    TaskOptions, Workflow,
    worker::{TaskFailure, Worker},
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-retries", |thread| {
        let output = thread.execute_with(
            TaskOptions::new("rust-retry-task", ["retry me".into()])
                .retries(2)
                .timeout(10),
        );
        thread.return_value(output.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
            Worker::typed("rust-retry-task", |_: String, context| async move {
                let attempt = context.task.attempt_number;
                println!("Attempt {attempt}");
                if attempt == 0 {
                    return Err(TaskFailure::Error("simulated transient failure".into()));
                }
                Ok(format!("Succeeded on attempt {attempt}"))
            }),
            "message",
        )
        .case(Case::new("Succeeded on attempt 1".to_string()))
        .run()
        .await
}
