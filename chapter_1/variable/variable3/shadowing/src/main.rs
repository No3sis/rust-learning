fn main() {
    // First declaration of x
    let x = 10;

    // Shadowing: Create a new x using the previous value of x
    // 10 + 10 = 20
    let x = x + 10;

    // Creating a new inner scope
    {
        // Shadow the outer x inside this scope
        // 20 * 5 = 100
        let x = x * 5;

        // Prints the inner x (100)
        println!("This is the value of inner scope x: {x}");
    }

    // The inner scope has ended.
    // The inner x is no longer accessible.
    // The outer x still holds its value (20).
    println!("This is the value of outer scope x: {x}");
}
