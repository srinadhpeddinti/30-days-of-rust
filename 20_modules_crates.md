<div align="center">
  <h1>30 Days Of Rust: Day 20 - Modules and Crates</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 19](19_file_io.md) | [Day 21 >>](21_smart_pointers.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The hierarchy of the Rust Module System: Packages, Crates, and Modules.
- How to split your code into multiple files and folders.
- The `pub` keyword and privacy rules.
- How to download and use third-party libraries (Crates) from `crates.io`.
- The `use` keyword for bringing paths into scope.

---

## Topics Covered

1. Crates and Packages
2. The Module Tree (`mod` keyword)
3. File and Folder Mapping
4. Privacy Boundaries (`pub`)
5. The `use` Keyword
6. Cargo and `crates.io`

---

## Deep Explanation

### The Module System Hierarchy
To build large applications, you cannot put 100,000 lines of code in `main.rs`. Rust provides a deeply structured system to organize code:
1. **Package**: The outermost folder (created by `cargo new`). It contains a `Cargo.toml`. A package can contain multiple Crates.
2. **Crate**: A compilation unit. A crate is either a **Binary Crate** (compiles to an executable, has `src/main.rs`) or a **Library Crate** (compiles to reusable code, has `src/lib.rs`).
3. **Module**: Used within a crate to group related functions, structs, and traits together (like namespaces in C++). Defined with the `mod` keyword.

### Privacy by Default
In Rust, everything (functions, structs, fields inside structs, modules) is **private by default**. If Module A wants to use a function inside Module B, Module B must explicitly mark that function with the `pub` (public) keyword. 
This forces you to think about the "Public API" of your code—what should other developers (or other parts of your app) be allowed to touch?

### Mapping Modules to Files
Unlike Java (where every class MUST be in a file with the same name), Rust lets you declare modules anywhere. However, the convention is:
- If you declare `mod network;` in `main.rs`, the compiler looks for the code in `src/network.rs` or `src/network/mod.rs`.

---

## Internal Working: The Abstract Syntax Tree (AST)

When `rustc` compiles your code, it starts at the "Crate Root" (`main.rs` or `lib.rs`). When it sees `mod network;`, it physically finds the `network.rs` file, pulls the text out, and inserts it into the AST exactly where the `mod network;` declaration was. 
To the compiler, your entire project is just one massive file. Modules are just logical boundaries for privacy.

---

## Visual Explanation

### Diagram 1: Module Tree Structure

```mermaid
---
config:
  theme: forest
  layout: elk
---
flowchart TD
    Crate["crate root
    src/main.rs or lib.rs"]
    Crate --> FE["mod front_of_house"]
    Crate --> BE["mod back_of_house"]

    FE --> Hosting["pub mod hosting
    pub fn add_to_waitlist()
    pub fn seat_at_table()"]
    FE --> Serving["mod serving
    fn take_order()"]
    BE --> Kitchen["struct Breakfast
    fn fix_incorrect_order()"]

    classDef root fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef module fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef item fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Crate root
    class FE,BE,Hosting,Serving module
    class Kitchen item
```

### Diagram 2: Visibility Rules

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph Visibility["Visibility Levels (least to most)"]
        Priv["private (default)
        Current module only"]
        PubCrate["pub(crate)
        Anywhere in this crate"]
        PubSuper["pub(super)
        Parent module only"]
        Pub["pub
        Everywhere including external crates"]
    end

    Priv -->|"increases visibility"| PubCrate --> PubSuper --> Pub

    classDef low fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    classDef high fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Priv low
    class Pub high
```


---

## Code Examples

### 1. Modules within a Single File

You don't *have* to use separate files. You can use inline modules.

```rust
// Define a module
mod front_of_house {
    // Modules can be nested!
    pub mod hosting {
        // Must be marked pub, otherwise add_to_waitlist is private to `hosting`
        pub fn add_to_waitlist() {
            println!("Added to waitlist!");
        }
    }
}

fn main() {
    // Absolute path (starts from crate root)
    crate::front_of_house::hosting::add_to_waitlist();
    
    // Relative path (starts from current module)
    front_of_house::hosting::add_to_waitlist();
}
```

### 2. Bringing Paths into Scope with `use`

Typing `front_of_house::hosting::...` everywhere is tedious.

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

// Bring the `hosting` module into the scope of `main`
use crate::front_of_house::hosting;

fn main() {
    hosting::add_to_waitlist(); // Much shorter!
}
```

### 3. Splitting into Multiple Files

**`src/main.rs`**
```rust
// This tells Rust to look for a file named `math.rs`
mod math;

fn main() {
    let result = math::add(5, 10);
    println!("Result: {}", result);
}
```

**`src/math.rs`**
```rust
// Notice we don't need `mod math { ... }` here. 
// The file itself IS the module.

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Private helper function, cannot be called from main.rs
fn subtract(a: i32, b: i32) -> i32 {
    a - b
}
```

### 4. Third-Party Crates (`crates.io`)

Rust has a central registry of open-source libraries at [crates.io](https://crates.io/).
To use a crate (e.g., `rand` to generate random numbers):

1. Run this in your terminal: `cargo add rand` (This updates your `Cargo.toml`).
2. Use it in your code:

```rust
use rand::Rng; // Bring the Rng trait into scope

fn main() {
    // Generate a random number between 1 and 100
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("Random number: {}", secret_number);
}
```

---

## Common Compiler Errors

### 1. Private Function Error
```rust
mod math {
    fn double(x: i32) -> i32 { x * 2 }
}
fn main() {
    math::double(5); // ERROR
}
```
**Compiler Output:** `function 'double' is private`
**Why it happens:** Everything in a module is private to its parent module by default.
**How to fix it:** Add `pub fn double(...)`.

### 2. Unresolved Module Error
```rust
mod physics; // ERROR
```
**Compiler Output:** `file not found for module 'physics'`
**Why it happens:** You told the compiler to load a module, but you forgot to create the `src/physics.rs` file.

---

## Best Practices

- **The idiomatic `use` path**: 
  - For **Functions**: Bring the *parent module* into scope (e.g., `use math; math::add()`). This makes it obvious that `add` isn't a local function in `main`.
  - For **Structs/Enums**: Bring the struct *directly* into scope (e.g., `use std::collections::HashMap; HashMap::new()`).
- **Keep `main.rs` clean**: Put your logic in `lib.rs` or other modules, and let `main.rs` simply parse arguments and call a `run()` function in your library.

---

## Key Takeaways

- A Package contains Crates. A Crate contains Modules.
- `mod x;` tells the compiler to look for `src/x.rs`.
- Everything is private by default; use `pub` to expose it.
- `use` creates a shortcut to a deep path.
- `cargo add <crate_name>` downloads external dependencies.

---

## Mini Exercises

1. In a new Cargo project, create a file `src/greetings.rs`. Inside it, write a `pub fn hello() { println!("Hello!"); }`.
2. In `src/main.rs`, declare the module using `mod greetings;` and call the function.
3. Try removing the `pub` keyword in `greetings.rs` and observe the compiler error.

---

## Challenge Exercise

Use `cargo add colored` to add the `colored` crate to a project.
Look up the documentation for `colored` on crates.io (or docs.rs).
Bring the `Colorize` trait into scope (`use colored::Colorize;`), and write a program that prints your name in **Red** and **Bold** to the terminal!

---

## Interview Questions

1. **What is the difference between a Package and a Crate in Rust?**
2. **If you declare `mod backend;` in `main.rs`, where does the compiler look for the code?**
3. **What does it mean that Rust items are "private by default"?**
4. **When bringing items into scope with `use`, what is the conventional difference between functions and structs?**

---

## Real-World Usage

The module system is crucial for team collaboration. By strictly enforcing privacy boundaries (`pub`), a developer working on the `database` module knows exactly which functions the UI team is allowed to call. If they change a private helper function inside the `database` module, they have a compiler-backed guarantee that it won't break the UI team's code!

---

## Preview of Tomorrow

Congratulations! You have completed Phase 2 (Intermediate Rust). You now know how to write full, modular, safe Rust applications. 
Welcome to **Phase 3: Advanced Rust & Real-World Development**. Tomorrow, in **Day 21: Smart Pointers**, we will break the single-owner rule using `Rc` and `Arc`, and learn how to force Heap allocations using `Box`!
