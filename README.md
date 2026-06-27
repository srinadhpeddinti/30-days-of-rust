<div align="center">
  <img src="https://www.rust-lang.org/static/images/rust-logo-blk.svg" alt="Rust Logo" width="120" height="120">
  <h1>30 Days of Rust</h1>
  <p><strong>A Comprehensive, Hands-On Curriculum from Basics to Systems Programming</strong></p>
  <p>
    <a href="https://github.com/srinadhpeddinti/30-days-of-rust/stargazers"><img src="https://img.shields.io/github/stars/srinadhpeddinti/30-days-of-rust?style=for-the-badge" alt="Stars"></a>
    <a href="https://github.com/srinadhpeddinti/30-days-of-rust/network/members"><img src="https://img.shields.io/github/forks/srinadhpeddinti/30-days-of-rust?style=for-the-badge" alt="Forks"></a>
    <a href="https://github.com/srinadhpeddinti/30-days-of-rust/issues"><img src="https://img.shields.io/github/issues/srinadhpeddinti/30-days-of-rust?style=for-the-badge" alt="Issues"></a>
  </p>
  <sub>Author: srinadh peddinti</sub>
</div>

---

## 📖 Welcome to 30 Days of Rust

Welcome to **30 Days of Rust**, a complete, step-by-step educational curriculum designed to take you from a complete beginner to a confident Rust systems programmer. This curriculum is inspired by Asabeneh's "30 Days of Python" but has been rebuilt from the ground up to reflect Rust's unique idioms, guarantees, and compiler-first workflows.

Rust is a systems programming language focused on **safety, speed, and concurrency**. It guarantees memory safety and thread safety at compile time using a unique **Ownership and Lifetime** system, eliminating entire classes of bugs (like dangling pointers, double frees, and data races) without requiring a garbage collector. This makes Rust as fast as C/C++ but as safe as high-level languages like Python or Java.

---

## 📊 Language Comparison Matrix

To understand why Rust is gaining massive adoption across the industry, let us compare it to other popular languages:

| Feature | Rust | C / C++ | Python | Java / Go |
| :--- | :--- | :--- | :--- | :--- |
| **Execution Speed** | Blazing Fast (Native) | Blazing Fast (Native) | Slow (Interpreted) | Moderate (JIT / VM) |
| **Memory Management** | Compile-Time Ownership | Manual (`malloc`/`free`) | Garbage Collector | Garbage Collector |
| **Memory Safety** | Guaranteed at Compile-Time | None (Risk of UB) | Safe (Managed) | Safe (Managed) |
| **Concurrency Safety** | Guaranteed (No Data Races) | None (Data Races common)| Global Interpreter Lock | Threads (Race-prone) |
| **Compilation Model** | Ahead-of-Time (AOT LLVM) | Ahead-of-Time (AOT) | Interpreted (JIT) | Bytecode + VM (JIT) |
| **Package Manager** | `cargo` (First-Class) | Third-Party / None | `pip` / `poetry` | `maven` / `gradle` / `go mod` |

---

## 🛠️ Why Learn Rust?

1. **Performance**: Rust is blazing fast and memory-efficient. It compiles directly to machine code with no runtime or garbage collector, making it ideal for performance-critical services.
2. **Safety**: Rust's rich type system and ownership model guarantee memory-safety and thread-safety at compile time, eliminating bugs before they reach production.
3. **Productivity**: Rust has incredible tooling: `cargo` for package management, `rustfmt` for automatic formatting, `clippy` for linting, and built-in automated testing.
4. **Industry Demand**: Rust is rapidly replacing C and C++ in infrastructure at AWS, Cloudflare, Microsoft, Google, and is officially supported for writing Linux kernel modules.

---

## ⚙️ Prerequisites & Setup

To get the most out of this course, we recommend having a basic understanding of programming concepts (variables, loops, conditionals, and functions).

### 1. Installation
Install Rust using `rustup`, the official Rust installer and version manager:

