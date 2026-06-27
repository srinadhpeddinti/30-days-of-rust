<div align="center">
  <h1>30 Days Of Rust: Day 8 - Conditionals</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 7](07_hashmaps_sets.md) | [Day 9 >>](09_loops.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to use `if`, `else if`, and `else` to control program flow.
- Why Rust conditions **must** be explicit booleans.
- The difference between Statements and Expressions in the context of control flow.
- How to use `if` as an expression in a `let` statement (Rust's version of a ternary operator).

---

## Topics Covered

1. Basic `if` Statements
2. `else` and `else if` Branching
3. Strict Boolean Requirements (No "Truthy/Falsy" values)
4. Using `if` in a `let` Statement
5. Block Scope and Return Values

---

## Deep Explanation

### Conditionals
Conditionals allow your program to make decisions. If a certain condition evaluates to `true`, the program executes one block of code. If it evaluates to `false`, it executes another (or skips the block entirely).

### Strict Booleans
In languages like JavaScript, Python, or C, you can write something like `if (x) { ... }`. If `x` is `0`, `null`, or an empty string, the language treats it as "Falsy". If it's a non-zero number, it's "Truthy".

**Rust does NOT allow this.**
In Rust, the condition provided to an `if` statement **must** be explicitly of type `bool`. Rust will never implicitly convert a number to a boolean. 

**Why?** Implicit conversions cause countless subtle bugs. Is an empty array true or false? Is `"0"` true or false? In Rust, you never have to guess. You must explicitly write `if number != 0`. This makes the code predictable.

### `if` is an Expression!
This is a game-changer. In many languages, `if` is a *Statement* (it does something). In Rust, `if` is an *Expression* (it evaluates to a value). 
This means you can assign the result of an `if` block directly to a variable. This completely removes the need for the ternary operator (`condition ? true_val : false_val`) found in C-like languages.

---

## Internal Working: Branching at the Machine Level

When the compiler translates an `if` statement into machine code (Assembly), it creates **Branches** and **Jumps**. 
The CPU evaluates a condition. If it is true, it continues execution. If it is false, the CPU performs a "Jump" to a completely different memory address where the `else` code lives.
Because Jumping can slow down the CPU (interrupting its pipeline), modern CPUs use "Branch Prediction" to guess which way the `if` statement will go before it even evaluates it!

---

## Visual Explanation

### Diagram 1: if-else Decision Flow

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Start(["start"])
    C1{"score >= 90?"}
    C2{"score >= 70?"}
    C3{"score >= 50?"}
    GA["Grade: A"]
    GB["Grade: B"]
    GC["Grade: C"]
    GF["Grade: F"]

    Start --> C1
    C1 -->|Yes| GA
    C1 -->|No| C2
    C2 -->|Yes| GB
    C2 -->|No| C3
    C3 -->|Yes| GC
    C3 -->|No| GF

    classDef pass fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef fail fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class GA,GB,GC pass
    class GF fail
```

### Diagram 2: match vs if let

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph IfLet["if let -- single pattern"]
        IL["if let Some(x) = value {
        use x
        } else { handle None }"]
        ILN["Simple for one pattern"]
    end
    subgraph Match["match -- exhaustive"]
        MA["match value {
        Some(x) => ...,
        None => ...,
        }"]
        MAN["Compiler ensures ALL cases covered"]
    end

    classDef iflet fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef match fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class IL,ILN iflet
    class MA,MAN match
```


---
config:
  theme: neutral
---
flowchart TD
    Start(["start"])
    C1{"score >= 90?"}
    C2{"score >= 70?"}
    C3{"score >= 50?"}
    A["Grade: A"]
    B["Grade: B"]
    C["Grade: C"]
    F["Grade: F"]

    Start --> C1
    C1 -->|Yes| A
    C1 -->|No| C2
    C2 -->|Yes| B
    C2 -->|No| C3
    C3 -->|Yes| C
    C3 -->|No| F

    classDef pass fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef fail fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class A,B,C pass
    class F fail
```

### Diagram 2: `if let` vs `match` — Pattern Matching Power

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph IfLet["if let — single pattern"]
        IL["if let Some(x) = value {
        // use x
        }
        else { /* handle None */ }"]
        ILN["Simple, concise
        Use for one pattern"]
    end
    subgraph Match["match — exhaustive"]
        MA["match value {
        Some(x) => ...,
        None    => ...,
        }"]
        MAN["Exhaustive — compiler
        ensures ALL cases covered"]
    end

    classDef iflet fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef match fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class IL,ILN iflet
    class MA,MAN match
```


---

## Code Examples

### 1. Standard If / Else If / Else

```rust
fn main() {
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3"); // This branch will execute
    } else if number % 2 == 0 {
        println!("number is divisible by 2"); // Skipped! Rust exits after first true branch.
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
```

### 2. The Strict Boolean Rule

```rust
fn main() {
    let number = 3;

    // ERROR: expected `bool`, found integer
    // if number {
    //     println!("Number was three");
    // }
    
    // Correct way:
    if number != 0 {
        println!("Number was something other than zero");
    }
}
```

### 3. Using `if` in a `let` Statement

Because blocks in Rust evaluate to the last expression (if there is no semicolon), we can return values directly out of the `if` branches.

```rust
fn main() {
    let condition = true;
    
    // Notice how the block values (5 and 6) do NOT have semicolons!
    // They are expressions being returned.
    let number = if condition { 
        5 
    } else { 
        6 
    };

    println!("The value of number is: {}", number); // Prints 5
}
```

---

## Common Compiler Errors

### 1. Incompatible Types in `if let` Branches
```rust
let condition = true;
let number = if condition { 5 } else { "six" };
```
**Compiler Output:** `if and else have incompatible types. expected integer, found &str`
**Why it happens:** Variables in Rust can only have a single type determined at compile time. `number` cannot be an integer *sometimes* and a string *sometimes*. Both branches of the `if` expression must return the exact same data type.

---

## Best Practices

- **Omit Semicolons for Returns**: When using `if` as an expression to assign a variable, remember to omit the semicolon on the value you are returning from inside the block, but DO put a semicolon at the very end of the `let` statement.
- **Avoid Deep Nesting**: If you find yourself writing `else if` chains that are 5 levels deep, you are likely doing it wrong. In Rust, you should use the `match` operator (which we cover on Day 13) for complex branching.

---

## Key Takeaways

- Conditions in Rust must be strictly `bool`. There is no implicit "truthy" evaluation.
- `if` is an expression, meaning it can return a value.
- When assigning the result of an `if` expression to a variable, all branches must return the same data type.
- Rust checks conditions sequentially and executes only the *first* block whose condition evaluates to `true`.

---

## Mini Exercises

1. Write an `if-else` statement to check if a user is old enough to drive (age 18+). Print appropriate messages.
2. Write a program that assigns a letter grade (A, B, C, D, F) based on a numeric score using an `if else if` chain.
3. Use an `if` expression in a `let` statement to assign the boolean `true` or `false` to a variable `is_even` depending on whether a given integer is divisible by 2.

---

## Challenge Exercise

Write a program that takes an integer `year`. Use an `if` expression to assign a boolean `is_leap_year`.
A year is a leap year if it is divisible by 4. 
*Except* if it is divisible by 100, then it is NOT a leap year. 
*Except* if it is divisible by 400, then it IS a leap year.
Print the result.

---

## Interview Questions

1. **Why does `if my_variable { ... }` throw a compiler error if `my_variable` is an integer?**
2. **What is the difference between an Expression and a Statement in Rust control flow?**
3. **Why must all arms of an `if-else` expression return the same type?**
4. **Does Rust have a ternary operator (`condition ? a : b`)? If not, how do you achieve the same result?**

---

## Real-World Usage

Using `if` as an expression is heavily used in idiomatic Rust code to parse configs. For example, when initializing an application, a developer might write `let port = if env_var_exists { parse(env_var) } else { 8080 };`. This ensures `port` is immutable and safely initialized in one single, clean statement.

---

## Preview of Tomorrow

Conditionals let us execute code *once* based on a condition. But what if we want to execute code *multiple times*? Tomorrow, in **Day 9: Loops**, we will explore `loop`, `while`, and `for`!
