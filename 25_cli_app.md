<div align="center">
  <h1>30 Days Of Rust: Day 25 - CLI App Project</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 24](24_macros.md) | [Day 26 >>](26_async_rust.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to structure a real-world Rust project using `main.rs` and `lib.rs`.
- How to parse Command Line Arguments using the `clap` crate.
- How to read environment variables.
- How to combine Error Handling (`Result`), File I/O, and Iterators into a cohesive application.
- How to build a simple `grep` clone (a tool that searches files for text).

---

## Topics Covered

1. Reading Raw CLI Arguments (`std::env::args`)
2. The `clap` Crate (Industry Standard Arg Parsing)
3. Project Structure Separation
4. TDD (Test-Driven Development) in Rust
5. Compiling a Release Binary

---

## Deep Explanation

### Building a `grep` Clone (Minigrep)
To prove you understand Rust, we are going to build a classic Systems Programming tool: `minigrep`. 
It will take a search string and a filename from the terminal: `cargo run -- searchstring poem.txt`.
It will open the file, search every line, and print out the lines that contain the search string.

### Project Separation
As discussed on Day 20, professional Rust apps do not put all logic in `main.rs`. 
- `src/main.rs`: Responsible ONLY for calling the argument parser, setting up the configuration, and calling `my_app::run()`. If `run()` returns an error, `main` prints it and exits.
- `src/lib.rs`: Contains all the actual logic, structs, and testing. This makes the logic testable without having to run a binary!

### Argument Parsing (`clap`)
While you *can* parse arguments manually using `std::env::args()`, it is tedious to handle flags (like `-i` for case-insensitive), missing arguments, and generating `--help` menus. 
The Rust ecosystem relies on the `clap` crate (Command Line Argument Parser). Using its `Parser` procedural macro, you define a Struct, and `clap` automatically fills the struct with the terminal inputs!

---

## Internal Working: Exit Codes

When a CLI application finishes, it returns an integer to the Operating System (an Exit Code). 
- `0` means Success.
- `1` (or any non-zero) means Failure.
If `minigrep` fails to read a file, we shouldn't just `panic!` (which prints an ugly stack trace). Instead, we catch the error, print a friendly message via `eprintln!` (which prints to Standard Error, not Standard Out), and call `std::process::exit(1)`.

---

## Visual Explanation

### Diagram 1: CLI App Architecture

```mermaid
---
config:
  theme: forest
  layout: elk
---
flowchart LR
    subgraph CLI["CLI App"]
        Main["fn main()"]
        Parse["clap: parse args
        --query --file --case"]
        Config["Config struct
        query: String
        file_path: String"]
        Logic["lib.rs: run(config)
        Open file
        Search lines
        Print matches"]
        Output["Stdout matches
        or Stderr errors"]
    end

    Main --> Parse --> Config --> Logic --> Output

    classDef main fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef step fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef out fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class Main main
    class Parse,Config,Logic step
    class Output out
```

### Diagram 2: main.rs vs lib.rs Separation

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    subgraph MainRS["main.rs (thin glue)"]
        M1["Parse CLI args"]
        M2["Build Config struct"]
        M3["Call lib::run(config)"]
        M4["Handle top-level errors"]
    end
    subgraph LibRS["lib.rs (all logic -- testable!)"]
        L1["pub fn run(config: Config)"]
        L2["fn search(query, contents)"]
        L3["fn search_case_insensitive()"]
    end

    M3 -->|"calls"| L1
    L1 --> L2 & L3

    classDef main fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef lib fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    class M1,M2,M3,M4 main
    class L1,L2,L3 lib
```


---

## Code Examples

### 1. Setting up the Project and `clap`

First, create the project: `cargo new minigrep`
Then, add the dependencies: `cargo add clap -F derive`

### 2. `src/main.rs` (The Entry Point)

```rust
use clap::Parser;
use std::process;
use minigrep::Config; // Assuming our package is named 'minigrep'

/// A simple grep clone written in Rust
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Config {
    /// The string to search for
    query: String,

    /// The file path to search in
    file_path: String,
    
    /// Case insensitive search (Flag)
    #[arg(short, long)]
    ignore_case: bool,
}

fn main() {
    // clap magically parses the terminal arguments into our Struct!
    let config = Config::parse();

    // Call the run function in lib.rs
    if let Err(e) = minigrep::run(config) {
        // eprintln! prints to standard error stream
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
```

### 3. `src/lib.rs` (The Logic and Tests)

```rust
use std::error::Error;
use std::fs;

// Bring the Config struct from main into scope. 
// (In reality, Config should be defined in lib.rs for cleaner separation).
use crate::Config; 

// run returns Box<dyn Error> so it can handle File errors, Parsing errors, etc.
pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(()) // Everything succeeded
}

// Lifetimes: The returned vector of strings is tied to the lifetime of the 'contents' string!
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    // A beautiful functional iterator chain!
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }
}
```

### 4. Running the App

To run it and pass arguments, use `--`:
```bash
# This searches for the word "safe" in poem.txt
cargo run -- safe poem.txt

