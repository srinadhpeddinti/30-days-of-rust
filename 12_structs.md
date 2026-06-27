<div align="center">
  <h1>30 Days Of Rust: Day 12 - Structs</h1>
  <sub>Author: srinadh peddinti</sub>
</div>

[<< Day 11](11_ownership.md) | [Day 13 >>](13_enums.md)

---

## Learning Objectives

By the end of this day, you will understand:
- How to define and instantiate custom data structures using `struct`.
- The three different types of structs in Rust (Classic, Tuple, and Unit).
- How to implement methods and associated functions using `impl` blocks.
- The difference between `&self`, `&mut self`, and `self` in method definitions.

---

## Topics Covered

1. Defining and Instantiating Structs
2. Field Init Shorthand & Struct Update Syntax
3. Tuple Structs and Unit-Like Structs
4. Method Syntax (`impl` blocks)
5. Methods vs Associated Functions (Constructors)

---

## Deep Explanation

### Structs
A `struct`, or structure, is a custom data type that lets you package together and name multiple related values that make up a meaningful group. If you come from an Object-Oriented language, a `struct` is similar to a Class's data attributes.

Tuples (Day 6) also group data, but you must remember the order (e.g., `user.0` is the name, `user.1` is the email). With structs, every piece of data has a clear, explicit name called a **field**.

### Methods and `impl` Blocks
In Rust, data (`struct`) and behavior (methods) are kept separate. You define the data in the `struct` block, and you define the behavior in an `impl` (implementation) block.

When defining a method inside an `impl` block, the first parameter is always `self`. It represents the instance of the struct the method is being called on.
- `&self`: The method borrows the struct immutably (read-only).
- `&mut self`: The method borrows the struct mutably (can modify fields).
- `self`: The method takes **ownership** of the struct (consumes it).

### Associated Functions
Functions defined inside an `impl` block that do NOT take `self` as a parameter are called Associated Functions. They are often used as "Constructors" (usually named `new`) to return a new instance of the struct. (Similar to static methods in Java/C++).

---

## Internal Working: Struct Memory Layout

A classic struct is placed in memory exactly like a Tuple. The fields are packed tightly together on the Stack (unless a field is a heap-allocated type like `String`, in which case the struct holds the pointer). 
Because the fields are named, the compiler simply translates field names into memory offsets at compile time. At runtime, field names do not exist; accessing `user.email` is just accessing memory address `struct_base + 8 bytes`.

---

## Visual Explanation

### Diagram 1: Struct Memory Layout

```mermaid
---
config:
  theme: forest
---
flowchart LR
    subgraph StackS["Stack -- Point struct"]
        SP["Point
        x: f64 = 1.0  (8 bytes)
        y: f64 = 2.0  (8 bytes)
        Total: 16 bytes contiguous"]
    end

    subgraph StackU["Stack -- User struct"]
        SU["User
        username: String -> Heap
        email: String -> Heap
        sign_in_count: u64"]
    end

    subgraph Heap["Heap"]
        H1["'alice' bytes"]
        H2["'alice@example.com' bytes"]
    end

    SU --> H1
    SU --> H2

    classDef stack fill:#D6EAF8,stroke:#1F618D,stroke-width:2px
    classDef heap fill:#FCF3CF,stroke:#D4AC0D,stroke-width:2px
    class SP,SU stack
    class H1,H2 heap
```

### Diagram 2: Struct Types in Rust

```mermaid
---
config:
  theme: neutral
---
classDiagram
    class NamedStruct {
        <<struct>>
        +field_name: Type
        +another: Type
        Named fields -- most common
    }
    class TupleStruct {
        <<struct>>
        Accessed by position 0 1 2
        e.g. Color(u8, u8, u8)
    }
    class UnitStruct {
        <<struct>>
        No fields
        Used as marker type
        e.g. struct AlwaysEqual
    }
```


---

## Code Examples

### 1. Defining and Instantiating a Struct

```rust
// Defining the struct
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    // Instantiating the struct (Must provide ALL fields)
    let mut user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };

    // Accessing and modifying fields
    user1.email = String::from("anotheremail@example.com");
    println!("User email is {}", user1.email);
}
```

### 2. Struct Update Syntax and Shorthand

