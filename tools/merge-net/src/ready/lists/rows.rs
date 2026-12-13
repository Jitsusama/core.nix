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
//! `ready` has both trees, so it compares, for every folder. Of the
//! rows a head changes in one list, from the commit it left main at
//! to the head, the lines they hold, summed, must not rise. A row
//! that moves with its file is one row gone and one come that holds
//! the same, and goes by. So does a line put into one listed file as
//! one is taken out of another, which the lists' own notes count a
//! wrong taken with a row that holds a count and not the lines. In
//! the dated list no day moves later either: a row that stood keeps
//! its day or takes an earlier one, and a row that comes takes a day
//! no later than the latest among the rows the head changes or takes
//! out.
//!
//! The head's own change is weighed, not what it lands as: a row main
//! lowered since the head left it is no rise of the head's, and a row
//! both moved is a conflict git refuses before `ready` is asked.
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

/// A row's file a head changes: what it held where the head left
/// main, and what it holds at the head, each none where no file is.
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
        .sum::<u64>()
}

/// The day a row holds.
fn day(row: Option<&Row>) -> Option<&str> {
    row?.by.as_deref()
}

/// Whether the rows a head `changed` in one list hold no more than
/// they held, and no day later: the lines they held and hold, or
/// what rose.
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
            "the rows it changes there hold {is} lines where they held {was}, more in {}",
            rose.join(", ")
        ));
    }
    let latest = changed.iter().filter_map(|row| day(row.was.as_ref())).max();
    for row in changed {
        let Some(by) = day(row.is.as_ref()) else {
            continue;
        };
        let bound = day(row.was.as_ref()).or(latest);
        if bound.is_none_or(|bound| by > bound) {
            return Err(format!(
                "{} takes the day {by}, later than {}",
                plainly(&row.file),
                bound.map_or_else(
                    || "any row it changes held, since it changes none that stood".to_owned(),
                    |bound| format!("{bound}, the latest it may")
                )
            ));
        }
    }
    Ok((was, is))
}

/// The rows of the list at `folder` that differ between `left` and
/// `commit` in the repository at `repo`, each read on both sides.
fn changed_in(
    repo: &Path,
    (left, commit): (&str, &str),
    (folder, dated): (&str, bool),
) -> Result<Vec<Changed>, String> {
    let asked = ["diff", "--name-only", "--no-renames", "-z", left, commit];
    let said = crate::said_at(repo, &[&asked[..], &["--", folder]].concat())?;
    let row_at = |rev: &str, file: &str| {
        let text = text_at(repo, rev, file)?;
        if text.trim().is_empty() {
            return Ok(None);
        }
        read(&text, dated).map(Some).ok_or_else(|| {
            format!(
                "{} at {} is no row as its list writes one, a file's name and what it \
                 holds in digits",
                plainly(file),
                short(rev)
            )
        })
    };
    said.split('\0')
        .filter(|file| file.ends_with(ROW))
        .map(|file| {
            Ok(Changed {
                file: file.to_owned(),
                was: row_at(left, file)?,
                is: row_at(commit, file)?,
            })
        })
        .collect()
}

