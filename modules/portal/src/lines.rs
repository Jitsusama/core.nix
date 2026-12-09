//! What every cell says of itself, as one answer under the cells that
//! say it: the three lines a session keeps above its prompt, what it
//! asks of Joel, what he said to it from outside its window, what
//! it says it did lately, its commits, pushes and changes proposed
//! and merged, and what it murmured in its quest's web, each a row
//! under its cell's. A word typed over them
//! is so looked for across every cell at once, and what holds
//! it is read under the cell that said it, as his editor lists what a
//! search of every file found under each file's name.
//!
//! The lines are the sessions' own, which the cells' records don't
//! hold: the node lists its sessions cut to them (`node::lines`), as
//! it does for the waits, and they are as it said them then.

use std::collections::HashMap;

use serde_json::Value;
use terminal_kit::layout::{one_line, width};

use crate::cells::{Cell, Wants};
use crate::talks::Talk;

/// The three lines a cell keeps above its prompt, as its presence says
/// them (the harness's `strip`), each by what a row calls it.
pub const KEPT: [(&str, &str); 3] = [
    ("landed", "landed"),
    ("now", "now"),
    ("waitingOn", "waits on"),
];

/// What a row calls what a cell asks of Joel, which its record keeps
/// and no line of its strip.
const ASKS: (&str, &str) = ("asks", "asks");

/// What a row calls each thing a session says it did, by the node's
/// word for it (mycelium's PROTOCOL.md, the `event` kind). One the
/// node comes to name otherwise is said as a thing done by the
/// node's own word, which so reads as no other row's name.
const DID: [(&str, &str); 5] = [
    ("commit", "committed"),
    ("push", "pushed"),
    ("pr", "proposed"),
    ("merge", "merged"),
    ("stage", "moved"),
];

/// What a row calls a thing Joel said to its cell from outside its
/// window, which the node keeps (`talks`) and no session says.
const SAID: &str = "you said";

/// How many of the things he said to a cell are rows while nothing is
/// typed: the last, whatever became of it. The rest, which the node
/// keeps by the hundred, are found by a word of theirs.
const HEARD: usize = 1;

/// What a row calls a thing its cell murmured in its quest's web, by
/// the node's word for it (mycelium's PROTOCOL.md, the `murmur`
/// kind), and what opens such a record's key.
const MURMURED: (&str, &str) = ("murmur:", "murmured");

/// How many of the things a cell murmured are rows while nothing is
/// typed: the last. A cell murmurs through a day, and the rest are
/// found by a word of theirs.
const ALOUD: usize = 1;

/// How many of the things a cell did are rows while nothing is typed:
/// a session says dozens, which would bury what the cells say now.
/// The rest are found by a word of theirs.
pub const LATEST: usize = 3;

/// The squares a row gives what its line is called, so each line's
/// words start at one column: a gap past the longest of the names.
const CALLED: usize = 10;

/// One thing a cell says of itself: a row under its cell's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// What tells it from every other row: its cell's address and
    /// which of the cell's lines it is.
    pub key: String,
    /// The cell that says it, which Return on the row opens.
    pub cell: Cell,
    /// The row's words: what the line is called and what it says, set
    /// in under its cell's name.
    pub says: String,
    /// Where in `says` its words start, past what it's called.
    pub start: usize,
    /// Whether it's a thing its cell did before the latest it says,
    /// or one he said to it or it murmured before the last, which is
    /// a row only for a word typed.
    pub older: bool,
}

impl Line {
    /// What the line is called and what it says, apart: a preview
    /// says the words whole beside the name, where the row had room
    /// for their start alone.
    pub fn parts(&self) -> (&str, &str) {
        let apart = self.says.split_at_checked(self.start);
        let (called, words) = apart.unwrap_or(("", self.says.trim_start()));
        (called.trim(), words)
    }
}

/// A cell and what it says, in the order its prompt keeps them.
pub type Under = (Cell, Vec<Line>);

