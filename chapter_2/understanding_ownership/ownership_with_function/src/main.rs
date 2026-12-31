fn taking_ownership(some_string: String) {
    println!("{some_string}");
}

fn making_copy(some_interger: i32) {
    println!("{some_interger}");
}

fn main() {
    let s = String::from("hi, Dumb f***");
    taking_ownership(s);
    let x = 69;
    making_copy(x);
}
