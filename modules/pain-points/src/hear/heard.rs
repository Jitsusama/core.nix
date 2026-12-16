//! What the listener has heard, kept as a line a pain in heard.jsonl, and
//! how each stands against what the misses ledger already carries, in
//! the lines this listener didn't write. A pain such a line already
//! holds is carried, and goes to no one again; one alike to others
//! heard this fortnight counts each of them as a hit, so what he hits most
//! ranks first.

use crate::words::{alike, same};
use serde::{Deserialize, Serialize};

/// How alike a pain must be to a ledger line to be the one it carries:
/// strict, as two pains about one tool ("too tight on the
/// right", "slow to open") share half their words yet aren't one ask.
const CARRIED_ALIKE: f64 = 0.75;

/// A ledger's words shorter than this are too short to find inside his.
const QUOTED_LEAST: usize = 16;

/// How long a pain is kept, and hits are counted over; one sent and not
/// yet closed is kept past it, as only its fix running, or its owner's
/// word that it was none, closes it.
pub const KEPT_MS: i64 = 14 * 86_400_000;

/// A landing its question's thread led to, or one naming its entry: the
/// commit it merged at, the first of what its note said, which names the
/// change, and whether it named the entry outright.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landing {
    pub commit: String,
    pub said: String,
    #[serde(default)]
    pub by_entry: bool,
}

/// One pain heard. One made with nothing said of it was sent to no one,
/// taken up by none and closed by nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    /// The session's id and the log entry's, which name it once.
    pub key: String,
    pub session: String,
    pub entry: String,
    pub at: i64,
    /// Whether he said it to the void.
    #[serde(default)]
    pub void: bool,
    pub words: String,
    pub kinds: Vec<String>,
    #[serde(default)]
    pub looking_at: Option<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub failed: Vec<String>,
    /// How many pains heard this fortnight, this one with them, say the
    /// same.
    pub hits: usize,
    /// Whether a ledger line already carries it.
    pub carried: bool,
    /// When a run first found it said in a cell kept apart, kept so a run
    /// whose node names other cells but not its session, or that carried
    /// it on into another cell, still keeps it from the keeper, while the
    /// routes keep `apart_in` apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apart_at: Option<i64>,
    /// The address of the cell it was found kept apart in, so it is kept
    /// apart only while that cell is, not while any other is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apart_in: Option<String>,
    /// When it was first heard, by a run whose routes couldn't say which
    /// cells they keep apart; none once a run that sends has named its
    /// session's cell. Until one does it may be a cell's kept apart, so
    /// no ledger carries it and the keeper hears nothing of it; unsent,
    /// it leaves with its age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unjudged_at: Option<i64>,
    /// When a run first gave it up, said in a cell kept apart, so the
    /// hour says so for an hour from then and no longer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given_up_at: Option<i64>,
    /// The cell it was sent to, and when.
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub routed_at: Option<i64>,
    /// How many sends of it the node never took.
    #[serde(default)]
    pub tries: u32,
    /// When its last send the node never took was tried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tried_at: Option<i64>,
    /// The holders a send of it failed at, so a retry goes to another
    /// while one fits, however the holders' counts have moved since.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sends_failed_at: Vec<String>,
    /// The holder its last send ran past its limit at, which may have it
    /// all the same, so a retry goes back there while it fits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_late_at: Option<String>,
    /// The peer that took it up, by answering or passing on its question,
    /// or the session's own cell, by answering him where he said it.
    #[serde(default)]
    pub taken_by: Option<String>,
    /// When the session's own cell answered him where he said it, when
    /// that is how it was taken rather than by a peer on its question's
    /// thread, so a take that proves wrong can be told apart, and a peer's
    /// reply named in its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_at: Option<i64>,
    /// The commit that closed it: a landing in its question's thread that
    /// a switch carried.
    #[serde(default)]
    pub closed_by: Option<String>,
    /// When a run first saw it closed, so one closed today counts with the
    /// day's however old, and stays kept a day for the ledger's check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_at: Option<i64>,
    /// The short ids of its question's thread so far: each question sent
    /// of it, and each reply to one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thread: Vec<String>,
    /// Whether a question of it held other pains too, which no one landing
    /// closes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
    /// Each landing its thread led to, kept until a switch carries one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub landed: Vec<Landing>,
    /// Why its owner said it was no pain, through `pain-points test
    /// --none` on its line of the misses ledger, which closes it as a
    /// landing the machine runs would.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub none: Option<String>,
    /// How its owner said it was mended with nothing to test, through
    /// `pain-points test --fixed` on its line of the misses ledger, which
    /// closes it as its word it was none would.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<String>,
    /// The cell told that its closing didn't hold, where this pain says
    /// again one that went there and was told mended (closer.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closer_told: Option<String>,
    /// How many sends of that word the node never took.
    #[serde(default)]
    pub closer_tries: u32,
}

