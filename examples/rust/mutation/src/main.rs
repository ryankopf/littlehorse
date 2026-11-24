use example_support::{Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, worker::Worker};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-mutation", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("name").default_value("Peter".to_string().to_lh().unwrap()),
        );
        let bitten = thread.execute("rust-spider-bite", [name.expression()]);
        thread.assign(&name, bitten.expression());
        let news = thread.execute("rust-daily-bugle", [name.expression()]);
        thread.return_value(news.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
            Worker::typed("rust-spider-bite", |name: String, _| async move {
                Ok(if matches!(name.as_str(), "Peter" | "Miles" | "Gwen") {
                    format!("{name} transforms into Spider-Man!")
                } else {
                    format!("{name} remains the same.")
                })
            }),
            "name",
        )
        .worker::<String, String>(
            Worker::typed("rust-daily-bugle", |news: String, _| async move {
                println!("{news}");
                Ok(news)
            }),
            "news",
        )
        .case(Case::new("Peter transforms into Spider-Man!".to_string()))
        .case(Case::new("Ada remains the same.".to_string()).input("name", "Ada".to_string()))
        .run()
        .await
}
