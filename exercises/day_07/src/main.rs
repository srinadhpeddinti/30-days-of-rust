// 30 Days of Rust: Day 7 - Exercise
// Modify the functions below to make the tests pass!

use std::collections::{HashMap, HashSet};

pub fn count_frequencies(numbers: Vec<i32>) -> HashMap<i32, i32> {
    todo!("Implement count_frequencies to return a HashMap with the count of each number")
}

pub fn get_unique_elements(numbers: Vec<i32>) -> HashSet<i32> {
    todo!("Implement get_unique_elements to return a HashSet of unique numbers")
}

fn main() {
    println!("Running Day 7 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_frequencies() {
        let mut expected = HashMap::new();
        expected.insert(1, 2);
        expected.insert(2, 1);
        assert_eq!(count_frequencies(vec![1, 1, 2]), expected);
    }

    #[test]
    fn test_get_unique_elements() {
        let mut expected = HashSet::new();
        expected.insert(1);
        expected.insert(2);
        expected.insert(3);
        assert_eq!(get_unique_elements(vec![1, 2, 2, 3, 1]), expected);
    }
}
