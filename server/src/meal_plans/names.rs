pub fn food_key(name: &str) -> String {
    name.split_whitespace()
        .map(|word| singular(&word.to_lowercase()))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn is_same_food(first: &str, second: &str) -> bool {
    food_key(first) == food_key(second)
}

pub fn singular(word: &str) -> String {
    if let Some(stem) = word.strip_suffix("oes") {
        return format!("{stem}o");
    }
    if let Some(stem) = word.strip_suffix("ies").filter(|stem| stem.len() > 1) {
        return format!("{stem}y");
    }
    match word.strip_suffix('s') {
        Some(stem) if stem.len() > 2 && !stem.ends_with('s') => stem.to_string(),
        _ => word.to_string(),
    }
}
