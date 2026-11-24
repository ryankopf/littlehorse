use example_support::{Case, Demo, Error};
use littlehorse::{Variable, Workflow, worker::Worker};
use std::collections::HashMap;
#[tokio::main]
async fn main() -> Result<(), Error> {
    let child = Workflow::define("rust-greeting-child-workflow", |thread| {
        let name = thread.declare(Variable::typed::<String>("name").required());
        let output = thread.execute("rust-child-workflow-greet", [name.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })?;
    let parent = Workflow::define("rust-run-child-workflow", |thread| {
        let child = thread.run_workflow(
            "rust-greeting-child-workflow",
            0,
            HashMap::from([("name".into(), "Ada".into())]),
            None,
        );
        let output = thread.wait_for_child(&child);
        // An explicit result type also works with v1.3.1's output inference.
        let greeting = thread.declare_str("greeting");
        thread.assign(&greeting, output.expression());
        thread.return_value(greeting.expression());
        Ok(())
    })?;
    Demo::new(parent)
        .dependency(child)
        .worker::<String, String>(
            Worker::typed("rust-child-workflow-greet", |name: String, _| async move {
                Ok(format!("Hello from child workflow, {name}!"))
            }),
            "name",
        )
        .case(Case::new("Hello from child workflow, Ada!".to_string()))
        .run()
        .await
}
