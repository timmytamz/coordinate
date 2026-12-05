use crate::search::words::food_key;
pub use crate::search::words::singular;

pub fn is_same_food(first: &str, second: &str) -> bool {
    food_key(first) == food_key(second)
}

#[cfg(test)]
mod tests {
    use super::is_same_food;

    #[test]
    fn another_name_for_a_food_is_the_same_food() {
        assert!(is_same_food("Bell peppers", "capsicum"));
    }

    #[test]
    fn quiches_and_a_quiche_are_the_same_food() {
        assert!(is_same_food("Quiches", "quiche"));
    }

    #[test]
    fn a_typo_never_makes_two_foods_the_same() {
        assert!(!is_same_food("peas", "pear"));
    }
}
