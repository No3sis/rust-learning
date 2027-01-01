fn main() {
    let result = calculate(5);
    println!("{result}");
}

fn calculate(number: i32) -> i32 {
    if number > 0 {
        return number * 10;
    }

    100 // why doesn't it return 100 because of explicit return.
}
// Explicit return: The return keyword immediately exits the function and sends back the specified value.
