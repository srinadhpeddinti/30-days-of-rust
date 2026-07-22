// 30 Days of Rust: Day 1 - Exercise
// Modify the functions below to make the tests pass!

pub fn hello_world() -> &'static str {
    todo!("Implement hello_world to return 'Hello, World!'")
}

pub fn greet(name: &str) -> String {
    todo!("Implement greet to return 'Hello, <name>!'")
}

fn main() {
    println!("Running Day 1 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_world() {
        assert_eq!(hello_world(), "Hello, World!");
    }

    #[test]
    fn test_greet() {
        assert_eq!(greet("Rust"), "Hello, Rust!");
        assert_eq!(greet("World"), "Hello, World!");
    }
}
