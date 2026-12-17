//! Cases for the read `ready` asks of a head that moves a file on the
//! person's side.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{git_in, scratch};

mod carried;

/// The list the cases' main holds: a file named whole, a folder, and
/// a file whose line its owner hasn't read.
const LISTED: &str = "# The cases' side.\nside/whole.rs\n\nside/folder/\nside/unread.rs ?\n";

/// What main's files hold, and the same with a line more at the end
/// or another first line, which git merges with no clash.
const LINES: [&str; 3] = ["a\nb\nc\nd\ne\n", "a\nb\nc\nd\ne\nf\n", "A\nb\nc\nd\ne\n"];

/// A commit's whole name, for a case that asks git nothing.
const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

/// The repository the cases' merge-net watches, and its name there.
const WATCHED: (&str, &str) = ("https://github.com/owner/name", "owner/name");

/// Writes `words` to `file` in the repository at `repo`, making the
/// folder it is in.
fn put(repo: &Path, file: &str, words: &str) {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, words).unwrap();
}

/// Writes `words` to each of `files` in the repository at `repo`,
/// commits the tree as it then stands, and names the commit.
fn kept(repo: &Path, files: &[&str], words: &str) -> String {
    for file in files {
        put(repo, file, words);
    }
    git_in(repo, &["add", "-A"]);
    git_in(repo, &["commit", "-qm", "w"]);
    git_in(repo, &["rev-parse", "HEAD"])
}

/// A repository whose main holds the list and a file for each kind
/// of line, with that main's name.
fn sided(name: &str) -> (PathBuf, String) {
    let repo = scratch(name);
    put(&repo, LIST, LISTED);
    let files = [
        "side/whole.rs",
        "side/unread.rs",
        "side/folder/in.rs",
        "side/folder/tests.rs",
        "side/folder/tests/case.rs",
        "side/folder/README.md",
        "other.rs",
    ];
    let main = kept(&repo, &files, LINES[0]);
    (repo, main)
}

/// A head cut from `from` in the repository at `repo`, on the branch
/// `branch`, that writes `words` to each of `files`.
fn cut(repo: &Path, (branch, from): (&str, &str), files: &[&str], words: &str) -> String {
    git_in(repo, &["checkout", "-q", "-B", branch, from]);
    kept(repo, files, words)
}

/// Who wrote each status the cases' GitHub holds, and with which id.
const BY: &str = "reader, 2f95756a";

/// A GitHub that holds each status of `held`, a commit and the state
/// of its newest read.
fn holding<'a>(held: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Result<Said, String> + 'a {
    move |sha| {
        let found = held.iter().find(|(commit, _)| *commit == sha);
        Ok(found.map(|(_, state)| ((*state).to_owned(), BY.to_owned())))
    }
}

/// What `read` came to, in words: the files asked of and the commit
/// it turns on.
fn outcome(read: Result<Read, String>) -> String {
    match read {
        Ok(Read::Unasked) => "unasked".to_owned(),
        Ok(Read::Stands { files, at, .. }) => format!("{} read at {at}", files.join(" ")),
        Ok(Read::Wanted { files, said: None }) => format!("{} unread", files.join(" ")),
        Ok(Read::Unreached { files }) => format!("{} unread so far down", files.join(" ")),
        Ok(Read::Wanted {
            files,
            said: Some((at, state)),
        }) => format!("{} said {state} at {at}", files.join(" ")),
        Ok(Read::Outrun { files, at, since }) => format!(
            "{} read at {at} before main moved {}",
            files.join(" "),
            since.join(" ")
        ),
        Ok(Read::Unheld { lines }) => format!("{} name nothing", lines.join(" ")),
        Err(why) => format!("no answer: {why}"),
    }
}

