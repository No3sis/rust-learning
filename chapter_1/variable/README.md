# Day 1 — Variables in Rust

## Overview

This is the beginning of my Rust learning journey. Today, I explored how variables work in Rust, how mutability affects them, and how shadowing allows us to create new variables using existing names.

The goal was to understand Rust's approach to variable declarations, constants, and scopes through small, practical code examples.

## Topics Covered

### 1. Variable Declaration and Immutability

**File:** `variable1.rs`

- Declaring variables using the `let` keyword.
- Understanding why variables are immutable by default.
- Explicitly specifying data types using type annotations.
- Performing basic arithmetic operations with variables.
- Printing variable values using `println!`.

### 2. Mutable Variables and Constants

**File:** `variable2.rs`

- Understanding the `mut` keyword.
- Modifying the value of a mutable variable.
- Understanding constants using the `const` keyword.
- Learning Rust's naming convention for constants.
- Declaring constants with explicit data types.

### 3. Shadowing and Scopes

**File:** `variable3.rs`

- Understanding variable shadowing.
- Declaring a new variable with an existing variable's name.
- Using previous variable values in new declarations.
- Understanding inner and outer scopes.
- Learning how variable visibility changes across scopes.

## Project Structure

```text
day_01/
├── variable1.rs
├── variable2.rs
└── variable3.rs
```

## Running the Examples

Make sure Rust and Cargo are installed on your system.

Compile and run an individual example:

```bash
rustc variable1.rs
./variable1
```

Replace `variable1.rs` with `variable2.rs` or `variable3.rs` to run the other examples.

Alternatively, use `cargo run` if the examples are organized as Cargo binaries.

## Key Takeaways

- Variables in Rust are immutable by default.
- The `mut` keyword allows variables to be modified.
- Constants are always immutable and require explicit type annotations.
- Shadowing allows a new variable to reuse an existing variable's name.
- Variables declared inside a scope are not accessible outside that scope.

## Progress

**Day 1 completed.**

Learning Rust one concept at a time, with practical examples and consistent progress.

🦀
