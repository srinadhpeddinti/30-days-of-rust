<div align="center">
  <h1>30 Days Of Rust: Day 30 - 5 Beginner Projects</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 29](29_publishing.md)

---

## Learning Objectives

By the end of this final day, you will synthesize your 30 days of learning by:
- Writing complete, functional Rust applications.
- Managing control flow, Ownership, and standard library I/O.
- Utilizing external crates (`rand`, `reqwest`, `tokio`, `axum`).
- Applying robust Error Handling and memory safety.

---

## The Projects

Today, we will build 5 complete projects. They progressively increase in difficulty, starting with standard library logic and ending with asynchronous web servers.

1. **Project 1:** CLI Number Guessing Game (Control Flow & CLI Input)
2. **Project 2:** CLI To-Do List (File I/O & Structs)
3. **Project 3:** CLI Calculator (Enums & Pattern Matching)
4. **Project 4:** Async Weather Fetcher (Async Rust & JSON Parsing)
5. **Project 5:** In-Memory URL Shortener (Web Servers & Shared State)

---

## Project 1: Number Guessing Game

**Goal:** Generate a random number. Ask the user to guess it. Tell them if they are too high, too low, or correct. Use an infinite loop until they guess correctly.

**Dependencies (`Cargo.toml`):**
```toml
[dependencies]
rand = "0.8"
```

**Code (`src/main.rs`):**
```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Welcome to the Guessing Game!");
    
    // Generate a random number between 1 and 100 inclusive
    let secret_number = rand::thread_rng().gen_range(1..=100);

    // Infinite loop until the user wins
    loop {
        println!("Please input your guess:");

        let mut guess = String::new();
        
        // Read user input from the terminal
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // Parse the String into a u32 integer. 
        // We use a match statement to handle non-number inputs gracefully!
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please type a valid number!");
                continue; // Skip the rest of this loop iteration
            }
        };

        println!("You guessed: {}", guess);

        // Compare the guess to the secret number using Pattern Matching
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break; // Exit the loop
            }
        }
    }
}
```

---

## Project 2: CLI To-Do List

**Goal:** Create a simple Task manager. Pass arguments via the command line to add tasks. The tasks are saved persistently to a text file.

**No external dependencies required.**

**Code (`src/main.rs`):**
```rust
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};

fn main() {
    // Read command line arguments (e.g., `cargo run -- add "Buy milk"`)
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("Usage: cargo run -- [add <task> | list]");
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "add" => {
            if args.len() < 3 {
                println!("Please provide a task to add.");
                return;
            }
            let task = &args[2];
            add_task(task).expect("Failed to write to file");
            println!("Task added: {}", task);
        }
        "list" => {
            list_tasks().expect("Failed to read file");
        }
        _ => println!("Unknown command. Use 'add' or 'list'."),
    }
}

fn add_task(task: &str) -> io::Result<()> {
    // Open the file in append mode. Create it if it doesn't exist.
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("todo.txt")?;

    writeln!(file, "{}", task)?;
    Ok(())
}

fn list_tasks() -> io::Result<()> {
    let file = fs::File::open("todo.txt");
    
    let file = match file {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("No tasks found. Try adding one!");
            return Ok(());
        }
        Err(e) => return Err(e),
    };

    let reader = BufReader::new(file);
    println!("\n--- Your Tasks ---");
    for (index, line) in reader.lines().enumerate() {
        println!("{}. {}", index + 1, line?);
    }
    println!("------------------\n");
    
    Ok(())
}
```

---

## Project 3: Basic CLI Calculator

**Goal:** Create an Enum representing mathematical Operations. Create a function that takes an operation and evaluates it.

**No external dependencies required.**

