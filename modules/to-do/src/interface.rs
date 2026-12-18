//! What the to-do daemon serves in version 1 of the shell's daemon
//! interface (RSCH-20261029-0E8050, "Daemons: One Interface"), which
//! daemon-serve speaks for every daemon: its kinds, and its four asks of
//! its own, Joel's word on a to-do and on a look, the launcher's word
//! that it drew a row (acts.rs answers them), and a surface's word
//! that a to-do's rising was noticed (rose.rs answers it).

use daemon_serve::asks::Domain;
use serde_json::Value;

/// The kinds of record this daemon keeps: each to-do, each look the
/// agents left, what waits on Joel counted whole, For You's History
/// of looks as ready rows, with their count (history.rs), and each
/// thing the receptors caught and still keep (caught.rs).
pub const DOMAIN: Domain = Domain {
    name: "to-do",
    kinds: &["to-do", "look", "waiting", "row", "summary", "caught"],
    sole: &[],
    named_only: &[],
};

/// The key of the one record that counts what waits.
pub const SUMMARY: &str = "waiting:summary";

/// Joel's word on a to-do, by its identity: `done`, or `notNow`, put off
/// until it says something new. `of` is who says the to-do it was given
/// on, where a session on another machine does, as that to-do's record
/// and its acts' asks say (acts.rs); an act on the folder's names none,
/// and an `of` that is empty or no text is kept as empty, which no to-do
/// is said by, so the act is refused rather than read as the folder's.
/// `said` is what the to-do's row showed when the act was given, the
/// count of that saying and then its words, which an act that names
/// `of` carries too: one named without the other is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Act {
    pub word: String,
    pub item: String,
    pub of: Option<String>,
    pub said: Option<String>,
}

/// The act an ask says, if it's one: `{"ask": "act", "act", "item"}`,
/// with `of` and `said` where it is on a to-do a session on another
/// machine said.
pub fn act_of(said: &Value) -> Option<Act> {
    (said["ask"] == "act").then(|| {
        let field = |name: &str| said[name].as_str().unwrap_or("").to_owned();
        Act {
            word: field("act"),
            item: field("item"),
            of: said.get("of").map(|_| field("of")),
            said: said.get("said").map(|_| field("said")),
        }
    })
}

/// Joel's word on a look: opened or cleared, and how, in his words.
#[derive(Clone, Debug, PartialEq)]
pub struct LookSettled {
    pub look: String,
    pub state: String,
    pub how: Value,
}

/// The look settled an ask says, if it's one:
/// `{"ask": "settle-look", "look", "state", "how"}`.
pub fn look_settled_of(said: &Value) -> Option<LookSettled> {
    (said["ask"] == "settle-look").then(|| {
        let field = |name: &str| said[name].as_str().unwrap_or("").to_owned();
        LookSettled {
            look: field("look"),
            state: field("state"),
            how: said["how"].clone(),
        }
    })
}

/// The launcher's word that it drew the row of a to-do a session on
/// another machine said: the to-do's identity, who says it and what
/// its row shows, each as that to-do's record gives them in its acts'
/// asks. One of the last two said in no words is kept as empty, which
/// no to-do bears, so the word is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub item: String,
    pub of: String,
    pub said: String,
}

/// The row drawn an ask says, if it's one:
/// `{"ask": "drawn", "item", "of", "said"}`.
pub fn drawn_of(said: &Value) -> Option<Drawn> {
    (said["ask"] == "drawn").then(|| {
        let field = |name: &str| said[name].as_str().unwrap_or("").to_owned();
        Drawn {
            item: field("item"),
            of: field("of"),
            said: field("said"),
        }
    })
}

/// A surface's word that it noticed a to-do's rising, by a notice it
/// gave or one it withheld: the to-do's identity, and the rising's
/// token as that to-do's record gives it (`rose.at`). One said in no
/// words is kept as empty, which no to-do and no rising bears, so the
/// word is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noticed {
    pub item: String,
    pub at: String,
}

