// In Rust references are immutable by default.
fn change_name(name: &mut String) {
    name.push_str(" Programming"); // This modify the orignal value.
}
fn main() {
    let mut name = String::from("Rust");
    change_name(&mut name);
    println!("{name}");
}
