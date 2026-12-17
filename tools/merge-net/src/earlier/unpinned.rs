//! What no pin of the plain merge reaches (`gits::plain`), so a
//! repository that holds it has no plain merge made in it.
//!
//! The plain merge names `text` as the driver for a file nothing
//! marks, and git looks a driver's name up among the ones its config
//! names before its own. So a `merge.text.driver` in any config the
//! asker's git reads was started for each file both sides moved, with
//! no limit of time, and what it wrote was read as the merge: one
//! that keeps its own side made a tree the host never makes, and a
//! yes was weighed at it. The repository's own `info/attributes` is
//! read over any source of attributes git is given, and no setting
//! turns it off: a line there starts a driver the config names, or
//! has a file merged by no line or by a union of lines.
//!
//! Until 17 December both were left to the asker, and one merge of
//! seven was guarded, the one taken into a writer's tree, by leaving
//! every tree whose git named any driver. Now each plain merge asks
//! here first, and a driver nothing can start costs nothing.
//!
//! It stands beside the merges `earlier` makes because `gits.rs`, where
//! the plain merge is built, has no line to spare.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// The key under which git's config names a program to merge text by.
const DRIVER: &str = "merge.text.driver";

/// Why no plain merge is made in the repository at `repo`, where none
/// is: its git names a program the merge would start, it marks files
/// in its own list of attributes, or neither could be read. Git is
/// asked for the key as the merge would read it, from every config
/// and each file one includes, and for where the list is, which a
/// linked tree keeps in the repository it was cut from. A list of
/// notes and empty lines marks nothing.
pub fn refused(repo: &Path) -> Result<(), String> {
    let named = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["config", "--get", DRIVER])
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    match named.status.code() {
        // Git leaves with 1 for a key no config sets.
        Some(1) => {}
        Some(0) => {
            return Err(format!(
                "this tree's git names a program to merge files by ({DRIVER}), which the \
                 plain merge would start; git config --show-origin --get {DRIVER} names \
                 the file to take it out of"
            ));
        }
        _ => {
            return Err(format!(
                "git couldn't say whether its config sets {DRIVER}: {}",
                String::from_utf8_lossy(&named.stderr).trim()
            ));
        }
    }
    let list = crate::git_at(repo, &["rev-parse", "--git-path", "info/attributes"])?;
    // What git said was read as text, so a folder whose name isn't
    // text is another folder here, and its list would read as none.
    if list.contains('\u{fffd}') {
        return Err(
            "the repository's own list of attributes has a name that isn't text".to_owned(),
        );
    }
    let list = repo.join(list);
    let lines = match fs::read(&list) {
        Ok(lines) => lines,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("reading {}: {error}", list.display())),
    };
    let marks = |line: &[u8]| {
        let line = line.trim_ascii_start();
        line.first().is_some_and(|first| *first != b'#')
    };
    if lines.split(|byte| *byte == b'\n').any(marks) {
        return Err(format!(
            "this tree's repository marks files in its own list of attributes ({}), which \
             the plain merge reads whatever it is told; a mark belongs in a .gitattributes \
             of the tree",
            list.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::refused;
    use crate::gits::{asked_tree, plain};
    use crate::tests::{commit, git_in, scratch};

    /// What a row lays in a repository: settings of its git, each a
    /// key and its value, and the lines of its own list of attributes.
    type Laid<'a> = (&'a [[&'a str; 2]], &'a str);

    // Council 000069, A, B and D: the plain merge starts a program the
    // asker's config names `text`, or one a line of the repository's
    // own list marks a file for, and that list has a file merged
    // another way. Each row's merge is built before anything is laid,
    // so it is the one the pins alone guard, and shows what the
    // refusal keeps from happening; a driver nothing reaches and a
    // list of notes refuse nothing.
    #[test]
    fn no_plain_merge_is_made_where_no_pin_keeps_a_program_or_a_mark_of_the_askers_out() {
        let seven = |first: &str, last: &str| format!("{first}\nb\nc\nd\ne\nf\n{last}\n");
        let rows: [(&str, Laid<'_>, Option<&str>); 6] = [
            (
                "unpinned-text",
                (&[["merge.text.driver", "PROGRAM"]], ""),
                Some("(merge.text.driver)"),
            ),
            // A file the tree's config includes, which a reading of
            // that config alone wouldn't follow.
            (
                "unpinned-included",
                (&[["include.path", "more"]], ""),
                Some("(merge.text.driver)"),
            ),
            (
                "unpinned-marked",
                (&[["merge.probe.driver", "PROGRAM"]], "w merge=probe\n"),
                Some("info/attributes"),
            ),
            (
                "unpinned-unmerged",
                (&[], "# by no line\nw -merge\n"),
                Some("info/attributes"),
            ),
            (
                "unpinned-other",
                (&[["merge.ours.driver", "PROGRAM"]], ""),
                None,
            ),
            ("unpinned-noted", (&[], "# a note\n\n \t# another\n"), None),
        ];
        for (name, (sets, marks), names) in rows {
            let repo = scratch(name);
            fs::write(repo.join("w"), seven("a", "g")).unwrap();
            git_in(&repo, &["add", "w"]);
            let base = commit(&repo, &seven("a", "g"));
            let main = commit(&repo, &seven("a", "G"));
            git_in(&repo, &["checkout", "-q", &base]);
            let head = commit(&repo, &seven("A", "g"));
            let trace = repo.with_extension("started");
            let program = format!("touch '{}'", trace.display());
            let mut unguarded = plain(&repo).expect("a repository with nothing laid is merged");
            for &[key, value] in sets {
                git_in(&repo, &["config", key, &value.replace("PROGRAM", &program)]);
            }
            let more = format!("[merge \"text\"]\n\tdriver = {program}\n");
            fs::write(repo.join(".git/more"), more).unwrap();
            if !marks.is_empty() {
                fs::create_dir_all(repo.join(".git/info")).unwrap();
                fs::write(repo.join(".git/info/attributes"), marks).unwrap();
            }
            let asked = unguarded.args(["merge-tree", "--write-tree", &head, &main]);
            let made = asked.output().unwrap().status.code();
            let apart = trace.exists() || made != Some(0);
            let _ = fs::remove_file(&trace);
            let refusal = refused(&repo).err();
            let merge = plain(&repo).err();
            let caller = asked_tree(&repo, (&base, &head), (&main, &main)).err();
            let started = trace.exists();
            fs::remove_dir_all(&repo).unwrap();
            let _ = fs::remove_file(&trace);
            assert_eq!(
                apart,
                names.is_some(),
                "{name}: the merge the pins alone guard started no program and merged by \
                 lines where a refusal is due, so the case shows nothing, or it didn't \
                 where none is"
            );
            assert!(
                !started,
                "{name}: a program of the asker's was started by a merge that asks first"
            );
            assert_eq!(
                [&merge, &caller],
                [&refusal, &refusal],
                "{name}: the plain merge, or a caller that carries a pass by it, didn't \
                 refuse as the reading of the repository does"
            );
            assert_eq!(
                refusal
                    .as_deref()
                    .map(|why| names.is_some_and(|part| why.contains(part))),
                names.map(|_| true),
                "{name}: a merge was refused where nothing reaches it, made where a \
                 program or a mark does, or refused without naming which: {refusal:?}"
            );
        }
    }
}
