//! A regrow as a node hands it to a link another machine dialled:
//! handed to no link whose `Carry` never said it carries one, the
//! asking answered here in words that end on the way that stands.

use super::*;

// An ask of a machine's own sessions, handed to a link.
mod sessions;
// An ask of starts that names a machine, handed to a link.
mod starts_named;

// A link's process from before the ask reads its line as none of a
// node's, and the node would wait on an answer that never comes for
// as long as a regrow may take.
#[test]
fn a_regrow_is_handed_to_no_link_that_never_said_it_carries_one() {
    let asked = || {
        let said = json!({"Regrow": {"session": "s-harbour", "by": "Person"}});
        let carried: Carried = serde_json::from_value(said).expect("the ask reads");
        (carried, ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let older = said_by(json!({"Carry": {"machine": "tern", "unbegun": true}}));
    assert_eq!(
        older.reads(asked(), "tern").map(|_| ()),
        Err(
            "this machine's link with tern is from before a link could carry a regrow: ask it \
             there"
                .to_owned()
        ),
        "a link that never said `regrows` is handed none"
    );
    let newer = said_by(json!({"Carry": {"machine": "tern", "regrows": true}}));
    assert_eq!(
        newer.reads(asked(), "tern").map(|_| ()),
        Ok(()),
        "one that says it is handed the regrow"
    );
}
