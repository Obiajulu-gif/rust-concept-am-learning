use std::io;

fn make_money(symbol: &mut String)  {
    symbol.push_str("$$$")
}

fn trim_and_capitalize(charater: &str) -> String {
    charater.to_string().trim().to_uppercase()
}

fn elements(charater: &str) {
    let arr: Vec<&str> = charater.split("!").collect();
    println!("{:?}",arr)
}

fn get_identity() {
    let mut first_name = String::new();
    let mut last_name = String::new();

    io::stdin().read_line(&mut first_name);
    io::stdin().read_line(&mut last_name);
}
fn main() {
    let mut emmanuel = String::from("Emmanuel");
    make_money(&mut emmanuel);
    println!("{}",emmanuel);
    let emmanuel1 = trim_and_capitalize("    emmanuel   ");
    println!("{}",emmanuel1);
    elements("Gold!Silver!Platinum");

    get_identity();
}
