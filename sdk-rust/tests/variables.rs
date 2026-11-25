use littlehorse::{Workflow, WorkflowError, proto::*};
use std::collections::HashMap;

fn variable_defs(workflow: &Workflow, thread: &str) -> Vec<ThreadVarDef> {
    workflow.compile().unwrap().thread_specs[thread]
        .variable_defs
        .clone()
}

#[test]
fn options_set_after_declaring_apply_to_the_compiled_spec() {
    let workflow = Workflow::define("late-options", |thread| {
        let name = thread.declare_str("name").with_default("world");
        thread.execute("greet", [name.expression()]);
        name.searchable(); // Go style: configure after declaring.
        let count = thread.declare_int("count").with_default(3);
        count.required();
        Ok(())
    })
    .unwrap();
    let defs = variable_defs(&workflow, "entrypoint");
    assert_eq!(defs.len(), 2);
    let name = &defs[0];
    assert!(name.searchable);
    assert_eq!(
        name.var_def.as_ref().unwrap().default_value,
        Some(VariableValue {
            value: Some(variable_value::Value::Str("world".into())),
        })
    );
    let count = &defs[1];
    assert!(count.required);
    assert_eq!(
        count.var_def.as_ref().unwrap().default_value,
        Some(VariableValue {
            value: Some(variable_value::Value::Int(3)),
        })
    );
}

#[test]
fn unconvertible_default_is_reported_by_define() {
    let error = Workflow::define("bad-default", |thread| {
        thread.declare_double("ratio").with_default(f64::NAN);
        Ok(())
    })
    .err()
    .unwrap();
    assert!(matches!(error, WorkflowError::InvalidDefault(name, _) if name == "ratio"));
}

#[test]
fn parent_variable_used_in_child_thread_is_declared_only_in_parent() {
    let workflow = Workflow::define("parent-child", |thread| {
        let result = thread.declare_str("result");
        let child = thread.spawn("child", HashMap::new(), |child| {
            child.assign(&result, "done".into());
            Ok(())
        })?;
        result.searchable();
        thread.wait_for_threads(&[child], WaitForThreadsStrategy::WaitForAll);
        Ok(())
    })
    .unwrap();
    let parent = variable_defs(&workflow, "entrypoint");
    let result = parent
        .iter()
        .find(|def| def.var_def.as_ref().unwrap().name == "result")
        .unwrap();
    assert!(result.searchable);
    assert!(
        variable_defs(&workflow, "child")
            .iter()
            .all(|def| def.var_def.as_ref().unwrap().name != "result")
    );
}

#[test]
fn duplicate_declarations_are_rejected() {
    let error = Workflow::define("duplicate", |thread| {
        thread.declare_str("name");
        thread.declare_int("name");
        Ok(())
    })
    .err()
    .unwrap();
    assert!(matches!(error, WorkflowError::InvalidName(name) if name == "name"));
}
