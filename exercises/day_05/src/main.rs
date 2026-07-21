// 30 Days of Rust: Day 5 - Exercise
// Modify the functions below to make the tests pass!

pub fn create_number_vector(n: i32) -> Vec<i32> {
    todo!("Implement create_number_vector to return a vector containing numbers from 1 to n")
}

pub fn filter_even_numbers(vec: Vec<i32>) -> Vec<i32> {
    todo!("Implement filter_even_numbers to return a vector containing only even numbers")
}

fn main() {
    println!("Running Day 5 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_number_vector() {
        assert_eq!(create_number_vector(3), vec![1, 2, 3]);
        assert_eq!(create_number_vector(5), vec![1, 2, 3, 4, 5]);
        assert_eq!(create_number_vector(0), vec![]);
    }

    #[test]
    fn test_filter_even_numbers() {
        assert_eq!(filter_even_numbers(vec![1, 2, 3, 4]), vec![2, 4]);
        assert_eq!(filter_even_numbers(vec![1, 3, 5]), vec![]);
        assert_eq!(filter_even_numbers(vec![2, 4, 6]), vec![2, 4, 6]);
    }
}
