//! Cells closed from the finder's list, as his editor deletes whole
//! lines of a buffer: `dd` takes the chosen row, or as many as the
//! count before it, and `d` the rows `V` selected. It is his
//! launcher's Close, the person's steer through the node, which only
//! he may send: so it goes only for a key of his own on those rows,
//! to the cells the node named there, and only after the line has
//! asked once, naming the cell and what stays, and Return answered
//! (modes/ending.rs). The line then says the cell is closing; its row
//! goes when the node says the cell has ended, and a node that
//! refuses, or doesn't answer, is said in its own words. A row that
//! is no cell has nothing to close, and the line says that.

use std::io::Write;

use serde_json::Value;
use terminal_kit::layout::cut;
use terminal_kit::{Exit, Failure};

use super::NAMED;
use crate::cells::{Cell, Standing};
use crate::finder::Found;
use crate::window::Window;

/// What stays of one cell that is closed, as the launcher's Close
/// says it: its worktree and the branch there, where its session
/// works in one, or its folder; and where the node hasn't said its
/// session yet, that its work stays, which is true of either.
fn stays(session: Option<&Value>) -> &'static str {
    match session.and_then(|session| session["presence"]["cwd"].as_str()) {
        Some(folder) if folder.contains("/trees/") => "its worktree and branch stay",
        Some(_) => "its folder stays",
        None => "its work stays where it is",
    }
}

/// What the line asks before `cells` are closed: which, what stays,
/// what is lost with a turn under way, and the two keys that answer.
/// `session` is the one cell's, where the node has said it.
fn asks(cells: &[Cell], session: Option<&Value>) -> Vec<String> {
    let moving = |cell: &&Cell| cell.standing == Standing::Moving;
    let turns = cells.iter().filter(moving).count();
    let mut asks = Vec::new();
    if let [cell] = cells {
        asks.push(format!("close {}?", cut(&cell.name, NAMED)));
        asks.push(stays(session).to_owned());
        match cell.standing {
            Standing::Moving => asks.push("its turn is cut short".to_owned()),
            Standing::NeedsYou => asks.push("it still needs you".to_owned()),
            _ => {}
        }
        asks.push("Return closes it".to_owned());
        asks.push("Escape keeps it".to_owned());
        return asks;
    }
    asks.push(format!("close {} cells?", cells.len()));
    asks.push("their worktrees and folders stay".to_owned());
    match turns {
        0 => {}
        1 => asks.push("1 turn is cut short".to_owned()),
        turns => asks.push(format!("{turns} turns are cut short")),
    }
    asks.push("Return closes them".to_owned());
    asks.push("Escape keeps them".to_owned());
    asks
}

/// What the line says of cells that weren't all closed: the first
/// the node didn't close and why, in its words, then how many are
/// closing, how many more it didn't close and how many it was never
/// asked to. A node that didn't answer may have closed the cell all
/// the same, so that one is said as it is: it may not have closed.
fn unclosed(asked: &[(Cell, Result<(), Failure>)], unasked: usize) -> Option<Vec<String>> {
    let mut failed = asked
        .iter()
        .filter_map(|(cell, ended)| Some((cell, ended.as_ref().err()?)));
    let (cell, failure) = failed.next()?;
    let name = cut(&cell.name, NAMED);
    let mut said = if failure.exit == Exit::Unavailable {
        vec![format!("{name} may not have closed"), failure.what.clone()]
    } else {
        let why = failure.why.as_ref().unwrap_or(&failure.what);
        vec![format!("can't close {name}"), why.clone()]
    };
    let more = failed.count();
    let closing = asked.len() - more - 1;
    if closing > 0 {
        said.push(format!("{closing} closing"));
    }
    if more > 0 {
        said.push(format!("{more} more not closed"));
    }
    if unasked > 0 {
        said.push(format!("{unasked} not asked"));
    }
    Some(said)
}

