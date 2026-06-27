<div align="center">
  <h1>30 Days Of Rust: Day 10 - Functions</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 9](09_loops.md) | [Day 11 >>](11_ownership.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to declare and call functions in Rust.
- The strict typing requirements for function parameters and return values.
- The critical difference between Statements and Expressions.
- How implicit returns work (omitting the semicolon).
- How the Call Stack operates in memory during function execution.

---

## Topics Covered

1. Defining Functions (`fn`)
2. Parameters and Arguments
3. Return Values (`->`)
4. Statements vs Expressions
5. Implicit vs Explicit Returns
6. The Call Stack

---

## Deep Explanation

### Functions
Functions are prevalent in Rust code. The `main` function is the entry point of many programs. You've also seen the `fn` keyword, which allows you to declare new functions. Rust code uses *snake_case* as the conventional style for function and variable names, where all letters are lowercase and underscores separate words.

### Parameters and Strict Typing
In dynamically typed languages (like Python or JS), you can define a function `def add(x, y):` without specifying what `x` and `y` are. 
In Rust, **you must declare the type of every parameter**. This is a deliberate design choice. Requiring type annotations in function definitions means the compiler almost never needs you to use them elsewhere in the code to figure out what type you mean.

### Statements vs Expressions
Rust is an **expression-based** language. This is a profound difference from C or Java.
- **Statements** are instructions that perform some action and do not return a value. (e.g., `let y = 6;`).
- **Expressions** evaluate to a resulting value. (e.g., `5 + 6`, or calling a function).

Blocks of code `{}` are expressions! The value of a block is the value of its final expression, *if* that expression does not end with a semicolon.

### Implicit Returns
Because blocks are expressions, a function evaluates to the value of its final expression. You can return early using the `return` keyword, but idiomatic Rust usually omits `return` at the end of a function by simply leaving off the semicolon on the final line.

---

## Internal Working: The Call Stack

When a function is called, the OS creates a new "Stack Frame" on top of the Stack memory. 
This frame contains:
1. The arguments passed to the function.
2. The local variables declared inside the function.
3. The "Return Address" (so the CPU knows where to go back to when the function finishes).

When the function ends, the entire Stack Frame is popped off instantly. All local variables (like standard strings or integers) go out of scope and are deleted. This fast cleanup is why stack memory is incredibly efficient.

---

## Visual Explanation

### Diagram 1: Function Call Stack Frames

```mermaid
---
config:
  theme: forest
---
flowchart TB
    subgraph Main["main() stack frame"]
        M1["x: i32 = 5"]
        M2["result: i32 = ?"]
    end
    subgraph Add["add(5, 3) stack frame"]
        A1["a: i32 = 5"]
        A2["b: i32 = 3"]
        A3["return 8"]
    end

    M1 -->|"add(x, 3)"| Add
    A3 -->|"returns 8"| M2
    Add -->|"frame popped"| Main

    classDef frame fill:#EBF5FB,stroke:#2E86C1,stroke-width:2px
    class M1,M2,A1,A2,A3 frame
```

### Diagram 2: Function Concepts in Rust

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph Concepts["Rust Function Concepts"]
        Diverge["Diverging Functions
        fn crash() -> !
        Never returns (panic or infinite loop)"]
        Early["Early Return
        return value; or last_expr"]
        Higher["Higher-Order Functions
        fn apply(f: fn(i32)->i32, x: i32)
        Functions as arguments or return values"]
    end

    classDef concept fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    class Diverge,Early,Higher concept
```


---

## Code Examples

### 1. Defining a Function with Parameters

```rust
fn main() {
    println!("Hello, world!");
    
    // Calling our custom function
    print_labeled_measurement(5, 'h');
}

// Parameters MUST have type annotations
fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {}{}", value, unit_label);
}
```

### 2. Returning Values (Implicit Return)

```rust
fn five() -> i32 {
    5 // Note: No semicolon here! This is an expression.
}

fn add_one(x: i32) -> i32 {
    x + 1 // Implicit return
}

fn main() {
    let x = five();
    let y = add_one(x);
    println!("The value of y is: {}", y); // Prints 6
}
```

### 3. Block Expressions

You don't even need a function to create a new scope and return a value. You can use a block directly in a `let` statement!

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1 // No semicolon! This block evaluates to 4.
    };
    
    println!("The value of y is: {}", y); // Prints 4
}
```

---

## Common Compiler Errors

### 1. Accidental Semicolon on Return
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b;
}
```
**Compiler Output:** `expected i32, found ()`
**Why it happens:** By adding the semicolon `;`, you turned the expression `a + b` into a Statement. Statements do not return values; they return the "Unit Type" `()`. But your function signature promises to return an `i32`.
**How to fix it:** Remove the semicolon on `a + b;` or write `return a + b;`.

---

## Best Practices

- **Use Implicit Returns**: Avoid writing `return x;` at the end of a function. Writing `x` (without a semicolon) is the idiomatic Rust way. Use the `return` keyword only when you need to return *early* from a function (like inside an `if` statement).
- **Keep Functions Small**: If your function is doing three different things, break it down into three smaller functions. Rust's strict typing makes refactoring incredibly safe and easy.

---

## Key Takeaways

- Functions are declared with `fn` and use *snake_case*.
- Parameter types and Return types must be explicitly declared.
- Adding a semicolon turns an Expression (returns a value) into a Statement (returns `()`).
- The Call Stack manages function memory, instantly cleaning up local variables when the function returns.

---

## Mini Exercises

1. Write a function called `multiply` that takes two `f64` parameters and returns an `f64`.
2. Write a function called `is_even` that takes an `i32` and returns a `bool`.
3. Inside `main`, call `is_even` inside an `if` condition and print a message based on the result.

---

## Challenge Exercise

Write a function called `fibonacci` that takes an `n: u32` and returns the `nth` Fibonacci number. 
Use a loop or recursion. (e.g., `fibonacci(0) = 0`, `fibonacci(1) = 1`, `fibonacci(5) = 5`).
Call it from `main` and print the 10th Fibonacci number.

---

## Interview Questions

1. **Why does Rust force you to declare parameter types if it has Type Inference?**
2. **Explain the difference between a Statement and an Expression in Rust.**
3. **What happens in memory (the Call Stack) when a function finishes executing?**
4. **Why does adding a semicolon to the last line of a function sometimes cause a compile error?**

---

## Real-World Usage

The strict parameter typing and implicit return mechanics are core to writing functional-style Rust. You will see these patterns everywhere, particularly in Iterator chains, Closures (Day 17), and Web Framework Handlers (Day 27). Clean, expression-based functions make your code look like a mathematical proof.

---

## Preview of Tomorrow

You've completed Phase 1: Rust Foundations! You now know the basics of the syntax. 
Tomorrow begins **Phase 2: Intermediate Rust**. We will tackle the hardest, most infamous, and most brilliant feature of Rust: **Ownership and Borrowing** (Day 11). Get ready, this is what makes Rust, Rust!
