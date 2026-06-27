<div align="center">
  <h1>30 Days Of Rust: Day 29 - Publishing and Documentation</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 28](28_databases.md) | [Day 30 >>](30_projects.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to write professional Documentation Comments (`///` and `//!`).
- How to generate and view a beautiful HTML documentation site using `cargo doc`.
- How to run Doc Tests (tests written directly inside your documentation).
- How to configure `Cargo.toml` for publishing.
- How to publish your crate to the global registry, `crates.io`.

---

## Topics Covered

1. Documentation Comments (`///`)
2. Markdown in Documentation
3. Doc Tests (Executable Documentation)
4. Release Profiles
5. Publishing to `crates.io`

---

## Deep Explanation

### First-Class Documentation
In many languages, writing documentation requires installing external tools (like Doxygen or Sphinx). In Rust, documentation is built directly into the compiler via `rustdoc`. 
You write Markdown directly in your source code, and running `cargo doc` parses your code, extracts the comments, and generates a stunning, fully-searchable HTML website. (This is how `docs.rs` works!).

### Doc Tests: Never Have Stale Examples
Have you ever read a library's README, copied the example code, and found out it doesn't compile because the author updated the library but forgot to update the README?
Rust solves this permanently. Any code blocks you write inside your Documentation Comments are automatically compiled and run as Unit Tests when you execute `cargo test`. **If your documentation example is incorrect, your codebase will refuse to pass tests!**

### Release Profiles
When you build your code, Cargo uses profiles:
- `dev` profile (used by `cargo build`): Optimizes for fast compilation times. Includes debug symbols. Slow runtime.
- `release` profile (used by `cargo build --release`): Optimizes for execution speed. Strips debug symbols. Fast runtime, but takes much longer to compile.

---

## Internal Working: Semantic Versioning (SemVer)

When you publish a crate, you must assign it a version number (e.g., `1.2.4`). Cargo strictly enforces **Semantic Versioning**.
- **Major (1)**: You made a breaking change. Existing code using your library will break.
- **Minor (2)**: You added new features in a backwards-compatible way.
- **Patch (4)**: You fixed a bug (no new features, no breaking changes).
When users add your crate to their `Cargo.toml` as `"1.2.4"`, Cargo assumes it is safe to automatically upgrade them to `1.2.9` (patch) or `1.3.0` (minor) but will NEVER automatically upgrade them to `2.0.0` (major) to prevent breaking their app.

---

## Visual Explanation

### Diagram 1: Crate Publication Workflow

```mermaid
---
config:
  theme: forest
  layout: elk
---
flowchart LR
    Dev["Write and Test Code"]
    Docs["cargo doc --open
    Review documentation"]
    Fmt["cargo fmt
    cargo clippy"]
    Version["Bump version in
    Cargo.toml (SemVer)"]
    Login["cargo login
    crates.io API token"]
    Publish["cargo publish"]
    Registry["crates.io
    Package available worldwide"]

    Dev --> Docs --> Fmt --> Version --> Login --> Publish --> Registry

    classDef step fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef final fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Dev,Docs,Fmt,Version,Login,Publish step
    class Registry final
```

### Diagram 2: Semantic Versioning (SemVer)

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    SemVer["MAJOR.MINOR.PATCH e.g. 1.4.2"]
    SemVer --> Major["MAJOR: 1 to 2
    Breaking change
    Existing users must update code"]
    SemVer --> Minor["MINOR: 4 to 5
    Backwards-compatible new feature
    Existing code still works"]
    SemVer --> Patch["PATCH: 2 to 3
    Bug fix only
    No new features"]

    classDef breaking fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    classDef feature fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef fix fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Major breaking
    class Minor feature
    class Patch fix
```


---

## Code Examples

### 1. Writing Documentation Comments

Note the use of three slashes `///` instead of two `//`. 

```rust
/// Adds one to the number given.
///
/// # Examples
///
/// ```
/// let arg = 5;
/// let answer = my_crate::add_one(arg);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

### 2. Common Documentation Sections

By convention, Rust developers include specific headings in their docs:

```rust
/// Divides two numbers.
///
/// # Panics
///
/// The function will panic if the second argument is zero.
///
/// # Errors
///
/// (If returning a Result) Describes under what conditions this returns an `Err`.
///
/// # Safety
///
/// (If the function is `unsafe`) Describes the invariants the caller must uphold.
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Divide by zero error");
    }
    a / b
}
```

### 3. Module-Level Documentation (`//!`)

To document the crate or module itself (rather than the item directly below the comment), use `//!`. This is usually placed at the very top of `src/lib.rs`.

```rust
//! # My Awesome Crate
//!
//! `my_awesome_crate` is a collection of utilities to make performing certain
//! calculations more convenient.

pub mod math {
    // ...
}
```

### 4. Configuring `Cargo.toml` for Publishing

Before publishing, your `Cargo.toml` needs metadata so people can find it.

```toml
[package]
name = "my_awesome_crate_12345" # Must be unique globally on crates.io!
version = "0.1.0"
edition = "2021"
description = "A simple math utility crate."
license = "MIT OR Apache-2.0"
repository = "https://github.com/yourname/repo"
```

---

## Common Compiler Errors

### 1. Failing Doc Tests
```rust
/// ```
/// let ans = my_crate::add_one(1);
/// assert_eq!(ans, 3); // This math is wrong!
/// ```
pub fn add_one(x: i32) -> i32 { x + 1 }
```
**Terminal Output when running `cargo test`:**
```
test src/lib.rs - add_one (line 2) ... FAILED
```
**Why it happens:** The compiler literally extracted the code block from your Markdown comment, wrapped it in a `main` function, compiled it, and ran it. The assertion failed.
**How to fix it:** Fix the math in your documentation to match the actual code behavior.

---

## Best Practices

- **Write `# Examples` for everything public**: If you mark a function as `pub`, you should write a doc comment with an example. It teaches the user how to use it, and provides a free Unit Test for you!
- **Run `cargo doc --open` frequently**: This command generates the HTML and instantly opens it in your web browser. It is incredibly satisfying to see your code turned into a professional website instantly.
- **Login to crates.io**: Before you can publish, you must log in to `crates.io` with your GitHub account, get an API token, and run `cargo login <token>`.

---

## Key Takeaways

- `//` is for developers reading the source code.
- `///` generates HTML documentation for the function below it.
- `//!` generates HTML documentation for the module/crate containing it.
- Code blocks inside `///` comments are automatically run as tests.
- `cargo publish` uploads your code to the global registry, where `docs.rs` will automatically generate and host your documentation forever.

---

## Mini Exercises

1. Create a new library crate (`cargo new my_lib --lib`).
2. Write a public function with a `///` comment containing an `# Examples` section and a code block.
3. Run `cargo doc --open` and admire your work in the browser.
4. Run `cargo test` to ensure your documentation example compiles and passes.

---

## Challenge Exercise

In your library crate, create a custom Struct.
Add `///` documentation to the Struct itself, and to its individual fields.
Write an `impl` block with a `new` function, and document that too.
Run `cargo doc --open`. Notice how `rustdoc` perfectly categorizes your Struct, its fields, and its methods on the webpage!

---

## Interview Questions

1. **What is the difference between `//`, `///`, and `//!`?**
2. **What is a "Doc Test", and what problem does it solve?**
3. **If you change a function signature from `fn do_work(a: i32)` to `fn do_work(a: i32, b: i32)`, should you increment the Major, Minor, or Patch version number?**
4. **Where does your documentation go after you run `cargo publish`?**

---

## Real-World Usage

The Rust community has the best documentation of any programming language ecosystem, largely because `cargo doc` makes it frictionless. When you browse [docs.rs](https://docs.rs), every single crate looks exactly the same, uses the same keyboard shortcuts (press `S` to search!), and has guaranteed-accurate code examples.

---

## Preview of Tomorrow

You have made it to the final day! Tomorrow, in **Day 30: 5 Beginner Projects**, we will put everything we've learned together. We will build 5 complete Rust projects, ranging from a Guessing Game to an Asynchronous Web Server, providing you with a portfolio of real-world Rust code!
