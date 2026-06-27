<div align="center">
  <h1>30 Days Of Rust: Day 23 - Automated Testing</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 22](22_concurrency.md) | [Day 24 >>](24_macros.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How Rust integrates testing natively into the language and `cargo`.
- How to write Unit Tests using the `#[test]` attribute.
- How to use assertions (`assert!`, `assert_eq!`, `assert_ne!`).
- How to test for intentional panics using `#[should_panic]`.
- The difference between Unit Tests (inline) and Integration Tests (`tests/` folder).

---

## Topics Covered

1. The `#[test]` Attribute
2. Assertions
3. Testing Error Conditions and Panics
4. The `#[cfg(test)]` Module
5. Integration Tests
6. Controlling Test Execution (`cargo test`)

---

## Deep Explanation

### First-Class Testing
In many languages, setting up a testing framework (like Jest, PyTest, or JUnit) requires installing third-party libraries, configuring runners, and setting up complex folder structures. 
In Rust, **testing is a first-class citizen**. The compiler, the test runner, and the assertion macros are all built directly into the language. You just write `#[test]` above a function and run `cargo test`.

### Unit Tests
Unit tests verify small, isolated pieces of code (like a single function). In Rust, unit tests are conventionally written **in the exact same file** as the code they are testing. 
To prevent this test code from bloating your final executable, we wrap the tests in a module annotated with `#[cfg(test)]`. This tells the compiler: "Only compile this code if the user runs `cargo test`. Ignore it completely during `cargo build`."

### Integration Tests
Integration tests verify that different parts of your library work together correctly from the outside. They are placed in a separate `tests/` directory at the root of your project. They can only access functions that are marked `pub` (Public API).

---

## Internal Working: Parallel Test Execution

When you run `cargo test`, Rust automatically compiles a specialized test executable. When it runs this executable, it spawns a separate OS Thread for **every single test function** and runs them all in parallel!
This makes test suites incredibly fast. However, if your tests write to the same file or database concurrently, they will interfere with each other. You must either isolate their resources or force sequential execution using `cargo test -- --test-threads=1`.

---

## Visual Explanation

### Diagram 1: Test Types in Rust

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Tests["Rust Testing"]

    Tests --> Unit["Unit Tests
    #[test] in same file as code
    Test internal functions
    cargo test"]
    Tests --> Integration["Integration Tests
    tests/ directory
    Test public API only
    cargo test --test name"]
    Tests --> DocTest["Documentation Tests
    code in doc comments
    Ensure examples compile and run
    cargo test --doc"]

    classDef type fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    class Unit,Integration,DocTest type
```

### Diagram 2: Test Execution State Machine

```mermaid
---
config:
  theme: forest
---
stateDiagram-v2
    [*] --> Compile : cargo test
    Compile --> Running : All tests compiled
    Compile --> BuildFail : Compile error
    Running --> Passed : assert! succeeded
    Running --> Failed : assert! panicked
    Running --> Ignored : has ignore attribute
    Passed --> Summary
    Failed --> Summary
    Ignored --> Summary
    Summary --> [*]
    BuildFail --> [*]
```


---

## Code Examples

### 1. Basic Unit Tests and Assertions

Create a file `src/lib.rs`:

```rust
pub fn is_even(num: i32) -> bool {
    num % 2 == 0
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// This module is only compiled when running tests
#[cfg(test)]
mod tests {
    // Bring the functions from the outer scope into the test module
    use super::*;

    #[test] // This attribute flags the function as a test
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4); // Panics (fails test) if they are not equal
    }

    #[test]
    fn it_checks_even() {
        assert!(is_even(10)); // Panics if false
        assert!(!is_even(5)); // assert! takes a boolean
    }
}
```

### 2. Testing for Panics

Sometimes, you *want* a function to crash (e.g., if a user inputs invalid data). You can test that it crashes correctly!

```rust
pub fn guess(value: i32) {
    if value < 1 || value > 100 {
        panic!("Guess must be between 1 and 100, got {}.", value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "Guess must be between 1 and 100")] // The test PASSES if the function panics!
    fn guess_out_of_bounds() {
        guess(200);
    }
}
```

### 3. Integration Tests

Create a folder called `tests/` next to your `src/` folder. Inside, create `integration_test.rs`.

```rust
// tests/integration_test.rs

// We must import our crate exactly as an external user would
use my_crate::add; 

#[test]
fn test_add_externally() {
    assert_eq!(add(5, 5), 10);
}
```

---

## Common Compiler Errors

### 1. Missing `use super::*;` in Unit Tests
```rust
fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    #[test]
    fn test_add() {
        add(1, 2); // ERROR
    }
}
```
**Compiler Output:** `cannot find function 'add' in this scope`
**Why it happens:** The `tests` module is a distinct module. By default, it cannot see functions inside the parent module.
**How to fix it:** Add `use super::*;` at the top of the `tests` module to bring all functions from the parent file into scope.

---

## Best Practices

- **Test Private Functions via Unit Tests**: Because unit tests reside in the same file and use `super::*`, they can test private helper functions! This is highly encouraged.
- **Use `Result` in Tests**: You can return `Result<(), String>` from a test function instead of using `assert!`. If you return `Ok(())`, the test passes. If you return `Err`, it fails. This allows you to use the `?` operator inside your tests!

---

## Key Takeaways

- Testing is built directly into Rust and Cargo.
- `#[test]` marks a function as a test.
- `assert!`, `assert_eq!`, and `assert_ne!` are the primary validation macros.
- Unit tests go in the same file as the code (`#[cfg(test)] mod tests`).
- Integration tests go in a separate `tests/` directory.

---

## Mini Exercises

1. Write a function `divide(a: i32, b: i32) -> i32` that panics if `b` is 0.
2. Write a unit test `test_divide` that verifies `divide(10, 2)` equals 5.
3. Write a unit test `test_divide_by_zero` using `#[should_panic]` to verify it correctly panics when dividing by 0.

---

## Challenge Exercise

Write a function `format_name(first: &str, last: &str) -> String`.
Write a test that checks if `format_name("John", "Doe")` equals `"John Doe"`.
Instead of just using `assert_eq!`, use the custom message feature: `assert_eq!(result, "John Doe", "Greeting did not contain name, value was `{}`", result);`. Force the test to fail and read the beautiful output.

---

## Interview Questions

1. **Why do we wrap unit tests in a `#[cfg(test)]` module?**
2. **What is the difference between a Unit Test and an Integration Test in Rust?**
3. **By default, `cargo test` runs tests in parallel. What problem can this cause, and how do you fix it?**
4. **How do you test that a function correctly causes a `panic!`?**

---

## Real-World Usage

Because testing is built-in and parallelized, Rust test suites execute blazingly fast. Large projects often use Continuous Integration (CI) systems like GitHub Actions to run `cargo test` on every commit, ensuring that memory safety and logic correctness remain mathematically proven as the codebase grows to hundreds of thousands of lines.

---

## Preview of Tomorrow

You've used `println!`, `vec!`, and `assert_eq!`. These all end with an exclamation mark, meaning they are **Macros**. But what *is* a Macro? Tomorrow, in **Day 24: Macros**, we will peek behind the curtain and learn how to write code that writes other code!