// The list origin's main holds decides who is asked, and nothing the
// head says of itself: a head that takes its file off the list is
// asked all the same, of the file and of the list. One that only
// adds a line, or marks one read, isn't; and a head behind a main
// that moved a listed file is asked of its own files, not of main's
// (council 000072, F5).
#[test]
fn a_read_is_asked_only_of_a_head_that_moves_a_file_mains_list_names() {
    let (repo, main) = sided("his-side-asked");
    let asked = Cell::new(0);
    let none = |_: &str| -> Result<Said, String> {
        asked.set(asked.get() + 1);
        Ok(None)
    };
    let moving = |files: &[&str], words: &str, main: &str| {
        let head = cut(&repo, ("topic", main), files, words);
        outcome(judged(&repo, &head, main, &none))
    };
    let more = format!("{LISTED}other.rs\n");
    let rows = [
        moving(&["other.rs", "side/new.rs"], "moved\n", &main),
        moving(&["side/whole.rs"], "moved\n", &main),
        moving(&["other.rs", "side/folder/in.rs"], "moved\n", &main),
        moving(&["side/unread.rs"], "moved\n", &main),
        moving(
            &[
                "side/folder/tests.rs",
                "side/folder/tests/case.rs",
                "side/folder/README.md",
            ],
            "moved\n",
            &main,
        ),
        moving(&[LIST], &more, &main),
        moving(&[LIST], &LISTED.replace(" ?", ""), &main),
        moving(&[LIST], "side/whole.rs\nside/folder/\n", &main),
        moving(&[LIST, "side/whole.rs"], "side/folder/\n", &main),
    ];
    let bystander = cut(&repo, ("topic", &main), &["other.rs"], "moved\n");
    let ahead = cut(&repo, ("mains", &main), &["side/unread.rs"], "main's\n");
    let behind = outcome(judged(&repo, &bystander, &ahead, &none));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        [
            "unasked",
            "side/whole.rs unread",
            "side/folder/in.rs unread",
            "side/unread.rs unread",
            "unasked",
            "unasked",
            "unasked",
            "tools/merge-net/his-side.txt unread",
            "side/whole.rs tools/merge-net/his-side.txt unread",
        ],
        "a read wasn't asked of exactly the heads that move a file main's list names: one \
         it names whole, one under a folder it names that is no test or README, and one \
         whose line is marked unread; or a head that adds a line to the list or marks \
         one read was asked, or one that strikes a line wasn't asked of the list"
    );
    assert_eq!(
        (behind.as_str(), asked.get()),
        ("unasked", 5),
        "a head behind a main that moved a listed file was asked of main's file, or \
         GitHub was asked of a head no read is asked of, or not of one that is"
    );
}

// Council 000072, B (F4, F12, F17, F25): a read covers what its reader
// saw. Where main has moved a listed file the head moves too, since
// the commit read left main, the head behind it lands a join of both
// that nobody read, and one that took main in and kept its own side
// drops main's change unread: neither stands on the old read. A read
// of the commit that holds main's move does.
#[test]
fn a_read_stands_no_more_once_main_moves_a_listed_file_the_head_moves_too() {
    let (repo, main) = sided("his-side-outrun");
    let file = "side/whole.rs";
    let read = cut(&repo, ("topic", &main), &[file], LINES[1]);
    let into = cut(&repo, ("mains", &main), &[file], LINES[2]);
    git_in(&repo, &["checkout", "-q", "-B", "kept", &read]);
    git_in(&repo, &["merge", "-q", "-s", "ours", "--no-edit", &into]);
    let kept = git_in(&repo, &["rev-parse", "HEAD"]);
    let yes = [(read.as_str(), "success")];
    let rows = [
        outcome(judged(&repo, &read, &main, &holding(&yes))),
        outcome(judged(&repo, &read, &into, &holding(&yes))),
        outcome(judged(&repo, &kept, &into, &holding(&yes))),
        outcome(judged(
            &repo,
            &kept,
            &into,
            &holding(&[(kept.as_str(), "success")]),
        )),
    ];
    fs::remove_dir_all(&repo).unwrap();
    let outrun = format!("{file} read at {read} before main moved {file}");
    assert_eq!(
        rows,
        [
            format!("{file} read at {read}"),
            outrun.clone(),
            outrun,
            format!("{file} read at {kept}"),
        ],
        "a read didn't stand while main left the listed file alone, or on the commit \
         that holds main's move of it; or it stood for a head behind a main that moved \
         the file, or for one that took that main in and kept its own side"
    );
}

