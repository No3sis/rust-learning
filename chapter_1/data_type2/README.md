# Day 2 — Data Types in Rust

## Overview

On Day 2 of my Rust learning journey, I explored Rust's data types and how they are used to represent different kinds of values.

Rust provides two categories of data types: **Scalar Types** and **Compound Types**.

Scalar types represent a single value, while compound types allow multiple values to be grouped together.

## Topics Covered

### 1. Scalar Types

**File:** `scalar.rs`

Scalar types represent a single value. Rust provides four primary scalar types:

- **Integer:** Represents whole numbers. Explored signed (`i8`) and unsigned (`u8`) integers, along with integer types such as `isize` and `usize`.
- **Floating-point:** Represents decimal numbers using `f32` and `f64`.
- **Boolean:** Represents logical values (`true` and `false`) and their use in conditional statements.
- **Character:** Represents individual characters, including Unicode characters and emojis.

#### Numeric Operations

Practiced basic arithmetic operations in Rust:

- Addition
- Subtraction
- Multiplication
- Division
- Remainder

Also explored integer division and how it truncates the decimal portion of the result.

### 2. Compound Types

**File:** `compound.rs`

Compound types allow multiple values to be grouped into a single type. Rust provides two primitive compound types:

**Tuples**

- Group multiple values of different data types.
- Declare tuples with explicit type annotations.
- Destructure tuples into individual variables.
- Access individual elements using tuple indexing (`.0`, `.1`, `.2`).

**Arrays**

- Store multiple values of the same data type.
- Declare arrays using square brackets (`[]`).
- Access individual elements using zero-based indexing.
- Understand the difference between tuples and arrays.

## Project Structure

```text
day_02/
├── scalar.rs
└── compound.rs
```

## Running the Examples

Compile and run an individual Rust file using `rustc`:

**Scalar Types**

```bash
rustc scalar.rs
./scalar
```

**Compound Types**

```bash
rustc compound.rs
./compound
```

Alternatively, if using Cargo, organize the examples as separate binaries and run them with `cargo run --bin`.

## Key Takeaways

- Rust is a statically typed language.
- Scalar types represent individual values.
- Integer types support both signed and unsigned numbers.
- Floating-point types represent decimal values.
- Booleans represent `true` or `false`.
- Characters support Unicode, including emojis.
- Tuples can group values of different types.
- Arrays contain elements of the same type.
- Array indexing starts at zero.
- Integer division truncates the fractional portion of the result.

## Additional Notes

Some useful details to remember:

1. `usize` and `isize` are pointer-sized integer types, so their size depends on the target architecture.
2. Rust's default floating-point type is `f64`.
3. Character types (`char`) represent Unicode scalar values, not just ASCII characters.
4. Arrays have a fixed length, unlike vectors (`Vec<T>`), which can grow or shrink.

## Progress

**Day 2 completed.**

Continuing to explore Rust's fundamentals through practical coding examples.

🦀
