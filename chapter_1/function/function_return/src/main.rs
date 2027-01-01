fn multiply(x: i32, y: i32) -> i32 // -> i32 means the return value will be an integer
{
    x * y // no semicolon means it's a expression and not a statemant.
}
fn main() {
    let number = multiply(5, 4); // created a variable that call the function and store the value.
    println!("The answer is: {number}");
}
// This is the example of Implicit return ->
// Implicit return: The final expression is returned automatically.
