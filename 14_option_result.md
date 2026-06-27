<div align="center">
  <h1>30 Days Of Rust: Day 14 - Option and Result</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 13](13_enums.md) | [Day 15 >>](15_traits_generics.md)

---

## Learning Objectives

By the end of this day, you will understand:
- Why Rust completely eliminated the `null` keyword.
- How the `Option<T>` enum forces you to handle missing data safely.
- How the `Result<T, E>` enum is used for robust Error Handling.
- How to use `match` and `unwrap`/`expect` to extract values.
- The `?` operator for extremely concise error propagation.

---

## Topics Covered

1. The "Billion Dollar Mistake" (`null`)
2. The `Option` Enum (`Some` and `None`)
3. Unwrapping `Option` Safely
4. The `Result` Enum (`Ok` and `Err`)
5. Propagating Errors with the `?` Operator

---

## Deep Explanation

### The Billion Dollar Mistake
Tony Hoare, the inventor of `null`, called it his "billion-dollar mistake". In Java, C#, or C++, any variable could secretly be `null`. If you try to call a method on it (e.g., `user.getName()`), your entire application crashes with a Null Reference Exception. 

**Rust does not have `null`.** 
If you have a variable of type `String`, it is *guaranteed* to be a valid String.

### The `Option<T>` Enum
If a value *might* be missing (e.g., querying a database for a user that might not exist), Rust uses a built-in Enum called `Option<T>`.
```rust
enum Option<T> {
    Some(T),
    None,
}
```
Because `Option<String>` and `String` are **completely different types**, you physically cannot use an `Option` as if it were a normal string. The compiler forces you to `match` on it, explicitly handling the `None` case before you are allowed to touch the data inside `Some`.

### The `Result<T, E>` Enum
Similarly, Rust doesn't use `try/catch` blocks for errors. Functions that can fail return a `Result<T, E>` enum.
```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```
Again, you cannot use the success data (`T`) without proving to the compiler that you have handled the error (`E`) case.

---

## Internal Working: The `?` Operator
Writing `match` blocks every time you open a file or query a database gets tedious. Rust introduced the `?` operator. 
When placed after a function that returns a `Result` or `Option` (e.g., `File::open("data.txt")?`), the compiler generates hidden branching code.
- If it's `Ok(val)`, the `?` unwraps the `val` and execution continues.
- If it's `Err(e)`, the `?` instantly returns from the *entire current function*, passing the error up the call stack to whoever called it!

---

## Visual Explanation

