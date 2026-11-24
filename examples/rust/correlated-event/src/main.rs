use example_support::{Action, Case, Demo, Error};
use littlehorse::{EventOptions, LittleHorseValue, Variable, Workflow};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-correlated-event", |thread| {
        let key = thread.declare(
            Variable::typed::<String>("order-id")
                .default_value("order-123".to_string().to_lh().unwrap()),
        );
        let paid = thread.wait_for_event(
            EventOptions::new("rust-order-paid")
                .correlation(key.expression(), false)
                .timeout(60.into()),
        );
        thread.return_value(paid.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .event::<bool>("rust-order-paid", true)
        .case(Case::new(true).action(Action::Correlate(
            "rust-order-paid",
            "order-123",
            true.to_lh()?,
        )))
        .run()
        .await
}
