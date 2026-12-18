//! What came of an answer of Joel's once its session read it: taken, or
//! refused, with why. The node says an answer was put the moment its steer
//! is written, before its session reads it, and a session refuses one to
//! an ask it has raised again since, or lowered. Until this, nothing came
//! back: the launcher went on saying the answer was sent (#9167's round).
//!
//! An answer's steer names a talk by an `id` its writer mints (the
//! harness's steer, as a typed talk's does), and its session writes how it
//! went as lines of that talk's record: `failed` with `why` where it took
//! nothing, else `delivered` and `replied`. Such a record holds no words
//! of his, so it's no talk the launcher lists (`talks::by_address` passes
//! over it) and no answer to read or wait on (`answered`), each by its
//! id, whatever its lines hold: told by their shape alone, a harness that
//! copied the steer's `from` or any text onto them made each taken answer
//! a talk row and an unread answer (#9217's round). It's served beside
//! its session's talks as a receipt, `{ id, stage, why }`, its stage
//! `failed` or `taken`. Only an id as the launcher mints one is an
//! answer's (`is_answers`), so a talk of another kind that says nothing
//! is never taken for one, and the same shape is what an answer may
//! name, what's read as a receipt and what's passed over as no talk:
//! what's kept from his talks is only what this daemon would steer. The
//! shell's own fold of the node's talk records passes over the same ids
//! by a copy of that rule, which the launcher also mints them by
//! (launcher/AnswerIds.js's `names` and `minted`), and which no check
//! holds to this one: change the two together.
//!
//! The daemon mints such an id too, for an answer it kept and hands
//! its session later (`minted`, wants/kept/turned.rs), so the rule
//! stands in three places: `is_answers` here, the launcher's
//! AnswerIds.js and that mint. One of the daemon's counts from
//! `OURS_FROM`, past any count the launcher reaches, so the two never
//! mint one id, and it is served to no shell (`by_address`), which
//! sent none of them.
//!
//! The to-do daemon names the talk of a done it hands a session by
//! the same shape, counted from `SHELLS_UNDER` (modules/to-do's
//! src/sends.rs), and follows that talk itself from the node. A shell
//! sent none of those either, so none is served to one: three dones
//! handed a session would else take the place of how an answer of
//! his to an ask of it went.
//!
//! A portal names the talk of an approval's answer its key gave by
//! the same shape, counted from two to the fortieth by its process
//! (modules/portal's src/looks/answer/keyed.rs), and follows that
//! talk itself from the node; it is served to no shell either.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::clock;

/// How an answer's talk id begins.
const BEGINS: &str = "answer-";

/// How many receipts a session is served, the newest: as many as the
/// answers the launcher keeps of one (TalkAnswers.js's `KEPT`).
pub const KEPT: usize = 3;

/// The least second number of an id this daemon mints, two to the
/// sixty-third: the launcher's is how many answers one shell has
/// named, counted up from one in a QML int (Agents.qml's
/// `answersNamed`), which ends thirty-two doublings short of this.
const OURS_FROM: u64 = 1 << 63;

/// The second number no shell's id reaches, a million: a shell
/// counts the answers it has named up from one and starts again
/// with each start of it, and a daemon that names a talk by this
/// shape counts from here up, the to-do daemon from this very
/// number and this one from `OURS_FROM`.
const SHELLS_UNDER: u64 = 1_000_000;

/// An answer named a talk whose id isn't an answer's as the launcher
/// mints one (`is_answers`).
#[derive(Debug, PartialEq, Eq)]
pub struct Unfit;

/// The talk id an answer names, its ask's `talk` (the ask's own `id` is
/// the one its reply is told by): none where it names none, as an answer
/// from a shell before this does, and `Unfit` where it names one that
/// isn't an answer's (`is_answers`), so a writer's mistake is refused
/// rather than sent on to be dropped unsaid.
pub fn id_of(said: &Value) -> Result<Option<&str>, Unfit> {
    if said.is_null() {
        return Ok(None);
    }
    said.as_str()
        .filter(|id| is_answers(id))
        .map(Some)
        .ok_or(Unfit)
}

