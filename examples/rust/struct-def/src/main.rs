use example_support::{Case, Demo, Error};
use littlehorse::{LittleHorseValue, Variable, Workflow, worker::Worker};
#[derive(LittleHorseValue)]
#[lh(name = "rust-ticket-address")]
struct Address {
    city: String,
}
#[derive(LittleHorseValue)]
#[lh(name = "rust-ticket-person")]
struct Person {
    name: String,
    address: Address,
}
#[derive(LittleHorseValue)]
#[lh(name = "rust-parking-ticket")]
struct ParkingTicket {
    make: String,
    model: String,
    #[lh(rename = "licensePlate")]
    license_plate: String,
}
#[tokio::main]
async fn main() -> Result<(), Error> {
    let ticket = ParkingTicket {
        make: "Toyota".into(),
        model: "Camry".into(),
        license_plate: "ABC-123".into(),
    }
    .to_lh()?;
    let workflow = Workflow::define("rust-struct-def", |thread| {
        let ticket =
            thread.declare(Variable::typed::<ParkingTicket>("ticket").default_value(ticket));
        let owner = thread.execute("rust-ticket-owner", [ticket.expression()]);
        let result = thread.execute("rust-mail-ticket", [owner.expression()]);
        thread.return_value(result.expression());
        Ok(())
    })?;
    Demo::new(workflow)
        .worker::<ParkingTicket, Person>(
            Worker::typed("rust-ticket-owner", |ticket: ParkingTicket, _| async move {
                println!("Looking up {}", ticket.license_plate);
                Ok(Person {
                    name: "Obi-Wan Kenobi".into(),
                    address: Address {
                        city: "Anchorhead".into(),
                    },
                })
            }),
            "ticket",
        )
        .worker::<Person, String>(
            Worker::typed("rust-mail-ticket", |person: Person, _| async move {
                // Simulated mail operation using synthetic example data.
                Ok(format!(
                    "Ticket sent to {} in {}",
                    person.name, person.address.city
                ))
            }),
            "person",
        )
        .case(Case::new(
            "Ticket sent to Obi-Wan Kenobi in Anchorhead".to_string(),
        ))
        .run()
        .await
}
