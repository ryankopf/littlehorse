use example_support::{Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, worker::Worker};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let workflow = Workflow::define("rust-basic", |thread| {
        let name = thread.declare(
            Variable::typed::<String>("name").default_value("world".to_string().to_lh().unwrap()),
        );
        let greeting = thread.execute("rust-basic-greet", [name.expression()]);
        thread.return_value(greeting.expression());
        Ok(())
    })?;
    let worker = Worker::typed("rust-basic-greet", |name: String, context| async move {
        let greeting = format!("Hello, {name}!");
        context.log(&greeting);
        println!("{greeting}");
        Ok(greeting)
    });
    Demo::new(workflow)
        .worker::<String, String>(worker, "name")
        .case(Case::new("Hello, world!".to_string()))
        .case(Case::new("Hello, Ada!".to_string()).input("name", "Ada".to_string()))
        .run()
        .await
}