/// Whether `id` is an answer's talk as the launcher mints one,
/// `answer-<ms>-<n>`: each a whole number `sent` can read, written as
/// itself with no zero before it, so no two ids read as one moment's and
/// none runs past the 48 letters two such numbers make, which is within
/// what the harness takes for a file's name. It's the only shape whose
/// order among a session's receipts is known: one of any other letters
/// was taken and then read as the oldest, the first dropped (#9217's
/// round).
pub fn is_answers(id: &str) -> bool {
    let whole = |part: &str| {
        part.bytes().all(|one| one.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
            && part.parse::<u64>().is_ok()
    };
    id.strip_prefix(BEGINS)
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(at, nth)| whole(at) && whole(nth))
}

/// The id of the talk an answer kept names as it is handed the node at
/// `at_ms` (wants/kept/turned.rs): an answer's, as `is_answers` knows
/// one, by the moment of that handing, so each handing names a talk
/// of its own, a talk being read failed for good by any line
/// (`receipt_of`). The daemon hands one session one answer at a time,
/// so the moment tells its handings apart, and the count is
/// `OURS_FROM`, which the launcher never mints.
pub fn minted(at_ms: i64) -> String {
    format!("{BEGINS}{}-{OURS_FROM}", u64::try_from(at_ms).unwrap_or(0))
}

/// Whether `id`, an answer's, is one a shell minted: neither this
/// daemon's nor the to-do daemon's.
fn is_a_shells(id: &str) -> bool {
    sent(id).1 < SHELLS_UNDER
}

/// When the person gave the answer whose talk is `id`, by its
/// shell's clock as it minted that id. None for a talk of a
/// daemon's minting, which names the moment of a handing.
pub fn answered_at(id: &str) -> Option<i64> {
    let at = is_a_shells(id).then(|| sent(id).0)?;
    i64::try_from(at).ok().filter(|at| *at > 0)
}

/// How one answer went, as its session said it on its talk's lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Went {
    /// Its session's address, in capitals.
    pub address: String,
    /// The id of its talk.
    pub id: String,
    /// Why its session took nothing of it; none where it took it.
    pub why: Option<String>,
    /// When its session first said it took it, by that session's own
    /// clock; none where it took nothing, or its line bears no time.
    pub at: Option<i64>,
}

/// How each answer among the node's talk `records` went, whole and
/// in their order: every one its session said something of, the
/// daemon's own too, where `by_address` gives a shell its newest.
pub fn each<'a>(records: impl Iterator<Item = &'a Value>) -> Vec<Went> {
    let went = |record: &Value| {
        let receipt = receipt_of(record)?;
        let failed = receipt["stage"] == "failed";
        Some(Went {
            address: record["address"].as_str()?.to_uppercase(),
            id: receipt["id"].as_str()?.to_owned(),
            why: failed.then(|| receipt["why"].as_str().unwrap_or("").to_owned()),
            at: taken_at(record).filter(|_| !failed),
        })
    };
    records.filter_map(went).collect()
}

/// When an answer was sent and which of that moment's it was, from its
/// id, `answer-<ms>-<n>`, so the newest are known without their lines.
fn sent(id: &str) -> (u64, u64) {
    let mut parts = id.strip_prefix(BEGINS).unwrap_or("").split('-');
    let mut number = || parts.next().and_then(|part| part.parse().ok()).unwrap_or(0);
    (number(), number())
}

/// Whether `line`, of a talk, says its session took what the talk
/// carried.
fn took(line: &Value) -> bool {
    line["stage"] == "delivered" || line["stage"] == "replied"
}

