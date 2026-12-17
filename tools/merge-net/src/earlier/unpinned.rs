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
/// `git config --get-regexp` is asked for them.
const NAMED: &str = r"^merge\.text\.";

/// The key under which git's config names the driver for a file
/// nothing marks, which the plain merge pins and the harness's join
/// doesn't.
const DEFAULT: &str = "merge.default";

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

/// Whether `line` of a repository's own list of attributes can reach
/// a merge. A file's mark does where it is `merge`, `binary`, which
/// stands for `-merge` among others, or `conflict-marker-size`, set
/// any way; a line that makes a mark of its own (`[attr]`) does, since
/// what it stands for isn't followed here. Every word of the line is
/// weighed, the file's name too, so a name isn't parsed as git parses
/// it and one that reads as a mark refuses. A note is told as git
/// tells one: after spaces, tabs and carriage returns alone.
fn marks(line: &[u8]) -> bool {
    let blank = |byte: &u8| matches!(*byte, b' ' | b'\t' | b'\r');
    let from = line.iter().position(|byte| !blank(byte));
    let line = from.map_or(&[][..], |from| &line[from..]);
    if line.first().is_none_or(|first| *first == b'#') {
        return false;
    }
    line.starts_with(b"[attr]")
        || line.split(blank).any(|word| {
            let word = match word {
                [b'-' | b'!', rest @ ..] => rest,
                word => word,
            };
            let name = word.split(|byte| *byte == b'=').next().unwrap_or(word);
            matches!(name, b"merge" | b"binary" | b"conflict-marker-size")
        })
}

/// Why no plain merge is made in the repository at `repo`, where none
/// is: its git sets a key of the driver the merge names, it marks how
/// a file merges in its own list of attributes, or neither could be
/// read. Git is asked for the keys as the merge would read them, from
/// every config and each file one includes, and for where the list
/// is, which a linked tree keeps in the repository it was cut from.
/// A list whose lines say nothing of how a file merges marks nothing.
pub fn refused(repo: &Path) -> Result<(), String> {
    let mut git = crate::gits::git();
    git.arg("-C").arg(repo);
    let named = set(&mut git, "a key under merge.text", &["--get-regexp", NAMED])?;
    if let Some(named) = named {
        let key = named.split_whitespace().next().unwrap_or("merge.text");
        return Err(format!(
            "this tree's git sets {key}, a setting of the driver the plain merge merges \
             text by, under which git starts a program or makes no merge; git config \
             --show-origin --get {key} names the file to take it out of"
        ));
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
    // Git passes over a byte-order mark at the head of the list.
    let lines = lines.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&lines);
    if lines.split(|byte| *byte == b'\n').any(marks) {
        return Err(format!(
            "this tree's repository marks how a file merges in its own list of attributes \
             ({}), which the plain merge reads whatever it is told; take the line out of \
             it, or put the mark in a .gitattributes of the tree",
            list.display()
        ));
    }
    Ok(())
}

/// Why the harness's join isn't made in the repository at `repo`,
/// where it isn't (`ready/harness/join.rs`): what refuses a plain
/// merge refuses it, since the join's own words leave the
/// repository's config and its list of attributes read; and so does
/// a default driver that config names, which the plain merge pins
/// and the join doesn't. The key is asked as the join reads it, with
/// no config of the account's or the machine's.
pub fn unjoined(repo: &Path) -> Result<(), String> {
    refused(repo)?;
    let mut git = crate::gits::git();
    git.env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .arg("-C")
        .arg(repo);
    if set(&mut git, DEFAULT, &["--get", DEFAULT])?.is_some() {
        return Err(format!(
            "this tree's repository names the driver a file nothing marks is merged by \
             ({DEFAULT}), under which the join starts a program or makes another tree; \
             git config --show-origin --get {DEFAULT} names the file to take it out of"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{marks, refused, unjoined};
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
    const ROWS: [(&str, Laid<'static>, Option<&str>); 12] = [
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
            Some("info/attributes"),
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
        // that keeps its own filter or way of showing a file writes.
        ("unpinned-shown", (&[], "w diff=count\n"), None),
        ("unpinned-kept", (&[], "* filter=annex -text\n"), None),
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

    // Council 000071, D: a line is a mark where a word of it names how
    // a file merges, whatever sets it, or where it makes a mark of its
    // own; and a note is one after the blanks git passes over, so a
    // form feed before the `#` leaves a line git reads as a file's.
    #[test]
    fn a_line_of_the_list_is_a_mark_only_where_it_can_reach_a_merge() {
        let rows: [(&str, bool); 18] = [
            ("", false),
            (" \t\r", false),
            (" \t# w -merge", false),
            ("w diff=count", false),
            ("* text=auto eol=lf", false),
            ("merged -diff", false),
            ("w merge-by=hand", false),
            ("w merge=probe", true),
            ("w -merge", true),
            ("w !merge", true),
            ("w\tmerge\r", true),
            ("w binary", true),
            ("w -binary", true),
            ("w conflict-marker-size=32", true),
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
             set any way, a mark the list makes of its own or a line git reads past a \
             form feed wasn't"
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

    // Council 000071, B: the harness's join pins no default driver, so
    // one the repository's own config names is refused there, where a
    // plain merge, which pins it, is made; what refuses a plain merge
    // refuses the join too.
    #[test]
    fn the_join_is_refused_what_a_plain_merge_is_and_a_default_driver_of_the_repositorys() {
        let (repo, _) = both_moved("unpinned-joined");
        let bare = [refused(&repo), unjoined(&repo)];
        git_in(&repo, &["config", "merge.default", "probe"]);
        let set = [refused(&repo), unjoined(&repo)];
        git_in(&repo, &["config", "--unset", "merge.default"]);
        git_in(&repo, &["config", "merge.text.name", "x"]);
        let named = unjoined(&repo).err().unwrap_or_default();
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            (bare, set[0].clone()),
            ([Ok(()), Ok(())], Ok(())),
            "a repository with nothing set had its join or a plain merge refused, or one \
             that names a default driver, which the plain merge pins, had no plain merge"
        );
        assert_eq!(
            set[1]
                .clone()
                .map_err(|why| why.contains("(merge.default)")),
            Err(true),
            "a join was made where the repository's config names the driver a file \
             nothing marks is merged by, or its refusal didn't name the key"
        );
        assert!(
            named.contains("sets merge.text.name,"),
            "a join was made where a plain merge is refused: {named:?}"
        );
    }
}
