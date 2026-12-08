//! The folds of a cell's screen he has closed, and the rows a window
//! shows of it with those closed.
//!
//! A fold is a part of the screen on grounds of its own: a run of the
//! boxes a session draws what it was told and what its tools did in
//! (`outline`). Closed, it's the one row Vim shows a closed fold as,
//! and the rows under it are drawn up to it, so what a session
//! answered is read without what it ran between.
//!
//! Vim's `zc`, `zo` and `za` close, open and turn about the fold the
//! cursor is in, and `zM` and `zR` close and open every fold. Those
//! two hold for the folds a session has yet to draw, as Vim's fold
//! level does for folds made after it's set, until one is opened or
//! closed by itself.
//!
//! A run of more than one box holds each as a fold within it, as
//! Vim nests folds, and the keys for one fold do what Vim's do to
//! nested folds: `zc` closes the box the cursor is in and then,
//! from its closed row, the run; `zo` opens the run and leaves each
//! box in it as it was, so after `zM` those are closed still, each
//! on a row of its own; and a closed run is one row whatever its
//! boxes are.
//!
//! A box by itself is one fold with its run: closed where either
//! is, and opened by opening both. It's kept as the box all the
//! same, so that the box he opened or closed is as he left it once
//! the session draws the next one under it and the two are a run.

use std::collections::HashSet;

use crate::modes::Fold;
use crate::outline::Part;

/// Which folds of a screen are closed.
#[derive(Debug, Default)]
pub struct Folds {
    /// Whether every fold is closed but those named, or none is but
    /// those.
    all: bool,
    /// The folds that aren't as the rest are, each by its part's key.
    but: HashSet<String>,
}

impl Folds {
    /// Whether any fold could be closed: where none is, a window
    /// shows the screen's rows as they are and asks for no parts.
    pub fn any(&self) -> bool {
        self.all || !self.but.is_empty()
    }

    /// Whether a part is a fold that's closed.
    pub fn closed(&self, part: &Part) -> bool {
        part.folded && self.all != self.but.contains(&part.key)
    }

    /// Sets a fold closed or open, by whether that's as the rest
    /// are.
    fn set(&mut self, fold: &Part, closed: bool) {
        if closed == self.all {
            self.but.remove(&fold.key);
        } else {
            self.but.insert(fold.key.clone());
        }
    }

    /// The folds a window shows closed, down the screen: each run
    /// that's closed, a box by itself that is as its run, and each
    /// closed box of a run that's open.
    fn rows<'a>(&self, parts: &'a [Part]) -> Vec<&'a Part> {
        let mut closed = Vec::new();
        for part in parts {
            let alone = matches!(part.boxes.as_slice(), [only] if self.closed(only));
            if self.closed(part) || alone {
                closed.push(part);
            } else {
                closed.extend(part.boxes.iter().filter(|boxed| self.closed(boxed)));
            }
        }
        closed
    }

    /// The lines the closed folds among a screen's parts hide.
    pub fn hides(&self, parts: &[Part]) -> Hidden {
        let closed = self.rows(parts).into_iter();
        Hidden::of(closed.map(|part| (part.down, part.rows)))
    }

    /// Does what a key asks of the folds, with the screen's parts
    /// and the row the cursor is on, and says whether there was a
    /// fold to do it to: the keys for one fold find none on what a
    /// session answered.
    pub fn take(&mut self, fold: Fold, parts: &[Part], row: usize) -> bool {
        let closes = match fold {
            Fold::CloseAll | Fold::OpenAll => {
                self.all = fold == Fold::CloseAll;
                self.but.clear();
                return true;
            }
            Fold::Close => true,
            Fold::Open => false,
            Fold::Toggle => over(parts, self, row).is_none(),
        };
        let Some(run) = within(parts, row).filter(|part| part.folded) else {
            return false;
        };
        // Vim closes the innermost fold that's open and opens the
        // outermost that's closed: the box the cursor is in while
        // its run is open and the box isn't yet as the key asks,
        // and the run where it's between two boxes too.
        let boxed = within(&run.boxes, row);
        let inner = boxed.filter(|boxed| !self.closed(run) && self.closed(boxed) != closes);
        self.set(inner.unwrap_or(run), closes);
        // A box by itself is closed where it or its run is, so it's
        // opened by opening both.
        if let ([only], false) = (run.boxes.as_slice(), closes) {
            self.set(only, false);
            self.set(run, false);
        }
        true
    }

    /// Opens each closed fold a row is in, the run and then the box,
    /// as Vim opens every fold over a line that a search or a move
    /// along it lands on, and no other.
    pub fn open(&mut self, parts: &[Part], row: usize) {
        // Folds are two deep and no more, whatever a cell draws.
        for _ in 0..2 {
            if over(parts, self, row).is_some() {
                self.take(Fold::Open, parts, row);
            }
        }
    }
}

