use std::io::{self, Write};

/// Stores the simulation settings.
pub struct Config {
    pub width: usize,
    pub height: usize,
    pub generations: usize,
    pub growth_prob: f64,
    pub fire_prob: f64,
    pub delay: u64,
}

impl Config {
    /// Reads simulation settings from the user.
    pub fn from_input() -> Self {
        Self {
            width: read_number("Forest width", 30, 1, 100),
            height: read_number("Forest height", 15, 1, 50),
            generations: read_number("Number of generations", 100, 1, 10000),
            growth_prob: read_number("Tree growth probability", 0.05, 0.0, 1.0),
            fire_prob: read_number("Random fire probability", 0.001, 0.0, 1.0),
            delay: read_number("Delay in milliseconds", 200, 0, 5000),
        }
    }
}

/// Parses and validates a numeric value.
fn parse_number<T>(input: &str, min: T, max: T) -> Option<T>
where
    T: std::str::FromStr + PartialOrd,
{
    let value = input.trim().parse::<T>().ok()?;

    if value >= min && value <= max {
        Some(value)
    } else {
        None
    }
}

/// Reads and validates numeric input.
fn read_number<T>(prompt: &str, default: T, min: T, max: T) -> T
where
    T: std::str::FromStr + std::fmt::Display + PartialOrd + Copy,
{
    loop {
        print!("{} (default: {}): ", prompt, default);
        io::stdout().flush().expect("Failed to flush output");

        let mut input = String::new();

        let bytes = io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        if bytes == 0 || input.trim().is_empty() {
            return default;
        }

        if let Some(value) = parse_number(&input, min, max) {
            return value;
        }

        println!("Please enter a number between {} and {}.", min, max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_integer() {
        assert_eq!(parse_number("30", 1, 100), Some(30));
    }

    #[test]
    fn test_valid_probability() {
        assert_eq!(parse_number("0.05", 0.0, 1.0), Some(0.05));
    }

    #[test]
    fn test_invalid_text() {
        assert_eq!(parse_number("abc", 1, 100), None);
    }

    #[test]
    fn test_below_minimum() {
        assert_eq!(parse_number("0", 1, 100), None);
    }

    #[test]
    fn test_above_maximum() {
        assert_eq!(parse_number("101", 1, 100), None);
    }

    #[test]
    fn test_boundary_values() {
        assert_eq!(parse_number("1", 1, 100), Some(1));
        assert_eq!(parse_number("100", 1, 100), Some(100));
    }

    #[test]
    fn test_whitespace() {
        assert_eq!(parse_number(" 30 ", 1, 100), Some(30));
    }

    #[test]
    fn test_invalid_probability() {
        assert_eq!(parse_number("1.5", 0.0, 1.0), None);
        assert_eq!(parse_number("-0.5", 0.0, 1.0), None);
        assert_eq!(parse_number("NaN", 0.0, 1.0), None);
    }
}
