// 30 Days of Rust: Day 3 - Solution

pub fn is_even(n: i32) -> bool {
    n % 2 == 0
}

pub fn multiply_by_two_bitwise(n: i32) -> i32 {
    n << 1
}

fn main() {
    println!("Running Day 3 Solution");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_even() {
        assert!(is_even(4));
        assert!(!is_even(5));
        assert!(is_even(0));
        assert!(!is_even(-3));
    }

    #[test]
    fn test_multiply_by_two_bitwise() {
        assert_eq!(multiply_by_two_bitwise(4), 8);
        assert_eq!(multiply_by_two_bitwise(15), 30);
        assert_eq!(multiply_by_two_bitwise(-2), -4);
    }
}
