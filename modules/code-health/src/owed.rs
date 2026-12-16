//! What a machine repository still owes core, counted from the waiting
//! lists of the two rules core gives it for that (tests/rules): the
//! modules that wait to say what of their owner's they hold, or that a
//! reader found any machine could use, with the lines in them, and the
//! lines of Nix that read inside core by a path where it gives no
//! output. Each rule fails a list that holds more or less than the tree
//! does, so a list read at a merged ref is the count, and nothing here
//! judges a module again. A list is a folder named for its rule, a file
//! an entry (tests/rules/waiting.nix), found wherever the repository
//! keeps it; a repository keeping none has no figure, rather than a
//! nought that would say it owes nothing. An entry's path is said from
//! the top of the tree its rule judged, which nothing here is told, so
//! it is taken for the folder its list lies in, or the nearest above
//! it, that holds the path, and named from the top of what was read.
//!
//! An entry is read as text, where its rule evaluates it, so one
//! written any other way than `{ "name" = held; }` can't be read here:
//! it is counted all the same, as one module or one line named for its
//! own file and said unread, so no figure falls by an entry being
//! respelt. A waiting file is named once for each of its lines, so the
//! hour lays a file whose count rises to its folder's owner; a module
//! that only grows is one name both days, and its rise is the
//! measure's owner's to ask of.

use std::collections::BTreeMap;

use crate::measure::{File, extension};

/// The folder of the modules that wait, as every-module-says-whose-it-is
/// reads it: each entry a module's path and the points it waits on.
pub const MODULES_WAITING: &str = "every-module-says-whose-it-is-waiting";
/// The folder of the files that read inside core, as
/// core-is-read-by-its-outputs reads it: each entry a file's path and
/// how many of its lines do.
pub const PATHS_WAITING: &str = "core-is-read-by-its-outputs-waiting";

/// What a repository's waiting modules come to, each named as its
/// folder from the top of what was read, with a slash after it, so the
/// hour lays it to the owner of the folder it is (hour.rs).
#[derive(Debug, Default, PartialEq)]
pub struct Modules {
    /// Each module that waits, with the points it waits on.
    pub waiting: Vec<String>,
    /// Each of them with the lines read in it, the most first.
    pub lines: Vec<String>,
    /// The lines read in them all.
    pub total: usize,
}

/// The modules that wait in `files`, with the lines of the files read
/// under each, or none where the repository keeps no list of them.
pub fn modules(files: &[File]) -> Option<Modules> {
    let entries = entries(files, MODULES_WAITING)?;
    let mut waiting = Vec::new();
    let mut weighed: Vec<(usize, String)> = Vec::new();
    for said in placed(files, &entries) {
        let (module, points) = match said {
            Ok(read) => read,
            Err(file) => {
                waiting.push(format!("{file}: unread"));
                continue;
            }
        };
        let said: Vec<&str> = points.split('"').skip(1).step_by(2).collect();
        waiting.push(format!("{module}/: {}", said.join(", ")));
        let under = format!("{module}/");
        let lines = files
            .iter()
            .filter(|file| file.path.starts_with(&under))
            .map(|file| file.text.lines().count())
            .sum();
        weighed.push((lines, module));
    }
    waiting.sort_unstable();
    weighed.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Some(Modules {
        waiting,
        total: weighed.iter().map(|(lines, _)| lines).sum(),
        lines: weighed
            .into_iter()
            .map(|(lines, module)| format!("{module}/: {lines} lines"))
            .collect(),
    })
}

/// Each file that reads inside core by a path, named once for each of
/// its lines that do, and the lines in all, or none where the
/// repository keeps no list of them. An entry whose count isn't a
/// plain number counts as one line, since the rule lets none wait with
/// fewer, and is said unread.
pub fn paths(files: &[File]) -> Option<(Vec<String>, usize)> {
    let entries = entries(files, PATHS_WAITING)?;
    let mut counted: Vec<(String, Option<usize>)> = placed(files, &entries)
        .into_iter()
        .map(|said| match said {
            Ok((file, count)) => {
                let count = count.trim();
                let plain = !count.is_empty() && count.bytes().all(|byte| byte.is_ascii_digit());
                (file, plain.then(|| count.parse().ok()).flatten())
            }
            Err(file) => (file.to_owned(), None),
        })
        .collect();
    counted.sort_unstable();
    let total = counted.iter().map(|(_, lines)| lines.unwrap_or(1)).sum();
    let named = counted
        .into_iter()
        .flat_map(|(file, lines)| match lines {
            Some(lines) => (1..=lines)
                .map(|line| format!("{file}: {line} of {lines}"))
                .collect(),
            None => vec![format!("{file}: unread")],
        })
        .collect();
    Some((named, total))
}

