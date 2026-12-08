//! Handing an ask to main's own merge-net. `ready` hears only the
//! merge-net origin's main builds (`built.rs`), and one that was older
//! refused and told its writer to build main's, ask `needs` with it and
//! ask again. Since writers merge their own changes that refusal came
//! whenever merge-net itself had just moved on main: on 7 December, in
//! one hour, four asks over three changes were refused or made twice for
//! it, each a build by hand and a second ask minutes after the first.
//!
//! So an older merge-net now does those steps itself: it builds main's
//! with nix, asks it `needs` where that answers from what a passed run
//! kept ([`unasked`]), and hands it the ask, ending on its yes or no. What
//! main's prints of `ready` is the answer, never read here, and its
//! last line is still the one line a caller keeps. The merge-net handed
//! to is told so ([`HANDED`]), and where it finds itself older too, as
//! when main moved again while it was built, it refuses as before
//! rather than build a third, and says to ask again: one ask builds at
//! most once. Where nix can't build it, the refusal is the old one,
//! with why.
//!
//! The program run is one nix built from what the checkout calls
//! origin's main, so the hand-over is made only where origin is the
//! repository merge-net watches ([`elsewhere`]): in a clone of
//! another's, an older merge-net refuses as before and a person reads
//! the step before running it. The build is a pure evaluation, the
//! system said by this program, and the program is run by the path in
//! nix's store that nix printed.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use super::built::{expression, system, unwritable};
use super::merged::{STOPPED, UNRUN, stopped_within};
use crate::git;
use crate::state::short;

/// Set for the merge-net an ask is handed to.
pub const HANDED: &str = "MERGE_NET_HANDED";

/// How long main's merge-net may take to build, in seconds. It took 105
/// at its longest on 7 December, beside three gates, and 3 where the
/// store already held it.
const WITHIN: &str = "900";

/// What a merge-net handed the ask says last where it is older than
/// origin's main at `main` too. The step its refusal names still
/// serves, but the ask made again does it without a hand. Why it is
/// older isn't known here, so the likely cause is said as that, and
/// the one case asking again doesn't mend is named.
fn again(main: &str) -> String {
    format!(
        "the merge-net handed this ask is older than origin's main ({}) too, as where main \
         moved while it was built: ask merge-net ready again, which builds main's as it is \
         then, unless {HANDED} was set by hand",
        short(main)
    )
}

/// Where nix keeps what it builds.
const STORE: &str = "/nix/store/";

/// What nix is given to build the merge-net `main` holds from the
/// repository at `root`, for `system`, and print where it is.
fn build_args(root: &str, main: &str, system: &str) -> Vec<String> {
    ["build", "--no-link", "--print-out-paths", "--expr"]
        .map(str::to_owned)
        .into_iter()
        .chain([expression(root, main, system)])
        .collect()
}

/// The merge-net nix built, by the path under `store` it `printed`
/// last, or why none is there. A path with a part that steps up a
/// folder may begin in the store and end outside it, and is none.
fn program(printed: &str, store: &str) -> Result<PathBuf, String> {
    let path = printed
        .lines()
        .map(str::trim)
        .rfind(|line| line.starts_with(store))
        .ok_or_else(|| format!("nix built it and printed no path under {store}"))?;
    if Path::new(path)
        .components()
        .any(|part| part == Component::ParentDir)
    {
        return Err(format!("nix printed a path that leaves {store}: {path:?}"));
    }
    let program = Path::new(path).join("bin/merge-net");
    if program.is_file() {
        Ok(program)
    } else {
        Err(format!("nix built no program at {}", program.display()))
    }
}

