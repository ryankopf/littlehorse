use example_support::{Action, Case, Demo, Error};
use littlehorse::{
    EventOptions, Expression, LittleHorseValue, Workflow,
    proto::{PutWorkflowEventDefRequest, ReturnType},
};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-event-registration", |thread| {
        let name = thread.wait_for_event(EventOptions::new("rust-summary-name").timeout(60.into()));
        let age = thread.wait_for_event(EventOptions::new("rust-summary-age").timeout(60.into()));
        let summary = Expression::format(
            "Summary: {0}, age {1}".into(),
            [name.expression(), age.expression()],
        );
        thread.throw_event("rust-summary-ready", summary.clone());
        thread.return_value(summary);
        Ok(())
    })?;
    let mut demo = Demo::new(workflow)
        .event::<String>("rust-summary-name", false)
        .event::<i64>("rust-summary-age", false);
    demo.metadata
        .workflow_events
        .push(PutWorkflowEventDefRequest {
            name: "rust-summary-ready".into(),
            content_type: Some(ReturnType {
                return_type: Some(String::type_definition()),
            }),
        });
    demo.case(
        Case::new("Summary: Ada, age 37".to_string())
            .action(Action::Event(
                "rust-summary-name",
                "Ada".to_string().to_lh()?,
            ))
            .action(Action::Event("rust-summary-age", 37_i64.to_lh()?)),
    )
    .run()
    .await
}
