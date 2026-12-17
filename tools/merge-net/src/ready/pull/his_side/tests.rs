//! Cases for the read `ready` asks of a head that moves a file on the
//! person's side.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::tests::{git_in, scratch};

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

/// A GitHub that holds each status of `held`, a commit and the state
/// of its newest read.
fn holding<'a>(
    held: &'a [(&'a str, &'a str)],
) -> impl Fn(&str) -> Result<Option<String>, String> + 'a {
    move |sha| {
        let found = held.iter().find(|(commit, _)| *commit == sha);
        Ok(found.map(|(_, state)| (*state).to_owned()))
    }
}

/// What `read` came to, in words: the files asked of and the commit
/// it turns on.
fn outcome(read: Result<Read, String>) -> String {
    match read {
        Ok(Read::Unasked) => "unasked".to_owned(),
        Ok(Read::Stands { files, at }) => format!("{} read at {at}", files.join(" ")),
        Ok(Read::Wanted { files, said: None }) => format!("{} unread", files.join(" ")),
        Ok(Read::Wanted {
            files,
            said: Some((at, state)),
        }) => format!("{} said {state} at {at}", files.join(" ")),
        Err(why) => format!("no answer: {why}"),
    }
}

// The list origin's main holds decides who is asked, and nothing the
// head says of itself: a head that takes its file off the list is
// asked all the same, and one that moves the list alone isn't.
#[test]
fn a_read_is_asked_only_of_a_head_that_moves_a_file_mains_list_names() {
    let (repo, main) = sided("his-side-asked");
    let asked = Cell::new(0);
    let none = |_: &str| -> Result<Option<String>, String> {
        asked.set(asked.get() + 1);
        Ok(None)
    };
    let moving = |files: &[&str]| {
        let head = cut(&repo, ("topic", &main), files, "moved\n");
        outcome(judged(&repo, &head, &main, &none))
    };
    let rows = [
        moving(&["other.rs", "side/new.rs"]),
        moving(&["side/whole.rs"]),
        moving(&["other.rs", "side/folder/in.rs"]),
        moving(&["side/unread.rs"]),
        moving(&[
            "side/folder/tests.rs",
            "side/folder/tests/case.rs",
            "side/folder/README.md",
        ]),
        moving(&[LIST]),
        moving(&[LIST, "side/whole.rs"]),
    ];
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
            "side/whole.rs unread",
        ],
        "a read wasn't asked of exactly the heads that move a file main's list names: one \
         it names whole, one under a folder it names that is no test or README, and one \
         whose line is marked unread; or a head that moves the list too was let off it"
    );
    assert_eq!(
        asked.get(),
        4,
        "GitHub was asked of a head no read is asked of, or not asked of one that is"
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
    let silent = |_: &str| -> Result<Option<String>, String> { Err("no route".to_owned()) };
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
    let none = |_: &str| -> Result<Option<String>, String> {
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
        files: one,
        at: HEAD.to_owned(),
    };
    let asks = format!(
        "ask a his-side reader to read {HEAD}, who then writes the yes with merge-net \
         his-side-read {HEAD} ID, ID being the id of the message that says so"
    );
    let moves = "merge-net says no yes of 0123456789ab until a his-side reader has read it: \
                 it moves";
    assert_eq!(
        [refusal(HEAD, &unread), refusal(HEAD, &refused)],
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
        ],
        "a head with no reader's yes wasn't told its listed files, what GitHub holds and \
         the command that writes the yes"
    );
    assert_eq!(
        [refusal(HEAD, &stands), refusal(HEAD, &Read::Unasked)],
        [None, None],
        "a head a reader's yes stands for, or one asked nothing, was refused"
    );
    assert_eq!(
        [line(&unread), line(&stands), line(&Read::Unasked)],
        [
            Some("his-side: asked, 7 files, held: no read stands".to_owned()),
            Some(format!("his-side: asked, 1 file, read at {HEAD}")),
            None,
        ],
        "ready's log didn't say a read was asked with the files' count and the commit the \
         yes stands on, or said something of a head asked nothing"
    );
}

#[test]
fn a_line_of_the_list_is_a_path_whatever_marks_it_unread() {
    assert_eq!(
        listed("# a note\n\n  side/whole.rs\nside/folder/ ?\nside/what?\n?\n#side/no.rs\n"),
        ["side/whole.rs", "side/folder/", "side/what?", "?"],
        "a note or a blank line was read as a path, a mark of unread was kept on one or \
         dropped a line, or a path that ends in a question mark was cut"
    );
}

// GitHub lists a commit's statuses newest first, of every name.
#[test]
fn the_newest_status_under_the_name_speaks_for_a_commit() {
    let named = |state: &str| format!("{{\"context\":\"{CONTEXT}\",\"state\":\"{state}\"}}");
    let other = "{\"context\":\"merge-net/ready\",\"state\":\"success\"}";
    let newest = format!("[{other},{},{}]", named("failure"), named("success"));
    assert_eq!(
        [state(&newest), state(&format!("[{other}]")), state("[]")],
        [Ok(Some("failure".to_owned())), Ok(None), Ok(None)],
        "an older status, or one of another name, spoke for a commit"
    );
    assert!(
        state("{}").is_err() && state("not json").is_err(),
        "an answer that is no list of statuses was read as a commit with none"
    );
}

// The read is asked, and the yes written, at the repository merge-net
// watches and nowhere else: a checkout of another has no word there.
#[test]
fn a_status_is_read_and_written_only_at_the_repository_merge_net_watches() {
    let sent = RefCell::new(Vec::new());
    let gh = |asked: &[&str]| -> Result<String, String> {
        sent.borrow_mut().push(asked.join(" "));
        Ok(format!(
            "[{{\"context\":\"{CONTEXT}\",\"state\":\"success\"}}]"
        ))
    };
    let (watched, slug) = WATCHED;
    let ours = Ok(slug.to_owned());
    let theirs = Ok("other/name".to_owned());
    let read = [
        state_by(&ours, watched, HEAD, &gh),
        state_by(&theirs, watched, HEAD, &gh),
        state_by(&Err("no origin".to_owned()), watched, HEAD, &gh),
    ];
    let wrote = [
        written_by(ours, watched, (HEAD, "2f95756a"), &gh),
        written_by(theirs, watched, (HEAD, "2f95756a"), &gh),
    ];
    assert_eq!(
        sent.take(),
        [
            format!("api repos/owner/name/commits/{HEAD}/statuses?per_page=100"),
            format!(
                "api --method POST repos/owner/name/statuses/{HEAD} -f state=success -f \
                 context=his-side/read -f description=2f95756a"
            ),
        ],
        "GitHub wasn't asked for the commit's statuses and to write the yes, each once, at \
         the watched repository alone"
    );
    let elsewhere = "origin here is other/name, not the repository merge-net watches \
                     (https://github.com/owner/name)";
    assert_eq!(
        read,
        [
            Ok(Some("success".to_owned())),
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
            Err(format!(
                "merge-net wrote no read on 0123456789ab, so ready still asks one of it: \
                 {elsewhere}; ask merge-net his-side-read again from a checkout that can \
                 write a status at GitHub"
            )),
        ],
        "a yes written from a checkout of another repository wasn't refused with why"
    );
}
