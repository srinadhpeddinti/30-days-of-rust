<div align="center">
  <h1>30 Days Of Rust: Day 6 - Tuples and Arrays</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 5](05_vectors.md) | [Day 7 >>](07_hashmaps_sets.md)

---

## Learning Objectives

By the end of this day, you will understand:
- The difference between homogeneous collections (Arrays) and heterogeneous collections (Tuples).
- How Stack memory allocation works for fixed-size types.
- How to destructure Tuples into individual variables.
- How to safely access Array elements without causing a panic.
- Why you might choose an Array over a Vector.

---

## Topics Covered

1. Tuples (Heterogeneous Data)
2. Destructuring and Pattern Matching Tuples
3. The Unit Type `()`
4. Arrays (Homogeneous Data)
5. Fixed Sizes and Stack Allocation
6. Safe vs Unsafe Array Indexing

---

## Deep Explanation

### Tuples
A Tuple is a general way of grouping together a number of values with a variety of types into one compound type. Tuples have a **fixed length**: once declared, they cannot grow or shrink in size. 

**Why developers care:** Tuples are the easiest way to return multiple values from a function. In languages like C, returning multiple values requires passing pointers as arguments or creating a dedicated struct. In Rust, you just return a tuple.

### Arrays
An Array is a collection of objects of the **same exact type**, stored in contiguous memory. Arrays are created using brackets `[]`.
Like tuples, arrays have a **fixed length**. The size of the array is actually part of its type signature: `[T; length]`. For example, an array of 5 integers has the type `[i32; 5]`. It is impossible to pass an array of 6 integers to a function expecting `[i32; 5]`.

**Why developers care:** Because the size is fixed and known at compile time, Arrays are stored entirely on the **Stack**. This makes them incredibly fast. If you know exactly how many items you will have (e.g., the 12 months of the year), use an Array. If the list might grow, use a `Vec` (Day 5).

### The Unit Type `()`
An empty tuple `()` has a special name in Rust: the **unit type**. Its value is called the unit value. Expressions implicitly return the unit value if they don’t return any other value. (It is the equivalent of `void` in C/Java).

---

## Internal Working: Contiguous Stack Memory

Arrays are stored as one continuous block of memory on the Stack. Because the OS knows exactly how big the array is, it can fetch elements via math rather than pointer chasing.
To get `array[2]`, the computer takes the memory address of the start of the array, adds `2 * (size_of_element)`, and instantly looks at that exact spot in memory.

---

## Visual Explanation

