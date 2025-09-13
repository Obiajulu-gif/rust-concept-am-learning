#![allow(unused_assignments)]
#![allow(unused_variables)]
const TOUCHDOWN_POINTS: i32 = 6;
fn main() {
    let session: &str = "Raining";

    let mut points_scored: i32 = 28;
    points_scored = 29;
    #[allow(unused_variables)]
    let event_time: &str = "06:00";
    let event_time: i32 = 6;

    println!("{TOUCHDOWN_POINTS}");
    println!(
        "this is the {} session call and {} points",
        session, points_scored
    );
    println!(
        "here is the time for {0}event time and {1}point score",
        event_time, points_scored
    );

    let favourite_beverage: &str = "Fanta";
}