impl<Out: Write> Window<Out> {
    /// Asks on the line whether to close the cells among rows of the
    /// finder's list: those selected, or the chosen row and those
    /// after it that make `count`. Nothing is closed by it. Only a
    /// row that is a cell is one: a line a cell says, a quest and a
    /// list have nothing to close, and rows that hold no cell at all
    /// are said to.
    pub(in crate::window) fn ends(&mut self, count: u32) {
        let taken = self.rows_taken(count);
        let rows = taken.and_then(|(first, last)| self.finding.found.get(first..=last));
        let mut cells: Vec<Cell> = Vec::new();
        for row in rows.unwrap_or_default() {
            if let Found::Cell(cell) = row
                && !cells.iter().any(|held| held.address == cell.address)
            {
                cells.push(cell.clone());
            }
        }
        if cells.is_empty() {
            let several = taken.is_some_and(|(first, last)| last > first);
            let none = if several {
                "no cell among these rows to close"
            } else {
                "no cell on this row to close"
            };
            self.modes.note = Some(vec![none.to_owned()]);
            return;
        }
        let seen = self.finding.seen.as_ref();
        let session = seen
            .filter(|(id, _)| cells.len() == 1 && *id == cells[0].session)
            .map(|(_, session)| session);
        let asks = asks(&cells, session);
        let asks: Vec<&str> = asks.iter().map(String::as_str).collect();
        self.modes.asks_to_end(&asks);
        self.finding.ending = cells;
    }

    /// Closes the cells the line asked about, Return having answered:
    /// each is the node's to close, asked on a thread of its own, and
    /// the line says they are closing, since their rows stay until
    /// the node says each has ended.
    pub(in crate::window) fn closes(&mut self) {
        let cells = std::mem::take(&mut self.finding.ending);
        let said = match cells.as_slice() {
            [] => return,
            [cell] => [
                format!("closing {}", cut(&cell.name, NAMED)),
                "its row goes once it has ended".to_owned(),
            ],
            cells => [
                format!("closing {} cells", cells.len()),
                "their rows go once they have ended".to_owned(),
            ],
        };
        self.modes.note = Some(match self.closing.send(cells) {
            Ok(()) => said.to_vec(),
            // A window that is closing has let its threads go.
            Err(_) => vec!["nothing closed".to_owned()],
        });
    }

    /// Takes what became of cells he said to close. Those the node
    /// took say no more: the line said they were closing, and their
    /// rows go as they end. One it didn't close is said, over
    /// whatever the line says by then, an ask of his included: that
    /// ask is then asked no more, and closes nothing.
    pub(in crate::window) fn closed(
        &mut self,
        asked: &[(Cell, Result<(), Failure>)],
        unasked: usize,
    ) {
        if let Some(said) = unclosed(asked, unasked) {
            self.modes.note = Some(said);
        }
    }

