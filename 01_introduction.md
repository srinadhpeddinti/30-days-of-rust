<div align="center">
  <h1>30 Days Of Rust: Day 1 - Introduction</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[Day 2 >>](02_variables_builtin_functions.md)

---

## Learning Objectives

By the end of this day, you will understand:
- What Rust is and why it was created.
- How the Rust compiler (`rustc`) and the package manager (`cargo`) work together.
- The fundamental difference between Rust's compilation model and interpreted languages (like Python or JavaScript).
- How to write, compile, and run a "Hello, World!" program.
- The anatomy of a Rust project.

---

## Topics Covered

1. The Philosophy of Rust
2. Installing Rust (rustup, rustc, cargo)
3. Your First Program (`hello.rs`)
4. Cargo: The Rust Build System and Package Manager
5. Anatomy of a Cargo Project

---

## Deep Explanation

### What is Rust?
Rust is a systems programming language focused on three goals: **safety, speed, and concurrency**. It was originally created by Graydon Hoare at Mozilla Research to solve the hardest problems in software engineering—memory bugs and data races—without sacrificing performance.

### Why Developers Care
In languages like C and C++, you must manually allocate and free memory. If you forget to free it, you get a memory leak. If you free it twice or use it after freeing, your program crashes or gets hacked (use-after-free bugs). 
In languages like Python, Java, or Go, a **Garbage Collector (GC)** periodically stops your program to clean up memory. This is safe, but it causes unpredictable pauses and consumes extra resources.

**Rust is different.** It guarantees memory safety *at compile time* using a concept called **Ownership** (which we will cover on Day 11). There is no garbage collector, meaning Rust is as fast as C++, but as safe as high-level languages.

### How Cargo Works
`cargo` is Rust's build system and package manager (similar to `npm` in Node.js or `pip` in Python). However, `cargo` is deeply integrated into the language. It downloads your dependencies, compiles your code, creates distributable packages, and runs your tests.

---

## Internal Working: The Compilation Process

When you run `cargo build` or `rustc`, the following happens internally:

1. **Parsing**: Rust reads your `.rs` files and converts the text into an Abstract Syntax Tree (AST).
2. **Analysis & Borrow Checking**: The compiler analyzes the AST. This is where Rust shines. It proves that your code is memory safe, thread-safe, and type-correct. If you break a rule, the compiler rejects the code and explains *why*.
3. **Translation to HIR/MIR**: The code is converted into High-level Intermediate Representation, then Mid-level Intermediate Representation. This makes optimizations easier.
4. **LLVM Backend**: Rust uses LLVM (Low Level Virtual Machine) to turn the optimized MIR into highly efficient machine code specific to your operating system and CPU architecture.

---

## Visual Explanation

### Diagram 1: The Full Rust Compilation Pipeline

```mermaid
---
config:
  look: classic
  theme: forest
  layout: elk
---
flowchart LR
    subgraph Dev["Developer"]
        SRC["Source Code (.rs)"]
    end

    subgraph Frontend["rustc Frontend"]
        LEX["Lexing & Parsing → AST"]
        HIR["Lowering → HIR"]
        BORROW["Borrow Checking\n& Type Inference"]
    end

    subgraph Middle["MIR Layer"]
        MIR["Mid-level IR (MIR)"]
        OPT["Optimizations\n(inlining, const folding)"]
    end

    subgraph Backend["LLVM Backend"]
        LLVMIR["LLVM IR"]
        ASM["Architecture-specific\nAssembly"]
        LINK["Linker\n(link with libc, OS libs)"]
    end

    subgraph Output["Output"]
        BIN["Native Binary\n(.exe / ELF / .wasm)"]
    end

    SRC --> LEX --> HIR --> BORROW
    BORROW --> MIR --> OPT
    OPT --> LLVMIR --> ASM --> LINK --> BIN

    classDef dev fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef front fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef mid fill:#E8F8F5,stroke:#117864,stroke-width:2px
    classDef back fill:#FDEDEC,stroke:#C0392B,stroke-width:2px
    classDef out fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class SRC dev
    class LEX,HIR,BORROW front
    class MIR,OPT mid
    class LLVMIR,ASM,LINK back
    class BIN out
```

### Diagram 2: Rust vs Python Execution Model

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph Python["Python (Interpreted)"]
        PS["source.py"] -->|"line-by-line"| PY["Python Interpreter\n(CPython VM)"] -->|"runs"| PCpu["CPU"]
        PNote["GIL prevents true parallelism\nGarbage Collector pauses execution"]
        PY -.-> PNote
    end

    subgraph Rust["Rust (Compiled AOT)"]
        RS["source.rs"] -->|"cargo build"| RC["rustc + LLVM"] -->|"produces"| BIN2["Native Binary"]
        BIN2 -->|"runs directly"| RCpu["CPU"]
        RNote["No interpreter, no VM\nNo GC, no runtime overhead"]
        BIN2 -.-> RNote
    end

    classDef py fill:#FFF9C4,stroke:#F9A825,stroke-width:2px
    classDef rust fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class PS,PY,PCpu,PNote py
    class RS,RC,BIN2,RCpu,RNote rust
