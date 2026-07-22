// 30 Days of Rust: Day 9 - Solution

pub fn sum_up_to(n: i32) -> i32 {
    let mut sum = 0;
    for i in 1..=n {
        sum += i;
    }
    sum
}

pub fn find_first_even(numbers: Vec<i32>) -> Option<i32> {
    for num in numbers {
        if num % 2 == 0 {
            return Some(num);
        }
    }
    None
}

fn main() {
    println!("Running Day 9 Solution");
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
