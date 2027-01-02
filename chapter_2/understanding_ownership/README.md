# Day 4 - Rust Ownership

Today I started learning one of the most important concepts in Rust: **Ownership**.

Ownership is one of Rust's biggest features. It allows Rust to manage memory safely without needing a garbage collector.

## What I learned

### 1. Strings and Memory
- Learned how to create a `String` using `String::from()`.
- Used `push_str()` to append text to an existing string.
- Understood that `String` stores its data on the heap.
- Learned about variable scope and when a variable becomes invalid.

### 2. Copy and Move
- Learned the difference between `Copy` and `Move`.
- Understood why integers can be copied automatically.
- Learned that assigning a `String` to another variable moves ownership instead of copying the data.
- Used `.clone()` to create a separate copy of a `String`.

### 3. Ownership with Functions
- Learned how passing a `String` to a function transfers ownership.
- Understood how passing an integer to a function copies its value instead.
- Practiced using functions to understand how ownership moves between variables.

## Important Notes
- Types that implement the `Copy` trait can be copied automatically.
- `String` does not implement `Copy`.
- Arrays and tuples can implement `Copy` if all their elements implement `Copy`.
- Cloning can be expensive because it involves allocating memory and copying data.

## Today's Progress

Today I explored how Rust handles memory, variable scope, ownership, copying, and moving values between variables and functions.

Ownership is definitely one of the concepts I'll need to understand properly as I continue learning Rust.

**Still learning, still experimenting, and occasionally arguing with the compiler.** 😂🦀

#Rust #RustLang #Ownership #LearningInPublic #100DaysOfCode #Programming
