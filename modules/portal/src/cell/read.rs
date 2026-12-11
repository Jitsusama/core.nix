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
//! Past what the screen keeps there's no count to be nearly right:
//! the first line kept isn't the first of the talk. There the rows
//! alone find him, looked for from the line he was on, counted from
//! the talk's end, at each look while the talk is drawn again.
//!
//! A window made another width leaves neither: every row is broken
//! anew, so none reads as it did and none is as far down. What the
//! talk reads end to end, blanks out, is the same however it's
//! broken, so he's found there by the letters his row opened with
//! (`opening`) and by how many times the talk reads them above him
//! (`opens`): by the screen's own breaking at once, and again as a
//! session draws its talk for the width.
//!
//! The rows are a session's text, kept here in memory alone and
//! never written, said or recorded. A cursor on a blank row keeps
//! them only under a row of letters enough to be told by, and none
//! where the three rows read alike, which a run of such
//! rows would match a row off. And a row of his own that has changed
//! since, a count ticking or a spinner, is found nowhere: he's left
//! where the count put him.
//!
//! A screen the cell draws over has one row that changes and is his
//! all the same: the line a session is still writing, which reads on
//! from what it read and is drawn a row up as the next begins under
//! it. A real pi left him on his row there while its lines went up
//! past him, where they took him with them once they were whole. So
//! where no rows read as his did, his own and the one under it are
//! his if they open with what they read, under a row that reads as
//! the one over him did (`written_on`). What they read is taken
//! without its last word, which was as likely cut short as whole:
//! written out it may be too long for the row and be broken onto
//! the next. And all three are read by their letters and digits
//! alone: a session writes the marks of what it styles, a word's
//! stars or a span's ticks, and takes them off once they close,
//! on rows long since whole as on his. A row of too few letters to
//! be told by leans on the row over it where that has enough: the
//! short last row of a paragraph and the blank one under it are
//! where a cursor rests as he reads. Where neither has enough it
//! isn't looked for so: any row opens with them. Nor is one on the
//! cell's own screen, where a talk half drawn again has
//! rows that open as his did above the ones that are his.

use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::{Term, TermMode};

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
    let told = !his.is_empty() || told_by(&letters(over));
    (told && !alike).then_some(Read(rows))
}

/// The line nearest `from` that `his` says is his: `from` itself
/// before any other, the one under it before one as far over it,
/// and none far from it.
fn nearest<T>(screen: &Term<T>, from: i32, his: impl Fn(i32) -> bool) -> Option<i32> {
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    (0..=NEAR)
        .flat_map(|by| [from + by, from - by])
        .filter(|row| (top..=bottom).contains(row))
        .find(|row| his(*row))
}

/// The line nearest `from` whose row and the two round it read as
/// they did, or where none do on a screen the cell draws over,
/// the nearest whose rows read on from what they did.
pub(super) fn found<T>(screen: &Term<T>, read: &Read, from: i32) -> Option<i32> {
    let his = |row| reads(screen, row) == read.0[1] && round(screen, row) == read.0;
    let drawn_over = screen.mode().contains(TermMode::ALT_SCREEN);
    nearest(screen, from, his)
        .or_else(|| drawn_over.then(|| written_on(screen, read, from)).flatten())
}

/// The line nearest `from` whose rows read on from what his did,
/// by their letters: the row over it as it read, and its own and
/// the one under it opening with what they read before their last
/// word. None where neither his row before that word nor the row
/// over it had letters enough to be told by.
fn written_on<T>(screen: &Term<T>, read: &Read, from: i32) -> Option<i32> {
    let [over, his, under] = &read.0;
    let (over, his) = (letters(over), letters(before_its_last(his)));
    let under = letters(before_its_last(under));
    let goes_on = |row| {
        let [above, on, below] = round(screen, row).map(|row| letters(&row));
        above == over && on.starts_with(&his) && below.starts_with(&under)
    };
    (told_by(&his) || told_by(&over))
        .then(|| nearest(screen, from, goes_on))
        .flatten()
}

