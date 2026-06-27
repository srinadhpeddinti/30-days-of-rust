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
In most programming languages (Python, JavaScript, C++), when you create a variable, you can change its value at any time. In Rust, variables are **immutable by default**. Once a value is bound to a variable name, you cannot change that value.

**Why does Rust do this?** Immutability provides safety and easy concurrency. If a value cannot change, you never have to worry about another part of your code (or another thread) modifying the data underneath you. It forces you to be *explicit* about intent. Mutability is opt-in, not opt-out.

### The `mut` Keyword
When you *do* want a variable to change, you must explicitly opt-in by adding the `mut` keyword. This is a visible signal to future readers of the code (and the compiler) that this variable's state will change over time. **No surprises.**

### Shadowing
Shadowing allows you to declare a *new* variable with the same name as a previous one. The new variable **shadows** the old one — it completely replaces it in the current scope.

This is fundamentally different from `mut`:
- **`mut x`**: Changes the *value* stored in the existing memory slot. The type is locked.
- **`let x`** (shadowing): Creates a completely *new* memory slot and variable. You can even change the data type! The old slot becomes inaccessible (shadowed).

### Constants (`const`)
Constants are values bound to a name and **never** allowed to change. Key differences from `let`:

| Feature | `let` | `const` |
|:---|:---|:---|
| Default | Immutable | Always immutable |
| `mut` allowed | Yes | No |
| Type annotation | Optional (inferred) | Required |
| Where valid | Inside functions | Anywhere (global OK) |
| Evaluated | At runtime | At compile time |
| Naming | `snake_case` | `SCREAMING_SNAKE_CASE` |

### Rust's Scalar Data Types
Rust is statically typed — every variable's type must be known at compile time.

| Category | Types | Size | Notes |
|:---|:---|:---|:---|
| **Signed Integers** | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | 1–16 bytes | Default is `i32` |
| **Unsigned Integers** | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | 1–16 bytes | Cannot be negative |
| **Floats** | `f32`, `f64` | 4, 8 bytes | Default is `f64` (double precision) |
| **Boolean** | `bool` | 1 byte | `true` or `false` |
| **Character** | `char` | **4 bytes** | Unicode Scalar Value (supports emoji!) |

---

## Internal Working: The Stack Memory

When a function runs, the OS allocates a **Stack Frame** — a block of contiguous memory for all of that function's local variables. The Stack operates on a strict Last-In, First-Out (LIFO) model.

- **The Stack**: Extremely fast. All data must have a **known, fixed size at compile time**. The primitive types (`i32`, `bool`, `char`, `f64`) are pushed onto the Stack. When the function scope closes, the entire stack frame is instantly popped — O(1) cleanup.
- **The Heap**: A large shared pool for data whose size is *unknown* at compile time or can grow dynamically (like `String`, `Vec<T>`). Heap allocation involves finding a free block and is significantly slower. We explore this in detail on Day 11.

---

## Visual Explanation

### Diagram 1: Mutability vs Shadowing — What Actually Happens in Memory

```mermaid
---
config:
  theme: forest
  layout: elk
---
flowchart LR
    subgraph MutExample["Mutability: let mut y = 5; y = 10;"]
        direction TB
        M1["Stack Address 0x08
        ──────────────
        y : i32
        value = 5"]
        M2["Stack Address 0x08
        ──────────────
        y : i32
        value = 10"]
        M1 -->|"y = 10 overwrites in-place"| M2
    end

    subgraph ShadowExample["Shadowing: let x = 5; let x = 'A';"] 
        direction TB
        S1["Stack Address 0x04
        ──────────────
        x : i32
        value = 5  (hidden)"]
        S2["Stack Address 0x0C
        ──────────────
        x : char
        value = 'A'  (active)"]
        S1 -->|"new let x creates new slot"| S2
    end

    classDef active fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef hidden fill:#F2F3F4,stroke:#AEB6BF,stroke-width:2px,color:#aaa
    class M2,S2 active
    class S1 hidden
```

### Diagram 2: Rust Integer Type Hierarchy

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Integers["Integer Types"]
    Signed["Signed\n(can be negative)"]
    Unsigned["Unsigned\n(zero and positive only)"]

    Integers --> Signed
    Integers --> Unsigned

    Signed --> i8["i8\n-128 to 127"]
    Signed --> i16["i16\n-32,768 to 32,767"]
    Signed --> i32["i32 ← default\n-2.1B to 2.1B"]
    Signed --> i64["i64\n-9.2×10¹⁸ to 9.2×10¹⁸"]
    Signed --> i128["i128\nenormous range"]
    Signed --> isize["isize\npointer-sized"]

    Unsigned --> u8["u8\n0 to 255"]
    Unsigned --> u16["u16\n0 to 65,535"]
    Unsigned --> u32["u32\n0 to 4.3B"]
    Unsigned --> u64["u64\n0 to 18.4×10¹⁸"]
    Unsigned --> u128["u128\nenormous range"]
    Unsigned --> usize["usize\npointer-sized"]

    classDef signed fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef unsigned fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef root fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class Signed,i8,i16,i32,i64,i128,isize signed
    class Unsigned,u8,u16,u32,u64,u128,usize unsigned
    class Integers root
```

### Diagram 3: Stack Frame — How Variables Live in Memory

```mermaid
---
config:
  theme: forest
---
flowchart TB
    subgraph Program["Running Program"]
        subgraph Main["main() Stack Frame"]
            V1["x : i32 = 5\n  (4 bytes)"]
            V2["flag : bool = true\n  (1 byte)"]
            V3["pi : f64 = 3.14\n  (8 bytes)"]
            V4["letter : char = 'A'\n  (4 bytes)"]
        end
        V1 --> V2 --> V3 --> V4
        Drop["Scope closes: entire frame
        is instantly popped (O(1))"]
        V4 --> Drop
    end

    classDef frame fill:#EBF5FB,stroke:#2E86C1,stroke-width:2px
    classDef drop fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class V1,V2,V3,V4 frame
    class Drop drop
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