/// A cell's line as a row; none where it says nothing.
pub fn line(cell: &Cell, (field, called): (&str, &str), words: &str) -> Option<Line> {
    // Each is a word from outside, drawn on one line.
    let words = one_line(words);
    let words = words.trim();
    // A name the node gave, however long, stands apart from the words.
    let gap = " ".repeat(CALLED.saturating_sub(width(called)).max(1));
    (!words.is_empty()).then(|| Line {
        key: format!("{} {field}", cell.address),
        cell: cell.clone(),
        says: format!("  {called}{gap}{words}"),
        // Counted as `says` is split, in bytes, which a name from
        // outside may hold more of than it is squares wide.
        start: 2 + called.len() + gap.len(),
        older: false,
    })
}

/// A thing a session says it did as a row under its cell: what it
/// was, its title and where, a repository by its name alone. None
/// for one that doesn't say what it was, or says neither a title nor
/// where.
fn did(cell: &Cell, event: &Value) -> Option<Line> {
    let said = |field: &str| event[field].as_str().unwrap_or_default();
    // The node's word is one from outside as the title is, and a
    // row's name is drawn on its one line.
    let what = one_line(said("what"));
    let what = what.trim();
    let called = DID.iter().find(|(word, _)| *word == what);
    let unnamed = format!("did {what}");
    let called = called.map_or(unnamed.as_str(), |(_, called)| *called);
    // A repository is said by its key, as `github:owner/name`.
    let place = said("where").rsplit('/').next().unwrap_or_default();
    let words = format!("{}  {place}", said("title"));
    let field = format!("did {} {what} {}", said("at"), said("title"));
    line(cell, (&one_line(&field), called), &words).filter(|_| !what.is_empty())
}

/// Whether `key` is that of a line the cell at `address` says, as
/// `line` keys it: the row it stood under is then that cell's.
pub fn under(key: &str, address: &str) -> bool {
    let field = key.strip_prefix(address);
    field.is_some_and(|field| field.starts_with(' '))
}

/// A session the node listed, by its key.
fn keyed(session: &Value) -> Option<(&str, &Value)> {
    Some((session.get("key")?.as_str()?, session))
}

/// The first `most` of some rows as they are, and the rest as older.
fn latest(lines: impl Iterator<Item = Line>, most: usize) -> impl Iterator<Item = Line> {
    lines.enumerate().map(move |(nth, line)| Line {
        older: nth >= most,
        ..line
    })
}

/// Each of `cells` that says something, in their order, with what it
/// says: the lines `listed` holds for its session, as the node
/// lists them (`node::lines`), what it asks where it's among
/// `wants`, what its session says it did, the newest first as its
/// presence has them, then what he said to it among `talks` and
/// what it murmured among `listed`, each the newest first as they
/// are: last, since they alone are many, and a cell murmurs more
/// than he says to it. A cell that says nothing and was told
/// nothing is no row: there's nothing of its to find.
pub fn among(cells: &[Cell], listed: &[Value], wants: &Wants, talks: &[Talk]) -> Vec<Under> {
    let by: HashMap<&str, &Value> = listed.iter().filter_map(keyed).collect();
    // What was murmured is told from a session by its key, and is
    // the cell's that its record says wrote it.
    let mut murmurs: HashMap<&str, Vec<(f64, &str, &str)>> = HashMap::new();
    for (key, record) in listed.iter().filter_map(keyed) {
        let said = (record["writer"].as_str(), record["text"].as_str());
        if let (true, (Some(writer), Some(text))) = (key.starts_with(MURMURED.0), said) {
            let at = record["at"].as_f64().unwrap_or_default();
            murmurs.entry(writer).or_default().push((at, key, text));
        }
    }
    // The node lists them newest first, and is held to it here by
    // when each says it was said, since a cell's first is the one row
    // of them with nothing typed; two of one second stay as listed.
    for said in murmurs.values_mut() {
        said.sort_by(|one, other| other.0.total_cmp(&one.0));
    }
    let said = |cell: &Cell| {
        let session = by.get(format!("session:{}", cell.session).as_str());
        let strip = session.map(|session| &session["presence"]["strip"]);
        let events = session.and_then(|session| session["events"].as_array());
        let done = events
            .into_iter()
            .flatten()
            .filter_map(|event| did(cell, event));
        let told = talks.iter().filter(|talk| talk.address == cell.address);
        let told = told.filter_map(|talk| {
            let field = format!("said {}", talk.key);
            line(cell, (&field, SAID), &talk.words)
        });
        let kept = KEPT.iter().filter_map(|kept| {
            let words = strip?[kept.0]["text"].as_str()?;
            line(cell, *kept, words)
        });
        let asked = wants
            .iter()
            .find(|want| want.address == cell.address)
            .and_then(|want| line(cell, ASKS, &want.asks));
        let murmured = murmurs.get(cell.address.as_str()).into_iter().flatten();
        let murmured = murmured.filter_map(|(_, key, text)| {
            let field = format!("murmured {key}");
            line(cell, (&field, MURMURED.1), text)
        });
        kept.chain(asked)
            .chain(latest(done, LATEST))
            .chain(latest(told, HEARD))
            .chain(latest(murmured, ALOUD))
            .collect::<Vec<Line>>()
    };
    cells
        .iter()
        .map(|cell| (cell.clone(), said(cell)))
        .filter(|(_, lines)| !lines.is_empty())
        .collect()
}

