//! A commit made whole for nix to read, in a clone that keeps only
//! some of its objects.
//!
//! A partial clone, as one cut with `--filter=blob:none`, holds a
//! file's contents only once git has read them: git fetches what it
//! lacks as it goes. Nix reads a flake at a commit through a git
//! library of its own, which fetches nothing. On 8 December `ready`,
//! asked in such a tree, fetched origin's main and handed it to nix,
//! which failed on a file main had changed ("object not found - no
//! match for id"), for main and for the merge alike. Asking again
//! ended the same, until the writer had git compare the head with
//! main, which fetched what main had moved; and it came back each
//! time main moved between that and the ask.
//!
//! So before nix is handed main, or the head, git is asked which of
//! the commit's objects this clone lacks and fetches them from the
//! remote it was cut from. What merges the two is made of both, and
//! of what git writes here. A clone that holds everything is asked
//! the one question and fetches nothing.
//!
//! A clone cut without trees lacks the commit's top folder alone
//! until that is fetched, and then the files under it, so git is
//! asked again after each fetch, a few times at the most.
//!
//! Each fetch is said as it begins and given fifteen minutes: `needs`
//! comes here too, through the judge of an earlier pass, and a remote
//! that stopped answering held it for as long as it stalled, with no
//! word of what it waited on. Git's other reads here still fetch what
//! they lack as they go, with no limit of their own.
//!
//! An ask's other fetch, of main's name (`stands.rs`), is made
//! through this file too ([`again`]): a fetch that failed by a cause
//! that passes is made again, and what those causes are is kept in
//! one place for both. One is a remote that never served the fetch.
//! On 18 December GitHub refused about four connects in ten from
//! every machine for a time, and answered 503 to others: an ask
//! whose every term had passed, 26 minutes of one head's, said no
//! yes on its last fetch of main.