/// The entries of the waiting list `folder` names, each as the folder
/// its list lies in, with a slash after it unless it's the top, the
/// entry's own file and its text; none where no file lies in such a
/// folder. Only the folder's own .nix files are entries, as
/// waiting.nix reads it.
fn entries<'a>(files: &'a [File], folder: &str) -> Option<Vec<(&'a str, &'a str, &'a str)>> {
    let mut kept = false;
    let mut entries = Vec::new();
    for file in files {
        let Some((before, name)) = file.path.rsplit_once('/') else {
            continue;
        };
        let (top, last) = before
            .rsplit_once('/')
            .map_or(("", before), |(top, last)| (&file.path[..=top.len()], last));
        if last == folder {
            kept = true;
            if extension(name) == "nix" {
                entries.push((top, file.path.as_str(), file.text.as_str()));
            }
        }
    }
    kept.then_some(entries)
}

/// What an entry says: the path it names and what it holds for it, or
/// the entry's own file where its text can't be read.
type Said<'a> = Result<(String, String), &'a str>;

/// Each entry read, as the path it names, said from the top of what was
/// read, and what it holds for it, or the entry's own file where its
/// text can't be read. A path nothing above its list holds, as a module
/// that's gone, is said from where another entry of its list was found,
/// or from the top where none was.
fn placed<'a>(files: &[File], entries: &[(&'a str, &'a str, &'a str)]) -> Vec<Said<'a>> {
    let read: Vec<(&str, Said)> = entries
        .iter()
        .map(|(top, file, text)| (*top, entry(text).ok_or(*file)))
        .collect();
    let found: Vec<Option<&str>> = read
        .iter()
        .map(|(top, said)| {
            let (name, _) = said.as_ref().ok()?;
            said_from(files, top, name)
        })
        .collect();
    read.iter()
        .zip(&found)
        .map(|((top, said), from)| {
            let (name, held) = said.as_ref().map_err(|file| *file)?;
            let beside = || {
                let others = read.iter().zip(&found);
                others
                    .filter(|((other, _), _)| other == top)
                    .find_map(|(_, from)| *from)
            };
            let from = from.or_else(beside).unwrap_or("");
            Ok((format!("{from}{name}"), held.clone()))
        })
        .collect()
}

/// What an entry's file names and what it holds for it, as `{ "name" =
/// held; }` gives them, the lines that are comments passed over and
/// nothing read past the semicolon, where a note may follow.
fn entry(text: &str) -> Option<(String, String)> {
    let said: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .collect();
    let said = said.join(" ");
    let (name, held) = said.split_once('=')?;
    let name = name.trim().trim_start_matches('{').trim().trim_matches('"');
    let held = held.split(';').next().unwrap_or(held);
    (!name.is_empty()).then(|| (name.to_owned(), held.to_owned()))
}

/// The folder `path` is said from, with a slash after it unless it's
/// the top: the folder a list lies in, `top`, or the nearest above it
/// under which `path` is a file read or holds one, since a list lies
/// some folders down from the top its paths are said from; none where
/// no folder above the list holds it.
fn said_from<'a>(files: &[File], top: &'a str, path: &str) -> Option<&'a str> {
    let mut top = top;
    loop {
        let whole = format!("{top}{path}");
        let under = format!("{whole}/");
        let held = |file: &File| file.path == whole || file.path.starts_with(&under);
        if files.iter().any(held) {
            return Some(top);
        }
        if top.is_empty() {
            return None;
        }
        // The folder above, its slash kept, or the top.
        top = top[..top.len() - 1].rfind('/').map_or("", |at| &top[..=at]);
    }
}

