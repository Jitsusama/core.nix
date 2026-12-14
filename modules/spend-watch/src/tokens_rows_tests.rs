//! The outlook's count beside the cap's own row under Budgets, which can
//! say more than the count does.

use super::tests::{AT, cap, inputs, toronto};
use super::{Inputs, Level, outlook};
use crate::caps::Cap;
use crate::time::HOUR;

/// The cap's row under Budgets, or another cap's, standing at `spent`.
fn row(name: &str, spent: f64) -> crate::picture::CapView {
    crate::picture::CapView {
        cap: Cap {
            name: name.into(),
            ..cap(0.0, AT, "ok")
        },
        budget: String::new(),
        owner: String::new(),
        spent,
        used: None,
        clock: None,
        ends_at: None,
        resets: None,
        runs_out: None,
    }
}

// The count takes the feed's whole bill, so where the cap counts less
// than its budget is billed and a week rolls out, it falls further
// than the cap's row under Budgets: 65% beside a row at 77.5%.
#[test]
fn a_stale_count_stands_no_lower_than_its_row_under_budgets() {
    let days = AT + 5.0 * 24.0 * HOUR;
    let stood = |rows: &[crate::picture::CapView]| {
        let mut given = Inputs {
            stands: 9_750.0,
            ..inputs(13_500.0, 30.0, 0.0)
        };
        given.at_least(rows);
        let level = outlook(&given, None, &toronto(), days).map(|tokens| tokens.level);
        (given.stands, level)
    };
    let (stands, level) = stood(&[row("premium", 14_000.0), row("weekly", 11_625.0)]);
    assert!(
        (stands - 11_625.0).abs() < 1e-9,
        "beside its row at 11625, the count stands at {stands}"
    );
    assert_eq!(
        level,
        Some(Level::Unread),
        "a cap its own row puts at 77.5% wasn't said as not read"
    );
    for (what, rows) in [
        ("a row under it", vec![row("weekly", 2_000.0)]),
        ("another cap's row over it", vec![row("premium", 14_000.0)]),
        ("no row", Vec::new()),
    ] {
        let (stands, level) = stood(&rows);
        assert!(
            (stands - 9_750.0).abs() < 1e-9,
            "beside {what}, the count stands at {stands}, not 9750"
        );
        assert_eq!(
            level, None,
            "beside {what}, a count at 65% was said as not read"
        );
    }
}