/// The lines of a screen its closed folds hide, by which a window
/// counts its rows as his editor's does: a closed fold is one line
/// to it, wherever the view is put, brought or turned. Lines are
/// counted from 1 at the first the screen keeps, as Vim counts a
/// buffer's, and so are the rows they'd be shown on were every
/// line over them shown too.
#[derive(Debug, Default)]
pub struct Hidden(Vec<(i32, i32)>);

impl Hidden {
    /// What the closed folds hide, each given by how many lines are
    /// over it and how many it holds, in their order down the screen.
    pub fn of(closed: impl Iterator<Item = (usize, usize)>) -> Self {
        let count = |lines: usize| i32::try_from(lines).unwrap_or(i32::MAX);
        Self(
            closed
                .map(|(down, rows)| (count(down) + 1, count(down + rows)))
                .collect(),
        )
    }

    /// The row a line is shown on: its own number less the lines
    /// folds hide over it, every line of a closed fold on the one.
    pub fn row(&self, line: i32) -> i32 {
        let over = |&(from, to): &(i32, i32)| (line - from).clamp(0, to - from);
        line - self.0.iter().map(over).sum::<i32>()
    }

    /// The first and last line of the closed fold a line is in.
    pub fn fold(&self, line: i32) -> Option<(i32, i32)> {
        let holds = |(from, to): &(i32, i32)| (*from..=*to).contains(&line);
        self.0.iter().copied().find(holds)
    }

    /// The first line shown on a row: a closed fold's first, for
    /// its row.
    pub fn line(&self, row: i32) -> i32 {
        let mut line = row;
        for (from, to) in &self.0 {
            if line <= *from {
                break;
            }
            line += to - from;
        }
        line
    }
}

/// What a row of the window shows: a line of the screen, by the
/// screen's own count of its lines, or a closed fold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Line(i32),
    Closed {
        /// The first line the fold holds, and the last.
        from: i32,
        to: i32,
        /// What Vim says of a closed fold, before its first line.
        says: String,
    },
}

impl Row {
    /// Whether a line of the screen is shown on this row, as itself
    /// or within the fold closed over it.
    pub fn holds(&self, line: i32) -> bool {
        match self {
            Self::Line(shown) => *shown == line,
            Self::Closed { from, to, .. } => (*from..=*to).contains(&line),
        }
    }
}

/// The lines of a screen a window shows from, and how many rows it
/// has for them.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// The first line the screen keeps, the first the window shows
    /// and the last the screen holds.
    pub kept: i32,
    pub first: i32,
    pub last: i32,
    pub rows: usize,
}

/// The rows a window shows of a screen with its closed folds each a
/// row: from the window's first line down, as his editor's window
/// shows from its top line, until the rows are filled or the screen
/// has no more lines, which a window shown from the last line that
/// fills it never comes to.
pub fn shown(parts: &[Part], folds: &Folds, window: Window) -> Vec<Row> {
    let line = |down: usize| {
        window
            .kept
            .saturating_add(i32::try_from(down).unwrap_or(i32::MAX))
    };
    let closed: Vec<Row> = folds
        .rows(parts)
        .into_iter()
        .map(|part| Row::Closed {
            from: line(part.down),
            to: line(part.down + part.rows - 1),
            says: part.says.clone(),
        })
        .collect();
    let mut rows = Vec::new();
    let mut next = window.first;
    while rows.len() < window.rows && next <= window.last {
        let Some(fold) = closed.iter().find(|fold| fold.holds(next)) else {
            rows.push(Row::Line(next));
            next += 1;
            continue;
        };
        if let Row::Closed { to, .. } = fold {
            next = to + 1;
        }
        rows.push(fold.clone());
    }
    rows
}