```

### Diagram 3: The Cargo Ecosystem

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    CARGO["cargo"]

    CARGO --> NEW["cargo new\nCreate new project"]
    CARGO --> BUILD["cargo build\nCompile project"]
    CARGO --> RUN["cargo run\nCompile + Execute"]
    CARGO --> CHECK["cargo check\nFast type/borrow check\n(no binary)"]
    CARGO --> TEST["cargo test\nRun unit & integration tests"]
    CARGO --> FMT["cargo fmt\nFormat code"]
    CARGO --> CLIPPY["cargo clippy\nLint & idiom checks"]
    CARGO --> DOC["cargo doc\nGenerate HTML docs"]
    CARGO --> PUBLISH["cargo publish\nUpload to crates.io"]

    REGISTRY["crates.io\n(Package Registry)"]
    CARGO <-->|"download dependencies\nupload packages"| REGISTRY

    classDef cmd fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef root fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px,font-weight:bold
    classDef reg fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class CARGO root
    class NEW,BUILD,RUN,CHECK,TEST,FMT,CLIPPY,DOC,PUBLISH cmd
    class REGISTRY reg
```


---

## Code Examples

### 1. The Bare Minimum (Using rustc)

Create a file named `hello.rs`:

```rust
// The main function is the entry point of every Rust executable.
fn main() {
    // println! is a macro that prints text to the console.
    println!("Hello, World!");
}
```

To run this without Cargo:
```bash
rustc hello.rs
./hello  # On Windows, use .\hello.exe
```

### 2. The Professional Way (Using Cargo)

Always use Cargo for real projects.

```bash
# This creates a new folder with a ready-to-go Rust project
cargo new hello_cargo
cd hello_cargo
```

This generates:
- `Cargo.toml`: The configuration file for your project (dependencies, version).
- `src/main.rs`: Where your code lives.

To run it:
```bash
cargo run
```

---

## Common Compiler Errors

Beginners often make simple syntax errors on Day 1. Rust's compiler is famous for being incredibly helpful.

### 1. Missing Semicolon
```rust
fn main() {
    println!("Hello") // ERROR: expected `;`, found `}`
}
```
**Why it happens:** Rust is an expression-based language. Most statements must end with a semicolon `;` to denote the end of the instruction.
**How to fix it:** Add a `;` at the end of the line.

### 2. Misspelling a Macro
```rust
fn main() {
    println("Hello, World!"); // ERROR: expected function, found macro `println`
}
```
**Why it happens:** `println` without the `!` is treated as a regular function. But printing to the console requires a macro because it takes a variable number of arguments.
**How to fix it:** Always use `println!` (with the exclamation mark).

---

## Best Practices

- **Always use `cargo`**: Even for tiny, one-file scripts, `cargo new` provides a standardized structure and makes it trivial to add dependencies later.
- **Run `cargo check` frequently**: Compiling large Rust projects can take time. `cargo check` runs the borrow checker and safety analysis *without* generating the final binary. It is blazing fast and tells you if your code is valid.
- **Format your code**: Use `cargo fmt` to automatically format your code to the community standard.

---

## Key Takeaways

- Rust guarantees memory safety without a garbage collector.
- `rustc` is the compiler; it uses LLVM to generate fast machine code.
- `cargo` is the package manager and build tool. You should use it for every project.
- Macros like `println!` end with an exclamation mark.
- The `main` function is the starting point of every program.

---

## Mini Exercises

1. Install Rust using [rustup](https://rustup.rs/). Verify the installation by running `rustc --version` and `cargo --version`.
2. Create a new project using `cargo new day_1_practice`.
3. Modify the `src/main.rs` file to print three separate lines: your name, your favorite language, and why you are learning Rust.
4. Run your program using `cargo run`.

---

## Challenge Exercise

Create a program that runs, but try to purposefully introduce a syntax error (like removing a curly brace `}` or misspelling `fn`). Run `cargo check` and read the error message. Rust's compiler is your teacher—get used to reading its incredibly detailed error diagnostics!

---

## Interview Questions

1. **What is the main difference between Rust's memory management and Java's?**
2. **What does the `!` signify when calling `println!("Hello")`?**
3. **What is the difference between `cargo build` and `cargo check`?**
4. **Why does Rust use LLVM as its backend?**

---

## Real-World Usage

Rust is rapidly replacing C and C++ in systems where both security and performance are critical.
- **Linux Kernel**: Rust is the only language besides C officially supported for writing Linux kernel modules.
- **AWS & Cloudflare**: Used for highly concurrent network services (like Firecracker VMs and Cloudflare Workers) where a garbage collection pause would cause unacceptable latency.
- **WebAssembly**: Because it lacks a heavy runtime, Rust is the premier language for compiling down to `.wasm` to run natively in web browsers.

---

## Preview of Tomorrow

Today we set up the environment and printed static text. Tomorrow, in **Day 2: Variables & Data Types**, we will dive into how Rust handles memory in the stack, why variables are immutable by default, and how to perform calculations using Rust's rich type system.