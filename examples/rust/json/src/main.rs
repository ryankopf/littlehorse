use example_support::{Case, Demo, Error};
use littlehorse::{Variable, Workflow, proto::VariableType, to_value, worker::Worker};
#[tokio::main]
async fn main() -> Result<(), Error> {
    let person =
        to_value(&serde_json::json!({"name":"Ada","car":{"brand":"Toyota","model":"Camry"}}))?;
    let workflow = Workflow::define("rust-json", |thread| {
        let person = thread
            .declare(Variable::primitive("person", VariableType::JsonObj).default_value(person));
        thread.execute("rust-json-greet", [person.expression().json_path("$.name")]);
        let car = thread.execute(
            "rust-json-car",
            [littlehorse::Expression::format(
                "You drive a {0} {1}.".into(),
                [
                    person.expression().json_path("$.car.brand"),
                    person.expression().json_path("$.car.model"),
                ],
            )],
        );
        thread.return_value(car.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<String, String>(
            Worker::typed("rust-json-greet", |name: String, _| async move {
                println!("Hello, {name}!");
                Ok(name)
            }),
            "name",
        )
        .worker::<String, String>(
            Worker::typed("rust-json-car", |description: String, _| async move {
                println!("{description}");
                Ok(description)
            }),
            "description",
        )
        .case(Case::new("You drive a Toyota Camry.".to_string()))
        .run()
        .await
}
