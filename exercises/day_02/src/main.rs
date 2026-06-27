// 30 Days of Rust: Day 2 - Exercise
// Modify the functions below to make the tests pass!

pub fn mutate_temperature() -> i32 {
    // TODO: Create a variable `temperature` and set it to 30.
    // Try to change it to 35. Make sure it's mutable!
    todo!("Implement mutate_temperature")
}

// TODO: Create a constant called `SECONDS_IN_MINUTE` and set it to 60.
// Replace the constant below with your answer.
pub const SECONDS_IN_MINUTE: u32 = 0;

pub fn shadow_name_length() -> usize {
    // TODO: Use shadowing to declare a variable `name` as a string (e.g., "Alice"),
    // and then shadow it on the next line to be the length of the name.
    // Return the length.
    todo!("Implement shadow_name_length")
}

pub fn block_shadowing_challenge() -> i32 {
    let x = 5;
    {
        // TODO: Shadow `x` to be `x * 2` here.
        // If you don't do this, the test below will fail because we are verifying it here:
        todo!("Shadow x inside this block");
    }
    // Return x. What is the value of x at the end?
    x
}

fn main() {
    println!("Running Day 2 Exercise");
    // println!("Temperature is: {}", mutate_temperature());
    // println!("Seconds in a minute: {}", SECONDS_IN_MINUTE);
    // println!("Length of name is: {}", shadow_name_length());
    // println!("Final x value is: {}", block_shadowing_challenge());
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