/// When the session of the talk `record` first said it took what the
/// talk carried, as the lines that say so time it.
fn taken_at(record: &Value) -> Option<i64> {
    let lines = record["lines"].as_array()?.iter().filter(|line| took(line));
    lines.filter_map(|line| clock::ms_of(&line["at"])).min()
}

/// One talk record as a receipt, where it's an answer's and its session
/// has said how it went.
fn receipt_of(record: &Value) -> Option<Value> {
    let id = record["id"].as_str().filter(|id| is_answers(id))?;
    let lines = record["lines"].as_array()?;
    let failed = lines.iter().rfind(|line| line["stage"] == "failed");
    let taken = lines.iter().any(took);
    match (failed, taken) {
        (Some(line), _) => Some(json!({"id": id, "stage": "failed",
            "why": line["why"].as_str().unwrap_or("")})),
        (None, true) => Some(json!({"id": id, "stage": "taken", "why": ""})),
        (None, false) => None,
    }
}

/// Each session's receipts among the node's talk `records`, by its
/// address in capitals, the newest `KEPT`, newest first. One of a
/// daemon's minting, this one's or the to-do daemon's, is none of
/// them: no shell sent it, and it would take the place of one a
/// shell did.
pub fn by_address<'a>(records: impl Iterator<Item = &'a Value>) -> HashMap<String, Vec<Value>> {
    let mut by: HashMap<String, Vec<Value>> = HashMap::new();
    for record in records {
        let (Some(address), Some(receipt)) = (record["address"].as_str(), receipt_of(record))
        else {
            continue;
        };
        if !receipt["id"].as_str().is_some_and(is_a_shells) {
            continue;
        }
        by.entry(address.to_uppercase()).or_default().push(receipt);
    }
    for receipts in by.values_mut() {
        receipts.sort_by_key(|one| std::cmp::Reverse(sent(one["id"].as_str().unwrap_or(""))));
        receipts.truncate(KEPT);
    }
    by
}

/// The served talks' `records` (`inboxes::records`), each with its
/// session's receipts, and a record of receipts alone, keyed and placed
/// as theirs are (`key_of`), for a session with no talk to show.
pub fn joined<S: std::hash::BuildHasher>(
    mut records: Vec<Value>,
    receipts: &HashMap<String, Vec<Value>, S>,
    key_of: &dyn Fn(&str) -> Value,
) -> Vec<Value> {
    let mut left: Vec<&String> = receipts.keys().collect();
    for record in &mut records {
        let address = record["address"].as_str().unwrap_or("").to_owned();
        if let Some(theirs) = receipts.get(&address) {
            record["receipts"] = json!(theirs);
            left.retain(|one| **one != address);
        }
    }
    left.sort();
    for address in left {
        let mut record = key_of(address);
        record["talks"] = json!([]);
        record["receipts"] = json!(receipts[address]);
        records.push(record);
    }
    records
}

#[cfg(test)]
mod tests {
    use super::*;

    type Fixed = std::hash::BuildHasherDefault<std::collections::hash_map::DefaultHasher>;

    fn record(address: &str, id: &str, lines: &Value) -> Value {
        json!({"address": address, "id": id, "lines": lines})
    }

    #[test]
    fn an_answer_names_a_talk_only_by_an_id_the_launcher_mints() {
        let named = [
            (json!(null), Ok(None)),
            (
                json!("answer-1796800000000-1"),
                Ok(Some("answer-1796800000000-1")),
            ),
            (json!("answer-0-0"), Ok(Some("answer-0-0"))),
            (json!("answer-a.b_c"), Err(Unfit)),
            (json!("answer-7"), Err(Unfit)),
            (json!("answer-7-"), Err(Unfit)),
            (json!("answer--7"), Err(Unfit)),
            (json!("answer-7-1-2"), Err(Unfit)),
            (json!("answer-+7-1"), Err(Unfit)),
            (json!("answer-7-99999999999999999999"), Err(Unfit)),
            (json!("answer-07-1"), Err(Unfit)),
            (json!("answer-7-00"), Err(Unfit)),
            (json!(format!("answer-{}1-1", "0".repeat(60))), Err(Unfit)),
            (json!("talk-1796800000000-1"), Err(Unfit)),
            (json!("answer-a/b"), Err(Unfit)),
            (json!("answer-7 -1"), Err(Unfit)),
            (json!(7), Err(Unfit)),
            (json!(""), Err(Unfit)),
        ];
        for (said, meant) in named {
            assert_eq!(id_of(&said), meant, "an answer naming {said} as its talk");
        }
    }

