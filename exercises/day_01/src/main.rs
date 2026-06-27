// 30 Days of Rust: Day 1 - Exercise
// Modify the functions below to make the tests pass!

pub fn get_greeting() -> &'static str {
    // TODO: Return the string "Hello, World!"
    todo!("Return the greeting")
}

pub fn get_name() -> &'static str {
    // TODO: Return your name as a string slice (e.g., "Alice")
    todo!("Return your name")
}

pub fn get_favorite_language() -> &'static str {
    // TODO: Return your favorite programming language
    todo!("Return your favorite language")
}

fn main() {
    println!("Running Day 1 Exercise");
    // println!("{}", get_greeting());
    // println!("My name is {}", get_name());
    // println!("My favorite language is {}", get_favorite_language());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_greeting() {
        assert_eq!(get_greeting(), "Hello, World!");
    }

    #[test]
    fn test_get_name() {
        let name = get_name();
        assert!(!name.is_empty(), "Name should not be empty");
    }

    #[test]
    fn test_get_favorite_language() {
        let lang = get_favorite_language();
        assert!(!lang.is_empty(), "Favorite language should not be empty");
    }
}
