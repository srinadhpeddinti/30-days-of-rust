// 30 Days of Rust: Day 2 - Exercise
// Modify the functions below to make the tests pass!

pub fn add_two_numbers(a: i32, b: i32) -> i32 {
    todo!("Implement add_two_numbers to return the sum of a and b")
}

pub fn calculate_area(width: f64, height: f64) -> f64 {
    todo!("Implement calculate_area to return the area of the rectangle")
}

fn main() {
    println!("Running Day 2 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_two_numbers() {
        assert_eq!(add_two_numbers(5, 7), 12);
        assert_eq!(add_two_numbers(-5, 5), 0);
    }

    #[test]
    fn test_calculate_area() {
        assert_eq!(calculate_area(2.0, 3.5), 7.0);
        assert_eq!(calculate_area(10.0, 10.0), 100.0);
    }
}