/// Build the merge-net `main` holds with `nix`, which says what it does
/// as it goes, and give its program.
fn built(nix: &mut Command, root: &str, main: &str) -> Result<PathBuf, String> {
    // The path is written into what nix reads as its own language.
    if unwritable(root) {
        return Err(format!(
            "the checkout's path ({root:?}) holds a quote, a backslash, a dollar or a line's \
             end, which nix would read as its own"
        ));
    }
    let ran = nix
        .args(build_args(root, main, &system()))
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("timeout, which bounds nix, couldn't be run: {error}"))?;
    match ran.status.code() {
        Some(0) => program(&String::from_utf8_lossy(&ran.stdout), STORE),
        Some(code) if STOPPED.contains(&code) => {
            Err(format!("nix was stopped, not done within {WITHIN} seconds"))
        }
        // On a Mac this is the first place `ready` needs timeout, and
        // one that found no nix was said as nix's own failure.
        Some(code) if UNRUN.contains(&code) => {
            Err(format!("timeout couldn't run nix ({})", ran.status))
        }
        _ => Err(format!("nix ended with {}", ran.status)),
    }
}

/// What an ask is handed on by.
pub struct Hand<'a> {
    /// Whether this merge-net was itself handed the ask.
    pub handed: bool,
    /// Why the ask isn't handed on from this checkout, where it isn't
    /// ([`elsewhere`]).
    pub elsewhere: Option<String>,
    /// Why `needs` isn't asked of the commit, where it isn't
    /// ([`unasked`]).
    pub unasked: Option<String>,
    /// Builds main's merge-net and gives its program.
    pub build: &'a dyn Fn() -> Result<PathBuf, String>,
    /// The command that runs a program.
    pub run: &'a dyn Fn(&Path) -> Command,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// Ask main's merge-net `needs`, saying each line it answers, since the
/// one line a caller of `ready` keeps is `ready`'s own. One that can't
/// answer is said, and `ready` is asked all the same: its refusal names
/// what is owed. It is told that `ready` asks (`gated.rs`'s
/// `ASKED_BY_READY`), as it is where main's `ready` asks it itself: no
/// writer ran it, so its line isn't one that says he read a step.
fn needs(program: &Path, hand: &Hand) {
    let asked = (hand.run)(program)
        .arg("needs")
        .env(crate::gated::ASKED_BY_READY, "1")
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    match asked {
        Ok(ran) => {
            for line in String::from_utf8_lossy(&ran.stdout).lines() {
                // Its words are said as its words, with nothing in them
                // a terminal would take as an order.
                let line = super::plainly(line);
                (hand.say)(&format!("main's merge-net needs: {line}"));
            }
            if !ran.status.success() {
                (hand.say)(&format!(
                    "main's merge-net couldn't say what this head needs ({}), so its ready \
                     speaks by what was heard before",
                    ran.status
                ));
            }
        }
        Err(error) => (hand.say)(&format!(
            "main's merge-net couldn't be asked needs: {error}"
        )),
    }
}

/// A repository's address with what git lets one write differently
/// taken off: `https` or `ssh` before it, a user before the host, the
/// colon of ssh's short form, the host's capitals, and `.git` or a
/// slash after it. Any other is given as it is, so it is the same as
/// nothing but itself: a `file` address among them, whose host git
/// drops, so `file://HOST/a` is the folder `/a` on this machine and
/// never the repository HOST serves.
fn plain(url: &str) -> String {
    let url = url.trim().trim_end_matches('/');
    let url = url.strip_suffix(".git").unwrap_or(url);
    let (host, path) = match url.split_once("://") {
        Some(("https" | "ssh", rest)) => rest.split_once('/').unwrap_or((rest, "")),
        Some(_) => return url.to_owned(),
        None => match url.split_once(':') {
            Some((host, path)) if !host.contains('/') => (host, path),
            _ => return url.to_owned(),
        },
    };
    let host = host.rsplit('@').next().unwrap_or(host);
    format!(
        "{}/{}",
        host.to_ascii_lowercase(),
        path.trim_start_matches('/')
    )
}

