//! What the rows round the window's own cursor read, by which he's
//! found again on a talk drawn anew.
//!
//! A cell that clears what scrolled off and draws its talk again
//! leaves him counted back onto his lines from the talk's top, and a
//! count finds them only while as many lines are above them as were.
//! A session draws its talk again because a line above what it shows
//! changed, and that is often a change in how many there are: a table
//! laid out again as a column widens, a block closed or opened. He
//! was then left as many lines off the text he was reading (Joel,
//! 2026-12-10: "when new output is going on the screen when i am in
//! normal mode and cursoring, my cursor gets all messed up"). So what
//! his row and the one above and under it read is kept as a key of
//! his leaves him, and looked for once the count has put him: where
//! it put him first, then outward from there a row at a time, the
//! nearest being his, since the count is nearly right, and the one
//! under before one as far over, which is only the order they're
//! looked in. None is looked for further off than a hundred rows,
//! where rows that read the same are likelier another block's than
//! his: the same command run again, a table's rules. `g v` finds
//! the last selection the same way (`select::again`).
//!
//! The rows are a session's text, kept here in memory alone and
//! never written, said or recorded. A cursor on a blank row keeps
//! none, nor one whose three rows read alike, which a run of such
//! rows would match a row off. And a row of his own that has changed
//! since, a count ticking or a spinner, is found nowhere: he's left
//! where the count put him.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;

/// What three rows read as a key of his left him: the one over the
/// cursor's, the cursor's own and the one under it.
#[derive(Debug)]
pub(super) struct Read([String; 3]);

/// How far from where the count put him his rows are looked for.
const NEAR: i32 = 100;

/// What a row of the screen reads at its width, the blanks after its
/// last letter cut, and nothing where the screen holds no such row.
fn reads<T>(screen: &Term<T>, row: i32) -> String {
    let held = screen.topmost_line().0..=screen.bottommost_line().0;
    if !held.contains(&row) {
        return String::new();
    }
    let (first, last) = (Column(0), screen.last_column());
    let whole = screen.bounds_to_string(Point::new(Line(row), first), Point::new(Line(row), last));
    whole.trim_end().to_owned()
}

/// What the three rows round `row` read.
fn round<T>(screen: &Term<T>, row: i32) -> [String; 3] {
    [row - 1, row, row + 1].map(|row| reads(screen, row))
}

/// What the rows round the window's own cursor read, where that
/// could find them again.
pub(super) fn taken<T>(screen: &Term<T>) -> Option<Read> {
    let rows = round(screen, screen.vi_mode_cursor.point.line.0);
    let [over, his, under] = &rows;
    let alike = over == his && his == under;
    (!his.is_empty() && !alike).then_some(Read(rows))
}

/// The line nearest `from` whose row and the two round it read as
/// they did: `from` itself before any other, the one under it
/// before one as far over it, and none far from it.
pub(super) fn found<T>(screen: &Term<T>, read: &Read, from: i32) -> Option<i32> {
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    (0..=NEAR)
        .flat_map(|by| [from + by, from - by])
        .filter(|row| (top..=bottom).contains(row))
        .find(|row| reads(screen, *row) == read.0[1] && round(screen, *row) == read.0)
}
