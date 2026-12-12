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
//! last line is still the one line a caller keeps. Where nix can't
//! build it, the refusal is the old one, with why.
//!
//! The merge-net handed to is told how many times the ask was handed
//! on by then ([`HANDED`]). One that found itself older too refused,
//! and said to ask again, so that one ask built at most once. But
//! `ready` reads main again before its yes (`stands.rs`), so that
//! refusal came whenever main moved merge-net while a head was
//! weighed: on 8 December three asks for one change ended on it, 1, 9
//! and 14 minutes in, the last two with the whole-tree checks built
//! and thrown away. So it hands the ask on as an older one does, up to
//! [`MOST`] times in one ask, and refuses as before past that. It is
//! told the main it was built at too ([`BUILT_AT`]), and one older than
//! that very main refuses at once: building again gives the same
//! program, so the cause is no move of main's.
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

/// Set for the merge-net an ask is handed to, to how many times the
/// ask was handed on by then.
pub const HANDED: &str = "MERGE_NET_HANDED";

/// Set beside [`HANDED`] to the main the merge-net handed the ask was
/// built at.
const BUILT_AT: &str = "MERGE_NET_HANDED_AT";

/// How many times one ask is handed on. Main moved merge-net three
/// times in twenty-five minutes on 8 December, under asks that each
/// took ten or more, and an ask handed on this often outlasts that.
/// Past it an ask begun afresh is no worse off, and the row of
/// programs each waiting on the next has an end.
const MOST: u8 = 4;

/// How many times the ask was handed on before this merge-net was run,
/// by what [`HANDED`] `says`: none where it is unset. Anything but a
/// count, as one set by hand may be, reads as the most, so such a
/// merge-net refuses rather than builds.
fn times(says: Option<&str>) -> u8 {
    says.map_or(0, |count| count.trim().parse().unwrap_or(MOST))
}

/// How long main's merge-net may take to build, in seconds. It took 105
/// at its longest on 7 December, beside three gates, and 3 where the
/// store already held it.
const WITHIN: &str = "900";

/// What the last merge-net handed an ask says last where it is older
/// than origin's main at `main` too. The step its refusal names still
/// serves, but the ask made again does it without a hand. Why it is
/// older isn't known here, so the likely cause is said as that, and
/// the one case asking again doesn't mend is named.
fn again(main: &str) -> String {
    format!(
        "this ask was handed on {MOST} times, and the merge-net it reached is older than \
         origin's main ({}) too, as where main's merge-net moves faster than a head is \
         weighed: ask merge-net ready again, which builds main's as it is then, unless \
         {HANDED} was set by hand",
        short(main)
    )
}

/// What a merge-net handed the ask says last where it was built at
/// `main` itself and isn't the one main builds all the same. Building
/// again gives the same program, so the ask ends here and not three
/// builds later on a line that blames a main that never moved. What
/// it gives the asker: the true cause, at once.
fn unmended(main: &str) -> String {
    format!(
        "the merge-net handed this ask was built at origin's main ({}) and still isn't the \
         one it builds, which building it again wouldn't mend: a fault in how merge-net \
         knows the files it was built from, unless {HANDED} or {BUILT_AT} was set by hand",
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
    /// How many times the ask was handed on before this merge-net
    /// was run ([`times`]).
    pub handed: u8,
    /// The main the merge-net handed the ask was built at, where it
    /// was told one ([`BUILT_AT`]).
    pub built_at: Option<String>,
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
/// being older, and give how it ended: 1 with the `refusal` where the
/// ask was handed on [`MOST`] times by now, the checkout is another
/// repository's or main's can't be built.
pub fn handed(commit: &str, main: &str, refusal: &str, hand: &Hand) -> u8 {
    if hand.handed >= MOST {
        (hand.say)(refusal);
        (hand.say)(&again(main));
        return 1;
    }
    if hand.built_at.as_deref() == Some(main) {
        (hand.say)(refusal);
        (hand.say)(&unmended(main));
        return 1;
    }
    if let Some(why) = &hand.elsewhere {
        (hand.say)(why);
        (hand.say)(refusal);
        return 1;
    }
    (hand.say)(&match hand.handed {
        0 => format!(
            "this merge-net isn't the one origin's main ({}) builds, so main's is built and \
             asked in its place",
            short(main)
        ),
        before => format!(
            "the merge-net handed this ask isn't the one origin's main ({}) builds either, \
             as where main moved while it was built or the head weighed, so main's is built \
             and asked once more (hand-over {} of {MOST})",
            short(main),
            before + 1
        ),
    });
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
        .env(HANDED, (hand.handed + 1).to_string())
        .env(BUILT_AT, main)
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
    // The merge-net handed to weighs the head and tells its own no,
    // so whatever this ask ends as, it learnt nothing of the head.
    super::stands::unjudged(());
    let build = || {
        let root = git(&["rev-parse", "--show-toplevel"])?;
        built(&mut stopped_within(WITHIN), &root, main)
    };
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let origin = git(&["config", "--local", "--get", "remote.origin.url"]);
    let hand = Hand {
        // A value that is no text is no count, and reads as the most.
        handed: times(
            std::env::var_os(HANDED)
                .map(|says| says.to_string_lossy().into_owned())
                .as_deref(),
        ),
        // One told no main, or one that is no text, was built at none
        // this can compare, and goes by the count alone.
        built_at: std::env::var(BUILT_AT).ok(),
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
mod tests;
