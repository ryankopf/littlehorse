use example_support::{Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, worker::Worker};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-casting", |thread| {
        let text = thread.declare(
            Variable::typed::<String>("string-number")
                .default_value("3.14".to_string().to_lh().unwrap()),
        );
        let discounted = thread.execute(
            "rust-casting-discount",
            [text.expression().cast(f64::type_definition())],
        );
        let doubled = thread.execute(
            "rust-casting-double",
            [discounted.expression().cast(i64::type_definition())],
        );
        thread.return_value(doubled.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<f64, f64>(
            Worker::typed("rust-casting-discount", |value: f64, _| async move {
                Ok(value * 0.9)
            }),
            "value",
        )
        .worker::<i64, i64>(
            Worker::typed("rust-casting-double", |value: i64, _| async move {
                Ok(value * 2)
            }),
            "value",
        )
        .case(Case::new(4_i64))
        .run()
        .await
}
