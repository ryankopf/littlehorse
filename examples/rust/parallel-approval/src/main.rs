use example_support::{Action, Case, Demo, Error};
use littlehorse::{
    LittleHorseValue, Variable, Workflow,
    proto::{VariableMutationType, VariableType, WaitForThreadsStrategy},
    schema::UserTaskSchema,
    to_value,
};
use std::collections::HashMap;
#[tokio::main]
async fn main() -> Result<(), Error> {
    let reviewers = to_value(&serde_json::json!(["alice", "bob"]))?;
    let workflow = Workflow::define("rust-parallel-approval", |thread| {
        let reviewers = thread.declare(
            Variable::primitive("reviewers", VariableType::JsonArr).default_value(reviewers),
        );
        let rejections = thread
            .declare(Variable::typed::<i64>("rejections").default_value(0_i64.to_lh().unwrap()));
        let approvals = thread.for_each(
            "one-approval",
            reviewers.expression(),
            HashMap::new(),
            |child| {
                // INPUT is the foreach element supplied by LittleHorse.
                let reviewer = child.declare(Variable::typed::<String>("INPUT"));
                let answer = child.user_task(
                    "rust-parallel-review",
                    Some(reviewer.expression()),
                    None,
                    Some("Approve this item?".into()),
                );
                child.do_if(
                    answer.expression().json_path("$.approved").equals(false),
                    |child| {
                        child.mutate(&rejections, VariableMutationType::Add, 1.into());
                        Ok(())
                    },
                )?;
                Ok(())
            },
        )?;
        thread.wait_for_thread_list(approvals.expression(), WaitForThreadsStrategy::WaitForAll);
        thread.return_value(rejections.expression().equals(0));
        Ok(())
    })?;
    let mut demo = Demo::new(workflow);
    demo.metadata.user_tasks.push(
        UserTaskSchema::new("rust-parallel-review")
            .field(UserTaskSchema::typed_field::<bool>("approved", true)?)
            .compile()?,
    );
    demo.case(Case::new(true).action(Action::Approve {
        count: 2,
        approved: true,
    }))
    .case(Case::new(false).action(Action::Approve {
        count: 2,
        approved: false,
    }))
    .run()
    .await
}