// Council 000072, C (F2, F10, F20, F27): the list is held to the tree
// where a head moves it or a file on it. A line the head adds, or
// whose file it takes away, must name a path the head holds, or a
// renamed file leaves its line naming nothing and its new place
// unguarded with no word said; a line marked as still to come may
// name none, and a line that named nothing before the head is not
// the head's to mend.
#[test]
fn a_head_that_would_leave_a_line_of_the_list_naming_no_path_is_refused() {
    let (repo, old) = sided("his-side-unheld");
    let stale = format!("{LISTED}side/gone.rs\nside/soon.rs ~\n");
    let main = cut(&repo, ("main", &old), &[LIST], &stale);
    let none = |_: &str| -> Result<Said, String> { Ok(None) };
    let renamed = |from: &str, to: &str, list: Option<&str>| {
        git_in(&repo, &["checkout", "-q", "-B", "topic", &main]);
        git_in(&repo, &["mv", from, to]);
        if let Some(list) = list {
            put(&repo, LIST, list);
        }
        let head = kept(&repo, &[], "");
        outcome(judged(&repo, &head, &main, &none))
    };
    let adding = |line: &str| {
        let head = cut(
            &repo,
            ("topic", &main),
            &[LIST],
            &format!("{stale}{line}\n"),
        );
        outcome(judged(&repo, &head, &main, &none))
    };
    let mended = stale.replace("side/whole.rs", "side/moved.rs");
    let rows = [
        renamed("side/whole.rs", "side/moved.rs", None),
        renamed("side/whole.rs", "side/moved.rs", Some(mended.as_str())),
        renamed("side/folder", "side/elsewhere", None),
        renamed("other.rs", "another.rs", None),
        adding("side/typo.rs"),
        adding("side/later.rs ~"),
        adding("other.rs"),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        [
            "side/whole.rs name nothing",
            "side/whole.rs tools/merge-net/his-side.txt unread",
            "side/folder/ name nothing",
            "unasked",
            "side/typo.rs name nothing",
            "unasked",
            "unasked",
        ],
        "a head that takes away the file or the folder a line names, or adds a line \
         that names none, wasn't refused with the line; or one that mends the line in \
         the same head, moves a file no line names, or adds a line that names a file \
         or is marked as still to come was, or was held to a line it never touched"
    );
}

