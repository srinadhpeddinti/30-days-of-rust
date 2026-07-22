// 30 Days of Rust: Day 4 - Solution

pub fn concat_strings(s1: &str, s2: &str) -> String {
    format!("{}{}", s1, s2)
}

pub fn find_substring(s: &str, sub: &str) -> bool {
    s.contains(sub)
}

fn main() {
    println!("Running Day 4 Solution");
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
