<div align="center">
  <h1>30 Days Of Rust: Day 19 - File I/O</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 18](18_advanced_error_handling.md) | [Day 20 >>](20_modules_crates.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to read data from a file (Entirely vs Line-by-Line).
- How to write and append data to a file.
- The `std::fs` and `std::io` modules.
- How the Operating System manages File Descriptors.
- Why Rust automatically closes files for you when they go out of scope.

---

## Topics Covered

1. Reading a File to a String (`fs::read_to_string`)
2. Reading Line-by-Line (Buffered Readers)
3. Writing to a File (`File::create`, `write_all`)
4. Appending to a File (`OpenOptions`)
5. File Descriptors and the `Drop` Trait

---

## Deep Explanation

### Reading and Writing Files
File Input/Output (I/O) is a common task in software engineering. Because the filesystem belongs to the Operating System (not your program), interacting with files is inherently dangerous. Files might not exist, you might lack permissions, or the disk might be full.
Because of this, almost every File I/O operation in Rust returns a `Result<T, std::io::Error>`.

### Buffered Reading
If you have a 10-Gigabyte log file, you cannot load it all into a `String` at once; your computer will run out of RAM and crash. 
Instead, we use a **Buffered Reader** (`BufReader`). It loads a tiny chunk of the file into memory, lets you process it (e.g., line-by-line), and then loads the next chunk. 

### Where is the `close()` method?
In C, Python, or Java, after you open a file, you must explicitly call `file.close()`. If you forget, the Operating System will eventually run out of "File Descriptors" and your program will crash.
**Rust does not have a `close()` method.** 
Why? Because `File` is just a Struct. When the `File` variable goes out of scope, Rust automatically calls the `Drop` trait on it, which safely tells the OS to close the file handle. You can literally never forget to close a file in Rust!

---

## Internal Working: The OS File Descriptor

When you call `File::open()`, Rust makes a "System Call" to the OS kernel. The kernel checks permissions, finds the file on the SSD/HDD, and returns a simple Integer (e.g., `3`). This integer is the **File Descriptor**.
Rust's `File` struct is basically just a wrapper around this integer `3`. When the `File` struct is Dropped, Rust makes another System Call telling the OS: "I am done with Descriptor 3, please free it."

---

## Visual Explanation

### Diagram 1: File I/O Lifecycle

```mermaid
---
config:
  theme: forest
---
stateDiagram-v2
    [*] --> Opening : File::open() or File::create()
    Opening --> Reading : Ok(file) exists
    Opening --> Writing : Ok(file) created
    Opening --> ErrorState : Err(e) permission or not found
    Reading --> Closed : read_to_string() complete
    Writing --> Closed : write_all() complete
    Closed --> [*] : File drops -- OS fd released automatically
    ErrorState --> [*] : handle with ? or match

    Closed : OS file descriptor released
    ErrorState : io::Error returned to caller
```

### Diagram 2: BufReader vs Direct Read

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph Direct["Direct Read (small files)"]
        DR["fs::read_to_string(path)
        Reads ENTIRE file into String
        Simple, one-liner
        Risk: OOM on huge files"]
    end
    subgraph Buffered["BufReader (large files)"]
        BR["BufReader::new(file)
        .lines() iterator
        Reads line-by-line
        Constant memory usage"]
    end

    classDef direct fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef buf fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class DR direct
    class BR buf
```


---

## Code Examples

### 1. The Easy Way: Reading/Writing Entire Files

If the file is small (like a config file), you can use the high-level `std::fs` convenience methods.

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    // Write an entire string to a file (Creates or overwrites)
    fs::write("config.txt", "port=8080\nhost=localhost")?;
    
    // Read the entire file into a String
    let contents = fs::read_to_string("config.txt")?;
    
    println!("File Contents:\n{}", contents);
    
    // Delete the file
    fs::remove_file("config.txt")?;
    
    Ok(())
}
```

### 2. The Safe Way: Buffered Line-by-Line Reading

```rust
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    // 1. Open the file (Returns a File struct)
    let file = File::open("large_log.txt")?;
    
    // 2. Wrap it in a BufReader
    let reader = BufReader::new(file);
    
    // 3. Iterate over the lines lazily
    for line_result in reader.lines() {
        let line = line_result?; // Unwrap the line safely
        println!("Read: {}", line);
    }
    
    // The 'file' goes out of scope here and is automatically closed!
    Ok(())
}
```

### 3. Appending to a File (`OpenOptions`)

If you want to add text to the end of a file without overwriting it, you must configure the OS file handle using `OpenOptions`.

```rust
use std::fs::OpenOptions;
use std::io::Write;

fn main() -> std::io::Result<()> {
    // Configure how we want to open the file
    let mut file = OpenOptions::new()
        .create(true)   // Create it if it doesn't exist
        .append(true)   // Put cursor at the end of the file
        .open("logs.txt")?;
        
    // Write bytes to the file
    file.write_all(b"User logged in at 10:00 AM\n")?;
    
    Ok(())
}
```

---

## Common Compiler Errors

### 1. Forgetting `?` on File Operations
```rust
use std::fs;
let contents = fs::read_to_string("data.txt");
println!("{}", contents); // ERROR!
```
**Compiler Output:** `cannot format with default formatter. Result<String, Error> does not implement Display`
**Why it happens:** `read_to_string` doesn't return a string; it returns a `Result`.
**How to fix it:** Add a `?` to unwrap it (if your function returns `Result`), or use `.unwrap()`.

---

## Best Practices

- **Use `fs::read_to_string` for configs**: Don't bother with `BufReader` if the file is a 2KB JSON config. Just read it all into RAM instantly.
- **Use `BufReader` for data processing**: If you are reading CSV files, Server Logs, or anything user-generated, always use `BufReader` to protect your RAM usage.
- **Paths**: Rust provides a `std::path::Path` and `PathBuf` type. Use these instead of raw Strings when manipulating file paths to ensure cross-platform compatibility (Windows uses `\` while Mac/Linux use `/`).

---

## Key Takeaways

- File operations always return `Result` because the OS might reject the request.
- Rust automatically closes files using the `Drop` trait when the `File` variable goes out of scope.
- `BufReader` prevents RAM exhaustion by reading files in tiny chunks.
- `OpenOptions` allows granular control (Read, Write, Append, Create) over the OS File Handle.

---

## Mini Exercises

1. Write a program that uses `fs::write` to create a file called `greeting.txt` containing the text "Hello, Rust!".
2. Use `fs::read_to_string` to read the file and print it to the console.
3. Modify the program to use `OpenOptions` to append " Have a great day!" to the file. Run it, then read the file again.

---

## Challenge Exercise

Create a text file with 5 lines of text (you can do this manually in your editor).
Write a Rust program that uses `File::open` and `BufReader::new`.
Use a `for` loop to read the file line by line. As you read each line, print it along with its line number (e.g., `1: First line`).

---

## Interview Questions

1. **Why does Rust not require you to call `.close()` on a file?**
2. **When should you use `fs::read_to_string` vs `BufReader`?**
3. **What is `OpenOptions` used for?**
4. **Why do all `std::io` methods return a `Result`?**

---

## Real-World Usage

The `std::fs` module is the core of database engines written in Rust (like TiKV). They use advanced file locking mechanisms and `OpenOptions` to ensure that data is safely written to the disk (flushed) even if the power cable is pulled from the server during a write!

---

## Preview of Tomorrow

Our single `main.rs` file is getting huge! How do we split our Rust code into multiple files and folders? Tomorrow, in **Day 20: Modules and Crates**, we will learn the Rust module system and how to download 3rd party code from `crates.io`!
