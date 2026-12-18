//! A portal's key that answers what a session asks the person: the one
//! press a portal makes that is said to the node as pressed on a
//! surface of theirs.
//!
//! A session whose harness draws nothing shows its approval in no
//! panel of its own, so the portal that draws it is where it is
//! answered, and the session takes a pick for one only from a surface
//! the node vouches. The node vouches a surface only on this daemon's
//! word, so the portal asks here, as the shell does, and says a key of
//! the person's made the press (`keyed`, true). The word goes on only
//! where the connection is a portal's as a sprout's is proved
//! ([`super::a_portal`]): its program, in a terminal window of the
//! person's own.
//!
//! Only an answer. Every other press a portal might say a key made
//! goes as it did, naming no surface and said in the journal
//! (peered.rs's `pressed_on`): a portal pauses, stops and talks to a
//! session by the node, and nothing here is asked to vouch those.
//!
//! What it holds to is what a portal's proof holds to (asker.rs), and
//! no more: a fence against habit and mistakes. A command a session
//! runs fenced reaches neither this socket nor a terminal's, and has
//! no window to type into. One that can type into a window of the
//! person's answers the same approval in its session's own panel
//! today.

use serde_json::Value;

/// The ask that answers what a session asks (acts.rs).
const ANSWER: &str = "answer";

/// The surface the answer `said` is told the node as pressed on: a
/// portal's, where it says a key of the person's made it and `portal`,
/// what asker.rs makes of its connection, takes it for one. None for
/// any other ask, for an answer that says no key made it, and where
/// `portal` doesn't, which is asked only of a keyed answer.
pub fn by_a_portal(
    said: &Value,
    portal: impl FnOnce() -> Result<(), String>,
) -> Option<&'static str> {
    let keyed = said["ask"] == ANSWER && said["keyed"] == Value::Bool(true);
    (keyed && portal().is_ok()).then_some(super::PORTAL)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A portal's connection, and one that is none.
    const PROVED: fn() -> Result<(), String> = || Ok(());
    const UNPROVED: fn() -> Result<(), String> = || Err(crate::asker::UNPROVED.to_owned());

    #[test]
    fn a_keyed_answer_a_portal_sent_is_said_as_pressed_on_a_portal() {
        let answer = json!({"ask": "answer", "address": "P9R1KI", "keyed": true});
        assert_eq!(by_a_portal(&answer, PROVED), Some("portal"));
    }

    #[test]
    fn an_unproved_process_that_says_a_key_made_its_answer_presses_on_no_portal() {
        let answer = json!({"ask": "answer", "address": "P9R1KI", "keyed": true});
        assert_eq!(by_a_portal(&answer, UNPROVED), None);
    }

    #[test]
    fn an_answer_no_key_made_and_any_other_press_name_no_portal_and_ask_nothing() {
        let asked = std::cell::Cell::new(0);
        let portal = || {
            asked.set(asked.get() + 1);
            Ok(())
        };
        let unkeyed = json!({"ask": "answer", "address": "P9R1KI"});
        assert_eq!(by_a_portal(&unkeyed, portal), None, "no key made it");
        let worded = json!({"ask": "answer", "address": "P9R1KI", "keyed": "true"});
        assert_eq!(by_a_portal(&worded, portal), None, "a word is no yes");
        for press in crate::acts::PRESSED {
            let other = json!({"ask": press, "address": "P9R1KI", "keyed": true});
            let named = by_a_portal(&other, portal);
            assert_eq!(named.is_some(), press == "answer", "a keyed {press}");
        }
        assert_eq!(
            asked.get(),
            1,
            "who sent it is asked of a keyed answer alone"
        );
    }
}
