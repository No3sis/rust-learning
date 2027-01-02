fn main() {
    let mut name = String::from("Rust");

    let ref1 = &name;
    let ref2 = &name;

    println!("{ref1}");
    println!("{ref2}");

    let ref3 = &mut name;

    ref3.push_str(" Programming");

    println!("{ref3}");
}
// Rust has two fundamental borrowing rules:
// 1. You can have any number of immutable references at the same time.
// 2. You can have only one mutable reference at a time.
