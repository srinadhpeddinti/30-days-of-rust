<div align="center">
  <h1>30 Days Of Rust: Day 4 - Strings</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 3](03_operators.md) | [Day 5 >>](05_vectors.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The fundamental difference between a String Slice (`&str`) and an Owned String (`String`).
- How string data is stored in memory (Binary vs Stack vs Heap).
- Why indexing into a string (e.g., `s[0]`) is not allowed in Rust.
- How to convert between different string types.
- Common string manipulation methods.

---

## Topics Covered

1. The Two String Types: `&str` and `String`
2. Memory Allocation: The Stack, the Heap, and the Binary
3. String Concatenation and Formatting
4. Why Strings Can't Be Indexed
5. Iterating over Strings (Chars vs Bytes)

---

## Deep Explanation

### The Tale of Two Strings
Strings in Rust are notoriously confusing for beginners coming from Python or JavaScript, where a single `str` type handles everything. In Rust, memory is explicit, which leads to two primary string types:

| Feature | `&str` (String Slice) | `String` (Owned String) |
|:---|:---|:---|
| **Storage** | Points to binary or heap memory | Allocated on the Heap |
| **Ownership** | Borrowed (reference) | Owned |
| **Mutability** | Immutable | Mutable (with `mut`) |
| **Size** | Fixed (slice of existing memory) | Dynamic (can grow) |
| **Creation** | `let s = "hello";` | `let s = String::from("hello");` |
| **Use case** | Reading text, function parameters | Building/modifying text at runtime |

1. **`&str` (String Slice)**:
   - Fast, fixed-size, and immutable. It is a *reference* (pointer + length) to a sequence of UTF-8 bytes somewhere in memory.
   - String literals (e.g., `let name = "Alice";`) are of type `&'static str`. The text `"Alice"` is hardcoded directly into the compiled executable binary in a read-only section. They live for the entire program.

2. **`String`**:
   - Growable, mutable, and **owned**. Allocated on the Heap at runtime.
   - Internally, `String` is a wrapper around `Vec<u8>` that guarantees valid UTF-8 encoding.
   - If you need to append text, accept user input, or generate a string dynamically, you must use `String`.

### Why Strings Can't Be Indexed
In Python or C, you can grab the first character of a string with `s[0]`. **Rust forbids this entirely.**

Why? Because Rust strings are **UTF-8 encoded**. In UTF-8:
- An English letter takes **1 byte** (`'a'` = `0x61`)
- A Hindi or Arabic letter can take **2-3 bytes**
- An emoji can take **4 bytes** (`'😀'` = `0xF0 0x9F 0x98 0x80`)

If Rust allowed `s[0]`, it might return the *first byte* of a multi-byte character — which is meaningless and represents invalid text. Instead, Rust forces you to be specific:
- `s.bytes()` → iterate over raw bytes (`u8`)
- `s.chars()` → iterate over Unicode Scalar Values (`char`)

---

## Internal Working: String Memory Layout

A `String` stores **three values on the Stack** and the actual text **on the Heap**:
1. A **Pointer** (`ptr`) → memory address of the first byte on the Heap
2. A **Length** (`len`) → number of bytes currently used
3. A **Capacity** (`cap`) → total bytes allocated (may be larger than len)

A `&str` stores only a **Pointer** and a **Length** on the Stack. No capacity, because it cannot grow.

---

## Visual Explanation

### Diagram 1: `String` vs `&str` Memory Architecture

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Stack["Stack Frame"]
        direction TB
        Str["String s
        ─────────────────
        ptr  →  (Heap addr)
        len  =  5
        cap  =  10"]

        StrLit["&str literal
        ─────────────────
        ptr  →  (Binary addr)
        len  =  5"]
    end

    subgraph Heap["Heap (runtime allocation)"]
        HD["[0] h
        [1] e
        [2] l
        [3] l
        [4] o
        [5-9] (unused capacity)"]
    end

    subgraph Binary["Compiled Binary (read-only)"]
        BD["[0] w
        [1] o
        [2] r
        [3] l
        [4] d"]
    end

    Str -->|"ptr (owns this memory)"| HD
    StrLit -->|"ptr (just views this)"| BD

    classDef owned fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef borrowed fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef heap fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef binary fill:#F5EEF8,stroke:#7D3C98,stroke-width:2px
    class Str owned
    class StrLit borrowed
    class HD heap
    class BD binary
```

### Diagram 2: UTF-8 Encoding — Why Indexing Is Forbidden

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph UTF8["UTF-8 Byte Representation"]
        direction TB
        E["'hello' (5 bytes)"]
        H["byte[0] = 0x68 'h'"]
        EL["byte[1] = 0x65 'e'"]
        L1["byte[2] = 0x6C 'l'"]
        L2["byte[3] = 0x6C 'l'"]
        O["byte[4] = 0x6F 'o'"]
        E --> H & EL & L1 & L2 & O
    end

    subgraph Emoji["'😀' (4 bytes — 1 char!)"]
        direction TB
        EM["'😀'"]
        B0["byte[0] = 0xF0"]
        B1["byte[1] = 0x9F"]
        B2["byte[2] = 0x98"]
        B3["byte[3] = 0x80"]
        EM --> B0 & B1 & B2 & B3
        Warn["❌ s[0] = 0xF0 is NOT '😀'
        It's INVALID if read alone!"]
        B0 --> Warn
    end

    classDef safe fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef danger fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class H,EL,L1,L2,O safe
    class B0,B1,B2,B3,Warn danger
```

### Diagram 3: String Growth — Capacity vs Length

```mermaid
---
config:
  theme: forest
---
flowchart TB
    S1["String::from('hi')
    len=2, cap=2"]
    S2["s.push_str(' world')
    len=8, cap=8 (reallocated!)"]
    S3["s.push('!')
    len=9, cap=16 (doubled cap)"]

    S1 -->|"heap realloc needed (len > cap)"| S2
    S2 -->|"still within cap"| S3

    note1["Rust doubles capacity
    on realloc to amortize
    allocation cost"]
    S3 -.-> note1

    classDef state fill:#EBF5FB,stroke:#2E86C1,stroke-width:2px
    classDef note fill:#FEF9E7,stroke:#D4AC0D,stroke-width:2px
    class S1,S2,S3 state
    class note1 note
```

---

## Code Examples

### 1. Creating and Converting Strings

```rust
fn main() {
    // This is a string slice (&str) - hardcoded in the binary
    let greeting_slice = "Hello"; 

    // Converting &str to a heap-allocated String
    let mut greeting = greeting_slice.to_string();
    
    // Another way to create a String
    let mut name = String::from("Rustacean");
    
    // Appending to a String
    greeting.push_str(", ");
    greeting.push_str(&name); // Note: push_str takes a &str
    greeting.push('!');       // push appends a single char
    
    println!("{}", greeting); // Prints: Hello, Rustacean!
}
```

### 2. Concatenation and the `format!` Macro

```rust
fn main() {
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    
    // Using the + operator (Takes ownership of s1, borrows s2)
    let s3 = s1 + &s2; 
    // println!("{}", s1); // ERROR: s1 has been moved and can no longer be used!
    
    // Using format! (Better for combining multiple strings, doesn't take ownership)
    let s4 = String::from("tic");
    let s5 = String::from("tac");
    let s6 = String::from("toe");
    
    let game = format!("{}-{}-{}", s4, s5, s6); // game is a String
    println!("{}", game); // s4, s5, s6 are still valid here!
}
```

### 3. Iterating over Strings Safely

Since we can't use `s[0]`, how do we get characters?

```rust
fn main() {
    let hindi = "नमस्ते";
    
    // Iterate over Unicode characters (what humans see)
    for c in hindi.chars() {
        println!("{}", c);
    }
    
    // Iterate over raw bytes (what the computer sees)
    for b in hindi.bytes() {
        println!("{}", b);
    }
}
```

---

## Common Compiler Errors

### 1. Indexing a String
```rust
let s = String::from("hello");
let letter = s[0];
```
**Compiler Output:** `the type 'String' cannot be indexed by '{integer}'`
**Why it happens:** Rust refuses to guess if you meant the 0th byte or the 0th UTF-8 character.
**How to fix it:** If you want the first character, use an iterator: `let letter = s.chars().nth(0).unwrap();`.

### 2. Concatenation Ownership
```rust
let s1 = String::from("a");
let s2 = String::from("b");
let s3 = s1 + s2;
```
**Compiler Output:** `expected &str, found struct String`
**Why it happens:** The `+` operator in Rust is defined as `fn add(self, s: &str) -> String`. It takes ownership of the left side, but expects a *reference* on the right side.
**How to fix it:** Change it to `let s3 = s1 + &s2;`.

---

## Best Practices

- **Use `&str` in Function Arguments**: If you are writing a function that accepts text but doesn't need to own or modify it, always accept `&str` (e.g., `fn print_name(name: &str)`). This allows users to pass both `&str` and `&String` (via deref coercion).
- **Use `format!` for Complex Joins**: Don't chain multiple `+` operators together; it is hard to read and messes with ownership. Use the `format!` macro instead.

---

## Key Takeaways

- `&str` is a fast, immutable reference to string data.
- `String` is a growable, mutable, heap-allocated data structure.
- Rust strings are UTF-8 encoded, which is why you cannot use standard array indexing (`s[0]`) on them.
- `+` takes ownership of the left string and borrows the right string.

---

## Mini Exercises

1. Create a `String` from the literal "Rust".
2. Append the text " is awesome!" to that string using `.push_str()`.
3. Create two new variables holding `String`s, and concatenate them using the `format!` macro. Print the result.

---

## Challenge Exercise

Create a string containing the text "🦀 Rust!". Use `.len()` to print the length of the string in bytes. Then, use `.chars().count()` to print the number of characters. 
Why are the two numbers different? (Hint: The crab emoji takes up more than 1 byte!).

---

## Interview Questions

1. **What is the difference between `&str` and `String`?**
2. **Why does Rust prevent you from doing `my_string[0]`?**
3. **When you do `let s3 = s1 + &s2`, why can you no longer use `s1`?**
4. **How are string literals like `"Hello"` stored in memory?**

---

## Real-World Usage

Because Rust handles UTF-8 natively and safely at a fundamental level, it is heavily used for building text parsers, web servers (parsing HTTP headers), and JSON serialization tools (like `serde`). It prevents the infamous "buffer overflow" hacks that occur in C when parsing unexpected text.

---

## Preview of Tomorrow

Today we saw our first Heap-allocated data structure: `String`. A `String` is basically a dynamic array of bytes. Tomorrow, in **Day 5: Vectors**, we will learn how to create dynamic arrays of *any* type!
