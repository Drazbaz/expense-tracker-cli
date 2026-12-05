fn parse_amount(input: &str) -> Result<u64, String> {
    if let Some(split_input) = input.split_once('.') {
        if split_input.1.len() > 2 {
            return Err("has more than 2 d.p.".into());
        }

        let pounds_in_pence = match split_input.0.parse::<u64>() {
            Ok(pounds) => pounds * 100,
            Err(e) => return Err(e.to_string()),
        };

        let one_digit = split_input.1.len() == 1;
        let pence = match split_input.1.parse::<u64>() {
            Ok(pence) => {
                if one_digit {
                    pence * 10
                } else {
                    pence
                }
            }
            Err(e) => return Err(e.to_string()),
        };
        Ok(pounds_in_pence + pence)
    } else {
        match input.parse::<u64>() {
            Ok(pence) => Ok(pence * 100),
            Err(e) => Err(e.to_string()),
        }
    }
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
}