    /// Forgets the cells the line asked about once it asks no more,
    /// asked after anything the window hears: his next key answered
    /// it or let it go, or other words took the line.
    pub(in crate::window) fn ends_kept(&mut self) {
        if !self.modes.asks_an_end() {
            self.finding.ending.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn cell(name: &str, standing: Standing) -> Cell {
        Cell {
            address: name.to_uppercase(),
            name: name.to_owned(),
            session: format!("id-{name}"),
            standing,
            quest: String::new(),
        }
    }

    #[test]
    fn the_ask_names_the_cell_what_stays_and_the_keys_that_answer() {
        let gate = [cell("gate", Standing::Quiet)];
        let in_a_tree = json!({"presence": {"cwd": "/home/joel/world/trees/gate-1/src"}});
        assert_eq!(
            asks(&gate, Some(&in_a_tree)),
            [
                "close gate?",
                "its worktree and branch stay",
                "Return closes it",
                "Escape keeps it"
            ]
        );
        let in_a_folder = json!({"presence": {"cwd": "/home/joel/notes"}});
        assert_eq!(asks(&gate, Some(&in_a_folder))[1], "its folder stays");
        // A session the node hasn't said is in one or the other.
        assert_eq!(asks(&gate, None)[1], "its work stays where it is");
        assert_eq!(
            asks(&gate, Some(&json!({})))[1],
            "its work stays where it is"
        );
        // A name longer than a narrow line's first part is cut.
        let long = [cell(&"a long name ".repeat(4), Standing::Quiet)];
        let first = asks(&long, None).swap_remove(0);
        assert!(
            first.chars().count() <= "close ?".len() + NAMED,
            "the ask's first part is too long for a narrow line: {first}"
        );
    }

    #[test]
    fn the_ask_says_what_closing_costs_a_cell_in_a_turn_or_one_that_needs_him() {
        let said = |standing| asks(&[cell("gate", standing)], None).swap_remove(2);
        assert_eq!(said(Standing::Moving), "its turn is cut short");
        assert_eq!(said(Standing::NeedsYou), "it still needs you");
        for costs_nothing in [
            Standing::Quiet,
            Standing::Dormant,
            Standing::Stuck,
            Standing::Unsaid,
        ] {
            assert_eq!(said(costs_nothing), "Return closes it");
        }
    }

    #[test]
    fn several_are_asked_about_once_by_how_many_and_how_many_turns_they_cut() {
        let quiet = cell("gate", Standing::Quiet);
        let moving = cell("mirror", Standing::Moving);
        let rooms = cell("rooms", Standing::Moving);
        assert_eq!(
            asks(&[quiet.clone(), moving.clone()], None),
            [
                "close 2 cells?",
                "their worktrees and folders stay",
                "1 turn is cut short",
                "Return closes them",
                "Escape keeps them"
            ]
        );
        let all = asks(&[quiet.clone(), moving, rooms], None);
        assert_eq!(all[0], "close 3 cells?");
        assert_eq!(all[2], "2 turns are cut short");
        let none = asks(&[quiet.clone(), quiet], None);
        assert_eq!(none[2], "Return closes them");
    }

    #[test]
    fn a_cell_the_node_didn_t_close_is_said_in_the_node_s_words_and_the_rest_counted() {
        let gate = cell("gate", Standing::Quiet);
        let refused = Failure::new(Exit::Refused, "the node refused to close GATE")
            .because("it answered: only its person closes it");
        let silent = Failure::new(Exit::Unavailable, "the node isn't answering");
        // Every one taken says nothing more than was said as it went.
        assert_eq!(unclosed(&[(gate.clone(), Ok(()))], 0), None);
        assert_eq!(
            unclosed(&[(gate.clone(), Err(refused.clone()))], 0),
            Some(vec![
                "can't close gate".to_owned(),
                "it answered: only its person closes it".to_owned()
            ])
        );
        // A refusal that gives no reason is said by what was refused.
        let bare = Failure::new(Exit::Refused, "the node refused to close GATE");
        assert_eq!(
            unclosed(&[(gate.clone(), Err(bare))], 0).map(|said| said[1].clone()),
            Some("the node refused to close GATE".to_owned())
        );
        // A node that didn't answer may have closed it all the same.
        let mirror = cell("mirror", Standing::Quiet);
        let asked = [(mirror.clone(), Ok(())), (gate.clone(), Err(silent))];
        assert_eq!(
            unclosed(&asked, 2),
            Some(vec![
                "gate may not have closed".to_owned(),
                "the node isn't answering".to_owned(),
                "1 closing".to_owned(),
                "2 not asked".to_owned()
            ])
        );
        let asked = [
            (gate.clone(), Err(refused.clone())),
            (mirror.clone(), Ok(())),
            (mirror, Err(refused)),
        ];
        assert_eq!(
            unclosed(&asked, 0).map(|said| said[2..].to_vec()),
            Some(vec!["1 closing".to_owned(), "1 more not closed".to_owned()])
        );
    }
}
