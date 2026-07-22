// 30 Days of Rust: Day 4 - Exercise
// Modify the functions below to make the tests pass!

pub fn concat_strings(s1: &str, s2: &str) -> String {
    todo!("Implement concat_strings to return s1 appended with s2")
}

pub fn find_substring(s: &str, sub: &str) -> bool {
    todo!("Implement find_substring to return true if sub is inside s")
}

fn main() {
    println!("Running Day 4 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_concat_strings() {
        assert_eq!(concat_strings("a", "b"), "ab");
        assert_eq!(concat_strings("Hello, ", "World!"), "Hello, World!");
    }

    #[test]
    fn test_find_substring() {
        assert!(find_substring("hello", "ell"));
        assert!(!find_substring("hello", "x"));
        assert!(find_substring("rust programming", "rust"));
    }
}
