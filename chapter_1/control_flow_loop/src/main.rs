fn main() {
    // this is the example of nested loop
    let mut count = 0;
    'counting_up: loop {
        // The single quote (') tells Rust that counting_up is a loop label, not an ordinary variable or identifier.
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 0 {
                break;
            }
            if count == 10 {
                break 'counting_up;
            }
            remaining -= 1; // remaining will be going - 1 for every loop until it hit 0.
        }

        count += 1; // count will be going + 1 for every loop until it hit 10
    }
    println!("End count = {count}");

    // loop using while loop
    let mut count_down = 3;
    while count_down != 0 {
        println!("{count_down}");
        count_down -= 1;
    }
    println!("lift off");

    // loop using for loop
    let array = [10, 20, 30, 40, 50];
    for element in array {
        println!("The value is: {element}");
    }

    // count down using for because most people use for loop for safety
    // 1..4 creates a range from 1 up to (but excluding) 4.
    // .rev() reverses the range, so it goes from 3 to 1.
    for numbers in (1..4).rev() {
        println!("{numbers}");
    }
    println!("LIFT OFF!");
}
