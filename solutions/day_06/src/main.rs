// 30 Days of Rust: Day 6 - Solution

pub fn get_first_element(arr: [i32; 3]) -> i32 {
    arr[0]
}

pub fn swap_tuple(pair: (i32, i32)) -> (i32, i32) {
    (pair.1, pair.0)
}

fn main() {
    println!("Running Day 6 Solution");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_first_element() {
        assert_eq!(get_first_element([1, 2, 3]), 1);
        assert_eq!(get_first_element([5, 10, 15]), 5);
    }

    #[test]
    fn test_swap_tuple() {
        assert_eq!(swap_tuple((1, 2)), (2, 1));
        assert_eq!(swap_tuple((10, -5)), (-5, 10));
    }
}
