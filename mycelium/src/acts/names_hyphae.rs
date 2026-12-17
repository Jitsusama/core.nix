//! The cases of a row that names the hyphae its act runs for
//! (`hyphae`): read as an act where each is a hypha's id, and run for
//! no one, its asker told what mends it, where it names none or what
//! is no id.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

// The steward's term on acts that read the
// person's things for cells on other machines: only the cells named
// may ask. A row says which by the hyphae they work, under either
// word an id opens with, and stays an act.
#[test]
fn a_row_that_names_the_hyphae_it_runs_for_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"counts-the-day": {
            "runs": ["/bin/true"],
            "hyphae": ["QEST-20261216-KESTRL", "HYPH-20261216-OSPREY"],
        }}),
    );
    let act = asked(&file, "counts-the-day", &declarers(), "kestrel");
    assert_eq!(
        act.map(|act| act.runs),
        Ok(vec!["/bin/true".to_owned()]),
        "a row naming hyphae is an act, its words those it declares"
    );
}

// A row that says the key and names nobody by it would run for
// anyone if the key were read as left out, which is the reverse of
// what whoever wrote it meant. It runs for no one, and says so.
#[test]
fn a_row_whose_hyphae_are_none_or_no_hyphas_id_runs_for_no_one_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (hyphae, case) in [
        (json!([]), "none named"),
        (
            json!(["QEST-20261216-KESTRL", "the steward"]),
            "a name among them",
        ),
        (json!(["quest-20261216-kestrl"]), "an id in small letters"),
    ] {
        let file = declaring(
            folder.path(),
            &json!({"counts-the-day": {"runs": ["/bin/true"], "hyphae": hyphae}}),
        );
        assert_eq!(
            asked(&file, "counts-the-day", &declarers(), "kestrel"),
            Err(format!(
                "kestrel's act counts-the-day names the hyphae it runs for, and what it \
                 names is none or no hypha's id, so it is run for no one. What mends it \
                 is its declaration naming each by its id, as QEST-20261216-AAAAAA, or \
                 leaving \"hyphae\" out, in kestrel's configuration, which is for whoever \
                 keeps kestrel to bring about. No ask runs counts-the-day there until \
                 then: {TELLS}"
            )),
            "{case}"
        );
    }
}
