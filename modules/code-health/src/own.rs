//! The figures a repository holds itself at, read from the file it keeps
//! them in as the ref counted holds it, so the hour judges its counts by
//! the figures of the code it counted. Given only by its machine, a
//! figure is as old as the machine's last build: on 4 and 5 December a
//! change raised a figure its repository holds, with its reason, and each
//! time the hour asked a folder's owner about the count, held against the
//! figure of the copy the machine was built from, until it was built
//! again.
//!
//! The file says them as an attribute set, of the form
//!
//!     {
//!       held = {
//!         duplicated-lines = 10778;
//!       };
//!       setOn = {
//!         duplicated-lines = "2026-12-05";
//!       };
//!     }
//!
//! each figure a whole count and each day YYYY-MM-DD, a `#` opening a
//! comment: what Nix reads as a set and this reads line by line, so a
//! repository's own checks and the hour take one file.

use std::collections::BTreeMap;
use std::fs;

use jiff::civil::Date;
use terminal_kit::{Context, Exit, Failure};

use crate::hour::Judged;
use crate::measure::File;
use crate::options::{MEASURES, Repo};

/// What a repository holds itself at: the most each count may be, by its
/// measure, and the day each was set.
#[derive(Debug, Default, PartialEq)]
pub struct Own {
    pub held: BTreeMap<String, f64>,
    pub set_on: BTreeMap<String, Date>,
}

/// Which of the file's blocks a line is in.
#[derive(Clone, Copy, PartialEq)]
enum Block {
    Outside,
    Held,
    SetOn,
}

/// The figures `text` holds, and the days it sets them on; refused,
/// saying why, when a line of either block isn't `NAME = VALUE;`, a
/// figure isn't a whole count, a day isn't one in quotes, or it holds no
/// figure at all, since a file read wrongly would hold its repository to
/// nothing unsaid.
pub fn read(text: &str) -> Result<Own, String> {
    let mut own = Own::default();
    let mut block = Block::Outside;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        match (block, line) {
            (Block::Outside, "held = {") => block = Block::Held,
            (Block::Outside, "setOn = {") => block = Block::SetOn,
            (Block::Outside, _) | (_, "") => {}
            (_, "};") => block = Block::Outside,
            (inside, line) => {
                let (name, value) = line
                    .strip_suffix(';')
                    .and_then(|line| line.split_once('='))
                    .map(|(name, value)| (name.trim(), value.trim()))
                    .ok_or_else(|| format!("{line:?} isn't NAME = VALUE;"))?;
                if inside == Block::Held {
                    let figure: u32 = value.parse().map_err(|_| {
                        format!("{name} is held at {value}, which isn't a whole count")
                    })?;
                    own.held.insert(name.to_owned(), f64::from(figure));
                } else {
                    let day = value
                        .strip_prefix('"')
                        .and_then(|value| value.strip_suffix('"'))
                        .and_then(|day| Date::strptime("%Y-%m-%d", day).ok())
                        .ok_or_else(|| {
                            format!("{name} was set on {value}, which isn't \"YYYY-MM-DD\"")
                        })?;
                    own.set_on.insert(name.to_owned(), day);
                }
            }
        }
    }
    if own.held.is_empty() {
        return Err("it holds no figure in a `held = {` block".to_owned());
    }
    Ok(own)
}

/// Holds `judged` to `own`: each figure it gives a measure code-health
/// reads takes the place of its machine's, with its day where it gives
/// one. Answers the names it holds that are no measure's, which hold
/// nothing.
pub fn hold(judged: &mut Judged, own: &Own) -> Vec<String> {
    let mut strays = Vec::new();
    for (name, figure) in &own.held {
        if !MEASURES.contains(&name.as_str()) {
            strays.push(name.clone());
            continue;
        }
        if let Some(day) = own.set_on.get(name) {
            judged.set_on.insert(name.clone(), *day);
        }
        judged.targets.insert(name.clone(), *figure);
    }
    strays
}

/// The figures `repo` holds itself at, from the file its `--held-in`
/// names among `files`, those read at its ref, by their paths as its
/// measures say them; none where it names no file, and why not where the
/// file isn't there or can't be read.
pub fn of(repo: &Repo, files: &[File]) -> Option<Result<Own, String>> {
    let path = repo.held_in.as_deref()?;
    let file = files.iter().find(|file| file.path == path);
    Some(
        file.ok_or_else(|| "no file a measure reads is at that path".to_owned())
            .and_then(|file| read(&file.text)),
    )
}