// A reader reads a commit. Its yes holds for a later head only while
// each listed file the head moves is as that commit had it, so main
// taken in, or a commit that moves another file, loses nothing.
#[test]
fn a_readers_yes_stands_on_the_head_or_under_it_where_its_listed_files_are_as_read() {
    let (repo, main) = sided("his-side-stands");
    let read = cut(&repo, ("topic", &main), &["side/whole.rs"], LINES[1]);
    // Main moves another file, then a line of the listed one.
    let aside = cut(&repo, ("mains", &main), &["other.rs"], "since\n");
    let into = cut(&repo, ("mains", &aside), &["side/whole.rs"], LINES[2]);
    let joined = |branch: &str, main: &str| {
        git_in(&repo, &["checkout", "-q", "-B", branch, &read]);
        git_in(&repo, &["merge", "-q", "--no-edit", main]);
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    let (alone, moved) = (joined("alone", &aside), joined("moved", &into));
    // The head's own later commits: one of another file, one of the listed.
    let beside = cut(&repo, ("later", &read), &["other.rs"], "mine\n");
    let again = cut(&repo, ("later", &beside), &["side/whole.rs"], "g\n");
    let yes = [(read.as_str(), "success")];
    let since = [(beside.as_str(), "failure"), (read.as_str(), "success")];
    let weighed = |head: &str, main: &str, held: &[(&str, &str)]| {
        outcome(judged(&repo, head, main, &holding(held)))
    };
    let rows = [
        weighed(&read, &main, &yes),
        weighed(&read, &main, &[]),
        weighed(&read, &main, &[(read.as_str(), "pending")]),
        weighed(&alone, &aside, &yes),
        weighed(&moved, &into, &yes),
        weighed(&beside, &main, &yes),
        weighed(&again, &main, &yes),
        weighed(&beside, &main, &since),
        weighed(&again, &main, &[(again.as_str(), "success")]),
    ];
    fs::remove_dir_all(&repo).unwrap();
    let file = "side/whole.rs";
    assert_eq!(
        rows,
        [
            format!("{file} read at {read}"),
            format!("{file} unread"),
            format!("{file} said pending at {read}"),
            format!("{file} read at {read}"),
            format!("{file} unread"),
            format!("{file} read at {read}"),
            format!("{file} unread"),
            format!("{file} said failure at {beside}"),
            format!("{file} read at {again}"),
        ],
        "a reader's yes didn't stand on the head, on the commit under a join of a main \
         that left the listed file alone, or under a later commit of another file; or it \
         stood with no status, under a status that is no yes, past a main or a commit that \
         moved the listed file, or under a later commit a reader said no to"
    );
}

// What can't be read is no yes, and says which reading failed.
#[test]
fn a_head_whose_statuses_or_commits_cant_be_read_has_no_yes() {
    let (repo, main) = sided("his-side-unread");
    let head = cut(&repo, ("topic", &main), &["side/whole.rs"], "moved\n");
    let silent = |_: &str| -> Result<Said, String> { Err("no route".to_owned()) };
    let unheard = judged(&repo, &head, &main, &silent);
    let unknown = judged(&repo, &head, &"0".repeat(40), &holding(&[]));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        unheard,
        Err(format!(
            "merge-net couldn't read whether a his-side reader has read it, so it says no \
             yes of {}: no route; ask merge-net ready again once that can be read from here",
            short(&head)
        )),
        "a head whose statuses GitHub didn't give wasn't refused with why"
    );
    assert!(
        unknown.as_ref().is_err_and(|why| why.starts_with(
            "merge-net couldn't read which listed files it moves, so it says no yes of "
        )),
        "a main git can't read was taken to list nothing: {unknown:?}"
    );
}

// A revert of a merge waits on no reader, and only that: git's words
// in a commit name the merge, and its change is held to the merge's.
#[test]
fn a_head_that_only_undoes_merges_main_holds_is_asked_nothing() {
    let (repo, base) = sided("his-side-undone");
    let topic = cut(&repo, ("topic", &base), &["side/whole.rs"], LINES[1]);
    cut(&repo, ("mains", &base), &["other.rs"], "since\n");
    git_in(&repo, &["merge", "-q", "--no-ff", "--no-edit", &topic]);
    let merge = git_in(&repo, &["rev-parse", "HEAD"]);
    let main = cut(&repo, ("mains", &merge), &["other.rs"], "later\n");
    git_in(&repo, &["checkout", "-q", "-B", "undo", &main]);
    git_in(&repo, &["revert", "--no-edit", "-m", "1", &merge]);
    let undone = git_in(&repo, &["rev-parse", "HEAD"]);
    let beyond = cut(&repo, ("undo", &undone), &["side/whole.rs"], "more\n");
    // A commit that says it undoes the merge and writes the file otherwise.
    git_in(&repo, &["checkout", "-q", "-B", "claims", &main]);
    put(&repo, "side/whole.rs", "mine\n");
    let claim = format!("Revert\n\nThis reverts commit {merge}, reversing\nchanges made.");
    git_in(&repo, &["commit", "-qam", &claim]);
    let claimed = git_in(&repo, &["rev-parse", "HEAD"]);
    let asked = Cell::new(0);
    let none = |_: &str| -> Result<Said, String> {
        asked.set(asked.get() + 1);
        Ok(None)
    };
    let rows = [&undone, &beyond, &claimed].map(|head| {
        let read = outcome(judged(&repo, head, &main, &none));
        (read, asked.replace(0))
    });
    fs::remove_dir_all(&repo).unwrap();
    let unread = ("side/whole.rs unread".to_owned(), 1);
    assert_eq!(
        rows,
        [("unasked".to_owned(), 0), unread.clone(), unread],
        "a head that only undoes a merge main holds was asked a read; or one that moves a \
         listed file over that, or whose words alone say it undoes the merge, was let off"
    );
}

