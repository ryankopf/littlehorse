//! Infrastructure shared by runnable examples, not part of the published SDK.
//! Workflows and task handlers stay in each example's main.rs.
use littlehorse::{
    Client, ClientConfig, LittleHorseValue, Workflow,
    proto::*,
    schema::{Registrations, parameter},
    worker::{Worker, WorkerError},
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    time::Duration,
};
use tokio::{
    sync::watch,
    task::JoinSet,
    time::{Instant, sleep, timeout},
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

pub fn config() -> Result<ClientConfig, Error> {
    let path = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .map(|home| home.join(".config/littlehorse.config"));
    match path.filter(|path| path.is_file()) {
        Some(path) => ClientConfig::from_file(path),
        None => ClientConfig::from_env(),
    }
}

/// User actions supplied automatically only by --smoke.
pub enum Action {
    Event(&'static str, VariableValue),
    Correlate(&'static str, &'static str, VariableValue),
    Approve {
        count: usize,
        approved: bool,
    },
    Child {
        name: &'static str,
        expected: VariableValue,
    },
}

pub struct Case {
    pub inputs: HashMap<String, VariableValue>,
    pub expected: VariableValue,
    pub actions: Vec<Action>,
}
impl Case {
    pub fn new(expected: impl LittleHorseValue) -> Self {
        Self {
            inputs: HashMap::new(),
            expected: expected.to_lh().expect("valid smoke value"),
            actions: vec![],
        }
    }
    pub fn input(mut self, name: &str, value: impl LittleHorseValue) -> Self {
        self.inputs
            .insert(name.into(), value.to_lh().expect("valid smoke input"));
        self
    }
    pub fn action(mut self, action: Action) -> Self {
        self.actions.push(action);
        self
    }
}

pub struct Demo {
    pub metadata: Registrations,
    pub workflows: Vec<Workflow>,
    workers: Vec<Worker>,
    name: String,
    cases: Vec<Case>,
}
impl Demo {
    pub fn new(workflow: Workflow) -> Self {
        Self {
            name: workflow.name().into(),
            workflows: vec![workflow],
            metadata: Registrations::default(),
            workers: vec![],
            cases: vec![],
        }
    }
    /// Register dependencies before the main workflow.
    pub fn dependency(mut self, workflow: Workflow) -> Self {
        self.workflows.insert(0, workflow);
        self
    }
    pub fn case(mut self, case: Case) -> Self {
        self.cases.push(case);
        self
    }
    /// Same schema inference as Worker::register_typed; registration is deferred until run().
    pub fn worker<I: LittleHorseValue, O: LittleHorseValue>(
        mut self,
        worker: Worker,
        input: &str,
    ) -> Self {
        self.metadata.structs.extend(I::registrations());
        self.metadata.structs.extend(O::registrations());
        self.metadata.tasks.push(PutTaskDefRequest {
            name: worker.task_name.clone(),
            input_vars: vec![parameter::<I>(input)],
            return_type: Some(ReturnType {
                return_type: if std::any::type_name::<O>() == "()" {
                    None
                } else {
                    Some(O::type_definition())
                },
            }),
            ..Default::default()
        });
        self.workers.push(worker);
        self
    }
    pub fn event<T: LittleHorseValue>(mut self, name: &str, correlated: bool) -> Self {
        self.metadata
            .external_events
            .push(PutExternalEventDefRequest {
                name: name.into(),
                content_type: Some(ReturnType {
                    return_type: Some(T::type_definition()),
                }),
                correlated_event_config: correlated.then_some(CorrelatedEventConfig {
                    delete_after_first_correlation: true,
                    ..Default::default()
                }),
                ..Default::default()
            });
        self
    }
    pub async fn run(mut self) -> Result<(), Error> {
        let arguments: Vec<_> = std::env::args().skip(1).collect();
        if arguments
            .iter()
            .any(|arg| arg != "--check" && arg != "--smoke")
        {
            return Err("supported options: --check (offline), --smoke (live server)".into());
        }
        for workflow in &self.workflows {
            workflow.compile()?;
        }
        if arguments.iter().any(|arg| arg == "--check") {
            println!("{}: workflow graphs compile", self.name);
            return Ok(());
        }
        let config = config()?;
        let mut client = config.clone().connect().await?;
        let mut seen = HashSet::new();
        self.metadata
            .structs
            .retain(|definition| seen.insert(definition.name.clone()));
        self.metadata.register(&mut client).await?;
        let mut registered = HashMap::new();
        for workflow in self.workflows {
            let spec = workflow.register(&mut client).await?;
            registered.insert(
                workflow.name().to_owned(),
                spec.id.ok_or("missing WfSpec ID")?,
            );
        }
        let (shutdown, receiver) = watch::channel(false);
        let mut tasks = JoinSet::new();
        for worker in self.workers {
            let config = config.clone();
            let receiver = receiver.clone();
            tasks.spawn(async move { worker.run_cluster(config, receiver).await });
        }
        println!(
            "Registered {}. In another terminal: lhctl run {}",
            self.name, self.name
        );
        let result = if arguments.iter().any(|arg| arg == "--smoke") {
            timeout(Duration::from_secs(90), async {
                for case in self.cases {
                    let id = start(&mut client, &registered[&self.name], case.inputs, None).await?;
                    for action in case.actions {
                        perform(&mut client, &id, action, &registered).await?;
                    }
                    expect_output(&mut client, id, case.expected).await?;
                }
                Ok::<_, Error>(())
            })
            .await
            .map_err(Error::from)
            .and_then(|result| result)
        } else {
            println!(
                "Press Ctrl-C to stop. Examples with no task workers need no running client after registration."
            );
            tokio::select! {
                signal = tokio::signal::ctrl_c() => signal.map_err(Error::from),
                worker = tasks.join_next(), if !tasks.is_empty() => worker_result(worker),
            }
        };
        shutdown.send_replace(true);
        let mut drain_result = Ok(());
        while let Some(worker) = tasks.join_next().await {
            if let Err(error) = worker_result(Some(worker)) {
                drain_result = Err(error);
            }
        }
        result?;
        drain_result?;
        println!("{}: done", self.name);
        Ok(())
    }
}
fn worker_result(
    result: Option<Result<Result<(), WorkerError>, tokio::task::JoinError>>,
) -> Result<(), Error> {
    match result {
        Some(Ok(Err(error))) => Err(error.into()),
        Some(Err(error)) => Err(error.into()),
        _ => Ok(()),
    }
}
async fn start(
    client: &mut Client,
    spec: &WfSpecId,
    inputs: HashMap<String, VariableValue>,
    parent: Option<WfRunId>,
) -> Result<WfRunId, Error> {
    let request = RunWfRequest {
        wf_spec_name: spec.name.clone(),
        major_version: Some(spec.major_version),
        revision: Some(spec.revision),
        id: Some(uuid::Uuid::new_v4().to_string()),
        variables: inputs,
        parent_wf_run_id: parent,
    };
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match client.run_wf(request.clone()).await {
            Ok(response) => {
                return response
                    .into_inner()
                    .id
                    .ok_or_else(|| "missing WfRun ID".into());
            }
            Err(error)
                if error.code() == tonic::Code::NotFound
                    && error.message() == "Couldn't find specified WfSpec"
                    && Instant::now() < deadline =>
            {
                sleep(Duration::from_millis(25)).await
            }
            Err(error) => return Err(error.into()),
        }
    }
}
async fn expect_output(
    client: &mut Client,
    id: WfRunId,
    expected: VariableValue,
) -> Result<(), Error> {
    loop {
        let run = client.get_wf_run(id.clone()).await?.into_inner();
        if run.status == LhStatus::Error as i32 {
            return Err(format!("workflow failed: {run:?}").into());
        }
        if run.status == LhStatus::Completed as i32 {
            let actual = run.thread_runs[0].output.clone().unwrap_or_default();
            if actual != expected {
                return Err(format!("expected {expected:?}, got {actual:?}").into());
            }
            println!("PASS {}", littlehorse::ids::wf_run_id_string(&id));
            return Ok(());
        }
        sleep(Duration::from_millis(50)).await;
    }
}
#[allow(deprecated)] // Legacy primitive forms work on v1.3.1 and current source.
async fn perform(
    client: &mut Client,
    id: &WfRunId,
    action: Action,
    registered: &HashMap<String, WfSpecId>,
) -> Result<(), Error> {
    match action {
        Action::Event(name, content) => {
            client
                .put_external_event(PutExternalEventRequest {
                    wf_run_id: Some(id.clone()),
                    external_event_def_id: Some(ExternalEventDefId { name: name.into() }),
                    content: Some(content),
                    ..Default::default()
                })
                .await?;
        }
        Action::Correlate(name, key, content) => {
            client
                .put_correlated_event(PutCorrelatedEventRequest {
                    key: key.into(),
                    external_event_def_id: Some(ExternalEventDefId { name: name.into() }),
                    content: Some(content),
                })
                .await?;
        }
        Action::Approve { count, approved } => {
            let mut completed = HashSet::new();
            while completed.len() < count {
                let tasks = client
                    .list_user_task_runs(ListUserTaskRunRequest {
                        wf_run_id: Some(id.clone()),
                        ..Default::default()
                    })
                    .await?
                    .into_inner();
                for task in tasks.results {
                    let Some(task_id) = task.id else { continue };
                    if !completed.insert(task_id.user_task_guid.clone()) {
                        continue;
                    }
                    client
                        .complete_user_task_run(CompleteUserTaskRunRequest {
                            user_task_run_id: Some(task_id),
                            user_id: task.user_id.unwrap_or_else(|| "alice".into()),
                            results: HashMap::from([("approved".into(), approved.to_lh()?)]),
                            ..Default::default()
                        })
                        .await?;
                }
                if completed.len() < count {
                    sleep(Duration::from_millis(50)).await;
                }
            }
        }
        Action::Child { name, expected } => {
            let child = start(client, &registered[name], HashMap::new(), Some(id.clone())).await?;
            expect_output(client, child, expected).await?;
        }
    }
    Ok(())
}
