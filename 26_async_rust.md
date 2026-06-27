<div align="center">
  <h1>30 Days Of Rust: Day 26 - Async Rust</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 25](25_cli_app.md) | [Day 27 >>](27_web_servers.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The difference between Multithreading (OS threads) and Asynchronous execution (Tasks).
- What a `Future` is in Rust and why it is lazy.
- How the `async` and `await` keywords work.
- Why Rust requires an external "Async Runtime" (like Tokio).
- How the Executor polls Futures to completion.

---

## Topics Covered

1. Concurrency vs Asynchronous Execution
2. The `Future` Trait
3. `async fn` and `.await`
4. The Tokio Runtime
5. Under the Hood: State Machines

---

## Deep Explanation

### Why Async?
On Day 22, we learned about Multithreading. If you want to handle 10,000 simultaneous network connections, you *could* spawn 10,000 OS threads. But OS threads are heavy; they consume a lot of RAM (for the stack) and CPU cycles (for context switching). Your server will crash.
**Asynchronous programming** allows a *single* OS thread to handle thousands of connections concurrently. 
When Task A asks the database for info, it doesn't block the thread while waiting for the network. It immediately yields control back to the CPU, allowing the thread to work on Task B. 

### `async` and `.await`
When you write `async fn`, you are telling the compiler: "This function might pause and yield execution."
An `async` function does NOT return its value. It returns a **Future**—a promise that it will compute the value eventually.
To actually get the value, you must append `.await` to the function call. Calling `.await` says: "Pause this current function until the Future is completely finished, but let the thread go do other things in the meantime."

### The Runtime (Tokio)
In JavaScript or Go, the async runtime is built into the language. In Rust, keeping the core language small and fast is a priority, so **Rust does not provide an async runtime by default.** 
The language provides the syntax (`async/await`) and the Interface (`Future`), but you must download a Crate to actually execute the Futures. The industry standard is **Tokio**.

---

## Internal Working: State Machines and Polling

Unlike JavaScript where Promises execute immediately, **Rust Futures are lazy**. If you call an `async fn` and do not `.await` it, absolutely nothing happens.
Under the hood, the compiler rewrites your `async fn` into an enormous `enum` representing a **State Machine**. 

When the Tokio Runtime (the Executor) receives your Future, it calls a method on it called `.poll()`.
1. The Future executes code until it hits an `.await` (e.g., waiting for a network byte). 
2. It returns `Poll::Pending` to the Executor.
3. The Executor moves on to poll other tasks.
4. When the network byte arrives, the OS notifies Tokio via `epoll`/`kqueue`.
5. Tokio calls `.poll()` on your Future again, and the State Machine resumes exactly where it left off!

---

## Visual Explanation

### Diagram 1: The Future State Machine

```mermaid
---
config:
  theme: base
---
stateDiagram-v2
    [*] --> Created : async fn called
    Created --> Pending : .await hit — waiting for I/O
    Pending --> Polling : Executor polls the Future
    Polling --> Pending : Poll::Pending — I/O not ready
    Polling --> Ready : Poll::Ready(value) — I/O done!
    Ready --> Completed : .await returns the value
    Completed --> [*] : Future is consumed

    Pending : Waiting for OS event (network, timer, disk)
    Polling : Executor calls .poll() on the Future
    Ready : Data arrived — state machine resumes
```

### Diagram 2: Tokio Executor — Multiplexing Futures on One Thread

```mermaid
---
config:
  theme: neutral
---
sequenceDiagram
    participant OS as OS (epoll/kqueue)
    participant Exec as Tokio Executor
    participant A as Future A (DB query)
    participant B as Future B (HTTP call)

    Exec->>A: poll(cx)
    A->>OS: TCP connect
    A-->>Exec: Poll::Pending (yields thread!)

    Exec->>B: poll(cx)
    B->>OS: HTTP GET request
    B-->>Exec: Poll::Pending (yields thread!)

    Note over Exec: Thread is FREE — no blocking!

    OS-->>Exec: TCP socket ready (Waker notified)
    Exec->>A: poll(cx) — resume state machine
    A-->>Exec: Poll::Ready(db_rows)

    OS-->>Exec: HTTP response ready
    Exec->>B: poll(cx) — resume state machine
    B-->>Exec: Poll::Ready(http_body)
```

### Diagram 3: Async vs Threads — Concurrency Models Compared

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Threads["OS Threads (1 thread per task)"]
        direction TB
        T1["Thread 1 — Task A
        8MB stack each"]
        T2["Thread 2 — Task B"]
        T3["Thread 3 — Task C"]
        CPU1["CPU context-switches
        every millisecond"]
        T1 & T2 & T3 --> CPU1
    end

    subgraph Async["Async Tasks (all on 1 thread)"]
        direction TB
        E["Tokio Executor
        (1 or few OS threads)"]
        FA["Future A"]
        FB["Future B"]
        FC["Future C"]
        E -->|"polls"| FA
        E -->|"polls"| FB
        E -->|"polls"| FC
        FA & FB & FC -->|"yield on .await"| E
    end

    Note1["Threads: Great for CPU-heavy work
    Async: Great for I/O-heavy work
    (10,000+ concurrent connections)"]

    classDef thread fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef async_c fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class T1,T2,T3 thread
    class E,FA,FB,FC async_c
```

---

## Code Examples

### 1. The Need for a Runtime

Because `main` is not asynchronous, you cannot use `.await` inside it. You must use a runtime to bridge the gap.

**`Cargo.toml`**
```toml
[dependencies]
# We use the 'tokio' crate with all features enabled (macros, rt-multi-thread, etc.)
tokio = { version = "1.0", features = ["full"] }
```

### 2. Basic Async/Await with Tokio

```rust
use tokio::time::{sleep, Duration};

// The procedural macro #[tokio::main] rewrites your main function 
// into a normal function that boots up the Tokio Runtime.
#[tokio::main]
async fn main() {
    println!("Starting...");

    // Calling the async function returns a Future. It does NOT execute yet.
    let future = fetch_data();
    
    // We MUST .await it to execute it.
    let data = future.await;
    
    println!("Received: {}", data);
}

// async fn returns an impl Future<Output = String>
async fn fetch_data() -> String {
    // tokio::time::sleep is an async sleep. It yields the thread, 
    // unlike std::thread::sleep which blocks the thread completely!
    sleep(Duration::from_secs(2)).await;
    String::from("Database Result")
}
```

### 3. Concurrent Execution (`tokio::spawn`)

If we just `.await` sequentially, we gain nothing. To run tasks concurrently on the Tokio runtime, we `spawn` them.

```rust
use tokio::time::{sleep, Duration};
use tokio::task;

#[tokio::main]
async fn main() {
    // spawn throws the Future onto the runtime to execute concurrently
    let handle1 = task::spawn(async {
        sleep(Duration::from_secs(2)).await;
        println!("Task 1 done!");
    });

    let handle2 = task::spawn(async {
        sleep(Duration::from_secs(1)).await;
        println!("Task 2 done!"); // This will print FIRST!
    });

    // We await the handles to ensure main doesn't exit before they finish
    let _ = handle1.await;
    let _ = handle2.await;
}
```

---

## Common Compiler Errors

### 1. Forgetting to `.await`
```rust
async fn do_work() {}
#[tokio::main]
async fn main() {
    do_work(); // ERROR/WARNING
}
```
**Compiler Output:** `unused implementer of 'Future' that must be used. futures do nothing unless you '.await' or poll them`
**Why it happens:** You created the State Machine, but you never told the Executor to run it!
**How to fix it:** Add `.await`.

### 2. Blocking the Async Thread
```rust
async fn bad_idea() {
    std::thread::sleep(std::time::Duration::from_secs(5)); // TERRIBLE IDEA
}
```
**Why it happens:** This compiles fine, but it is a catastrophic architectural error. `std::thread::sleep` blocks the *entire OS thread*. Because Tokio uses a small pool of threads to run thousands of Futures, blocking one thread prevents hundreds of other tasks from polling. 
**How to fix it:** Inside async functions, ALWAYS use async-aware libraries (like `tokio::time::sleep`, `tokio::fs`, `tokio::net`).

---

## Best Practices

- **Don't mix Sync and Async**: If you are writing an async application, use async-compatible crates (e.g., `reqwest` instead of `ureq`, `tokio::fs` instead of `std::fs`).
- **Use `Arc` and `Mutex` carefully**: If you use `std::sync::Mutex` across an `.await` point, you will lock the entire executor thread. Use `tokio::sync::Mutex` instead if you must hold a lock across an `.await`.

---

## Key Takeaways

- `async` creates a State Machine (a Future).
- `.await` pauses the function, yielding the thread to the Executor.
- Rust requires an external runtime like `Tokio` to execute Futures.
- Never use synchronous blocking code (like `std::thread::sleep`) inside an async function!

---

## Mini Exercises

1. Create a project and add `tokio = { version = "1.0", features = ["full"] }` to `Cargo.toml`.
2. Write two `async fn` functions. One prints "Ping" after 1 second, the other prints "Pong" after 2 seconds.
3. In `#[tokio::main]`, use `tokio::spawn` to run both functions concurrently. Wait for both handles.

---

## Challenge Exercise

Use the `tokio::join!` macro to run three async functions concurrently without needing to use `spawn`.
Write an async function that returns a number. Call it three times, pass the three Futures into `tokio::join!(f1, f2, f3)`, and print the combined results!

---

## Interview Questions

1. **Why does Rust not include an async runtime in the standard library?**
2. **What does an `async fn` actually return under the hood?**
3. **What happens if you call an `async fn` but forget to put `.await` at the end?**
4. **Why is calling `std::fs::read_to_string` inside an async function dangerous for performance?**

---

## Real-World Usage

Async Rust is the undisputed king of performance. Web frameworks like `Axum` and `Actix-Web` are built on top of Tokio. They routinely top the global TechEmpower benchmarks, serving millions of HTTP requests per second while using a fraction of the RAM required by Go, Java, or Node.js.

---

## Preview of Tomorrow

You understand the runtime. Now let's build something real with it! Tomorrow, in **Day 27: Web Servers**, we will use the `axum` framework (built on Tokio) to build a blazing-fast HTTP server!
