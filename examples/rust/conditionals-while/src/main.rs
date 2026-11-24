use example_support::{Case, Demo, Error};
use littlehorse::{
    LittleHorseValue, Variable, Workflow, proto::VariableMutationType, worker::Worker,
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-conditionals-while", |thread| {
        let donuts = thread.declare(
            Variable::typed::<i64>("number-of-donuts").default_value(3_i64.to_lh().unwrap()),
        );
        thread.while_loop(donuts.expression().greater_than(0), |thread| {
            thread.mutate(&donuts, VariableMutationType::Subtract, 1.into());
            thread.execute("rust-eating-donut", [donuts.expression()]);
            Ok(())
        })?;
        thread.return_value(donuts.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<i64, i64>(
            Worker::typed("rust-eating-donut", |remaining: i64, _| async move {
                println!("Donuts left: {remaining}");
                Ok(remaining)
            }),
            "remaining",
        )
        .case(Case::new(0_i64))
        .case(Case::new(0_i64).input("number-of-donuts", 0_i64))
        .run()
        .await
}
