use example_support::{Case, Demo, Error};
use littlehorse::{Variable, Workflow, proto::WaitForThreadsStrategy, worker::Worker};
use std::collections::HashMap;
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-child-thread", |thread| {
        let result = thread.declare_str("result");
        let child = thread.spawn(
            "greeting-child",
            HashMap::from([("name".into(), "Ada".into())]),
            |child| {
                let name = child.declare(Variable::typed::<String>("name"));
                let output = child.execute("rust-child-greet", [name.expression()]);
                child.assign(&result, output.expression());
                Ok(())
            },
        )?;
        thread.wait_for_threads(&[child], WaitForThreadsStrategy::WaitForAll);
        thread.return_value(result.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
            Worker::typed("rust-child-greet", |name: String, _| async move {
                Ok(format!("Hello from child, {name}!"))
            }),
            "name",
        )
        .case(Case::new("Hello from child, Ada!".to_string()))
        .run()
        .await
}
