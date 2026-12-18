//! The landings a session says it withdrew: its own way to take one of
//! its landings off the person's list, which until 17 December 2026 had
//! none but his reading it (read.rs says what came of that).
//!
//! A session says each in its presence, `landingsWithdrawn`, a list of
//! `{ref, at, withdrawn}`: the landing's ref and when it landed, both
//! as the landing said them, and when it was withdrawn, as a presence
//! says a time. The daemon keys a landing by its session, its ref and
//! when it landed (landed.rs), and reads the session from the presence
//! that says the withdrawal, so a session reaches no landing but its
//! own. Nothing else of a presence is read here, so no ask, look or
//! held row is in reach of the word.
//!
//! The daemon keeps what it hears beside what he read and never among
//! it (landed.rs's `Reading`), from the first hearing, since a presence
//! says a landing for a day and five landings at the most. Nothing
//! takes a withdrawal back: the same ref landed again lands at another
//! time, and reads anew.

use serde_json::Value;

use crate::clock;
use crate::landed;
use crate::session::Session;

/// The field of a presence that says them.
pub const SAID: &str = "landingsWithdrawn";

/// The landings `session`'s presence says it withdrew, each by its
/// landing's key and when, in milliseconds: when it says, or `now`
/// where it says no time that reads as one or one ahead of `now`, since
/// nothing is withdrawn after it's heard to be. None of a session that
/// says neither an id nor an address, which keys nothing, and none of
/// an entry that names no ref or no time its landing landed.
pub fn said(session: Session, now: i64) -> Vec<(String, i64)> {
    let by = if session.id().is_empty() {
        session.address()
    } else {
        session.id()
    };
    let entries = session
        .presence()
        .and_then(|presence| presence[SAID].as_array())
        .filter(|_| !by.is_empty());
    let named = |one: &Value| {
        one["ref"].as_str().is_some_and(|said| !said.is_empty()) && !one["at"].is_null()
    };
    entries
        .into_iter()
        .flatten()
        .filter(|one| named(one))
        .map(|one| {
            let at = clock::ms_of(&one["withdrawn"]).map_or(now, |at| at.min(now));
            (landed::key_by(by, one), at)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::json;

    use super::*;
    use crate::landed::tests::landed;
    use crate::landed::{Reading, TRY};

    const TRY_IT: &str = "After the next switch, open Agents.";

    /// Noon in UTC on 11 November 2026, which the cases read at, in ms.
    fn noon() -> i64 {
        clock::ms_of(&json!("2026-11-11T12:00:00Z")).expect("a time")
    }

    /// A session at SKIFF going by the id s, its presence saying it
    /// withdrew `withdrawn`.
    fn session(withdrawn: &Value) -> Value {
        json!({"standing": "running", "presence": {"session": "s",
            "addresses": ["SKIFF"], SAID: withdrawn}})
    }

    /// A landing as the node keeps one of the session s.
    fn kept(reference: &str, at: &str) -> Value {
        json!({"session": "s", "address": "SKIFF", "ref": reference, "at": at,
            "what": format!("Land {reference}"), "person": TRY_IT})
    }

    #[test]
    fn a_session_withdraws_by_the_key_its_own_landing_has() {
        let presence = session(&json!([
            {"ref": "o#1", "at": "2026-11-11T11:00:00Z", "withdrawn": "2026-11-11T11:30:00Z"},
            {"ref": "o#2", "at": 1_794_394_800_000_i64, "withdrawn": "2026-11-11T13:00:00Z"},
            {"ref": "o#3", "at": "2026-11-11T09:00:00Z"},
            {"ref": "", "at": "2026-11-11T09:00:00Z", "withdrawn": "2026-11-11T11:30:00Z"},
            {"ref": "o#5", "withdrawn": "2026-11-11T11:30:00Z"},
            "o#6",
        ]));
        let half_past = noon() - 30 * 60 * 1000;
        assert_eq!(
            said(Session(&presence), noon()),
            [
                ("s o#1 2026-11-11T11:00:00Z".to_owned(), half_past),
                ("s o#2 1794394800000".to_owned(), noon()),
                ("s o#3 2026-11-11T09:00:00Z".to_owned(), noon()),
            ],
            "each by its session's id, its ref and when it landed as said, at the time it \
             says: one dated ahead or saying no time is withdrawn now, and one naming no \
             ref or no landing's time is passed over"
        );
    }

    #[test]
    fn a_session_with_no_name_or_no_word_of_it_withdraws_nothing() {
        let entry = json!([{"ref": "o#1", "at": "2026-11-11T11:00:00Z"}]);
        let nameless = json!({"standing": "running", "presence": {SAID: entry}});
        let by_address = json!({"standing": "running",
            "presence": {"addresses": ["SKIFF1"], SAID: entry}});
        let silent = json!({"standing": "running", "presence": {"session": "s"}});
        let unlisted = session(&json!({"ref": "o#1"}));
        assert_eq!(
            [
                said(Session(&nameless), 9),
                said(Session(&by_address), 9),
                said(Session(&silent), 9),
                said(Session(&unlisted), 9),
            ],
            [
                vec![],
                vec![("SKIFF1 o#1 2026-11-11T11:00:00Z".to_owned(), 9)],
                vec![],
                vec![],
            ],
            "none of a presence naming no session, by its address where it says no id as \
             its landings are keyed, none where it says nothing withdrawn, none where what \
             it says is no list"
        );
    }

    /// The landings listed of `landings` where `read` is kept: each by
    /// its ref, when he read it and when it was withdrawn; and each try
    /// record's landing with when he read it.
    fn listed(landings: &[Value], read: &Reading) -> (Vec<Value>, Vec<Value>) {
        let (records, _) = landed(landings.iter(), &[], read, noon());
        let of = |kind: &'static str| records.iter().filter(move |one| one["kind"] == kind);
        let rows = of("landed")
            .map(|one| &one["landed"])
            .map(|one| json!([one["ref"], one["read"], one.get("withdrawn")]));
        let tries = of(TRY).map(|one| json!([one["try"]["landing"], one["try"]["read"]]));
        (rows.collect(), tries.collect())
    }

    #[test]
    fn a_landing_withdrawn_leaves_to_try_and_says_so_with_nothing_read() {
        let landings = [
            kept("o#1", "2026-11-11T11:00:00Z"),
            kept("o#2", "2026-11-11T10:00:00Z"),
            kept("o#3", "2026-11-11T09:00:00Z"),
        ];
        let read = Reading {
            at: BTreeMap::from([("s o#2 2026-11-11T10:00:00Z".to_owned(), Some(1000))]),
            withdrawn: BTreeMap::from([
                ("s o#1 2026-11-11T11:00:00Z".to_owned(), 2000),
                ("s o#2 2026-11-11T10:00:00Z".to_owned(), 3000),
            ]),
            quiet_from: None,
        };
        let (rows, tries) = listed(&landings, &read);
        assert_eq!(
            rows,
            [
                json!(["o#1", null, 2000]),
                json!(["o#2", 1000, 3000]),
                json!(["o#3", null, null]),
            ],
            "each landing is still listed: the one withdrawn says when and that he never \
             read it, the one he read before it was withdrawn says both, and the third \
             says neither"
        );
        assert_eq!(
            tries,
            [
                json!(["landed:agents:s o#2 2026-11-11T10:00:00Z", 1000]),
                json!(["landed:agents:s o#3 2026-11-11T09:00:00Z", null]),
            ],
            "the one withdrawn unread waits in To Try no more and is in no History as read; \
             the one he read is there as his reading, and the third still waits"
        );
    }

    #[test]
    fn what_a_session_did_in_his_name_is_never_withdrawn_from_his_record() {
        let mut approved = kept("tide#12", "2026-11-11T11:00:00Z");
        approved["approval"] = json!({"change": "https://example.org/tide/pull/12"});
        let mut posted = kept("tide#13 posts", "2026-11-11T10:00:00Z");
        posted["posted"] = json!({"kind": "review", "posts": 1,
            "change": "https://example.org/tide/pull/13"});
        let read = Reading {
            at: BTreeMap::new(),
            withdrawn: BTreeMap::from([
                ("s tide#12 2026-11-11T11:00:00Z".to_owned(), 2000),
                ("s tide#13 posts 2026-11-11T10:00:00Z".to_owned(), 2000),
            ]),
            quiet_from: None,
        };
        let (rows, _) = listed(&[approved, posted], &read);
        assert_eq!(
            rows,
            [
                json!(["tide#12", null, null]),
                json!(["tide#13 posts", null, null]),
            ],
            "a review approved for him and a post made in his name each stand as they \
             were said, whatever their session says of withdrawing them"
        );
    }
}
