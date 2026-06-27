<div align="center">
  <h1>30 Days Of Rust: Day 13 - Enums and Pattern Matching</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 12](12_structs.md) | [Day 14 >>](14_option_result.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How Enums in Rust differ significantly from Enums in C or Java.
- How to embed data directly inside Enum variants.
- The `match` control flow operator and why it is superior to `if-else`.
- How the compiler ensures Exhaustiveness in pattern matching.
- The `if let` syntax for concise matching.

---

## Topics Covered

1. Defining Enums (Enumerations)
2. Enums with Embedded Data
3. The `match` Operator
4. Exhaustive Matching and the `_` Placeholder
5. `if let` Syntax

---

## Deep Explanation

### Enums in Rust (Algebraic Data Types)
In languages like C or C#, an Enum is just a list of integers with names (e.g., `Red = 0`, `Green = 1`). 
In Rust, Enums are vastly more powerful. They represent a type that can be one of several variants, and crucially, **each variant can hold different types and amounts of data**.
This is known in computer science as an *Algebraic Data Type*.

If a Struct represents an **AND** relationship (`User` has a `name` AND an `email`), an Enum represents an **OR** relationship (`Message` is EITHER a `Quit` OR a `Write(String)` OR a `Move {x, y}`).

### The `match` Operator
`match` is Rust's incredibly powerful version of the `switch` statement. It allows you to compare a value against a series of patterns and execute code based on which pattern matches. 
Unlike `switch` in C, `match` in Rust:
1. Does not require `break` statements (no fall-through bugs).
2. Can bind to the data hidden inside the Enum variant.
3. Is an **Expression**, meaning it can return a value!

### Exhaustiveness
Rust requires `match` statements to be **exhaustive**. You must explicitly handle every single possible variant of the Enum. If you add a new variant to your Enum later, the compiler will refuse to compile until you update every `match` statement that uses it. This completely eliminates a huge class of runtime bugs.

---

## Internal Working: Enum Memory Layout

How does Rust store an Enum if different variants have different sizes? (e.g., one variant holds nothing, another holds a 24-byte `String`).
Rust allocates enough memory on the Stack for the **largest** variant, plus a small "Tag" (usually 1 byte) to keep track of which variant is currently active. 
When you use a `match` statement, the compiler generates Assembly code that checks this Tag, and instantly jumps to the correct branch of code.

---

## Visual Explanation

### Diagram 1: Enum Memory Layout (Tagged Union)

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Memory["Enum in Memory"]
        Tag["Tag (discriminant)
        Identifies which variant"]
        Data["Data union
        Size = largest variant
        with alignment padding"]
    end

    subgraph Variants["Message Enum Variants"]
        Q["Quit -- tag=0, no data"]
        M["Move x y -- tag=1, 8 bytes"]
        W["Write(String) -- tag=2, 24 bytes"]
        C["ChangeColor(u8,u8,u8) -- tag=3"]
    end

    Memory -.- Q & M & W & C

    Note["All variants share the SAME memory slot
    Size = Tag + size of largest variant"]
    Memory -.-> Note

    classDef var fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef mem fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class Q,M,W,C var
    class Tag,Data mem
```

### Diagram 2: Pattern Matching Exhaustiveness

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Match["match message"]
    Q2["Quit -> quit_game()"]
    M2["Move x y -> move_player(x,y)"]
    W2["Write(text) -> print(text)"]
    C2["ChangeColor(r,g,b) -> set_color()"]
    Other["_ -> default fallback"]

    Match --> Q2 & M2 & W2 & C2 & Other

    Compiler["Compiler ensures ALL variants covered
    Missing arm = compile error!"]
    Match -.-> Compiler

    classDef arm fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef comp fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class Q2,M2,W2,C2,Other arm
    class Compiler comp
```


---

## Code Examples

### 1. Basic Enums and Enums with Data

```rust
// A basic enum
enum IpAddrKind {
    V4,
    V6,
}

// An enum where variants hold data!
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },    // Anonymous struct
    Write(String),              // Holds a single String
    ChangeColor(i32, i32, i32), // Holds three integers
}

fn main() {
    let four = IpAddrKind::V4;
    let msg = Message::Write(String::from("hello"));
}
```

### 2. The `match` Control Flow Operator

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    // match is an expression returning a u8!
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        },
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    let my_coin = Coin::Penny;
    println!("Value: {}", value_in_cents(my_coin));
}
```

### 3. Extracting Data with `match`

```rust
enum Message {
    Quit,
    Write(String),
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quitting..."),
        // The variable 'text' binds to the String inside the enum
        Message::Write(text) => println!("Text message: {}", text),
    }
}

fn main() {
    let msg = Message::Write(String::from("Hello Rust!"));
    process_message(msg);
}
```

### 4. The Catch-all `_` and `if let`

If you only care about ONE variant, writing a `match` with a catch-all `_` is tedious. Use `if let` instead.

```rust
fn main() {
    let some_u8_value = 3u8;

    // Verbose match
    match some_u8_value {
        1 => println!("one"),
        3 => println!("three"),
        _ => (), // Do nothing for all other numbers
    }

    // Concise 'if let' (Does exactly the same thing!)
    if let 3 = some_u8_value {
        println!("three");
    }
}
```

---

## Common Compiler Errors

### 1. Non-Exhaustive Match
```rust
let coin = Coin::Penny;
match coin {
    Coin::Penny => 1,
    Coin::Nickel => 5,
    // ERROR: `Coin::Dime` and `Coin::Quarter` not covered
}
```
**Why it happens:** Rust forces you to handle every possible case. If it didn't, the program would panic at runtime if it encountered a `Dime`.
**How to fix it:** Add the missing arms, or use a catch-all arm: `_ => 0,`.

---

## Best Practices

- **Avoid Catch-alls (`_`) if possible**: When matching on custom Enums, it is usually better to explicitly list every variant. That way, if you add a new variant to the Enum 6 months later, the compiler will point out every `match` statement you need to update! If you use `_`, it will silently fall through.
- **Use `if let` for single matches**: If your `match` statement has one arm doing work and the other arm being `_ => ()`, rewrite it using `if let` for cleaner code.

---

## Key Takeaways

- Enums allow you to define a type by enumerating its possible variants.
- Enum variants can embed heterogeneous data directly inside them.
- `match` is an exhaustive control flow operator that can extract data from enums.
- `if let` is syntactic sugar for a `match` that only cares about one pattern.

---

## Mini Exercises

1. Define an Enum called `TrafficLight` with `Red`, `Yellow`, and `Green`.
2. Write a function `time_to_wait` that takes a `TrafficLight` and uses a `match` expression to return an integer (e.g., Red = 60, Yellow = 5, Green = 0).
3. Add a variant to your enum: `Broken(String)` which holds a reason. Update your match statement to handle it, printing the reason.

---

## Challenge Exercise

Create an enum `Shape` with two variants: `Circle(f64)` (holds radius) and `Rectangle(f64, f64)` (holds width and height).
Write an `impl` block for `Shape` containing a method `area(&self) -> f64`. Use a `match` statement inside the method to calculate the area based on which shape it is.

---

## Interview Questions

1. **How do Rust Enums differ from Enums in C?**
2. **What does it mean that a `match` statement must be "exhaustive"?**
3. **If you have a 3-variant Enum, and you only care if the value is Variant A, what is the most idiomatic syntax to use?**
4. **How does Rust know which variant an Enum is at runtime?**

---

## Real-World Usage

Enums with embedded data are the foundation of error handling in Rust (which we learn tomorrow). They are also heavily used in web servers to define routes (e.g., `Route::GetUsers`, `Route::PostUser(User)`), and in parsers to define Abstract Syntax Tree nodes.

---

## Preview of Tomorrow

You might have noticed Rust doesn't have `null` or `nil`. So what happens when a function fails to find a value? Tomorrow, in **Day 14: Option and Result**, we will learn how Rust uses Enums to completely eliminate the infamous "Null Reference Exception"!