```bash
# On Linux / macOS:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# On Windows:
# Download and run rustup-init.exe from https://rustup.rs/
```

### 2. Verify Installation
Ensure that the compiler (`rustc`) and package manager (`cargo`) are installed correctly:
```bash
rustc --version
cargo --version
```

### 3. Setup VS Code Extensions
We highly recommend using **VS Code** with the following extensions:
- **rust-analyzer**: The official IDE server providing autocompletion, type hints, and code navigation.
- **Even Better TOML**: For formatting and validating configuration files like `Cargo.toml`.

---

## 📅 The 30-Day Syllabus (Day-by-Day)

Here is the complete syllabus of the curriculum. Every single day includes a dedicated markdown lesson, step-by-step explanations, visual diagrams, code examples, common compiler errors, key takeaways, and practice exercises.

### [Day 1: Introduction](01_introduction.md)
* **Goal**: Understand Rust's philosophy, install the compiler toolchain, and build a basic program.
* **Topics Covered**: Philosophy of Rust, installing `rustup` & `cargo`, compilation pipeline (AST to MIR to LLVM), and building your first program.
* **Key Example**: The classic `fn main() { println!("Hello, World!"); }` macro call.
* **Mini Exercises**: Setup your environment, build a Cargo project named `day_1_practice` using Cargo, and run print diagnostics.
* **Interview Question**: What is the difference between `cargo build` and `cargo check`?
* **Link**: [Go to Day 1](01_introduction.md)

### [Day 2: Variables & Built-in Functions](02_variables_builtin_functions.md)
* **Goal**: Learn how Rust manages variables, handles scope, and allocates memory on the Stack.
* **Topics Covered**: Immutability by default, the `mut` keyword, variable shadowing vs mutability, constants (`const`), scalar data types, and stack allocation structure.
* **Key Example**: Declaring mutable variables (`let mut x = 5;`) and shadowing constants.
* **Mini Exercises**: Implement calculations using mutable and immutable variables, and experiment with variable shadowing.
* **Interview Question**: What is the difference between shadowing a variable and making a variable mutable?
* **Link**: [Go to Day 2](02_variables_builtin_functions.md)

### [Day 3: Operators](03_operators.md)
* **Goal**: Perform math, logical operations, and bitwise manipulations using Rust's operators.
* **Topics Covered**: Arithmetic operators, logical and comparison operators, bitwise operators, type safety during operations, and operator precedence.
* **Key Example**: Bitwise shift and logical combination expressions.
* **Mini Exercises**: Build a simple calculator logic and implement bitwise flag parsing.
* **Interview Question**: Why does Rust reject operations between different integer types (e.g. adding an `i32` to a `u64`) without casting?
* **Link**: [Go to Day 3](03_operators.md)

### [Day 4: Strings](04_strings.md)
* **Goal**: Master the differences between fixed string slices and dynamic heap strings in Rust.
* **Topics Covered**: String slices (`&str`), heap-allocated strings (`String`), deref coercion, string concatenation, format macros, and UTF-8 encoding.
* **Key Example**: Creating and updating string representations using `String::from("hello")` and appending via `.push_str()`.
* **Mini Exercises**: Manipulate user-input text, search for substrings, and build custom string formatting blocks.
* **Interview Question**: Explain the difference between `String` and `&str` in terms of memory layout.
* **Link**: [Go to Day 4](04_strings.md)

### [Day 5: Vectors](05_vectors.md)
* **Goal**: Work with dynamic, resizable arrays stored on the Heap.
* **Topics Covered**: Declaring vectors (`Vec<T>`), inserting and removing elements, indexing safely vs using `.get()`, capacity vs length, and iterating over vectors.
* **Key Example**: Declaring a vector with `vec![1, 2, 3]` and adding elements with `.push()`.
* **Mini Exercises**: Track list items, implement element filters, and build a dynamic number sorter.
* **Interview Question**: What is vector capacity, and how does it change when elements are pushed?
* **Link**: [Go to Day 5](05_vectors.md)

