use example_support::{Action, Case, Demo, Error};
use littlehorse::{EventOptions, LittleHorseValue, Workflow, worker::Worker};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-external-event", |thread| {
        let name =
            thread.wait_for_event(EventOptions::new("rust-name-received").timeout(60.into()));
        let result = thread.execute("rust-event-greet", [name.expression()]);
        thread.return_value(result.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .event::<String>("rust-name-received", false)
        .worker::<String, String>(
            Worker::typed("rust-event-greet", |name: String, _| async move {
                Ok(format!("Hello, {name}!"))
            }),
            "name",
        )
        .case(Case::new("Hello, Ada!".to_string()).action(Action::Event(
            "rust-name-received",
            "Ada".to_string().to_lh()?,
        )))
        .run()
        .await
}
