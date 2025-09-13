fn main() {
    let mut city = String::from("The plan is ");
    visit_philadelphia(&mut city);
    city.push_str(" and ");
    visit_new_york(&mut city);
    city.push_str(" and ");
    visit_boston(&mut city);
    show_itinerary(&mut city);
}

fn visit_philadelphia (new_city: &mut String) {
    new_city.push_str("Philadephia");
}

fn visit_new_york(new_city: &mut String) {
    new_city.push_str("New York");
}

fn visit_boston(new_city: &mut String) {
    new_city.push_str("Boston.");
}

fn show_itinerary(new_city: &mut String) {
    println!("{new_city}")
}