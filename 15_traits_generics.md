<div align="center">
  <h1>30 Days Of Rust: Day 15 - Traits and Generics</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 14](14_option_result.md) | [Day 16 >>](16_lifetimes.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to use Generics (`<T>`) to write flexible, reusable code.
- How the compiler utilizes "Monomorphization" to ensure Generics have zero performance cost.
- What Traits are and how they define shared behavior (Rust's version of Interfaces).
- How to implement a Trait for a Struct.
- How to use Trait Bounds to restrict Generics.

---

## Topics Covered

1. Generic Data Types (Functions, Structs, Enums)
2. Monomorphization (Internal workings)
3. Traits (Defining Shared Behavior)
4. Implementing Traits
5. Trait Bounds (`T: TraitName`)

---

## Deep Explanation

### Generics (`<T>`) — Write Once, Run for Any Type
Generics allow you to write a function or struct once and have it work for multiple data types. Instead of writing separate `find_largest_i32(list: &[i32])` and `find_largest_f64(list: &[f64])` functions, you write one: `find_largest<T: PartialOrd>(list: &[T])`. The `<T>` is a **type parameter** — a placeholder filled in at compile time.

Generics eliminate code duplication while maintaining **full type safety** — you get the flexibility of a scripting language with the safety and speed of a systems language.

### Traits — Contracts for Behavior
A Trait is a collection of method signatures that a type must implement to satisfy a contract. If you know Java or C#, a Trait is similar to an **Interface** (but more powerful).

Key differences from OOP interfaces:
- **Blanket implementations**: You can implement a trait for any type matching a condition.
- **Default methods**: Traits can provide default implementations.
- **Orphan rule**: You can only implement a trait for a type if *either* the trait or the type is defined in your crate.

### Trait Bounds — Constraining Generics
If you write `fn print<T>(item: T)`, the compiler rejects `println!("{}", item)`. Why? Because not all types know how to format themselves as a string. Trait Bounds add constraints:

```rust
fn print<T: Display>(item: T) { println!("{}", item); }
```

This says: "accept ANY type `T`, as long as it implements the `Display` trait." You can stack multiple bounds with `+`:

```rust
fn print_debug<T: Display + Debug>(item: T) { ... }
```

### Static vs Dynamic Dispatch
Rust offers two ways to call trait methods:

| Approach | Syntax | Mechanism | Performance |
|:---|:---|:---|:---|
| **Static Dispatch** | `fn f<T: Trait>(x: T)` | Monomorphized at compile time | Zero cost (inlined) |
| **Dynamic Dispatch** | `fn f(x: &dyn Trait)` | Virtual function table (vtable) at runtime | Small overhead per call |

---

## Visual Explanation

### Diagram 1: Trait Contract — UML Class Diagram

```mermaid
---
config:
  theme: neutral
---
classDiagram
    class Drawable {
        <<trait>>
        +draw()
        +bounding_box() Rect
    }
    class Summary {
        <<trait>>
        +summarize() String
        +author() String
    }

    class Circle {
        +radius: f64
        +center: Point
    }
    class Rectangle {
        +width: f64
        +height: f64
    }
    class NewsArticle {
        +headline: String
        +author: String
        +content: String
    }
    class Tweet {
        +username: String
        +content: String
    }

    Drawable <|.. Circle : implements
    Drawable <|.. Rectangle : implements
    Summary <|.. NewsArticle : implements
    Summary <|.. Tweet : implements

    class notify_fn ["notify<T: Summary>"] {
        <<generic function>>
        +notify(item: T)
    }

    notify_fn ..> Summary : requires T to implement
```

### Diagram 2: Monomorphization — Generics at Zero Cost

```mermaid
---
config:
  theme: forest
  layout: elk
---
flowchart LR
    subgraph Source["Source Code (Generic)"]
        G["fn largest<T: PartialOrd>(list: &[T]) -> T"]
    end

    subgraph Compiler["Rust Compiler (Monomorphization)"]
        C1["fn largest_i32(list: &[i32]) -> i32"]
        C2["fn largest_f64(list: &[f64]) -> f64"]
    end

    subgraph Binary["Compiled Binary"]
        B1["Machine code for i32 version"]
        B2["Machine code for f64 version"]
    end

    G -->|"called with [i32]"| C1
    G -->|"called with [f64]"| C2
    C1 --> B1
    C2 --> B2

    Note["No runtime type checks.
    Zero overhead.
    Same speed as hand-written code."]
    B1 & B2 -.-> Note

    classDef src fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef comp fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef bin fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class G src
    class C1,C2 comp
    class B1,B2 bin
```

### Diagram 3: Static vs Dynamic Dispatch — The Trade-off

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    subgraph Static["Static Dispatch (Generics)"]
        SF["fn draw<T: Drawable>(shape: T)"]
        SC["Compiler creates separate draw_circle()
        and draw_rectangle() at compile time"]
        SP["✅ Fully inlined — zero overhead"]
        SF --> SC --> SP
    end

    subgraph Dynamic["Dynamic Dispatch (Trait Objects)"]
        DF["fn draw(shape: &dyn Drawable)"]
        DC["Runtime vtable lookup:
        shape.vtable.draw(shape.data)"]
        DP["⚡ Small overhead — enables
        heterogeneous collections Vec<Box<dyn Drawable>>"]
        DF --> DC --> DP
    end

    classDef static_c fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef dynamic_c fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class SF,SC,SP static_c
    class DF,DC,DP dynamic_c
```

---

## Code Examples

### 1. Generic Structs and Enums

```rust
// A Generic Struct
struct Point<T> {
    x: T,
    y: T,
}

// A Generic Struct with MULTIPLE generic types
struct MixedPoint<T, U> {
    x: T,
    y: U,
}

fn main() {
    let integer_point = Point { x: 5, y: 10 };       // T is i32
    let float_point = Point { x: 1.0, y: 4.0 };      // T is f64
    
    let mixed = MixedPoint { x: 5, y: 4.0 };         // T is i32, U is f64
}
```

### 2. Defining and Implementing a Trait

```rust
// Define the shared behavior
pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Tweet {
    pub username: String,
    pub content: String,
}

// Implement the behavior for our specific Struct
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{} said: {}", self.username, self.content)
    }
}

fn main() {
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
    };

    println!("1 new tweet: {}", tweet.summarize());
}
```

### 3. Generic Functions and Trait Bounds

How do we write a function that accepts ANYTHING that implements `Summary`?

```rust
// Syntax 1: `impl Trait` syntax (easier to read)
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// Syntax 2: Trait Bound syntax (better for complex requirements)
pub fn notify_advanced<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// Requiring MULTIPLE traits (+ syntax)
use std::fmt::Display;
pub fn notify_and_print<T: Summary + Display>(item: &T) {
    // ...
}
```

---

## Common Compiler Errors

### 1. Missing Trait Implementations
```rust
struct Point { x: i32, y: i32 }
fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p); // ERROR
}
```
**Compiler Output:** `Point cannot be formatted with the default formatter`
**Why it happens:** The `{}` formatter requires the `std::fmt::Display` trait. `Point` does not implement it.
**How to fix it:** Either implement `Display` manually, or use `{:?}` and add `#[derive(Debug)]` above the struct definition.

