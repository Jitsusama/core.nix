//! The cases of a row that says the most input its act is fed
//! (`takes.input`): read as an act where it names a whole number of
//! bytes a run may be fed, alone or beside the hosts its word may be
//! on, and run for no ask, its asker told what mends it, where it
//! names anything else.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

// Cloud machines are to have the same access as the person's own. A
// session on one posts a review through the person's own machine,
// which holds the sign-in, so an act there is handed the review. A
// review is no one word: a row says how many bytes of its asker's
// input its act is fed at most, and stays an act.
#[test]
fn a_row_that_says_the_most_input_its_act_is_fed_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (takes, case) in [
        (json!({"input": 262_144}), "input alone"),
        (json!({"input": 1}), "one byte, the least"),
        (
            json!({"input": 16 * 1024 * 1024}),
            "the most any run is fed",
        ),
        (
            json!({"https": ["pages.example"], "input": 262_144}),
            "input beside the hosts its word may be on",
        ),
    ] {
        let file = declaring(
            folder.path(),
            &json!({"posts-a-review": {"runs": ["/bin/true"], "takes": takes}}),
        );
        let act = asked(&file, "posts-a-review", &declarers(), "kestrel");
        assert_eq!(
            act.map(|act| act.runs),
            Ok(vec!["/bin/true".to_owned()]),
            "{case}: a row naming the most input its act is fed is an act, its words \
             those it declares"
        );
    }
}

// A row that says the key in no shape would be fed nothing, or
// anything, if the key were read past: it runs for no ask, and says
// what it must name.
#[test]
fn a_row_whose_most_input_is_no_such_number_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    for (input, case) in [
        (json!(0), "none"),
        (json!(-1), "fewer than none"),
        (json!(1.5), "a part of a byte"),
        (json!("262144"), "a number in words"),
        (
            json!(16 * 1024 * 1024 + 1),
            "a byte past the most a run is fed",
        ),
        (json!(null), "nothing"),
        (json!([262_144]), "a list"),
        (json!(true), "a yes"),
    ] {
        for hosts in [None, Some(json!(["pages.example"]))] {
            let mut takes = json!({"input": input});
            if let Some(hosts) = &hosts {
                takes["https"] = hosts.clone();
            }
            let file = declaring(
                folder.path(),
                &json!({"posts-a-review": {"runs": ["/bin/true"], "takes": takes}}),
            );
            assert_eq!(
                asked(&file, "posts-a-review", &declarers(), "kestrel"),
                Err(format!(
                    "kestrel's act posts-a-review names the most bytes of input it is fed, \
                     and what it names is no whole number from 1 to 16777216, so it is run \
                     for no ask. What mends it is its declaration naming one, or leaving \
                     \"input\" out of \"takes\", in kestrel's configuration, which is for \
                     whoever keeps kestrel to bring about. No ask runs posts-a-review there \
                     until then: {TELLS}"
                )),
                "{case}, hosts beside it: {}",
                hosts.is_some()
            );
        }
    }
}
