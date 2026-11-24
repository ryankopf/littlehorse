use example_support::{Action, Case, Demo, Error};
use littlehorse::{
    EventOptions, LittleHorseValue, Variable, Workflow, proto::VariableMutationType, worker::Worker,
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-interrupt-handler", |thread| {
        let count = thread.declare(
            Variable::typed::<i64>("interrupt-count").default_value(0_i64.to_lh().unwrap()),
        );
        thread.interrupt("rust-interrupt", "on-interrupt", |handler| {
            handler.execute("rust-interrupt-notify", ["Interrupted!".into()]);
            handler.mutate(&count, VariableMutationType::Add, 1.into());
            Ok(())
        })?;
        thread.wait_for_condition(count.expression().greater_than(0));
        thread.wait_for_event(EventOptions::new("rust-interrupt-finish").timeout(60.into()));
        thread.return_value(count.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .event::<String>("rust-interrupt", false)
        .event::<bool>("rust-interrupt-finish", false)
        .worker::<String, String>(
            Worker::typed("rust-interrupt-notify", |message: String, _| async move {
                println!("{message}");
                Ok(message)
            }),
            "message",
        )
        .case(
            Case::new(1_i64)
                .action(Action::Event(
                    "rust-interrupt",
                    "hello".to_string().to_lh()?,
                ))
                .action(Action::Event("rust-interrupt-finish", true.to_lh()?)),
        )
        .run()
        .await
}