# To run it with the ignore-case flag:
cargo run -- safe poem.txt -i

# Look at the auto-generated help menu!
cargo run -- --help
```

---

## Common Compiler Errors

### 1. `clap` Struct not matching types
```rust
#[derive(Parser)]
struct Config {
    count: usize, // User passes "five" in terminal
}
```
**Runtime Output:** `error: invalid value 'five' for '<COUNT>': invalid digit found in string`
**Why it happens:** `clap` tries to parse the terminal string `"five"` into the `usize` type you requested. It fails safely and automatically prints a beautifully formatted error message to the user, completely saving you from writing validation code!

---

## Best Practices

- **Test-Driven Development (TDD)**: Notice how we wrote the `search` function independently of the file reading? This allowed us to write a Unit Test for it easily. Always separate your core logic from your I/O.
- **Release Builds**: When you are done building your app, run `cargo build --release`. The compiler takes 10x longer to compile, but runs advanced LLVM optimizations. The resulting binary in `target/release/` will be incredibly small and insanely fast.

---

## Key Takeaways

- Real projects separate I/O mapping (`main.rs`) from core logic (`lib.rs`).
- The `clap` crate uses Procedural Macros to magically convert terminal arguments into heavily validated Rust Structs.
- `eprintln!` and `process::exit(1)` are the professional way to crash a CLI app.
- Lifetimes (`<'a>`) are crucial when returning string slices that point to a larger loaded file.

---

## Mini Exercises

1. Create the `minigrep` project using `cargo new` and add `clap` to the dependencies.
2. Copy the code above into `src/main.rs` and `src/lib.rs`.
3. Create a text file called `poem.txt` with some random text.
4. Run your application from the terminal and search for a word!

---

## Challenge Exercise

Currently, `minigrep` reads the entire file into memory using `fs::read_to_string`.
Change the `run` function to use `File::open` and `BufReader` (which we learned on Day 19) to process the file line-by-line. This will make your `minigrep` capable of searching a 100-Gigabyte file without crashing!

---

## Interview Questions

1. **Why is it considered bad practice to put all your application logic inside `main.rs`?**
2. **What is the difference between `println!` and `eprintln!`?**
3. **In the `search` function, why is the return type `Vec<&'a str>` tied to the lifetime of `contents` and not `query`?**
4. **What does `cargo build --release` do differently than standard `cargo build`?**

---

## Real-World Usage

Command Line Interfaces are where Rust dominates. Tools like `ripgrep` (a grep clone), `bat` (a cat clone), and `fd` (a find clone) have taken over the developer ecosystem because Rust's speed allows them to search gigabytes of files instantly, while its safety prevents them from ever crashing. `clap` is the backbone of almost all of them.

---

## Preview of Tomorrow

Our CLI app works step-by-step. But what if we want to build a Web Server that needs to handle 10,000 users simultaneously without waiting for one to finish? Tomorrow, in **Day 26: Async Rust**, we will unlock the most powerful (and most complex) feature in modern software engineering!
