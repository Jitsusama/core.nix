//! A head that moves a row of the two lists that only shrink merges
//! where the rows it changes hold no more than they held.
//!
//! `tests/repository/stands-alone-waiting/` keeps, a file a row, how
//! many lines of a file still say a name this repository refuses
//! (`tests/repository/stands-alone-waits.nix`), and
//! `tests/repository/stands-alone-dated-waiting/` keeps the same with
//! the day those lines are gone by. The checks that read them fail a
//! file that says more than its row. So a head that added such a line
//! and raised its own row, or laid a row for it, passed every program:
//! until 13 December 2026 nothing but a reader refused it. The agent
//! harness's own gate held its folder's rows to main's before the
//! folder came here, and that comparison left with its copy of the
//! rule.
//!
//! `ready` has both trees, so it compares, for every folder: main,
//! and what the head lands as, the tree git merges it into main as.
//! Of the rows that differ between the two in one list, the lines
//! they hold as the head lands, summed, must not be more than main
//! holds in them. A row that moves with its file is one row gone and
//! one come that holds the same, and goes by. So does a line put
//! into one listed file as one is taken out of another, which the
//! lists' own notes count a wrong taken with a row that holds a
//! count and not the lines.
//!
//! In the dated list no line's day moves later either. For each day
//! a changed row holds as the head lands, the lines due that day or
//! later must be no more than main holds due that day or later. So a
//! row keeps its day or takes an earlier one, a row that moves keeps
//! its day, and a row lowered by a line lends its day to one line of
//! another and no more.
//!
//! What lands is weighed, and not the head, for three reasons. Main's
//! own moves since the head left it are on both sides and so no
//! change. A head that lowers a row as main already did changes
//! nothing, where held to the commit it left main at it could spend
//! main's lowering on a row of its own. And git merges main's edit
//! and the head's to the lines of one dated row with no conflict, so
//! only the merge holds the row that lands. A head git can't merge
//! into main isn't weighed, and is refused until it takes main in.
//!
//! A row is read as the lists write one, a file's name and its count,
//! or its count, day and head. Anything else is refused as a row
//! `ready` can't read, since a count it misread would let a rise by.
//! A rise that is meant, as when a tree is brought in with its rows,
//! lands by the lists' keeper's hand alone.

use std::path::Path;

use crate::ready::{plainly, text_at};
use crate::state::short;

/// The lists that only shrink, each a folder from the top of the
/// tree, and whether its rows hold a day.
const LISTS: [(&str, bool); 2] = [
    ("tests/repository/stands-alone-waiting/", false),
    ("tests/repository/stands-alone-dated-waiting/", true),
];

/// How a row's file is named: a note beside the rows is none.
const ROW: &str = ".nix";

/// How many of the rows that rose are named in a refusal.
const NAMED: usize = 3;

/// One row: how many lines it holds, and the day they are gone by
/// where its list keeps one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub lines: u64,
    pub by: Option<String>,
}

/// A row's file that differs as a head lands: what main holds in it,
/// and what the merge does, each none where no file is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub file: String,
    pub was: Option<Row>,
    pub is: Option<Row>,
}

/// What is left to read of a row's text.
struct Reader<'a> {
    rest: &'a str,
}

