<div align="center">
  <h1>30 Days Of Rust: Day 7 - HashMaps and Sets</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 6](06_tuples_arrays.md) | [Day 8 >>](08_conditionals.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to store data as Key-Value pairs using `HashMap`.
- How to ensure collections of unique items using `HashSet`.
- The ownership implications of inserting data into a HashMap.
- How to safely update or insert data using the `.entry()` API.
- The internal workings of a Hashing Algorithm.

---

## Topics Covered

1. Introduction to HashMaps
2. Creating and Inserting Data
3. Accessing Data Safely (`.get()`)
4. Updating Values (Overwriting vs `.entry().or_insert()`)
5. Ownership in HashMaps
6. HashSets (Unique Collections)
7. Set Operations (Union, Intersection, Difference)

---

## Deep Explanation

### HashMaps
A `HashMap<K, V>` stores a mapping of keys of type `K` to values of type `V`. It does this via a **hashing function**, which determines how it places these keys and values into memory.
If you know Python, this is a `dict`. In JavaScript, it's a `Map` or an `Object`.

**Why developers care:** HashMaps provide extremely fast (average $O(1)$) lookups. If you have an array of 1,000,000 users and you want to find "Alice", you have to check every single one. If you have a HashMap, you instantly jump to Alice's memory address using her name as the key.

### HashSets
A `HashSet<T>` is essentially a `HashMap` where we only care about the keys, not the values. It guarantees that every item in the set is **unique**. If you insert "Apple" three times into a HashSet, it will only contain one "Apple".

### Ownership in Collections
When you insert owned values (like `String`) into a HashMap, the HashMap **takes ownership** of those values. The original variables are moved and can no longer be used. If you insert references (like `&str`), the values are not moved, but the references must be valid for as long as the HashMap is valid (Lifetimes, which we cover on Day 16).

---

## Internal Working: How Hashing Works

When you call `map.insert("Alice", 100)`, Rust doesn't just put "Alice" in the next available slot.
1. It passes "Alice" through a mathematical function (the Hasher). By default, Rust uses a cryptographically resistant hashing algorithm (SipHash) to prevent Denial of Service (DoS) attacks.
2. The Hasher spits out a pseudo-random integer (e.g., `8347592837`).
3. Rust uses that integer to determine exactly where in the Heap memory to store the value `100`.
4. When you call `map.get("Alice")`, it runs the same math, gets `8347592837`, and instantly looks at that memory address. No searching required!

---

## Visual Explanation

### Diagram 1: HashMap -- Hash Function to Bucket

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Keys["Keys"]
        K1["Alice"]
        K2["Bob"]
        K3["Charlie"]
    end

    Hash["SipHash-1-3
    Hash Function"]

    subgraph Table["Hash Table Buckets"]
        B1["Bucket 1: Alice -> 85"]
        B2["Bucket 2: Bob -> 92"]
        B3["Bucket 3: Charlie -> 78"]
    end

    K1 --> Hash --> B1
    K2 --> Hash --> B2
    K3 --> Hash --> B3

    classDef key fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef hash fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    classDef bucket fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class K1,K2,K3 key
    class Hash hash
    class B1,B2,B3 bucket
```

### Diagram 2: HashMap vs HashSet

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    subgraph HM["HashMap K V"]
        HMD["Key-Value pairs
        Lookup by key O(1) avg
        e.g. scores: HashMap<String, i32>"]
    end
    subgraph HS["HashSet T"]
        HSD["Unique values only
        Membership test O(1) avg
        e.g. unique_words: HashSet<String>"]
    end

    Note["HashSet is just HashMap with unit value () internally"]
    HS -.-> Note

    classDef hm fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef hs fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class HMD hm
    class HSD hs
```


---

## Code Examples

### 1. Creating and Accessing a HashMap

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    
    // Inserting key-value pairs
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    
    let team_name = String::from("Blue");
    
    // .get() returns an Option<&V>. 
    // It is Some(&value) if the key exists, or None if it doesn't.
    let score = scores.get(&team_name);
    
    match score {
        Some(s) => println!("The Blue team's score is {}", s),
        None => println!("Team not found"),
    }
}
```

### 2. Updating a HashMap (The Entry API)

```rust
use std::collections::HashMap;

fn main() {
    let text = "hello world wonderful world";
    let mut map = HashMap::new();

    // Word frequency counter
    for word in text.split_whitespace() {
        // .entry() returns an Entry enum.
        // .or_insert(0) inserts 0 if the word isn't there, and returns a mutable reference (&mut V) to the value.
        // We then dereference it (*) and add 1.
        let count = map.entry(word).or_insert(0);
        *count += 1; 
    }

    println!("{:?}", map); // {"world": 2, "hello": 1, "wonderful": 1}
}
```

### 3. Using HashSets

```rust
use std::collections::HashSet;

fn main() {
    let mut books = HashSet::new();
    
    books.insert("A Song of Ice and Fire");
    books.insert("The Emerald City of Oz");
    
    // Adding a duplicate returns false and does nothing
    let is_new = books.insert("A Song of Ice and Fire");
    println!("Was it newly inserted? {}", is_new); // false
    
    if !books.contains("The Hobbit") {
        println!("We don't have The Hobbit!");
    }
}
```

---

## Common Compiler Errors

### 1. Using a Value After Moving it into a HashMap
```rust
let name = String::from("Alice");
let mut map = HashMap::new();
map.insert(name, 10);
println!("Name: {}", name); // ERROR!
```
**Compiler Output:** `borrow of moved value: 'name'`
**Why it happens:** The `HashMap` now owns the String "Alice". It is responsible for dropping it from memory. You cannot use it anymore.
**How to fix it:** If you still need `name`, you must clone it: `map.insert(name.clone(), 10);` or pass references if appropriate.

---

## Best Practices

- **Use the Entry API**: Instead of writing an `if / else` block to check if a key exists before inserting it, use `map.entry(key).or_insert(value)`. It is cleaner and performs the hash calculation only once instead of twice!
- **Default Hashers**: Rust's default hasher is highly secure but not the absolute fastest. If you are writing a video game or a heavily performance-constrained app where DoS attacks aren't a concern, you can swap it for a faster hasher like `fxhash`.

---

## Key Takeaways

- HashMaps store Data via Key-Value pairs for $O(1)$ lookups.
- HashSets store only Keys to guarantee uniqueness.
- Inserting owned data into a HashMap moves ownership of that data.
- The `.entry().or_insert()` pattern is the idiomatic way to safely update or insert default values.

---

## Mini Exercises

1. Create a `HashMap` mapping 3 countries (Strings) to their capital cities (Strings).
2. Write a loop that iterates over the HashMap and prints "The capital of X is Y".
3. Use `.entry().or_insert()` to try to add a capital for a country that already exists. Print the map to ensure the original capital was NOT overwritten.

---

## Challenge Exercise

Create two HashSets of integers: `set_a` containing `1, 2, 3` and `set_b` containing `2, 3, 4`.
Using the standard library methods for HashSet, calculate and print:
1. The **Intersection** (elements in both).
2. The **Difference** (elements in A but not B).
3. The **Union** (all unique elements).

---

## Interview Questions

1. **What is the time complexity of a HashMap lookup, and why?**
2. **Why does Rust use SipHash (a cryptographically secure hasher) by default?**
3. **What happens to the ownership of a `String` when it is used as a key in a `HashMap::insert`?**
4. **Explain how `map.entry(k).or_insert(v)` is more efficient than checking `map.contains_key(k)`.**

---

## Real-World Usage

HashMaps are ubiquitous. They are used in compilers to store symbol tables (mapping variable names to their memory addresses), in web frameworks to store HTTP headers (mapping "Content-Type" to "application/json"), and in databases for fast in-memory indexing.

---

## Preview of Tomorrow

Now that we know how to store data in variables, arrays, vectors, and maps, we need to know how to make decisions based on that data. Tomorrow, in **Day 8: Conditionals**, we will explore `if`, `else if`, and how Rust treats control flow differently than other languages!
