fn main() {
    let color = color_to_number("red");
    println!("{color}");
    let fact = factorial(4);
    println!("{fact}");
    let fact = factorial_without_recursion(4);
    println!("{fact}")
}

fn color_to_number(color: &str) -> i32 {
    // if color == "red" {
    //     1
    // } else if color == "green" {
    //     2
    // } else if color == "blue" {
    //     3
    // } else {
    //     0
    // }
    match color {
        "red" => 1,
        "green" => 2,
        "blue" => 3,
        _ => 0
    }
}


fn factorial(num: i32) -> i32 {
    if num == 0 || num == 1 {
        1
    } else {
        num * factorial(num - 1)
    }
}
fn factorial_without_recursion(num: i32) -> i32 {
    let mut result = 1;

    for x in 1..=num{
        result *= x;
    }

    result

}