```rust
struct Point {
    x: f64,
    y: f64,
    z: f64,
}

fn build_point(x: f64, y: f64) -> Point {
    Point {
        x, // Shorthand! (Instead of x: x)
        y,
        z: 0.0,
    }
}

fn main() {
    let p1 = build_point(10.0, 20.0);
    
    // Struct Update Syntax: Copy z from p1, but provide new x and y
    let p2 = Point {
        x: 5.0,
        y: 5.0,
        ..p1 // Must be the last line
    };
    
    println!("p2 Z coordinate: {}", p2.z);
}
```

### 3. Tuple Structs

If you want to give a Tuple a distinct type name but don't care about naming the fields.

```rust
struct Color(i32, i32, i32);
struct Point3D(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point3D(0, 0, 0);
    // black and origin are different types! You cannot pass a Color to a function expecting a Point3D.
}
```

### 4. Implementation Blocks (Methods and Constructors)

```rust
#[derive(Debug)] // This allows us to print the struct using {:?}
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Associated Function (Constructor)
    // Called using double colons: Rectangle::new(10, 20)
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    // Method with immutable borrow (read-only)
    // Called using dot notation: rect.area()
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Method with mutable borrow (modifies the struct)
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn main() {
    let mut rect1 = Rectangle::new(30, 50);
    
    println!("The area is {} square pixels.", rect1.area());
    
    rect1.scale(2); // Modifies rect1
    
    println!("After scaling, the rect is: {:?}", rect1);
}
```

---

## Common Compiler Errors

### 1. Forgetting a Field During Instantiation
```rust
let user = User {
    username: String::from("bob"),
    email: String::from("bob@bob.com"),
    // ERROR: missing `active` and `sign_in_count`
};
```
**Why it happens:** Rust is strict. A struct cannot exist in a partially initialized state. You must provide values for every single field.

### 2. Mutating an Immutable Struct
```rust
let rect = Rectangle::new(10, 10);
rect.scale(2); // ERROR
```
**Why it happens:** The variable `rect` was not declared with `let mut`. You cannot call a method that requires `&mut self` on an immutable instance.

---

## Best Practices

- **Use the `new` convention**: Rust doesn't have built-in constructors. It is an extremely strong community convention to provide an associated function named `new` that returns an instance of your struct.
- **Implement `Debug`**: Add `#[derive(Debug)]` above your struct definition. This automatically generates code allowing you to print the struct using `println!("{:?}", my_struct);`, which is invaluable for debugging.

---

## Key Takeaways

- Structs group related data into named fields.
- `impl` blocks separate behavior from data.
- Methods take `self` (or `&self` / `&mut self`) as their first parameter and use dot notation.
- Associated functions don't take `self` and use `::` notation.
- Struct Update Syntax (`..other`) is a fast way to copy fields from another instance.

---

## Mini Exercises

1. Define a struct called `Car` with fields: `make` (String), `model` (String), and `year` (u16).
2. Write an `impl` block for `Car` with a `new` associated function.
3. Add a method `age` to the `impl` block that takes `&self` and a `current_year: u16`, returning the age of the car.
4. Instantiate a `Car` and print its age.

---

## Challenge Exercise

Create a struct `BankCard` with `balance: f64`. 
Write an `impl` block with:
1. `new(balance)`
2. `withdraw(&mut self, amount: f64) -> bool`: If `amount` is less than or equal to `balance`, deduct it and return `true`. Otherwise, return `false`.
Test it in `main` by attempting a valid and an invalid withdrawal.

---

## Interview Questions

1. **What is the difference between a method and an associated function in Rust?**
2. **When should you use a Tuple Struct instead of a Classic Struct?**
3. **What does the `#[derive(Debug)]` attribute do?**
4. **If a method signature is `fn destroy(self)`, what happens to the struct instance after the method finishes executing?** *(Hint: Think about Ownership!)*

---

## Real-World Usage

Structs and `impl` blocks form the backbone of almost all Rust architecture. Because Rust doesn't have Classes or Inheritance, you achieve object-oriented-like encapsulation by defining Structs to hold state, and `impl` blocks to define the public API for that state. This composition-over-inheritance model leads to much more robust software design.

---

## Preview of Tomorrow

Structs allow you to say: "This type is composed of X **AND** Y". But what if you want to say: "This type is **EITHER** X **OR** Y"? Tomorrow, in **Day 13: Enums and Pattern Matching**, we will unlock the most powerful control flow mechanism in Rust!
