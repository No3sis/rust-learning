fn main() {
    let x = 5;
    let y = x; // yep integers implement something called the Copy trait. but string can't
    println!("{x}");
    println!("{y}");

    let s1 = String::from("HI"); // in string it will move the value not copy it bcause it on heap
    let s2 = s1; // then you might be thinking why does intergers can copy and not string read the book you dumbo
    // let s2 = s1.clone();                   this line can make a manual copy of s1 and store it to s2
    println!("{s2}"); // Cloning can be expensive because Rust has to allocate memory and copy the data.
}
// note accepet for string ever other data_type can have automatic copy implement in them
// Yes! Arrays and tuples can implement the Copy trait, but there's one condition:
// All elements inside the array and tuples must implement Copy.
// if you don't understand read the book you dumb f***.
