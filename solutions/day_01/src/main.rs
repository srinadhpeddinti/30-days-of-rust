// 30 Days of Rust: Day 1 - Solution

pub fn hello_world() -> &'static str {
    "Hello, World!"
}

pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    println!("Running Day 1 Solution");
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
