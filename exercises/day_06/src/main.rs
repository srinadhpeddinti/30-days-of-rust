// 30 Days of Rust: Day 6 - Exercise
// Modify the functions below to make the tests pass!

pub fn get_first_element(arr: [i32; 3]) -> i32 {
    todo!("Implement get_first_element to return the first element of the array")
}

pub fn swap_tuple(pair: (i32, i32)) -> (i32, i32) {
    todo!("Implement swap_tuple to return a tuple with elements swapped")
}

fn main() {
    println!("Running Day 6 Exercise");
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
