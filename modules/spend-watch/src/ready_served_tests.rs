//! What each place is served beside its rows: how Spend stands, and
//! where the rows of a report no row stands for are laid.

use super::tests::words;
use super::{QUIET_SUMMARY, SUMMARY, Served, text};
use serde_json::{Value, json};

// How Spend stands is said as the collection says today, or by
// today's row before it's counted, and while the screen is shared by
// the quiet list's first side, which holds no amount.
#[test]
fn each_place_says_how_spend_stands() {
    fn line(key: &str, side: &str) -> Value {
        json!({"key": key, "name": key, "side": side, "copy": "", "role": ""})
    }
    let mut whole = json!({
        "now": [line("today", "about $960 · ahead")], "findings": [], "more": [],
        "quiet": [line("today", "ahead")], "shown": ["today"], "summaryRows": [],
        "today": "about $960 today · ahead",
    });
    let said = |whole: &Value, key: &str| -> Value {
        Served::default().take(whole, &words())[key]["summary"]["said"].clone()
    };
    assert_eq!(said(&whole, SUMMARY), "about $960 today · ahead");
    assert_eq!(said(&whole, QUIET_SUMMARY), "ahead");
    whole["today"] = json!("");
    assert_eq!(said(&whole, SUMMARY), "about $960 · ahead");
}

// A report no row stands for is laid behind its answer, a parent no
// row is, so asking it lists its rows and the place lists none of
// them; one a row stands for is laid behind that row alone. The
// summary's headline is today's row as copied.
#[test]
fn a_report_no_row_stands_for_is_laid_behind_its_answer() {
    let today = json!({"key": "period:today", "name": "Today", "side": "$4",
        "copy": "Today: about $4", "role": ""});
    let model = json!({"key": "today/model", "name": "By Model", "side": "",
        "copy": "", "role": "report", "report": "today/model"});
    let row = |key: &str| json!({"key": key, "name": key, "side": "", "copy": ""});
    let whole = json!({
        "now": [today, model], "findings": [], "more": [], "quiet": [],
        "shown": ["period:today", "today/model"], "summaryRows": [],
        "reports": {
            "today/model": {"title": "By model", "rows": [row("today/model/0")]},
            "caps": {"title": "Caps", "rows": [row("caps/0"), row("caps/1")]},
        },
    });
    let told = Served::default().take(&whole, &words());
    let parents: Vec<(&str, &str)> = told
        .values()
        .filter(|record| record["kind"] == "row")
        .map(|record| (text(record, "key"), text(&record["row"], "parent")))
        .collect();
    assert_eq!(
        parents,
        [
            ("row:spend:caps/0", "row:spend:answer:caps"),
            ("row:spend:caps/1", "row:spend:answer:caps"),
            ("row:spend:period:today", ""),
            ("row:spend:today/model", ""),
            ("row:spend:today/model/0", "row:spend:today/model"),
        ]
    );
    assert_eq!(told[SUMMARY]["summary"]["headline"], "Today: about $4");
}