impl Reader<'_> {
    /// Past `mark`, with any space before it, where it is next.
    fn past(&mut self, mark: char) -> Option<()> {
        self.rest = self.rest.trim_start().strip_prefix(mark)?;
        Some(())
    }

    /// The words in quotes that are next. Words Nix would put a
    /// value into are none `ready` reads.
    fn words(&mut self) -> Option<String> {
        self.past('"')?;
        let mut said = String::new();
        let mut letters = self.rest.char_indices();
        while let Some((at, letter)) = letters.next() {
            match letter {
                '"' => {
                    self.rest = &self.rest[at + 1..];
                    return Some(said);
                }
                '\\' => said.push(letters.next()?.1),
                '$' => return None,
                plain => said.push(plain),
            }
        }
        None
    }

    /// The count that is next, written in digits alone.
    fn count(&mut self) -> Option<u64> {
        self.rest = self.rest.trim_start();
        let digits = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        let (count, rest) = self.rest.split_at(digits);
        self.rest = rest;
        count.parse().ok()
    }

    /// The name that is next, up to the `=` after it.
    fn name(&mut self) -> Option<&str> {
        let (name, rest) = self.rest.trim_start().split_once('=')?;
        self.rest = rest;
        Some(name.trim_end())
    }

    /// The count, day and head that are next, in braces, in any
    /// order: the count and the day.
    fn dated(&mut self) -> Option<Row> {
        self.past('{')?;
        let (mut lines, mut by) = (None, None);
        while self.past('}').is_none() {
            match self.name()? {
                "lines" => lines = Some(self.count()?),
                "by" => by = Some(self.words()?).filter(|by| is_day(by)),
                "head" => drop(self.words()?),
                _ => return None,
            }
            self.past(';')?;
        }
        Some(Row {
            lines: lines?,
            by: Some(by?),
        })
    }
}

/// Whether `by` is a day as the dated list writes one, YYYY-MM-DD, so
/// that two days compare as their letters do.
fn is_day(by: &str) -> bool {
    by.len() == 10
        && by.bytes().enumerate().all(|(at, letter)| match at {
            4 | 7 => letter == b'-',
            _ => letter.is_ascii_digit(),
        })
}

/// The row `text` holds, of a list whose rows are `dated` or aren't:
/// none where it is written any other way than one name and what it
/// holds.
pub fn read(text: &str, dated: bool) -> Option<Row> {
    let mut reader = Reader { rest: text };
    reader.past('{')?;
    reader.words()?;
    reader.past('=')?;
    let row = if dated {
        reader.dated()?
    } else {
        Row {
            lines: reader.count()?,
            by: None,
        }
    };
    reader.past(';')?;
    reader.past('}')?;
    reader.rest.trim().is_empty().then_some(row)
}

/// The lines the rows on one `side` of `changed` hold together.
fn lines(changed: &[Changed], side: fn(&Changed) -> Option<&Row>) -> u64 {
    changed
        .iter()
        .filter_map(side)
        .map(|row| row.lines)
        .fold(0, u64::saturating_add)
}

/// The day a row holds.
fn day(row: Option<&Row>) -> Option<&str> {
    row?.by.as_deref()
}

/// The lines `row` holds that are due on the day `by` or later.
fn due(row: Option<&Row>, by: &str) -> u64 {
    row.filter(|row| row.by.as_deref() >= Some(by))
        .map_or(0, |row| row.lines)
}

/// Whether the rows `changed` in one list as a head lands hold no
/// more than main holds in them, and none due later: the lines main
/// holds and the merge does, or what rose.
pub fn held(changed: &[Changed]) -> Result<(u64, u64), String> {
    let was = lines(changed, |row| row.was.as_ref());
    let is = lines(changed, |row| row.is.as_ref());
    if is > was {
        let rose: Vec<String> = changed
            .iter()
            .filter(|row| {
                row.is.as_ref().map_or(0, |is| is.lines)
                    > row.was.as_ref().map_or(0, |was| was.lines)
            })
            .take(NAMED)
            .map(|row| plainly(&row.file))
            .collect();
        return Err(format!(
            "the rows it changes there hold {is} lines where main holds {was}, more in {}",
            rose.join(", ")
        ));
    }
    for by in changed.iter().filter_map(|row| day(row.is.as_ref())) {
        let side = |side: fn(&Changed) -> Option<&Row>| {
            changed
                .iter()
                .map(|row| due(side(row), by))
                .fold(0, u64::saturating_add)
        };
        let (stood, lands) = (side(|row| row.was.as_ref()), side(|row| row.is.as_ref()));
        if lands > stood {
            let later: Vec<String> = changed
                .iter()
                .filter(|row| due(row.is.as_ref(), by) > due(row.was.as_ref(), by))
                .take(NAMED)
                .map(|row| plainly(&row.file))
                .collect();
            return Err(format!(
                "the rows it changes there hold {lands} lines due on {by} or later where \
                 main holds {stood}, more in {}",
                later.join(", ")
            ));
        }
    }
    Ok((was, is))
}

