use example_support::{Action, Case, Demo, Error};
use littlehorse::{
    EventOptions, LittleHorseValue, Variable, Workflow, proto::WfRunVariableAccessLevel,
    worker::Worker,
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let parent = Workflow::define("rust-hierarchical-workflow", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("input-name")
                .default_value("Ada".to_string().to_lh().unwrap())
                .access(WfRunVariableAccessLevel::PublicVar),
        );
        thread.wait_for_event(EventOptions::new("rust-hierarchy-finished").timeout(60.into()));
        thread.return_value(name.expression());
        Ok(())
    })?;
    let child = Workflow::define("rust-hierarchical-child", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("input-name").access(WfRunVariableAccessLevel::InheritedVar),
        );
        let output = thread.execute("rust-hierarchy-greet", [name.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })?
    .parent("rust-hierarchical-workflow", 0);
    let mut demo = Demo::new(parent)
        .event::<bool>("rust-hierarchy-finished", false)
        .worker::<String, String>(
            Worker::typed("rust-hierarchy-greet", |name: String, _| async move {
                Ok(format!("Hello, {name}!"))
            }),
            "name",
        );
    // Register the parent contract first, then the child that inherits it.
    demo.workflows.push(child);
    demo.case(
        Case::new("Ada".to_string())
            .action(Action::Child {
                name: "rust-hierarchical-child",
                expected: "Hello, Ada!".to_string().to_lh()?,
            })
            .action(Action::Event("rust-hierarchy-finished", true.to_lh()?)),
    )
    .run()
    .await
}
