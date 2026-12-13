//! What Joel said to cells from outside their windows, as the finder
//! lists it: each is a talk the node keeps under its `said` kind, with
//! his words, the cell they went to and what became of them. The node
//! hides none of their text and leaves that to whoever shows them, so
//! the portal shows them only where it shows everything else, in the
//! terminal that is his own, and writes them nowhere.

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::cells::{self, Standing};

/// What became of a talk, as its record says (mycelium's PROTOCOL.md,
/// the `said` kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Became {
    /// Its session ended its turn on it without an answer.
    Failed,
    /// No session has taken it up yet, or nothing says one did.
    Sent,
    TakenUp,
    Answered,
}

impl Became {
    /// An answer stands whatever else its record says, and a failure
    /// over having been taken up, which every failed talk was.
    pub fn of(record: &Value) -> Self {
        let says = |field: &str| record.get(field).is_some_and(|said| !said.is_null());
        if says("answered") {
            Self::Answered
        } else if says("failed") {
            Self::Failed
        } else if says("taken_up") {
            Self::TakenUp
        } else {
            Self::Sent
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Sent => "sent",
            Self::TakenUp => "taken up",
            Self::Answered => "answered",
        }
    }

    /// The standing whose mark says it, so a talk that failed is
    /// marked as a cell that is stuck is, one its session works on as
    /// a cell that moves, and one that is answered as a cell at rest.
    pub fn stands(self) -> Standing {
        match self {
            Self::Failed => Standing::Stuck,
            Self::Sent => Standing::Quiet,
            Self::TakenUp => Standing::Moving,
            Self::Answered => Standing::Dormant,
        }
    }
}

/// One thing he said, as the node says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Talk {
    /// The node's key for it, which tells it from every other.
    pub key: String,
    /// The address of the cell it went to.
    pub address: String,
    /// What that cell is called now, or its address where the node
    /// holds no such cell.
    pub to: String,
    /// His words on one line, or what he did where he said none.
    pub words: String,
    pub became: Became,
    /// Why it failed, where it did and the node says.
    pub why: String,
    /// When he said it, as `cells::instant` puts it, so that the later
    /// of two sorts after whatever each was written to; none where the
    /// node wrote what that can't read.
    at: Option<String>,
    /// How long ago that was, as a wait is said; nothing where the
    /// instant can't be read.
    pub ago: String,
}

fn talk(
    (key, record): (&str, &Value),
    now: i64,
    named: &impl Fn(&str) -> Option<String>,
) -> Option<Talk> {
    // Each is a word from outside, drawn on one line.
    let text = |field: &Value| one_line(field.as_str().unwrap_or("")).trim().to_owned();
    let said = text(&record["text"]);
    let words = if said.is_empty() {
        text(&record["act"])
    } else {
        said
    };
    let address = text(&record["address"]);
    let at = cells::instant(&text(&record["at"]));
    let ago = at.as_deref().and_then(|at| cells::waited(at, now));
    (!words.is_empty() && !address.is_empty()).then(|| Talk {
        key: key.to_owned(),
        to: named(&address).unwrap_or_else(|| address.clone()),
        address,
        words,
        became: Became::of(record),
        why: text(&record["failed"]["why"]),
        ago: ago.unwrap_or_default(),
        at,
    })
}

/// Every talk among the records the node holds, the newest first, as
/// a mailbox lists what was sent, and after them any whose instant
/// can't be read; `named` says what a cell at an
/// address is called, and `now` is in seconds since 1970.
pub fn among<'a>(
    records: impl Iterator<Item = (&'a str, &'a Value)>,
    now: i64,
    named: impl Fn(&str) -> Option<String>,
) -> Vec<Talk> {
    let mut all: Vec<Talk> = records
        .filter_map(|record| talk(record, now, &named))
        .collect();
    all.sort_by(|one, other| (&other.at, &one.key).cmp(&(&one.at, &other.key)));
    all
}

