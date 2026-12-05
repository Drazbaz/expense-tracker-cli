#[derive(Debug, PartialEq)]
enum Category {
    Food,
    Transport,
    Bills,
    Fun,
    Other,
}

impl Category {
    fn parse(input: &str) -> Result<Category, String> {
        let s = input.trim().to_lowercase();
        match s.as_str() {
            "food" => Ok(Category::Food),
            "transport" => Ok(Category::Transport),
            "bills" => Ok(Category::Bills),
            "fun" => Ok(Category::Fun),
            "other" => Ok(Category::Other),
            _ => Err(format!("'{input}' is an invalid input")),
        }
    }
    fn as_str(&self) -> &'static str {
        match self {
            Category::Food => "food",
            Category::Transport => "transport",
            Category::Bills => "bills",
            Category::Fun => "fun",
            Category::Other => "other",
        }
    }
}

struct Expense {
    pence: u64,
    category: Category,
    note: String,
}

impl Expense {
    fn new(pence: u64, category: Category, note: String) -> Result<Expense, String> {
        if pence == 0 {
            return Err("Expense cannot be 0 pence".into());
        }

        Ok(Expense {
            pence,
            category,
            note: note.trim().into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_category() {
        assert_eq!(Category::parse("food"), Ok(Category::Food));
        assert_eq!(Category::parse("transport"), Ok(Category::Transport));
        assert_eq!(Category::parse("bills"), Ok(Category::Bills));
        assert_eq!(Category::parse("fun"), Ok(Category::Fun));
        assert_eq!(Category::parse("other"), Ok(Category::Other));
    }

    #[test]
    fn parse_ignores_case() {
        assert_eq!(Category::parse("FOOD"), Ok(Category::Food));
        assert_eq!(Category::parse("Transport"), Ok(Category::Transport));
    }

    #[test]
    fn parse_trims_spaces() {
        assert_eq!(Category::parse("  food "), Ok(Category::Food));
    }

    #[test]
    fn parse_rejects_empty() {
        assert!(Category::parse("").is_err());
        assert!(Category::parse("   ").is_err());
    }

    #[test]
    fn parse_rejects_unknown_and_names_it() {
        let err = Category::parse("banana").unwrap_err();
        assert!(err.contains("banana"));
    }

    #[test]
    fn as_str_round_trips() {
        let all = [
            Category::Food,
            Category::Transport,
            Category::Bills,
            Category::Fun,
            Category::Other,
        ];
        for c in all {
            assert_eq!(Category::parse(c.as_str()), Ok(c));
        }
    }

    #[test]
    fn new_stores_fields() {
        let e = Expense::new(1250, Category::Food, "lunch".to_string()).unwrap();
        assert_eq!(e.pence, 1250);
        assert_eq!(e.category, Category::Food);
        assert_eq!(e.note, "lunch");
    }

    #[test]
    fn new_rejects_zero() {
        assert!(Expense::new(0, Category::Food, "free?".to_string()).is_err());
    }

    #[test]
    fn new_trims_note() {
        let e = Expense::new(100, Category::Fun, "  cinema  ".to_string()).unwrap();
        assert_eq!(e.note, "cinema");
    }

    #[test]
    fn new_allows_empty_note() {
        assert!(Expense::new(100, Category::Other, String::new()).is_ok());
    }
}
