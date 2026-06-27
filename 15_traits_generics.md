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

### Generics (`<T>`)
Generics allow you to write a function or a struct once, but have it work for multiple data types.
For example, instead of writing `find_largest_i32(list: &[i32])` and `find_largest_f64(list: &[f64])`, you can write one function: `find_largest<T>(list: &[T])`. The `<T>` stands for "Type" and is a placeholder. 

### Traits (Interfaces)
A Trait tells the Rust compiler about functionality a particular type has and can share with other types. 
If you know Java or C#, a Trait is very similar to an **Interface**.
You define a Trait with empty method signatures. Then, you `impl` that Trait for your specific Structs.

### Trait Bounds
If you write a generic function `fn print_item<T>(item: T)`, the compiler will complain if you try to `println!("{}", item)`. Why? Because the compiler doesn't know what `T` is! What if `T` is a custom struct that doesn't know how to format itself as a string?
To fix this, we use **Trait Bounds**: `fn print_item<T: Display>(item: T)`. This tells the compiler: "This function accepts ANY type `T`, as long as `T` implements the `Display` trait."

---

## Internal Working: Monomorphization

In some languages (like Java), Generics are "erased" at runtime (Type Erasure), adding a tiny bit of overhead. 
In Rust, Generics have **Zero Cost**. How? Through a process called **Monomorphization**.

When you write a Generic function `<T>`, and you call it once with an `i32` and once with an `f64`, the Rust compiler literally copies and pastes your code during compilation, creating two completely separate, concrete functions (`find_largest_i32` and `find_largest_f64`). 
At runtime, there are no Generics. It runs exactly as fast as if you had manually typed out both functions.

---

## Visual Explanation

Let's visualize how Traits create a contract between unrelated Structs, allowing a single Generic function to operate on both safely.

### Mermaid Diagram: Trait Implementation and Bounds

```mermaid
classDiagram
    class Summary {
        <<Trait>>
        +summarize() String
    }
    
    class NewsArticle {
        +String headline
        +String author
    }
    
    class Tweet {
        +String username
        +String content
    }
    
    Summary <|.. NewsArticle : Implements
    Summary <|.. Tweet : Implements
    
    class notify {
        <<Generic Function>>
        +notify~T: Summary~(item: T)
    }
    
    notify ..> Summary : Requires parameter to<br>implement Summary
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
