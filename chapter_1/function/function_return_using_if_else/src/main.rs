fn checknumber(number: i32) -> i32 {
    if number > 0 { number * 2 } else { number + 10 } // No return keyword ??, That's because if/else can be an expression in Rust.
}
fn main() {
    let result = checknumber(-5);
    println!("The number is: {result}");
}
// The entire if/else expression evaluates to a value:
// If the condition is true → 100
// If the condition is false → 0
