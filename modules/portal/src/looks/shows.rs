//! The looks that ask nothing of him. A cell whose session wants him
//! only for one of these needs him for nothing he can do where
//! nothing here opens what it points at: the key that goes to the
//! next cell that needs him passes it, and the line counts it out
//! (window/waiting.rs). He walked by that key onto three cells of
//! sessions on other machines whose looks asked nothing back and
//! had nothing on his own to open, and typed to each to ask why he
//! was there (16 December 2026).

use serde_json::Value;

use super::{Look, among};
use crate::cells::{self, Wants};

/// The looks among `sessions` that are the wants of `wants` and
/// ask him nothing but to have seen them, each under its cell's
/// address: read from what the node lists of its sessions' waits
/// (`node::waits`). A want that is no look is none of them, nor a
/// look that offers him a choice or takes words of his: its cell
/// needs him.
pub fn only(wants: &Wants, sessions: &[Value]) -> Vec<Look> {
    let cell = |id: &str| {
        let want = wants.iter().find(|want| want.session == id)?;
        Some((want.address.clone(), want.address.clone()))
    };
    let mut looks = among(sessions, cells::now(), cell);
    looks.retain(|look| look.address.is_some() && !look.asks && !look.offers.words);
    looks
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::tests::cut_to;
    use super::*;
    use crate::cells::Want;
    use crate::node::WAITS;

    /// A session as the node holds one whose want is a look at
    /// `target`, offering `choices` and taking his words or not.
    fn wanting(id: &str, target: &str, choices: &Value, words: bool) -> Value {
        let look = json!({"title": "What changed", "kind": "file", "target": target});
        json!({"key": format!("session:{id}"), "kind": "session", "here": false,
            "model": "a model", "wants": {"kind": "look", "since": "2026-12-16T19:57:40Z",
            "said": "Look: What changed", "asked": "Look: What changed",
            "ask": {"look": look, "choices": choices, "allowOther": words, "raised": 2}}})
    }

    /// The cell `address` of the session `id`, wanting him.
    fn want(address: &str, id: &str) -> Want {
        Want {
            address: address.to_owned(),
            session: id.to_owned(),
            asks: "Look: What changed".to_owned(),
        }
    }

    /// `sessions` each cut to what the node is asked for of a wait.
    fn listed(sessions: &[Value]) -> Vec<Value> {
        let cut = |session: &Value| cut_to(session, &WAITS);
        sessions.iter().map(cut).collect()
    }

    #[test]
    fn only_a_look_that_offers_no_pick_and_takes_no_words_asks_nothing_of_him() {
        let seen = json!([{"value": "seen"}]);
        let picks = json!([{"value": "keep"}, {"value": "drop"}]);
        let sessions = [
            wanting("s1", "/world/notes/seen.md", &seen, false),
            wanting("s2", "/world/notes/picked.md", &picks, false),
            wanting("s3", "/world/notes/worded.md", &seen, true),
            wanting("s4", "/world/notes/unheld.md", &seen, false),
            json!({"key": "session:s5", "kind": "session", "wants": {"kind": "question",
                "since": "2026-12-16T19:57:40Z", "said": "Run it now?"}}),
        ];
        let wants = vec![
            want("SEEN01", "s1"),
            want("PICK01", "s2"),
            want("WORD01", "s3"),
            want("ASKS01", "s5"),
        ];
        // How long ago each was wanted is the clock's to say, and
        // no part of what a look is read from.
        let read = |sessions: &[Value]| {
            let mut looks = only(&wants, sessions);
            for look in &mut looks {
                look.ago.clear();
            }
            looks
        };
        let shown = read(&listed(&sessions));
        let cells: Vec<Option<&str>> = shown.iter().map(|look| look.address.as_deref()).collect();
        let why = "what asks nothing of him: a look that offers a pick, one that takes his \
                   words, a question and a session no cell here is of are none of them";
        assert_eq!(cells, [Some("SEEN01")], "{why}");
        // The node is asked for all a look is read from: one read
        // from its answer is the one read from the session whole.
        assert_eq!(shown, read(&sessions), "the ask left out what a look holds");
        assert!(
            shown[0].answer.is_some(),
            "nothing tells its session he saw it"
        );
    }
}