use std::io::{self, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::state::short;
use crate::{git_at, gits};

/// How many times git is asked what a commit still lacks and fetches
/// it. A clone cut without trees takes two: the folders, then the
/// files.
const PASSES: usize = 4;

/// How long one fetch may take, in seconds, and the program that ends
/// it then, the fetch's own children with it. Fifteen minutes, as a
/// build has at the least: a fetch that is ended keeps nothing of
/// what it had, so a limit a slow link can't meet would end every
/// ask the same way. That program takes the fetch into a group of
/// its own, which is how its children end with it, and so a key
/// pressed to stop the ask doesn't stop the fetch: its time does.
const WITHIN: u64 = 900;
const ENDS_IT: &str = "timeout";

/// Has git fetch whatever objects of `commit` the repo at `repo`
/// lacks, and says so. Where it can't, that is said and the ask goes
/// on: nix then fails as it would have, naming the object.
pub fn fetched(repo: &Path, commit: &str) {
    let at = short(commit);
    match made_whole(repo, commit) {
        Ok(0) => {}
        Ok(count) => eprintln!(
            "merge-net: this clone lacked {count} objects of {at}, which git has fetched \
             for nix and the search of its crates to read"
        ),
        Err(why) => eprintln!(
            "merge-net: this clone may lack objects of {at}, as {why}, so nix or the search \
             of its crates may not read it"
        ),
    }
}

/// Fetches what the repo at `repo` lacks of `commit` until it lacks
/// nothing, and counts what it fetched, or says why it still may.
fn made_whole(repo: &Path, commit: &str) -> Result<usize, String> {
    let mut fetched = 0;
    for _ in 0..PASSES {
        let lacking = lacking(repo, commit)?;
        if lacking.is_empty() {
            return Ok(fetched);
        }
        fetch(repo, &lacking)?;
        fetched += lacking.len();
    }
    match lacking(repo, commit)?.len() {
        0 => Ok(fetched),
        left => Err(format!("it lacks {left} still after {PASSES} fetches")),
    }
}

/// The objects of `commit`, its tree and every file under it, that
/// the repo at `repo` doesn't hold, as git names them. Git is told to
/// print what is missing rather than fetch it one object at a time.
fn lacking(repo: &Path, commit: &str) -> Result<Vec<String>, String> {
    let asked = [
        "rev-list",
        "--objects",
        "--no-walk",
        "--missing=print",
        "--end-of-options",
        commit,
    ];
    missing(&git_at(repo, &asked)?)
}

/// The objects `listed`, what git printed of a commit's, marks as
/// missing. Anything so marked that is no object's name is why not:
/// each goes to a fetch as what to ask the remote for.
fn missing(listed: &str) -> Result<Vec<String>, String> {
    let named = |object: &str| {
        let hex = object.bytes().all(|byte| byte.is_ascii_hexdigit());
        if hex && matches!(object.len(), 40 | 64) {
            Ok(object.to_owned())
        } else {
            Err(format!("git named {object:?} as an object it lacks"))
        }
    };
    let marked = listed.lines().filter_map(|line| line.strip_prefix('?'));
    marked.map(named).collect()
}

/// Fetches `objects` into the repo at `repo` from the remote its
/// partial clone was cut from, in one fetch, as git itself fetches
/// what it lacks: asking for those objects alone, with no tags, no
/// negotiation, no ref moved and nothing asked at a terminal, and
/// with the folders under any folder it names but no file's contents
/// beside the ones named.
fn fetch(repo: &Path, objects: &[String]) -> Result<(), String> {
    let fetch = || fetch_given(repo, objects, (ENDS_IT, WITHIN));
    again(&fetch, &pause, &|line| eprintln!("merge-net: {line}"))
}

/// [`fetch`], ended by the program `ends_it` where it isn't done
/// `within` seconds. Where that program isn't on this machine, as
/// on a Mac that has no `timeout`, git is run with no limit, as it
/// was before there was one.
fn fetch_given(
    repo: &Path,
    objects: &[String],
    (ends_it, within): (&str, u64),
) -> Result<(), String> {
    let from = cut_from(repo)
        .ok_or_else(|| "it names no remote it was cut from as a partial clone".to_owned())?;
    let mut git = gits::git();
    git.arg("-C")
        .arg(repo)
        .args(["-c", "fetch.negotiationAlgorithm=noop", "fetch"])
        .args([
            "--no-tags",
            "--no-write-fetch-head",
            "--recurse-submodules=no",
        ])
        .args(["--filter=blob:none", "--stdin", "--end-of-options", &from])
        .env("GIT_TERMINAL_PROMPT", "0");
    let mut bound = Command::new(ends_it);
    bound
        .args(["-k", "5", &within.to_string()])
        .arg(git.get_program())
        .args(git.get_args());
    for (name, value) in git.get_envs() {
        match value {
            Some(value) => bound.env(name, value),
            None => bound.env_remove(name),
        };
    }
    let (begun, limit) = match begun(&mut bound) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let none = format!("with no limit, as this machine has no `{ends_it}` to end it");
            (begun(&mut git), none)
        }
        other => {
            let stopped = format!("stopped where it isn't done within {within} seconds");
            (other, stopped)
        }
    };
    let mut git = begun.map_err(|error| format!("git didn't run: {error}"))?;
    eprintln!(
        "merge-net: git fetches {} objects this clone lacks from {from}, {limit}",
        objects.len()
    );
    // Dropped once written, so git reads the list's end.
    let named = git.stdin.take().map(|mut names| {
        let list = objects.join("\n") + "\n";
        names.write_all(list.as_bytes())
    });
    let ran = git
        .wait_with_output()
        .map_err(|error| format!("git didn't end: {error}"))?;
    // `timeout` ends 124 where it stopped what it ran. One that didn't
    // stop it kills with its whole group, itself among them, so it
    // ends by that signal and with no code; 137 is a shell's word for
    // the same.
    match ran.status.code() {
        Some(124) => {
            return Err(format!(
                "git fetch from {from} wasn't done within {within} seconds"
            ));
        }
        Some(137) | None => {
            return Err(format!(
                "git fetch from {from} was killed by a signal, as `{ends_it}` does to one \
                 not done within {within} seconds that doesn't stop when told"
            ));
        }
        Some(_) => {}
    }
    // Git's own reason first: one that ended before it read the list
    // leaves a broken pipe, which says nothing of why.
    if !ran.status.success() {
        let why = String::from_utf8_lossy(&ran.stderr);
        let why: Vec<&str> = why.lines().map(str::trim).collect();
        return Err(format!("git fetch from {from} failed: {}", why.join(" ")));
    }
    match named {
        Some(Err(error)) => Err(format!("git wasn't told which: {error}")),
        _ => Ok(()),
    }
}