/// Whether a row's letters are enough to tell it from another.
fn told_by(letters: &str) -> bool {
    letters.chars().count() >= FEW
}

/// A row's letters and digits, its blanks and marks left out.
fn letters(row: &str) -> String {
    row.chars()
        .filter(|letter| letter.is_alphanumeric())
        .collect()
}

/// What a row read before its last word, the blanks before that
/// word left out: nothing of a row of one word.
fn before_its_last(row: &str) -> &str {
    let whole = row.trim_end();
    let ends = whole.rfind(char::is_whitespace);
    ends.map_or("", |ends| whole[..ends].trim_end())
}

/// The letters his line opens with, by which he's found again in
/// a window made another width. There no row reads as it did: the
/// screen breaks its rows anew at once, and a session then draws
/// its talk again broken at its words for the new width. What the
/// talk reads from end to end, its blanks left out, is the same
/// however it's broken, so the letters are looked for in that.
#[derive(Debug)]
pub(super) struct Opening {
    /// The letters, blanks out: no more than `OPENS` of them.
    letters: Vec<char>,
    /// How many times the talk reads them above the row they open,
    /// which says which of the places it reads them is his.
    above: usize,
    /// How many rows under that row the cursor's own is: none,
    /// unless his row holds too few letters to be told by.
    under: i32,
}

/// How many letters are kept of the row he's found by.
const OPENS: usize = 32;

/// The fewest letters a row is told by: a brace or a rule's first
/// few are read all over a talk, and the count of them above him
/// is then off by any row drawn otherwise at another width.
const FEW: usize = 8;

/// How far from his own row one with letters enough is looked for.
const ASIDE: i32 = 3;

/// What the rows from `first` to `last` read as one run of letters,
/// blanks out, and where in it each row's begin.
fn run<T>(screen: &Term<T>, first: i32, last: i32) -> (Vec<char>, Vec<usize>) {
    let mut run = Vec::new();
    let begins = |row: i32| {
        let began = run.len();
        let squares = &screen.grid()[Line(row)];
        let letters = (0..screen.columns()).map(|column| squares[Column(column)].c);
        run.extend(letters.filter(|letter| !letter.is_whitespace()));
        began
    };
    let begin = (first..=last).map(begins).collect();
    (run, begin)
}

/// Each place in a run where `letters` are read.
fn places<'a>(run: &'a [char], letters: &'a [char]) -> impl Iterator<Item = usize> + 'a {
    let reads = move |(_, read): &(usize, &[char])| *read == letters;
    run.windows(letters.len())
        .enumerate()
        .filter(reads)
        .map(|(place, _)| place)
}

/// The letters the cursor's row opens with, or the nearest row's
/// that has enough of them, the one under before one as far over:
/// a paragraph's first row opens with the same letters at any
/// width, and its last doesn't end with the same. None where no
/// row near has enough.
pub(super) fn opening<T>(screen: &Term<T>) -> Option<Opening> {
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    let his = screen.vi_mode_cursor.point.line.0.clamp(top, bottom);
    let (all, starts) = run(screen, top, bottom);
    // A row's own letters, where it has enough to be told by.
    let told = |row: i32| {
        let nth = usize::try_from(row - top).ok()?;
        let began = *starts.get(nth)?;
        let ends = starts.get(nth + 1).copied().unwrap_or(all.len());
        let letters = &all[began..ends.min(began + OPENS)];
        (letters.len() >= FEW).then_some((row, began, letters))
    };
    let (row, began, letters) = (0..=ASIDE)
        .flat_map(|by| [his + by, his - by])
        .find_map(told)?;
    Some(Opening {
        letters: letters.to_vec(),
        above: places(&all, letters).take_while(|at| *at < began).count(),
        under: his - row,
    })
}

