<div align="center">
  <h1>30 Days Of Rust: Day 18 - Advanced Error Handling</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 17](17_closures_iterators.md) | [Day 19 >>](19_file_io.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to define and use Custom Error types.
- How to implement the `std::error::Error` trait.
- How the `?` operator performs implicit Type Conversion via the `From` trait.
- How to use `Box<dyn Error>` for returning multiple, different error types.
- The `thiserror` and `anyhow` crates (the industry standard for errors).

---

## Topics Covered

1. The Limitation of `String` Errors
2. Creating a Custom Error Enum
3. Implementing `Display` and `Error` Traits
4. Type Conversion with the `From` Trait
5. Returning Multiple Error Types (`Box<dyn Error>`)
6. Ecosystem Standard: `anyhow` crate

---

## Deep Explanation

### The Limitation of Simple Errors
On Day 14, we saw `Result<T, E>`. For simple scripts, returning `Result<T, String>` or panicking is fine. But in a library or production app, returning a `String` error is terrible. If a user of your library gets an error, they shouldn't have to parse a String to figure out if it was a "Network Timeout" or a "File Not Found". 
We need strongly-typed **Custom Errors**.

### Custom Error Types
To make a custom error, we usually define an `enum` representing all the ways our module could fail. Then, we implement the `std::fmt::Display` trait (so it can be printed nicely) and the `std::error::Error` trait (which tells the Rust ecosystem: "Yes, this is an official Error type").

### Implicit Conversion with the `?` Operator
The true magic of the `?` operator isn't just that it returns early. It actually performs **implicit type conversion**.
If a function returns `Result<T, MyCustomError>`, and you use `?` on a `File::open()` call (which generates a `std::io::Error`), Rust will automatically look for an `impl From<std::io::Error> for MyCustomError`. If it finds it, it converts the IO Error into your Custom Error seamlessly!

---

## Internal Working: Dynamic Dispatch for Errors

Sometimes, your `main` function calls 5 different systems (Network, Filesystem, Database), all returning different error types. You can't write `Result<(), DatabaseError>` because a File error might occur.
We solve this using **Trait Objects**: `Result<(), Box<dyn std::error::Error>>`. 
Internally, this tells the compiler: "I will return a pointer on the Heap (`Box`) to *some* struct, I don't know what it is at compile time (`dyn`), but I guarantee it implements the `Error` trait." This is called **Dynamic Dispatch**.

---

## Visual Explanation

Let's visualize how the `?` operator uses the `From` trait to automatically convert errors up the call stack, unifying different failure modes into a single Custom Error enum.

### Mermaid Diagram: Error Conversion via `From`

```mermaid
flowchart TD
    subgraph "Application Logic"
        Start[Database Query Function]
        Start --> FileOp[File::open()]
        Start --> ParseOp[String::from_utf8()]
    end
    
    FileOp -->|Fails!| IOError[std::io::Error]
    ParseOp -->|Fails!| Utf8Error[std::string::FromUtf8Error]
    
    subgraph "The '?' Operator Magic"
        IOError -->|Calls From::from| CustomEnum["MyError::FileError(io::Error)"]
        Utf8Error -->|Calls From::from| CustomEnum2["MyError::ParseError(FromUtf8Error)"]
    end
    
    CustomEnum --> Return[Returned as Result::Err(MyError)]
    CustomEnum2 --> Return
    
    style IOError fill:#c62828,color:#fff
    style Utf8Error fill:#c62828,color:#fff
    style Return fill:#f57c00,color:#fff
```

---

## Code Examples

### 1. Creating a Custom Error Type (The Manual Way)

To make a real Error, it needs `Debug`, `Display`, and `Error`.

```rust
use std::fmt;
use std::error::Error;

// 1. Define the Enum
#[derive(Debug)]
enum MathError {
    DivisionByZero,
    NegativeSquareRoot,
}

// 2. Implement Display for user-facing formatting
impl fmt::Display for MathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MathError::DivisionByZero => write!(f, "Cannot divide by zero!"),
            MathError::NegativeSquareRoot => write!(f, "Cannot take square root of negative!"),
        }
    }
}

// 3. Implement the Error trait (requires Debug and Display)
impl Error for MathError {}

fn divide(a: f64, b: f64) -> Result<f64, MathError> {
    if b == 0.0 {
        return Err(MathError::DivisionByZero);
    }
    Ok(a / b)
}

fn main() {
    match divide(10.0, 0.0) {
        Ok(v) => println!("Result: {}", v),
        Err(e) => println!("Error: {}", e), // Prints our custom Display format!
    }
}
```

### 2. Returning Multiple Error Types (`Box<dyn Error>`)

If you want a quick and dirty way to return any error from `main` without writing a custom Enum, use `Box<dyn Error>`.

```rust
use std::fs::File;
use std::error::Error;
use std::io::Read;

// 'dyn Error' means "any type that implements the Error trait"
fn read_and_parse() -> Result<i32, Box<dyn Error>> {
    let mut file = File::open("number.txt")?; // Might throw std::io::Error
    
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    
    // Might throw std::num::ParseIntError
    // Both errors are automatically converted into Box<dyn Error>!
    let number: i32 = contents.trim().parse()?; 
    
    Ok(number)
}

fn main() {
    if let Err(e) = read_and_parse() {
        println!("Application failed: {}", e);
    }
}
```

### 3. The Modern Industry Standard (`thiserror` and `anyhow`)

Writing `Display` and `From` implementations manually is tedious. In real-world Rust, everyone uses two crates written by David Tolnay:
- **`thiserror`**: For building libraries. It uses macros to automatically write the `Display` and `From` code for your Enums.
- **`anyhow`**: For building applications. It replaces `Box<dyn Error>` with an `anyhow::Result` that provides rich context and stack traces.

*(Note: To run this, you would need to `cargo add thiserror`)*

```rust
// use thiserror::Error;
//
// #[derive(Error, Debug)]
// pub enum DataStoreError {
//     #[error("data store disconnected")] // Automatically implements Display!
//     Disconnect(#[from] io::Error),      // Automatically implements From<io::Error>!
//     #[error("the data for key `{0}` is not available")]
//     Redaction(String),
//     #[error("invalid header (expected {expected:?}, found {found:?})")]
//     InvalidHeader { expected: String, found: String },
// }
```

---

## Common Compiler Errors

### 1. `?` fails due to Missing `From` Implementation
```rust
fn do_stuff() -> Result<(), MathError> {
    let file = std::fs::File::open("data.txt")?; // ERROR!
    Ok(())
}
```
**Compiler Output:** `the trait 'From<std::io::Error>' is not implemented for 'MathError'`
**Why it happens:** The `?` operator tries to convert the `io::Error` from `File::open` into your function's return type (`MathError`). Because you never wrote `impl From<std::io::Error> for MathError`, the compiler doesn't know how to convert it.

---

## Best Practices

- **Libraries vs Applications**: 
  - If you are writing a **Library** (code others will use), create Custom Error Enums (using `thiserror`). Your users need to match on specific errors to trigger fallback logic.
  - If you are writing an **Application** (a final executable), just use `anyhow::Result` or `Box<dyn Error>`. You just want to log the error and crash gracefully; you rarely need to match on it programmatically.

---

## Key Takeaways

- To create a standard Rust error, your type must implement `Debug`, `Display`, and `Error`.
- The `?` operator automatically converts errors using the `From` trait.
- `Box<dyn Error>` allows a function to return many different, unrelated error types.
- The Rust community relies heavily on `thiserror` and `anyhow` to reduce boilerplate.

---

## Mini Exercises

1. Define a custom error Enum called `LoginError` with variants `InvalidUsername` and `IncorrectPassword`.
2. Implement the `Display` trait for `LoginError` so it prints a nice message for both. (You can skip implementing `Error` for this exercise, just `Display` and `Debug` are enough to print it).
3. Write a function that returns `Result<(), LoginError>` and test both failure cases.

---

## Challenge Exercise

Write a program that uses `Box<dyn std::error::Error>` as the return type for `main`. 
Inside `main`, try to open a file that doesn't exist using `std::fs::File::open("fake.txt")?`. 
Notice how the `?` operator handles the `std::io::Error` perfectly because it implements the `Error` trait, satisfying the `dyn Error` bound!

---

## Interview Questions

1. **How does the `?` operator convert an error from one type to another automatically?**
2. **What does `Box<dyn std::error::Error>` mean, and when should you use it?**
3. **What three traits must a struct/enum implement to be considered a standard Rust Error?**
4. **Why is returning a `String` as an error considered bad practice in libraries?**

---

## Real-World Usage

When you see a Rust server crash and it prints a beautifully formatted trace: `Config Load Failed -> Failed to read file -> Permission Denied`, that is Advanced Error Handling at work (usually powered by the `anyhow` crate). It allows developers to attach context at every layer of the Call Stack as the error bubbles up.

---

## Preview of Tomorrow

We've talked about `File::open` a lot during these error chapters. Tomorrow, in **Day 19: File I/O**, we will actually dive into how to read, write, and manipulate files and directories on your hard drive!
