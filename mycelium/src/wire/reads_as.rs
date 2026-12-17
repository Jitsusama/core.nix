//! Whether a session on another machine reads a quest here as it would
//! here, as an end of a link asks its own node and is answered.

use serde::{Deserialize, Serialize};

/// The hold a link's end asks its node of, and the session the other
/// end's node says runs in it: the pair to judge by, which is the
/// asking session's own or that of the hold it grew below, and the
/// node is never told which. A word here that a node doesn't know
/// refuses the ask whole, so none it can't weigh is passed by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadsAsHere {
    /// The machine the hold is on, as the link proved its other end.
    pub machine: String,
    /// The hold's id there, as that machine's node said it.
    pub held: String,
    /// The session that machine's node holds as running in the hold,
    /// by its id; none where it said none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

/// What a node answers [`ReadsAsHere`], by its own book of starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadsAs {
    /// A session there reads a quest here as it would here: no start
    /// the book holds, that began that hold on that machine or
    /// brought that session in or back, was strict.
    Yes,
    /// It doesn't, and why, in words a refusal says as they stand.
    No(String),
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::wire::Request;

    // A node from before this ask reads the line by its keys, and one
    // after it may read more: the session is a key only where one is
    // said, and the line read back is the ask it was written from.
    #[test]
    fn the_ask_is_written_with_a_session_only_where_one_is_said() {
        let of = |session: Option<&str>| {
            Request::ReadsAsHere(ReadsAsHere {
                machine: "tern".to_owned(),
                held: "7e60a735".to_owned(),
                session: session.map(str::to_owned),
            })
        };
        let bare = json!({"ReadsAsHere": {"machine": "tern", "held": "7e60a735"}});
        let mut with = bare.clone();
        with["ReadsAsHere"]["session"] = json!("s-oar1");

        for (asked, line) in [(of(None), bare), (of(Some("s-oar1")), with)] {
            let written = serde_json::to_value(&asked).expect("an ask is JSON");
            assert_eq!(written, line, "the line as it is written");
            let read = serde_json::from_value::<Request>(line).expect("the line reads back");
            assert_eq!(read, asked, "and the ask it reads back as");
        }
    }

    // A word the reader can't weigh may be what the asker rests on,
    // so the ask is refused whole, and the refusal names the word.
    #[test]
    fn an_ask_that_says_a_word_not_known_here_is_refused_naming_it() {
        let asked = json!({"machine": "tern", "held": "7e60a735", "below": "2c456223"});

        let read = serde_json::from_value::<ReadsAsHere>(asked).map_err(|error| error.to_string());

        let Err(refused) = read else {
            panic!("wanted the ask refused for a word this reader does not know")
        };
        assert!(
            refused.contains("`below`"),
            "wanted the refusal to name the word, `below`: {refused}"
        );
    }

    // What refuses travels as words the link says letter for letter,
    // so the answer's line is held too.
    #[test]
    fn the_answer_is_written_as_yes_or_as_no_with_its_reason() {
        let no = ReadsAs::No("that hold was started strict".to_owned());

        let yes = serde_json::to_value(ReadsAs::Yes).expect("an answer is JSON");
        let refused = serde_json::to_value(&no).expect("an answer is JSON");

        assert_eq!(yes, json!("Yes"), "a yes is the word alone");
        assert_eq!(
            refused,
            json!({"No": "that hold was started strict"}),
            "a no carries its reason as it stands"
        );
    }
}
