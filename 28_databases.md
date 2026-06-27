<div align="center">
  <h1>30 Days Of Rust: Day 28 - Databases</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 27](27_web_servers.md) | [Day 29 >>](29_publishing.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The Rust database ecosystem (ORMs vs Query Builders).
- Why `sqlx` is the industry standard for interacting with SQL databases in Rust.
- How compile-time SQL verification prevents runtime crashes.
- How to connect an Axum web server to a PostgreSQL connection pool.
- How to perform CRUD operations asynchronously.

---

## Topics Covered

1. ORMs (Diesel/SeaORM) vs Query Builders (SQLx)
2. Connection Pools (`PgPool`)
3. The `query!` Macro
4. Compile-time SQL Validation
5. Integrating SQLx with Axum State

---

## Deep Explanation

### The Database Ecosystem
In Python (Django) or Ruby (Rails), developers rely heavily on ORMs (Object-Relational Mappers). You write Python code, and the ORM generates SQL for you.
In Rust, ORMs exist (like `SeaORM` and `Diesel`), but many developers prefer **Query Builders** like `sqlx`. 

### Why SQLx?
`sqlx` allows you to write raw, raw SQL. It doesn't hide the database behind complex Rust structs. 
However, it has a superpower: **Compile-Time Checking**. 
When you write `sqlx::query!("SELECT id FROM users")`, the Rust compiler actually connects to your local database during compilation! It checks if the `users` table exists. It checks if the `id` column exists. If you misspelled the column, your Rust program *will not compile*. This gives you the speed and control of raw SQL, with the safety of a heavily-typed ORM.

### Connection Pools
Establishing a connection to a database over TCP takes time. If every web request opened a new connection, your server would be incredibly slow.
Instead, we create a **Connection Pool** (`PgPool` for Postgres) at the start of `main()`. The pool keeps, for example, 20 connections open permanently. When an Axum handler needs the database, it borrows a connection from the pool, uses it, and gives it back.

---

## Internal Working: Compile-time SQL

How does the `query!` macro verify SQL at compile time?
It is a Procedural Macro! When `rustc` hits the macro, it reads an environment variable `DATABASE_URL`. It connects to that database in the background, runs a `PREPARE` statement with your SQL string to ask the database for the expected return types (e.g., "Will this return an Integer or a String?"), and generates an anonymous Rust Struct perfectly matching the database schema. If the `PREPARE` statement fails, the macro panics and compilation stops.

---

## Visual Explanation

### Diagram 1: sqlx Query Lifecycle

```mermaid
---
config:
  theme: neutral
---
sequenceDiagram
    participant App as Rust App
    participant Pool as PgPool
    participant DB as PostgreSQL

    App->>Pool: PgPool::connect(DATABASE_URL).await
    Pool->>DB: Establish connection pool

    App->>Pool: sqlx::query_as!(User, SELECT ...)
    Note over App: Compile-time SQL verification!
    Pool->>DB: Execute SQL query
    DB-->>Pool: Row data
    Pool-->>App: Vec<User> deserialized

    App->>Pool: sqlx::query!(INSERT INTO ...)
    Pool->>DB: BEGIN transaction
    DB-->>Pool: COMMIT
    Pool-->>App: PgQueryResult
```

### Diagram 2: ORM Choices Comparison

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph SQLX["sqlx"]
        S1["Type-safe queries"]
        S2["Compile-time SQL check"]
        S3["Async-native"]
        S4["Raw SQL control"]
    end
    subgraph Diesel["Diesel"]
        D1["Typed query DSL"]
        D2["Migration tooling"]
        D3["No runtime SQL errors"]
    end
    subgraph SeaORM["SeaORM"]
        O1["Full async ORM"]
        O2["Entity-based API"]
        O3["Multi-database support"]
    end

    classDef ok fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class S1,S2,S3,S4,D1,D2,D3,O1,O2,O3 ok
```


---

## Code Examples

*(Note: To run these, you need a running Postgres database and the `sqlx` CLI installed).*

### 1. Setting up `Cargo.toml`

```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }
axum = "0.7"
serde = { version = "1.0", features = ["derive"] }
# SQLx requires the 'runtime-tokio' and 'postgres' features
sqlx = { version = "0.7", features = ["runtime-tokio", "postgres", "macros"] }
```

### 2. Connecting to the Database

```rust
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let db_url = "postgres://postgres:password@localhost/mydb";
    
    // Create a connection pool with a max of 5 concurrent connections
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(db_url)
        .await?;
        
    println!("Successfully connected to DB!");
    
    Ok(())
}
```

### 3. Executing Queries with Compile-Time Checking

```rust
// We define a struct to hold the data we get back.
#[derive(Debug)]
struct User {
    id: i32,
    username: String,
}

