pub fn typos_between(first: &str, second: &str, most_worth_counting: usize) -> Option<usize> {
    let first: Vec<char> = first.chars().collect();
    let second: Vec<char> = second.chars().collect();
    if first.len().abs_diff(second.len()) > most_worth_counting {
        return None;
    }
    let mut two_rows_back: Vec<usize> = Vec::new();
    let mut previous_row: Vec<usize> = (0..=second.len()).collect();
    for (row, first_letter) in first.iter().enumerate() {
        let mut current_row = vec![row + 1; second.len() + 1];
        for (column, second_letter) in second.iter().enumerate() {
            let substitution = usize::from(first_letter != second_letter);
            let mut fewest = (previous_row[column] + substitution)
                .min(previous_row[column + 1] + 1)
                .min(current_row[column] + 1);
            let is_swap = row > 0
                && column > 0
                && *first_letter == second[column - 1]
                && first[row - 1] == *second_letter;
            if is_swap {
                fewest = fewest.min(two_rows_back[column - 1] + 1);
            }
            current_row[column + 1] = fewest;
        }
        two_rows_back = std::mem::replace(&mut previous_row, current_row);
    }
    Some(previous_row[second.len()]).filter(|typos| *typos <= most_worth_counting)
}

#[cfg(test)]
mod tests {
    use super::typos_between;

    #[test]
    fn the_same_word_has_no_typos() {
        assert_eq!(typos_between("lemon", "lemon", 2), Some(0));
    }

    #[test]
    fn a_doubled_letter_is_one_typo() {
        assert_eq!(typos_between("lemmon", "lemon", 2), Some(1));
    }

    #[test]
    fn swapped_neighbouring_letters_are_one_typo() {
        assert_eq!(typos_between("mlik", "milk", 2), Some(1));
    }

    #[test]
    fn a_missing_letter_is_one_typo() {
        assert_eq!(typos_between("brocoli", "broccoli", 2), Some(1));
    }

    #[test]
    fn words_further_apart_than_allowed_are_not_counted() {
        assert_eq!(typos_between("lemon", "banana", 2), None);
    }
}
