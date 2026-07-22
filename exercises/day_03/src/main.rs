// 30 Days of Rust: Day 3 - Exercise
// Modify the functions below to make the tests pass!

pub fn is_even(n: i32) -> bool {
    todo!("Implement is_even using the modulo operator")
}

pub fn multiply_by_two_bitwise(n: i32) -> i32 {
    todo!("Implement multiply_by_two_bitwise using the left shift operator")
}

fn main() {
    println!("Running Day 3 Exercise");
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
