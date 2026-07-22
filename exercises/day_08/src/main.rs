// 30 Days of Rust: Day 8 - Exercise
// Modify the functions below to make the tests pass!

pub fn get_letter_grade(score: u32) -> &'static str {
    todo!("Implement get_letter_grade using if-else to return A (>=90), B (>=80), C (>=70), or F")
}

pub fn is_leap_year(year: u32) -> bool {
    todo!("Implement is_leap_year to return true if the year is a leap year")
}

fn main() {
    println!("Running Day 8 Exercise");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_letter_grade() {
        assert_eq!(get_letter_grade(95), "A");
        assert_eq!(get_letter_grade(85), "B");
        assert_eq!(get_letter_grade(75), "C");
        assert_eq!(get_letter_grade(65), "F");
    }

    #[test]
    fn test_is_leap_year() {
        assert_eq!(is_leap_year(2000), true);
        assert_eq!(is_leap_year(2004), true);
        assert_eq!(is_leap_year(1900), false);
        assert_eq!(is_leap_year(2001), false);
    }
}