// Only a landing is undone unread: a merge on main's own line of
// first parents. One that took main into a branch which then landed
// is in main too, and undoing it drops main's change to a listed
// file; and a commit that undoes a plain commit is no revert of a
// merge at all (council 000072, F11, F14).
#[test]
fn a_revert_is_let_off_only_of_a_merge_that_landed_on_mains_own_line() {
    let (repo, base) = sided("his-side-landed");
    let mains = cut(&repo, ("mains", &base), &["side/whole.rs"], LINES[2]);
    cut(&repo, ("topic", &base), &["other.rs"], "topic\n");
    git_in(&repo, &["merge", "-q", "--no-ff", "--no-edit", &mains]);
    let took = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "-B", "mains", &mains]);
    git_in(&repo, &["merge", "-q", "--no-ff", "--no-edit", &took]);
    let landing = git_in(&repo, &["rev-parse", "HEAD"]);
    let plain = cut(&repo, ("mains", &landing), &["side/whole.rs"], LINES[1]);
    let undoing = |branch: &str| {
        git_in(&repo, &["checkout", "-q", "-B", branch, &plain]);
        git_in(&repo, &["revert", "--no-edit", &plain]);
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    let unplain = undoing("unplain");
    // The plain commit is undone first and stands as the main the
    // next is weighed against, so that git undoes the merge under it
    // with no clash to settle.
    let under = undoing("untaken");
    git_in(&repo, &["revert", "--no-edit", "-m", "1", &took]);
    let untaken = git_in(&repo, &["rev-parse", "HEAD"]);
    let none = |_: &str| -> Result<Said, String> { Ok(None) };
    let rows = [
        outcome(judged(&repo, &unplain, &plain, &none)),
        outcome(judged(&repo, &untaken, &under, &none)),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        ["side/whole.rs unread", "side/whole.rs unread"],
        "a head that undoes a plain commit of main's, or a merge that took main into a \
         branch main later landed, was let off a read as one that undoes a landing is"
    );
}

// No more than a few commits are asked of GitHub, and a head with
// more is told so: that none bears a read was said of commits never
// asked (council 000072, F6, F13, F26).
#[test]
fn a_head_with_more_commits_than_are_asked_is_told_none_of_the_newest_bears_a_read() {
    let (repo, main) = sided("his-side-bound");
    let read = cut(&repo, ("topic", &main), &["side/whole.rs"], "moved\n");
    let later = |from: &str, many: usize| {
        (0..many).fold(from.to_owned(), |under, at| {
            let words = format!("later {at}\n");
            cut(&repo, ("topic", &under), &["other.rs"], &words)
        })
    };
    let within = later(&read, ASKED - 1);
    let beyond = later(&within, 1);
    let asked = Cell::new(0);
    let yes = |sha: &str| -> Result<Said, String> {
        asked.set(asked.get() + 1);
        Ok((sha == read).then(|| ("success".to_owned(), BY.to_owned())))
    };
    let rows = [&within, &beyond].map(|head| {
        let read = outcome(judged(&repo, head, &main, &yes));
        (read, asked.replace(0))
    });
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        [
            (format!("side/whole.rs read at {read}"), ASKED),
            ("side/whole.rs unread so far down".to_owned(), ASKED),
        ],
        "a read under as many commits as are asked wasn't found, or a head with one \
         more was asked further, or was told no commit under it bears a read"
    );
}

// A mark of a file still to come turns no head back once the file
// comes: the head that brings it is asked its read, and told the
// mark can be struck.
#[test]
fn a_line_still_marked_as_to_come_is_said_once_the_head_holds_its_file() {
    let (repo, old) = sided("his-side-spent");
    let list = format!("{LISTED}side/soon.rs ~\n");
    let main = cut(&repo, ("main", &old), &[LIST], &list);
    let brings = cut(&repo, ("brings", &main), &["side/soon.rs"], "here\n");
    let beside = cut(&repo, ("beside", &main), &["side/whole.rs"], "moved\n");
    let none = |_: &str| -> Result<Said, String> { Ok(None) };
    let rows = [&brings, &beside].map(|head| {
        let read = outcome(judged(&repo, head, &main, &none));
        (read, spent(&repo, head, &main))
    });
    fs::remove_dir_all(&repo).unwrap();
    let said = "his-side: marked ~ as still to come in tools/merge-net/his-side.txt, and \
                held by this head: side/soon.rs; the mark can be struck";
    assert_eq!(
        rows,
        [
            ("side/soon.rs unread".to_owned(), Some(said.to_owned())),
            ("side/whole.rs unread".to_owned(), None),
        ],
        "a head that brings the file a line marks as still to come wasn't asked its read \
         or wasn't told the mark can be struck; or a head that doesn't hold it was told"
    );
}

