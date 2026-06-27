// 30 Days of Rust: Day 2 - Solution

pub fn mutate_temperature() -> i32 {
    #[allow(unused_assignments)]
    let mut temperature = 30;
    temperature = 35;
    temperature
}

pub const SECONDS_IN_MINUTE: u32 = 60;

pub fn shadow_name_length() -> usize {
    let name = "Alice";
    let name = name.len();
    name
}

pub fn block_shadowing_challenge() -> i32 {
    let x = 5;
    {
        let x = x * 2;
        // x is 10 here, but this `x` only lives in this block
        let _ = x;
    }
    x // Still 5!
}

fn main() {
    println!("Running Day 2 Solution");
    println!("Temperature is: {}", mutate_temperature());
    println!("Seconds in a minute: {}", SECONDS_IN_MINUTE);
    println!("Length of name is: {}", shadow_name_length());
    println!("Final x value is: {}", block_shadowing_challenge());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutate_temperature() {
        assert_eq!(mutate_temperature(), 35);
    }

    #[test]
    fn test_seconds_in_minute() {
        assert_eq!(SECONDS_IN_MINUTE, 60);
    }

    #[test]
    fn test_shadow_name_length() {
        let len = shadow_name_length();
        assert!(len > 0, "Name length should be greater than 0");
    }

    #[test]
    fn test_block_shadowing_challenge() {
        // x should be 5 outside the block
        assert_eq!(block_shadowing_challenge(), 5);
    }
}