/// Why an ask isn't handed on from a checkout whose own config names
/// `origin` as its origin, or nothing where that is the repository
/// merge-net watches (`watched`), compared whole. What the checkout
/// calls origin's main is built and run, and a clone of another's
/// repository would have another's program run by asking `ready`.
/// Two things stay the asker's own to set and aren't held here: the
/// repository `MERGE_NET_REPOSITORY` names as watched, and an
/// `insteadOf` in the asker's or the machine's git config, which turns
/// the fetch elsewhere while the address read here stays the same.
fn elsewhere(origin: Option<&str>, watched: &str) -> Option<String> {
    match origin {
        Some(origin) if plain(origin) == plain(watched) => None,
        Some(origin) => Some(format!(
            "origin here is {origin:?}, not the repository merge-net watches ({watched}), so \
             its main's merge-net isn't built and run in this one's place"
        )),
        None => Some(format!(
            "this checkout's own config names no origin, so nothing says it is the \
             repository merge-net watches ({watched}), and its main's merge-net isn't built \
             and run in this one's place"
        )),
    }
}

/// Why main's `needs` isn't asked of `commit`, or nothing where it is.
/// `needs` speaks of the commit checked out, keeps its names only for a
/// tree with no edits, and answers from what was kept only where a run
/// passed at the commit (`record` holds its lines). Asked elsewhere it
/// would keep an answer with no names over one that has them, or
/// evaluate the tree, with no limit, ahead of a refusal `ready` gives
/// at once.
fn unasked(commit: &str, checked_out: bool, clean: bool, record: &str) -> Option<String> {
    let name = short(commit);
    if !checked_out {
        return Some(format!(
            "{name} isn't the commit checked out, which is the one needs speaks of"
        ));
    }
    if !clean {
        return Some(
            "the tree holds edits or files of its own, which no run at the commit saw, and \
             needs keeps no names for such a tree"
                .to_owned(),
        );
    }
    if record.trim().is_empty() {
        return Some(format!(
            "no run is kept as passed at {name} here, so needs would evaluate the tree \
             ahead of what ready says at once"
        ));
    }
    None
}

/// Hand the ask of `commit` to the merge-net `main` builds, this one
/// being older, and give how it ended: 1 with the `refusal` where this
/// one was handed the ask itself, the checkout is another repository's
/// or main's can't be built.
pub fn handed(commit: &str, main: &str, refusal: &str, hand: &Hand) -> u8 {
    if hand.handed {
        (hand.say)(refusal);
        (hand.say)(&again(main));
        return 1;
    }
    if let Some(why) = &hand.elsewhere {
        (hand.say)(why);
        (hand.say)(refusal);
        return 1;
    }
    (hand.say)(&format!(
        "this merge-net isn't the one origin's main ({}) builds, so main's is built and \
         asked in its place",
        short(main)
    ));
    let program = match (hand.build)() {
        Ok(program) => program,
        Err(why) => {
            (hand.say)(&format!("main's merge-net wasn't built here: {why}"));
            (hand.say)(refusal);
            return 1;
        }
    };
    // A log of the ask holds what ran: no command is seen between.
    (hand.say)(&format!(
        "main's merge-net, built at {main}, is {}, which is run",
        program.display()
    ));
    match &hand.unasked {
        None => needs(&program, hand),
        Some(why) => (hand.say)(&format!("main's merge-net isn't asked needs, as {why}")),
    }
    let ended = (hand.run)(&program)
        .args(["ready", commit])
        .env(HANDED, "1")
        .status();
    match ended {
        Ok(status) => {
            let code = status.code().and_then(|code| u8::try_from(code).ok());
            // An end no exit code says, as by a signal, is no yes, and
            // the last line says so, since main's own last line then
            // speaks of whatever it was doing.
            code.unwrap_or_else(|| {
                (hand.say)(&format!(
                    "main's merge-net ended with no answer ({status}), so nothing is known \
                     of {}: ask again",
                    short(commit)
                ));
                1
            })
        }
        Err(error) => {
            (hand.say)(&format!("main's merge-net couldn't be run: {error}"));
            (hand.say)(refusal);
            1
        }
    }
}

