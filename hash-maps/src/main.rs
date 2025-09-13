use std::collections::HashMap;

fn main() {
    let mut sauces_to_meals = HashMap::<&str, Vec<&str>>::new();

    let Ketchup_data = Vec::<&str>::from(["French Fries", "Burgers", "Hot Dogs"]);
    let Mayonnaise_data = Vec::<&str>::from(["Sandwiches", "Burgers", "Coleslaw"]);
    let Mustard_data: Vec<&str> = Vec::from(["Hot dog", "Burgers", "Pretzels"]);

    sauces_to_meals.insert("Ketchup", Ketchup_data);
    sauces_to_meals.insert("Mayonnaise", Mayonnaise_data);
    sauces_to_meals.insert("Mustard", Mustard_data);

    println!("{:?}", sauces_to_meals);

    let remove_mayonnaise = sauces_to_meals.remove("Mayonnaise").unwrap();
    println!("{:?}", remove_mayonnaise);

    sauces_to_meals
        .entry("Soy Sauce")
        .or_insert(vec!["Sushi", "Dumplings"]);
    println!("{:#?}", sauces_to_meals);
}
