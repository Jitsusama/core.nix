//! What the node's log says of a sprout a worker socket refuses
//! before it reads who asks: one line, naming the socket and why, no
//! key and no word its asker typed.

use super::beside::{skiff_beside_machines, sprouts};
use super::*;

/// The line the log says of a sprout refused at a worker socket for
/// `why`.
fn line_of(why: &str) -> String {
    format!("a sprout is refused at a worker socket: {why}")
}

// `ADDRESS in HOLD sprouted nothing` is said only of a sprout whose
// start was asked, so no line after says one refused before its
// asker's hold is read, and whoever keeps the machine would read
// nothing of a session asking sprouts that are each refused. Each of
// the six kinds refused so early says one line, which names the
// socket and then the refusal's own words where those hold only
// counts and the realm, and a clause in their place where they say a
// typed word back.
#[tokio::test]
async fn a_sprout_refused_before_its_askers_hold_is_read_says_one_line_and_no_typed_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let on_tern = |more: Value| {
        let mut asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
        let said = asked.as_object_mut().expect("an object");
        said.extend(more.as_object().expect("an object").clone());
        asked
    };
    let keys: Vec<String> = (0..33).map(|n| format!("stepping-{n}")).collect();
    let typed = "Typed;By its asker";
    let whole = None;
    for (asked, kind, in_its_place) in [
        (on_tern(json!({"words": ["  "]})), "no words", whole),
        (
            on_tern(json!({"words": ["x".repeat(8193)]})),
            "words too long",
            whole,
        ),
        (
            on_tern(json!({"from": typed})),
            "no cell",
            Some("the cell it says its work comes from isn't a cell"),
        ),
        (
            on_tern(json!({"quest": typed})),
            "no quest's id",
            Some("the quest it names isn't a quest's id"),
        ),
        (
            on_tern(json!({"tolerates": keys})),
            "too many taints",
            whole,
        ),
        (
            on_tern(json!({"tolerates": ["e".repeat(65)]})),
            "a taint too long",
            whole,
        ),
    ] {
        let before = crate::lines::said_holding("sprout").len();
        let refused = sprouts(&skiff, asked).await.expect_err(kind);
        let said = crate::lines::said_holding("sprout");
        assert_eq!(
            said[before..],
            [line_of(in_its_place.unwrap_or(&refused))],
            "{kind}: the log says one line, the socket and why, as its asker heard it or \
             the clause in its place"
        );
        assert_eq!(
            in_its_place.is_some(),
            refused.contains(typed),
            "{kind}: a clause stands in place of the refusal only where it says the typed \
             word back: {refused}"
        );
        assert!(
            !said[before].contains("Typed") && !said[before].contains("stepping"),
            "{kind}: the line says no word its asker typed and no key: {}",
            said[before]
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty() && !given.exists(),
        "nothing is started for a sprout refused so, on tern or here"
    );
}
