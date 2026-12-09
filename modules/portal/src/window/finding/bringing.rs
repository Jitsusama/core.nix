//! Cells brought back to the finder's list at `u`, as his editor's
//! `u` takes back one change: each `dd`, counted or over rows `V`
//! selected, is one change, so `u` brings back every cell the last
//! of them closed, and `u` again those of the one before; a count
//! before it takes back that many closes at once. What
//! brings a cell back is its session's id and folder, as the node
//! said them just before it was closed, handed to the desktop's
//! shell (shell.rs), which begins each with no window of its own:
//! the line says its row returns once it runs, which is where he
//! joins it, and that the cell is back once the node holds it
//! again. The closes are the window's, kept through every list and
//! every finder floated in it. A cell isn't
//! brought back before it has ended, nor one that ran on another
//! machine, which nothing reopens yet; and with nothing closed from
//! this window the line says that, in words no close that failed
//! would be read in.

use std::io::Write;

use terminal_kit::Failure;
use terminal_kit::layout::cut;

use super::NAMED;
use crate::cells::{self, Cell};
use crate::reach::Ended;
use crate::shell::{self, Back};
use crate::window::Window;

/// As many closes as are kept to take back, the oldest let go first.
const KEPT: usize = 20;

/// One cell closed from the finder's list.
#[derive(Debug)]
struct Shut {
    cell: Cell,
    /// What brings it back, or why nothing here does.
    back: Result<Back, String>,
    /// Whether the node has held it no more since it was closed.
    gone: bool,
}

/// What a finder holds of the cells closed from it.
#[derive(Debug, Default)]
pub(super) struct Shuts {
    /// The cells each close took, the last close last.
    closed: Vec<Vec<Shut>>,
    /// The cells being brought back with what the line said of them,
    /// until the line says something else or every one is back.
    coming: Option<(Vec<Cell>, Vec<String>)>,
    /// How many rows the last close was over, which `.` asks over
    /// again from any list too: none until Return has closed
    /// something.
    pub(super) again: Option<u32>,
}

impl Shuts {
    /// Keeps the cells one close took as the last close, and lets
    /// the oldest go once more are kept than `u` takes back. A close
    /// that took none is no close.
    fn keep(&mut self, shut: Vec<Shut>) {
        if !shut.is_empty() {
            self.closed.push(shut);
        }
        if self.closed.len() > KEPT {
            self.closed.remove(0);
        }
    }
}

/// How a note names `cells`: the one by its name, cut to fit a
/// narrow line, and several by how many.
fn named(cells: &[&Cell]) -> String {
    match cells {
        [cell] => cut(&cell.name, NAMED),
        cells => format!("{} cells", cells.len()),
    }
}

/// What the line says of cells closed that haven't all ended yet.
fn unended(cells: &[&Cell]) -> Vec<String> {
    let (not, then) = match cells {
        [_] => ("hasn't ended yet", "u brings it back once it has"),
        _ => ("haven't all ended yet", "u brings them back once they have"),
    };
    vec![format!("{} {not}", named(cells)), then.to_owned()]
}

/// What the line says as the shell is handed `coming` to bring back:
/// that each one's row returns, which is where to look for it, and
/// how many more of that close can't come back.
fn bringing(coming: &[&Cell], staying: usize) -> Vec<String> {
    let returns = match coming {
        [_] => "its row returns once it runs",
        _ => "their rows return once they run",
    };
    let mut said = vec![format!("bringing {} back", named(coming))];
    said.push(returns.to_owned());
    if staying > 0 {
        said.push(format!("{staying} can't come back"));
    }
    said
}

/// What the line says of cells that can't be brought back, and why,
/// which with several is said of the first.
fn unbrought(cells: &[&Cell], why: &str) -> Vec<String> {
    let mut said = vec![format!("can't bring {} back", named(cells))];
    if let [first, _, ..] = cells {
        said.push(cut(&first.name, NAMED));
    }
    said.push(why.to_owned());
    said
}