    #[test]
    fn a_receipt_reads_what_its_lines_say_wherever_they_sit() {
        let line = |stage: &str, why: &str| json!({"stage": stage, "why": why});
        let said = |lines: Value| {
            receipt_of(&record("SKIFF", "answer-7-1", &lines))
                .map(|one| (one["stage"].clone(), one["why"].clone()))
        };
        let cases = [
            (
                json!([line("failed", "first"), line("failed", "last")]),
                Some((json!("failed"), json!("last"))),
                "refused twice, it gives the why said last",
            ),
            (
                json!([line("failed", "gone"), line("delivered", "")]),
                Some((json!("failed"), json!("gone"))),
                "a refusal is never read as taken, though a delivery follows it",
            ),
            (
                json!([line("delivered", "")]),
                Some((json!("taken"), json!(""))),
                "delivered alone is taken",
            ),
            (
                json!([line("replied", "")]),
                Some((json!("taken"), json!(""))),
                "replied alone is taken",
            ),
            (
                json!([line("reading", "")]),
                None,
                "reading says nothing yet",
            ),
        ];
        for (lines, meant, why) in cases {
            assert_eq!(said(lines), meant, "{why}");
        }
    }

    #[test]
    fn a_session_is_served_how_its_newest_answers_went() {
        let failed = json!([{"stage": "failed", "why": "nothing here waits for it",
            "at": "2026-12-09T15:00:00.000Z"}]);
        let taken = json!([{"stage": "delivered", "session": "s-1", "text": ""},
            {"stage": "replied", "text": "Taken: this session has the answer."}]);
        // A talk said both ways took nothing: a refusal is never read as taken.
        let both = json!([{"stage": "delivered", "session": "s-1", "text": ""},
            {"stage": "failed", "why": "nothing here waits for it"}]);
        let records = [
            record("skiff", "answer-5-1", &failed),
            record("SKIFF", "answer-7-2", &taken),
            record("SKIFF", "answer-7-10", &taken),
            record("SKIFF", "answer-6-1", &both),
            record("SKIFF", "answer-9-1", &json!([])),
            record("SKIFF", "talk-8-1", &failed),
            record("SKIFF", "answer-08-1", &taken),
            record("REEF", "answer-1-1", &json!([{"stage": "reading"}])),
        ];
        let by = by_address(records.iter());
        assert_eq!(
            by.keys().collect::<Vec<_>>(),
            vec!["SKIFF"],
            "a session with nothing said of an answer's talk has no receipt"
        );
        assert_eq!(
            json!(by["SKIFF"]),
            json!([
                {"id": "answer-7-10", "stage": "taken", "why": ""},
                {"id": "answer-7-2", "stage": "taken", "why": ""},
                {"id": "answer-6-1", "stage": "failed", "why": "nothing here waits for it"},
            ]),
            "the newest three by when they were sent, a talk's record never one, nor one \
             with no line of how it went, nor one whose id is no answer's"
        );
    }

