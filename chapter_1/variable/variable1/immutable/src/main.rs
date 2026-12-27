fn main() {
    // variable are immutable by deafult. Means you can't change the value by default
    let example_1 = 10; // we can write a variable like this way
    println!("The first number is: {example_1}");

    let example_2: i32 = 20; // or this way and we can also make them mutable.
    println!("The second number is: {example_2}");

    let total = example_1 * example_2;
    println!("Magic: {total}"); // print the total
}