### Diagram 1: Option<T> -- Replacing Null Pointers

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph CPP["C++ Null Pointer"]
        NULL["int* p = nullptr
        *p = 5
        SEGFAULT at runtime -- undefined behavior"]
    end

    subgraph Rust["Rust Option<T>"]
        OPT["Option<&i32>"]
        SOME["Some(&i32) -- value exists"]
        NONE["None -- no value (safe!)"]
        OPT --> SOME & NONE
        Force["Must pattern match
        Compiler-enforced safety"]
        SOME & NONE --> Force
    end

    classDef danger fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    classDef safe fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class NULL danger
    class OPT,SOME,NONE,Force safe
```

### Diagram 2: The ? Operator -- Error Propagation

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Caller["fn read_file() -> Result<String, io::Error>"]

    F["File::open('hello.txt')?"]
    R["file.read_to_string(&mut s)?"]
    Return["Ok(s)"]

    EarlyErr["Err(e) returned immediately to caller
    (equivalent to return Err(e))"]

    Caller --> F
    F -->|"Ok(file)"| R
    F -->|"Err(e)"| EarlyErr
    R -->|"Ok(())"| Return
    R -->|"Err(e)"| EarlyErr

    classDef ok fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef err fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class F,R,Return ok
    class EarlyErr err
```


---

## Code Examples

### 1. Using `Option<T>`

```rust
// This function might return an integer, or it might return nothing.
fn find_user_id(username: &str) -> Option<i32> {
    if username == "admin" {
        Some(1)
    } else {
        None
    }
}

fn main() {
    let id = find_user_id("admin");

    // We must handle both cases!
    match id {
        Some(val) => println!("User ID is {}", val),
        None => println!("User not found!"),
    }
}
```

### 2. Using `Result<T, E>`

```rust
use std::fs::File;

fn main() {
    // File::open returns Result<File, std::io::Error>
    let file_result = File::open("hello.txt");

    let file = match file_result {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {:?}", error), // Crash on purpose
    };
}
```

### 3. `unwrap()` and `expect()`

If you are 100% sure a value is `Some` or `Ok` (or you *want* the program to crash if it isn't), you can bypass `match`.

```rust
fn main() {
    // .unwrap() returns the value, or Panics if it's None/Err.
    let id = find_user_id("admin").unwrap(); 
    
    // .expect() does the same, but lets you provide a custom panic message.
    let id2 = find_user_id("admin").expect("Admin should always exist!");
}
```

### 4. The Magic of the `?` Operator

```rust
use std::fs::File;
use std::io::{self, Read};

// Notice the return type is a Result!
fn read_username_from_file() -> Result<String, io::Error> {
    let mut username = String::new();
    
    // If File::open fails, the `?` returns the error out of this function immediately!
    let mut file = File::open("hello.txt")?;
    
    // If read_to_string fails, `?` returns that error.
    file.read_to_string(&mut username)?;
    
    // If both succeeded, we return Ok.
    Ok(username)
}
```

---

## Common Compiler Errors

### 1. Using Option as a Regular Type
```rust
let x: i8 = 5;
let y: Option<i8> = Some(5);
let sum = x + y; // ERROR
```
**Compiler Output:** `cannot add 'Option<i8>' to 'i8'`
**Why it happens:** `y` is an envelope that *might* contain an `i8`. You cannot do math on an envelope.
**How to fix it:** Extract the value first: `let sum = x + y.unwrap_or(0);`.

### 2. Using `?` in `main()` improperly
```rust
fn main() { // main returns () by default
    let f = std::fs::File::open("data.txt")?; // ERROR
}
```
**Compiler Output:** `the '?' operator can only be used in a function that returns Result or Option`
**Why it happens:** `?` attempts to return the error out of the current function. But `main` doesn't return a `Result`, it returns `()`. 
**How to fix it:** Change `main`'s signature to: `fn main() -> Result<(), Box<dyn std::error::Error>>`.

---

## Best Practices

- **Avoid `.unwrap()` in production**: Unless you are writing quick scripts or tests, try to avoid `.unwrap()`. It causes crashes. Use `match`, `if let`, or `?` to gracefully handle the `None` or `Err` cases.
- **Use `.unwrap_or(default)`**: A great way to extract an Option safely. E.g., `let port = get_env("PORT").unwrap_or(8080);`.

---

## Key Takeaways

- Rust eliminates Null Reference Exceptions by using the `Option` enum.
- Rust avoids `try/catch` exception bubbling by using the `Result` enum.
- You must explicitly extract data from these enums, forcing you to acknowledge failure cases.
- The `?` operator is a powerful shorthand for "Return the error if it fails, otherwise give me the value".

---

## Mini Exercises

1. Write a function `divide(a: f64, b: f64) -> Option<f64>`. If `b` is 0.0, return `None`. Otherwise, return `Some(a / b)`.
2. Call your function and use a `match` statement to print the result or an error message if division by zero occurred.
3. Change the `match` statement to use `.unwrap_or(0.0)` and print the result.

---

## Challenge Exercise

Create a function `get_file_length(path: &str) -> Result<usize, std::io::Error>`. 
Inside it, use the `?` operator to open the file (`File::open`) and then read it to a string (`read_to_string`). 
Finally, return the `.len()` of the string wrapped in `Ok()`. 
*(You will need to use `std::fs::File` and `std::io::Read`)*.

---

## Interview Questions

1. **Why is `Option<T>` superior to `null` pointers found in C++ or Java?**
2. **What does the `?` operator do, and under what conditions can you use it?**
3. **What is the difference between `.unwrap()` and `.expect()`?**
4. **How would you quickly provide a default value if an `Option` is `None`?**

---

## Real-World Usage

The `Result` enum is the reason Rust has a reputation for being incredibly stable in production. In Go, developers often forget to write `if err != nil`. In Java, developers often catch broad Exceptions and ignore them. In Rust, you cannot write to a socket, query a database, or parse JSON without the compiler ensuring you handled the failure path!

---

## Preview of Tomorrow

You might have noticed the `<T>` in `Option<T>`. What is that `T`? Tomorrow, in **Day 15: Traits and Generics**, we will learn how to write code that works with *any* data type, and how to define shared behavior across different types!