async fn fetch_users(pool: &sqlx::PgPool) -> Result<Vec<User>, sqlx::Error> {
    // The query_as! macro checks the DB and maps the result directly to our User struct!
    let users = sqlx::query_as!(
        User,
        "SELECT id, username FROM users WHERE active = true"
    )
    .fetch_all(pool) // Fetches all rows
    .await?;
    
    Ok(users)
}

async fn insert_user(pool: &sqlx::PgPool, name: &str) -> Result<(), sqlx::Error> {
    // We use $1 for parameterized queries to prevent SQL Injection
    sqlx::query!(
        "INSERT INTO users (username, active) VALUES ($1, true)",
        name
    )
    .execute(pool)
    .await?;
    
    Ok(())
}
```

### 4. Injecting the Pool into Axum Handlers

```rust
use axum::{routing::get, Router, extract::State, Json};
use sqlx::PgPool;

// Our Application State is just the PgPool!
// PgPool is wrapped in an Arc internally by sqlx, so we don't need to do it ourselves.
#[tokio::main]
async fn main() {
    let pool = sqlx::PgPool::connect("postgres://...").await.unwrap();
    
    let app = Router::new()
        .route("/users", get(get_users))
        .with_state(pool); // Inject the pool into the server

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// The Handler extracts the Pool from the state
async fn get_users(State(pool): State<PgPool>) -> Json<Vec<String>> {
    // Real code would use query_as! to get actual structs
    let usernames = vec![String::from("Alice"), String::from("Bob")];
    Json(usernames)
}
```

---

## Common Compiler Errors

### 1. Compile-Time SQL Failure
```rust
sqlx::query!("SELECT namme FROM users"); // Typo in 'namme'
```
**Compiler Output:** `error: column "namme" does not exist`
**Why it happens:** The compiler connected to your database, tried to PREPARE the statement, and Postgres rejected it.
**How to fix it:** Fix your SQL typo! This is amazing because it guarantees your SQL is 100% correct before you even deploy your app.

---

## Best Practices

- **Use Parameterized Queries**: NEVER use `format!()` to build SQL strings. E.g., `query!("SELECT * FROM users WHERE name = {}", name)`. This allows SQL Injection attacks. ALWAYS use bindings: `query!("... WHERE name = $1", name)`.
- **Offline Mode**: You don't want your CI pipeline (GitHub Actions) to need a real database just to compile your code. `sqlx` provides a `cargo sqlx prepare` command that saves the database schema to a `.json` file. Commit this file to git, and the compiler will use it instead of a live DB connection!

---

## Key Takeaways

- `sqlx` is an asynchronous, pure Rust query builder.
- The `query!` and `query_as!` macros verify your SQL syntax and types against the database *during compilation*.
- `PgPool` manages concurrent connections and is easily passed into Axum handlers via Application State.
- `PgPool` is internally wrapped in an `Arc`, making it cheap to clone and safe to share across threads.

---

## Mini Exercises

1. Look up the `sqlx` documentation and find out what `.fetch_one()` does compared to `.fetch_all()`. What happens if `.fetch_one()` finds zero rows?
2. Write a `query!` macro that updates a user's email based on their ID. It should take two parameters: `$1` (email) and `$2` (id).

---

## Challenge Exercise

*(Requires a local database)*
Combine Day 27 and Day 28! 
Build an Axum server with a route `POST /todos`. It should accept a JSON body `{ "task": "Buy milk" }`. 
In the handler, use `sqlx` to `INSERT` that task into a Postgres database table called `todos`. Return the newly created ID to the user.

---

## Interview Questions

1. **What is the primary advantage of `sqlx` over an ORM like Diesel?**
2. **How does `sqlx` verify your SQL at compile time?**
3. **Why do we use a Connection Pool (`PgPool`) instead of opening a new connection for every web request?**
4. **How does `sqlx` prevent SQL Injection vulnerabilities?**

---

## Real-World Usage

The combination of `axum`, `tokio`, and `sqlx` is currently the "Holy Trinity" of modern backend development in Rust. Startups and enterprise companies use this stack to build microservices that are incredibly fast, consume practically zero memory, and are mathematically proven to be free of data races, SQL injections, and null reference crashes.

---

## Preview of Tomorrow

You have built amazing software. Now, how do you share it with the world? Tomorrow, in **Day 29: Publishing**, we will learn how to write Documentation, configure your `Cargo.toml`, and publish your crates to `crates.io`!
