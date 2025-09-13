#[derive(Debug)]
struct Flight {
    origin: String,
    destination: String,
    price: f64,
    passengers: u32,
}

impl Flight {
    fn new(origin: String, destination: String, price: f64, passengers: u32) -> Self {
        Self {
            origin,
            destination,
            price,
            passengers,
        }
    }
}

impl Flight {
    fn change_destination(&mut self, new_destination: String) -> &mut Self {
        self.destination = new_destination;
        self
    }

    fn increase_price(&mut self) -> &mut Self {
        self.price *= 1.20;
        self
    }

    fn itinerary(&self) {
        println!("{} -> {}", self.origin, self.destination)
    }
}
fn main() {
    let mut new_flight = Flight::new(
        String::from("Anambra"),
        String::from("Silcon Valley"),
        20_000_000.00,
        12,
    );
    new_flight
        .change_destination(String::from("Finland"))
        .increase_price()
        .itinerary();

    let new_flight_2 = Flight {
        origin: String::from("Enugu"),
        destination: String::from("London"),
        ..new_flight
    };

    println!("{:?}", new_flight_2)
}
