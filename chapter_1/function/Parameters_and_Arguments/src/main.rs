fn greet(name: &str, age: i32) {
    //  Parameter: name: &str — the variable declared in the function definition.
    //   Argument: "ForSaken" — the actual value passed when calling the function.
    println!("Hello, {name} you are {age} years old");
}
fn main() {
    greet("ForSaken", 23);
}
