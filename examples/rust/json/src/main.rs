//! Extracts JSON paths from a JSON object variable and passes them to two tasks.
use littlehorse::{
    ClientConfig, Expression, Variable, Workflow, proto::VariableType, to_value, worker::Worker,
};
use std::path::PathBuf;
use tokio::{sync::watch, task::JoinSet};

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, Error> {
    let person =
        to_value(&serde_json::json!({"name":"Ada","car":{"brand":"Toyota","model":"Camry"}}))?;
    Ok(Workflow::define("rust-json", |thread| {
        let person = thread
            .declare(Variable::primitive("person", VariableType::JsonObj).default_value(person));
        thread.execute("rust-json-greet", [person.expression().json_path("$.name")]);
        let car = thread.execute(
            "rust-json-car",
            [Expression::format(
                "You drive a {0} {1}.".into(),
                [
                    person.expression().json_path("$.car.brand"),
                    person.expression().json_path("$.car.model"),
                ],
            )],
        );
        thread.return_value(car.expression());
        Ok(())
    })?)
}

fn greet_worker() -> Worker {
    Worker::typed("rust-json-greet", |name: String, _| async move {
        println!("Hello, {name}!");
        Ok(name)
    })
}

fn car_worker() -> Worker {
    Worker::typed("rust-json-car", |description: String, _| async move {
        println!("{description}");
        Ok(description)
    })
}

fn config() -> Result<ClientConfig, Error> {
    let path = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(|home| PathBuf::from(home).join(".config/littlehorse.config"));
    match path.filter(|path| path.is_file()) {
        Some(path) => ClientConfig::from_file(path),
        None => ClientConfig::from_env(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let config = config()?;
    let mut client = config.clone().connect().await?;

    let greet = greet_worker();
    let car = car_worker();
    greet
        .register_typed::<String, String>(&mut client, "name")
        .await?;
    car.register_typed::<String, String>(&mut client, "description")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-json. Press Ctrl-C to stop the workers.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    let mut running = JoinSet::new();
    for worker in [greet, car] {
        let (config, stop) = (config.clone(), stop.clone());
        running.spawn(async move { worker.run_cluster(config, stop).await });
    }
    while let Some(result) = running.join_next().await {
        result??;
    }
    Ok(())
}
