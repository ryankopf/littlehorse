use example_support::{Action, Case, Demo, Error};
use littlehorse::{Workflow, schema::UserTaskSchema};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-user-tasks", |thread| {
        let answer = thread.user_task(
            "rust-review-request",
            Some("alice".into()),
            None,
            Some("Approve this request?".into()),
        );
        let approved = thread.declare_bool("approved");
        thread.assign(&approved, answer.expression().json_path("$.approved"));
        thread.return_value(approved.expression());
        Ok(())
    })?;
    let mut demo = Demo::new(workflow);
    demo.metadata.user_tasks.push(
        UserTaskSchema::new("rust-review-request")
            .field(UserTaskSchema::typed_field::<bool>("approved", true)?)
            .compile()?,
    );
    demo.case(Case::new(true).action(Action::Approve {
        count: 1,
        approved: true,
    }))
    .case(Case::new(false).action(Action::Approve {
        count: 1,
        approved: false,
    }))
    .run()
    .await
}
