<div align="center">
  <h1>30 Days Of Rust: Day 27 - Web Servers</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 26](26_async_rust.md) | [Day 28 >>](28_databases.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The ecosystem of Rust Web Frameworks (`axum`, `actix-web`).
- How to build a scalable HTTP server using `axum`.
- How Extractors automatically parse JSON and URL parameters.
- How to manage shared, mutable Application State across thousands of requests.
- Why Rust servers use zero-copy serialization (`serde`).

---

## Topics Covered

1. The `axum` Framework
2. Routing and Handlers
3. Extractors (JSON, Path, Query)
4. Application State (`Arc<Mutex<T>>`)
5. Serialization and Deserialization (`serde`)

---

## Deep Explanation

### The Web Ecosystem
Unlike Node.js which has `Express`, or Python which has `FastAPI`, Rust has multiple competing, production-grade web frameworks. 
- **`actix-web`**: The oldest and most battle-tested. Insanely fast.
- **`axum`**: The modern standard. Built by the Tokio team, it integrates perfectly with the async ecosystem and has the best developer experience. We will use `axum`.

### Routing and Handlers
In `axum`, a **Handler** is just an `async fn` that takes parameters and returns something that can be converted into an HTTP Response (like a String, or JSON).
You map an HTTP verb and URL (e.g., `GET /users`) to a Handler using a **Router**. 

### Extractors and Serde
When a user sends a POST request with a JSON body, you need to parse it. 
Rust uses a framework called `serde` (Serialize/Deserialize). It is the fastest JSON parser in the world. 
If you add `#[derive(Deserialize)]` to a Struct, you can use `axum`'s `Json<T>` extractor in your function signature. `axum` will automatically read the HTTP body, parse the JSON, ensure it perfectly matches your struct, and give it to your function. If the JSON is invalid, `axum` instantly returns a `400 Bad Request` without you writing a single `if` statement!

---

## Internal Working: Application State

A web server handles requests concurrently. If you have an in-memory Cache (e.g., a `HashMap` of logged-in users), every single request needs access to it.
Because `axum` runs requests on different threads simultaneously, you cannot just pass a `&mut HashMap` around (The Borrow Checker will stop you). 
Instead, we wrap the State in `Arc<Mutex<HashMap>>` (or `Arc<RwLock<HashMap>>`). The `Arc` allows every request to own a pointer to the state, and the `Mutex` ensures they don't overwrite each other's data!

---

## Visual Explanation

### Diagram 1: Axum Request Lifecycle

```mermaid
---
config:
  theme: neutral
---
sequenceDiagram
    participant Client as HTTP Client
    participant Axum as Axum Router
    participant MW as Middleware (Tower)
    participant Handler as Handler fn
    participant DB as Database (sqlx)

    Client->>Axum: HTTP GET /users/42
    Axum->>MW: Run middleware stack
    MW->>MW: Auth, logging, CORS
    MW->>Handler: async fn get_user(Path(id))
    Handler->>DB: sqlx::query! SELECT WHERE id=42
    DB-->>Handler: Ok(User { id: 42 })
    Handler-->>Axum: Json(user) response
    Axum-->>Client: 200 OK JSON body
```

### Diagram 2: Axum Router Architecture

```mermaid
---
config:
  theme: forest
---
flowchart TD
    Router["Router::new()"]

    Router --> R1["/ GET -> index_handler"]
    Router --> R2["/users GET -> list_users
    POST -> create_user"]
    Router --> R3["/users/:id
    GET -> get_user
    PUT -> update_user
    DELETE -> delete_user"]

    Router --> State["with_state(AppState)
    Shared DB pool and config"]
    Router --> Layer["layer(middleware)
    Tower middleware stack"]

    classDef route fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef mid fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class R1,R2,R3 route
    class State,Layer mid
```


---

## Code Examples

### 1. Setting up the Project
```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }
axum = "0.7"
serde = { version = "1.0", features = ["derive"] }
```

### 2. A Basic Server with Extractors

```rust
use axum::{
    routing::{get, post},
    Router, Json, extract::Path,
};
use serde::{Deserialize, Serialize};

// The struct we expect the user to send in the POST body
#[derive(Deserialize)]
struct CreateUser {
    username: String,
}

// The struct we will send back as a response
#[derive(Serialize)]
struct UserResponse {
    id: u64,
    username: String,
}

#[tokio::main]
async fn main() {
    // Build our application with a route
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" })) // Inline handler
        .route("/users", post(create_user))
        .route("/users/:id", get(get_user));

    // Run it
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on port 3000...");
    axum::serve(listener, app).await.unwrap();
}

// Handler for POST /users
async fn create_user(
    // Axum automatically parses the JSON body into our struct!
    Json(payload): Json<CreateUser>,
) -> Json<UserResponse> {
    let user = UserResponse {
        id: 1337,
        username: payload.username,
    };
    // Send it back as JSON
    Json(user)
}

// Handler for GET /users/:id
async fn get_user(
    // Axum automatically extracts the 'id' from the URL!
    Path(id): Path<u64>,
) -> String {
    format!("Fetching user with ID: {}", id)
}
```

### 3. Application State (In-Memory Database)

```rust
use axum::{routing::get, Router, extract::State};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

// 1. Define the state
type AppState = Arc<Mutex<HashMap<String, u32>>>;

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(HashMap::new()));

    // 2. Attach the state to the router
    let app = Router::new()
        .route("/visits", get(track_visit))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// 3. Extract the state in the handler
async fn track_visit(State(state): State<AppState>) -> String {
    // Lock the mutex to mutate the hashmap
    let mut map = state.lock().unwrap();
    
    let count = map.entry(String::from("home_page")).or_insert(0);
    *count += 1;
    
    format!("The home page has been visited {} times", count)
}
```

---

## Common Compiler Errors

### 1. Handler Type Mismatch
```rust
async fn handler() -> i32 { 5 }
let app = Router::new().route("/", get(handler)); // ERROR
```
**Compiler Output:** `the trait bound 'i32: IntoResponse' is not satisfied`
**Why it happens:** You can't just return an integer to an HTTP client. It doesn't know what the Content-Type should be.
**How to fix it:** Return something `axum` knows how to format, like a `String`, or wrap it in `Json()`.

---

## Best Practices

- **Use `RwLock` instead of `Mutex` for State**: A `Mutex` locks data for both reading and writing. A `RwLock` (Read-Write Lock) allows 10,000 threads to read the data simultaneously, and only locks when someone needs to write. For web servers where reads are 99% of traffic, `RwLock` is much faster.
- **Separate Handlers**: Put your Router setup in `main.rs`, but put all your handlers in `src/handlers.rs` or `src/controllers/`. 

---

## Key Takeaways

- `axum` is the standard web framework, built on `tokio`.
- Handlers are just `async` functions that return `IntoResponse`.
- Extractors (`Path`, `Json`, `State`) are parameters in your handler signature that `axum` magically fills for you by parsing the HTTP Request.
- `serde` is used to convert JSON to Structs and vice-versa.

---

## Mini Exercises

1. Set up an axum server with a route `GET /ping` that returns `"pong"`.
2. Create a struct `Message { text: String }`. Add `#[derive(Serialize)]`.
3. Create a route `GET /api/hello` that returns `Json(Message { text: String::from("Hello APIs!") })`.

---

## Challenge Exercise

Build a tiny URL Shortener API in memory. 
Create an `AppState` holding an `Arc<RwLock<HashMap<String, String>>>` (mapping short_url to long_url).
- `POST /shorten`: Accepts `{ "url": "https://google.com" }`. Generates a random 5-letter string, saves it in state, and returns the short string.
- `GET /:id`: Extracts the 5-letter ID from the path. Looks it up in State. If found, return it. If not, return "Not Found".

---

## Interview Questions

1. **How do Extractors in `axum` improve developer experience compared to Node.js/Express?**
2. **Why must Application State be wrapped in an `Arc`?**
3. **What is the difference between `Mutex` and `RwLock` in the context of a web server?**
4. **What does the `serde` crate do?**

---

## Real-World Usage

Discord completely rewrote their "Read States" service (which keeps track of which messages you have read in which channels) from Go to Rust using `axum`. They experienced massive performance improvements, eliminated latency spikes caused by Go's Garbage Collector, and handled millions of concurrent WebSocket connections efficiently.

---

## Preview of Tomorrow

In-memory states are wiped out when the server restarts. Tomorrow, in **Day 28: Databases**, we will learn how to connect our Rust server to Postgres using the brilliant `sqlx` crate, which checks our SQL queries *at compile time*!
