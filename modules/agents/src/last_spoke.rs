//! When Joel last wrote in a cell, said on its drawer as Last Spoke.
//!
//! A session's harness keeps the moment of his last own line in its
//! presence as `spoken_at`, a time as text: moved only as he writes,
//! kept through a reload, a park and a move to another machine, and
//! absent where he never wrote. A harness of before it says no such
//! key either, and the two can't be told apart, so a cell that says
//! none has no such fact: "never" would be said of cells he spoke to
//! an hour ago. The moment is the cell's own word, as every fact of
//! its drawer is, and nothing is decided on it.
//!
//! The drawer's glance is read top down to recognise a cell: what it
//! needs him for or is doing, then when he last spoke to it, then what
//! it waits on, landed and spent. So the fact goes ahead of the first
//! of those later places among the glance's facts. Where an ask at
//! length took the glance, as the drawer itself says
//! (`drawer::at_length`), those places lead the fold and the fact
//! leads them there, so what it needs him for still stands alone over
//! its ask.

use serde_json::{Value, json};

use crate::said::Said;
use crate::session::Session;
use crate::{clock, drawer};

/// The thing the fact is named by, among the launcher's names.
const NAMED: &str = "last-spoke";

/// The places of a drawer that come after it, by the things they are
/// named by.
const LATER: [&str; 6] = [
    "waits-on",
    "last-landing",
    "last-turn",
    "spent",
    "context",
    "machine",
];

/// How far ahead of this machine's clock a moment may be and still be
/// said, in milliseconds: a cell on another machine says its own
/// clock's time, and one a few seconds fast would lose the fact each
/// time he wrote in it, until this clock caught up.
const AHEAD: i64 = 60_000;

/// When he last wrote in `session`, in milliseconds since 1970, as its
/// presence says it. None where it says no time as text, one at or
/// before 1970 began, or one further ahead of the clock than `AHEAD`:
/// a presence is a file its session writes, a bare count could be any
/// number the shell would then word, and a time to come is no time he
/// spoke.
#[must_use]
pub fn at(session: Session, now_ms: i64) -> Option<i64> {
    let said = session.presence()?.get("spoken_at")?;
    let at = clock::ms_of(said).filter(|_| said.is_string())?;
    (1..=now_ms.saturating_add(AHEAD))
        .contains(&at)
        .then_some(at)
}