### [Day 6: Tuples and Arrays](06_tuples_arrays.md)
* **Goal**: Understand fixed-size compound types and stack-allocated arrays.
* **Topics Covered**: Arrays (`[T; N]`) vs Vectors, Tuples (`(T1, T2)`), destructuring patterns, array slicing, and bounds checking.
* **Key Example**: Extracting coordinates using tuple destructuring: `let (x, y) = (10, 20);`.
* **Mini Exercises**: Create multi-dimensional grid arrays, destructure coordinate tuples, and write array-based math utilities.
* **Interview Question**: Why are arrays stored on the stack while vectors are stored on the heap?
* **Link**: [Go to Day 6](06_tuples_arrays.md)

### [Day 7: HashMaps and Sets](07_hashmaps_sets.md)
* **Goal**: Store key-value pairs and manage unique collections of data.
* **Core Topics**: HashMap declaration, insertion, lookup, the `Entry` API, HashSets for unique collections, and hashing complexity.
* **Key Example**: Accessing values or inserting defaults via `map.entry(key).or_insert(value)`.
* **Mini Exercises**: Write a word frequency counter, build an inventory tracker, and find unique elements across lists.
* **Interview Question**: What is the purpose of the `Entry` API on a Rust `HashMap`?
* **Link**: [Go to Day 7](07_hashmaps_sets.md)

### [Day 8: Conditionals](08_conditionals.md)
* **Goal**: Direct program flow using conditionals and pattern matching expressions.
* **Core Topics**: `if` and `else` statements as expressions, `if let` pattern matching, basic `match` structures, and conditional compiling.
* **Key Example**: Assigning a variable using an `if` expression: `let result = if condition { 1 } else { 2 };`.
* **Mini Exercises**: Translate score thresholds to letter grades, implement match-based range checks, and write conditional logic.
* **Interview Question**: How does pattern matching with `match` differ from standard switch-case statements in other languages?
* **Link**: [Go to Day 8](08_conditionals.md)

### [Day 9: Loops](09_loops.md)
* **Goal**: Repeat execution blocks using Rust's loop constructs.
* **Core Topics**: The `loop` expression, `while` conditionals, `for` loops with iterators, loop labels, returning values from loops, and breaking out of nested loops.
* **Key Example**: Using loop labels to break outer loops: `'outer: loop { break 'outer; }`.
* **Mini Exercises**: Write a mathematical series calculator, parse user input loops, and execute matrix traversal.
* **Interview Question**: Why is the raw `loop` construct preferred over `while true` in Rust?
* **Link**: [Go to Day 9](09_loops.md)

### [Day 10: Functions](10_functions.md)
* **Goal**: Write clean, reusable, and type-explicit code blocks.
* **Core Topics**: Function signatures, parameters, return types, statements vs expressions in function bodies, and return shortcuts.
* **Key Example**: Writing a function that returns a calculated value implicitly without the `return` keyword.
* **Mini Exercises**: Modularize code by writing utility functions for geometric calculations and unit conversions.
* **Interview Question**: What is the difference between a statement and an expression in Rust?
* **Link**: [Go to Day 10](10_functions.md)

### [Day 11: Ownership](11_ownership.md)
* **Goal**: Master the core concept that makes Rust unique and guarantees memory safety.
* **Core Topics**: Heap vs Stack memory, the three rules of ownership, move semantics, cloning vs copying data, and ownership transfer in function calls.
* **Key Example**: Tracing variable invalidation after ownership transfers: `let s2 = s1;`.
* **Mini Exercises**: Trace variables to identify compilation errors caused by "use of moved value" and write memory-safe code.
* **Interview Question**: What are the three strict rules of Ownership in Rust?
* **Link**: [Go to Day 11](11_ownership.md)

