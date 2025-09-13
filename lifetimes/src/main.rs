// fn double_the_length<T>(number: &Vec<T>)-> usize {
//     number.len() * 2
// }

// fn last_two<T>(slice: &[T]) -> &[T] {
//     let length = slice.len();
//     &slice[length - 2..]

// }

fn first_five<'a>(text: &'a str, announcement: &str) -> &'a str {
    println!("{announcement}");
    &text[..5]
}
fn main() {
    println!("{:?}", first_five("refrigerator", "Hello"))
}