/// `command` begun, to be told on its input what to fetch, and
/// heard for why it failed.
fn begun(command: &mut Command) -> io::Result<Child> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
}

/// The remote the partial clone at `repo` was cut from, which
/// promises it the objects it lacks: the first its config marks so,
/// or the one an older git named for the whole clone.
fn cut_from(repo: &Path) -> Option<String> {
    let promised = |line: &str| {
        let (key, value) = line.split_once(' ')?;
        let name = key.strip_prefix("remote.")?.strip_suffix(".promisor")?;
        (value == "true").then(|| name.to_owned())
    };
    // Git ends 1 where no key matches, which is a clone that holds
    // everything, or an older git's.
    let marked = git_at(repo, &["config", "--get-regexp", r"^remote\..*\.promisor$"]);
    let marked = marked.ok().and_then(|said| said.lines().find_map(promised));
    marked.or_else(|| git_at(repo, &["config", "--get", "extensions.partialClone"]).ok())
}

/// How many times main is fetched where a fetch beside this one held
/// the lock of the name both write: two asks in two trees of one
/// repository did on 9 December, and the one that lost said no yes.
const FETCHES: usize = 3;

/// Whether `why`, what a failed fetch said, is git saying a fetch
/// beside this one had the name this one writes: its lock was there,
/// or the name was no longer where this fetch read it. Git refuses a
/// name's lock for other causes that never clear, a name in the way
/// of another among them, and those are said at once.
fn lost_lock(why: &str) -> bool {
    let beside = why.contains("but expected") || why.contains("File exists");
    why.contains("cannot lock ref") && beside
}

/// How many times a fetch is made where the remote never served it.
/// Five refused in a row, of connects refused four in ten, is one
/// ask in a hundred.
const ASKS: usize = 5;

/// How long a fetch the remote never served waits before it is made
/// again, in seconds: twelve at the most in one fetch's tries.
const PAUSE: u64 = 3;

/// Whether `why`, what a failed fetch said, is git saying the remote
/// never served it: the connect was refused, in the words of curl,
/// newer and older, and of ssh, or the remote answered that it
/// couldn't, a 5xx. Neither says anything of what the remote holds.
/// What the remote says of the fetch itself, a 4xx among it, is said
/// at once: asked again, it answers the same.
fn unserved(why: &str) -> bool {
    const SAID: [&str; 5] = [
        "Failed to connect to",
        "Could not connect to server",
        "Couldn't connect to server",
        "Connection refused",
        "The requested URL returned error: 5",
    ];
    SAID.iter().any(|said| why.contains(said))
}

/// The wait before a fetch the remote never served is made again.
pub(super) fn pause() {
    std::thread::sleep(std::time::Duration::from_secs(PAUSE));
}

