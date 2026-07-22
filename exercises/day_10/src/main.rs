// 30 Days of Rust: Day 10 - Exercise
// Modify the functions below to make the tests pass!

pub fn calculate_bmi(weight: f64, height: f64) -> f64 {
    todo!("Implement calculate_bmi to return weight / (height * height)")
}

pub fn is_valid_password(password: &str) -> bool {
    todo!("Implement is_valid_password to return true if the length is greater than 8")
}

fn main() {
    println!("Running Day 10 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_bmi() {
        assert_eq!(calculate_bmi(70.0, 1.75), 22.857142857142858);
        assert_eq!(calculate_bmi(90.0, 1.8), 27.777777777777775);
    }

    #[test]
    fn test_is_valid_password() {
        assert_eq!(is_valid_password("securepassword"), true);
        assert_eq!(is_valid_password("short"), false);
        assert_eq!(is_valid_password("exactly8"), false);
    }
}
