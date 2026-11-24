use example_support::{Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, worker::Worker};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-conditionals", |thread| {
        let donuts = thread.declare(
            Variable::typed::<i64>("number-of-donuts").default_value(3_i64.to_lh().unwrap()),
        );
        let message = thread.declare_str("recommendation");
        thread.if_else(
            donuts.expression().less_than(10),
            |thread| {
                thread.assign(&message, "Have another donut!".into());
                Ok(())
            },
            |thread| {
                thread.assign(&message, "Have a salad!".into());
                Ok(())
            },
        )?;
        let output = thread.execute("rust-conditionals-recommend", [message.expression()]);
        thread.return_value(output.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
            Worker::typed(
                "rust-conditionals-recommend",
                |message: String, _| async move {
                    println!("{message}");
                    Ok(message)
                },
            ),
            "message",
        )
        .case(Case::new("Have another donut!".to_string()))
        .case(Case::new("Have a salad!".to_string()).input("number-of-donuts", 12_i64))
        .run()
        .await
}