/// [`handed`], of the ask of `commit` made where `ready` was asked,
/// refused by this merge-net with `refusal`.
pub fn on(commit: &str, main: &str, refusal: &str) -> ExitCode {
    let build = || {
        let root = git(&["rev-parse", "--show-toplevel"])?;
        built(&mut stopped_within(WITHIN), &root, main)
    };
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let origin = git(&["config", "--local", "--get", "remote.origin.url"]);
    let hand = Hand {
        handed: std::env::var_os(HANDED).is_some(),
        elsewhere: elsewhere(origin.as_deref().ok(), &watched),
        unasked: unasked(
            commit,
            git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit),
            git(&["status", "--porcelain"]).is_ok_and(|status| status.is_empty()),
            &super::record(commit),
        ),
        build: &build,
        run: &|program| Command::new(program),
        say: &|line| eprintln!("merge-net: {line}"),
    };
    // `ready` ends on a yes or a no, the two the commands' table gives
    // a question, so whatever else main's ended with is a no here: no
    // number of another program's becomes this one's end.
    match handed(commit, main, refusal, &hand) {
        0 => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::*;
    use crate::ready::merged::tests::stand_in;

    const REFUSAL: &str = "this merge-net isn't the one origin's main builds; build main's";

    /// A folder of `name`'s own holding a merge-net that keeps what it
    /// is asked and whether it was told the ask was handed, answers
    /// `needs` with a line and as `needs` says, and ends `ready` as
    /// `ready` says. It is read by sh rather than run itself, so no
    /// test writing a program of its own can leave it busy as it starts.
    fn mains(name: &str, needs: u8, ready: u8) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("merge-net-handed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("bin")).expect("the stand-in's folder");
        let at = folder.display();
        let script = format!(
            "printf '%s|%s\\n' \"$*\" \"${{{HANDED}-untold}}\" >> '{at}/asked'\n\
             case \"$1\" in\n\
             needs) echo \"${{{}-untold}}\" > '{at}/needs-told'; echo vm-one; exit {needs} ;;\n\
             *) exit {ready} ;;\n\
             esac\n",
            crate::gated::ASKED_BY_READY
        );
        fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
        folder
    }

    /// What the stand-in in `folder` was asked, a line each.
    fn asked(folder: &Path) -> Vec<String> {
        // One never asked kept nothing, which reads as no lines.
        let kept = fs::read_to_string(folder.join("asked")).unwrap_or_default();
        kept.lines().map(str::to_owned).collect()
    }

    /// Hand an ask of `abc` on by the stand-in in `folder`, as a
    /// merge-net `handed` the ask or not, at a commit `checked_out` or
    /// not, and give how it ended with what was said.
    fn hand_on(folder: &Path, handed_here: bool, checked_out: bool) -> (u8, Vec<String>) {
        let said = RefCell::new(Vec::new());
        let hand = Hand {
            handed: handed_here,
            elsewhere: None,
            unasked: unasked("abc", checked_out, true, "a run"),
            build: &|| Ok(folder.join("bin/merge-net")),
            run: &|program| {
                let mut sh = Command::new("sh");
                sh.arg(program);
                sh
            },
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        let ended = handed("abc", "0123456789abcdef", REFUSAL, &hand);
        (ended, said.into_inner())
    }

    #[test]
    fn an_older_merge_net_asks_mains_needs_then_ready_and_ends_as_it_ends() {
        for (ready, name) in [(0, "yes"), (1, "no"), (64, "wrongly")] {
            let folder = mains(name, 0, ready);
            let (ended, said) = hand_on(&folder, false, true);
            assert_eq!(ended, ready, "the ask didn't end as main's did: {said:?}");
            assert_eq!(
                asked(&folder),
                ["needs|untold", "ready abc|1"],
                "main's wasn't asked needs and then ready of the commit, told it was handed"
            );
            // A needs never asked kept nothing, which reads as untold.
            let told = fs::read_to_string(folder.join("needs-told")).unwrap_or_default();
            assert_eq!(
                told, "1\n",
                "main's needs wasn't told that ready asks, so its line reads as its writer's"
            );
            assert!(
                said.iter()
                    .any(|line| line.contains("main's is built and asked")),
                "nothing says the ask was handed on: {said:?}"
            );
            let ran = format!(
                "main's merge-net, built at 0123456789abcdef, is {}, which is run",
                folder.join("bin/merge-net").display()
            );
            assert!(
                said.contains(&ran),
                "the program run and the main it was built at aren't said whole: {said:?}"
            );
            assert!(
                said.iter()
                    .any(|line| line == "main's merge-net needs: vm-one"),
                "what needs answered isn't said, or went where ready's one line goes: {said:?}"
            );
            assert!(
                !said.iter().any(|line| line == REFUSAL),
                "an ask handed on was refused too: {said:?}"
            );
            assert_eq!(
                said.last().map(String::as_str),
                Some("main's merge-net needs: vm-one"),
                "something is said after main's ready ends, over the one line a caller keeps"
            );
            let _ = fs::remove_dir_all(&folder);
        }
    }

    #[test]
    fn a_printed_path_that_leaves_the_store_is_no_program() {
        for printed in ["/store/a/../../home/bin", "/store/..", "/store/a/.."] {
            let found = program(printed, "/store/");
            assert!(
                found
                    .as_ref()
                    .is_err_and(|why| why.contains("leaves /store/")),
                "{printed} was taken as a path in the store: {found:?}"
            );
        }
    }

    #[test]
    fn a_mains_ready_ended_by_a_signal_is_a_no_that_says_so_last() {
        let folder = mains("signalled", 0, 0);
        let script =
            "case \"$1\" in needs) printf 'a\\033b\\342\\200\\256c\\n' ;; *) kill -9 $$ ;; esac\n";
        fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
        let (ended, said) = hand_on(&folder, false, true);
        assert_eq!(
            ended, 1,
            "a ready a signal ended was taken as its answer: {said:?}"
        );
        assert!(
            said.last().is_some_and(|line| {
                line.contains("ended with no answer") && line.ends_with("abc: ask again")
            }),
            "the last line doesn't say main's ended with no answer: {said:?}"
        );
        assert!(
            said.iter()
                .any(|line| line == "main's merge-net needs: a b c"),
            "what needs answered reached the terminal with its escape: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_checkout_of_another_repository_is_refused_as_before_and_builds_nothing() {
        const WATCHED: &str = "https://github.com/Owner/core.nix";
        for same in [
            "https://github.com/Owner/core.nix",
            "https://GitHub.com/Owner/core.nix.git",
            "https://github.com/Owner/core.nix/",
            "git@github.com:Owner/core.nix.git",
            "ssh://git@github.com/Owner/core.nix",
        ] {
            assert_eq!(
                elsewhere(Some(same), WATCHED),
                None,
                "{same} isn't taken as the repository watched"
            );
        }
        assert_eq!(
            elsewhere(Some("/kept/core/"), "/kept/core.git"),
            None,
            "a folder isn't taken as itself"
        );
        for other in [
            "file://github.com/Owner/core.nix",
            "https://github.com/Other/core.nix",
            "https://github.com/Owner/core.nix.fork",
            "https://github.com/Owner/core.nix/fork",
            "https://github.com.elsewhere.example/Owner/core.nix",
            "https://elsewhere.example/github.com/Owner/core.nix",
            "http://github.com/Owner/core.nix",
            "git://github.com/Owner/core.nix",
            "/kept/github.com/Owner/core.nix",
            "",
        ] {
            assert!(
                elsewhere(Some(other), WATCHED).is_some_and(|why| why.contains(WATCHED)),
                "{other:?} is taken as the repository watched"
            );
        }
        assert!(
            elsewhere(None, WATCHED).is_some_and(|why| why.contains("names no origin")),
            "a checkout with no origin is taken as the repository watched"
        );
        let said = RefCell::new(Vec::new());
        let hand = Hand {
            handed: false,
            elsewhere: Some("origin here is another's".to_owned()),
            unasked: None,
            build: &|| panic!("another repository's merge-net was built"),
            run: &|_| panic!("another repository's merge-net was run"),
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        assert_eq!(
            (
                handed("abc", "0123456789abcdef", REFUSAL, &hand),
                said.take()
            ),
            (
                1,
                vec!["origin here is another's".to_owned(), REFUSAL.to_owned()]
            ),
            "a checkout of another repository isn't refused as before, with why first"
        );
    }

    #[test]
    fn needs_is_asked_only_where_it_answers_from_what_a_passed_run_kept() {
        assert_eq!(
            unasked("abc", true, true, "{\"run\": []}\n"),
            None,
            "needs isn't asked of a clean, checked-out commit a run passed at"
        );
        for (checked_out, clean, record, why) in [
            (false, true, "a run", "abc isn't the commit checked out"),
            (true, false, "a run", "holds edits or files of its own"),
            (true, true, " \n", "no run is kept as passed at abc"),
        ] {
            let said = unasked("abc", checked_out, clean, record);
            assert!(
                said.as_ref().is_some_and(|said| said.contains(why)),
                "needs would be asked, or not for {why:?}: {said:?}"
            );
        }
    }

    #[test]
    fn needs_is_asked_only_of_the_commit_checked_out_and_its_failure_still_asks_ready() {
        let folder = mains("elsewhere", 0, 0);
        let (ended, said) = hand_on(&folder, false, false);
        assert_eq!(ended, 0, "the ask didn't end as main's did: {said:?}");
        assert_eq!(
            asked(&folder),
            ["ready abc|1"],
            "needs was asked of a commit that isn't checked out"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("isn't the commit checked out")),
            "nothing says why needs wasn't asked: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);

        let folder = mains("needs-fails", 3, 1);
        let (ended, said) = hand_on(&folder, false, true);
        assert_eq!(ended, 1, "ready's own end isn't the ask's: {said:?}");
        assert_eq!(
            asked(&folder),
            ["needs|untold", "ready abc|1"],
            "a needs that failed kept ready from being asked"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("couldn't say what this head needs")),
            "a needs that failed isn't said: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_merge_net_handed_the_ask_refuses_rather_than_build_again() {
        let folder = mains("again", 0, 0);
        let (ended, said) = hand_on(&folder, true, true);
        assert_eq!(
            (ended, said),
            (1, vec![REFUSAL.to_owned(), again("0123456789abcdef")]),
            "one handed the ask didn't refuse as an older one did, and say to ask again"
        );
        assert_eq!(
            asked(&folder),
            Vec::<String>::new(),
            "one handed the ask handed it on again"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_merge_net_that_cant_be_built_or_run_refuses_with_why() {
        let said = RefCell::new(Vec::new());
        let unbuilt = Hand {
            handed: false,
            elsewhere: None,
            unasked: None,
            build: &|| Err("nix ended with exit status: 1".to_owned()),
            run: &|_| panic!("nothing was built to run"),
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        assert_eq!(
            handed("abc", "0123456789abcdef", REFUSAL, &unbuilt),
            1,
            "a build that failed didn't end the ask as a refusal"
        );
        let lines = said.take();
        assert_eq!(
            lines[1..],
            [
                "main's merge-net wasn't built here: nix ended with exit status: 1",
                REFUSAL
            ],
            "a build that failed doesn't say why and then refuse as before: {lines:?}"
        );
        let gone = Hand {
            build: &|| Ok(PathBuf::from("/nowhere/bin/merge-net")),
            run: &|program| Command::new(program),
            ..unbuilt
        };
        assert_eq!(
            handed("abc", "0123456789abcdef", REFUSAL, &gone),
            1,
            "a program that can't be run didn't end the ask as a refusal"
        );
        let lines = said.take();
        assert!(
            lines.iter().any(|line| line.contains("couldn't be run"))
                && lines.last().map(String::as_str) == Some(REFUSAL),
            "a program that can't be run doesn't say so and refuse as before: {lines:?}"
        );
    }

    #[test]
    fn nix_builds_mains_package_for_this_machine_and_its_program_is_found() {
        let args = build_args("/repo", "0123456789abcdef", "a-system");
        assert_eq!(
            args[..4],
            ["build", "--no-link", "--print-out-paths", "--expr"],
            "nix isn't asked to build purely and print the path, leaving no link in the tree"
        );
        for part in [
            "git+file:///repo?rev=0123456789abcdef",
            "/tools/merge-net/package.nix",
            "legacyPackages.a-system.callPackage",
        ] {
            assert!(
                args[4].contains(part),
                "the build lacks {part:?}: {}",
                args[4]
            );
        }
        assert!(
            [
                "x86_64-linux",
                "aarch64-linux",
                "aarch64-darwin",
                "x86_64-darwin"
            ]
            .contains(&system().as_str()),
            "{} is no system nix builds for",
            system()
        );
        let folder = mains("built", 0, 0);
        let store = format!("{}/", std::env::temp_dir().display());
        let printed = format!("{store}another\n{}\n/elsewhere\n", folder.display());
        assert_eq!(
            program(&printed, &store),
            Ok(folder.join("bin/merge-net")),
            "the program isn't the one in the last path of the store nix printed"
        );
        let nix = |script: &str| built(&mut stand_in(script), "/repo", "0123456789abcdef");
        assert_eq!(
            nix(&format!("echo '{}'", folder.display())),
            Err("nix built it and printed no path under /nix/store/".to_owned()),
            "a program outside nix's store was taken as the one built"
        );
        assert_eq!(
            nix("echo /nix/store/nowhere"),
            Err("nix built no program at /nix/store/nowhere/bin/merge-net".to_owned()),
            "a path holding no merge-net was taken as built"
        );
        assert_eq!(
            nix("exit 0"),
            Err("nix built it and printed no path under /nix/store/".to_owned()),
            "a nix that printed nothing was taken as built"
        );
        for root in ["/re\"po", "/re$po", "/re\\po", "/re\npo"] {
            let refused = built(
                &mut stand_in("echo ran > /dev/null"),
                root,
                "0123456789abcdef",
            );
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.contains("nix would read as its own")),
                "a checkout at {root:?} was written into what nix evaluates: {refused:?}"
            );
        }
        assert_eq!(
            nix("echo /nowhere; exit 124"),
            Err(format!("nix was stopped, not done within {WITHIN} seconds")),
            "a build stopped at its limit isn't said as that"
        );
        let failed = nix(&format!("echo '{}'; exit 1", folder.display()));
        assert!(
            failed
                .as_ref()
                .is_err_and(|why| why.starts_with("nix ended with")),
            "a nix that failed was taken as built: {failed:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_nix_that_never_ran_is_said_as_timeouts_and_not_as_nixs() {
        for ended in ["exit 125", "exit 126", "exit 127"] {
            let unrun = built(&mut stand_in(ended), "/repo", "0123456789abcdef");
            assert!(
                unrun
                    .as_ref()
                    .is_err_and(|why| why.starts_with("timeout couldn't run nix (")),
                "a timeout that ran no nix ({ended}) is said as nix's own end: {unrun:?}"
            );
        }
        let mut nowhere = Command::new("/nowhere/merge-net-has-no-timeout");
        let unstarted = built(&mut nowhere, "/repo", "0123456789abcdef");
        assert!(
            unstarted
                .as_ref()
                .is_err_and(|why| why.starts_with("timeout, which bounds nix, couldn't be run: ")),
            "a timeout that isn't there is said as nix's: {unstarted:?}"
        );
    }
}
