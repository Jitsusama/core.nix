//! What every cell says of itself, as one answer under the cells that
//! say it: the three lines a session keeps above its prompt and what
//! it asks of Joel, each a row under its cell's. A word typed over
//! them is so looked for across every cell at once, and what holds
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
}

/// A cell and what it says, in the order its prompt keeps them.
pub type Under = (Cell, Vec<Line>);

/// A cell's line as a row; none where it says nothing.
fn line(cell: &Cell, (field, called): (&str, &str), words: &str) -> Option<Line> {
    // Each is a word from outside, drawn on one line.
    let words = one_line(words);
    let words = words.trim();
    let gap = " ".repeat(CALLED.saturating_sub(width(called)));
    (!words.is_empty()).then(|| Line {
        key: format!("{} {field}", cell.address),
        cell: cell.clone(),
        says: format!("  {called}{gap}{words}"),
    })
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

/// Each of `cells` that says something, in their order, with what it
/// says: the lines `sessions` holds for its session, as the node
/// lists them (`node::lines`), and what it asks where it's among
/// `wants`. A cell that says nothing is no row: there's nothing of
/// its to find.
pub fn among(cells: &[Cell], sessions: &[Value], wants: &Wants) -> Vec<Under> {
    let by: HashMap<&str, &Value> = sessions.iter().filter_map(keyed).collect();
    let said = |cell: &Cell| {
        let strip = by
            .get(format!("session:{}", cell.session).as_str())
            .map(|session| &session["presence"]["strip"]);
        let kept = KEPT.iter().filter_map(|kept| {
            let words = strip?[kept.0]["text"].as_str()?;
            line(cell, *kept, words)
        });
        let asked = wants
            .iter()
            .find(|want| want.address == cell.address)
            .and_then(|want| line(cell, ASKS, &want.asks));
        kept.chain(asked).collect::<Vec<Line>>()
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
/// that cell says.
pub fn answering(all: Vec<Under>, typed: &str, quest: impl Fn(&Cell) -> String) -> Vec<Under> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    let within = |(cell, lines): Under| {
        let goes_by = format!("{} {} {}", cell.name, cell.address, quest(&cell)).to_lowercase();
        let answers = |line: &Line| {
            let says = line.says.to_lowercase();
            let held = |word: &String| says.contains(word) || goes_by.contains(word);
            words.iter().all(held)
        };
        let lines: Vec<Line> = lines.into_iter().filter(answers).collect();
        (!lines.is_empty()).then_some((cell, lines))
    };
    all.into_iter().filter_map(within).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::cells::{Standing, Want};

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
        let all = among(&three(), &listed(), &wants());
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
        let asked = among(&three(), &[], &wants());
        assert_eq!(
            rows(&asked),
            [wanted[4], wanted[6]],
            "with no session listed"
        );
    }

    #[test]
    fn a_word_typed_is_found_across_the_cells_and_read_under_each_that_says_it() {
        let find = |typed: &str| {
            let all = among(&three(), &listed(), &wants());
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
