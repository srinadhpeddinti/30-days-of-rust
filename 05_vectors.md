<div align="center">
  <h1>30 Days Of Rust: Day 5 - Vectors</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 4](04_strings.md) | [Day 6 >>](06_tuples_arrays.md)

---

## Learning Objectives

By the end of this day, you will understand:
- What a Vector (`Vec<T>`) is and when to use it over an Array.
- How memory is allocated on the heap for dynamically growing collections.
- How to add, remove, and safely access elements in a Vector.
- The concept of Capacity vs. Length.
- How to iterate over vectors while navigating Rust's borrowing rules.

---

## Topics Covered

1. Why `Vec` and not "List" or "Array"?
2. Creating and Initializing Vectors (`vec!` macro)
3. Reading Elements (Indexing vs `.get()`)
4. Adding and Removing Elements (`push`, `pop`)
5. Capacity and Reallocation
6. Iterating over Vectors

---

## Deep Explanation

### Why `Vec` and not "List" or "Array"?
In Python, you have "Lists". In JavaScript, you have "Arrays". These structures can grow and shrink dynamically. 
In Rust, a standard **Array** (`[T; N]`) has a fixed size known at compile time (stored on the Stack). If you need a collection that can grow or shrink at runtime, you must use a **Vector** (`Vec<T>`). 

Because a Vector's size can change, its data must be stored on the **Heap**.

### Reading Elements Safely
Rust gives you two ways to read an element from a vector:
1. **Indexing (`v[2]`)**: Direct and fast. However, if you ask for an index that doesn't exist, Rust will **panic** (crash) your program to prevent you from accessing invalid memory.
2. **The `.get()` method (`v.get(2)`)**: This returns an `Option<&T>` (which we will cover deeply later). If the index exists, it returns `Some(value)`. If it doesn't, it returns `None`. This never crashes your program.

### Capacity vs Length
When you push elements into a Vector, where does the memory come from?
- **Length**: How many items are actually in the vector.
- **Capacity**: How much space the Operating System has allocated on the heap for this vector.

If you push an item and `Length == Capacity`, Rust must allocate a completely new, larger chunk of memory on the heap, copy all existing elements to the new space, and delete the old space. This is called **reallocation** and is computationally expensive.

---

## Internal Working: Vector Reallocation

When a vector reallocates, Rust typically doubles its capacity. This ensures that pushing elements remains an $O(1)$ operation on average, preventing constant requests to the Operating System for more memory.

---

## Visual Explanation