/// The rising noticed an ask says, if it's one:
/// `{"ask": "noticed", "item", "at"}`. What else it says, as the `of`
/// and `said` a row drawn is said with, is not read: the token alone
/// names the rising.
pub fn noticed_of(said: &Value) -> Option<Noticed> {
    (said["ask"] == "noticed").then(|| {
        let field = |name: &str| said[name].as_str().unwrap_or("").to_owned();
        Noticed {
            item: field("item"),
            at: field("at"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_rising_said_noticed_is_read_as_its_item_and_the_risings_token() {
        assert_eq!(
            noticed_of(&json!({"id": 9, "ask": "noticed", "item": "Q:a",
                "of": "SKIFF1/s-skiff", "said": "2 [\"A\"]", "at": "2026-12-18T11:00:00Z"})),
            Some(Noticed {
                item: "Q:a".to_owned(),
                at: "2026-12-18T11:00:00Z".to_owned(),
            }),
            "a surface's word that it noticed a rising, whatever else it says"
        );
        assert_eq!(
            noticed_of(&json!({"id": 9, "ask": "noticed", "item": 7})),
            Some(Noticed {
                item: String::new(),
                at: String::new(),
            }),
            "its to-do or its token said in no words is kept as empty"
        );
        assert_eq!(
            noticed_of(&json!({"id": 9, "ask": "drawn", "item": "Q:a"})),
            None,
            "a row drawn is no rising noticed"
        );
    }

    #[test]
    fn a_row_said_drawn_is_read_as_its_item_who_says_it_and_what_it_shows() {
        assert_eq!(
            drawn_of(&json!({"id": 8, "ask": "drawn", "item": "Q:a",
                "of": "SKIFF1/s-skiff", "said": "2 [\"A\"]"})),
            Some(Drawn {
                item: "Q:a".to_owned(),
                of: "SKIFF1/s-skiff".to_owned(),
                said: "2 [\"A\"]".to_owned(),
            }),
            "the launcher's word that it drew a row"
        );
        assert_eq!(
            drawn_of(&json!({"id": 8, "ask": "drawn", "item": "Q:a", "of": 7})),
            Some(Drawn {
                item: "Q:a".to_owned(),
                of: String::new(),
                said: String::new(),
            }),
            "who says it or what it shows said in no words is kept as empty"
        );
        assert_eq!(
            drawn_of(&json!({"id": 8, "ask": "act", "act": "done", "item": "Q:a"})),
            None,
            "an act is no word that a row is drawn"
        );
    }

    #[test]
    fn a_to_dos_key_names_its_kind_however_many_colons_it_holds() {
        assert_eq!(
            DOMAIN.kind_of("to-do:QEST-1:sign-in"),
            Some("to-do"),
            "a to-do's key"
        );
        assert_eq!(
            DOMAIN.kind_of("look:01b53bb1"),
            Some("look"),
            "a look's key"
        );
        assert_eq!(DOMAIN.kind_of(SUMMARY), Some("waiting"), "the count's key");
        assert_eq!(
            DOMAIN.kind_of("row:looks-history:01b53bb1"),
            Some("row"),
            "History's row of a look"
        );
        assert_eq!(
            DOMAIN.kind_of("caught:github:jsama/tern#12"),
            Some("caught"),
            "a change a receptor caught"
        );
        assert_eq!(
            DOMAIN.kind_of("to-do:"),
            None,
            "a kind with nothing after it"
        );
        assert_eq!(
            DOMAIN.kind_of("disk:nvme0n1"),
            None,
            "another daemon's kind"
        );
    }

    #[test]
    fn an_act_names_what_joel_said_and_of_which_to_do() {
        assert_eq!(
            act_of(&json!({"id": 4, "ask": "act", "act": "done", "item": "QEST-1:sign-in"})),
            Some(Act {
                word: "done".into(),
                item: "QEST-1:sign-in".into(),
                of: None,
                said: None
            }),
            "an act on a to-do"
        );
        let far = json!({"ask": "act", "act": "notNow", "item": "Q:a", "of": "SKIFF1/s-skiff"});
        assert_eq!(
            act_of(&far).and_then(|act| act.of),
            Some("SKIFF1/s-skiff".to_owned()),
            "and who says the to-do, where the ask names one"
        );
        let unread = [json!(""), json!(7), Value::Null].map(|of| {
            act_of(&json!({"ask": "act", "act": "done", "item": "Q:a", "of": of}))
                .and_then(|act| act.of)
        });
        assert_eq!(
            unread,
            [
                Some(String::new()),
                Some(String::new()),
                Some(String::new())
            ],
            "an `of` that is empty or no text is kept as empty, never as none"
        );
        assert_eq!(
            act_of(&json!({"id": 5, "ask": "settle"})),
            None,
            "an ask that isn't an act"
        );
    }

    #[test]
    fn a_look_settled_names_the_look_what_joel_made_it_and_how() {
        assert_eq!(
            look_settled_of(&json!({"id": 6, "ask": "settle-look", "look": "a1",
                "state": "cleared", "how": "cleared from For You"})),
            Some(LookSettled {
                look: "a1".into(),
                state: "cleared".into(),
                how: json!("cleared from For You")
            }),
            "a look cleared"
        );
        assert_eq!(
            look_settled_of(&json!({"id": 7, "ask": "act", "act": "done"})),
            None,
            "an act on a to-do"
        );
    }
}
