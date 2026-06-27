<div align="center">
  <h1>30 Days Of Rust: Day 9 - Loops</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 8](08_conditionals.md) | [Day 10 >>](10_functions.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The three types of loops in Rust: `loop`, `while`, and `for`.
- How to return values from an infinite `loop`.
- How to use loop labels to `break` or `continue` out of nested loops.
- Why the `for` loop is considered the safest and most idiomatic way to iterate in Rust.
- How iterators prevent out-of-bounds panics.

---

## Topics Covered

1. The `loop` Keyword (Infinite Loops)
2. Returning Values from a `loop`
3. Nested Loops and Loop Labels (`'label:`)
4. The `while` Loop (Conditional Looping)
5. The `for` Loop (Collection Iteration)
6. Ranges in `for` Loops

---

## Deep Explanation

### The Three Loops
Rust provides three ways to execute a block of code repeatedly.

1. **`loop`**: This is an infinite loop. It will run forever until you explicitly hit a `break` statement. This is often used for background threads, server listeners, or retry mechanisms. Unique to Rust, a `loop` can actually *return a value* when it breaks.
2. **`while`**: This runs a block of code as long as a condition evaluates to `true`. It evaluates the condition before every iteration. 
3. **`for`**: This is the workhorse of Rust. It iterates over elements of a collection (like an Array, Vector, or Range). 

### Why is `for` the Safest?
In C or Java, you might write a `for` loop using an index: `for (int i = 0; i < array.length; i++) { print(array[i]); }`. 
You can do this in Rust with a `while` loop, but **it is slow and dangerous**.
- **Dangerous**: If your index logic has a bug, you might try to read past the end of the array, causing a runtime panic.
- **Slow**: Because Rust guarantees memory safety, it adds a hidden bounds check (`if index >= array.len() { panic!() }`) on *every single iteration* of a `while` loop that uses indexing.

A Rust `for` loop uses an **Iterator**. The compiler knows exactly how long the collection is and proves at compile time that it will never go out of bounds. It completely removes the runtime bounds checks, making the `for` loop significantly faster!

---

## Internal Working: Returning from Loops

In Rust, `loop` is an expression. When you write `break 5;`, the loop terminates and the entire loop expression evaluates to `5`. This is highly optimized by the compiler, translating directly to a jump instruction with the return value loaded into a CPU register.

---

## Visual Explanation

### Diagram 1: Loop Types and Control Flow

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Start(["Need to repeat?"])

    Start -->|"known N times"| ForIn["for i in 0..N
    Zero-overhead iterator-based"]
    Start -->|"while condition"| While["while condition
    Check before each iteration"]
    Start -->|"until explicit break"| Loop["loop
    Infinite -- must break manually
    Can return a value!"]

    ForIn & While & Loop --> Break{"break?"}
    Break -->|Yes| Exit(["Exit loop"])
    Break -->|No| Continue["continue
    skip to next iteration"]
    Continue --> ForIn

    classDef ltype fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef ctrl fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class ForIn,While,Loop ltype
    class Break,Continue ctrl
```

### Diagram 2: Nested Loops with Labels

```mermaid
---
config:
  theme: forest
---
flowchart TD
    Outer["'outer: loop"]
    Inner["inner loop"]
    Check{"condition?"}
    BreakInner["break -- exits inner only"]
    BreakOuter["break 'outer -- exits BOTH"]

    Outer --> Inner --> Check
    Check -->|No| Inner
    Check -->|"outer exit"| BreakOuter
    Check -->|"inner exit"| BreakInner --> Outer

    classDef loop fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef brk fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class Outer,Inner loop
    class BreakInner,BreakOuter brk
```


---

## Code Examples

### 1. The `loop` and Returning Values

```rust
fn main() {
    let mut counter = 0;

    // We can assign the result of the loop to a variable!
    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2; // Returns 20 and exits the loop
        }
    };

    println!("The result is {}", result);
}
```

### 2. Nested Loops and Labels

```rust
fn main() {
    let mut count = 0;
    
    // We label this loop 'counting_up
    'counting_up: loop {
        println!("count = {}", count);
        let mut remaining = 10;

        loop {
            println!("remaining = {}", remaining);
            if remaining == 9 {
                break; // Exits the inner loop
            }
            if count == 2 {
                break 'counting_up; // Exits the OUTER loop!
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {}", count);
}
```

### 3. The `while` Loop

```rust
fn main() {
    let mut number = 3;

    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }

    println!("LIFTOFF!!!");
}
```

### 4. The `for` Loop (The Idiomatic Way)

```rust
fn main() {
    let a = [10, 20, 30, 40, 50];

    // Iterating over a collection safely and fast!
    for element in a {
        println!("the value is: {}", element);
    }
    
    // Iterating using a Range (1 to 3)
    for number in 1..4 {
        println!("{}!", number);
    }
    
    // Iterating backwards
    for number in (1..4).rev() {
        println!("{}!", number);
    }
}
```

---

## Common Compiler Errors

### 1. Returning a Value from a `while` Loop
```rust
let result = while true {
    break 5; // ERROR
};
```
**Compiler Output:** `can only break with a value inside loop or breakable block`
**Why it happens:** Rust only allows returning values from a `loop`, not a `while` or `for` loop. Why? Because a `while` loop might never execute its body (if the condition is false initially). If it never executes, what value should it return? Rust refuses to guess. A `loop` is guaranteed to execute at least once.

---

## Best Practices

- **Prefer `for` over `while` for Collections**: Whenever you are iterating over an Array, Vector, or String, always use a `for in` loop. It prevents out-of-bounds panics and is optimized by the compiler.
- **Use `loop` for Retries**: If you are writing network code and need to keep trying a connection until it succeeds, a `loop` is the most idiomatic choice.

---

## Key Takeaways

- `loop` runs infinitely and can return a value upon breaking.
- Loop labels (`'label_name:`) allow you to `break` or `continue` outer loops from within inner loops.
- `while` loops run based on a condition but cannot return values.
- `for` loops iterate over collections and ranges, and are the fastest and safest looping construct in Rust.

---

## Mini Exercises

1. Write a `while` loop that prints numbers from 0 to 10.
2. Use a `for` loop to iterate over the string array `["Apple", "Banana", "Cherry"]` and print each item.
3. Calculate the sum of numbers from 1 to 100 using a `for` loop and a Range.

---

## Challenge Exercise

Write an infinite `loop` that simulates flipping a coin (you can just alternate a boolean or use the `rand` crate if you want). Count how many flips it takes to get 3 "Heads" in a row. Once you hit 3 in a row, use `break` to return the total number of flips and assign it to a variable, then print that variable.

---

## Interview Questions

1. **Why is iterating over an array with a `for` loop faster than using a `while` loop with an index variable?**
2. **Why can a `loop` return a value, but a `while` loop cannot?**
3. **What is a loop label and what problem does it solve?**
4. **How do you iterate over a range of numbers in reverse?**

---

## Real-World Usage

Loop labels are incredibly useful in game development (e.g., exiting a nested `x`/`y` coordinate search loop instantly when an enemy is found) and in parsing algorithms. The infinite `loop` is the backbone of every web server (like Actix or Axum), constantly listening for new incoming HTTP requests without stopping.

---

## Preview of Tomorrow

Now that we can loop and branch, we need to organize our code so our `main` function doesn't become a 10,000-line mess. Tomorrow, in **Day 10: Functions**, we will explore how to pass data around, define parameters, and understand statements vs expressions in function bodies!