/// Whether the lists that only shrink let `commit`, whose change past
/// `main` is `files`, merge, by what git holds in the repository at
/// `repo`: what is told where it changes rows and raises none,
/// nothing where it changes none, and the refusal where it raises
/// one or a row couldn't be read.
pub fn here(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
) -> Result<Option<String>, String> {
    let listed = |file: &String| LISTS.iter().any(|(folder, _)| file.starts_with(folder));
    if !files.iter().any(listed) {
        return Ok(None);
    }
    let head = short(commit);
    let no = |folder: &str, why: &str| {
        format!(
            "{head} moves {folder}, a list that only shrinks, and {why}; take the line \
             out in place of raising its row, and a rise that is meant lands by the \
             lists' keeper's hand alone"
        )
    };
    let left = crate::git_at(repo, &["merge-base", main, commit])
        .map_err(|why| no("a row", &format!("where it left main wasn't read: {why}")))?;
    let mut told = Vec::new();
    for (folder, dated) in LISTS {
        let changed = changed_in(repo, (&left, commit), (folder, dated))
            .map_err(|why| no(folder, &format!("its rows weren't read: {why}")))?;
        if changed.is_empty() {
            continue;
        }
        let (was, is) = held(&changed).map_err(|why| no(folder, &why))?;
        told.push(format!(
            "the rows it changes in {folder}, {} in all, hold {is} lines where they held \
             {was}",
            changed.len()
        ));
    }
    Ok((!told.is_empty()).then(|| {
        format!(
            "{head} raises no row of a list that only shrinks: {}",
            told.join(", and ")
        )
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{git_in, scratch};

    /// A row's file changed from `was` lines to `is`, a day beside
    /// each where the list is dated.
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
                     head = \"Read; = It\";\n    lines = 2;\n  };\n}\n";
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
                .is_err_and(|why| why.contains("hold 5 lines where they held 4, more in b.nix"))
                && refused[1]
                    .as_ref()
                    .is_err_and(|why| why.contains("hold 1 lines where they held 0")),
            "rows that hold more lines together than they held weren't refused with the \
             row that rose named: {refused:?}"
        );
    }

    #[test]
    fn a_day_moved_later_is_refused_and_one_kept_or_moved_earlier_goes_by() {
        let kept = [
            changed("a.nix", Some((2, "2026-12-27")), Some((1, "2026-12-27"))),
            changed("b.nix", Some((2, "2026-12-20")), Some((2, "2026-12-19"))),
        ];
        let moved = [
            changed("old.nix", Some((2, "2026-12-27")), None),
            changed("new.nix", None, Some((2, "2026-12-27"))),
        ];
        assert_eq!(
            [held(&kept), held(&moved)],
            [Ok((4, 3)), Ok((2, 2))],
            "a day kept, one moved earlier, or a row that moved with its day was refused"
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
        let from_nothing = [changed("new.nix", None, Some((0, "2026-12-27")))];
        let refused = [held(&later), held(&past_the_latest), held(&from_nothing)];
        assert!(
            refused[0].as_ref().is_err_and(
                |why| why.contains("a.nix takes the day 2026-12-28, later than 2026-12-27")
            ) && refused[1].as_ref().is_err_and(
                |why| why.contains("new.nix takes the day 2026-12-27, later than 2026-12-20")
            ) && refused[2]
                .as_ref()
                .is_err_and(|why| why.contains("since it changes none that stood")),
            "a day moved later, a row come with a later day than any that went, or a \
             dated row come from nothing wasn't refused: {refused:?}"
        );
    }

    /// Lays `text` as `file` in the tree at `repo`, or takes the file
    /// out where `text` is nothing, and gives the commit that makes.
    fn lay(repo: &Path, file: &str, text: &str) -> String {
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

    #[test]
    fn a_head_is_weighed_by_the_rows_git_holds_from_where_it_left_main() {
        let repo = scratch("rows-here");
        let (plain, dated) = (LISTS[0].0, LISTS[1].0);
        let row = format!("{plain}a+b.ts.nix");
        lay(&repo, &row, "{ \"a/b.ts\" = 2; }\n");
        let left = lay(&repo, &format!("{plain}README.md"), "The rows.\n");
        let change =
            |files: &[&str]| -> Vec<String> { files.iter().map(|&file| file.to_owned()).collect() };
        // Main lowers the row after the head left it, which is no
        // rise of a head that leaves the row alone.
        let main = lay(&repo, &row, "{ \"a/b.ts\" = 1; }\n");
        git_in(&repo, &["checkout", "-q", &left]);
        let other = format!("{plain}c.ts.nix");
        let laid = lay(&repo, &other, "{ \"c.ts\" = 1; }\n");
        let renamed = format!("{plain}a+d.ts.nix");
        git_in(&repo, &["mv", &row, &renamed]);
        let moves = lay(&repo, &other, "");
        let late = format!("{dated}a+b.ts.nix");
        let unread = lay(&repo, &late, "{ \"a/b.ts\" = 2 - 1; }\n");
        let note = lay(
            &repo,
            &format!("{plain}README.md"),
            "The rows, said again.\n",
        );
        let said = [
            here(&repo, &laid, &main, &change(&[&other])),
            here(&repo, &moves, &main, &change(&[&renamed])),
            here(&repo, &unread, &main, &change(&[&late])),
            here(&repo, &note, &left, &change(&["w"])),
        ];
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            said[0].as_ref().is_err_and(|why| why
                .contains("hold 1 lines where they held 0, more in")
                && why.contains("c.ts.nix")
                && why.contains("by the lists' keeper's hand alone")),
            "a head that laid a row main never had wasn't refused: {:?}",
            said[0]
        );
        assert!(
            said[1].as_ref().is_ok_and(|told| told
                .as_ref()
                .is_some_and(|told| told.contains("2 in all, hold 2 lines where they held 2"))),
            "a head that moved a row with its lines unchanged, on a main that lowered \
             the row since, wasn't let by and told so: {:?}",
            said[1]
        );
        assert!(
            said[2]
                .as_ref()
                .is_err_and(|why| why.contains("is no row as its list writes one")),
            "a head whose row is written as a sum wasn't refused as unread: {:?}",
            said[2]
        );
        assert_eq!(
            said[3],
            Ok(None),
            "a head whose change names no row was asked of the lists"
        );
    }
}
