//! Assigns a task result back to a workflow variable and passes it to another task.
use littlehorse::{ClientConfig, LittleHorseValue, Variable, Workflow, worker::Worker};
use std::path::PathBuf;
use tokio::{sync::watch, task::JoinSet};

type Error = Box<dyn std::error::Error + Send + Sync>;

fn workflow() -> Result<Workflow, littlehorse::WorkflowError> {
    Workflow::define("rust-mutation", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("name").default_value("Peter".to_string().to_lh().unwrap()),
        );
        let bitten = thread.execute("rust-spider-bite", [name.expression()]);
        thread.assign(&name, bitten.expression());
        let news = thread.execute("rust-daily-bugle", [name.expression()]);
        thread.return_value(news.expression());
        Ok(())
    })
}

fn spider_bite_worker() -> Worker {
    Worker::typed("rust-spider-bite", |name: String, _| async move {
        Ok(if matches!(name.as_str(), "Peter" | "Miles" | "Gwen") {
            format!("{name} transforms into Spider-Man!")
        } else {
            format!("{name} remains the same.")
        })
    })
}

fn daily_bugle_worker() -> Worker {
    Worker::typed("rust-daily-bugle", |news: String, _| async move {
        println!("{news}");
        Ok(news)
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

    let spider_bite = spider_bite_worker();
    let daily_bugle = daily_bugle_worker();
    spider_bite
        .register_typed::<String, String>(&mut client, "name")
        .await?;
    daily_bugle
        .register_typed::<String, String>(&mut client, "news")
        .await?;
    workflow()?.register(&mut client).await?;
    println!("Registered rust-mutation. Press Ctrl-C to stop the workers.");

    // Ctrl-C stops polling and drains accepted work.
    let (shutdown, stop) = watch::channel(false);
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        shutdown.send_replace(true);
    });
    let mut running = JoinSet::new();
    for worker in [spider_bite, daily_bugle] {
        let (config, stop) = (config.clone(), stop.clone());
        running.spawn(async move { worker.run_cluster(config, stop).await });
    }
    while let Some(result) = running.join_next().await {
        result??;
    }
    Ok(())
}