/// The rows of the list at `folder` that differ between `main` and
/// the tree `lands` in the repository at `repo`, each read at both.
/// The folder is named from the top of the tree, since `ready` may
/// be asked from a folder under it, where a path named plainly
/// matches nothing and every head would go by.
fn changed_in(
    repo: &Path,
    (main, lands): (&str, &str),
    (folder, dated): (&str, bool),
) -> Result<Vec<Changed>, String> {
    // A folder made a link reads to git as every row gone, while what
    // reads the list would follow the link to rows nothing weighed.
    let plain = folder.trim_end_matches('/');
    let kind = crate::said_at(repo, &["ls-tree", "--full-tree", lands, "--", plain])?;
    if !kind.is_empty() && !kind.starts_with("040000 ") {
        return Err(format!("{plain} as the head lands is no folder"));
    }
    let top = format!(":(top){folder}");
    let asked = ["diff", "--name-only", "--no-renames", "-z", main, lands];
    let said = crate::said_at(repo, &[&asked[..], &["--", &top]].concat())?;
    let row_at = |rev: &str, side: &str, file: &str| {
        let text = text_at(repo, rev, file)?;
        if text.trim().is_empty() {
            return Ok(None);
        }
        read(&text, dated).map(Some).ok_or_else(|| {
            format!(
                "{} {side} is no row as its list writes one, a file's name and what \
                 it holds in digits",
                plainly(file)
            )
        })
    };
    said.split('\0')
        .filter(|file| file.ends_with(ROW))
        .map(|file| {
            Ok(Changed {
                file: file.to_owned(),
                was: row_at(main, "on main", file)?,
                is: row_at(lands, "as the head lands", file)?,
            })
        })
        .collect()
}

/// Whether the lists that only shrink let `commit` merge into `main`,
/// by what git holds in the repository at `repo`: what is told where
/// the rows that change as it lands hold no more than main's, nothing
/// where none changes, and the refusal where they hold more, a line
/// is due later, a row couldn't be read or git can't merge the head
/// into main. Each list that refuses or couldn't be read is said, so
/// a head that owes both hears of both in one ask.
///
/// Git is asked whether the lists differ between main and the head,
/// and no list of the head's files handed on is believed: such a list
/// is read from one commit the head left main at, and a head that
/// meets main at two could set a row back up that the list never
/// names.
pub fn here(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    let head = short(commit);
    let tops = LISTS.map(|(folder, _)| format!(":(top){folder}"));
    let asked = ["diff", "--name-only", "-z", main, commit, "--"];
    let apart = crate::said_at(
        repo,
        &[&asked[..], &tops.each_ref().map(String::as_str)].concat(),
    )
    .map_err(|why| {
        format!(
            "whether {head} moves a list that only shrinks wasn't read, so no rise of \
             its rows is found or ruled out: {why}"
        )
    })?;
    if apart.is_empty() {
        return Ok(None);
    }
    let no = |folder: &str, why: &str| {
        format!(
            "{head} moves {folder}, a list that only shrinks, and {why}; take the line \
             out in place of raising its row or moving its day, and a rise that is \
             meant lands by the lists' keeper's hand alone"
        )
    };
    let unread = |what: &str, why: &str| {
        format!(
            "{head} and main differ in a list that only shrinks and it wasn't weighed, \
             so no rise of its rows is found or ruled out: {what}: {why}"
        )
    };
    let lands = crate::ready::which::merge_of(repo, main, commit)
        .map_err(|why| unread("what it lands as wasn't made", &why))?
        .ok_or_else(|| {
            unread(
                "what it lands as",
                "git can't merge it into main as it stands, so take main in",
            )
        })?;
    let (mut told, mut owed) = (Vec::new(), Vec::new());
    for (folder, dated) in LISTS {
        let changed = match changed_in(repo, (main, &lands), (folder, dated)) {
            Ok(changed) if changed.is_empty() => continue,
            Ok(changed) => changed,
            Err(why) => {
                owed.push(unread(folder, &why));
                continue;
            }
        };
        match held(&changed) {
            Ok((was, is)) => told.push(format!(
                "the rows that change in {folder} as it lands, {} in all, hold {is} \
                 lines where main holds {was}",
                changed.len()
            )),
            Err(why) => owed.push(no(folder, &why)),
        }
    }
    if !owed.is_empty() {
        return Err(owed.join("; and "));
    }
    Ok((!told.is_empty()).then(|| {
        format!(
            "{head} leaves each list that only shrinks holding no more: {}",
            told.join(", and ")
        )
    }))
}