---

## Best Practices

- **Use `#[derive(...)]`**: Rust provides automatic implementations for common traits. If your struct just holds simple data, add `#[derive(Debug, Clone, PartialEq)]` above it to instantly get printing, cloning, and equality checking!
- **Prefer `impl Trait` for simple arguments**: `fn print(item: &impl Display)` is much easier to read than `fn print<T: Display>(item: &T)`. Save the `<T>` syntax for when you need to force multiple arguments to be the *exact same* type.

---

## Key Takeaways

- Generics `<T>` allow you to reuse code for different types.
- Generics have zero runtime cost due to Monomorphization.
- Traits define shared behavior (like Interfaces).
- Trait Bounds (`T: TraitName`) guarantee the compiler that a generic type will have specific methods available.

---

## Mini Exercises

1. Write a generic struct `Pair<T>` that holds two fields `first` and `second` of the same type `T`.
2. Instantiate `Pair` once with `f64`s and once with `String`s.
3. Define a trait called `Describable` with a method `describe(&self) -> String`.
4. Implement `Describable` for your `Pair` struct (returning a string like "A pair of items").

---

## Challenge Exercise

Write a generic function `get_largest<T: PartialOrd + Copy>(list: &[T]) -> T`. 
Inside, loop through the list and return the largest item. 
*(Hint: You need the `PartialOrd` trait bound to use the `>` operator, and `Copy` so you can return the value out of the array easily).*
Test it in `main` with an array of numbers and an array of chars.

---

## Interview Questions

1. **What is Monomorphization, and why does it make Generics "zero-cost"?**
2. **What is the difference between a Struct and a Trait?**
3. **Why do we need Trait Bounds (`<T: Display>`)? Why can't we just call methods on `<T>`?**
4. **What does the `#[derive(Debug)]` macro actually do under the hood?**

---

## Real-World Usage

The entire standard library is built on Traits. When you use a `for` loop, you are actually using the `IntoIterator` trait. When you use `clone()`, you are using the `Clone` trait. Libraries like Serde (for JSON) use traits (`Serialize`, `Deserialize`) heavily so that you can convert any custom struct into JSON automatically, as long as it implements the trait!

---

## Preview of Tomorrow

You survived Phase 2.1! Now things get real. 
How do we pass data around *without* taking ownership, but also *without* duplicating it in memory using `.clone()`? 
Tomorrow, in **Day 16: Lifetimes and Borrowing**, we will face the legendary Borrow Checker and understand how References (`&`) actually work!