// A writer learns a read is owed from `needs`, while the gate runs,
// and not from ready's refusal after it (council 000072, F29).
#[test]
fn needs_is_told_a_read_is_owed_of_a_head_that_moves_a_listed_file() {
    let (repo, main) = sided("his-side-owed");
    let moves = cut(&repo, ("topic", &main), &["side/whole.rs"], "moved\n");
    let beside = cut(&repo, ("aside", &main), &["other.rs"], "moved\n");
    let rows = [&moves, &beside].map(|head| owed(&repo, head, &main));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        rows,
        [
            Some(format!(
                "his-side: merge-net ready will say no yes of {} until a his-side reader \
                 has read it: it moves 1 file of tools/merge-net/his-side.txt, where a \
                 change can reach the person (side/whole.rs); ask one to read {moves} \
                 now; {READER}",
                short(&moves)
            )),
            None,
        ],
        "a head that moves a listed file wasn't said to owe a read, with its file and \
         how a reader is asked; or one that moves none was"
    );
}

// The refusal names what a reader is asked to read and the command
// that writes the yes, and ready's log counts each head asked.
#[test]
fn a_head_with_no_read_is_told_its_files_and_the_command_that_writes_one() {
    let files: Vec<String> = (1..=7).map(|at| format!("side/{at}.rs")).collect();
    let one = vec!["side/whole.rs".to_owned()];
    let unread = Read::Wanted { files, said: None };
    let refused = Read::Wanted {
        files: one.clone(),
        said: Some((HEAD.chars().rev().collect(), "failure".to_owned())),
    };
    let stands = Read::Stands {
        files: one.clone(),
        at: HEAD.to_owned(),
        by: BY.to_owned(),
    };
    let unreached = Read::Unreached { files: one };
    let asks = format!(
        "ask a his-side reader to read {HEAD}, who then writes the yes with merge-net \
         his-side-read {HEAD} ID, ID being the id of the message that says so; a \
         his-side reader is a session outside the fence, named by the session that \
         holds the say on what reaches the person, and is asked by a need put to the \
         mesh about \"his-side read\" with the head's whole name; a reader inside the \
         fence says its yes by question to one outside it, who writes it; a head whose \
         every commit undoes a merge that landed on main is asked no read; a head made \
         again from one that bears a yes has it carried by merge-net his-side-read NEW ID \
         --carried OLD, where its listed files are as they were read"
    );
    let moves = "merge-net says no yes of 0123456789ab until a his-side reader has read it: \
                 it moves";
    assert_eq!(
        [
            refusal(HEAD, &unread),
            refusal(HEAD, &refused),
            refusal(HEAD, &unreached)
        ],
        [
            Some(format!(
                "{moves} 7 files of tools/merge-net/his-side.txt, where a change can reach \
                 the person (side/1.rs, side/2.rs, side/3.rs, side/4.rs, side/5.rs and 2 \
                 more), and GitHub holds no status named his-side/read on it, nor on a \
                 commit under it that left those files as they are; {asks}"
            )),
            Some(format!(
                "{moves} 1 file of tools/merge-net/his-side.txt, where a change can reach \
                 the person (side/whole.rs), and the newest status named his-side/read that \
                 GitHub holds, on 76543210fedc, says failure and no yes; {asks}"
            )),
            Some(format!(
                "{moves} 1 file of tools/merge-net/his-side.txt, where a change can reach \
                 the person (side/whole.rs), and none of the 10 newest commits a yes \
                 could stand on bears a status named his-side/read at GitHub, and \
                 merge-net asks no further under a head; {asks}"
            )),
        ],
        "a head with no reader's yes wasn't told its listed files, what GitHub holds or \
         how far it was asked, the command that writes the yes, and who a reader is"
    );
    assert_eq!(
        [refusal(HEAD, &stands), refusal(HEAD, &Read::Unasked)],
        [None, None],
        "a head a reader's yes stands for, or one asked nothing, was refused"
    );
    assert_eq!(
        [
            line(&unread),
            line(&stands),
            line(&unreached),
            line(&Read::Unasked)
        ],
        [
            Some("his-side: asked, 7 files, held: no read stands".to_owned()),
            Some(format!(
                "his-side: asked, 1 file, read at {HEAD} by reader, 2f95756a"
            )),
            Some(format!(
                "his-side: asked, 1 file, held: no read on the {ASKED} newest commits asked"
            )),
            None,
        ],
        "ready's log didn't say a read was asked with the files' count, the commit the \
         yes stands on and who wrote it with which id, or how far a head with none was \
         asked; or it said something of a head asked nothing"
    );
}