    /// An answer the daemon kept and hands later names a talk of the
    /// daemon's own minting, so its session says how it went too. The
    /// launcher counts its ids up from one in a QML int, so one whose
    /// count is past every such int is never the launcher's, and a
    /// refusal of the one is never read as a refusal of the other.
    #[test]
    fn an_id_the_daemon_mints_is_an_answers_and_never_one_the_launcher_mints() {
        let at = 1_797_336_000_000;
        let id = minted(at);
        assert!(is_answers(&id), "{id} is no answer's id");
        assert_eq!(
            id_of(&json!(id)),
            Ok(Some(id.as_str())),
            "{id} names no talk"
        );
        let (when, nth) = sent(&id);
        assert_eq!(
            when, 1_797_336_000_000,
            "{id} says another moment than its handing"
        );
        assert!(
            nth > u64::from(u32::MAX),
            "{id} counts {nth}, which a launcher counting in a QML int may mint too"
        );
        assert_ne!(minted(at + 1), id, "two handings named one talk");
    }

    /// What a session is served is how the answers the launcher sent
    /// went, the newest three: one the daemon minted is none of them,
    /// and takes no place among them. Read whole, for the keep, every
    /// one is there, the daemon's too.
    #[test]
    fn a_receipt_of_the_daemons_minting_is_read_whole_and_served_to_no_shell() {
        let failed = json!([{"stage": "failed", "why": "raised again since"}]);
        let taken = json!([{"stage": "delivered"}]);
        let ours = minted(9);
        let records = [
            record("skiff", "answer-5-1", &taken),
            record("SKIFF", "answer-6-1", &taken),
            record("SKIFF", "answer-7-1", &failed),
            record("SKIFF", &ours, &failed),
            record("SKIFF", "answer-4-1", &taken),
            record("SKIFF", "talk-8-1", &failed),
        ];
        let served: Vec<Value> = by_address(records.iter())["SKIFF"]
            .iter()
            .map(|one| one["id"].clone())
            .collect();
        assert_eq!(
            served,
            [
                json!("answer-7-1"),
                json!("answer-6-1"),
                json!("answer-5-1")
            ],
            "the three a shell is served held one it never sent, or lost one it did"
        );
        let went = |id: &str, why: Option<&str>| Went {
            address: "SKIFF".to_owned(),
            id: id.to_owned(),
            why: why.map(str::to_owned),
            at: None,
        };
        assert_eq!(
            each(records.iter()),
            [
                went("answer-5-1", None),
                went("answer-6-1", None),
                went("answer-7-1", Some("raised again since")),
                went(&ours, Some("raised again since")),
                went("answer-4-1", None),
            ],
            "read whole, each answer's going is there, the daemon's own too, and no talk's"
        );
    }

    /// An answer taken says when by its session's own clock, the
    /// first of the lines that say so, for the keep to set a presence
    /// against (`wants/kept/answer_held.rs`). One refused says no such
    /// time, whatever its other lines bear, nor does one whose lines
    /// bear none.
    #[test]
    fn an_answer_taken_says_when_its_session_first_said_so() {
        let line = |stage: &str, at: &str| json!({"stage": stage, "at": at});
        let (early, late) = ("2026-12-15T12:00:04.000Z", "2026-12-15T12:00:09.500Z");
        let records = [
            record(
                "SKIFF",
                "answer-5-1",
                &json!([line("replied", late), line("delivered", early)]),
            ),
            record(
                "SKIFF",
                "answer-6-1",
                &json!([line("delivered", early), line("failed", late)]),
            ),
            record("SKIFF", "answer-7-1", &json!([{"stage": "delivered"}])),
        ];
        let at: Vec<Option<i64>> = each(records.iter()).iter().map(|one| one.at).collect();
        assert_eq!(
            at,
            [Some(1_797_336_004_000), None, None],
            "as when each answer was taken: one delivered and then replied to, one \
             delivered and then refused, and one whose line bears no time"
        );
    }