impl<Out: Write> Window<Out> {
    /// Keeps the cells one close took, each with what brings it
    /// back, read from its session as the node said it just before.
    /// A cell the node didn't close was never closed, and isn't kept.
    pub(in crate::window) fn shut(&mut self, asked: Vec<(Cell, Ended)>) {
        let shut = |(cell, ended): (Cell, Ended)| {
            let session = ended.ok()?;
            let back = shell::back(&cell, session.as_ref());
            let gone = false;
            Some(Shut { cell, back, gone })
        };
        let shut = asked.into_iter().filter_map(shut).collect();
        self.finding.ends.shut.keep(shut);
    }

    /// Brings back the cells the last close from here took, `u`
    /// having asked, or those of the last `closes` of them where a
    /// count came before it, and of every close kept where that is
    /// fewer: the shell is handed each that ran here, those of the
    /// last close first, on a thread of its own, and the line says
    /// its row returns. Nothing is handed over while one of them
    /// hasn't ended, and those closes stay the ones `u` takes back,
    /// each its own still.
    pub(in crate::window) fn undoes(&mut self, closes: u32) {
        let shuts = &mut self.finding.ends.shut;
        let closes = usize::try_from(closes).unwrap_or(usize::MAX);
        let kept = shuts.closed.len().saturating_sub(closes);
        let taken = shuts.closed.split_off(kept);
        let last: Vec<&Shut> = taken.iter().rev().flatten().collect();
        if last.is_empty() {
            let none = "no cell closed here to bring back";
            self.modes.note = Some(vec![none.to_owned()]);
            return;
        }
        let cells: Vec<&Cell> = last.iter().map(|shut| &shut.cell).collect();
        if last.iter().any(|shut| !shut.gone) {
            self.modes.note = Some(unended(&cells));
            shuts.closed.extend(taken);
            return;
        }
        let mut handed = Vec::new();
        let mut staying = Vec::new();
        for shut in &last {
            match &shut.back {
                Ok(back) => handed.push((shut.cell.clone(), back.clone())),
                Err(why) => staying.push(why.as_str()),
            }
        }
        if handed.is_empty() {
            let why = staying.first().unwrap_or(&"");
            self.modes.note = Some(unbrought(&cells, why));
            return;
        }
        let coming: Vec<Cell> = handed.iter().map(|(cell, _)| cell.clone()).collect();
        let said = bringing(&coming.iter().collect::<Vec<_>>(), staying.len());
        self.modes.note = Some(match self.reopening.send(handed) {
            Ok(()) => {
                shuts.coming = Some((coming, said.clone()));
                said
            }
            // A window that is closing has let its threads go.
            Err(_) => vec!["nothing brought back".to_owned()],
        });
    }

    /// Takes what became of cells he said to bring back. Those the
    /// shell took say no more: the line said they were coming, and
    /// their rows return as they run. Where it didn't, that is said
    /// in its words, over whatever the line says by then, and the
    /// cells are kept as closed still, as one close whatever count
    /// took them, so `u` asks it again. One the
    /// node holds again by then came back all the same, as a shell
    /// too slow to answer may still have opened it, and isn't said.
    pub(in crate::window) fn reopened(
        &mut self,
        shut: Vec<(Cell, Back)>,
        opened: &Result<(), Failure>,
    ) {
        let Err(failure) = opened else {
            return;
        };
        let held = &self.held;
        let away = |(cell, _): &(Cell, Back)| cells::at(held, &cell.address).is_none();
        let shut: Vec<(Cell, Back)> = shut.into_iter().filter(away).collect();
        if shut.is_empty() {
            return;
        }
        let cells: Vec<&Cell> = shut.iter().map(|(cell, _)| cell).collect();
        let why = failure.why.as_ref().unwrap_or(&failure.what);
        self.modes.note = Some(vec![
            format!("can't bring {} back", named(&cells)),
            why.clone(),
        ]);
        let again = |(cell, back): (Cell, Back)| Shut {
            cell,
            back: Ok(back),
            gone: true,
        };
        let shut = shut.into_iter().map(again).collect();
        self.finding.ends.shut.keep(shut);
    }

