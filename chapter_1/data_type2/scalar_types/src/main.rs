// scalar type hold single value it has 4 types
fn main() {
    // first is integar type means normal number even intergar type have 4 type init, yeah i know they have alot of type lol.
    // Signed: allows negative numbers or positive number including zero.
    let x: i8 = -2; // formula −(2 to the power n − 1) to 2 to the power n − 1 − 1.
    println!("The value of x: {x}");
    // Unsigned: allows only positive number
    let y: u8 = 2; // formula 0 to 2 to the power 8 − 1.
    println!("The value of y: {y}");
    // tip if you don't what value you want to put you can use isize or usize.

    // the second is floting point
    let f: f32 = 3.0; // f32
    let g = 2.0; // default f64
    println!("The value of f: {f} and the value of g: {g}");

    // These are Numeric Operations
    // addition
    let sum = 5 + 10;

    // subtraction
    let difference = 95.5 - 4.3;

    // multiplication
    let multiply = 4 * 30;

    // division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // Results in -1

    // remainder
    let remainder = 43 % 5;
    println!("the sum: {sum}");
    println!("the difference: {difference}");
    println!("the multiply: {multiply}");
    println!("the quotien: {quotient}");
    println!("the truncated: {truncated}");
    println!("the remainder: {remainder}");

    // this is the third booleans
    // true or false
    let age = 15;

    if age >= 18 {
        println!("You are an adult!");
    } else {
        println!("You are not an adult!");
    }
    // last the fourth char
    let c = 'z';
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    println!("The c: {c}, z: {z}, heart eye cat: {heart_eyed_cat}");
}
