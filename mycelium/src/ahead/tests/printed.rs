//! The one line a pass asked sent prints.

use serde_json::json;

use super::super::printed::{ended_well, line};
use super::super::{Asked, Outcome};

/// The pass these cases print the end of.
fn of() -> Asked {
    Asked {
        quest: "QEST-20261112-HARBOR".to_owned(),
        session: "0193-ab".to_owned(),
        to: "tern".to_owned(),
    }
}

#[test]
fn a_pass_that_stands_is_printed_with_its_session_its_landing_and_its_number() {
    let stands = Outcome::Stands(4);

    assert_eq!(
        line(&of(), &stands),
        json!({"kind": "ahead", "session": "0193-ab", "to": "tern", "stands": 4}),
        "a pass that stands isn't printed as the one line a program reads"
    );
    assert!(
        ended_well(&stands),
        "a pass that stands ends its command badly"
    );
}

#[test]
fn no_pass_due_is_printed_with_its_why_and_ends_well() {
    let none = Outcome::Not("its scratch holds nothing to send".to_owned());

    assert_eq!(
        line(&of(), &none),
        json!({
            "kind": "ahead",
            "session": "0193-ab",
            "to": "tern",
            "not": "its scratch holds nothing to send",
        }),
        "no pass due isn't printed with its why, or names a pass"
    );
    assert!(ended_well(&none), "no pass due ends its command badly");
}

#[test]
fn a_pass_that_failed_is_printed_as_failed_with_its_why_and_ends_badly() {
    let failed = Outcome::Failed("skiff packed no pass ahead of 0193-ab".to_owned());

    assert_eq!(
        line(&of(), &failed),
        json!({"kind": "failed", "why": "skiff packed no pass ahead of 0193-ab"}),
        "a pass that failed is printed as one a program could read as standing"
    );
    assert!(
        !ended_well(&failed),
        "a pass that failed ends its command well"
    );
}
