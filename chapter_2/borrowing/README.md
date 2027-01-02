# Day 6 - Rust References and Borrowing

Today I continued learning about **Ownership** in Rust, focusing on References and Borrowing. I explored how to access and modify values without transferring ownership.

## What I learned

### 1. References
- Learned what references are and how they work in Rust.
- Understood that the `&` symbol creates a reference to a value.
- Learned that references allow us to access values without taking ownership.
- Practiced passing references to functions.

### 2. Mutable References
- Learned how to create mutable references using `&mut`.
- Understood that mutable references allow us to modify the original value.
- Practiced passing mutable references to functions.
- Learned that the original variable must be mutable to create a mutable reference.

### 3. Borrowing Rules
Learned Rust's two fundamental borrowing rules:

- You can have multiple immutable references (`&`) at the same time.
- You can have only one mutable reference (`&mut`) at a time.

Also understood that mutable and immutable references cannot coexist while those references are being used.

## Today's Progress

Today I learned how Rust handles references and borrowing, allowing us to access and modify values without transferring ownership.

I also explored Rust's borrowing rules and understood why they are important for memory safety.

**Ownership was confusing enough, and now Rust has borrowing rules too. 😂**

#Rust #RustLang #Ownership #Borrowing #LearningInPublic #100DaysOfCode #Programming
