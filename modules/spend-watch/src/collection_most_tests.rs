//! A drawer's fact for the most of a cut, as a period's drawer says it.

use super::most;
use crate::report::{self, Cut};

// The largest of a cut is said with its share, or "all" when it's the
// only one.
#[test]
fn the_most_of_a_cut_says_its_share() {
    let row = |name: &str, share: f64| report::Row {
        name: name.to_owned(),
        dollars: 1.0,
        share,
        shown: String::new(),
        estimated: false,
        cells: Vec::new(),
    };
    let mut cut = report::Report {
        title: String::new(),
        period: String::new(),
        from: String::new(),
        to: String::new(),
        total: 1.0,
        shown: String::new(),
        source: String::new(),
        rows: vec![row("claude-opus-5-5", 1.0)],
        notes: Vec::new(),
        rest: None,
        columns: Vec::new(),
    };
    assert_eq!(
        most(Cut::Model, &cut).map(|fact| fact.value),
        Some("claude-opus-5-5 \u{b7} all".to_owned())
    );
    cut.rows = vec![row("Build the shell", 0.31), row("Another", 0.2)];
    let quest = most(Cut::Quest, &cut).unwrap();
    assert_eq!(quest.value, "Build the shell \u{b7} 31%");
    assert_eq!((quest.id.as_str(), quest.words), ("most-quest", true));
}