/// The line he was on, where the talk reads the letters his row
/// opened with as many times above it as it did. `whole` says
/// whether the screen holds the talk from its first line: one that
/// has lost lines off its top has lost with them how many times
/// they read the letters, and only letters read nowhere above him
/// are his wherever they're read first. None until the cell has
/// drawn them.
pub(super) fn opens<T>(screen: &Term<T>, opening: &Opening, whole: bool) -> Option<i32> {
    if !whole && opening.above > 0 {
        return None;
    }
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    let (all, starts) = run(screen, top, bottom);
    let place = places(&all, &opening.letters).nth(opening.above)?;
    // The last row to begin no further on than the place: rows of
    // nothing over it begin where it does.
    let row = starts
        .partition_point(|began| *began <= place)
        .checked_sub(1)?;
    Some(top + i32::try_from(row).ok()? + opening.under)
}

/// Whether the row the cursor is told by opens with the letters
/// still, read on through the rows under it that they're broken
/// over: what a look asks of a cursor it has put there already,
/// and reads none of the talk above for.
pub(super) fn opens_from<T>(screen: &Term<T>, opening: &Opening) -> bool {
    let (top, bottom) = (screen.topmost_line().0, screen.bottommost_line().0);
    let row = screen.vi_mode_cursor.point.line.0 - opening.under;
    let wanted = opening.letters.len();
    // They're broken over no more rows than there are of them.
    let last = bottom.min(row.saturating_add(i32::try_from(wanted).unwrap_or(i32::MAX)));
    (top..=bottom).contains(&row) && run(screen, row, last).0.starts_with(&opening.letters)
}

#[cfg(test)]
mod tests {
    use alacritty_terminal::grid::Dimensions;
    use alacritty_terminal::index::Line;
    use alacritty_terminal::term::test::TermSize;

    use super::{opening, opens, opens_from, taken};
    use crate::written::{goes_on, screen};

    /// The line a row written on is found on, on a screen the cell
    /// draws over: the cursor put on `line` of `said` as its rows
    /// are kept, then looked for from the same line of `now`.
    fn written_on(said: &str, line: i32, now: &str) -> Option<i32> {
        let mut was = screen(said);
        was.vi_mode_cursor.point.line = Line(line);
        let read = taken(&was).expect("rows he can be found by");
        super::found(&screen(&format!("\x1b[?1049h{now}")), &read, line)
    }

    #[test]
    fn a_row_written_on_is_his_under_the_row_that_was_over_it() {
        let said = "a line whole\r\nthe one he rea";
        // Written on where it is, and with another begun under it.
        let on = "a line whole\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), Some(1));
        let on = "a line whole\r\nthe one he reads\r\nand the ne";
        assert_eq!(written_on(said, 1, on), Some(1));
        // Drawn a row down, it's found there.
        let on = "new\r\na line whole\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), Some(2));
        // Under another row it's another line that opens as his did,
        // and one that opens otherwise is none of his.
        let on = "a line apart\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), None);
        let on = "a line whole\r\nthe one she reads";
        assert_eq!(written_on(said, 1, on), None);
        // The row under his is written on as his is, and not anew.
        let said = "a line whole\r\nthe one he reads\r\nand the ne";
        let on = "a line whole\r\nthe one he reads\r\nand the next";
        assert_eq!(written_on(said, 1, on), Some(1));
        let on = "a line whole\r\nthe one he reads\r\nor another";
        assert_eq!(written_on(said, 1, on), None);
    }

    #[test]
    fn a_word_cut_short_as_he_read_it_may_be_broken_onto_the_next_row() {
        // The word his row ended in, and the one the row under it
        // did, are each written out on the row after.
        let said = "a line whole\r\nthe one he reads f";
        let on = "new\r\na line whole\r\nthe one he reads\r\nfar and on";
        assert_eq!(written_on(said, 1, on), Some(2));
        let said = "a line whole\r\nthe one he reads\r\nand the next o";
        let on = "a line whole\r\nthe one he reads\r\nand the next\r\nones";
        assert_eq!(written_on(said, 1, on), Some(1));
        // What his row read before that word is his all the same.
        let said = "a line whole\r\nthe one he reads f";
        let on = "a line whole\r\nthe one he ran for";
        assert_eq!(written_on(said, 1, on), None);
    }

