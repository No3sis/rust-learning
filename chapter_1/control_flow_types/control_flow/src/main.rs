fn main() {
    // This is a simple if and else statment.
    let number = 10;
    if number == 3 {
        println!("The number is correct");
    } else {
        println!("The number is not correct");
    }
    // This is another example of if and else if
    let divide = 6;
    if divide % 4 == 0 {
        println!("The number is divided by 4");
    } else if divide % 3 == 0 {
        println!("The number is divided by 3");
    } else {
        println!("The number can't be divided by any number that is in the database");
    }
    // Now using a let
    let condition = true;
    let number1 = if condition { 9 } else { 10 }; // if condition true = first value, false = second value.
    println!("The value of number is: {number1}");
}