### [Day 12: Structs](12_structs.md)
* **Goal**: Model real-world objects using custom data structures.
* **Core Topics**: Classic structs, tuple structs, unit-like structs, implementation blocks (`impl`), associated functions vs methods, and taking `self` references.
* **Key Example**: Defining a struct and implementing methods on it with `impl MyStruct { fn action(&self) {} }`.
* **Mini Exercises**: Model a bank account, implement a rectangle builder, and write associated constructors.
* **Interview Question**: What is the difference between `self`, `&self`, and `&mut self` as method parameters?
* **Link**: [Go to Day 12](12_structs.md)

### [Day 13: Enums and Pattern Matching](13_enums.md)
* **Goal**: Build expressive custom types and decode them using pattern matching.
* **Core Topics**: Enum syntax, enums with associated data, exhaustive matching with `match`, using placeholders (`_`), and destructuring patterns.
* **Key Example**: Matching on an enum that contains tuple or struct variants.
* **Mini Exercises**: Model a message parsing system (Quit, Move, Write variants) and write handlers to process each message type.
* **Interview Question**: How does Rust ensure that pattern matching on an enum is exhaustive?
* **Link**: [Go to Day 13](13_enums.md)

### [Day 14: Option and Result](14_option_result.md)
* **Goal**: Handle missing values and operational errors without throwing exceptions.
* **Core Topics**: The `Option<T>` enum (dealing with `None`), the `Result<T, E>` enum (error management), the `?` propagation operator, and combinators.
* **Key Example**: Propagating errors cleanly with `let val = parse_num()?`.
* **Mini Exercises**: Write a division helper, read configuration options, and handle nested potential failures.
* **Interview Question**: Explain how the `?` operator works in a function that returns a `Result`.
* **Link**: [Go to Day 14](14_option_result.md)

### [Day 15: Traits and Generics](15_traits_generics.md)
* **Goal**: Write polymorphic code that abstracts behavior and reduces code duplication.
* **Core Topics**: Defining traits, implementing traits for structs, generic parameters (`<T>`), trait bounds, and static vs dynamic dispatch.
* **Key Example**: Creating a generic function with a trait bound: `fn print_info<T: Summary>(item: T) {}`.
* **Mini Exercises**: Create a `Summary` trait for news articles, implement generic list math, and write polymorphic printer functions.
* **Interview Question**: What is the difference between static dispatch (generics) and dynamic dispatch (trait objects `dyn`)?
* **Link**: [Go to Day 15](15_traits_generics.md)