### Diagram 1: Vector Memory Layout and Growth

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Stack["Stack Frame"]
        V["Vec<i32>
        ptr to Heap
        len = 3
        cap = 4"]
    end

    subgraph Heap["Heap Memory (4 slots allocated)"]
        H0["[0] = 10"]
        H1["[1] = 20"]
        H2["[2] = 30"]
        H3["[3] = _ (unused cap)"]
    end

    V -->|ptr| H0

    classDef stack fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef heap fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class V stack
    class H0,H1,H2,H3 heap
```

### Diagram 2: Vec Reallocation Sequence

```mermaid
---
config:
  theme: neutral
---
sequenceDiagram
    participant Code as Rust Code
    participant Stack as Stack Metadata
    participant OldHeap as Old Heap (cap=2)
    participant NewHeap as New Heap (cap=4)

    Code->>Stack: let mut v = vec![1, 2]
    Stack->>OldHeap: Allocate 2 slots
    Note over OldHeap: [1 | 2]

    Code->>Stack: v.push(3)
    Note over Stack: len(3) > cap(2) — realloc!
    Stack->>NewHeap: Allocate new 4-slot block
    OldHeap-->>NewHeap: Copy [1, 2]
    Note over OldHeap: Freed by allocator
    NewHeap->>Stack: Update ptr, len=3, cap=4
    Note over NewHeap: [1 | 2 | 3 | _]
```


---

## Code Examples

### 1. Creating and Modifying Vectors

```rust
fn main() {
    // Creating an empty vector. We must specify the type if it's empty!
    let mut numbers: Vec<i32> = Vec::new();
    
    // Using the vec! macro is much more common for initialization
    let mut names = vec!["Alice", "Bob", "Charlie"];
    
    // Adding elements
    numbers.push(10);
    numbers.push(20);
    
    // Removing the last element (returns an Option)
    let last_name = names.pop();
    
    println!("Numbers: {:?}", numbers);
    println!("Names left: {:?}", names);
}
```

### 2. Accessing Elements (Crash vs Safe)

```rust
fn main() {
    let v = vec![1, 2, 3, 4, 5];

    // Method 1: Indexing (Can crash)
    let third: &i32 = &v[2];
    println!("The third element is {}", third);
    // let missing = &v[100]; // This will PANIC!

    // Method 2: .get() (Safe)
    match v.get(2) {
        Some(third) => println!("The third element is {}", third),
        None => println!("There is no third element."),
    }

    match v.get(100) {
        Some(val) => println!("Value is {}", val),
        None => println!("Index 100 doesn't exist! Handled safely."),
    }
}
```

### 3. Iterating Over Vectors

```rust
fn main() {
    let mut v = vec![100, 32, 57];

    // Immutable iteration
    for i in &v {
        println!("{}", i);
    }

    // Mutable iteration (adding 50 to each element)
    for i in &mut v {
        *i += 50; // We use the dereference operator (*) to change the value
    }
    
    println!("Modified vector: {:?}", v);
}
```

---

## Common Compiler Errors

### 1. Borrowing Rules Conflict
```rust
let mut v = vec![1, 2, 3];
let first = &v[0]; // Immutable borrow
v.push(4);         // Mutable borrow
println!("The first element is: {}", first); // Error!
```
**Compiler Output:** `cannot borrow 'v' as mutable because it is also borrowed as immutable`
**Why it happens:** This is Rust's safety at work! If `v.push(4)` causes the vector to reallocate on the heap, the old memory is deleted. If Rust allowed this, the `first` variable would be pointing to deleted memory (a dangling pointer). Rust stops this at compile time.

---

## Best Practices

- **Preallocate if you know the size**: If you know you are going to push 100 items into a vector, use `Vec::with_capacity(100)` instead of `Vec::new()`. This avoids expensive reallocations and makes your code faster.
- **Use `.get()` for untrusted input**: If an index comes from user input, never use `v[index]`. Always use `v.get(index)` to prevent crashes.

---

## Key Takeaways

- Vectors (`Vec<T>`) are heap-allocated, resizable lists holding elements of the same type.
- Pushing to a full vector causes reallocation, moving data to a new heap address.
- Rust's borrow checker prevents you from modifying a vector while holding a reference to one of its items.

---

## Mini Exercises

1. Create a Vector containing the numbers `1, 2, 3`.
2. Use a `for` loop to multiply each number in the vector by 2. (Remember to iterate mutably `&mut` and dereference `*`).
3. Push the number `8` onto the end of the vector.
4. Safely attempt to access the 10th element using `.get()` and print a friendly message if it doesn't exist.

---

## Challenge Exercise

Create a vector initialized with `Vec::with_capacity(2)`. 
Push 3 elements into it. Print the `len()` and the `capacity()` of the vector after each push. Observe how and when the capacity increases!

---

## Interview Questions

1. **What is the difference between a Vector and an Array in Rust?**
2. **What happens internally when you `push` an item onto a vector that has reached its capacity?**
3. **Why does Rust panic when you use `v[100]` on a 5-element vector, instead of just returning garbage memory like C does?**
4. **Explain why the compiler prevents you from adding to a vector while you have a reference to its first element.**

---

## Real-World Usage

Vectors are the most common collection type in Rust. They are used internally by web servers to buffer incoming HTTP request bytes, by game engines to keep track of spawned entities, and by databases to collect query results.

---

## Preview of Tomorrow

Vectors require all elements to be the exact same type. What if you need to group a String, an Integer, and a Boolean together into one package? Tomorrow, in **Day 6: Tuples and Arrays**, we will look at how to group disparate data types on the Stack!
