//! What a press acts on: the stop its row names, and nothing where no
//! row is offered.

use super::*;

#[test]
fn resume_and_widen_act_on_the_stop_their_row_names() {
    let dir = state("stop");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    let words = Words::default();
    press(&dir, &ask("widen", "pineapple:s1"), 5, &words).expect("widens");
    let widened = record_of(&dir, "s1");
    assert_eq!(
        widened["reaches"],
        json!(["everything"]),
        "it reaches everything"
    );
    assert_eq!(
        widened["was_reaching"],
        json!(["pr:example/shop#12"]),
        "keeping what it reached"
    );
    assert_eq!(
        press(&dir, &ask("widen", "pineapple:s1"), 6, &words),
        Err(Refused::new(
            "not-offered",
            "\"pineapple:s1\" doesn't offer \"widen\""
        )),
        "a stop reaching everything can't be widened again"
    );
    press(&dir, &ask("resume", "pineapple:s1"), 7, &words).expect("resumes");
    assert_eq!(
        record_of(&dir, "s1")["resumed"],
        json!({"at": 7, "by": "joel"}),
        "resumed by Joel"
    );
    assert_eq!(
        press(&dir, &ask("resume", "pineapple:s1"), 8, &words)
            .expect_err("refused")
            .code,
        "gone",
        "a resumed stop's row is gone"
    );
}

#[test]
fn a_shadow_stop_or_a_made_up_key_is_never_acted_on() {
    let dir = state("shadow");
    stop(&dir, "s1", &["everything"], true);
    let words = Words::default();
    for key in ["pineapple:s1", "pineapple:nothing"] {
        assert_eq!(
            press(&dir, &ask("resume", key), 5, &words)
                .expect_err("refused")
                .code,
            "gone",
            "{key} isn't offered"
        );
    }
    assert!(
        record_of(&dir, "s1")["resumed"].is_null(),
        "the shadow stop is untouched"
    );
}
