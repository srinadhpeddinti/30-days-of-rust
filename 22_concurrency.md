<div align="center">
  <h1>30 Days Of Rust: Day 22 - Concurrency</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 21](21_smart_pointers.md) | [Day 23 >>](23_automated_testing.md)

---

## Learning Objectives

By the end of this day, you will understand:
- Fearless Concurrency: How Rust prevents Data Races at compile time.
- How to spawn OS threads using `thread::spawn`.
- How to pass messages between threads using Channels (`mpsc`).
- How to share state safely across threads using `Arc` (Atomic Reference Counted).
- How to safely mutate shared state across threads using `Mutex`.

---

## Topics Covered

1. Spawning Threads and `join`
2. Message Passing (`mpsc` Channels)
3. Shared-State Concurrency (`Mutex`)
4. Thread-Safe Multiple Ownership (`Arc`)
5. The `Send` and `Sync` Traits

---

## Deep Explanation

### Fearless Concurrency
Concurrency is notoriously difficult. In C++ or Java, if two threads try to modify the same variable at the exact same time, you get a **Data Race**. This corrupts memory, causes unpredictable behavior, and is incredibly hard to debug.
Rust's Ownership and Borrowing rules apply to threads too! If a variable is borrowed mutably by one thread, the compiler physically prevents any other thread from accessing it. **If it compiles, it is thread-safe.**

### Message Passing (Channels)
A popular approach to concurrency (championed by the Go language) is: *"Do not communicate by sharing memory; instead, share memory by communicating."*
Rust implements this via **Channels**. A channel has a Transmitter (`tx`) and a Receiver (`rx`). One thread sends data down the channel, and another thread receives it. When data is sent, ownership is transferred down the channel!

### Shared State (`Arc` and `Mutex`)
Sometimes, sharing memory is necessary. 
- **`Mutex` (Mutual Exclusion)**: A Mutex wraps your data. To read or write the data, a thread must request the "Lock". Only one thread can hold the lock at a time, preventing data races.
- **`Arc` (Atomic Reference Counted)**: On Day 21, we used `Rc` for multiple owners. But `Rc` isn't thread-safe (its internal counter could suffer a data race). `Arc` uses atomic CPU instructions to safely update the counter across threads.

Combining them creates the ultimate concurrent type: `Arc<Mutex<T>>`.

---

## Internal Working: The `Send` and `Sync` Traits

How does Rust know `Rc` is not thread-safe, but `Arc` is?
Through two special "Marker Traits":
- `Send`: Indicates that ownership of the type can be transferred to another thread.
- `Sync`: Indicates that it is safe for the type to be referenced from multiple threads (i.e., `&T` is `Send`).

Almost all primitive types in Rust are `Send` and `Sync`. `Rc` explicitly opts out of `Send`, which is why the compiler stops you from moving it into a `thread::spawn` closure!

---

## Visual Explanation

### Diagram 1: Message Passing via Channels (sequenceDiagram)

```mermaid
---
config:
  theme: neutral
---
sequenceDiagram
    participant Main as Main Thread
    participant Chan as Channel (mpsc)
    participant Worker as Worker Thread

    Main->>Worker: thread::spawn(move || { ... })
    Note over Worker: Closure captures `tx` (sender)
    Worker->>Chan: tx.send("hello from thread")
    Note over Worker: Ownership of data moves INTO channel
    Chan->>Main: rx.recv() — blocks until message arrives
    Main->>Main: process received data
    Note over Main: Message received safely
    Worker-->>Main: thread finishes, handle.join()
```

### Diagram 2: `Arc<Mutex<T>>` — Shared Mutable State Across Threads

```mermaid
---
config:
  theme: neutral
  layout: elk
---
flowchart TD
    subgraph Threads["Worker Threads"]
        T1["Thread 1
        Arc clone"]
        T2["Thread 2
        Arc clone"]
        T3["Thread 3
        Arc clone"]
    end

    subgraph Heap["Shared Heap Memory"]
        ARC["Arc<Mutex<i32>>
        ref_count = 3"]
        LOCK["🔒 Mutex Lock"]
        DATA["i32 = 42"]
        ARC --> LOCK --> DATA
    end

    T1 -->|"1. arc.lock().unwrap()"| LOCK
    T2 -. "2. Blocked
    (waiting for lock)" .-> LOCK
    T3 -. "2. Blocked
    (waiting for lock)" .-> LOCK

    Unlock["✅ T1 releases lock
    T2 or T3 can proceed"]
    LOCK -.-> Unlock

    classDef thread fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef locked fill:#F39C12,stroke:#D35400,stroke-width:2px,color:#fff
    classDef data fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class T1,T2,T3 thread
    class LOCK locked
    class DATA,ARC data
```

### Diagram 3: The `Send` and `Sync` Marker Traits

