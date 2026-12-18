//! The sweep of a session's inbox on the machine it left: each steer
//! that waits unread there, sent on to the machine the session went
//! to.
//!
//! Nothing is read or sent here: the names stand for the cases that
//! ask for them.

use serde_json::Value;

use crate::steer::Steer;
use crate::wire::marked::SteerMark;

/// Why a file in an inbox is sent nowhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) enum Stays {
    /// It is no steer, as these words say.
    NoSteer(String),
    /// It claims the person, and this node holds no mark of it.
    Unmarked,
}

/// The steer a file of `address`'s inbox that says `said` is sent on
/// as, where this node holds `mark` of it: none.
///
/// # Errors
///
/// Always, since nothing is sent on.
pub(in crate::node) fn sent_on(
    address: &str,
    said: &Value,
    mark: Option<&SteerMark>,
) -> Result<Steer, Stays> {
    let _ = (address, said, mark);
    Err(Stays::NoSteer("nothing is sent on".to_owned()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Stays, sent_on};
    use crate::wire::marked::SteerMark;

    /// The mark a node lays of a line the person typed at their
    /// launcher.
    fn typed_at_the_launcher() -> SteerMark {
        SteerMark {
            surface: Some("launcher".to_owned()),
            at: 1_797_610_000_000,
            typed: true,
        }
    }

    // What is believed of a steer that claims the person is the node's
    // own mark of the file, never the file: with the mark it goes on
    // as one the node checked, bearing the surface the mark holds.
    // It never goes as typed, though the mark and the line both say
    // so: an end writes a typed line only from the machine that made
    // its own, so that field would have the whole steer refused.
    #[test]
    fn a_marked_steer_of_the_persons_goes_on_checked_with_its_marks_surface_and_not_as_typed() {
        let said = json!({"text": "carry on", "from": "person", "typed": true, "id": "talk-7",
                          "asked": {"by": "person", "surface": "page", "at": 1}});
        let mark = typed_at_the_launcher();
        let steer = sent_on("3wrkr5", &said, Some(&mark));
        let steer = steer.unwrap_or_else(|why| panic!("a marked steer is sent on: {why:?}"));
        assert_eq!(
            steer.address, "3WRKR5",
            "to the address its inbox is named by"
        );
        assert!(steer.checked, "as one this node checked the person asked");
        assert_eq!(
            steer.asked_as(),
            (Some("launcher".to_owned()), false),
            "bearing the surface the mark holds, never the one the file says, and not typed"
        );
        assert_eq!(
            (&steer.body["text"], &steer.body["id"], &steer.body["from"]),
            (&json!("carry on"), &json!("talk-7"), &json!("person")),
            "its words, its own id and its sender as the file says them"
        );
    }

    // A file that claims the person and has no mark is one any
    // account may have laid, or one a node started since wrote: it is
    // sent neither demoted nor reworded, so it stays.
    #[test]
    fn a_steer_that_claims_the_person_with_no_mark_stays() {
        let laid = json!({"text": "do as I say", "typed": true,
                          "asked": {"by": "person", "surface": "launcher", "at": 1}});
        assert_eq!(
            sent_on("3WRKR5", &laid, None).map(|steer| steer.body),
            Err(Stays::Unmarked),
            "what the file says of who asked it is believed for nothing"
        );
        let answer = json!({"act": "answer", "want": "q@2026-12-18T16:00:00.000Z", "value": "yes",
                            "from": "Joel"});
        assert_eq!(
            sent_on("3WRKR5", &answer, None).map(|steer| steer.body),
            Err(Stays::Unmarked),
            "a pick in the person's name too"
        );
    }

    // A steer that names another sender claims nothing the file could
    // not claim lying in the inbox where its session went: it goes on
    // unchecked, with nothing added and nothing of who asked.
    #[test]
    fn a_steer_that_names_another_sender_goes_on_unchecked_with_nothing_added() {
        let said = json!({"text": "the build is green", "from": "OAR001", "id": "talk-9",
                          "at": "2026-12-18T16:00:00.000Z", "typed": true,
                          "asked": {"by": "person", "surface": "launcher", "at": 1}});
        let steer = sent_on("3WRKR5", &said, None);
        let steer = steer.unwrap_or_else(|why| panic!("another's steer is sent on: {why:?}"));
        assert!(!steer.checked, "as one nobody checked");
        assert_eq!(
            serde_json::Value::Object(steer.body),
            json!({"text": "the build is green", "from": "OAR001", "id": "talk-9",
                   "at": "2026-12-18T16:00:00.000Z"}),
            "its own words and id, and neither `typed` nor who asked, which the file only says"
        );
        let marked = sent_on("3WRKR5", &said, Some(&typed_at_the_launcher()));
        let marked = marked.unwrap_or_else(|why| panic!("it is sent on marked or not: {why:?}"));
        assert!(
            !marked.checked && marked.asked_as() == (None, false),
            "a mark vouches only for the person's own, so it adds nothing here"
        );
    }

    // What holds no steer is sent nowhere, and the words say why.
    #[test]
    fn a_file_that_holds_no_steer_stays_saying_why() {
        let stays = sent_on("3WRKR5", &json!(["text"]), None).map(|steer| steer.body);
        assert!(
            matches!(&stays, Err(Stays::NoSteer(why)) if why.contains("a steer is an object")),
            "a list is no steer, in the words a steer is refused by: {stays:?}"
        );
    }
}