#[cfg(test)]
mod edges;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{git_in, scratch};

    /// A row's file main holds `was` lines in and the head `is`, a
    /// day beside each where the list is dated.
    fn changed(file: &str, was: Option<(u64, &str)>, is: Option<(u64, &str)>) -> Changed {
        let row = |(lines, by): (u64, &str)| Row {
            lines,
            by: (!by.is_empty()).then(|| by.to_owned()),
        };
        Changed {
            file: file.to_owned(),
            was: was.map(row),
            is: is.map(row),
        }
    }

    #[test]
    fn a_row_is_read_as_its_list_writes_it_and_no_other_way() {
        let dated = "{\n  \"a/b.json\" = {\n    by = \"2026-12-27\";\n    \
                     head = \"Read; = \\\"It\\\"\";\n    lines = 2;\n  };\n}\n";
        let read_as = [
            read("{ \"a/b.ts\" = 14; }\n", false).map(|row| (row.lines, row.by)),
            read(dated, true).map(|row| (row.lines, row.by)),
        ];
        assert_eq!(
            read_as,
            [Some((14, None)), Some((2, Some("2026-12-27".to_owned())))],
            "a row as each list writes one wasn't read for its lines and its day"
        );
        let others = [
            ("{ \"a\" = 7 + 7; }", false),
            ("{ \"a\" = 1; \"b\" = 2; }", false),
            ("{ \"a\" = 1; } // { \"a\" = 9; }", false),
            ("{ \"${a}\" = 1; }", false),
            ("{ \"a\" = builtins.length [ ]; }", false),
            ("{ \"a\" = 2; }", true),
            (
                "{ \"a\" = { by = \"27 December\"; head = \"h\"; lines = 2; }; }",
                true,
            ),
            ("{ \"a\" = { by = \"2026-12-27\"; head = \"h\"; }; }", true),
            ("{ \"a\" = { head = \"h\"; lines = 2; }; }", true),
            (
                "{ \"a\" = { by = \"2026-12-2x\"; head = \"h\"; lines = 2; }; }",
                true,
            ),
            ("{ \"a\\\" = 1; }", false),
            (
                "{ \"a\" = { by = \"2026-12-27\"; lines = 1; more = 2; }; }",
                true,
            ),
        ];
        let read_wrongly: Vec<&str> = others
            .into_iter()
            .filter(|(text, dated)| read(text, *dated).is_some())
            .map(|(text, _)| text)
            .collect();
        assert!(
            read_wrongly.is_empty(),
            "a row written another way than one name and its count was read as a row, so \
             a count could be misread and a rise let by: {read_wrongly:?}"
        );
    }

    #[test]
    fn rows_that_hold_more_together_are_refused_and_a_row_that_moves_goes_by() {
        let moved = [
            changed("old+place.rs.nix", Some((3, "")), None),
            changed("new+place.rs.nix", None, Some((3, ""))),
        ];
        let lowered = [changed("a.nix", Some((3, "")), Some((2, "")))];
        let raised = [
            changed("a.nix", Some((3, "")), Some((2, ""))),
            changed("b.nix", Some((1, "")), Some((3, ""))),
        ];
        let laid = [changed("c.nix", None, Some((1, "")))];
        assert_eq!(
            [held(&moved), held(&lowered)],
            [Ok((3, 3)), Ok((3, 2))],
            "a row that moved with its lines unchanged, or one lowered, was refused"
        );
        let refused = [held(&raised), held(&laid)];
        assert!(
            refused[0]
                .as_ref()
                .is_err_and(|why| why.contains("hold 5 lines where main holds 4, more in b.nix"))
                && refused[1]
                    .as_ref()
                    .is_err_and(|why| why.contains("hold 1 lines where main holds 0")),
            "rows that hold more lines together than main holds in them weren't refused \
             with the row that rose named: {refused:?}"
        );
    }

    #[test]
    fn a_line_due_later_is_refused_and_a_day_kept_or_moved_earlier_goes_by() {
        let kept = [
            changed("a.nix", Some((2, "2026-12-27")), Some((1, "2026-12-27"))),
            changed("b.nix", Some((2, "2026-12-20")), Some((2, "2026-12-19"))),
        ];
        let moved = [
            changed("old.nix", Some((2, "2026-12-27")), None),
            changed("new.nix", None, Some((2, "2026-12-27"))),
        ];
        let lent_a_line = [
            changed("old.nix", Some((1, "2026-12-20")), None),
            changed("low.nix", Some((2, "2026-12-25")), Some((1, "2026-12-25"))),
            changed("new.nix", None, Some((1, "2026-12-25"))),
        ];
        assert_eq!(
            [held(&kept), held(&moved), held(&lent_a_line)],
            [Ok((4, 3)), Ok((2, 2)), Ok((3, 2))],
            "a day kept, one moved earlier, a row that moved with its day, or a row come \
             with the one line and the day a row lowered by a line gave up was refused"
        );
        let later = [changed(
            "a.nix",
            Some((2, "2026-12-27")),
            Some((1, "2026-12-28")),
        )];
        let past_the_latest = [
            changed("old.nix", Some((2, "2026-12-20")), None),
            changed("new.nix", None, Some((2, "2026-12-27"))),
        ];
        let lent_two = [
            changed("old.nix", Some((1, "2026-12-20")), None),
            changed("low.nix", Some((2, "2026-12-25")), Some((1, "2026-12-25"))),
            changed("new.nix", None, Some((2, "2026-12-25"))),
        ];
        let raised_late = [
            changed("a.nix", Some((1, "2026-12-30")), Some((2, "2026-12-30"))),
            changed("b.nix", Some((3, "2026-12-20")), Some((2, "2026-12-20"))),
        ];
        let lent_by_words = [
            changed("old.nix", Some((2, "2026-12-20")), None),
            changed("said.nix", Some((2, "2026-12-30")), Some((2, "2026-12-30"))),
            changed("new.nix", None, Some((2, "2026-12-27"))),
        ];
        let refused = [
            held(&later),
            held(&past_the_latest),
            held(&lent_two),
            held(&lent_by_words),
            held(&raised_late),
        ];
        let wanted = [
            "hold 1 lines due on 2026-12-28 or later where main holds 0, more in a.nix",
            "hold 2 lines due on 2026-12-27 or later where main holds 0, more in new.nix",
            "hold 3 lines due on 2026-12-25 or later where main holds 2, more in new.nix",
            "hold 4 lines due on 2026-12-27 or later where main holds 2, more in new.nix",
            "hold 2 lines due on 2026-12-30 or later where main holds 1, more in a.nix",
        ];
        let missed: Vec<_> = refused
            .iter()
            .zip(wanted)
            .filter(|(said, wanted)| !said.as_ref().is_err_and(|why| why.contains(wanted)))
            .collect();
        assert!(
            missed.is_empty(),
            "a day moved later, a row come with a later day than the one that went, a \
             row lowered by a line lending its day to two, a reworded later row lending \
             its day, or a late row raised as an early one fell wasn't refused with the \
             day and the row named: {missed:?}"
        );
    }

    /// Lays `text` as `file` in the tree at `repo`, or takes the file
    /// out where `text` is nothing, and gives the commit that makes.
    pub(super) fn lay(repo: &Path, file: &str, text: &str) -> String {
        let path = repo.join(file);
        if text.is_empty() {
            std::fs::remove_file(&path).unwrap();
        } else {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
        }
        git_in(repo, &["add", "-A"]);
        git_in(repo, &["commit", "-qm", "rows"]);
        git_in(repo, &["rev-parse", "HEAD"])
    }

    /// A dated row as its list writes one, its day, head and count a
    /// line each, so git merges an edit to one beside an edit to
    /// another.
    fn dated_row(by: &str, lines: u64) -> String {
        format!(
            "{{\n  \"a/b.ts\" = {{\n    by = \"{by}\";\n    head = \"h\";\n    \
             lines = {lines};\n  }};\n}}\n"
        )
    }

    /// A repository holding a row of two lines, one of two more, a
    /// dated row of two and the plain list's note, with the commit
    /// the heads leave main at, and main, which lowers the first row
    /// and the dated one by a line each after.
    pub(super) fn stood(name: &str) -> (std::path::PathBuf, String, String) {
        let repo = scratch(name);
        let (plain, dated) = (LISTS[0].0, LISTS[1].0);
        let (row, late) = (format!("{plain}a+b.ts.nix"), format!("{dated}a+b.ts.nix"));
        lay(&repo, &row, "{ \"a/b.ts\" = 2; }\n");
        lay(&repo, &format!("{plain}e.ts.nix"), "{ \"e.ts\" = 2; }\n");
        lay(&repo, &late, &dated_row("2026-12-20", 2));
        let left = lay(&repo, &format!("{plain}README.md"), "The rows.\n");
        lay(&repo, &row, "{ \"a/b.ts\" = 1; }\n");
        let main = lay(&repo, &late, &dated_row("2026-12-20", 1));
        git_in(&repo, &["checkout", "-q", &left]);
        (repo, left, main)
    }

    #[test]
    fn the_rows_that_change_as_a_head_lands_are_held_to_what_main_holds() {
        let (repo, left, main) = stood("rows-sums");
        let plain = LISTS[0].0;
        let (row, other) = (format!("{plain}a+b.ts.nix"), format!("{plain}e.ts.nix"));
        let (come, renamed) = (format!("{plain}c.ts.nix"), format!("{plain}f.ts.nix"));
        let laid = lay(&repo, &come, "{ \"c.ts\" = 1; }\n");
        // The head lowers a row as main already did, and would spend
        // that on the row it laid.
        let replayed = lay(&repo, &row, "{ \"a/b.ts\" = 1; }\n");
        git_in(&repo, &["checkout", "-q", &left]);
        git_in(&repo, &["mv", &other, &renamed]);
        let moved = lay(
            &repo,
            &format!("{plain}README.md"),
            "The rows, said again.\n",
        );
        // A head that owes both lists: a row come to the plain one
        // and the dated row's day moved later.
        git_in(&repo, &["checkout", "-q", &left]);
        lay(&repo, &come, "{ \"c.ts\" = 1; }\n");
        let late = format!("{}a+b.ts.nix", LISTS[1].0);
        let both = lay(&repo, &late, &dated_row("2026-12-21", 2));
        let said = [
            here(&repo, &laid, &main),
            here(&repo.join(plain), &laid, &main),
            here(&repo, &replayed, &main),
            here(&repo, &moved, &main),
            here(&repo, &both, &main),
        ];
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            said[0].as_ref().is_err_and(|why| why
                .contains("hold 1 lines where main holds 0, more in")
                && why.contains("c.ts.nix")
                && why.contains("by the lists' keeper's hand alone")),
            "a head that laid a row main never had wasn't refused: {:?}",
            said[0]
        );
        assert_eq!(
            said[1], said[0],
            "asked from a folder under the top, a head that laid a row wasn't refused \
             as it is from the top"
        );
        assert!(
            said[2]
                .as_ref()
                .is_err_and(|why| why.contains("hold 1 lines where main holds 0, more in")),
            "a head that lowered a row as main already had was credited with it, and \
             its new row let by: {:?}",
            said[2]
        );
        assert!(
            said[3].as_ref().is_ok_and(|told| told
                .as_ref()
                .is_some_and(|told| told.contains("2 in all, hold 2 lines where main holds 2"))),
            "a head that moved a row with its lines unchanged, leaving alone the row \
             main lowered since, wasn't let by and told so: {:?}",
            said[3]
        );
        assert!(
            said[4].as_ref().is_err_and(|why| why.contains(LISTS[0].0)
                && why.contains("hold 1 lines where main holds 0")
                && why.contains(LISTS[1].0)
                && why.contains("due on 2026-12-21 or later")),
            "a head that raises both lists wasn't told of both in one ask: {:?}",
            said[4]
        );
    }

    #[test]
    fn a_dated_row_is_weighed_as_git_merges_it_with_mains_edit_to_it() {
        let (repo, left, main) = stood("rows-dated");
        let late = format!("{}a+b.ts.nix", LISTS[1].0);
        // Each head keeps the two lines the row held where it left
        // main and moves its day; main's lowering merges beside it.
        let later = lay(&repo, &late, &dated_row("2026-12-21", 2));
        git_in(&repo, &["checkout", "-q", &left]);
        let sooner = lay(&repo, &late, &dated_row("2026-12-19", 2));
        git_in(&repo, &["checkout", "-q", &left]);
        let clashed = lay(&repo, &late, "{ \"a/b.ts\" = 2 - 1; }\n");
        let said = [
            here(&repo, &later, &main),
            here(&repo, &sooner, &main),
            here(&repo, &clashed, &main),
        ];
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            said[0]
                .as_ref()
                .is_err_and(|why| why
                    .contains("hold 1 lines due on 2026-12-21 or later where main holds 0")),
            "a head that moved a dated row's day later wasn't refused by the one line \
             the row lands with: {:?}",
            said[0]
        );
        assert!(
            said[1].as_ref().is_ok_and(|told| told
                .as_ref()
                .is_some_and(|told| told.contains("1 in all, hold 1 lines where main holds 1"))),
            "a head that moved a day earlier on a row main lowered since was weighed \
             by its own stale count and not by the row that lands: {:?}",
            said[1]
        );
        assert!(
            said[2]
                .as_ref()
                .is_err_and(|why| why.contains("take main in")
                    && why.contains("wasn't weighed")
                    && !why.contains("take the line out")),
            "a head git can't merge into main wasn't told to take main in: {:?}",
            said[2]
        );
    }

    #[test]
    fn a_note_a_row_unread_and_a_git_that_fails_each_get_their_own_answer() {
        let (repo, left, main) = stood("rows-kinds");
        let come = format!("{}c.ts.nix", LISTS[1].0);
        let note = format!("{}README.md", LISTS[0].0);
        let unread = lay(&repo, &come, "{ \"c.ts\" = 2 - 1; }\n");
        git_in(&repo, &["checkout", "-q", &left]);
        let noted = lay(&repo, &note, "The rows, said again.\n");
        // A tree is no commit: git tells it apart from main and can't
        // merge it.
        let tree = git_in(&repo, &["rev-parse", &format!("{unread}^{{tree}}")]);
        git_in(&repo, &["checkout", "-q", &main]);
        let elsewhere = lay(&repo, "elsewhere.txt", "No row.\n");
        let said = [
            here(&repo, &unread, &main),
            here(&repo, &"0".repeat(40), &main),
            here(&repo, &noted, &main),
            here(&repo, &tree, &main),
            here(&repo, &elsewhere, &main),
        ];
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            said[0]
                .as_ref()
                .is_err_and(|why| why.contains("c.ts.nix as the head lands is no row")
                    && !why.contains("take the line out")),
            "a head whose row is written as a sum wasn't refused as unread with the \
             side that holds it named, or was told to take a line out: {:?}",
            said[0]
        );
        assert!(
            said[1]
                .as_ref()
                .is_err_and(|why| why.contains("wasn't read")
                    && !why.contains("take the line out")
                    && !why.contains("take main in")),
            "a commit git doesn't know was told as a rise judged or a clash, not as a \
             head that wasn't read: {:?}",
            said[1]
        );
        assert!(
            said[3]
                .as_ref()
                .is_err_and(|why| why.contains("what it lands as wasn't made")
                    && !why.contains("take main in")),
            "a merge git couldn't make at all was told as a clash, or as a rise \
             judged: {:?}",
            said[3]
        );
        assert_eq!(
            [&said[2], &said[4]],
            [&Ok(None), &Ok(None)],
            "a head that changes a list's note and no row, or nothing of either list, \
             was told of its rows"
        );
    }
}
