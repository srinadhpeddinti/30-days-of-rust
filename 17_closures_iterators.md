<div align="center">
  <h1>30 Days Of Rust: Day 17 - Closures and Iterators</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 16](16_lifetimes.md) | [Day 18 >>](18_advanced_error_handling.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How Closures differ from standard functions by capturing their environment.
- The three `Fn` traits (`Fn`, `FnMut`, `FnOnce`) and how they relate to Ownership.
- How Iterators work under the hood (the `Iterator` trait and `next()` method).
- How to write functional, zero-cost abstractions using Iterator Adapters (`map`, `filter`).
- The difference between lazy iterators and consuming iterators (`collect`).

---

## Topics Covered

1. Closures (Anonymous Functions)
2. Capturing the Environment (`move` keyword)
3. The `Fn`, `FnMut`, and `FnOnce` Traits
4. The `Iterator` Trait
5. Iterator Adapters (`map`, `filter`) vs Consumers (`collect`, `sum`)
6. Zero-Cost Abstractions

---

## Deep Explanation

### Closures
Closures are anonymous functions you can save in a variable or pass as arguments to other functions. In JavaScript, these are Arrow Functions (`() => {}`). In Python, they are Lambda functions (`lambda x: x`).
Unlike normal Rust functions (`fn`), Closures can **capture their environment**. This means a closure can access variables from the scope in which it was defined.

### How Closures Capture Memory
Because closures capture variables from their surrounding scope, Rust has to figure out *how* to capture them safely (Ownership rules still apply!). 
Depending on what the closure does with the captured variable, the compiler automatically implements one of three Traits:
1. `Fn`: The closure only reads the variable (Immutable Borrow `&T`).
2. `FnMut`: The closure changes the variable (Mutable Borrow `&mut T`).
3. `FnOnce`: The closure consumes the variable (Takes Ownership `T`). It can only be called *once*.

### Iterators
In Rust, the `for` loop is just syntactic sugar. Under the hood, it converts collections into an **Iterator**.
An Iterator is any struct that implements the `Iterator` trait, which requires one method: `fn next(&mut self) -> Option<Self::Item>`. It returns `Some(value)` until it runs out, then it returns `None`.

**Iterators are Lazy.** 
If you write `let v = vec![1, 2, 3]; let iter = v.iter().map(|x| x + 1);`, absolutely nothing happens! The `map` closure is not executed until you actually consume the iterator (e.g., using a `for` loop or `.collect()`).

---

## Internal Working: Zero-Cost Abstractions

When you chain iterators in Rust (`v.iter().filter().map().sum()`), it feels like high-level, slow Ruby or Python code. 
However, Rust iterators are **Zero-Cost Abstractions**. During compilation, LLVM unrolls these iterator chains into a single, highly optimized Assembly loop. It runs exactly as fast, and sometimes *faster*, than if you manually wrote a low-level `while` loop with index counters!

---

## Visual Explanation

### Diagram 1: Closure Capture Modes

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Closure["Closure defined in scope"]

    subgraph FnOnce["FnOnce -- consume captured vars"]
        FOC["move || drop(s)
        Takes ownership
        Can only be called ONCE"]
    end
    subgraph FnMut["FnMut -- mutate captured vars"]
        FMC["|| { count += 1; }
        Mutably borrows
        Can be called multiple times"]
    end
    subgraph Fn["Fn -- immutable borrow"]
        FNC["|| println!(x)
        Immutably borrows
        Most flexible context"]
    end

    Closure --> FnOnce & FnMut & Fn

    classDef once fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    classDef mut fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef fn fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class FOC,FnOnce once
    class FMC,FnMut mut
    class FNC,Fn fn
```

### Diagram 2: Iterator Adapter Chain -- Lazy Evaluation

```mermaid
---
config:
  theme: forest
---
flowchart LR
    V["vec! 1 2 3 4 5 6"]
    F[".filter(|x| x % 2 == 0)
    lazy -- yields 2, 4, 6"]
    M[".map(|x| x * x)
    lazy -- yields 4, 16, 36"]
    C[".collect::<Vec<i32>>()
    CONSUMES iterator
    produces [4, 16, 36]"]

    V --> F --> M --> C

    Note["Adapters are LAZY -- no computation
    until a consumer is called"]
    C -.-> Note

    classDef source fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef adapter fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef consumer fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class V source
    class F,M adapter
    class C consumer
```


---

## Code Examples

### 1. Basic Closures and Environment Capturing

```rust
fn main() {
    let x = 4;
    
    // A closure that captures `x` from the environment
    // Syntax: |parameters| -> return_type { body }
    let equal_to_x = |z: i32| -> bool { z == x };
    
    let y = 4;
    println!("Is y equal to x? {}", equal_to_x(y)); // true
}
```

### 2. The `move` Keyword (Forcing Ownership)

If you spawn a new thread, the closure must take ownership of the variables it captures so they aren't dropped when the main thread continues.

```rust
use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    
    // The `move` keyword forces the closure to take ownership of `list`
    thread::spawn(move || {
        println!("From thread: {:?}", list);
    }).join().unwrap();
    
    // println!("{:?}", list); // ERROR! list was moved into the closure.
}
```

### 3. Iterators: Adapters and Consumers

```rust
fn main() {
    let v1 = vec![1, 2, 3, 4, 5];
    
    // v1.iter() borrows the values
    // .filter() is an adapter (lazy)
    // .map() is an adapter (lazy)
    // .collect() is a consumer (forces execution and builds a new Vector)
    
    let even_times_ten: Vec<i32> = v1.iter()
        .filter(|&x| x % 2 == 0)
        .map(|x| x * 10)
        .collect();
        
    println!("Result: {:?}", even_times_ten); // [20, 40]
}
```

### 4. Custom Iterator

You can make any struct iterable by implementing `Iterator`.

```rust
struct Counter {
    count: u32,
}

impl Iterator for Counter {
    type Item = u32;

    // The only required method!
    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 3 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let mut counter = Counter { count: 0 };
    println!("{:?}", counter.next()); // Some(1)
    println!("{:?}", counter.next()); // Some(2)
    println!("{:?}", counter.next()); // Some(3)
    println!("{:?}", counter.next()); // None
}
```

---

## Common Compiler Errors

### 1. Forgetting to Consume an Iterator
```rust
let v = vec![1, 2, 3];
v.iter().map(|x| x + 1); // ERROR/WARNING
```
**Compiler Output:** `unused `Map` that must be used. iterators are lazy and do nothing unless consumed`
**Why it happens:** You built a pipeline, but you never turned it on!
**How to fix it:** Append a consumer like `.collect()`, `.sum()`, or iterate over it in a `for` loop.

### 2. Type Inference Failure on `collect()`
```rust
let v = vec![1, 2, 3];
let doubled = v.iter().map(|x| x * 2).collect(); // ERROR
```
**Compiler Output:** `type annotations needed. consider giving 'doubled' a type`
**Why it happens:** `.collect()` can build a Vector, a HashSet, a String, or a HashMap! It doesn't know which one you want.
**How to fix it:** Add type annotations: `let doubled: Vec<i32> = ...` or use the turbofish syntax: `.collect::<Vec<i32>>()`.

---

## Best Practices

- **Prefer Iterator Chains over `for` loops**: When transforming data, functional chains (`filter.map.collect`) are easier to read and heavily optimized by the compiler compared to mutable variables inside a `for` loop.
- **Use `into_iter()` when you don't need the original collection**: 
  - `iter()` borrows elements (`&T`).
  - `iter_mut()` mutably borrows elements (`&mut T`).
  - `into_iter()` consumes the collection and gives you owned elements (`T`).

---

## Key Takeaways

- Closures `|args| { body }` can capture variables from their environment.
- Iterators are lazy; they do absolutely nothing until a Consumer method (like `collect` or `sum`) is called.
- Rust's iterator chains compile down to the same fast machine code as manual loops (Zero-Cost Abstraction).

---

## Mini Exercises

1. Write a closure that takes two integers and returns their product. Call it and print the result.
2. Create a `Vec` of numbers 1 to 10. Use an iterator chain to `.filter` out odd numbers, then `.collect` the evens into a new Vector.
3. Try to `.sum()` the numbers in an iterator instead of collecting them.

---

## Challenge Exercise

Create a Vector of Strings (e.g., `vec!["apple", "banana", "cherry"]`).
Using a single iterator chain:
1. Filter out words that are shorter than 6 characters.
2. Map the remaining words to be completely uppercase (use `.to_uppercase()`).
3. Collect the result into a `Vec<String>` and print it.

---

## Interview Questions

1. **What makes a Closure different from a standard `fn` function?**
2. **Explain the difference between `Fn`, `FnMut`, and `FnOnce`.**
3. **What does it mean that Rust iterators are "lazy"?**
4. **If iterators and closures are high-level concepts, why don't they slow down Rust programs?**

---

## Real-World Usage

Closures and Iterators are used everywhere in web frameworks (passing route handlers as closures), multi-threading (passing closures to `thread::spawn`), and data processing pipelines. They allow Rust code to look as expressive and high-level as Python, while running as fast as C++.

---

## Preview of Tomorrow

You've learned `Option` and `Result`, but what happens when you build a real application and errors start stacking up? How do you create your own custom Error types? Tomorrow, in **Day 18: Advanced Error Handling**, we will master professional error propagation!
