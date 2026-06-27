// 30 Days of Rust: Day 1 - Solution

pub fn get_greeting() -> &'static str {
    "Hello, World!"
}

pub fn get_name() -> &'static str {
    "Rustacean"
}

pub fn get_favorite_language() -> &'static str {
    "Rust"
}

fn main() {
    println!("Running Day 1 Solution");
    println!("{}", get_greeting());
    println!("My name is {}", get_name());
    println!("My favorite language is {}", get_favorite_language());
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