impl Heard {
    /// Whether it is closed: by a landing the machine runs, or by its
    /// owner's word that it was no pain or was mended with nothing to test.
    #[must_use]
    pub const fn closed(&self) -> bool {
        self.closed_by.is_some() || self.none.is_some() || self.fixed.is_some()
    }

    /// Whether no run that sends has named its session's cell since it
    /// was first heard under routes that couldn't say whom they keep apart.
    #[must_use]
    pub const fn unjudged(&self) -> bool {
        self.unjudged_at.is_some()
    }

    /// Whether it is a miss of ours for his ledger: sent to a cell, said
    /// where he wasn't in the void, carried by no ledger, and no stall.
    #[must_use]
    pub fn is_miss(&self) -> bool {
        self.to.is_some() && !self.carried && !self.void && !super::stalled::is(self)
    }

    /// What closed it, as its landing's note said it.
    #[must_use]
    pub fn fixed_by(&self) -> Option<&Landing> {
        let commit = self.closed_by.as_ref()?;
        self.landed.iter().find(|l| &l.commit == commit)
    }
}

/// A ledger line as the listener reads it: the words it carries, and the
/// cell it names as their owner, empty when it names none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub words: String,
    pub owner: String,
}

/// Each ask of a ledger, by its latest line, as the list writes an ask
/// whole again to move, land or close it, keyed by when and what was
/// asked, in the order it first wrote each. An ask carries its pain
/// whether or not it has landed: either way the keeper has it. One the
/// keeper closed without landing has let its words go, so it carries
/// nothing: KAN5HP's status ask of 19 November, closed, read as carrying
/// five sweeps of "where are we at?" said in other cells, and they were
/// owed to KAN5HP (A210E4CA's ruling, 29 November). Closed reads as
/// cadence reads it: a `closed` time written, with nothing `landed`. A
/// twin the keeper folded into an ask in the list, its id marked `~`, is
/// skipped as cadence skips it, or a closed copy written after an open
/// ask would stand in its place (#7558's round, F1, F2). A line this
/// listener wrote of a pain it sent carries nothing, or its own pains
/// would read as carried and leave the count. An ask is its moment, read
/// to the second, and its words, as cadence's `tracking::asked` keys it,
/// so one moment written two ways is one ask here too (#7558's whole
/// round, F30).
pub fn ledger(text: &str) -> Vec<Line> {
    let asked = |line: &serde_json::Value| {
        let at = line["at"]
            .as_str()
            .and_then(|at| at.parse::<jiff::Timestamp>().ok())
            .map_or_else(|| line["at"].to_string(), |at| at.as_second().to_string());
        (at, line["words"].to_string())
    };
    let twin = |line: &serde_json::Value| line["id"].as_str().is_some_and(|id| id.contains('~'));
    let lines: Vec<serde_json::Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line.get(super::missed::PAIN).is_none())
        .collect();
    let copied: std::collections::HashSet<(String, String)> =
        lines.iter().filter(|line| !twin(line)).map(asked).collect();
    let mut latest: Vec<serde_json::Value> = Vec::new();
    let mut by_ask: std::collections::HashMap<(String, String), usize> =
        std::collections::HashMap::new();
    for line in lines
        .into_iter()
        .filter(|line| !twin(line) || !copied.contains(&asked(line)))
    {
        if let Some(&at) = by_ask.get(&asked(&line)) {
            latest[at] = line;
        } else {
            by_ask.insert(asked(&line), latest.len());
            latest.push(line);
        }
    }
    latest
        .into_iter()
        .filter(|line| {
            let closed = line["closed"].as_str().is_some_and(|at| !at.is_empty());
            !closed || !line["landed"].is_null()
        })
        .filter_map(|line| {
            let owner = line.get("owner").and_then(serde_json::Value::as_str);
            Some(Line {
                words: line.get("words")?.as_str()?.to_string(),
                owner: owner.unwrap_or_default().to_string(),
            })
        })
        .collect()
}

/// Whether a ledger line carries these words.
pub fn carried(words: &str, ledgers: &[Line]) -> bool {
    carrier(words, ledgers).is_some()
}

/// The first ledger line whose words are these words: alike, or quoted
/// inside them, a part at a time where the ledger cut him with "...".
pub fn carrier<'a>(words: &str, ledgers: &'a [Line]) -> Option<&'a Line> {
    let low = words.to_lowercase();
    ledgers.iter().find(|line| {
        alike(&line.words, words) > CARRIED_ALIKE
            || line
                .words
                .to_lowercase()
                .split("...")
                .map(str::trim)
                .filter(|part| part.len() >= QUOTED_LEAST)
                .any(|part| low.contains(part))
    })
}