/// Whether a talk answers what's typed: its words, the cell it went
/// to, by name or address, or what became of it holds every word of
/// it, whatever the case.
pub fn answers(talk: &Talk, typed: &str) -> bool {
    let (words, to, address) = (&talk.words, &talk.to, &talk.address);
    let said = format!("{words} {to} {address} {}", talk.became.word()).to_lowercase();
    let mut typed = typed.split_whitespace();
    typed.all(|word| said.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Noon on the eighth of December 2026, in seconds since 1970.
    const NOON: i64 = 1_796_731_200;

    /// The talks among some records, as an array holds them, with the
    /// one cell this node holds called by its name.
    fn said(records: &Value) -> Vec<Talk> {
        let keyed = records.as_array().into_iter().flatten();
        let keyed = keyed.map(|record| (record["key"].as_str().unwrap_or(""), record));
        among(keyed, NOON, |address| {
            (address == "MIRROR").then(|| "The Mirror Builds".to_owned())
        })
    }

    fn spoken(talk: &str, to: &str, text: &str, at: &str) -> Value {
        json!({"key": format!("said:{talk}"), "kind": "said", "talk": talk, "address": to,
            "machine": "kestrel", "text": text, "at": at})
    }

    #[test]
    fn the_talks_are_read_newest_first_each_with_what_became_of_it() {
        let mut answered = spoken("t1", "MIRROR", "rebuild the mirror", "2026-12-08T11:00:00Z");
        answered["taken_up"] = json!("2026-12-08T11:00:05Z");
        answered["answered"] = json!("2026-12-08T11:02:00Z");
        // A turn that ended with no answer and a later one that gave
        // one leave both marks, and the answer is what became of it.
        answered["failed"] = json!({"at": "2026-12-08T11:01:00Z", "why": "the turn ended"});
        let mut failed = spoken("t2", "GATE01", "open the gate", "2026-12-08T11:30:00Z");
        failed["taken_up"] = json!("2026-12-08T11:30:01Z");
        failed["failed"] = json!({"at": "2026-12-08T11:31:00Z", "why": "the turn ended"});
        let mut taken = spoken("t3", "MIRROR", "and the drawer", "2026-12-08T11:58:00Z");
        taken["taken_up"] = json!("2026-12-08T11:58:02Z");
        let sent = spoken("t4", "MIRROR", "", "2026-12-07T09:00:00Z");
        let mut parked = sent.clone();
        parked["act"] = json!("pause");
        let all = said(&json!([answered, parked, failed, sent, taken]));
        let read: Vec<_> = all
            .iter()
            .map(|one| (&*one.words, one.became, &*one.ago))
            .collect();
        assert_eq!(
            read,
            [
                ("and the drawer", Became::TakenUp, "2 min"),
                ("open the gate", Became::Failed, "30 min"),
                ("rebuild the mirror", Became::Answered, "1 h"),
                ("pause", Became::Sent, "1 d"),
            ],
            "one with neither words nor an act is no talk"
        );
        assert_eq!(all[0].to, "The Mirror Builds", "a cell held is named");
        assert_eq!(all[1].to, "GATE01", "one the node holds no more isn't");
        assert_eq!(all[1].why, "the turn ended");
        assert_eq!(all[0].key, "said:t3");
        let marks: Vec<_> = all.iter().map(|one| one.became.stands()).collect();
        let (stuck, moving) = (Standing::Stuck, Standing::Moving);
        assert_eq!(marks, [moving, stuck, Standing::Dormant, Standing::Quiet]);
    }

    #[test]
    fn a_talk_s_words_and_its_cell_are_one_line_each_whatever_the_node_said() {
        let odd = spoken(
            "t1",
            "MIR\u{7}ROR\n",
            "first\n\u{1b}[31msecond",
            "last week",
        );
        let all = said(&json!([odd, {"key": "said:t2", "text": "to nobody"}]));
        let drawn: Vec<_> = all
            .iter()
            .map(|one| (&*one.words, &*one.to, &*one.ago))
            .collect();
        assert_eq!(drawn, [("first [31msecond", "The Mirror Builds", "")]);
    }

    #[test]
    fn talks_said_within_a_second_are_ordered_whatever_each_instant_was_written_to() {
        // By their letters as written the whole second would sort as
        // the later, and what's no instant after both.
        let whole = spoken("t1", "MIRROR", "first", "2026-12-08T11:00:00Z");
        let parts = spoken("t2", "MIRROR", "second", "2026-12-08T11:00:00.250Z");
        let undated = spoken("t3", "MIRROR", "undated", "last week");
        let all = said(&json!([undated, whole, parts]));
        let read: Vec<_> = all.iter().map(|one| (&*one.words, &*one.ago)).collect();
        assert_eq!(
            read,
            [("second", "1 h"), ("first", "1 h"), ("undated", "")],
            "the newest is first, and one with no instant read is last"
        );
    }

    #[test]
    fn a_talk_answers_by_its_words_its_cell_or_what_became_of_it() {
        let all = said(&json!([spoken(
            "t1",
            "MIRROR",
            "Rebuild it",
            "2026-12-08T11:00:00Z"
        )]));
        let talk = &all[0];
        assert!(answers(talk, " "), "nothing typed is answered by all");
        assert!(answers(talk, "rebuild IT"), "his words, any case");
        assert!(answers(talk, "builds"), "the name of its cell");
        assert!(answers(talk, "mirror sent"), "its address and what became");
        assert!(!answers(talk, "rebuild gate"), "a word it doesn't hold");
    }
}