### Diagram 1: Tuple vs Array Memory Layout

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph Tuple["Tuple (3, 'A', true)"]
        T0["i32 = 3  (4 bytes)"]
        T1["char = 'A'  (4 bytes)"]
        T2["bool = true  (1 byte)"]
    end

    subgraph Array["Array [i32; 5]"]
        A0["[0] = 1"]
        A1["[1] = 2"]
        A2["[2] = 3"]
        A3["[3] = 4"]
        A4["[4] = 5"]
    end

    NoteT["Heterogeneous types
    Accessed: t.0, t.1, t.2"]
    NoteA["Homogeneous, fixed size
    Accessed: a[0], a[1]"]

    Tuple -.-> NoteT
    Array -.-> NoteA

    classDef tuple fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef arr fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    class T0,T1,T2 tuple
    class A0,A1,A2,A3,A4 arr
```

### Diagram 2: Array vs Vec Decision

```mermaid
---
config:
  theme: neutral
---
flowchart TD
    Q["Do you know the exact size at compile time?"]
    Q -->|Yes| Fixed["Array: [T; N]
    Stack-allocated
    Zero overhead
    e.g. [u8; 32] for SHA-256"]
    Q -->|No| Dynamic["Vec<T>
    Heap-allocated
    Growable at runtime"]

    classDef yes fill:#D5F5E3,stroke:#2E8B57,stroke-width:2px
    classDef no fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class Fixed yes
    class Dynamic no
```


---

## Code Examples

### 1. Creating and Destructuring Tuples

```rust
fn main() {
    // A tuple with type annotations
    let person: (&str, i32, bool) = ("Asabeneh", 250, true);
    
    // Accessing elements via dot notation (0-indexed)
    println!("Name: {}, Age: {}", person.0, person.1);
    
    // Destructuring: Breaking the tuple into separate variables
    let (name, age, is_married) = person;
    
    println!("Is {} married? {}", name, is_married);
}
```

### 2. Returning Tuples from Functions

```rust
fn get_user_info() -> (String, u8) {
    (String::from("Alice"), 30)
}

fn main() {
    let (name, age) = get_user_info();
    println!("User {} is {} years old.", name, age);
}
```

### 3. Arrays

```rust
fn main() {
    // Array with inferred type and length
    let numbers = [1, 2, 3, 4, 5];
    
    // Array with explicit type [type; length]
    let months: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", 
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
    ];
    
    // Array initialized with the same value 100 times!
    let zeroes = [0; 100]; 
    
    // Accessing elements
    let first = numbers[0];
    let second = months[1];
    
    println!("First number: {}, Second month: {}", first, second);
}
```

---

## Common Compiler Errors

### 1. Out of Bounds Array Access
```rust
let arr = [1, 2, 3];
let out = arr[10];
```
**Compiler Output:** `index out of bounds: the length is 3 but the index is 10`
**Why it happens:** Rust checks array bounds at compile time if the index is a hardcoded literal. If the index is a variable (e.g., `arr[i]`), it checks at runtime and **panics** if out of bounds, preventing Buffer Overread exploits (like the Heartbleed bug).

### 2. Mismatched Array Types
```rust
let arr: [i32; 5] = [1, 2, 3];
```
**Compiler Output:** `expected an array with a fixed size of 5 elements, found one with 3 elements`
**Why it happens:** The length is literally part of the type. `[i32; 5]` and `[i32; 3]` are completely different types to the Rust compiler.

---

## Best Practices

- **Use Arrays for Constants**: If you have a known, fixed list of items (like Days of the Week, or a 4x4 Transformation Matrix), use an Array. It is significantly faster than a Vector.
- **Use Tuples for Ad-hoc Grouping**: If you need to return a Status Code and a Message from a function, returning `(u16, String)` is much faster than defining a dedicated `struct` for a one-off use case.

---

## Key Takeaways

- Tuples group heterogeneous data (mixed types). Accessed via `tuple.0`.
- Arrays group homogeneous data (same type). Accessed via `array[0]`.
- Both are fixed in size and stored on the Stack.
- Rust prevents buffer overflows by heavily guarding Array bounds.

---

## Mini Exercises

1. Create a tuple containing your favorite programming language (String), your years of experience (Integer), and whether you love it (Boolean).
2. Destructure that tuple into three separate variables and print them in a sentence.
3. Create an array of 5 floats representing grades. 
4. Attempt to access the 6th element of your array. Read the compiler panic message.

---

## Challenge Exercise

Create an array of 5 integers. Write a program that asks the user (using `std::io::stdin`) for an index between 0 and 4. Attempt to print the array element at that index. 
What happens if the user inputs `10`? Run it and find out! (This demonstrates Rust's runtime bounds checking).

---

## Interview Questions

1. **What is the difference between a Tuple and an Array?**
2. **Where are Arrays allocated in memory, and why?**
3. **What is the `()` type called, and what does it represent?**
4. **Why is the length of an array included in its type signature?**

---

## Real-World Usage

Arrays are heavily used in graphics programming and embedded systems where memory allocation on the Heap (using a Vector) is either too slow or completely unavailable. Tuples are the standard way to handle lightweight multiple-return values throughout the Rust Standard Library (e.g., `String::split_at` returns `(&str, &str)`).

---

## Preview of Tomorrow

Tuples and Arrays rely on numeric indices. But what if you want to look up a value using a Word or a Key? Tomorrow, in **Day 7: HashMaps and Sets**, we will explore Key-Value storage!
