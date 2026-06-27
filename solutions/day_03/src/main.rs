// 30 Days of Rust: Day 3 - Solution

pub fn calculate_triangle_area() -> f64 {
    let base = 10; // i32
    let height = 5.0; // f64
    // Cast base to f64
    0.5 * (base as f64) * height
}

pub fn is_valid_number(num: i32) -> bool {
    (num >= 10 && num <= 20) && num != 15
}

pub fn overflow_wrap() -> u8 {
    let max: u8 = 255;
    max.wrapping_add(1)
}

fn main() {
    println!("Running Day 3 Solution");
    println!("Area: {}", calculate_triangle_area());
    println!("Is 12 valid? {}", is_valid_number(12));
    println!("Wrapped u8 max: {}", overflow_wrap());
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
