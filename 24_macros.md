<div align="center">
  <h1>30 Days Of Rust: Day 24 - Macros</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 23](23_automated_testing.md) | [Day 25 >>](25_cli_app.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The fundamental difference between a Function and a Macro.
- How Metaprogramming (code that writes code) works in Rust.
- Declarative Macros (`macro_rules!`) for variadic arguments.
- Procedural Macros (`#[derive]`, Attribute-like, and Function-like).
- Why macros are expanded *before* the compiler checks types.

---

## Topics Covered

1. Functions vs Macros
2. Declarative Macros (`macro_rules!`)
3. Variadic Arguments (Why `println!` needs to be a macro)
4. Procedural Macros
5. Custom `#[derive]` Attributes

---

## Deep Explanation

### Metaprogramming
A Macro in Rust is a way of writing code that writes other code, which is known as **Metaprogramming**. 
When you compile a Rust program, before the compiler checks types or borrow rules, it runs an "Expansion" phase. It looks for macros (distinguished by the `!` or `#[...]` syntax) and expands them into raw Rust code.

### Functions vs Macros
Why not just use functions for everything?
1. **Variable Number of Arguments (Variadics)**: A Rust function must declare exactly how many parameters it takes, and what their types are. A macro can take a variable number of arguments of different types (e.g., `println!("Hello {} and {}", name, age)`).
2. **Implementing Traits Automatically**: A function cannot write an `impl` block for a Struct. A macro can look at your struct and automatically write the `impl Debug` block for you (`#[derive(Debug)]`).

### The Two Types of Macros
1. **Declarative Macros (`macro_rules!`)**: These use pattern matching to replace code. They look a bit like `match` statements but operate on Rust syntax (tokens) rather than data.
2. **Procedural Macros**: These are actual Rust functions that run *during compilation*. They take a stream of code as input, manipulate it, and return a new stream of code. They are much harder to write but incredibly powerful.

---

## Internal Working: Macro Expansion

When you write `vec![1, 2, 3]`, it looks like a simple function call. 
During the Expansion phase, the compiler physically deletes `vec![1, 2, 3]` and replaces it with:
```rust
{
    let mut temp_vec = Vec::new();
    temp_vec.push(1);
    temp_vec.push(2);
    temp_vec.push(3);
    temp_vec
}
```
Only *after* this replacement does the compiler move on to type checking and borrow checking.

---

## Visual Explanation

### Diagram 1: Macro Types in Rust

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Macros["Rust Macros"]

    Macros --> Declarative["Declarative Macros
    macro_rules! name
    Pattern matching on syntax
    e.g. println! vec! format!"]

    Macros --> Procedural["Procedural Macros"]

    Procedural --> Derive["derive(Debug Clone)
    Auto-implement traits"]
    Procedural --> Attribute["attribute proc macro
    Transform items
    e.g. tokio::main"]
    Procedural --> FnLike["function_like!()
    Arbitrary token stream
    e.g. sqlx::query!()"]

    classDef decl fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef proc fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Declarative decl
    class Derive,Attribute,FnLike proc
```

### Diagram 2: Macro Expansion -- vec! Under the Hood

```mermaid
---
config:
  theme: forest
---
flowchart LR
    Source["vec![1, 2, 3]
    source code token stream"]
    Expand["After macro expansion
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v"]
    Compile["Normal Rust code
    compiled by rustc normally"]

    Source -->|"rustc expands macro before type-check"| Expand -->|"compile"| Compile

    classDef src fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef exp fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef comp fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Source src
    class Expand exp
    class Compile comp
```


---

## Code Examples

### 1. A Simple Declarative Macro

Let's write a macro called `say_hello!` that simply expands to a print statement.

```rust
// Define the macro using macro_rules!
macro_rules! say_hello {
    // The pattern to match (empty parentheses)
    () => {
        // The code it expands into
        println!("Hello, Metaprogramming!");
    };
}

fn main() {
    say_hello!(); 
    // During compilation, this line is deleted and replaced with println!("...");
}
```

### 2. Macros with Arguments (Pattern Matching)

Macros match on "tokens" of Rust syntax. `$x:expr` means "match any valid Rust expression and store it in the variable `$x`".

```rust
macro_rules! create_function {
    // This macro takes an identifier (a name)
    ($func_name:ident) => {
        // And writes a brand new function with that name!
        fn $func_name() {
            println!("You called {:?}()", stringify!($func_name));
        }
    };
}

// Call the macro to generate the code
create_function!(foo);
create_function!(bar);

fn main() {
    foo(); // Prints: You called "foo"()
    bar(); // Prints: You called "bar"()
}
```

### 3. Procedural Macros (`#[derive]`)

You cannot write Procedural Macros in the same file as your code. They require setting up a separate Crate of type `proc-macro`. However, you use them all the time!

```rust
use serde::{Serialize, Deserialize}; // (Requires the serde crate)

// This Procedural Macro reads the definition of User...
// ...and automatically writes thousands of lines of code to convert it to JSON!
#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: u32,
    name: String,
}

fn main() {
    let user = User { id: 1, name: String::from("Alice") };
    println!("{:?}", user); // Works because of #[derive(Debug)]
}
```

---

## Common Compiler Errors

### 1. Macro Not Found
```rust
fn main() {
    my_macro!(); // ERROR
}
macro_rules! my_macro { () => {} }
```
**Compiler Output:** `cannot find macro 'my_macro' in this scope`
**Why it happens:** Unlike functions, which can be defined anywhere in a file, Declarative Macros must be defined *before* they are called in the file. The compiler reads top-to-bottom during expansion.

---

## Best Practices

- **Avoid writing Macros unless necessary**: Macros make code harder to read, harder to debug, and slower to compile. If you can achieve the goal using a standard Function, use a Function.
- **Use Macros for Boilerplate**: If you find yourself copying and pasting the exact same 10-line block of `impl` code for 50 different Structs, that is the perfect time to write a macro.

---

## Key Takeaways

- Macros write code for you during compilation (Metaprogramming).
- `println!` and `vec!` are macros because they need to accept a variable number of arguments, which Rust functions cannot do.
- Declarative macros (`macro_rules!`) use pattern matching on syntax.
- Procedural macros (`#[derive]`) execute Rust functions to manipulate the Abstract Syntax Tree.

---

## Mini Exercises

1. Write a declarative macro `print_double!` that takes one expression (`$x:expr`), multiplies it by 2, and prints the result.
2. Call `print_double!(10)` inside `main`.
3. Try moving the macro definition below the `main` function and observe the compilation error.

---

## Challenge Exercise

Write a macro called `hashmap!` that mimics `vec!`, but for HashMaps.
It should allow you to write:
`let map = hashmap!("a" => 1, "b" => 2);`
*(Hint: You will need to match a repeating pattern using `$( ... )*` and create a block that initializes a `HashMap::new()` and calls `.insert()` for each pair).*

---

## Interview Questions

1. **Why is `println!` a macro and not a function?**
2. **What is the difference between a Declarative Macro and a Procedural Macro?**
3. **During what phase of compilation do macros execute?**
4. **Why is excessive use of macros generally discouraged in application code?**

---

## Real-World Usage

Procedural Macros are the secret sauce behind Rust's most popular web frameworks and libraries. In the `Rocket` web framework, you just write `#[get("/users/<id>")]` above a function. That single line of code triggers a procedural macro that writes hundreds of lines of routing, HTTP parsing, and security validation code for you automatically before the program even compiles!

---

## Preview of Tomorrow

You have officially learned all the core features of the Rust language! It's time to put it all together. Tomorrow, in **Day 25: CLI App Project**, we will build a real-world, production-ready Command Line Interface tool using the `clap` crate!
