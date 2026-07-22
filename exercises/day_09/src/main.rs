// 30 Days of Rust: Day 9 - Exercise
// Modify the functions below to make the tests pass!

pub fn sum_up_to(n: i32) -> i32 {
    todo!("Implement sum_up_to using a for loop to calculate sum from 1 to n")
}

pub fn find_first_even(numbers: Vec<i32>) -> Option<i32> {
    todo!("Implement find_first_even using a loop and return the first even number")
}

fn main() {
    println!("Running Day 9 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_up_to() {
        assert_eq!(sum_up_to(5), 15);
        assert_eq!(sum_up_to(10), 55);
        assert_eq!(sum_up_to(0), 0);
    }

    #[test]
    fn test_find_first_even() {
        assert_eq!(find_first_even(vec![1, 3, 4, 5]), Some(4));
        assert_eq!(find_first_even(vec![1, 3, 5]), None);
        assert_eq!(find_first_even(vec![2, 4, 6]), Some(2));
    }
}
