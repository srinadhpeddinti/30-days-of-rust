// 30 Days of Rust: Day 3 - Exercise
// Modify the functions below to make the tests pass!

pub fn calculate_triangle_area() -> f64 {
    let base = 10; // i32
    let height = 5.0; // f64
    // TODO: Calculate the area of a triangle (0.5 * base * height).
    // Ensure you cast `base` correctly if mixing integers and floats!
    todo!("Calculate and return the area")
}

pub fn is_valid_number(num: i32) -> bool {
    // TODO: Write a boolean expression using logical operators that evaluates to true
    // if a number is between 10 and 20 (inclusive), but is NOT 15.
    todo!("Evaluate logical condition")
}

pub fn overflow_wrap() -> u8 {
    let max: u8 = 255;
    // TODO: Instead of adding 1 with `+`, use `.wrapping_add(1)` to safely
    // overflow and wrap around to 0.
    todo!("Wrap the number safely")
}

fn main() {
    println!("Running Day 3 Exercise");
    // println!("Area: {}", calculate_triangle_area());
    // println!("Is 12 valid? {}", is_valid_number(12));
    // println!("Wrapped u8 max: {}", overflow_wrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_triangle_area() {
        assert_eq!(calculate_triangle_area(), 25.0);
    }

    #[test]
    fn test_is_valid_number() {
        assert!(is_valid_number(10));
        assert!(is_valid_number(20));
        assert!(is_valid_number(12));
        assert!(!is_valid_number(15));
        assert!(!is_valid_number(9));
        assert!(!is_valid_number(21));
    }

    #[test]
    fn test_overflow_wrap() {
        assert_eq!(overflow_wrap(), 0);
    }
}