/// Why each pain the misses ledger `text` holds was said to be none, by
/// its key: a line pain-points wrote of it whose owner gave why, with the
/// time they said it, as cadence reads a miss said none. A line giving
/// why with no time stays open there, so it does here.
pub fn said_none(text: &str) -> Vec<(String, String)> {
    said_with(text, "none", "none_at_ms", false)
}

/// How each pain the misses ledger `text` holds was said mended with
/// nothing to test, by its key, read as `said_none` reads why one was
/// none, as cadence reads a miss said fixed: on a line naming no check,
/// since one naming a check is judged by it, run or still to run.
pub fn said_fixed(text: &str) -> Vec<(String, String)> {
    said_with(text, "fixed", "fixed_at_ms", true)
}

/// What each line of `text` says in `field`, by its pain's key, where the
/// line has the time it was said in `at`, and, when `unchecked`, names no
/// check.
fn said_with(text: &str, field: &str, at: &str, unchecked: bool) -> Vec<(String, String)> {
    let checked = |line: &serde_json::Value| line.get("check").is_some_and(|c| !c.is_null());
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line.get(at).is_some_and(serde_json::Value::is_i64))
        .filter(|line| !(unchecked && checked(line)))
        .filter_map(|line| {
            let key = line.get(super::missed::PAIN)?.as_str()?;
            let said = line.get(field)?.as_str()?.trim();
            (!said.is_empty()).then(|| (key.to_owned(), said.to_owned()))
        })
        .collect()
}

