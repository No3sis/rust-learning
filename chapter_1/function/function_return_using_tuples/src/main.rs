fn tup(a: i32, b: i32) -> (i32, i32) {
    // if the value is tuples then return value should aslo be same like this
    (a + b, a - b)
}

fn main() {
    let result = tup(10, 5);
    println!("The sum is: {}", result.0);
    println!("The difference is: {}", result.1);
}
