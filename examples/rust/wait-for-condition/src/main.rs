use example_support::{Action, Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, proto::VariableMutationType};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-wait-for-condition", |thread| {
        let counter =
            thread.declare(Variable::typed::<i64>("counter").default_value(2_i64.to_lh().unwrap()));
        thread.interrupt("rust-subtract", "subtract-handler", |handler| {
            handler.mutate(&counter, VariableMutationType::Subtract, 1.into());
            Ok(())
        })?;
        thread.wait_for_condition(counter.expression().equals(0));
        thread.return_value(counter.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .event::<bool>("rust-subtract", false)
        .case(
            Case::new(0_i64)
                .action(Action::Event("rust-subtract", true.to_lh()?))
                .action(Action::Event("rust-subtract", true.to_lh()?)),
        )
        .run()
        .await
}