// A read main has outrun, and a list left naming nothing, each say
// what stands in the way and what a session does about it.
#[test]
fn a_head_whose_read_main_outran_or_whose_list_names_nothing_is_told_what_to_do() {
    let one = vec!["side/whole.rs".to_owned()];
    let under: String = HEAD.chars().rev().collect();
    let outrun = Read::Outrun {
        files: one.clone(),
        at: under.clone(),
        since: one.clone(),
    };
    let unheld = Read::Unheld { lines: one };
    assert_eq!(
        [refusal(HEAD, &outrun), refusal(HEAD, &unheld)],
        [
            Some(format!(
                "merge-net says no yes of 0123456789ab until a his-side reader has read \
                 what it and origin's main make together: it moves 1 file of \
                 tools/merge-net/his-side.txt, where a change can reach the person \
                 (side/whole.rs), and the read on 76543210fedc was written before \
                 origin's main moved side/whole.rs too, so it covers neither main's \
                 change nor the two joined; take origin's main in where this head is \
                 behind it and push, then ask a his-side reader to read the head that \
                 stands, who writes the yes with merge-net his-side-read SHA ID, SHA \
                 being that head's whole name and ID the id of the message that says so; \
                 {READER}"
            )),
            Some(
                "merge-net says no yes of 0123456789ab while it would leave \
                 tools/merge-net/his-side.txt naming what isn't there: 1 line of it would \
                 name no path in the head (side/whole.rs), each one this head adds or \
                 takes the file of away; in this head, mend each to name where its file \
                 is, strike it, or end it with a ~ of its own where its file is still to \
                 come, then ask merge-net ready again"
                    .to_owned()
            ),
        ],
        "a head whose read main outran wasn't told which file main moved and to have \
         the head that holds it read; or one that leaves a line naming nothing wasn't \
         told the line and the three ways to mend it"
    );
    assert_eq!(
        [line(&outrun), line(&unheld)],
        [
            Some(format!(
                "his-side: asked, 1 file, held: origin's main moved one since the read \
                 at {under}"
            )),
            Some("his-side: asked, held: 1 line of the list would name no path".to_owned()),
        ],
        "ready's log didn't say a head was asked and what it is held for"
    );
}

#[test]
fn a_line_of_the_list_is_a_path_whatever_marks_it_unread_or_still_to_come() {
    let lines = "# a note\n\n  side/whole.rs\nside/folder/ ?\nside/what?\n?\n#side/no.rs\n\
                 side/soon.rs ~\nside/both.rs ? ~\nside/either.rs\t~ ?\nside/so~\n";
    assert_eq!(
        listed(lines),
        [
            ("side/whole.rs", false),
            ("side/folder/", false),
            ("side/what?", false),
            ("?", false),
            ("side/soon.rs", true),
            ("side/both.rs", true),
            ("side/either.rs", true),
            ("side/so~", false),
        ],
        "a note or a blank line was read as a path, a mark was kept on one or dropped a \
         line, a path that ends in a mark's letter was cut, or a line marked as still \
         to come wasn't read as that"
    );
}