    #[test]
    fn a_row_written_on_is_told_by_its_letters_whatever_marks_it_loses() {
        // The stars a word is written in go once it closes, from
        // the row over his, his own and the one under it.
        let said = "a *line whole\r\nthe **one he rea";
        let on = "new\r\na line whole\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), Some(2));
        let said = "a line whole\r\nthe one he reads\r\n- and `the ne";
        let on = "a line whole\r\nthe one he reads\r\n* and the next";
        assert_eq!(written_on(said, 1, on), Some(1));
        // Other letters are another line, marks or none.
        let said = "a *line whole\r\nthe **one he rea";
        let on = "a line whale\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), None);
    }

    #[test]
    fn a_row_of_few_letters_is_found_only_under_a_row_told_by_its_own() {
        // Any row opens with so few, and the row over tells none.
        let said = "a line\r\nthe one";
        let on = "a line\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), None);
        // Nor do few before its last word, which may be broken.
        let said = "a line\r\nthe one becoming";
        let on = "a line\r\nthe one becoming his";
        assert_eq!(written_on(said, 1, on), None);
        // Under a row of letters enough, that row tells it.
        let said = "a line whole\r\nthe one";
        let on = "new\r\na line whole\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), Some(2));
        // What it opened with, and the row under it did, hold still.
        let on = "new\r\na line whole\r\nany other row";
        assert_eq!(written_on(said, 1, on), None);
        let said = "a line whole\r\nthe one\r\nand the ne";
        let on = "a line whole\r\nthe one\r\nor another";
        assert_eq!(written_on(said, 1, on), None);
    }

    #[test]
    fn a_blank_row_is_his_under_a_row_told_by_its_letters() {
        // The row under a paragraph, as the next is written under it.
        let said = "a line whole\r\n\r\nthe ne";
        let on = "new\r\na line whole\r\n\r\nthe next one on";
        assert_eq!(written_on(said, 1, on), Some(2));
        // On the cell's own screen too, by its rows as they read.
        let mut was = screen("a line whole\r\n\r\nthe next");
        was.vi_mode_cursor.point.line = Line(1);
        let read = taken(&was).expect("a blank row under a row told");
        let on = screen("new\r\na line whole\r\n\r\nthe next");
        assert_eq!(super::found(&on, &read, 1), Some(2));
        // Under a row of few letters it keeps no rows, as it did.
        let mut was = screen("a line\r\n\r\nthe ne");
        was.vi_mode_cursor.point.line = Line(1);
        assert!(taken(&was).is_none(), "a blank row was kept");
    }

    #[test]
    fn a_row_over_his_of_no_letters_reads_as_any_other_such() {
        // A rule over the same words, nearer than the blank row
        // that was over his, is taken for it: neither has letters.
        let said = "\r\nthe one he rea";
        let on = "----\r\nthe one he reads\r\n\r\nthe one he reads";
        assert_eq!(written_on(said, 1, on), Some(1));
    }

    #[test]
    fn rows_written_on_in_more_places_than_one_have_him_on_the_nearest() {
        let said = "other\r\na line whole\r\nthe one he rea";
        let his = "a line whole\r\nthe one he reads";
        // Of two as near, the one under where he was.
        let on = format!("{his}\r\n{his}");
        assert_eq!(written_on(said, 2, &on), Some(3));
        // The nearer before one farther, though that one is under.
        let on = format!("{his}\r\nother\r\nother\r\n{his}");
        assert_eq!(written_on(said, 2, &on), Some(1));
    }

    #[test]
    fn a_row_written_on_is_looked_for_on_no_screen_but_one_drawn_over() {
        let mut was = screen("a line whole\r\nthe one he rea");
        was.vi_mode_cursor.point.line = Line(1);
        let read = taken(&was).expect("rows he can be found by");
        let on = "a line whole\r\nthe one he reads";
        assert_eq!(super::found(&screen(on), &read, 1), None);
        assert_eq!(super::found(&was, &read, 1), Some(1));
    }