```mermaid
---
config:
  theme: neutral
---
flowchart LR
    subgraph Send["Send Trait"]
        SD["Ownership can be transferred
        to another thread"]
        SY["✅ String, Vec, Arc, Mutex
        ❌ Rc (not Send!), raw *mut T"]
        SD --> SY
    end

    subgraph Sync["Sync Trait"]
        SYD["&T is safe to share
        across multiple threads"]
        SYY["✅ i32, &str, Arc<T> if T: Sync
        ❌ RefCell (not Sync!), Cell"]
        SYD --> SYY
    end

    Compiler["Rust Compiler
    checks Send + Sync
    at compile time"]
    Send & Sync --> Compiler
    Result["✅ If it compiles,
    it is thread-safe"]
    Compiler --> Result

    classDef safe fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef unsafe fill:#FADBD8,stroke:#C0392B,stroke-width:2px
    class Send,Sync safe
    class Result safe
```

---

## Code Examples

### 1. Spawning Threads

```rust
use std::thread;
use std::time::Duration;

fn main() {
    // Spawn a new OS thread
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..3 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }

    // Wait for the spawned thread to finish before exiting main
    handle.join().unwrap();
}
```

### 2. Message Passing (Channels)

```rust
use std::sync::mpsc; // Multiple Producer, Single Consumer
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let msg = String::from("Hello from thread!");
        tx.send(msg).unwrap(); // Ownership of `msg` moves into the channel!
        // println!("{}", msg); // ERROR: value borrowed here after move
    });

    // Block the main thread until a message is received
    let received = rx.recv().unwrap();
    println!("Got: {}", received);
}
```

### 3. Shared State (`Arc` + `Mutex`)

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // A thread-safe counter initialized to 0
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    // Spawn 10 threads, each incrementing the counter
    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        
        let handle = thread::spawn(move || {
            // Lock the mutex. This blocks the thread until the lock is available.
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
            // The lock is automatically released when `num` goes out of scope here!
        });
        
        handles.push(handle);
    }

    // Wait for all threads to finish
    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final Result: {}", *counter.lock().unwrap()); // 10
}
```

---

## Common Compiler Errors

### 1. Moving non-Send types across threads
```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let x = Rc::new(5);
    thread::spawn(move || {
        println!("{}", x);
    });
}
```
**Compiler Output:** `'Rc<i32>' cannot be sent between threads safely. the trait 'Send' is not implemented`
**Why it happens:** The compiler detects that `Rc` updates its reference counter using non-atomic instructions. If two threads dropped their `Rc` clone at the exact same millisecond, the counter would corrupt.
**How to fix it:** Swap `Rc` for `Arc` (Atomic Rc).

---

## Best Practices

- **Avoid Deadlocks**: If Thread A locks Mutex 1 and waits for Mutex 2, and Thread B locks Mutex 2 and waits for Mutex 1, your program will freeze forever (Deadlock). Rust prevents data races, but it does **not** prevent deadlocks! Always acquire locks in the same order.
- **Keep Lock Scopes Small**: If you lock a Mutex, do the minimal amount of work necessary, and drop the lock immediately. If you do a 5-second HTTP request while holding a lock, every other thread in your app will freeze for 5 seconds waiting for it.

---

## Key Takeaways

- `thread::spawn` creates an OS thread, taking a closure.
- `mpsc` channels safely transfer ownership of data between threads.
- `Mutex` allows safe mutation of shared data by ensuring exclusive access.
- `Arc` allows multiple threads to own the same piece of data.
- The `Send` and `Sync` traits are how the compiler enforces thread safety.

---

## Mini Exercises

1. Spawn a thread that prints "Hello from the background". Use `.join().unwrap()` to ensure it prints before `main` exits.
2. Create an `mpsc::channel`. Send the number `42` from a spawned thread to the main thread, and print it.
3. Create a `Mutex<i32>` wrapping the number `10`. Call `.lock().unwrap()`, dereference it (`*`), and change it to `20`.

---

## Challenge Exercise

Use an `Arc<Mutex<String>>` to share a string across 3 threads. 
In a loop, spawn 3 threads. Pass a clone of the `Arc` into each thread.
Inside the thread, lock the Mutex and `.push_str("Rust! ")` to the string.
Join all threads in `main` and print the final string. It should say "Rust! Rust! Rust! ".

---

## Interview Questions

1. **What is the difference between `Rc` and `Arc`? Why not use `Arc` all the time?**
2. **What does `Mutex::lock().unwrap()` return? How does the lock get released?**
3. **If Rust guarantees memory safety, can a Rust program still suffer from Deadlocks?**
4. **What do the `Send` and `Sync` marker traits do?**

---

## Real-World Usage

Fearless Concurrency is the primary reason large tech companies adopt Rust. Writing a multi-threaded web server in C++ requires incredible discipline and months of debugging race conditions. In Rust, you can use `Arc<Mutex<DatabaseConnection>>` and sleep soundly at night, knowing the compiler will refuse to build the app if there is even a 0.001% chance of a data race.

---

## Preview of Tomorrow

Our code is getting complex, and we need to ensure it actually works. Tomorrow, in **Day 23: Automated Testing**, we will learn how to write Unit Tests and Integration Tests to mathematically prove our functions do what we expect!