/// The closed fold a row of the screen is in as a window shows it,
/// a run or a box of an open one, the row counted down from the
/// first the screen keeps as a part counts its own.
pub fn over<'a>(parts: &'a [Part], folds: &Folds, row: usize) -> Option<&'a Part> {
    let holds = |part: &&Part| (part.down..part.down + part.rows).contains(&row);
    folds.rows(parts).into_iter().find(holds)
}

/// The part a row of the screen is in, and none for a row between
/// two parts.
pub fn within(parts: &[Part], row: usize) -> Option<&Part> {
    parts
        .iter()
        .find(|part| (part.down..part.down + part.rows).contains(&row))
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::grid::Dimensions;

    use super::*;
    use crate::outline;
    use crate::written::screen;

    /// A screen of an answer, two boxes a blank row apart, an answer
    /// and a box, with the parts it falls into and a window over all
    /// of it.
    fn written() -> (Vec<Part>, Window) {
        let said = ["one", "$ ran this", "", "and this", "two", "$ last"];
        drawn(&said, &[1, 3, 5])
    }

    /// A screen of some rows, those numbered each drawn as a box's,
    /// with the parts it falls into and a window of six rows from
    /// its first.
    fn drawn(said: &[&str], grounded: &[usize]) -> (Vec<Part>, Window) {
        let boxed = |words: &str| format!("\x1b[48;5;236m{words:<20}\x1b[m");
        let row = |(at, words): (usize, &&str)| {
            if grounded.contains(&at) {
                boxed(words)
            } else {
                (*words).to_owned()
            }
        };
        let said: Vec<String> = said.iter().enumerate().map(row).collect();
        let screen = screen(&said.join("\r\n"));
        let window = Window {
            kept: screen.topmost_line().0,
            first: 0,
            last: screen.bottommost_line().0,
            rows: 6,
        };
        (outline::spans(&screen), window)
    }

    /// What each row shown says in short: a line's number, or a
    /// fold's lines and its words.
    fn read(rows: &[Row]) -> Vec<String> {
        rows.iter()
            .map(|row| match row {
                Row::Line(line) => line.to_string(),
                Row::Closed { from, to, says } => format!("{from}-{to} {says}"),
            })
            .collect()
    }

    #[test]
    fn a_closed_fold_is_one_row_and_the_rows_under_it_come_up_to_it() {
        let (parts, window) = written();
        let mut folds = Folds::default();
        assert!(!folds.any(), "a fold was closed before any key");
        assert_eq!(
            read(&shown(&parts, &folds, window)),
            ["0", "1", "2", "3", "4", "5"]
        );
        assert!(
            folds.take(Fold::Close, &parts, 2),
            "no fold between two boxes"
        );
        assert!(folds.any(), "the fold closed isn't one");
        let rows = shown(&parts, &folds, window);
        assert_eq!(read(&rows), ["0", "1-3 +-- 3 lines: $ ran this", "4", "5"]);
        assert!(
            rows[1].holds(2) && !rows[1].holds(4),
            "the fold's lines: {rows:?}"
        );
        // A window that shows from within the fold has it first.
        let rows = shown(&parts, &folds, Window { first: 3, ..window });
        assert_eq!(read(&rows), ["1-3 +-- 3 lines: $ ran this", "4", "5"]);
        // One with fewer rows shows as many, whatever is closed.
        let rows = shown(&parts, &folds, Window { rows: 2, ..window });
        assert_eq!(read(&rows), ["0", "1-3 +-- 3 lines: $ ran this"]);
    }

    #[test]
    fn every_fold_closes_and_opens_at_once_and_one_by_itself_after() {
        let (parts, window) = written();
        let mut folds = Folds::default();
        assert!(
            folds.take(Fold::CloseAll, &parts, 0),
            "every fold wasn't closed"
        );
        let all = [
            "0",
            "1-3 +-- 3 lines: $ ran this",
            "4",
            "5-5 +-- 1 line: $ last",
        ];
        assert_eq!(read(&shown(&parts, &folds, window)), all);
        assert!(folds.take(Fold::Open, &parts, 5), "no fold on the last box");
        let one = ["0", "1-3 +-- 3 lines: $ ran this", "4", "5"];
        assert_eq!(read(&shown(&parts, &folds, window)), one);
        assert!(
            over(&parts, &folds, 3).is_some(),
            "the first fold isn't closed"
        );
        assert!(
            over(&parts, &folds, 5).is_none(),
            "the last fold is closed still"
        );
        assert!(folds.take(Fold::Toggle, &parts, 5), "no fold to turn about");
        assert_eq!(read(&shown(&parts, &folds, window)), all);
        assert!(
            folds.take(Fold::OpenAll, &parts, 0),
            "every fold wasn't opened"
        );
        assert!(!folds.any(), "a fold is closed after all were opened");
        // Between its two boxes the run is the fold he's in.
        assert!(folds.take(Fold::Toggle, &parts, 2), "no fold to turn about");
        assert_eq!(read(&shown(&parts, &folds, window)), one);
    }

    #[test]
    fn a_box_of_a_run_closes_by_itself_and_its_run_from_the_box_s_closed_row() {
        let (parts, window) = written();
        let mut folds = Folds::default();
        let shows = |folds: &Folds| read(&shown(&parts, folds, window));
        let open = ["0", "1", "2", "3", "4", "5"];
        let first = "1-1 +--- 1 line: $ ran this";
        let boxed = ["0", first, "2", "3", "4", "5"];
        let run = ["0", "1-3 +-- 3 lines: $ ran this", "4", "5"];
        // In the first box, closing closes that box and, from its
        // closed row, the run it's in.
        assert!(folds.take(Fold::Close, &parts, 1), "no fold on a box");
        assert_eq!(shows(&folds), boxed, "the box alone");
        let held = |folds: &Folds, row| over(&parts, folds, row).map(|part| part.rows);
        assert_eq!(held(&folds, 1), Some(1), "the fold over the box's row");
        assert_eq!(held(&folds, 3), None, "the fold over the other box");
        assert!(
            folds.take(Fold::Close, &parts, 1),
            "no fold on a closed box"
        );
        assert_eq!(shows(&folds), run, "the run, from its box's closed row");
        assert_eq!(held(&folds, 3), Some(3), "the fold over the other box");
        // Opening opens the run with its box as it was, then the box.
        folds.take(Fold::Open, &parts, 1);
        assert_eq!(shows(&folds), boxed, "the run opened");
        folds.take(Fold::Open, &parts, 1);
        assert_eq!(shows(&folds), open, "the box opened");
        assert!(!folds.any(), "a fold is closed with each opened");
        // With every fold closed a run opens onto its boxes, each
        // closed on a row of its own.
        let second = "3-3 +--- 1 line: and this";
        let last = "5-5 +-- 1 line: $ last";
        folds.take(Fold::CloseAll, &parts, 0);
        folds.take(Fold::Open, &parts, 2);
        assert_eq!(shows(&folds), ["0", first, "2", second, "4", last]);
        assert_eq!(folds.hides(&parts).row(6), 6, "boxes of a line hid one");
        // Turned about, a closed box opens and an open one closes.
        folds.take(Fold::Toggle, &parts, 3);
        assert_eq!(shows(&folds), ["0", first, "2", "3", "4", last]);
        folds.take(Fold::Toggle, &parts, 3);
        assert_eq!(shows(&folds), ["0", first, "2", second, "4", last]);
        // A line that's landed on has its run and its box opened,
        // and no other.
        folds.take(Fold::CloseAll, &parts, 0);
        folds.open(&parts, 3);
        assert_eq!(shows(&folds), ["0", first, "2", "3", "4", last]);
        folds.open(&parts, 4);
        assert_eq!(shows(&folds), ["0", first, "2", "3", "4", last]);
        // A closed run hides its lines once, whatever its boxes are:
        // two of two rows each here, with an answer under them.
        let (parts, window) = drawn(&["$ a", "b", "", "$ c", "d", "end"], &[0, 1, 3, 4]);
        folds.take(Fold::CloseAll, &parts, 0);
        let run = shown(&parts, &folds, window);
        assert_eq!(read(&run), ["0-4 +-- 5 lines: $ a", "5"], "the run closed");
        assert_eq!(folds.hides(&parts).row(6), 2, "the row of the answer under");
        folds.take(Fold::Open, &parts, 0);
        let each = shown(&parts, &folds, window);
        let closed = ["0-1 +--- 2 lines: $ a", "2", "3-4 +--- 2 lines: $ c", "5"];
        assert_eq!(read(&each), closed, "the run opened onto its boxes");
        assert_eq!(folds.hides(&parts).row(6), 4, "the row of the answer under");
    }

    #[test]
    fn a_box_by_itself_is_as_he_left_it_once_the_next_is_drawn_under_it() {
        // Each is read down its first four rows, which hold all
        // that either draws.
        let alone = drawn(&["said", "$ a", "", ""], &[1]);
        let grown = drawn(&["said", "$ a", "", "$ b"], &[1, 3]);
        let shows = |folds: &Folds, (parts, window): &(Vec<Part>, Window)| {
            let mut rows = read(&shown(parts, folds, *window));
            rows.truncate(4);
            rows
        };
        let closed = ["0", "1-1 +-- 1 line: $ a", "2", "3"];
        // With every fold closed he opens the one box: it's open
        // still beside the next, which comes closed as the rest.
        let mut folds = Folds::default();
        folds.take(Fold::CloseAll, &alone.0, 0);
        assert_eq!(shows(&folds, &alone), closed, "every fold closed");
        assert!(folds.take(Fold::Open, &alone.0, 1), "no fold on one box");
        assert_eq!(
            shows(&folds, &alone),
            ["0", "1", "2", "3"],
            "the box opened"
        );
        let beside = ["0", "1", "2", "3-3 +--- 1 line: $ b"];
        assert_eq!(shows(&folds, &grown), beside, "opened, beside the next");
        // With none closed he closes it: it's closed still, a box
        // of the run now, and the next comes open.
        let mut folds = Folds::default();
        assert!(folds.take(Fold::Close, &alone.0, 1), "no fold on one box");
        assert_eq!(shows(&folds, &alone), closed, "the box closed");
        let beside = ["0", "1-1 +--- 1 line: $ a", "2", "3"];
        assert_eq!(shows(&folds, &grown), beside, "closed, beside the next");
        // A line landed on in it opens it whole.
        folds.open(&alone.0, 1);
        assert_eq!(shows(&folds, &alone), ["0", "1", "2", "3"], "landed on");
        assert!(!folds.any(), "a fold is closed with the one box opened");
    }

    #[test]
    fn a_closed_fold_is_one_line_to_a_window_that_counts_its_rows() {
        // Lines 5 to 7 are one fold and 10 to 11 another.
        let hidden = Hidden::of([(4, 3), (9, 2)].into_iter());
        let rows: Vec<i32> = (1..=12).map(|line| hidden.row(line)).collect();
        assert_eq!(rows, [1, 2, 3, 4, 5, 5, 5, 6, 7, 8, 8, 9]);
        let lines: Vec<i32> = (1..=9).map(|row| hidden.line(row)).collect();
        assert_eq!(lines, [1, 2, 3, 4, 5, 8, 9, 10, 12]);
        let folds: Vec<_> = [4, 5, 7, 8, 11].map(|line| hidden.fold(line)).into();
        let held = [None, Some((5, 7)), Some((5, 7)), None, Some((10, 11))];
        assert_eq!(folds, held, "the fold each line is in");
        let open = Hidden::default();
        assert_eq!((open.row(7), open.line(7)), (7, 7), "with none closed");
        assert_eq!(open.fold(7), None, "with none closed");
        // And of five lines, the first two and the last two.
        let ends = Hidden::of([(0, 2), (3, 2)].into_iter());
        let rows: Vec<i32> = (1..=5).map(|line| ends.row(line)).collect();
        assert_eq!(rows, [1, 1, 2, 3, 3], "folds at a screen's ends");
        let lines: Vec<i32> = (1..=3).map(|row| ends.line(row)).collect();
        assert_eq!(lines, [1, 3, 4], "folds at a screen's ends");
    }

    #[test]
    fn what_a_session_answered_is_no_fold_to_close() {
        let (parts, window) = written();
        let mut folds = Folds::default();
        for fold in [Fold::Close, Fold::Open, Fold::Toggle] {
            assert!(
                !folds.take(fold, &parts, 0),
                "{fold:?} found a fold in an answer"
            );
            assert!(
                !folds.take(fold, &parts, 99),
                "{fold:?} found a fold in no part"
            );
        }
        assert!(!folds.any(), "an answer was closed");
        folds.take(Fold::CloseAll, &parts, 0);
        assert!(
            over(&parts, &folds, 4).is_none(),
            "an answer closed with every fold"
        );
        assert_eq!(shown(&parts, &folds, window).len(), 4);
    }
}
