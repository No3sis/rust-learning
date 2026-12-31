fn main() {
    // s is not valid here, since it's not been declared
    let mut s = String::from("Hello"); // s is valid from this point forword, String type. This type manages data allocated on the heap
    // and as such is able to store an amount of text that is unknown to us at compile time.
    s.push_str(", World"); // push_str() appends a literal to a String
    println!("{s}");
} // s is out of scope
