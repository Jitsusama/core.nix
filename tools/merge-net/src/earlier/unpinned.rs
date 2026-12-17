//! What no pin of the plain merge reaches (`gits::plain`), so a
//! repository that holds it has no plain merge made in it.
//!
//! The plain merge names `text` as the driver for a file nothing
//! marks, and git looks a driver's name up among the ones its config
//! names before its own. Any key under `merge.text` in a config the
//! asker's git reads makes such a driver: with `driver` its program
//! was started for each file both sides moved, with no limit of
//! time, and what it wrote was read as the merge; with `recursive`
//! another driver's program is started where a head and main meet at
//! more than one commit; and with neither git makes no merge of a
//! file both moved. The repository's own `info/attributes` is read
//! over any source of attributes git is given, and no setting turns
//! it off: a line there starts a driver the config names, or has a
//! file merged by no line or by a union of lines.
//!
//! Until 17 December both were left to the asker, and one merge of
//! seven was guarded, the one taken into a writer's tree, by leaving
//! every tree whose git named any driver. Now each plain merge asks
//! here first, and a driver nothing can start costs nothing, nor does
//! a line of the list that says nothing of how a file merges.
//!
//! It stands beside the merges `earlier` makes because `gits.rs`, where
//! the plain merge is built, has no line to spare.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

/// The keys under which git's config makes a driver named `text`, as
/// `git config --get-regexp` is asked for them: the name and one
/// word after it, since a key with more between them is of another
/// driver, one named `text.` and something.
const NAMED: &str = r"^merge\.text\.[a-z0-9-]+$";

/// What `git` answers where its `config` is asked `asked`, for `what`:
/// nothing where no config sets it, which git leaves with 1 for, and
/// why where git couldn't say.
fn set(git: &mut Command, what: &str, asked: &[&str]) -> Result<Option<String>, String> {
    let said = git
        .arg("config")
        .args(asked)
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    match said.status.code() {
        Some(0) => Ok(Some(String::from_utf8_lossy(&said.stdout).into_owned())),
        Some(1) => Ok(None),
        _ => Err(format!(
            "git couldn't say whether its config sets {what}: {}",
            String::from_utf8_lossy(&said.stderr).trim()
        )),
    }
}

/// The longest name of a mark that reaches a merge, in bytes.
const LONGEST: usize = "conflict-marker-size".len();

/// Whether `line` of a repository's own list of attributes can reach
/// a merge. A file's mark does where it is `merge`, `binary`, which
/// stands for `-merge` among others, or `conflict-marker-size`, set
/// any way; so does `diff` set or unset with no driver named, which
/// says whether the file is text, and a merge weighs a renamed file
/// by that; a line that makes a mark of its own (`[attr]`) does, since
/// what it stands for isn't followed here. Every word of the line is
/// weighed, the file's name too, so a name isn't parsed as git parses
/// it and one that reads as a mark refuses; a word is weighed whole,
/// since git reads no quote in what a mark is set to, and again from
/// after each quote in it, since git reads a mark glued to a name in
/// quotes from where that name's quote closes. A note is told as git
/// tells one: after spaces, tabs and carriage returns alone. A line
/// is read as far as a NUL in it and no further, as git reads it
/// (council 000076, A). A driver a line names to show a file by
/// (`diff=NAME`) reaches no merge, whatever the config says of it:
/// the merge reads no such driver's keys.
fn marks(line: &[u8]) -> bool {
    marked_by(line, reaches)
}

/// [`marks`], with `reaches` asked of each word in the place of
/// [`reaches`]. It is handed no more of a word than is looked through
/// for a mark ([`near`]), the whole of it and what follows each of its
/// quotes, so what a line costs to weigh is what is handed over here,
/// and a case counts it (council 000078, A).
fn marked_by(line: &[u8], mut reaches: impl FnMut(&[u8]) -> bool) -> bool {
    let line = line.split(|byte| *byte == 0).next().unwrap_or(line);
    let blank = |byte: &u8| matches!(*byte, b' ' | b'\t' | b'\r');
    let from = line.iter().position(|byte| !blank(byte));
    let line = from.map_or(&[][..], |from| &line[from..]);
    if line.first().is_none_or(|first| *first == b'#') {
        return false;
    }
    line.starts_with(b"[attr]")
        || line.split(blank).any(|word| {
            let quotes = word.iter().enumerate().filter(|(_, byte)| **byte == b'"');
            let mut glued = quotes.map(|(quote, _)| near(&word[quote + 1..]));
            let whole = reaches(near(word));
            whole || glued.any(&mut reaches)
        })
}