/// Fetch with `fetch`, again where git says another fetch had the
/// name this one writes ([`lost_lock`]), up to [`FETCHES`] times,
/// and where it says the remote never served it ([`unserved`]), up
/// to [`ASKS`] times and after `wait`, saying each with `say`. The
/// fetch that had the name has written main as it read it, so
/// fetching again reads main no older; any other failure is said as
/// it is, and one after a fetch made again says how many were made.
pub(super) fn again<T>(
    fetch: &dyn Fn() -> Result<T, String>,
    wait: &dyn Fn(),
    say: &dyn Fn(&str),
) -> Result<T, String> {
    let mut tried = 1;
    loop {
        match fetch() {
            Err(why) if lost_lock(&why) && tried < FETCHES => {
                tried += 1;
                say(&format!(
                    "a fetch beside this one had main's name in this repository, so \
                     main is fetched again: fetch {tried} of at most {FETCHES}"
                ));
            }
            Err(why) if unserved(&why) && tried < ASKS => {
                tried += 1;
                say(&format!(
                    "{why}: the remote never served that fetch, which says nothing of \
                     what it holds, so it is made again after {PAUSE} seconds: fetch \
                     {tried} of at most {ASKS}"
                ));
                wait();
            }
            Err(why) if tried > 1 => return Err(format!("{why} (fetched {tried} times)")),
            other => return other,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::tests::{commit, git_in, scratch};

    /// A repository that lets a clone leave objects out, holding two
    /// commits, and a clone of it cut with `filter`, which holds none
    /// of the older commit's files.
    pub(crate) fn cut(name: &str, filter: &str) -> (PathBuf, PathBuf) {
        let from = scratch(name);
        git_in(&from, &["config", "uploadpack.allowFilter", "true"]);
        git_in(&from, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
        fs::write(from.join("w"), "zero\n").unwrap();
        fs::create_dir_all(from.join("below")).unwrap();
        fs::write(from.join("below/kept"), "kept\n").unwrap();
        git_in(&from, &["add", "-A"]);
        // An older commit's file, which the clone never holds and no
        // commit asked of has.
        commit(&from, "zero\n");
        commit(&from, "one\n");
        let clone = from.with_extension("clone");
        let _ = fs::remove_dir_all(&clone);
        let url = format!("file://{}", from.display());
        let cut = ["clone", "-q", filter, &url];
        git_in(&from, &[&cut[..], &[clone.to_str().unwrap()]].concat());
        (from, clone)
    }

    /// Main moves two files in `from`, one of them in a folder, and
    /// `clone` fetches its commits: main's commit.
    fn main_moves(from: &Path, clone: &Path) -> String {
        fs::write(from.join("below/more"), "more\n").unwrap();
        git_in(from, &["add", "-A"]);
        let main = commit(from, "two\n");
        git_in(clone, &["fetch", "-q", "origin", "main"]);
        main
    }

    #[test]
    fn a_partial_clone_is_given_what_a_commit_lacks_and_a_whole_one_fetches_nothing() {
        let (from, clone) = cut("whole-from", "--filter=blob:none");
        let main = main_moves(&from, &clone);
        // What a fetch may not move: the clone's refs, its config, and
        // the file a fetch names what it brought in.
        let stands = |repo: &Path| {
            let refs = git_in(repo, &["for-each-ref"]);
            let config = git_in(repo, &["config", "--local", "--list"]);
            let brought = repo.join(".git").join("FETCH_HEAD");
            (refs, config, fs::read_to_string(brought).ok())
        };
        let before = stands(&clone);
        let lacked = lacking(&clone, &main);
        let made = made_whole(&clone, &main);
        let lacks = lacking(&clone, &main);
        let after = stands(&clone);
        let whole = made_whole(&from, &main);
        let unnamed = fetch(&from, &["0".repeat(40)]);
        // An object the remote doesn't hold is a fetch that fails.
        let refused = fetch(&clone, &["1".repeat(40)]);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            (lacked.map(|lacked| lacked.len()), made),
            (Ok(2), Ok(2)),
            "a partial clone wasn't told to lack the two files main moved, and those \
             alone, or they weren't counted as fetched"
        );
        assert_eq!(
            lacks,
            Ok(Vec::new()),
            "a partial clone still lacks objects of the commit nix is handed"
        );
        assert_eq!(
            before, after,
            "the fetch moved a ref of the clone's, its config, or what it last fetched"
        );
        assert_eq!(whole, Ok(0), "a whole clone was told to lack objects");
        assert_eq!(
            unnamed,
            Err("it names no remote it was cut from as a partial clone".to_owned()),
            "a clone that is no partial one was fetched into"
        );
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.starts_with("git fetch from origin failed: ")
                    && why.len() > "git fetch from origin failed: ".len()),
            "a fetch git refused was told as done, or with no reason of git's: {refused:?}"
        );
    }

    // 8 December: in a clone cut without blobs, each weighing of one
    // head asked the remote for 429 commits the rounds and runs kept
    // on that machine named, which other clones had made. Each was a
    // fetch the remote refused, 16 s for one, and an ask that takes
    // 1 min 27 s without them took 25 minutes.
    #[test]
    fn a_commit_a_partial_clone_lacks_is_left_out_and_asked_of_no_remote() {
        let (from, clone) = cut("whole-lacked", "--filter=blob:none");
        // The remote is asked through a program, which leaves a mark.
        let (asker, mark) = (clone.join("asker.sh"), clone.join("asked"));
        fs::write(&asker, format!("touch '{}'\nexit 1\n", mark.display())).unwrap();
        let through = format!("sh '{}'", asker.display());
        git_in(&clone, &["config", "remote.origin.uploadpack", &through]);
        let held = git_in(&clone, &["rev-parse", "HEAD"]);
        let named = ["0123456789abcdef0123456789abcdef01234567".to_owned(), held];
        let said = crate::logged(&clone, &named, &["--format=%H"]);
        let reached = mark.exists();
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            said,
            Some(format!("{}\n", named[1])),
            "git didn't say the commit the clone holds, and that one alone"
        );
        assert!(
            !reached,
            "the clone's remote was asked for a commit the clone lacks, which only \
             another clone's round or run names"
        );
    }

    // A remote that never answers is waited for no longer than the
    // fetch is given; and where no program is there to end it, git
    // fetches with no limit, as it did.
    #[test]
    fn a_fetch_a_remote_never_answers_ends_when_its_time_is_out() {
        let (from, clone) = cut("whole-stalled", "--filter=blob:none");
        let main = main_moves(&from, &clone);
        let lacked = lacking(&clone, &main).unwrap();
        // The remote is asked through a program that sleeps five
        // minutes, far past the second the fetch is given.
        let through = ["config", "remote.origin.uploadpack", "sleep 300 #"];
        git_in(&clone, &through);
        let began = std::time::Instant::now();
        let stalled = fetch_given(&clone, &lacked, (ENDS_IT, 1));
        let took = began.elapsed();
        git_in(&clone, &["config", "--unset", "remote.origin.uploadpack"]);
        let unended = fetch_given(&clone, &lacked, ("no-such-program-ends-it", 1));
        let lacks = lacking(&clone, &main);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            (unended, lacks),
            (Ok(()), Ok(Vec::new())),
            "with no program to end it, the fetch wasn't made as it was before it had a limit"
        );
        assert_eq!(
            stalled,
            Err("git fetch from origin wasn't done within 1 seconds".to_owned()),
            "a fetch its remote never answered wasn't ended and said as that"
        );
        // Two minutes is over a hundred times what the second needs on
        // a quiet machine, and under half of what the remote sleeps:
        // load can't fail this, and a wait for the remote can't pass it.
        assert!(
            took < std::time::Duration::from_secs(120),
            "the fetch was told as ended, but the ask waited {took:?} on what the remote \
             left running"
        );
    }

    // Its top folder is all such a clone lacks of a commit at first,
    // and the files under it show as lacking only once that is held.
    #[test]
    fn a_clone_cut_without_trees_is_asked_again_until_it_lacks_nothing() {
        let (from, clone) = cut("whole-treeless", "--filter=tree:0");
        let main = main_moves(&from, &clone);
        let lacked = lacking(&clone, &main);
        let made = made_whole(&clone, &main);
        let lacks = lacking(&clone, &main);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            lacked.map(|lacked| lacked.len()),
            Ok(1),
            "a clone cut without trees wasn't told to lack the commit's top folder alone"
        );
        assert!(
            made.as_ref().is_ok_and(|fetched| *fetched > 1) && lacks == Ok(Vec::new()),
            "a clone cut without trees still lacks objects of the commit nix is handed, \
             or one fetch was taken as enough: {made:?} {lacks:?}"
        );
    }

    #[test]
    fn what_git_marks_as_missing_that_is_no_object_is_asked_of_no_remote() {
        let (short, long) = ("a".repeat(40), "0123456789abcdefABCDEF".repeat(3));
        let long = &long[..64];
        let held = format!("{short}\n{short} a path\n");
        assert_eq!(
            missing(&format!("{held}?{short}\n?{long}\n")),
            Ok(vec![short.clone(), long.to_owned()]),
            "the objects git marked as missing weren't those read, each by its name"
        );
        assert_eq!(
            missing(&held),
            Ok(Vec::new()),
            "an object held was read as missing"
        );
        for odd in [
            "refs/heads/main",
            "+refs/heads/*:refs/heads/*",
            &short[1..],
            "",
        ] {
            let read = missing(&format!("?{short}\n?{odd}\n"));
            assert_eq!(
                read,
                Err(format!("git named {odd:?} as an object it lacks")),
                "what is no object's name went on to be asked of a remote"
            );
        }
    }

    /// What [`again`] gave of a fetch that fails `fails` times, saying
    /// `why`, and then passes, with how many fetches were made, how
    /// many of them were said and how many waits were taken.
    fn fetched(fails: usize, why: &str) -> (Result<(), String>, usize, usize, usize) {
        let (made, said, waited) = (RefCell::new(0), RefCell::new(0), RefCell::new(0));
        let fetch = || {
            *made.borrow_mut() += 1;
            if *made.borrow() > fails {
                Ok(())
            } else {
                Err(why.to_owned())
            }
        };
        let came = again(&fetch, &|| *waited.borrow_mut() += 1, &|_| {
            *said.borrow_mut() += 1;
        });
        (
            came,
            made.into_inner(),
            said.into_inner(),
            waited.into_inner(),
        )
    }

    #[test]
    fn a_fetch_that_lost_the_names_lock_is_made_again_and_any_other_failure_said() {
        // What git said to the ask that lost, on 9 December.
        let lost = "git fetch --quiet origin main failed: error: cannot lock ref \
                    'refs/remotes/origin/main': is at b404c026 but expected 68ebc000";
        // A name git can't lock for a cause that never clears.
        let stuck = "error: cannot lock ref 'refs/remotes/origin/main/x': \
                     'refs/remotes/origin/main' exists; cannot create it";
        assert_eq!(
            [fetched(0, lost), fetched(1, lost), fetched(2, lost)],
            [(Ok(()), 1, 0, 0), (Ok(()), 2, 1, 0), (Ok(()), 3, 2, 0)],
            "a fetch that lost the lock of main's name to one beside it wasn't made \
             again, or that wasn't said, or one that passed was, or it waited"
        );
        assert_eq!(
            [fetched(3, lost), fetched(1, stuck)],
            [
                (Err(format!("{lost} (fetched 3 times)")), FETCHES, 2, 0),
                (Err(stuck.to_owned()), 1, 0, 0)
            ],
            "a fetch that kept losing the lock was made without end or its failure \
             didn't say how often, or a name git can never lock was fetched again"
        );
    }

    #[test]
    fn a_fetch_the_remote_never_served_is_made_again_after_a_wait_and_its_no_said_at_once() {
        // What git said on 18 December where GitHub refused the connect.
        let refused = "git fetch --quiet origin main failed: fatal: unable to access \
                       'https://github.com/Jitsusama/core.nix.git/': Failed to connect to \
                       github.com port 443 after 50 ms: Could not connect to server";
        // The same of an older curl, and of ssh.
        let older = "fatal: unable to access 'https://example.com/a.git/': Failed to \
                     connect to example.com port 443: Connection refused";
        let ssh = "ssh: connect to host example.com port 22: Connection refused";
        // What git said that evening where GitHub answered that it couldn't.
        let busy = "fatal: unable to access 'https://github.com/Jitsusama/core.nix.git/': \
                    The requested URL returned error: 503";
        for why in [refused, older, ssh, busy] {
            assert_eq!(
                [fetched(1, why), fetched(4, why)],
                [(Ok(()), 2, 1, 1), (Ok(()), 5, 4, 4)],
                "a fetch the remote never served wasn't made again until it was, or \
                 that wasn't said each time, or no wait came before each: {why}"
            );
            assert_eq!(
                fetched(5, why),
                (Err(format!("{why} (fetched 5 times)")), ASKS, 4, 4),
                "a fetch the remote kept not serving was made without end, or its \
                 failure didn't say how often it was made: {why}"
            );
        }
        // What the remote says of the fetch itself: asked again, the same.
        let gone = "fatal: unable to access 'https://example.com/a.git/': The requested \
                    URL returned error: 404";
        let shut = "fatal: unable to access 'https://example.com/a.git/': The requested \
                    URL returned error: 403";
        let unknown = "fatal: Authentication failed for 'https://example.com/a.git/'";
        for why in [gone, shut, unknown] {
            assert_eq!(
                fetched(1, why),
                (Err(why.to_owned()), 1, 0, 0),
                "a no the remote gave of the fetch itself was asked for again: {why}"
            );
        }
        let said = RefCell::new(Vec::new());
        let fetch = || Err::<(), _>(busy.to_owned());
        let hear = |line: &str| said.borrow_mut().push(line.to_owned());
        let _ = again(&fetch, &|| {}, &hear);
        let said = said.into_inner();
        assert!(
            said.len() == 4
                && said[0].starts_with(busy)
                && said[0].ends_with("after 3 seconds: fetch 2 of at most 5")
                && said[3].ends_with("fetch 5 of at most 5"),
            "a fetch made again wasn't said with git's own words for why, the wait \
             and which fetch of how many it is: {said:?}"
        );
    }

    #[test]
    fn main_is_fetched_again_where_gits_own_words_say_its_names_lock_is_held() {
        use crate::ready::stands::mains_head_in;
        let from = scratch("fetch-lock");
        let put = |words: &str| {
            fs::write(from.join("w"), words).unwrap();
            git_in(&from, &["add", "w"]);
            git_in(&from, &["commit", "-qm", words.trim()]);
            git_in(&from, &["rev-parse", "HEAD"])
        };
        put("one\n");
        let clone = from.with_extension("clone");
        let _ = fs::remove_dir_all(&clone);
        let to = clone.to_str().unwrap();
        git_in(&from, &["clone", "-q", from.to_str().unwrap(), to]);
        let main = put("two\n");
        // A fetch beside this one, part way: the lock of main's name.
        let lock = clone.join(".git/refs/remotes/origin/main.lock");
        fs::create_dir_all(lock.parent().unwrap()).unwrap();
        fs::write(&lock, "").unwrap();
        let held = mains_head_in(&clone);
        fs::remove_file(&lock).unwrap();
        let free = mains_head_in(&clone);
        let _ = fs::remove_dir_all(&from);
        let _ = fs::remove_dir_all(&clone);
        assert!(
            held.as_ref()
                .is_err_and(|why| lost_lock(why) && why.ends_with("(fetched 3 times)")),
            "what git itself says of a name whose lock is held isn't read as a lock \
             lost, or main wasn't fetched again for it: {held:?}"
        );
        assert_eq!(
            free,
            Ok(main),
            "main wasn't read as origin has it once the name's lock was free"
        );
    }
}