### [Day 16: Lifetimes and Borrowing](16_lifetimes.md)
* **Goal**: Understand references, borrow checker limits, and lifetime annotations.
* **Core Topics**: References (`&`), borrowing rules, dangling pointers, the borrow checker, lifetime annotations (`'a`), and static lifetimes (`'static`).
* **Key Example**: Annotating functions that return references: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`.
* **Mini Exercises**: Write functions returning the longest string slice, and annotate structures holding references.
* **Interview Question**: Why does the Rust compiler require lifetime annotations in function signatures?
* **Link**: [Go to Day 16](16_lifetimes.md)

### [Day 17: Closures and Iterators](17_closures_iterators.md)
* **Goal**: Write expressive functional programming blocks in Rust.
* **Core Topics**: Closures (anonymous functions), capturing environment (moving vs borrowing), the `Iterator` trait, mapping, filtering, and folding collections.
* **Key Example**: Using combinators: `let doubled: Vec<_> = vec.iter().map(|x| x * 2).collect();`.
* **Mini Exercises**: Implement a custom filter function, process lists of numbers functionally, and work with lazy evaluation.
* **Interview Question**: What are the differences between `Fn`, `FnMut`, and `FnOnce` traits for closures?
* **Link**: [Go to Day 17](17_closures_iterators.md)

### [Day 18: Advanced Error Handling](18_advanced_error_handling.md)
* **Goal**: Construct production-ready error propagation architectures.
* **Core Topics**: Custom error types, defining `std::error::Error`, using crates like `thiserror` and `anyhow` for app-level error handling, and conversion hooks.
* **Key Example**: Formatting custom error types using `thiserror` macro derivations.
* **Mini Exercises**: Write a robust parser that parses a file and converts raw parsing errors into custom structured application errors.
* **Interview Question**: When would you use the `anyhow` crate versus the `thiserror` crate?
* **Link**: [Go to Day 18](18_advanced_error_handling.md)

### [Day 19: File I/O](19_file_io.md)
* **Goal**: Read and write files persistently on your computer.
* **Core Topics**: Reading files to strings, buffered reading (`BufReader`), writing files, handling file creation options, and managing filesystem metadata.
* **Key Example**: Reading files line-by-line using `BufReader::new(file).lines()`.
* **Mini Exercises**: Build a log analyzer that reads a text file line-by-line and counts occurrences of errors.
* **Interview Question**: Why is buffered reading (`BufReader`) preferred over loading an entire file into memory?
* **Link**: [Go to Day 19](19_file_io.md)

### [Day 20: Modules and Crates](20_modules_crates.md)
* **Goal**: Organize large projects into files, directories, modules, and crates.
* **Core Topics**: Module declarations (`mod`), public visibility (`pub`), importing with `use`, multi-file architectures, and cargo workspaces.
* **Key Example**: Creating module folders with `mod.rs` or nested files.
* **Mini Exercises**: Split a command-line tool into separate files for input parsing, logic, and configuration.
* **Interview Question**: What is the difference between a binary crate and a library crate?
* **Link**: [Go to Day 20](20_modules_crates.md)

### [Day 21: Smart Pointers](21_smart_pointers.md)
* **Goal**: Allocate heap data explicitly and handle multiple owners.
* **Core Topics**: Box (`Box<T>`), reference counting (`Rc<T>`), interior mutability (`RefCell<T>`), and thread-safe reference counting (`Arc<T>`).
* **Key Example**: Wrapping a value to allow shared read-write access: `Rc::new(RefCell::new(value))`.
* **Mini Exercises**: Construct a recursive binary search tree and implement shared state nodes.
* **Interview Question**: Why can't you send an `Rc<T>` pointer across multiple threads?
* **Link**: [Go to Day 21](21_smart_pointers.md)

### [Day 22: Concurrency](22_concurrency.md)
* **Goal**: Write fast, parallel, and safe multi-threaded code.
* **Core Topics**: Thread spawning (`thread::spawn`), message passing with channels (`mpsc`), sharing state with `Mutex<T>` & `Arc<T>`, and data-race prevention.
* **Key Example**: Sharing a mutex safe across threads: `let lock = Arc::new(Mutex::new(0));`.
* **Mini Exercises**: Build a multi-threaded web scraper or search utility that processes data in chunks.
* **Interview Question**: How does Rust guarantee the prevention of data races at compile time?
* **Link**: [Go to Day 22](22_concurrency.md)

### [Day 23: Automated Testing](23_automated_testing.md)
* **Goal**: Build robust code bases verified by built-in tests.
* **Core Topics**: Writing unit tests, using `#[cfg(test)]`, writing integration tests in `tests/`, checking panics, and running cargo test options.
* **Key Example**: Writing a test configuration block with `#[test]` annotation.
* **Mini Exercises**: Write a unit test suite for a custom parser and implement integration tests for a library.
* **Interview Question**: What is the purpose of the `#[cfg(test)]` attribute in Rust?
* **Link**: [Go to Day 23](23_automated_testing.md)

### [Day 24: Macros](24_macros.md)
* **Goal**: Write metaprogramming blocks that generate code.
* **Core Topics**: Declarative macros (`macro_rules!`), macro repetition syntax, and introduction to procedural macros (Derive, Attribute, Function-like).
* **Key Example**: Building a declarative list expansion macro: `macro_rules! my_macro { ... }`.
* **Mini Exercises**: Write a macro that creates a custom vector containing values and their squares.
* **Interview Question**: What is the difference between declarative macros and procedural macros?
* **Link**: [Go to Day 24](24_macros.md)

