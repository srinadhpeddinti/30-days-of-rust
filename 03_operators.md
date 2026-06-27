<div align="center">
  <h1>30 Days Of Rust: Day 3 - Operators</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 2](02_variables_builtin_functions.md) | [Day 4 >>](04_strings.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The standard Arithmetic, Assignment, Comparison, and Logical operators in Rust.
- Rust's stance on Increment/Decrement operators (and why `++` doesn't exist).
- The Range operator (`..` and `..=`) and its importance in iterators and slicing.
- How Rust prevents silent integer overflow at compile time and runtime.
- Operator precedence and how expressions are evaluated.

---

## Topics Covered

1. Arithmetic Operators (`+`, `-`, `*`, `/`, `%`)
2. Integer Overflow Protections
3. Assignment Operators (`=`, `+=`, `-=`, etc.)
4. Comparison Operators (`==`, `!=`, `<`, `>`, `<=`, `>=`)
5. Logical Operators (`&&`, `||`, `!`)
6. Bitwise Operators (`&`, `|`, `^`, `<<`, `>>`)
7. Range Operators (`..`, `..=`)

---

## Deep Explanation

### Arithmetic Operators & Overflow
Rust supports the standard mathematical operators. However, Rust is fundamentally designed to be safe. In many languages, if an 8-bit integer reaches `255` and you add `1`, it silently wraps around to `0` (Integer Overflow). This leads to massive security vulnerabilities and logic bugs.

**How Rust handles overflow:**
- **In Debug mode (`cargo run`)**: Rust includes checks for integer overflow. If an overflow occurs, the program **panics** (crashes safely) instead of calculating the wrong value.
- **In Release mode (`cargo run --release`)**: To maximize performance, Rust *does not* include these panic checks. Instead, it performs "two's complement wrapping" (255 + 1 becomes 0).

### The Missing Increment/Decrement Operators
If you are coming from C, Java, or JavaScript, you might be used to `x++` or `--y`. **Rust does not have these operators.**
Why? Because the difference between pre-increment (`++x`) and post-increment (`x++`) often causes confusing, hard-to-read bugs. Instead, Rust forces you to use the assignment operators: `x += 1`. This is unambiguous.

### The Range Operator
Rust has built-in syntax for generating ranges of numbers. This is extremely powerful for looping and slicing collections.
- `start..end`: Generates numbers from `start` up to, but **excluding**, `end`.
- `start..=end`: Generates numbers from `start` up to, and **including**, `end`.

---

## Internal Working: Expressions vs Statements

In Rust, almost everything is an **expression**. 
- A **Statement** performs an action but returns nothing (e.g., `let y = 6;`).
- An **Expression** evaluates to a resulting value (e.g., `5 + 6` evaluates to `11`).

Operators take expressions as inputs and return a new expression as output. This is why you can assign the result of a comparison directly to a variable: `let is_greater = 5 > 3;`.

---

## Visual Explanation

Let's visualize how Rust prevents integer overflow panics using a state diagram. This shows what happens internally when an 8-bit unsigned integer (`u8`) tries to exceed its maximum value (255).

### Mermaid Diagram: Integer Overflow Handling

```mermaid
stateDiagram-v2
    [*] --> Value254: let mut x: u8 = 254;
    Value254 --> Value255: x += 1;
    
    state "Value is 255 (Max limit)" as Value255
    
    Value255 --> DebugMode: x += 1 (Debug Build)
    Value255 --> ReleaseMode: x += 1 (Release Build)
    
    DebugMode --> Panic: Overflow Detected!
    state Panic {
        [*] --> Crash
        note right of Crash: Program exits safely to prevent bugs
    }
    
    ReleaseMode --> Wrap: Silent Wraparound
    state Wrap {
        [*] --> Value0
        note right of Value0: x becomes 0 (Two's complement wrapping)
    }
```

---

## Code Examples

### 1. Arithmetic and Assignment

