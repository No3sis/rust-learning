// A reference allows you to access a value without taking ownership of it.
// The & symbol creates a reference.
fn print_name(_name: &String) {
    println!("This is the funcrion value: {_name}");
}
fn main() {
    let name = String::from("ForSaken");
    print_name(&name);
    println!("This is the orginal value: {name}");
}