### [Day 25: Building a CLI App](25_cli_app.md)
* **Goal**: Build a fully featured CLI program using professional tools.
* **Core Topics**: Arguing parsing with the `clap` crate, reading terminal inputs, handling exit codes, and outputting colored text.
* **Key Example**: Declaring CLI structure using `#[derive(Parser)]` attributes.
* **Mini Exercises**: Build a search tool resembling `grep` that searches files for patterns and prints matching lines in color.
* **Interview Question**: How does the `clap` crate leverage Rust's type system to parse command-line arguments?
* **Link**: [Go to Day 25](25_cli_app.md)

### [Day 26: Asynchronous Rust](26_async_rust.md)
* **Goal**: Write non-blocking programs that handle thousands of concurrent operations.
* **Core Topics**: Futures, the `async/await` syntax, selecting an async runtime (Tokio), and managing tasks.
* **Key Example**: Spawning tasks concurrently: `tokio::spawn(async move { ... });`.
* **Mini Exercises**: Write a program that coordinates multiple timers asynchronously.
* **Interview Question**: What is a Future in Rust, and when is it actually executed?
* **Link**: [Go to Day 26](26_async_rust.md)

### [Day 27: Web Servers](27_web_servers.md)
* **Goal**: Build a highly performant web server from scratch.
* **Core Topics**: The `axum` routing library, handling HTTP GET and POST requests, extracting JSON, and managing shared application state.
* **Key Example**: Setting up routes: `let app = Router::new().route("/", get(handler));`.
* **Mini Exercises**: Create an API that handles user database queries and updates records in memory.
* **Interview Question**: How does the `axum` crate utilize extractors in request handler parameters?
* **Link**: [Go to Day 27](27_web_servers.md)

### [Day 28: Databases](28_databases.md)
* **Goal**: Connect your server to persistent relational databases.
* **Core Topics**: The `sqlx` crate, running async SQL queries, setting up migrations, and executing type-checked compile-time SQL queries.
* **Key Example**: Performing type-safe queries: `sqlx::query_as!(Todo, "SELECT * FROM todos").fetch_all(&pool)`.
* **Mini Exercises**: Build a database backend for a task manager and write routines to fetch and store tasks in PostgreSQL.
* **Interview Question**: How does SQLx verify your SQL queries at compile time?
* **Link**: [Go to Day 28](28_databases.md)

### [Day 29: Publishing to Crates.io](29_publishing.md)
* **Goal**: Format, document, and publish your libraries for the Rust community.
* **Core Topics**: Writing documentation comments (`///`), configuring `Cargo.toml` metadata, running `cargo doc`, and publishing crates.
* **Key Example**: Writing documentation comments with code blocks that are tested as unit tests.
* **Mini Exercises**: Document a library, generate its local HTML documentation, and prepare it for publishing.
* **Interview Question**: How are code examples within documentation comments tested in Rust?
* **Link**: [Go to Day 29](29_publishing.md)

### [Day 30: 5 Beginner Projects](30_projects.md)
* **Goal**: Consolidate everything you have learned by building 5 complete real-world projects.
* **Core Projects**:
  1. CLI Number Guessing Game (Control Flow & CLI Input)
  2. CLI To-Do List (File I/O & Structs)
  3. CLI Calculator (Enums & Pattern Matching)
  4. Async Weather Fetcher (Async Rust & JSON Parsing)
  5. In-Memory URL Shortener (Web Servers & Shared State)
* **Exercises**: Complete the projects, run them locally, write tests for their logic, and document execution.
* **Link**: [Go to Day 30](30_projects.md)

---

## 🚀 How to Run the Projects & Code Snippets

Every lesson contains self-contained code examples. To run any example code block from a day's tutorial:

1. **Create a new Cargo project**:
   ```bash
   cargo new practice_project
   cd practice_project
   ```

2. **Add dependencies** (if any are listed for that day in the markdown file):
   Open `Cargo.toml` and add the crates under `[dependencies]`. For example:
   ```toml
   [dependencies]
   tokio = { version = "1.0", features = ["full"] }
   axum = "0.7"
   serde = { version = "1.0", features = ["derive"] }
   ```

