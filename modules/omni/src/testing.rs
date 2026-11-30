//! What the tests of each part of omni share: core's own table, and a
//! line split into its words.

use crate::table::Table;

/// Core's routes.json, read as omni reads it.
pub fn core() -> Table {
    Table::read(include_str!("../routes.json"))
        .unwrap_or_else(|why| panic!("core's routes.json was refused: {why}"))
}

/// A typed line as its words, split where the shell would split it.
pub fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}
