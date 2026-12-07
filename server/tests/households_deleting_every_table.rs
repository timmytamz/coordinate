use std::fs;

use coordinate::households::store::HOUSEHOLD_DATA_TABLES;

const CLEARED_WITH_NOTIFICATIONS: [&str; 2] = ["pings", "reminders"];

fn tables_keeping_household_data() -> Vec<String> {
    let mut tables = Vec::new();
    for entry in fs::read_dir("src/platform").expect("schema folder") {
        let path = entry.expect("schema file").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("sql") {
            continue;
        }
        let schema = fs::read_to_string(&path).expect("schema text");
        for table in schema.split("CREATE TABLE IF NOT EXISTS ").skip(1) {
            let (name, columns) = table.split_once('(').expect("table columns");
            let columns = columns.split(");").next().unwrap_or_default();
            if columns.contains("household_id TEXT") {
                tables.push(name.trim().to_string());
            }
        }
    }
    tables
}

#[test]
fn deleting_a_household_clears_every_table_that_keeps_its_data() {
    let tables = tables_keeping_household_data();

    let missed: Vec<&String> = tables
        .iter()
        .filter(|table| {
            !HOUSEHOLD_DATA_TABLES.contains(&table.as_str())
                && !CLEARED_WITH_NOTIFICATIONS.contains(&table.as_str())
        })
        .collect();

    assert!(
        missed.is_empty(),
        "not cleared when a household is deleted: {missed:?}"
    );
}
