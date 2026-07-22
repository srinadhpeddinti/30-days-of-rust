// 30 Days of Rust: Day 8 - Solution

pub fn get_letter_grade(score: u32) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else {
        "F"
    }
}

pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn main() {
    println!("Running Day 8 Solution");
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
