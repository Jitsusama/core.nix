//! A source's `stays`: the words whose units stay on the machine that
//! senses them, and what a table that says them wrongly is refused
//! for.

use serde_json::{Value, json};

use super::*;

/// The table's `sources` saying the lines typed on kestrel and on
/// skiff, with `stays` as given.
fn typed(stays: &Value) -> String {
    json!({"typed": {"units": [[["kestrel", "skiff"], "id"]],
                     "fields": {"chars": "count"}, "stays": stays}})
    .to_string()
}

// A row of 16 December 2026: what a machine reads of the person where
// they sit was told to any machine it made that asked, the made
// machine's own table being the only judge, which its sessions can
// change.
#[test]
fn a_source_says_the_words_whose_units_stay_on_their_machine() {
    let said = sources(&typed(&json!(["kestrel"]))).expect("a table within its bounds");
    let unit = |said: &str| Unit::parse(said).expect("a unit");
    assert!(
        said.stays(&unit("typed/kestrel/AB12CD")),
        "a unit beneath a word that stays, stays"
    );
    assert!(
        said.stays(&unit("typed/kestrel")),
        "as does the word itself, which covers every unit beneath it"
    );
    assert!(
        !said.stays(&unit("typed/skiff/AB12CD")),
        "a unit beneath a word the list leaves out doesn't"
    );
    assert!(
        !said.stays(&unit("threads/kestrel/AB12CD")),
        "nor one of a source the table doesn't say"
    );
    assert!(
        !threads().stays(&unit(CHANNEL)),
        "and a source that says no `stays` keeps nothing here"
    );
    assert!(
        sources(&typed(&json!(["kestrel", "skiff"]))).is_ok(),
        "every first word may stay"
    );
    let list = "`stays` of typed is a list of 1 to 16 words, none twice";
    for (stays, why) in [
        (json!([]), list),
        (json!("kestrel"), list),
        (json!(["kestrel", "kestrel"]), list),
        (json!(["Kestrel"]), list),
        (json!([["kestrel"]]), list),
        // Said as nothing, which must not read as no word staying.
        (json!(null), list),
        (
            json!(["osprey"]),
            "`stays` of typed says osprey, which opens no unit of typed",
        ),
    ] {
        let refused = sources(&typed(&stays)).expect_err("a `stays` out of shape");
        assert!(refused.contains(why), "{stays} says why: {refused}");
    }
    let field = json!({"chars": "count"});
    for units in [json!([["id"]]), json!([[["harbour"], ["kestrel"]]])] {
        let text = json!({"typed": {"units": units, "fields": field, "stays": ["kestrel"]}});
        let refused = sources(&text.to_string()).expect_err("a word no first part is");
        assert!(
            refused.contains("says kestrel, which opens no unit of typed"),
            "a word stays by a unit's first part alone, so one that is none, or is a later \
             part's, refuses the table: {refused}"
        );
    }
}
