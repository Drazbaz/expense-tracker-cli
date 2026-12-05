fn parse_digits(s: &str) -> Result<u64, String> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("'{s}' is not a valid amount, e.g. 12.50"));
    }
    s.parse::<u64>()
        .map_err(|_| "amount is too large".to_string())
}

fn parse_amount(input: &str) -> Result<u64, String> {
    let (pounds_str, pence_str) = match input.split_once('.') {
        Some((pounds, pence)) => (pounds, Some(pence)),
        None => (input, None),
    };

    let pounds = parse_digits(pounds_str)?;

    let pence = match pence_str {
        None => 0,
        Some(p) => {
            let value = parse_digits(p)?;
            match p.len() {
                1 => value * 10,
                2 => value,
                _ => return Err("amount has more than 2 decimal places".into()),
            }
        }
    };

    pounds
        .checked_mul(100)
        .and_then(|p| p.checked_add(pence))
        .ok_or_else(|| "amount is too large".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_pounds() {
        assert_eq!(parse_amount("12"), Ok(1200));
    }

    #[test]
    fn pounds_and_pence() {
        assert_eq!(parse_amount("12.50"), Ok(1250));
    }

    #[test]
    fn one_decimal_place() {
        assert_eq!(parse_amount("12.5"), Ok(1250));
    }
    #[test]
    fn under_a_pound() {
        assert_eq!(parse_amount("0.05"), Ok(5));
    }

    #[test]
    fn rejects_empty() {
        assert!(parse_amount("").is_err());
    }

    #[test]
    fn rejects_text() {
        assert!(parse_amount("abc").is_err());
    }

    #[test]
    fn rejects_negative() {
        assert!(parse_amount("-5").is_err());
    }

    #[test]
    fn rejects_three_dp() {
        assert!(parse_amount("12.345").is_err());
    }

    #[test]
    fn rejects_plus_sign() {
        assert!(parse_amount("+5").is_err());
    }

    #[test]
    fn rejects_plus_in_pence() {
        assert!(parse_amount("12.+5").is_err());
    }

    #[test]
    fn rejects_overflow() {
        assert!(parse_amount("184467440737095517").is_err());
    }

    #[test]
    fn rejects_two_dots() {
        assert!(parse_amount("1.2.3").is_err());
    }
}