```rust
fn main() {
    let a = 10;
    let b = 3;

    // Arithmetic
    println!("Addition: {}", a + b);       // 13
    println!("Subtraction: {}", a - b);    // 7
    println!("Multiplication: {}", a * b); // 30
    println!("Division: {}", a / b);       // 3 (Integer division truncates the decimal)
    println!("Remainder: {}", a % b);      // 1

    // Assignment (requires mut)
    let mut counter = 0;
    counter += 1; // Unambiguous equivalent of counter++
    println!("Counter: {}", counter);
}
```

### 2. Logical and Comparison

```rust
fn main() {
    let age = 25;
    let has_license = true;

    let is_adult = age >= 18; // Evaluates to true
    
    // Logical AND (&&), OR (||), NOT (!)
    let can_rent_car = is_adult && has_license;
    
    // Rust guarantees short-circuiting!
    // If is_adult was false, has_license would never be evaluated.
    println!("Can rent car? {}", can_rent_car);
}
```

### 3. The Range Operator

```rust
fn main() {
    // We will cover loops in Day 9, but ranges are operators!
    let exclusive = 1..5;   // Contains 1, 2, 3, 4
    let inclusive = 1..=5;  // Contains 1, 2, 3, 4, 5
    
    // Checking if a range contains a number
    println!("Does 1..5 contain 5? {}", exclusive.contains(&5)); // false
    println!("Does 1..=5 contain 5? {}", inclusive.contains(&5)); // true
}
```

---

## Common Compiler Errors

### 1. Mismatched Types in Arithmetic
```rust
let x = 5.0; // f64
let y = 10;  // i32
let z = x + y; 
```
**Compiler Output:** `cannot add {integer} to {float}`
**Why it happens:** Rust does not automatically implicitly convert types (type coercion) for arithmetic because it can lead to precision loss.
**How to fix it:** Explicitly cast one of the types using the `as` keyword: `let z = x + (y as f64);`.

---

## Best Practices

- **Explicit Casting**: Always use `as` to explicitly cast numbers when doing arithmetic between different types. It makes your intention clear.
- **Checked Math**: If you are writing software where integer overflow is a possibility (like calculating cryptography or financial data), use Rust's built-in checked methods instead of standard operators: `x.checked_add(y)`. This returns an `Option` instead of panicking.

---

## Key Takeaways

- Rust includes standard operators but omits `++` and `--` for clarity.
- Arithmetic between different data types requires explicit casting using `as`.
- Integer overflow panics in Debug mode to protect you from bugs.
- Ranges (`..` and `..=`) are built-in operators that generate sequences.

---

## Mini Exercises

1. Create a variable `base` and `height` of a triangle. Calculate the `area` (`0.5 * base * height`). Ensure you cast types correctly if mixing integers and floats!
2. Write a boolean expression using logical operators that evaluates to `true` if a number is between 10 and 20 (inclusive), but is NOT 15.
3. Try to add an `i32` and an `i64`. Read the compiler error, then fix it using the `as` keyword.

---

## Challenge Exercise

In debug mode, try to intentionally cause an integer overflow by declaring `let mut max: u8 = 255;` and then adding `1` to it. Watch the program crash. 
Next, fix it by using the `.wrapping_add(1)` method instead of the `+` operator. Print the result. What is it?

---

## Interview Questions

1. **Why does Rust not have `++` and `--` operators?**
2. **What happens if an integer overflows in a Release build vs a Debug build?**
3. **What is the difference between `..` and `..=`?**
4. **Why does Rust refuse to add an `f32` to an `i32` without explicit casting?**

---

## Real-World Usage

The strictness of Rust's operators is critical in aerospace and systems programming. The famous Ariane 5 rocket explosion in 1996 was caused by a silent integer overflow when converting a 64-bit float to a 16-bit integer. If written in Rust (and compiled correctly or using checked arithmetic), the compiler or the runtime would have caught this error before disaster struck.

---

## Preview of Tomorrow

Today we crunched numbers and booleans. Tomorrow, in **Day 4: Strings**, we will dive into text. You will discover why Rust has two different types of strings (`&str` and `String`) and get your first taste of the difference between Stack memory and Heap memory!