**Code (`src/main.rs`):**
```rust
// An Algebraic Data Type representing operations and their data
enum Operation {
    Add(f64, f64),
    Subtract(f64, f64),
    Multiply(f64, f64),
    Divide(f64, f64),
}

fn calculate(op: Operation) -> Result<f64, String> {
    // Pattern matching extracts the variables out of the Enum variants
    match op {
        Operation::Add(a, b) => Ok(a + b),
        Operation::Subtract(a, b) => Ok(a - b),
        Operation::Multiply(a, b) => Ok(a * b),
        Operation::Divide(a, b) => {
            if b == 0.0 {
                Err(String::from("Cannot divide by zero"))
            } else {
                Ok(a / b)
            }
        }
    }
}

fn main() {
    let ops = vec![
        Operation::Add(10.0, 5.0),
        Operation::Divide(10.0, 0.0),
        Operation::Multiply(3.0, 4.0),
    ];

    for op in ops {
        match calculate(op) {
            Ok(result) => println!("Result: {}", result),
            Err(e) => println!("Error: {}", e),
        }
    }
}
```

---

## Project 4: Async Weather Fetcher

**Goal:** Use Tokio and Reqwest to make an asynchronous HTTP call to an API, fetch JSON data, and parse it safely into a Rust Struct.

**Dependencies (`Cargo.toml`):**
```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1.0", features = ["derive"] }
```

**Code (`src/main.rs`):**
```rust
use serde::Deserialize;
use std::error::Error;

// We define a struct that matches the JSON schema of the API.
// Serde will automatically deserialize the raw bytes into this struct!
#[derive(Deserialize, Debug)]
struct IpInfo {
    ip: String,
    city: String,
    region: String,
    country_name: String,
}

// We use the Tokio async runtime
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Fetching your location data asynchronously...");

    // Reqwest makes the HTTP call without blocking the OS thread
    let response = reqwest::get("https://ipapi.co/json/")
        .await?;

    // Parse the JSON body into our struct
    let info: IpInfo = response.json().await?;

    println!("\n--- Location Data ---");
    println!("IP Address: {}", info.ip);
    println!("Location: {}, {}, {}", info.city, info.region, info.country_name);
    
    Ok(())
}
```

---

## Project 5: In-Memory URL Shortener

**Goal:** Build a high-performance web server using `axum`. Manage shared Application State across multiple threads to store and retrieve URLs.

**Dependencies (`Cargo.toml`):**
```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }
axum = "0.7"
serde = { version = "1.0", features = ["derive"] }
rand = "0.8"
```

**Code (`src/main.rs`):**
```rust
use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router, response::Redirect,
};
use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

// Application State: A Thread-Safe Hashmap wrapped in Arc and RwLock
type AppState = Arc<RwLock<HashMap<String, String>>>;

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
}

#[derive(Serialize)]
struct ShortenResponse {
    short_url: String,
}

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/shorten", post(shorten_url))
        .route("/:id", get(redirect_url))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("URL Shortener running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// POST Handler
async fn shorten_url(
    State(state): State<AppState>,
    Json(payload): Json<ShortenRequest>,
) -> Json<ShortenResponse> {
    // Generate a random 5-character string
    let id: String = rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(5)
        .map(char::from)
        .collect();

    // Lock the state for Writing
    state.write().unwrap().insert(id.clone(), payload.url);

    Json(ShortenResponse {
        short_url: format!("http://localhost:3000/{}", id),
    })
}

// GET Handler
async fn redirect_url(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Redirect, String> {
    // Lock the state for Reading (allows multiple concurrent readers!)
    let map = state.read().unwrap();
    
    if let Some(url) = map.get(&id) {
        // Issue a 303 Redirect to the browser
        Ok(Redirect::to(url))
    } else {
        Err(String::from("URL not found!"))
    }
}
```

---

## Conclusion

**Congratulations!** 🦀 

You have successfully completed the 30 Days of Rust curriculum. You started with learning how to print text to the terminal, and you ended by writing thread-safe, memory-safe, asynchronous web servers capable of handling tens of thousands of concurrent users. 

You are now a Rustacean. Welcome to the community!
