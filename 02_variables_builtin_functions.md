<div align="center">
  <h1>30 Days Of Rust: Day 2 - Variables & Built-in Functions</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 1](01_introduction.md) | [Day 3 >>](03_operators.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to declare variables and why they are immutable by default.
- The concept of "Shadowing" and how it differs from mutability.
- The difference between Scalar and Compound data types.
- How memory is structured on the Stack vs the Heap (Introductory).
- Type inference vs explicit type annotation.

---

## Topics Covered

1. Variables and Immutability
2. The `mut` Keyword
3. Shadowing
4. Constants (`const`)
5. Data Types (Scalars: Integers, Floats, Booleans, Characters)
6. Introduction to the Stack

---

## Deep Explanation

### Variables and Immutability
In most programming languages (Python, JavaScript, C++), when you create a variable, you can change its value at any time. 
In Rust, variables are **immutable by default**. Once a value is bound to a variable name, you cannot change that value.

**Why does Rust do this?** 
Immutability provides safety and easy concurrency. If a value cannot change, you never have to worry about another part of your code (or another thread) modifying the data underneath you. It forces you to be explicit about your intentions.

### The `mut` Keyword
When you *do* want a variable to change, you must explicitly opt-in to mutability by adding the `mut` keyword. This acts as a signal to future readers of the code (and the compiler) that the state will change.

### Shadowing
Shadowing allows you to declare a new variable with the same name as a previous variable. The new variable "shadows" the old one. 
This is fundamentally different from `mut`. With `mut`, you change the *value* of an existing memory slot. With shadowing, you are creating a completely *new* memory slot and variable, which means you can even change the data type!

### Constants
Constants are values that are bound to a name and are *never* allowed to change. Unlike variables, you cannot use `mut` with constants, and their type must **always** be explicitly annotated. They are evaluated at compile time.

---

## Internal Working: The Stack Memory

To understand variables, you need a basic mental model of memory.
When you run a program, the OS gives it memory to use. Rust divides this into the **Stack** and the **Heap**. 

- **The Stack**: Fast, organized, and strictly Last-In, First-Out (LIFO). All data on the stack must have a **known, fixed size at compile time**. The primitive types we learn today (like `i32`, `bool`, `char`) are pushed onto the Stack. When a function finishes, all its Stack variables are instantly popped off and destroyed.
- **The Heap**: Used for data whose size might change or isn't known at compile time (like dynamic Strings). We will explore this deeply in Day 11.

---

## Visual Explanation

Let's visualize the difference between Mutability and Shadowing in Stack Memory.

- **Mutability (`mut x`)**: Replaces the value in the exact same physical memory address.
- **Shadowing (`let x`)**: Creates a completely new memory allocation, effectively hiding the old one until the new one goes out of scope.

### Mermaid Diagram: Shadowing vs Mutability

```mermaid
graph TD
    subgraph "Mutability (let mut y = 5; y = 10;)"
        MemY[Memory Address 0x02]
        Val5(Value: 5) -.->|Overwritten by| Val10(Value: 10)
        MemY --> Val10
    end

    subgraph "Shadowing (let x = 5; let x = 'A';)"
        MemX1[Memory Address 0x04] --> OldX(Value: 5)
        MemX2[Memory Address 0x08] --> NewX(Value: 'A')
        Note[Variable 'x' now points to 0x08. <br> 0x04 is hidden/shadowed.]
        OldX -.-> Note
        NewX -.-> Note
    end
```

---

## Code Examples

### 1. Immutability and Mutability

```rust
fn main() {
    // Immutable by default
    let x = 5;
    println!("The value of x is: {x}");
    
    // x = 6; // ERROR: cannot assign twice to immutable variable

    // Opting into mutability
    let mut y = 10;
    println!("The value of y is: {y}");
    y = 20; // This is perfectly fine
    println!("The new value of y is: {y}");
}
```

### 2. Shadowing (Changing Types)

Shadowing is incredibly useful when you want to perform a few transformations on a value but want to keep the same variable name.

```rust
fn main() {
    // 1. Declare x as a string
    let spaces = "   ";
    
    // 2. Shadow spaces with a completely new variable (an integer)
    let spaces = spaces.len(); 
    
    println!("There are {spaces} spaces."); // Prints 3
}
```
If we had used `let mut spaces = "   ";` and then tried `spaces = spaces.len();`, the compiler would throw an error because you cannot mutate a variable's *type*, only its *value*.

### 3. Scalar Data Types

Rust is a statically typed language, which means it must know the types of all variables at compile time. Usually, it can infer the type.

```rust
fn main() {
    // Integer (i32 is default - a 32-bit signed integer)
    let age: i32 = 25;
    
    // Float (f64 is default - double precision)
    let pi: f64 = 3.14159;
    
    // Boolean
    let is_rust_fun: bool = true;
    
    // Character (4 bytes, represents a Unicode Scalar Value, supports emojis!)
    let heart_eyed_cat = '😻';
    
    println!("Age: {}, Pi: {}, Fun: {}, Cat: {}", age, pi, is_rust_fun, heart_eyed_cat);
}
```

---

## Common Compiler Errors

### 1. Reassigning an Immutable Variable
```rust
let x = 5;
x = 10;
```
**Compiler Output:** `cannot assign twice to immutable variable 'x'`
**Why it happens:** You forgot `mut`.
**How to fix it:** Change to `let mut x = 5;`.

### 2. Type Mismatch in Mutation
```rust
let mut guess = "42";
guess = 42; 
```
**Compiler Output:** `expected &str, found integer`
**Why it happens:** Even if a variable is `mut`, its *type* is locked in at compile time. You cannot change a string variable into an integer variable using mutation.
**How to fix it:** Use shadowing (`let guess = 42;`) instead of mutation.

---

## Best Practices

- **Prefer Immutability**: Always start with `let`. Only add `mut` if the compiler complains or you know you need to change the value. This prevents subtle bugs.
- **Use Shadowing for Transformations**: If you are reading user input as a String and converting it to a number, use shadowing to reuse the name `guess` instead of creating `guess_str` and `guess_num`.
- **Constants**: Name constants in `SCREAMING_SNAKE_CASE` (e.g., `const MAX_POINTS: u32 = 100_000;`).

---

## Key Takeaways

- Variables in Rust are immutable by default to ensure safety.
- You can make variables mutable using `mut`.
- Shadowing (`let` over an existing name) creates a new variable, allowing type changes.
- Basic scalar types (`i32`, `f64`, `bool`, `char`) are stored on the Stack because their size is known at compile time.

---

## Mini Exercises

1. Create a variable `temperature` and set it to 30. Try to change it to 35 on the next line. Observe the compiler error. Fix it by making it mutable.
2. Create a constant called `SECONDS_IN_MINUTE` and set it to 60. Remember to annotate the type as `u32`.
3. Use shadowing to declare a variable `name` as a string (your name), and then shadow it on the next line to be the length of your name (an integer).

---

## Challenge Exercise

Write a program that defines an immutable variable `x = 5`. Inside a block `{ ... }`, shadow `x` to be `x * 2` and print it. After the block, print `x` again. What is the value of `x` at the end? Why?

*Hint: Shadowing is tied to scope!*

---

## Interview Questions

1. **Why does Rust make variables immutable by default?**
2. **What is the difference between a constant (`const`) and an immutable variable (`let`)?**
3. **What is the difference between shadowing a variable and mutating it?**
4. **Why can a character (`char`) in Rust represent an emoji? How many bytes does a `char` take?**

---

## Real-World Usage

Immutability by default is a concept heavily utilized in high-concurrency systems (like web servers or trading engines). When state cannot change, multiple threads can safely read the same variables without needing complex "Locks" or "Mutexes" to prevent data races. 

---

## Preview of Tomorrow

Today we learned how to store basic data. But how do we manipulate it? Tomorrow, in **Day 3: Operators**, we will cover arithmetic, logic, and how Rust prevents disastrous errors like integer overflow at compile time!