/// Whether `word` of a line of the list, read as a file's mark, can
/// reach a merge. A `diff` does where it is set with nothing named
/// or unset, and git reads a mark as unset by the `-` before it
/// whatever is written after its name. It is handed no more of a
/// word than a sign, the longest name and the byte after it
/// ([`near`]), so a word costs no more to weigh for being long, nor a
/// line for its quotes (council 000076, B): what is cut off could
/// end no name that reaches a merge.
fn reaches(word: &[u8]) -> bool {
    let (sign, word) = match word {
        [sign @ (b'!' | b'-'), rest @ ..] => (*sign, rest),
        word => (b'+', word),
    };
    let ends = word.iter().position(|byte| *byte == b'=');
    let name = ends.map_or(word, |ends| &word[..ends]);
    let unset = sign == b'-' && name == b"diff";
    let bare = sign == b'+' && word == b"diff";
    matches!(name, b"merge" | b"binary" | b"conflict-marker-size") || unset || bare
}

/// As much of `word` as is looked through for a mark: a sign, the
/// longest name and the byte after it.
fn near(word: &[u8]) -> &[u8] {
    &word[..word.len().min(LONGEST + 2)]
}

/// Why no plain merge is made in the repository at `repo`, where none
/// is: its git sets a key of the driver the merge names, it marks how
/// a file merges in its own list of attributes, or neither could be
/// read. Git is asked for the keys as the merge would read them, from
/// every config and each file one includes, and for where the list
/// is, which a linked tree keeps in the repository it was cut from.
/// A list whose lines say nothing of how a file merges marks nothing.
/// The harness's join asks here too (`ready/harness/join.rs`): it
/// pins the two keys that reach every file, and no more than that.
pub fn refused(repo: &Path) -> Result<(), String> {
    match reaching(repo) {
        Ok(None) => Ok(()),
        Ok(Some(why)) | Err(why) => Err(why),
    }
}