/// The cells with a line that answers what's typed, each with those
/// of its lines that do. A line answers where every word typed is in
/// it as its row reads, what it's called with what it says, or in
/// what its cell goes by, whatever the case: the cell's name
/// and address, and what `quest` says the quest it works on is
/// called. So a quest's name typed with a word narrows to that
/// quest's cells that say the word, and a cell's name alone lists all
/// that cell says. With nothing typed a cell lists of what it did
/// only the latest (`LATEST`), and of what he said to it and of what
/// it murmured the last.
pub fn answering(all: Vec<Under>, typed: &str, quest: impl Fn(&Cell) -> String) -> Vec<Under> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    let within = |(cell, lines): Under| {
        let goes_by = format!("{} {} {}", cell.name, cell.address, quest(&cell)).to_lowercase();
        let answers = |line: &Line| {
            let says = line.says.to_lowercase();
            let held = |word: &String| says.contains(word) || goes_by.contains(word);
            words.iter().all(held) && !(words.is_empty() && line.older)
        };
        let lines: Vec<Line> = lines.into_iter().filter(answers).collect();
        (!lines.is_empty()).then_some((cell, lines))
    };
    all.into_iter().filter_map(within).collect()
}

/// The cells of one quest that answer what's typed, in the order
/// `lane` has them: each of `named`, the ones that go by what's
/// typed, and each that says something that answers. Under a cell
/// are those of its lines in `said`, which is `answering`'s of every
/// cell, that hold a word typed themselves. So a cell's name alone
/// finds the cell and unfolds nothing it says, the list being where
/// he picks one of a quest's cells, and its name with a word finds
/// what it says that holds the word. With nothing typed no line is
/// under any: the quest's cells alone.
pub fn within(lane: &[Cell], named: &[Cell], said: Vec<Under>, typed: &str) -> Vec<Under> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    let holds = |line: &Line| {
        let says = line.says.to_lowercase();
        words.iter().any(|word| says.contains(word))
    };
    let mut said: HashMap<String, Vec<Line>> = said
        .into_iter()
        .map(|(cell, lines)| (cell.address, lines.into_iter().filter(holds).collect()))
        .collect();
    let goes_by = |cell: &Cell| named.iter().any(|held| held.address == cell.address);
    let answers = |cell: &Cell| {
        let lines = said.remove(&cell.address).unwrap_or_default();
        (!lines.is_empty() || goes_by(cell)).then(|| (cell.clone(), lines))
    };
    lane.iter().filter_map(answers).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cells::{Order, Standing, Want};

    fn cell(address: &str, name: &str, quest: &str) -> Cell {
        Cell {
            address: address.to_owned(),
            name: name.to_owned(),
            session: format!("id-{address}"),
            standing: Standing::Quiet,
            quest: quest.to_owned(),
        }
    }

    /// Three cells: two of one quest, each saying lines, and one that
    /// says none.
    fn three() -> Vec<Cell> {
        vec![
            cell("GATE01", "Gate Keeper", "Q1"),
            cell("MIRROR", "The Mirror Builds", "Q1"),
            cell("ZONES1", "Zones", "Q2"),
        ]
    }

    /// What the node lists of their sessions: one says all three
    /// lines, one a line with a control in it and an empty one, one
    /// has a session that keeps no strip, and one is of no cell here.
    fn listed() -> Vec<Value> {
        let said = |text: &str| json!({"text": text});
        vec![
            json!({"key": "session:id-GATE01", "presence": {"strip": {
                "landed": said("The hourly build is green"),
                "now": said("Reading the room's log"),
                "waitingOn": said("Joel, to say which rooms"),
            }}}),
            json!({"key": "session:id-MIRROR", "presence": {"strip": {
                "landed": said("  "),
                "now": said("Mirroring\nthe rooms"),
            }}}),
            json!({"key": "session:id-ZONES1"}),
            json!({"key": "session:id-GONE00", "presence": {"strip": {"now": said("Gone")}}}),
        ]
    }

    fn wants() -> Wants {
        vec![Want {
            address: "MIRROR".to_owned(),
            session: "id-MIRROR".to_owned(),
            asks: "Which rooms first?".to_owned(),
        }]
    }

    /// The rows as the list draws them: a cell's name, then its lines.
    fn rows(under: &[Under]) -> Vec<String> {
        let mut rows = Vec::new();
        for (cell, lines) in under {
            rows.push(cell.name.clone());
            rows.extend(lines.iter().map(|line| line.says.clone()));
        }
        rows
    }

    fn quest(cell: &Cell) -> String {
        match cell.quest.as_str() {
            "Q1" => "Every Gate Has One".to_owned(),
            _ => String::new(),
        }
    }

    #[test]
    fn each_cell_that_says_something_is_listed_with_its_lines_under_it() {
        let all = among(&three(), &listed(), &wants(), &[]);
        let wanted = [
            "Gate Keeper",
            "  landed    The hourly build is green",
            "  now       Reading the room's log",
            "  waits on  Joel, to say which rooms",
            "The Mirror Builds",
            "  now       Mirroring the rooms",
            "  asks      Which rooms first?",
        ];
        assert_eq!(rows(&all), wanted, "a cell that says nothing was listed");
        // Each row is known from every other, and by its cell.
        let keys: Vec<&str> = all[1].1.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(keys, ["MIRROR now", "MIRROR asks"], "the mirror's rows");
        assert_eq!(all[1].1[0].cell, three()[1], "the cell a row opens");
        assert!(under(keys[0], "MIRROR"), "a line isn't under its cell");
        let apart = [under("MIRROR", "MIRROR"), under("MIRROR2 now", "MIRROR")];
        assert_eq!(apart, [false; 2], "a cell, or another's line, is under it");
        // With no session listed, only what a cell asks is said.
        let asked = among(&three(), &[], &wants(), &[]);
        assert_eq!(
            rows(&asked),
            [wanted[4], wanted[6]],
            "with no session listed"
        );
    }

    /// A session that says a line and eight things it did, the newest
    /// first: one among the latest doesn't say what it was, one says
    /// no title, one neither a title nor where, and one is by a word
    /// the rows have no name for, broken over two lines.
    fn did_lately() -> Vec<Value> {
        let did = |what: &str, title: &str, minute: u8| {
            json!({"at": format!("2026-12-08T20:0{minute}:00Z"), "what": what,
                "where": "github:rooms/core.nix", "title": title})
        };
        vec![json!({"key": "session:id-GATE01",
        "presence": {"strip": {"now": {"text": "Reading the room's log"}}},
        "events": [
            did("merge", "Let the Gate Open Once", 9),
            {"at": "2026-12-08T20:08:30Z", "title": "No word of what it was"},
            did("pr", "Let the Gate Open Once", 8),
            {"at": "2026-12-08T20:07:30Z", "what": "push"},
            did("push", "jitsusama/gate-opens-once", 7),
            did("commit", "fix(gate): open\nonce", 6),
            {"at": "2026-12-08T20:05:00Z", "what": "stage", "where": "QEST-1"},
            did("weighing\nin", "The gate's hinges", 4),
        ]})]
    }

    #[test]
    fn what_a_cell_did_is_listed_under_what_it_says_the_latest_alone_until_a_word_is_typed() {
        let find = |typed: &str| {
            let all = among(&three(), &did_lately(), &Wants::new(), &[]);
            rows(&answering(all, typed, quest))
        };
        let all = [
            "Gate Keeper",
            "  now       Reading the room's log",
            "  merged    Let the Gate Open Once  core.nix",
            "  proposed  Let the Gate Open Once  core.nix",
            "  pushed    jitsusama/gate-opens-once  core.nix",
            "  committed fix(gate): open once  core.nix",
            "  moved     QEST-1",
            "  did weighing in The gate's hinges  core.nix",
        ];
        // The latest three are of those that are rows: one left out
        // takes no row's place.
        assert_eq!(find(""), all[..5], "nothing typed");
        assert_eq!(find("gate01"), all, "the cell by its address");
        assert_eq!(find("hinges"), [all[0], all[7]], "a word of an older one");
        assert_eq!(
            find("merged"),
            [all[0], all[2]],
            "what a thing done is called"
        );
        // Each row is known from every other, and by its cell.
        let under_gate = &among(&three(), &did_lately(), &Wants::new(), &[])[0].1;
        let keys: Vec<&str> = under_gate.iter().map(|line| line.key.as_str()).collect();
        assert_eq!(
            keys[1..3],
            [
                "GATE01 did 2026-12-08T20:09:00Z merge Let the Gate Open Once",
                "GATE01 did 2026-12-08T20:08:00Z pr Let the Gate Open Once",
            ],
            "the rows of one title"
        );
        assert!(
            under(keys[1], "GATE01"),
            "a thing done isn't under its cell"
        );
    }

    /// What he said through the node, the newest first: two things to
    /// the gate's cell, one to the cell that says no line and one to
    /// a cell that isn't here.
    fn told() -> Vec<Talk> {
        let said = |nth: u8, to: &str, text: &str| {
            let at = format!("2026-12-08T11:5{nth}:00Z");
            let record = json!({"address": to, "text": text, "at": at});
            (format!("said:t{nth}"), record)
        };
        let records = [
            said(1, "GATE01", "Read the room's log first"),
            said(4, "GATE01", "Open the gate\nonce more"),
            said(3, "ZONES1", "Cut the zones"),
            said(2, "GONE00", "Come back"),
        ];
        let records = records.iter().map(|(key, record)| (key.as_str(), record));
        // Noon on the eighth of December 2026, in seconds since 1970.
        crate::talks::among(records, 1_796_731_200, |_| None)
    }

    #[test]
    fn what_he_said_to_a_cell_is_listed_under_it_the_last_alone_until_a_word_is_typed() {
        let find = |typed: &str| {
            let all = among(&three(), &listed(), &wants(), &told());
            rows(&answering(all, typed, quest))
        };
        let gate = [
            "Gate Keeper",
            "  landed    The hourly build is green",
            "  now       Reading the room's log",
            "  waits on  Joel, to say which rooms",
            "  you said  Open the gate once more",
            "  you said  Read the room's log first",
        ];
        // A cell that says nothing is a row for what it was told.
        let zones = ["Zones", "  you said  Cut the zones"];
        let untyped = find("");
        assert_eq!(untyped[..5], gate[..5], "the last he said to it alone");
        assert_eq!(untyped[8..], zones, "a cell told something that says none");
        assert_eq!(untyped.len(), 10, "one said to no cell here is a row");
        assert_eq!(find("gate01"), gate, "the cell by its address");
        assert_eq!(
            find("log"),
            [gate[0], gate[2], gate[5]],
            "a word it says and was told before"
        );
        assert_eq!(find("you said zones"), zones, "by what the row is called");
        // Each is known by its talk, under its cell.
        let all = among(&three(), &[], &Wants::new(), &told());
        let said = &all[0].1;
        let keys: Vec<&str> = said.iter().map(|line| line.key.as_str()).collect();
        let wanted = ["GATE01 said said:t4", "GATE01 said said:t1"];
        assert_eq!(keys, wanted, "the gate's rows");
        assert!(
            under(keys[0], "GATE01"),
            "a thing said isn't under its cell"
        );
        // What he said stands under what the cell asks and did.
        let asks = vec![Want {
            address: "GATE01".to_owned(),
            session: "id-GATE01".to_owned(),
            asks: "Which gate?".to_owned(),
        }];
        let both = rows(&among(&three(), &did_lately(), &asks, &told()));
        let over = [
            "  asks      Which gate?",
            "  merged    Let the Gate Open Once  core.nix",
        ];
        assert_eq!(both[2..4], over, "what it asks, then did");
        let last = "  did weighing in The gate's hinges  core.nix";
        assert_eq!(both[8..11], [last, gate[4], gate[5]], "then what he said");
    }

    #[test]
    fn a_word_is_looked_for_across_one_quest_s_cells_with_what_each_says_under_it() {
        let cells = three();
        let lane = &cells[..2];
        // The cells that go by what's typed are the finder's own.
        let find = |typed: &str| {
            let all = among(&cells, &listed(), &wants(), &told());
            let said = answering(all, typed, |_| String::new());
            let named = crate::finder::matching(lane, typed, &Order::default());
            rows(&within(lane, &named, said, typed))
        };
        // Nothing typed, every cell of the quest goes by it, and no
        // line is under any.
        let bare = ["Gate Keeper", "The Mirror Builds"];
        assert_eq!(find(""), bare, "its cells alone");
        assert_eq!(find("  "), bare, "blanks are nothing typed");
        // A word one says keeps that cell with the line, though no
        // cell goes by it; another quest's cell that says it is none.
        let says = ["Gate Keeper", "  now       Reading the room's log"];
        assert_eq!(find("reading"), says, "by what a cell says");
        assert_eq!(find("zones"), [""; 0], "said to another quest's cell");
        // What a cell goes by finds the cell and unfolds nothing it
        // says; with a word beside it, the lines that hold the word.
        assert_eq!(find("keeper"), bare[..1], "by its name alone");
        assert_eq!(find("builds"), bare[1..], "the next by its name");
        let hourly = ["Gate Keeper", "  landed    The hourly build is green"];
        assert_eq!(find("keeper hourly"), hourly, "its name with a word");
        // A word one says and another goes by finds both, in the
        // quest's order.
        let both = [hourly[0], hourly[1], bare[1]];
        assert_eq!(find("build"), both, "one by a line, one by name");
    }

    /// What the node lists of what the cells murmured, each said at
    /// the second its key ends in: two by one cell, the earlier
    /// listed first as the node doesn't, one by a cell that says
    /// nothing, one by a cell not here, one that names no writer and
    /// one that says it has a writer and is no murmur by its key.
    fn murmured() -> Vec<Value> {
        let murmur = |by: &str, at: u32, text: &str| {
            let key = format!("murmur:{by}:{at}");
            json!({"key": key, "kind": "murmur", "writer": by, "text": text, "at": at})
        };
        vec![
            murmur("GATE01", 10, "Opening the gate"),
            murmur("ZONES1", 30, "Zones are cut"),
            murmur("GONE00", 20, "Nobody hears this"),
            murmur("GATE01", 40, "The hinge holds\nfor now"),
            json!({"key": "murmur:GATE01:5", "text": "No writer said"}),
            json!({"key": "said:GATE01:1", "writer": "GATE01", "text": "Not murmured"}),
        ]
    }

    #[test]
    fn what_a_cell_murmured_is_listed_last_under_it_the_latest_alone_until_a_word_is_typed() {
        let find = |typed: &str| {
            let listed = [listed(), murmured()].concat();
            let all = among(&three(), &listed, &Wants::new(), &told());
            rows(&answering(all, typed, quest))
        };
        let untyped = find("");
        let gate = [
            "  you said  Open the gate once more",
            "  murmured  The hinge holds for now",
        ];
        assert_eq!(untyped[4..6], gate, "its last, after what he said");
        // A cell that says nothing is a row for what it murmured.
        let zones = [
            "Zones",
            "  you said  Cut the zones",
            "  murmured  Zones are cut",
        ];
        assert_eq!(untyped[untyped.len() - 3..], zones, "a cell that says none");
        assert_eq!(untyped.len(), 11, "no row for another's, or no cell's");
        let older = ["Gate Keeper", "  murmured  Opening the gate"];
        assert_eq!(find("opening"), older, "one before its last, by a word");
        let named = [zones[0], zones[2]];
        assert_eq!(find("murmured zones"), named, "by what the row is called");
        // Each is known by the node's key for it, under its cell.
        let all = among(&three(), &murmured(), &Wants::new(), &[]);
        let keys: Vec<&str> = all[0].1.iter().map(|line| line.key.as_str()).collect();
        let wanted = [
            "GATE01 murmured murmur:GATE01:40",
            "GATE01 murmured murmur:GATE01:10",
        ];
        assert_eq!(keys, wanted, "the gate's rows");
        assert!(under(keys[0], "GATE01"), "a murmur isn't under its cell");
    }

    #[test]
    fn a_line_s_name_and_its_words_come_apart_for_a_preview_to_say_them_whole() {
        let all = among(&three(), &did_lately(), &Wants::new(), &told());
        let parts: Vec<(&str, &str)> = all[0].1.iter().map(Line::parts).collect();
        let now = ("now", "Reading the room's log");
        assert_eq!(parts[0], now, "a line its prompt keeps");
        // A name longer than the rest stands a square from its words,
        // and comes apart from them where they start all the same.
        let long = ("did weighing in", "The gate's hinges  core.nix");
        assert!(parts.contains(&long), "a long name: {parts:?}");
        let said = ("you said", "Read the room's log first");
        assert_eq!(parts.last(), Some(&said), "what he said to it");
        // A name's letters may each be more than a byte.
        let wide = [json!({"key": "session:id-GATE01", "events": [
            {"what": "pes\u{e9}e", "title": "Les gonds", "where": "github:rooms/core.nix"},
        ]})];
        let odd = among(&three(), &wide, &Wants::new(), &[]);
        let apart: Vec<(&str, &str)> = odd[0].1.iter().map(Line::parts).collect();
        let weighed = ("did pes\u{e9}e", "Les gonds  core.nix");
        assert_eq!(apart, [weighed], "a name wider in bytes than squares");
        // One that doesn't say where its words start is all words.
        let lost = Line {
            start: 99,
            ..all[0].1[0].clone()
        };
        let whole = ("", "now       Reading the room's log");
        assert_eq!(lost.parts(), whole, "no start said");
    }

    #[test]
    fn a_word_typed_is_found_across_the_cells_and_read_under_each_that_says_it() {
        let find = |typed: &str| {
            let all = among(&three(), &listed(), &wants(), &[]);
            rows(&answering(all, typed, quest))
        };
        // A word two cells say keeps each cell with its line alone.
        let both = [
            "Gate Keeper",
            "  now       Reading the room's log",
            "  waits on  Joel, to say which rooms",
            "The Mirror Builds",
            "  now       Mirroring the rooms",
            "  asks      Which rooms first?",
        ];
        assert_eq!(find("ROOM"), both, "whatever the case");
        assert_eq!(find("joel"), [both[0], both[2]], "whatever the line's case");
        assert_eq!(
            find("rooms first"),
            [both[3], both[5]],
            "every word in one line"
        );
        // A cell's name lists all it says, and with a word, the
        // lines of its that hold the word; a line's own name too.
        assert_eq!(find("mirror").len(), 3, "a cell by its name");
        assert_eq!(
            find("gate01 green").len(),
            2,
            "a cell by its address, and a word"
        );
        assert_eq!(
            find("waits on"),
            [both[0], both[2]],
            "a line by what it's called"
        );
        // A quest's name narrows to its cells.
        assert_eq!(
            find("every gate log"),
            both[..2],
            "a quest's name and a word"
        );
        assert_eq!(find("every gate").len(), 7, "a quest's name alone");
        assert_eq!(find("nowhere"), [""; 0], "a word no cell says");
        assert_eq!(find("").len(), 7, "nothing typed");
    }
}