/// What each of `repos` is judged by, and what to warn of: its machine's
/// targets, held to its own figures in `theirs` where they were read. A
/// repository whose file couldn't be read stays held to its machine's
/// figures rather than to none, which is warned of, as is each name of
/// theirs that's no measure's.
pub fn judged(
    repos: BTreeMap<String, Repo>,
    theirs: &BTreeMap<String, Result<Own, String>>,
) -> (BTreeMap<String, Judged>, Vec<String>) {
    let mut cautions = Vec::new();
    let judged = repos
        .into_iter()
        .map(|(name, repo)| {
            let mut judged = repo.judged;
            match theirs.get(&name) {
                Some(Ok(own)) => cautions.extend(hold(&mut judged, own).iter().map(|stray| {
                    format!(
                        "{name} holds itself at a figure for {stray}, which isn't a measure, \
                         so it holds nothing"
                    )
                })),
                Some(Err(why)) => cautions.push(format!(
                    "{name}'s own figures in {} at {} left out, so it's held to its \
                     machine's: {why}",
                    repo.held_in.as_deref().unwrap_or_default(),
                    repo.reference
                )),
                None => {}
            }
            (name, judged)
        })
        .collect();
    (judged, cautions)
}

/// `code-health own FILE`: the figures `file` holds, one a line as
/// `MEASURE=FIGURE DAY`, the day left off where it sets none, so a
/// repository's checks can see the hour reads its file as its own tools
/// do.
pub fn said(context: &Context, file: &str) -> Result<(), Failure> {
    let text = fs::read_to_string(file).map_err(|why| {
        Failure::new(Exit::NotFound, "the file couldn't be read").because(format!("{file}: {why}"))
    })?;
    let own = read(&text).map_err(|why| {
        Failure::new(Exit::Refused, "the file's figures can't be read").because(why)
    })?;
    let lines: Vec<String> = own
        .held
        .iter()
        .map(|(measure, figure)| {
            let day = own
                .set_on
                .get(measure)
                .map_or_else(String::new, |day| format!(" {day}"));
            format!("{measure}={figure}{day}")
        })
        .collect();
    // Said as lines, each ended.
    let mut lines = lines.join("\n");
    lines.push('\n');
    context.say(&lines).map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure;

    fn day(year: i16, month: i8, day: i8) -> Date {
        jiff::civil::date(year, month, day)
    }

    /// A file as a repository keeps it: reasons above, two blocks, a
    /// comment after a figure and a blank line among them.
    const KEPT: &str = "# Raised by 18 for two crates' package.nix.\n\
                        # `held` is the most each may count.\n\
                        {\n  held = {\n    duplicated-lines = 10778;\n\n    \
                        suppressions = 564; # 30 November's\n  };\n  setOn = {\n    \
                        duplicated-lines = \"2026-12-05\";\n  };\n}\n";

    #[test]
    fn a_kept_file_gives_each_figure_and_the_day_it_was_set() {
        let own = read(KEPT).expect("a file as a repository keeps it was refused");
        assert_eq!(
            own.held,
            BTreeMap::from([
                ("duplicated-lines".to_owned(), 10778.0),
                ("suppressions".to_owned(), 564.0),
            ]),
            "a figure was lost, or a comment or blank line read as one"
        );
        assert_eq!(
            own.set_on,
            BTreeMap::from([("duplicated-lines".to_owned(), day(2026, 12, 5))]),
            "a day was lost, or one given a figure with none"
        );
    }

    #[test]
    fn a_file_it_would_misread_is_refused_saying_why() {
        let held = |line: &str| format!("{{\n  held = {{\n    {line}\n  }};\n}}\n");
        let set_on = |line: &str| {
            format!("{{\n  held = {{\n    a = 1;\n  }};\n  setOn = {{\n    {line}\n  }};\n}}\n")
        };
        for (text, why) in [
            (held("suppressions = 5.5;"), "isn't a whole count"),
            (held("suppressions = many;"), "isn't a whole count"),
            (held("suppressions = -1;"), "isn't a whole count"),
            (held("suppressions = 564"), "isn't NAME = VALUE;"),
            (held("inherit suppressions;"), "isn't NAME = VALUE;"),
            (set_on("a = 2026-12-05;"), "isn't \"YYYY-MM-DD\""),
            (set_on("a = \"5 December\";"), "isn't \"YYYY-MM-DD\""),
            (set_on("a = \"2026-02-30\";"), "isn't \"YYYY-MM-DD\""),
            ("{\n  held = {\n  };\n}\n".to_owned(), "holds no figure"),
            ("{ }\n".to_owned(), "holds no figure"),
            (String::new(), "holds no figure"),
        ] {
            let Err(refused) = read(&text) else {
                panic!("{text:?} was taken");
            };
            assert!(
                refused.contains(why),
                "{text:?} was refused as {refused:?}, not for what {why:?} says"
            );
        }
    }

    /// A repository read at `main` that says its own figures in `held_in`,
    /// its machine holding its repeated lines at `machines`.
    fn repo(held_in: Option<&str>, machines: f64) -> Repo {
        let mut repo = Repo {
            reference: "main".to_owned(),
            held_in: held_in.map(str::to_owned),
            ..Repo::default()
        };
        repo.judged
            .targets
            .insert("duplicated-lines".to_owned(), machines);
        repo
    }

    #[test]
    fn a_repository_is_read_from_the_file_it_names_among_those_its_ref_holds() {
        let files = [
            measure::file(
                "rules/other.nix",
                "{\n  held = {\n    suppressions = 1;\n  };\n}\n",
            ),
            measure::file("rules/held.nix", KEPT),
            measure::file(
                "rules/torn.nix",
                "{\n  held = {\n    suppressions = some;\n",
            ),
        ];
        assert_eq!(
            of(&repo(None, 10770.0), &files),
            None,
            "a repository naming no file was read from one"
        );
        assert_eq!(
            of(&repo(Some("rules/held.nix"), 10770.0), &files),
            Some(read(KEPT)),
            "a repository wasn't read from the file it names, by its whole path"
        );
        for (path, why) in [
            ("rules/torn.nix", "isn't a whole count"),
            ("held.nix", "no file a measure reads is at that path"),
        ] {
            let Some(Err(refused)) = of(&repo(Some(path), 10770.0), &files) else {
                panic!("{path} gave figures, or was taken as naming no file");
            };
            assert!(
                refused.contains(why),
                "{path} was refused as {refused:?}, not for what {why:?} says"
            );
        }
    }

    #[test]
    fn each_repository_is_judged_by_its_own_figures_or_warned_of_and_left_to_its_machines() {
        let repos = BTreeMap::from([
            ("core".to_owned(), repo(Some("rules/held.nix"), 10770.0)),
            ("dots".to_owned(), repo(None, 12.0)),
            ("torn".to_owned(), repo(Some("rules/torn.nix"), 30.0)),
            ("unread".to_owned(), repo(Some("rules/held.nix"), 40.0)),
        ]);
        let mut cores = read(KEPT).expect("a file as a repository keeps it was refused");
        cores.held.insert("made-up-count".to_owned(), 3.0);
        let theirs = BTreeMap::from([
            ("core".to_owned(), Ok(cores)),
            ("torn".to_owned(), Err("suppressions is torn".to_owned())),
        ]);
        let (judged, cautions) = judged(repos, &theirs);
        let lines = |name: &str| judged[name].targets.get("duplicated-lines").copied();
        assert_eq!(
            ["core", "dots", "torn", "unread"].map(lines),
            [Some(10778.0), Some(12.0), Some(30.0), Some(40.0)],
            "a repository wasn't held to its own figure, or one with none read, or \
             none it could be read from, lost its machine's"
        );
        assert_eq!(
            judged["core"].set_on.get("duplicated-lines"),
            Some(&day(2026, 12, 5)),
            "a repository's own figure came without the day it was set"
        );
        assert_eq!(
            cautions,
            [
                "core holds itself at a figure for made-up-count, which isn't a measure, so \
                 it holds nothing",
                "torn's own figures in rules/torn.nix at main left out, so it's held to its \
                 machine's: suppressions is torn",
            ],
            "a name that's no measure's, or a file that couldn't be read, wasn't warned \
             of with its repository, file and ref, or something else was"
        );
    }

    #[test]
    fn a_repository_is_held_to_its_own_figure_and_day_ahead_of_its_machines() {
        let mut judged = Judged::default();
        judged
            .targets
            .insert("duplicated-lines".to_owned(), 10770.0);
        judged.targets.insert("long-files".to_owned(), 96.0);
        judged
            .set_on
            .insert("duplicated-lines".to_owned(), day(2026, 12, 4));
        judged
            .set_on
            .insert("suppressions".to_owned(), day(2026, 11, 30));
        let mut own = read(KEPT).expect("a file as a repository keeps it was refused");
        own.held.insert("made-up-count".to_owned(), 3.0);
        let strays = hold(&mut judged, &own);
        assert_eq!(
            judged.targets,
            BTreeMap::from([
                ("duplicated-lines".to_owned(), 10778.0),
                ("long-files".to_owned(), 96.0),
                ("suppressions".to_owned(), 564.0),
            ]),
            "its own figure didn't take its machine's place, one its machine gave no \
             target wasn't held, one it doesn't hold itself lost its target, or a name \
             that's no measure's was held"
        );
        assert_eq!(
            judged.set_on,
            BTreeMap::from([
                ("duplicated-lines".to_owned(), day(2026, 12, 5)),
                ("suppressions".to_owned(), day(2026, 11, 30)),
            ]),
            "its own day didn't take its machine's place, or a figure it gives no day \
             lost its machine's"
        );
        assert_eq!(
            strays,
            ["made-up-count"],
            "a name that's no measure's wasn't answered"
        );
    }
}