/// How many of `kept` say the same as `words`, counting this one.
pub fn hits(words: &str, kept: &[Heard]) -> usize {
    1 + kept
        .iter()
        .filter(|heard| same(&heard.words, words))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn heard(key: &str, words: &str) -> Heard {
        Heard {
            key: key.into(),
            session: "s".into(),
            entry: key.into(),
            at: 0,
            void: false,
            words: words.into(),
            kinds: vec!["corrected".into()],
            hits: 1,
            ..Heard::default()
        }
    }

    #[test]
    fn a_none_is_read_only_with_its_why_and_the_time_it_was_said() {
        let text = [
            r#"{"pain": "no-time", "none": "he was describing"}"#,
            r#"{"pain": "blank", "none": "   ", "none_at_ms": 5}"#,
            r#"{"pain": "time-as-text", "none": "why", "none_at_ms": "5"}"#,
            r#"{"pain": "time-as-float", "none": "why", "none_at_ms": 5.5}"#,
            r#"{"none": "no pain named", "none_at_ms": 5}"#,
            "not a line of JSON",
            r#"{"pain": "said", "none": "  he was describing ", "none_at_ms": 5}"#,
        ]
        .join("\n");
        assert_eq!(
            said_none(&text),
            [("said".to_owned(), "he was describing".to_owned())],
            "a none with no time, a blank or mistyped one, or one naming no pain was read, \
             or the one said wasn't, trimmed"
        );
    }

    #[test]
    fn a_fix_is_read_only_with_its_how_and_the_time_it_was_said() {
        let text = [
            r#"{"pain": "no-time", "fixed": "asks go through a look"}"#,
            r#"{"pain": "blank", "fixed": "  ", "fixed_at_ms": 5}"#,
            r#"{"pain": "none", "none": "he was describing", "none_at_ms": 5}"#,
            r#"{"pain": "said", "fixed": " asks go through a look ", "fixed_at_ms": 5}"#,
            r#"{"pain": "owes", "fixed": "x", "fixed_at_ms": 5, "check": "core #1"}"#,
            r#"{"pain": "ran", "fixed": "x", "fixed_at_ms": 5, "check": "c", "closed_by": "a"}"#,
        ]
        .join("\n");
        assert_eq!(
            said_fixed(&text),
            [("said".to_owned(), "asks go through a look".to_owned())],
            "a fix with no time, a blank one, a none, or one beside a check was read as fixed, \
             or the one said wasn't, trimmed"
        );
    }

    #[test]
    fn a_ledger_gives_each_lines_words_and_owner() {
        let text = concat!(
            r#"{"at":"x","words":"the bar is too tight","owner":"Y","landed":"2026"}"#,
            "\n",
            r#"{"at":"x","words":"no window opened","what":"w","owner":"Z","check":"c"}"#,
            "\n",
            r#"{"at":"x","words":"still open ask","owner":"Z"}"#,
            "\n",
            r#"{"at":"x","words":"one this listener sent","owner":"Z","pain":"s/e1"}"#,
            "\nnot json\n"
        );
        assert_eq!(
            ledger(text),
            [
                ("the bar is too tight", "Y"),
                ("no window opened", "Z"),
                ("still open ask", "Z")
            ]
            .map(|(words, owner)| Line {
                words: words.into(),
                owner: owner.into()
            }),
            "a line's words or owner went astray, or a line it sent was read"
        );
        let ownerless = ledger(r#"{"at":"x","words":"no one named"}"#);
        assert_eq!(ownerless[0].owner, "", "a line naming no owner gave one");
    }

    /// KAN5HP's status ask of 19 November, written open and then closed,
    /// carried five sweeps of its words said in other cells.
    #[test]
    fn an_ask_closed_without_landing_carries_nothing_by_its_latest_line() {
        let text = [
            r#"{"at":"a","words":"where are we at?","owner":"KAN5HP"}"#,
            r#"{"at":"b","words":"the bar is too tight","owner":"Y","closed":"c","landed":"l"}"#,
            r#"{"at":"c","words":"reopened","owner":"Z","closed":"c"}"#,
            r#"{"at":"a","words":"where are we at?","owner":"KAN5HP","closed":"c"}"#,
            r#"{"at":"c","words":"reopened","owner":"Z","closed":null}"#,
        ]
        .join("\n");
        let lines = ledger(&text);
        assert_eq!(
            lines.iter().map(|l| l.words.as_str()).collect::<Vec<_>>(),
            ["the bar is too tight", "reopened"],
            "an ask closed without landing still carried, or a landed or reopened one didn't"
        );
        assert!(
            !carried("where are we at?", &lines),
            "a status sweep read as carried by an ask the keeper closed"
        );
    }

    /// Cadence reads the list so: a twin folded into an ask is skipped, an
    /// ask is closed only by a time written, and an ask is its moment and
    /// words together (#7558's round, F1, F2, F9).
    #[test]
    fn an_ask_is_read_as_cadence_reads_it_twins_skipped_and_closed_by_a_time() {
        let text = [
            r#"{"id":"a1","at":"a","words":"open still","owner":"X"}"#,
            r#"{"id":"a1~1","at":"a","words":"open still","owner":"X","closed":"c"}"#,
            // Open, so a reader dropping every twin drops it (#7558's
            // whole round, F31).
            r#"{"id":"b1~1","at":"b","words":"a twin alone","owner":"X"}"#,
            r#"{"at":"d","words":"closed by nothing","owner":"X","closed":""}"#,
            r#"{"at":"e","words":"one moment","owner":"X"}"#,
            r#"{"at":"e","words":"two words","owner":"X","closed":"c"}"#,
            r#"{"at":"f","words":"one moment","owner":"X","closed":"c"}"#,
            // One moment written two ways is one ask, closed by its later
            // line (#7558's whole round, F30).
            r#"{"at":"2026-11-13T17:00:00Z","words":"moved","owner":"X"}"#,
            r#"{"at":"2026-11-13T12:00:00-05:00","words":"moved","owner":"X","closed":"c"}"#,
        ]
        .join("\n");
        assert_eq!(
            ledger(&text)
                .iter()
                .map(|l| l.words.as_str())
                .collect::<Vec<_>>(),
            [
                "open still",
                "a twin alone",
                "closed by nothing",
                "one moment"
            ],
            "a twin stood in for its open ask, a twin with no ask in the list was dropped, an \
             empty close closed an ask, two asks sharing a moment or words were read as one, \
             or one moment written two ways was two asks"
        );
    }

    fn said(words: &str) -> Line {
        Line {
            words: words.into(),
            owner: "ABC123".into(),
        }
    }

    #[test]
    fn a_pain_the_ledgers_quote_is_carried() {
        let ledgers = [
            said("i had sent a number of things to the void ... now going in shows me nothing"),
            said("the launcher is slow to open"),
        ];
        assert!(
            carried(
                "so i had sent a number of things to the void earlier, and now going in shows \
             me nothing at all",
                &ledgers
            ),
            "the whole of a ledger's words"
        );
        assert!(
            carried("I had sent a number of things to the void", &ledgers),
            "a part"
        );
        assert!(
            !carried("the bar is the wrong colour", &ledgers),
            "another pain"
        );
        assert_eq!(
            carrier("the launcher is slow to open", &ledgers),
            ledgers.get(1),
            "the line carrying a pain wasn't the one found"
        );
        let short = [said("no")];
        assert!(!carried("no, the other one", &short), "too short to find");
        let tight = [said("the launcher is too tight on the right")];
        assert!(
            !carried("the launcher is slow to open", &tight),
            "another pain about the same tool"
        );
    }

    #[test]
    fn what_he_hits_again_counts_each_time() {
        let kept = vec![
            heard("a", "the launcher is slow to open"),
            heard("b", "launcher slow to open again"),
            heard("c", "make the bar green"),
        ];
        assert_eq!(hits("the launcher is so slow to open", &kept), 3);
        assert_eq!(hits("nothing like the others at all", &kept), 1);
    }
}