/// [`refused`], with what stands in the repository told apart from
/// what couldn't be read: what reaches a plain merge there and how it
/// is taken out, none where nothing does, and why where git or the
/// list couldn't be read, which names nothing to take out and may
/// read the next time it is asked (council 000078, D).
pub fn reaching(repo: &Path) -> Result<Option<String>, String> {
    let mut git = crate::gits::git();
    git.arg("-C").arg(repo);
    let named = set(&mut git, "a key under merge.text", &["--get-regexp", NAMED])?;
    if let Some(named) = named {
        let key = named.split_whitespace().next().unwrap_or("merge.text");
        return Ok(Some(format!(
            "this tree's git sets {key}, a setting of the driver the plain merge merges \
             text by, under which git starts a program or makes no merge; git config \
             --show-origin --get {key} names the file to take it out of"
        )));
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
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("reading {}: {error}", list.display())),
    };
    // Git passes over a byte-order mark at the head of the list.
    let lines = lines.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&lines);
    if let Some(at) = lines.split(|byte| *byte == b'\n').position(marks) {
        return Ok(Some(format!(
            "this tree's repository marks how a file merges, or whether it is text, in \
             line {} of its own list of attributes ({}), which the plain merge reads \
             whatever it is told; take the line out of it, or put the mark in a \
             .gitattributes of the tree",
            at + 1,
            list.display()
        )));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{LONGEST, marked_by, marks, reaches, reaching, refused};
    use crate::gits::{asked_tree, plain};
    use crate::tests::{commit, git_in, scratch};

    /// What a row lays in a repository: settings of its git, each a
    /// key and its value, and the lines of its own list of attributes.
    type Laid<'a> = (&'a [[&'a str; 2]], &'a str);

    /// Each repository a plain merge is asked of: what is laid in it,
    /// and a part of the refusal where one is due. `PROGRAM` stands
    /// for a program that leaves a trace, `more` for a file that
    /// names it as the driver of `text`, `broken` for one git can't
    /// read.
    const ROWS: [(&str, Laid<'static>, Option<&str>); 13] = [
        // A driver the config names for every file nothing marks,
        // which the plain merge pins to `text`: first, so that the
        // pin taken out is seen here and not in a row after.
        (
            "unpinned-defaulted",
            (
                &[
                    ["merge.probe.driver", "PROGRAM"],
                    ["merge.default", "probe"],
                ],
                "",
            ),
            None,
        ),
        (
            "unpinned-text",
            (&[["merge.text.driver", "PROGRAM"]], ""),
            Some("sets merge.text.driver,"),
        ),
        // A file the tree's config includes, which a reading of that
        // config alone wouldn't follow.
        (
            "unpinned-included",
            (&[["include.path", "more"]], ""),
            Some("sets merge.text.driver,"),
        ),
        // Council 000071, A: a driver named `text` with no program
        // has git make no merge of a file both moved, and one it
        // names for a merge of the commits two meet at is started.
        (
            "unpinned-recursive",
            (
                &[
                    ["merge.text.recursive", "probe"],
                    ["merge.probe.driver", "PROGRAM"],
                ],
                "",
            ),
            Some("sets merge.text.recursive,"),
        ),
        // Council 000071, C: a config git can't read says nothing of
        // the keys, which is no yes.
        (
            "unpinned-unread",
            (&[["include.path", "broken"]], ""),
            Some("git couldn't say whether its config sets a key under merge.text"),
        ),
        (
            "unpinned-marked",
            (&[["merge.probe.driver", "PROGRAM"]], "w merge=probe\n"),
            Some("info/attributes"),
        ),
        (
            "unpinned-unmerged",
            (&[], "# by no line\nw -merge\n"),
            Some("in line 2 of its own list of attributes"),
        ),
        // Council 000071, D: a mark that stands for `-merge`, and one
        // the list makes of its own, reach a merge as `-merge` does.
        (
            "unpinned-binary",
            (&[], "w binary\n"),
            Some("info/attributes"),
        ),
        (
            "unpinned-made",
            (&[], "[attr]mine -merge\nw mine\n"),
            Some("info/attributes"),
        ),
        (
            "unpinned-other",
            (&[["merge.ours.driver", "PROGRAM"]], ""),
            None,
        ),
        // A note that names a mark, behind the byte-order mark git
        // passes over at the head of the list.
        (
            "unpinned-noted",
            (&[], "\u{feff}# w -merge\n\n \t# another\n"),
            None,
        ),
        // A mark that says nothing of how a file merges, as a tool
        // that keeps its own filter or way of showing a file writes:
        // each names a program, which the merge leaves unstarted
        // (council 000074, H).
        (
            "unpinned-shown",
            (
                &[
                    ["diff.count.textconv", "PROGRAM"],
                    ["diff.count.command", "PROGRAM"],
                ],
                "w diff=count\n",
            ),
            None,
        ),
        // Council 000075, F: the repository has a merge make each
        // file anew, so the filter's program is one the plain
        // merge's own pin keeps unstarted.
        (
            "unpinned-kept",
            (
                &[
                    ["filter.annex.clean", "PROGRAM"],
                    ["filter.annex.smudge", "PROGRAM"],
                    ["merge.renormalize", "true"],
                ],
                "* filter=annex -text\n",
            ),
            None,
        ),
    ];

    /// A repository named for `name` whose main and head each moved
    /// another line of the file `w` from the commit they meet at:
    /// that commit, the main and the head.
    fn both_moved(name: &str) -> (PathBuf, [String; 3]) {
        let seven = |first: &str, last: &str| format!("{first}\nb\nc\nd\ne\nf\n{last}\n");
        let repo = scratch(name);
        fs::write(repo.join("w"), seven("a", "g")).unwrap();
        git_in(&repo, &["add", "w"]);
        let base = commit(&repo, &seven("a", "g"));
        let main = commit(&repo, &seven("a", "G"));
        git_in(&repo, &["checkout", "-q", &base]);
        let head = commit(&repo, &seven("A", "g"));
        (repo, [base, main, head])
    }

    // Councils 000069, A, B and D, and 000071, A, C and D: the plain
    // merge starts a program the asker's config names `text`, or one a
    // line of the repository's own list marks a file for, and that
    // list has a file merged another way. Each row's merge is built
    // before anything is laid, so it is the one the pins alone guard,
    // and shows what the refusal keeps from happening; a driver
    // nothing reaches, a list of notes and a mark that says nothing
    // of a merge refuse nothing.
    #[test]
    fn no_plain_merge_is_made_where_no_pin_keeps_a_program_or_a_mark_of_the_askers_out() {
        for (name, (sets, marks), names) in ROWS {
            let (repo, [base, main, head]) = both_moved(name);
            let trace = repo.with_extension("started");
            let program = format!("touch '{}'", trace.display());
            let mut unguarded = plain(&repo).expect("a repository with nothing laid is merged");
            let more = format!("[merge \"text\"]\n\tdriver = {program}\n");
            fs::write(repo.join(".git/more"), more).unwrap();
            fs::write(repo.join(".git/broken"), "[merge\n").unwrap();
            for &[key, value] in sets {
                git_in(&repo, &["config", key, &value.replace("PROGRAM", &program)]);
            }
            if !marks.is_empty() {
                fs::create_dir_all(repo.join(".git/info")).unwrap();
                fs::write(repo.join(".git/info/attributes"), marks).unwrap();
            }
            let asked = unguarded.args(["merge-tree", "--write-tree", &head, &main]);
            let made = asked.output().unwrap().status.code();
            let apart = trace.exists() || made != Some(0);
            let _ = fs::remove_file(&trace);
            let refusal = refused(&repo).err();
            let unread = reaching(&repo).is_err();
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
            // Council 000079, F: the two kinds of refusal are told
            // apart where they are decided, and a caller says each
            // by what its head does next.
            assert_eq!(
                unread,
                name == "unpinned-unread",
                "{name}: what stands in a repository was told as what couldn't be read \
                 of it, which names nothing to take out, or what couldn't be read as \
                 what stands: {refusal:?}"
            );
        }
    }

    // Council 000079, F: a list that is there and can't be read, here
    // a folder where the file lies, is no list that marks a file, and
    // is told as what couldn't be read, with where it lies.
    #[test]
    fn a_list_that_could_not_be_read_is_told_apart_from_one_that_marks_a_file() {
        let repo = scratch("unpinned-folder");
        fs::create_dir_all(repo.join(".git/info/attributes")).unwrap();
        let said = reaching(&repo);
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            matches!(&said, Err(why) if why.starts_with("reading ")
                && why.contains("info/attributes: ")),
            "a list of attributes that is a folder was read as marking nothing, or as \
             a mark that stands, or was told without where it lies: {said:?}"
        );
    }

    // Council 000071, D: a line is a mark where a word of it names how
    // a file merges, whatever sets it, or where it makes a mark of its
    // own; and a note is one after the blanks git passes over, so a
    // form feed before the `#` leaves a line git reads as a file's.
    #[test]
    fn a_line_of_the_list_is_a_mark_only_where_it_can_reach_a_merge() {
        let rows: [(&str, bool); 42] = [
            ("", false),
            (" \t\r", false),
            (" \t# w -merge", false),
            ("w diff=count", false),
            ("* text=auto eol=lf", false),
            ("merged !diff", false),
            ("\"w\" diff=count", false),
            ("w -diff", true),
            ("w diff", true),
            ("\"w\"-merge", true),
            ("\"a b\"merge=probe", true),
            ("\"*\"binary", true),
            ("w merge=\"x\"", true),
            ("w merge=a\"b", true),
            ("\"w\"merge=\"x\"", true),
            ("\"a b\"-diff=count", true),
            ("\"w\"!diff", false),
            ("w -diff=count", true),
            ("w !diff=count", false),
            ("w diff=", false),
            ("w -merge\0", true),
            ("w binary\0x", true),
            ("w -diff\0", true),
            ("w\0 -merge", false),
            ("\0w -merge", false),
            ("w -mer\0ge", false),
            ("w merge-by=hand", false),
            ("w merge=probe", true),
            ("w -merge", true),
            ("w !merge", true),
            ("w\tmerge\r", true),
            ("w binary", true),
            ("w -binary", true),
            ("w conflict-marker-size=32", true),
            // Council 000079, B: the longest name with a sign before
            // it, and a longer name that opens with it, stand at the
            // edge of what is looked through for a mark: one byte
            // less would miss the first two or read the last two as
            // the mark.
            ("w -conflict-marker-size=32", true),
            ("\"w\"-conflict-marker-size=32", true),
            ("w -conflict-marker-sizes", false),
            ("w conflict-marker-sizes=1", false),
            ("[attr]mine diff", true),
            (" \t[attr]mine diff", true),
            ("\u{c}# w -merge", true),
            ("merge diff=count", true),
        ];
        assert_eq!(
            rows.map(|(line, _)| marks(line.as_bytes())),
            rows.map(|(_, mark)| mark),
            "a note, an empty line or a mark that says nothing of a merge was read as \
             reaching one; or a mark of merge, binary or the size of a clash's marks, \
             set any way, one that says whether a file is text, with something \
             written after it or not, one glued to a name in quotes or set to what \
             holds a quote, or both, one before a NUL, a mark the list makes of its \
             own or a line git reads past a form feed wasn't; or what follows a NUL \
             was read, which git reads none of"
        );
    }

    // Councils 000076, B, and 000077, C: a word is weighed again from
    // after each quote in it, and each weighing looked the whole rest
    // through for where a name ends, so a list with one long word of
    // quotes held every plain merge for as long as its writer liked.
    // The looks are counted, not timed: a builder that stalls decides
    // no case. Council 000078, A: they are counted where the line is
    // weighed, as the bytes it hands over to be looked through, and
    // not on a loop of the case's own.
    #[test]
    fn a_word_of_quotes_costs_no_more_to_weigh_for_each_quote_in_it() {
        let word = "\"".repeat(1000);
        let most = (word.len() + 1) * (LONGEST + 2);
        let mut handed = 0;
        let mark = marked_by(word.as_bytes(), |part| {
            handed += part.len();
            reaches(part)
        });
        assert!(
            !mark && handed <= most,
            "a word of a thousand quotes was read as a mark, or weighing it looked \
             through {handed} bytes, more than the {most} of the longest name once for \
             the word and once for each of its quotes"
        );
    }

    // Council 000074, C: a file marked as no text is weighed with its
    // carriage returns where a merge looks for what a renamed file
    // was, so the mark has the plain merge make another tree. Main
    // names the file anew and ends its lines otherwise, the head
    // changes how it may be run: git takes both where it sees the
    // rename, and none where the mark hides it.
    #[test]
    fn a_mark_that_says_a_file_is_no_text_has_the_plain_merge_miss_a_rename() {
        let repo = scratch("unpinned-undiffed");
        let lines = |end: &str| {
            let lines = (1..=20).map(|at| format!("line {at} of the file{end}"));
            lines.collect::<Vec<_>>().concat()
        };
        fs::write(repo.join("w"), lines("\r\n")).unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "base"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["mv", "w", "v"]);
        fs::write(repo.join("v"), lines("\n")).unwrap();
        git_in(&repo, &["commit", "-qam", "named anew"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["checkout", "-q", &base]);
        git_in(&repo, &["update-index", "--chmod=+x", "w"]);
        git_in(&repo, &["commit", "-qm", "may be run"]);
        let head = git_in(&repo, &["rev-parse", "HEAD"]);
        let merged = |git: Result<std::process::Command, String>| {
            let asked = ["merge-tree", "--write-tree", &head, &main];
            git.ok()
                .and_then(|mut git| git.args(asked).output().ok())
                .and_then(|ran| ran.status.code())
        };
        // Council 000076, C: each way of writing the mark that the
        // table holds is held against git over a merge too: plain,
        // with something after its name, glued to a name in quotes,
        // and before a NUL.
        let hides = [
            "w -diff\nv -diff\n",
            "w -diff=count\nv -diff=count\n",
            "\"w\"-diff\n\"v\"-diff\n",
            "w -diff\0\nv -diff\0\n",
        ];
        let (unmarked, unguarded) = (merged(plain(&repo)), hides.map(|_| plain(&repo)));
        let list = repo.join(".git/info/attributes");
        fs::create_dir_all(repo.join(".git/info")).unwrap();
        // Councils 000075, D, and 000076, F: a driver a line names to
        // show a file by, or the one git shows every other file by,
        // which the config says is no text, is read by no merge: the
        // rename is seen all the same, so such a line refuses nothing.
        // Council 000077, C: with no line at all, so that the driver
        // for every other file is the one asked; and what follows a
        // NUL, which git reads none of, held to git as what stands
        // before one is.
        git_in(&repo, &["config", "diff.count.binary", "true"]);
        git_in(&repo, &["config", "diff.default.binary", "true"]);
        let lets = [
            "",
            "w diff=count\nv diff=count\n",
            "w\0 -diff\nv\0 -diff\n",
            "\0w -diff\n\0v -diff\n",
        ];
        let named = lets.map(|lines| {
            fs::write(&list, lines).unwrap();
            (merged(plain(&repo)), refused(&repo))
        });
        let marked = hides.into_iter().zip(unguarded).map(|(lines, git)| {
            fs::write(&list, lines).unwrap();
            (merged(git), refused(&repo).is_err())
        });
        let marked: Vec<_> = marked.collect();
        let refusal = refused(&repo).err();
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            named.to_vec(),
            vec![(Some(0), Ok(())); 4],
            "a driver said to be no text in the config, the one git shows every file by \
             or one a line names, or a mark written after a NUL, hid a rename from the \
             plain merge, so it reaches a merge and must refuse; or one of those lists \
             was refused though it reaches none"
        );
        assert_eq!(
            (unmarked, marked),
            (Some(0), vec![(Some(1), true); 4]),
            "the merge the pins alone guard didn't take a rename and a change of how a \
             file is run together, or took them where the list marks the file as no \
             text, plainly, with something after the mark's name, glued to a name in \
             quotes or before a NUL, so the case shows nothing; or a plain merge was \
             made under one of those"
        );
        let refusal = refusal.unwrap_or_default();
        // Council 000075, E: the line is named, and a mark that says
        // whether a file is text is said as one.
        assert!(
            refusal.contains("or whether it is text, in line 1 of")
                && refusal.contains("info/attributes"),
            "a plain merge was made where the list marks a file as no text, or its \
             refusal didn't name the line: {refusal:?}"
        );
    }

    // Council 000071, C: a linked tree keeps the list in the repository
    // it was cut from, and a folder below the top is asked from there,
    // so the list is looked for where git says it is; one read in the
    // tree's own git folder, or from the folder asked, would be none
    // found and a merge made. A list that can't be read is no list
    // to git and no yes here.
    #[test]
    fn the_list_is_read_where_git_keeps_it_from_a_linked_tree_and_from_below_the_top() {
        let (repo, [_, main, head]) = both_moved("unpinned-linked");
        let linked = repo.with_extension("linked");
        let below = repo.join("below");
        let _ = fs::remove_dir_all(&linked);
        let cut = linked.to_string_lossy().into_owned();
        git_in(&repo, &["worktree", "add", "-q", "--detach", &cut, &head]);
        fs::create_dir_all(&below).unwrap();
        fs::create_dir_all(repo.join(".git/info")).unwrap();
        let list = repo.join(".git/info/attributes");
        let places = [repo.as_path(), linked.as_path(), below.as_path()];
        let unmarked = places.map(refused);
        let unguarded = places.map(|place| plain(place).ok());
        fs::write(&list, "w -merge\n").unwrap();
        let made = unguarded.map(|git| {
            let asked = ["merge-tree", "--write-tree", &head, &main];
            git.and_then(|mut git| git.args(asked).output().ok())
                .and_then(|ran| ran.status.code())
        });
        let marked = places.map(|place| refused(place).err().unwrap_or_default());
        fs::remove_file(&list).unwrap();
        fs::create_dir_all(&list).unwrap();
        let unread = refused(&repo).err().unwrap_or_default();
        let _ = fs::remove_dir_all(&linked);
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            (unmarked, made),
            ([Ok(()), Ok(()), Ok(())], [Some(1); 3]),
            "a repository with no list was refused from its top, a linked tree or a \
             folder below the top; or the merge the pins alone guard merged a file the \
             list marks -merge by lines from one of them, so the case shows nothing"
        );
        assert_eq!(
            marked.map(|why| why.contains("info/attributes")),
            [true; 3],
            "a list that marks a file -merge wasn't found from the repository's top, a \
             linked tree or a folder below the top, so a merge was made there"
        );
        assert!(
            unread.starts_with("reading "),
            "a list that can't be read, here a folder, was taken as none: {unread:?}"
        );
    }

    // Council 000074, D: a key of a driver named `text.` and
    // something is none of the driver the merge names, and one of
    // `text` itself is, whatever its last word.
    #[test]
    fn only_a_key_of_the_driver_named_text_itself_refuses_a_plain_merge() {
        let (repo, _) = both_moved("unpinned-named");
        git_in(&repo, &["config", "merge.text.probe.driver", "x"]);
        let other = refused(&repo);
        git_in(&repo, &["config", "merge.text.name", "x"]);
        let named = refused(&repo).err().unwrap_or_default();
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            other,
            Ok(()),
            "a plain merge was refused for a key of a driver that isn't named text"
        );
        assert!(
            named.contains("sets merge.text.name,"),
            "a plain merge was made where a key of the driver named text is set, or \
             its refusal named another key: {named:?}"
        );
    }
}