// GitHub says a commit's statuses under the name newest first, a
// line each, and the first speaks; what a status leaves unsaid is
// said as that and never taken for a yes.
#[test]
fn the_newest_status_under_the_name_speaks_for_a_commit() {
    let said = |state: &str, by: &str| Some((state.to_owned(), by.to_owned()));
    assert_eq!(
        [
            state("failure\treader\t2f95756a\nsuccess\tother\t11111111"),
            state("success\treader\t2f95756a"),
            state("\t\t"),
            state("success"),
            state(""),
        ],
        [
            said("failure", BY),
            said("success", BY),
            said("no state", "nobody named, no id"),
            said("success", "nobody named, no id"),
            None,
        ],
        "an older status spoke for a commit, a status wasn't read with who wrote it and \
         its id, one that says no state was read as a yes, or a commit with none bore one"
    );
}

// The read is asked, and the yes written, at the repository merge-net
// watches and nowhere else: a checkout of another has no word there.
#[test]
fn a_status_is_read_and_written_only_at_the_repository_merge_net_watches() {
    let sent = RefCell::new(Vec::new());
    let gh = |asked: &[&str]| -> Result<String, String> {
        sent.borrow_mut().push(asked.join(" "));
        Ok("success\treader\t2f95756a".to_owned())
    };
    let (watched, slug) = WATCHED;
    let ours = Ok(slug.to_owned());
    let theirs = Ok("other/name".to_owned());
    let read = [
        state_by(&ours, watched, HEAD, &gh),
        state_by(&theirs, watched, HEAD, &gh),
        state_by(&Err("no origin".to_owned()), watched, HEAD, &gh),
    ];
    let deaf = |_: &[&str]| -> Result<String, String> {
        Err("gh api: no answer within 20 seconds".to_owned())
    };
    let wrote = [
        written_by(ours.clone(), watched, (HEAD, "2f95756a", true), &gh),
        written_by(ours.clone(), watched, (HEAD, "2f95756a", false), &gh),
        written_by(theirs, watched, (HEAD, "2f95756a", true), &gh),
        written_by(ours, watched, (HEAD, "2f95756a", true), &deaf),
    ];
    let written = "api --method POST repos/owner/name/statuses";
    assert_eq!(
        sent.take(),
        [
            format!(
                "api --paginate repos/owner/name/commits/{HEAD}/statuses?per_page=100 --jq \
                 .[] | select(.context == \"his-side/read\") | [.state, .creator.login, \
                 .description] | @tsv"
            ),
            format!(
                "{written}/{HEAD} -f state=success -f context=his-side/read -f \
                 description=2f95756a"
            ),
            format!(
                "{written}/{HEAD} -f state=failure -f context=his-side/read -f \
                 description=2f95756a"
            ),
        ],
        "GitHub wasn't asked for every status of the commit under the name, a page after \
         another, and to write the yes and the no, each once, at the watched repository \
         alone"
    );
    let elsewhere = "origin here is other/name, not the repository merge-net watches \
                     (https://github.com/owner/name)";
    let unwritten = "merge-net wrote nothing on 0123456789ab, so what ready asks of it \
                     stands as it was:";
    assert_eq!(
        read,
        [
            Ok(Some(("success".to_owned(), BY.to_owned()))),
            Err(elsewhere.to_owned()),
            Err("no origin".to_owned()),
        ],
        "a status wasn't read where origin is the watched repository, or one was read as \
         there or as none where origin is another or has no name"
    );
    assert_eq!(
        wrote,
        [
            Ok(()),
            Ok(()),
            Err(format!(
                "{unwritten} {elsewhere}; ask merge-net his-side-read again from a \
                 checkout of the repository merge-net watches"
            )),
            Err(format!(
                "{unwritten} gh api: no answer within 20 seconds; ask merge-net \
                 his-side-read again once GitHub answers, from a session whose gh may \
                 write a status there"
            )),
        ],
        "a yes or a no wasn't written at the watched repository; or one written from a \
         checkout of another, or one GitHub didn't answer, wasn't refused with why and \
         with the way on that fits it"
    );
}
