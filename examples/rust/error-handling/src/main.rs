use example_support::{Case, Demo, Error};
use littlehorse::{
    LittleHorseValue, Variable, Workflow,
    dsl::FailureFilter,
    proto::{LhErrorType, LhTaskException},
    worker::{TaskFailure, Worker},
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-error-handling", |thread| {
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
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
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
            }),
            "kind",
        )
        .case(Case::new("technical error handled".to_string()))
        .case(
            Case::new("business exception handled".to_string())
                .input("kind", "business".to_string()),
        )
        .run()
        .await
}