/// Every figure of a repository's waiting lists, by measure, each with
/// what it counted, for `measure` to put; a list the repository doesn't
/// keep gives none of its figures.
pub fn figures(files: &[File]) -> BTreeMap<&'static str, (Vec<String>, usize)> {
    let mut figures = BTreeMap::new();
    if let Some(modules) = modules(files) {
        let count = modules.waiting.len();
        figures.insert("modules-for-core", (modules.waiting, count));
        figures.insert("module-lines-for-core", (modules.lines, modules.total));
    }
    if let Some((named, total)) = paths(files) {
        figures.insert("paths-into-core", (named, total));
    }
    figures
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::file;

    /// A zone two folders down, its lists in a folder of their own, and a
    /// module of one of its modules' names at the top, which no list of
    /// the zone's judges.
    fn zone(lists: &[(&str, &str)]) -> Vec<File> {
        let mut files = vec![
            file("modules/prompt/home.nix", "{ }\n{ }\n{ }\n{ }\n"),
            file("home/zone/modules/prompt/home.nix", "# A prompt.\n{ }\n"),
            file("home/zone/modules/prompt/README.md", "A prompt.\n"),
            file("home/zone/modules/backup/src/main.rs", "fn main() {\n}\n\n"),
            file("home/zone/modules/kept/home.nix", "{ }\n"),
            file("home/zone/modules/prompter/home.nix", "{ }\n{ }\n"),
        ];
        files.extend(
            lists
                .iter()
                .map(|(path, text)| file(&format!("home/zone/waiting/{path}"), text)),
        );
        files
    }

    #[test]
    fn each_module_that_waits_is_counted_with_the_lines_read_in_it() {
        let says = "# Any shell could use it.\n{ \"modules/prompt\" = [ \"says\" ]; }\n";
        let holds = "{\n  \"modules/backup\" = [\n    \"holds\"\n    \"says\"\n  ];\n}\n";
        let files = zone(&[
            (
                "every-module-says-whose-it-is-waiting/README.md",
                "What waits.\n",
            ),
            (
                "every-module-says-whose-it-is-waiting/modules+prompt.nix",
                says,
            ),
            (
                "every-module-says-whose-it-is-waiting/modules+backup.nix",
                holds,
            ),
            ("every-module-says-whose-it-is-waiting/old/kept.nix", says),
            ("other-waiting/modules+kept.nix", says),
            // Its rule evaluates this to a module that waits; read as
            // text it names none, and is counted all the same.
            (
                "every-module-says-whose-it-is-waiting/modules+kept.nix",
                "builtins.fromJSON ''{\"modules/kept\":[\"says\"]}''\n",
            ),
        ]);
        let unread = "home/zone/waiting/every-module-says-whose-it-is-waiting/modules+kept.nix";
        let counted = figures(&files);
        assert_eq!(
            (
                counted["modules-for-core"].1,
                counted["module-lines-for-core"].1
            ),
            (3, 6),
            "the modules that wait and the lines in them were given each other's names"
        );
        assert_eq!(
            modules(&files),
            Some(Modules {
                waiting: vec![
                    "home/zone/modules/backup/: holds, says".to_owned(),
                    "home/zone/modules/prompt/: says".to_owned(),
                    format!("{unread}: unread"),
                ],
                lines: vec![
                    "home/zone/modules/backup/: 3 lines".to_owned(),
                    "home/zone/modules/prompt/: 3 lines".to_owned(),
                ],
                total: 6,
            }),
            "a module that waits was missed, misnamed or given another's lines"
        );
    }

    #[test]
    fn a_list_at_the_repositorys_top_weighs_its_modules_from_there() {
        let files = [
            file("modules/a/home.nix", "{ }\n"),
            file("deep/modules/a/home.nix", "{ }\n{ }\n"),
            file(
                "every-module-says-whose-it-is-waiting/modules+a.nix",
                "{ \"modules/a\" = [ \"says\" ]; }\n",
            ),
        ];
        let weighed = modules(&files).expect("a list at the top wasn't read");
        assert_eq!(
            weighed.lines,
            ["modules/a/: 1 lines"],
            "a module was weighed from a folder its list doesn't judge"
        );
    }

    #[test]
    fn a_module_that_waits_and_is_gone_weighs_nothing() {
        let files = zone(&[(
            "every-module-says-whose-it-is-waiting/modules+gone.nix",
            "{ \"modules/gone\" = [ \"says\" ]; }\n",
        )]);
        let weighed = modules(&files).expect("the list wasn't read");
        assert_eq!(
            (weighed.waiting, weighed.total),
            (vec!["modules/gone/: says".to_owned()], 0),
            "a module with no files was dropped from the count or given lines"
        );
    }

    #[test]
    fn each_line_reading_inside_core_is_counted_by_its_file() {
        let files = zone(&[
            (
                "core-is-read-by-its-outputs-waiting/README.md",
                "{ \"a\" = 9; }\n",
            ),
            // A file that's gone is said from where its list's other was.
            (
                "core-is-read-by-its-outputs-waiting/zone.nix.nix",
                "{ \"zone.nix\" = 3; } # It held 12.\n",
            ),
            (
                "core-is-read-by-its-outputs-waiting/modules+prompt+home.nix.nix",
                "# Its lint reads core's shell.\n{ \"modules/prompt/home.nix\" = 2; }\n",
            ),
            // Its rule evaluates this to 3; read as text it is no plain
            // number, and counts as the one line no entry waits below.
            (
                "core-is-read-by-its-outputs-waiting/modules+kept+home.nix.nix",
                "{ \"modules/kept/home.nix\" = 1 + 2; }\n",
            ),
        ]);
        assert_eq!(
            paths(&files),
            Some((
                vec![
                    "home/zone/modules/kept/home.nix: unread".to_owned(),
                    "home/zone/modules/prompt/home.nix: 1 of 2".to_owned(),
                    "home/zone/modules/prompt/home.nix: 2 of 2".to_owned(),
                    "home/zone/zone.nix: 1 of 3".to_owned(),
                    "home/zone/zone.nix: 2 of 3".to_owned(),
                    "home/zone/zone.nix: 3 of 3".to_owned(),
                ],
                6
            )),
            "a file's lines reading inside core were missed or miscounted"
        );
    }

    #[test]
    fn a_list_holding_only_its_note_counts_nothing_and_one_not_kept_has_no_figure() {
        let emptied = zone(&[
            ("every-module-says-whose-it-is-waiting/README.md", "None.\n"),
            ("core-is-read-by-its-outputs-waiting/README.md", "None.\n"),
        ]);
        let figures = figures(&emptied);
        assert_eq!(
            figures.get("modules-for-core"),
            Some(&(vec![], 0)),
            "a list every module left wasn't counted as 0"
        );
        assert_eq!(
            figures.get("paths-into-core"),
            Some(&(vec![], 0)),
            "a list every file left wasn't counted as 0"
        );
        assert!(
            super::figures(&zone(&[])).is_empty(),
            "a repository keeping no list was given a figure"
        );
    }
}
