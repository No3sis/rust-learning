fn main() {
    let mut x = 2; // after we put mut the number can be change unlike immutable
    println!("The value of x is: {x}");

    x = 4;
    println!("Here the x is: {x}");

    // we also have constant they are alway immutable yep we can't chamge them
    // Rust’s naming convention for constants is to use all uppercase with underscores between words
    // example
    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("This is the example of const: {THREE_HOURS_IN_SECONDS}");
}