    /// The to-do daemon names the talk of a done it hands a session
    /// by an answer's id too, counted from a million, and follows that
    /// talk itself. No shell sent one, so none is served to one: three
    /// dones handed a session after it turned an answer of his back
    /// leave that turning back served, where the launcher reads it.
    #[test]
    fn a_done_handed_a_session_takes_the_place_of_no_answers_receipt() {
        let failed = json!([{"stage": "failed", "why": "raised again since"}]);
        let taken = json!([{"stage": "delivered"}]);
        let records = [
            record("SKIFF", "answer-5-1", &failed),
            record("SKIFF", "answer-6-1000000", &taken),
            record("SKIFF", "answer-7-1000001", &taken),
            record("skiff", "answer-8-1000002", &failed),
            record("SKIFF", "answer-4-999999", &taken),
        ];
        assert_eq!(
            json!(by_address(records.iter())["SKIFF"]),
            json!([
                {"id": "answer-5-1", "stage": "failed", "why": "raised again since"},
                {"id": "answer-4-999999", "stage": "taken", "why": ""},
            ]),
            "three dones handed after an answer was turned back: the answers a shell \
             sent, that turning back among them, and no done's"
        );
        let ids: Vec<String> = each(records.iter()).into_iter().map(|one| one.id).collect();
        assert_eq!(
            ids,
            [
                "answer-5-1",
                "answer-6-1000000",
                "answer-7-1000001",
                "answer-8-1000002",
                "answer-4-999999"
            ],
            "read whole, each going is there, a done's too"
        );
    }

    #[test]
    fn receipts_ride_their_sessions_talks_or_a_record_of_their_own() {
        let key_of = |address: &str| {
            json!({"key": format!("talks:agents:{address}"),
            "kind": "talks", "address": address})
        };
        // A map of one fixed order, which isn't that of its addresses, so the order
        // given is `joined`'s own on every run.
        let mut receipts: HashMap<String, Vec<Value>, Fixed> = HashMap::default();
        for (address, nth) in ["SKIFF", "REEF", "ATOLL", "WEIR", "JETTY", "KEDGE"]
            .into_iter()
            .zip(1..)
        {
            receipts.insert(
                address.to_owned(),
                vec![json!({"id": format!("answer-{nth}-1")})],
            );
        }
        let unsorted: Vec<&String> = receipts.keys().filter(|one| *one != "SKIFF").collect();
        assert!(
            !unsorted.is_sorted(),
            "the map gives its addresses in their order already, {unsorted:?}, so nothing \
             here shows who orders them"
        );
        let talks = vec![
            json!({"key": "talks:agents:SKIFF", "kind": "talks", "address": "SKIFF",
                "talks": [{"id": "talk-1"}]}),
            json!({"key": "talks:agents:WHARF", "kind": "talks", "address": "WHARF",
                "talks": []}),
        ];
        assert_eq!(
            json!(joined(talks, &receipts, &key_of)),
            json!([
                {"key": "talks:agents:SKIFF", "kind": "talks", "address": "SKIFF",
                    "talks": [{"id": "talk-1"}], "receipts": [{"id": "answer-1-1"}]},
                {"key": "talks:agents:WHARF", "kind": "talks", "address": "WHARF",
                    "talks": []},
                {"key": "talks:agents:ATOLL", "kind": "talks", "address": "ATOLL",
                    "talks": [], "receipts": [{"id": "answer-3-1"}]},
                {"key": "talks:agents:JETTY", "kind": "talks", "address": "JETTY",
                    "talks": [], "receipts": [{"id": "answer-5-1"}]},
                {"key": "talks:agents:KEDGE", "kind": "talks", "address": "KEDGE",
                    "talks": [], "receipts": [{"id": "answer-6-1"}]},
                {"key": "talks:agents:REEF", "kind": "talks", "address": "REEF",
                    "talks": [], "receipts": [{"id": "answer-2-1"}]},
                {"key": "talks:agents:WEIR", "kind": "talks", "address": "WEIR",
                    "talks": [], "receipts": [{"id": "answer-4-1"}]},
            ]),
            "a session's receipts beside its talks, one with none left as it was, and those \
             with receipts alone given a record each, in the order of their addresses"
        );
    }
}