    /// The line the cursor is found on again once it's put on
    /// `line`, the screen made `columns` wide and the cursor taken
    /// to its last row; `whole` as `opens` is told it.
    fn found(said: &str, line: i32, columns: usize, whole: bool) -> Option<i32> {
        let mut screen = screen(said);
        screen.vi_mode_cursor.point.line = Line(line);
        let opening = opening(&screen)?;
        screen.resize(TermSize::new(columns, screen.screen_lines()));
        screen.vi_mode_cursor.point.line = screen.bottommost_line();
        opens(&screen, &opening, whole)
    }

    #[test]
    fn a_row_s_letters_are_found_where_another_width_breaks_them() {
        // Twenty squares break the second line in two, and ten in
        // three: the screen, which keeps its own cursor's row, then
        // holds the line from the last row that has scrolled off.
        let said = "first of them\r\nthis is the one he reads\r\nthe last of them";
        assert_eq!(found(said, 1, 10, true), Some(-1));
        // Its second row, "eads", is told by the line under it.
        assert_eq!(found(said, 2, 10, true), Some(1));
        // And said again under itself, it's the first that's his.
        let mut twice = screen(said);
        twice.vi_mode_cursor.point.line = Line(1);
        let opening = opening(&twice).expect("a row with letters enough");
        goes_on(&mut twice, "\r\nthis is the one he reads");
        assert_eq!(opens(&twice, &opening, true), Some(1));
    }

    #[test]
    fn letters_read_above_him_too_are_his_only_as_many_times_down() {
        let said = "the same words\r\nthe same words\r\nthe same words\r\nend";
        assert_eq!(found(said, 0, 30, true), Some(0));
        assert_eq!(found(said, 1, 30, true), Some(1));
        assert_eq!(found(said, 2, 30, true), Some(2));
        // A screen that has lost lines off its top has lost count of
        // them: only the first place they're read is known his.
        assert_eq!(found(said, 0, 30, false), Some(0));
        assert_eq!(found(said, 1, 30, false), None);
    }

    #[test]
    fn a_cursor_on_his_row_is_told_so_by_that_row_and_those_it_s_broken_over() {
        let said = "first of them\r\nthis is the one he reads\r\nthe last of them";
        let mut screen = screen(said);
        screen.vi_mode_cursor.point.line = Line(1);
        let opening = opening(&screen).expect("a row with letters enough");
        assert!(
            opens_from(&screen, &opening),
            "the row they were taken from"
        );
        screen.resize(TermSize::new(10, screen.screen_lines()));
        let his = opens(&screen, &opening, true).expect("the letters, kept");
        for (line, on) in [(his - 1, false), (his, true), (his + 1, false)] {
            screen.vi_mode_cursor.point.line = Line(line);
            assert_eq!(opens_from(&screen, &opening), on, "at {line}");
        }
        // Told by the row under his, it's that row that is read.
        let mut screen = super::super::super::written::screen("}\r\nunder him here\r\nend");
        screen.vi_mode_cursor.point.line = Line(0);
        let opening = super::opening(&screen).expect("a row near with enough");
        assert!(opens_from(&screen, &opening), "the row over the one read");
        screen.vi_mode_cursor.point.line = Line(1);
        assert!(!opens_from(&screen, &opening), "the row read itself");
    }

    #[test]
    fn a_row_of_few_letters_is_told_by_one_near_it_that_has_enough() {
        // The row under before the one over, and none far off.
        let said = "over him here\r\n}\r\nunder him here\r\nend";
        assert_eq!(found(said, 1, 30, true), Some(1));
        let said = "over him here\r\n}\r\n\r\nend";
        assert_eq!(found(said, 1, 30, true), Some(1));
        let said = "over him here\r\n\r\n\r\n\r\n}\r\nend";
        assert_eq!(found(said, 4, 30, true), None);
    }
}
