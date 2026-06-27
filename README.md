<div align="center">
  <img src="https://raw.githubusercontent.com/github/explore/80688e429a7d4ef2fca1e82350fe8e3517d3494d/topics/rust/rust.png" width="120" height="120" alt="Rust Logo" />
  <h1>30 Days of Rust</h1>
  <p><strong>A structured, interactive, and deep technical textbook for mastering systems programming.</strong></p>
  <sub>Author: srinadh peddinti</sub>
</div>

---

## 📖 About the Curriculum

Welcome to **30 Days of Rust**! Inspired by the community's favorite learning challenge formats, this repository is designed as a professional-grade, interactive technical textbook. 

Rather than just listing syntax, each day is structured to teach you **how Rust operates under the hood**, focusing on compiler internals, memory layouts (Stack vs Heap), and robust systems-level practices.

---

## ⚡ What Makes This Roadmap Unique?

*   **Under the Hood Explanations:** Understand the compiler internals, AST generation, borrow checking graphs, and dynamic dispatch.
*   **Visual Architecture:** Complex topics (lifetimes, concurrency, memory models) are mapped out using clear, embedded Mermaid diagrams.
*   **Practical Edge Cases:** Each day shows real-world `rustc` compiler errors and walks you through how to debug them.
*   **Production-Ready Best Practices:** Learn industry-standard design patterns, optimizations, and clean code conventions.
*   **Gradual Complexity:** We start at variables and finish at multi-threaded, asynchronous web applications with live databases.

---

## 🗺️ Learning Roadmap

The curriculum is split into three progressive phases:

### 🟩 Phase 1: Rust Foundations (Days 1–10)
Focuses on basic syntax, control flow, functions, and standard library collections.
*   [Day 1: Introduction](01_introduction.md)
*   [Day 2: Variables & Built-in Functions](02_variables_builtin_functions.md)
*   [Day 3: Operators](03_operators.md)
*   [Day 4: Strings](04_strings.md)
*   [Day 5: Vectors](05_vectors.md)
*   [Day 6: Tuples and Arrays](06_tuples_arrays.md)
*   [Day 7: HashMaps and Sets](07_hashmaps_sets.md)
*   [Day 8: Conditionals](08_conditionals.md)
*   [Day 9: Loops](09_loops.md)
*   [Day 10: Functions](10_functions.md)

### 🟨 Phase 2: Intermediate Rust (Days 11–20)
Dives into Rust's core memory model, safety guarantees, error handling, and code organization.
*   [Day 11: Ownership](11_ownership.md)
*   [Day 12: Structs](12_structs.md)
*   [Day 13: Enums](13_enums.md)
*   [Day 14: Option and Result](14_option_result.md)
*   [Day 15: Traits and Generics](15_traits_generics.md)
*   [Day 16: Lifetimes](16_lifetimes.md)
*   [Day 17: Closures and Iterators](17_closures_iterators.md)
*   [Day 18: Advanced Error Handling](18_advanced_error_handling.md)
*   [Day 19: File I/O](19_file_io.md)
*   [Day 20: Modules and Crates](20_modules_crates.md)

### 🟥 Phase 3: Advanced Rust & Real-World Development (Days 21–30)
Covers memory safety abstractions, concurrent and asynchronous programming, databases, web development, and publishing.
*   [Day 21: Smart Pointers](21_smart_pointers.md)
*   [Day 22: Concurrency](22_concurrency.md)
*   [Day 23: Automated Testing](23_automated_testing.md)
*   [Day 24: Macros](24_macros.md)
*   [Day 25: Building a CLI App](25_cli_app.md)
*   [Day 26: Asynchronous Rust](26_async_rust.md)
*   [Day 27: Web Servers](27_web_servers.md)
*   [Day 28: Databases](28_databases.md)
*   [Day 29: Publishing to Crates.io](29_publishing.md)
*   [Day 30: 5 Beginner Projects](30_projects.md)

---

## 🛠️ Graduation Projects (Day 30)

On the final day, you will build 5 complete production projects to solidify your knowledge:
1.  **CLI Number Guessing Game:** Master basic control flow, variable bindings, and terminal input.
2.  **CLI To-Do List:** Learn how to read/write structured persistent data to local files.
3.  **Basic CLI Calculator:** Build a robust evaluator using Algebraic Data Types (Enums) and pattern matching.
4.  **Async Weather Fetcher:** Network calls using asynchronous Tokio tasks and JSON deserialization via Serde.
5.  **In-Memory URL Shortener:** A complete multi-threaded Axum web server utilizing shared, safe concurrent state.

---

Happy Coding! 🦀