3. **Copy the code**:
   Open `src/main.rs` and replace its entire contents with the code example from the day.

4. **Run the program**:
   ```bash
   cargo run
   ```

5. **Format the code**:
   ```bash
   cargo fmt
   ```

6. **Check for errors quickly**:
   ```bash
   cargo check
   ```

---

## 🛑 Common Beginner Pitfalls & How to Avoid Them

As you progress through this 30-day journey, you are bound to hit a few roadblocks. Here are the most common traps and the idiom-guided solutions:

### 1. The Borrow Checker Fight
* **Problem**: Attempting to use a variable after its ownership has been moved.
* **Solution**: Borrow the variable using `&` or clone it with `.clone()` if you need an independent copy of the data.

### 2. Semicolons in Expressions vs Statements
* **Problem**: Placing a semicolon at the end of a function's last line when you intended to return the value.
* **Solution**: In Rust, leaving the semicolon off makes the line an *expression* that evaluates to the return value. Adding a semicolon makes it a *statement* which evaluates to `()` (unit type).

### 3. Over-using `.unwrap()`
* **Problem**: Calling `.unwrap()` on `Option` or `Result` variables, which causes the program to crash (panic) if the value is missing or is an error.
* **Solution**: Use pattern matching (`match`), conditional `if let` blocks, or the propagation operator `?` to handle exceptions safely.

---

## 🛠️ Cargo Command Cheat Sheet

As you work through the daily exercises and projects, you will interact with `cargo` continuously. Here are the most essential commands you need to memorize:

| Command | Description | When to Use |
| :--- | :--- | :--- |
| `cargo new <name>` | Creates a new binary project in a subfolder named `<name>` | When starting a new day's practice or project |
| `cargo init` | Initializes a new project in the current active directory | When you have an empty folder you want to turn into a package |
| `cargo build` | Compiles the current project and generates an executable | When you want to verify your code compiles and build a binary |
| `cargo build --release` | Compiles with optimizations enabled, producing a faster binary | When preparing your project for production deployment |
| `cargo run` | Compiles and executes the binary in one command | During development to quickly run and test your programs |
| `cargo check` | Runs safety and syntax checks without compiling a binary | Continuously during editing; it is much faster than `cargo build` |
| `cargo test` | Runs all unit and integration tests defined in the project | To verify function outputs and find regressions |
| `cargo fmt` | Automatically formats all source code to match style guide standards | Before committing or publishing code |
| `cargo clippy` | Runs a collection of lints to identify common idioms and optimizations | To learn Rust idioms and find hidden code smells |
| `cargo doc --open` | Generates HTML documentation from comments and opens it in the browser | To read documentation for your own crates or local dependencies |

---

## 📚 Recommended Complementary Resources

To supplement your learning path through this 30-day curriculum, we recommend checking out the following official resources:

* **[The Rust Programming Language (The Book)](https://doc.rust-lang.org/book/)**: The official comprehensive guide to Rust. It is the bible of Rust developers.
* **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**: A collection of runnable code examples illustrating various Rust concepts and standard libraries.
* **[Rustlings](https://github.com/rust-lang/rustlings)**: Small exercises to get you used to reading and writing Rust code, very useful for hands-on practice.
* **[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)**: Recommendations on how to design clean, idiomatic APIs in the Rust language.

---

## 📈 Tips for Success

* **Do Not Skip ownership (Day 11)**: Rust's borrow checker is a major conceptual shift from other programming languages. Spend extra time reading Day 11 and Day 16.
* **Read Compiler Output**: Rust's compiler diagnostics are extremely detailed and designed to teach you. Read them fully whenever your build fails.
* **Write Tests**: Rust has testing built directly into the language. Try writing `#[test]` blocks for the functions you write in the exercises.
* **Practice Daily**: The exercises at the end of each day are vital. Solve them before clicking the next day's link.

Happy Coding! 🦀

