fn main() {
    let number_i32: i32 = 1_337;
    let number_i16: i16 = number_i32 as i16;

    let floating_pt: f64 = 123.9423322;
    println!("{floating_pt:.3}");

    let with_milk: bool = true;
    let with_sugar: bool = false;

    let is_my_type_of_coffee: bool = with_milk && with_sugar;
    let is_acceptable_coffee: bool = with_milk || with_sugar;

    let array_num: [i8; 4] = [12, 13, 14, 15];

    let tuple_mix = (12, 34.63, true, array_num);
    println!("{tuple_mix:?}")


}