    /// Keeps what is held of cells closed true to the node, after
    /// anything the window hears: which of them have ended, and that
    /// one the node holds again after it had ended is closed no
    /// more, however it came back. And a line that says cells are
    /// being brought back says they are back once the node holds
    /// every one of them.
    pub(in crate::window) fn shut_kept(&mut self) {
        let held = &self.held;
        let held = |cell: &Cell| cells::at(held, &cell.address).is_some();
        let shuts = &mut self.finding.ends.shut;
        for lot in &mut shuts.closed {
            lot.retain(|shut| !(shut.gone && held(&shut.cell)));
            for shut in lot.iter_mut() {
                shut.gone |= !held(&shut.cell);
            }
        }
        shuts.closed.retain(|lot| !lot.is_empty());
        let Some((cells, said)) = shuts.coming.take() else {
            return;
        };
        if self.modes.note.as_ref() != Some(&said) {
            return;
        }
        if !cells.iter().all(held) {
            shuts.coming = Some((cells, said));
            return;
        }
        let cells: Vec<&Cell> = cells.iter().collect();
        let are = if cells.len() == 1 { "is" } else { "are" };
        self.modes.note = Some(vec![format!("{} {are} back", named(&cells))]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::Standing;

    fn cell(name: &str) -> Cell {
        Cell {
            address: name.to_uppercase(),
            name: name.to_owned(),
            session: format!("id-{name}"),
            standing: Standing::Quiet,
            quest: String::new(),
        }
    }

    /// One close that took the cell `name` names.
    fn close_of(name: &str) -> Vec<Shut> {
        vec![Shut {
            cell: cell(name),
            back: Err(String::new()),
            gone: false,
        }]
    }

    #[test]
    fn as_many_closes_are_kept_as_u_takes_back_and_the_oldest_is_let_go_first() {
        let mut shuts = Shuts::default();
        // A close that took no cell is none to take back.
        shuts.keep(Vec::new());
        assert!(shuts.closed.is_empty(), "a close of nothing was kept");
        for close in 0..KEPT {
            shuts.keep(close_of(&format!("cell {close}")));
        }
        let names = |shuts: &Shuts| -> Vec<String> {
            let name = |lot: &Vec<Shut>| lot[0].cell.name.clone();
            shuts.closed.iter().map(name).collect()
        };
        assert_eq!(names(&shuts).len(), KEPT, "a close was let go too soon");
        assert_eq!(names(&shuts)[0], "cell 0");
        // One more than are kept: the oldest goes, the last is last.
        shuts.keep(close_of("one more"));
        let kept = names(&shuts);
        assert_eq!(kept.len(), KEPT, "more closes are kept than are said to be");
        assert_eq!(kept[0], "cell 1");
        assert_eq!(kept[KEPT - 1], "one more");
    }

    #[test]
    fn one_cell_is_named_and_several_are_counted_in_what_the_line_says_of_them() {
        let (gate, rooms) = (cell("gate"), cell("rooms"));
        assert_eq!(
            unended(&[&gate]),
            ["gate hasn't ended yet", "u brings it back once it has"]
        );
        assert_eq!(
            unended(&[&gate, &rooms]),
            [
                "2 cells haven't all ended yet",
                "u brings them back once they have"
            ]
        );
        // A name longer than a narrow line's first part is cut.
        let long = cell(&"a long name ".repeat(4));
        let first = unended(&[&long]).swap_remove(0);
        assert!(
            first.chars().count() <= " hasn't ended yet".len() + NAMED,
            "the note's first part is too long for a narrow line: {first}"
        );
    }

    #[test]
    fn the_line_says_each_cell_s_row_returns_once_it_runs_and_how_many_can_t_come_back() {
        let (gate, rooms) = (cell("gate"), cell("rooms"));
        assert_eq!(
            bringing(&[&gate], 0),
            ["bringing gate back", "its row returns once it runs"]
        );
        assert_eq!(
            bringing(&[&gate, &rooms], 0),
            ["bringing 2 cells back", "their rows return once they run"]
        );
        assert_eq!(bringing(&[&gate], 2)[2], "2 can't come back");
    }

    #[test]
    fn cells_that_can_t_be_brought_back_are_said_with_why_of_the_first() {
        let (gate, rooms) = (cell("gate"), cell("rooms"));
        let why = "it ran on kestrel, where nothing reopens one yet";
        assert_eq!(unbrought(&[&gate], why), ["can't bring gate back", why]);
        assert_eq!(
            unbrought(&[&gate, &rooms], why),
            ["can't bring 2 cells back", "gate", why]
        );
    }
}