/// Lays the fact that he last spoke at `at` in the drawer `drawn`, a
/// cell's as the mycelium's places say one: among its facts, or among
/// its fold where it asks him at length, ahead of the first later
/// place there and last where none stands there. The shell words the
/// moment, as it does every clock.
pub fn laid(drawn: &mut Value, names: &Said, at: i64) {
    let fact = json!({"name": names.word(NAMED), "said": "{time}", "at": at, "as": "moment"});
    let part = if drawer::at_length(drawn) {
        "nerd"
    } else {
        "facts"
    };
    let later = |fact: &Value| LATER.iter().any(|id| fact["name"] == names.word(id));
    let before = drawn[part]
        .as_array()
        .and_then(|facts| facts.iter().position(later));
    if let Some(facts) = drawn[part].as_array_mut() {
        facts.insert(before.unwrap_or(facts.len()), fact);
    } else {
        // A drawer with nothing folded says no fold at all.
        drawn[part] = json!([fact]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    /// The names of the facts and of the fold of the drawer of the cell
    /// at `address` as `inputs` make it.
    fn drawn(inputs: &crate::inputs::Inputs, address: &str) -> (Vec<String>, Vec<String>) {
        let key = format!("drawer:cell:{address}");
        let place = format!("cell/{address}");
        let made = contract::made_of(inputs, &place, &[key.as_str()]);
        let names = |part: &str| {
            let facts = made[&key]["drawer"][part].as_array();
            let name = |fact: &Value| fact["name"].as_str().unwrap_or_default().to_owned();
            facts.into_iter().flatten().map(name).collect()
        };
        (names("facts"), names("nerd"))
    }

    /// The contract's realm, the presence of the session `id` changed.
    fn with(id: &str, change: impl FnOnce(&mut Value)) -> crate::inputs::Inputs {
        contract::inputs_but(|realm| change(&mut realm["session"][id]["presence"]))
    }

    /// The contract's realm, the session `id` saying he last spoke at
    /// `said`.
    fn spoken(id: &str, said: Value) -> crate::inputs::Inputs {
        with(id, |presence| presence["spoken_at"] = said)
    }

    /// The names `said`, owned.
    fn owned<const N: usize>(said: [&str; N]) -> Vec<String> {
        said.map(str::to_owned).to_vec()
    }

    #[test]
    fn when_he_last_spoke_stands_under_what_a_cell_is_doing_as_a_moment() {
        let at = contract::now_ms() - 20 * 60_000;
        let key = "drawer:cell:TIDE01";
        let made = contract::made_of(&contract::inputs(), "cell/TIDE01", &[key]);
        assert_eq!(
            made[key]["drawer"]["facts"][1],
            json!({"name": "Last Spoke", "said": "{time}", "at": at, "as": "moment"}),
            "the contract's cell, written in twenty minutes ago: a moment the shell words"
        );
        let answered = spoken("s-kelp01", json!(clock::text_of(at)));
        assert_eq!(
            drawn(&answered, "KELP01").0,
            owned([
                "You Asked",
                "Its Answer",
                "Last Spoke",
                "Spent Today",
                "Context",
                "Machine"
            ]),
            "a talk with it still leads its drawer"
        );
        let full = with("s-tide01", |presence| {
            presence["strip"] = json!({
                "waitingOn": {"text": "the tide", "at": "2026-12-14T11:50:00Z"},
                "landed": {"text": "the north mark", "at": "2026-12-14T11:45:00Z"}});
        });
        assert_eq!(
            drawn(&full, "TIDE01").0,
            owned([
                "Doing",
                "Last Spoke",
                "Waiting On",
                "Last Landing",
                "Spent Today",
                "Context",
                "Machine"
            ]),
            "a cell that fills every place of its glance, as the daemon makes its drawer"
        );
    }

    #[test]
    fn a_cell_that_says_no_moment_he_could_have_spoken_at_has_no_such_fact() {
        let now = contract::now_ms();
        let facts = |inputs: crate::inputs::Inputs| drawn(&inputs, "TIDE01").0;
        let unsaid = [
            // The contract's own cell says a moment, which is taken out.
            facts(with("s-tide01", |presence| {
                let said = presence.as_object_mut().expect("its presence");
                said.remove("spoken_at");
            })),
            facts(spoken("s-tide01", json!("yesterday"))),
            facts(spoken("s-tide01", Value::Null)),
            facts(spoken("s-tide01", json!(now - 60_000))),
            facts(spoken("s-tide01", json!("1970-01-01T00:00:00Z"))),
            facts(spoken("s-tide01", json!(clock::text_of(now + 61_000)))),
        ];
        assert_eq!(
            unsaid,
            [(); 6].map(|()| owned(["Doing", "Spent Today", "Context", "Machine"])),
            "none said, words that are no time, nothing, a bare count, the moment 1970 \
             began, and a moment further ahead than a clock may run fast"
        );
        let fast = spoken("s-tide01", json!(clock::text_of(now + 60_000)));
        assert_eq!(
            drawn(&fast, "TIDE01").0.get(1).map(String::as_str),
            Some("Last Spoke"),
            "a minute ahead is another machine's clock, and still when he spoke"
        );
    }

    #[test]
    fn a_cell_asking_at_length_says_it_in_its_fold_ahead_of_what_gave_way() {
        let asked = "Left past the bar, or right past the light?\n\nThe bar is silted.";
        let asks = with("s-tide01", |presence| {
            presence["wants"] = json!({"kind": "question", "said": "Which way?", "asked": asked});
        });
        let (facts, fold) = drawn(&asks, "TIDE01");
        assert_eq!(
            (facts, &fold[..4]),
            (
                owned(["Needs You For"]),
                &owned(["Last Spoke", "Spent Today", "Context", "Machine"])[..]
            ),
            "what it needs him for stands alone over its ask, as the daemon makes it"
        );
        let wordless = with("s-tide01", |presence| {
            presence["wants"] = json!({"kind": "question", "asked": asked});
        });
        let (facts, fold) = drawn(&wordless, "TIDE01");
        assert_eq!(
            (facts, &fold[..3]),
            (
                Vec::new(),
                &owned(["Doing", "Last Spoke", "Spent Today"])[..]
            ),
            "where its want says no line the first place gave way too, and it follows that"
        );
    }

    /// A fact of that name, as a drawer says one.
    fn said(name: &str) -> Value {
        json!({"name": name, "said": "a word"})
    }

    /// The fact that he last spoke at the seventh millisecond.
    fn spoke() -> Value {
        json!({"name": "Last Spoke", "said": "{time}", "at": 7, "as": "moment"})
    }

    #[test]
    fn in_a_glance_it_goes_ahead_of_each_later_place_and_last_where_none_stands() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let doing = said("Doing");
        // What a drawer folds at rest, which says nothing of its glance;
        // its prose is what it is for, whole, so it asks nothing at length.
        let fold = json!([said("Last Turn"), said("Last Landing"), said("Machine")]);
        let later = [
            "Waiting On",
            "Last Landing",
            "Last Turn",
            "Spent Today",
            "Context",
            "Machine",
        ];
        for later in later {
            let mut drawn = json!({"prose": true, "whole": true,
                "facts": [doing, said(later), said("Host")], "nerd": fold});
            laid(&mut drawn, names, 7);
            assert_eq!(
                drawn,
                json!({"prose": true, "whole": true,
                    "facts": [doing, spoke(), said(later), said("Host")], "nerd": fold}),
                "ahead of {later} in the glance, the fold as it was"
            );
        }
        let mut bare = json!({"facts": [doing], "nerd": fold});
        laid(&mut bare, names, 7);
        assert_eq!(
            bare,
            json!({"facts": [doing, spoke()], "nerd": fold}),
            "last of a glance no later place stands in, whatever is folded"
        );
    }

    #[test]
    fn in_a_fold_it_goes_ahead_of_the_first_later_place_and_last_where_none_stands() {
        let inputs = contract::inputs();
        let names = &inputs.words.names;
        let (asks, talk, landed) = (
            said("Needs You For"),
            said("You Asked"),
            said("Last Landing"),
        );
        let mut led = json!({"prose": true, "facts": [asks], "nerd": [talk, landed]});
        laid(&mut led, names, 7);
        let mut bare = json!({"prose": true, "facts": [asks, landed], "nerd": [talk]});
        laid(&mut bare, names, 7);
        let mut unfolded = json!({"prose": true, "facts": [asks]});
        laid(&mut unfolded, names, 7);
        assert_eq!(
            (led, bare, unfolded),
            (
                json!({"prose": true, "facts": [asks], "nerd": [talk, spoke(), landed]}),
                json!({"prose": true, "facts": [asks, landed], "nerd": [talk, spoke()]}),
                json!({"prose": true, "facts": [asks], "nerd": [spoke()]})
            ),
            "after a talk and ahead of what gave way; last of a fold with no later place, \
             whatever the glance holds; and a fold of its own where the drawer had none"
        );
    }
}
