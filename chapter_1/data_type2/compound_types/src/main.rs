//Compound types can group multiple values into one type. Rust has two primitive compound types: tuples and arrays.
// tuples example
fn main() {
    let tup: (i32, f32, u8) = (500, 7.8, 9);
    let (a, b, c) = tup;
    println!("This is one example of tuples: {a}, {b}, {c}");

    let tup2 = (600, 8.5, 10);
    let (x, y, z) = tup2;
    println!("We can also write the tuples like this: {x}, {y}, {z}");

    // We can also access a tuple element directly by using a period (.) followed by the index of the value we want to access. For example:
    let ex: (i32, f64, u8) = (700, 9.4, 11);

    let seven_hundred = ex.0;
    println!("This is the value of ex.0: {seven_hundred}");
    let nine_point_four = ex.1;
    println!("This is the value of ex.1: {nine_point_four}");
    let eleven = ex.2;
    println!("This is the value of ex.2: {eleven}");

    // array type
    // we can write the arry inside the square base and to acces it we need to put the first index which is always 0
    // Unlike a tuple, every element of an array must have the same type.
    let ay = [1, 2, 3, 4, 5];
    let first = ay[0];
    println!("the first value is: {first}");
}
