//! `nix-offload ask --quest QUEST [--session ADDRESS] [--on MACHINE]
//! [--longest SECONDS]`: asks the machine that gates to run `there
//! --changed` for this tree's commit, from a machine with no way to the
//! builders, and says what it found.
//!
//! It leaves the commits since origin's main as a bundle, and the request,
//! in the quest's scratch `handover/gates/<commit>/`, shares the quest so
//! mycelium carries them, and has mycelium start `nix-offload answer` on
//! the machine named, by `--on` or in `nix-offload/gates-on` under XDG's
//! config folder. It then waits for `result.json` to come back beside
//! them, at most `--longest` seconds, and exits as the gate did.
//!
//! Origin's main is fetched first, into a repository of the ask's own
//! (`archived/history.rs`), and the bundle is made there: the tree's own
//! record of origin's main is read only where that fetch fails, and is
//! never moved.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use terminal_kit::{Exit, Failure};

use super::{BUNDLE, Found, LARGEST_BUNDLE, LOG, NOT_NOW, REFUSED, REQUEST, RESULT, Repo, Request};
use crate::archived::History;

/// How long `ask` waits for a result unless told: a gate's run is an
/// evaluation of each side and the builds, which took up to an hour under
/// load in November.
const LONGEST: Duration = Duration::from_hours(2);
/// How often it looks for the result.
const LOOKING: Duration = Duration::from_secs(5);
/// How long a start the answering machine refused for want of the gate's
/// folder is asked again, while the plain share carries the folder there,
/// and how often: a share that couldn't wait returns before the folder
/// crosses, so the start right after it may find none.
const CARRYING: Duration = Duration::from_secs(600);
const CARRYING_EVERY: Duration = Duration::from_secs(10);

/// The gate's own refusal and not-now, as the table names them, so an ask
/// ends as an answer to it would.
const REFUSES: Exit = exit_of(REFUSED);
const NOT_YET: Exit = exit_of(NOT_NOW);

/// The table's exit for a gate's code, which is always one of its own.
const fn exit_of(code: u8) -> Exit {
    match code {
        65 => Exit::BadInput,
        75 => Exit::TryAgain,
        _ => Exit::Bug,
    }
}

/// What `ask` was told.
#[derive(Debug, PartialEq, Eq)]
struct Asked {
    quest: String,
    session: Option<String>,
    on: Option<String>,
    longest: Duration,
}

/// Reads `ask`'s arguments, or says what's wrong with them.
fn asked(arguments: &[String]) -> Result<Asked, String> {
    let (mut quest, mut session, mut on, mut longest) = (None, None, None, LONGEST);
    let mut words = arguments.iter();
    while let Some(word) = words.next() {
        let mut value = || {
            words
                .next()
                .cloned()
                .ok_or_else(|| format!("{word} needs a value"))
        };
        match word.as_str() {
            "--quest" => quest = Some(value()?).filter(|quest| super::plain_quest(quest)),
            "--session" => {
                let given = value()?;
                if !super::plain_session(&given) {
                    return Err(format!("{given} isn't a mesh address"));
                }
                session = Some(given);
            }
            "--on" => on = Some(value()?),
            "--longest" => {
                let given = value()?;
                longest = Duration::from_secs(
                    given
                        .parse()
                        .map_err(|_| format!("{given} isn't a count of seconds"))?,
                );
            }
            other => return Err(format!("it doesn't take {other}")),
        }
    }
    let quest = quest.ok_or("it needs --quest and a hypha's id")?;
    Ok(Asked {
        quest,
        session,
        on,
        longest,
    })
}

/// git in the tree at `here`, its output trimmed, or what it said, given
/// no hook and no watcher its config names. Nor is an object it lacks
/// fetched: the promisor remote its config names would run its transport
/// as the person.
fn git(here: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(["-c", "core.fsmonitor=false"])
        .args(arguments)
        .current_dir(here)
        .env("GIT_NO_LAZY_FETCH", "1")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("git couldn't start: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

/// The machine that gates, as `nix-offload/gates-on` names it.
pub(super) fn configured_machine() -> Option<String> {
    let named = super::configured("gates-on")?;
    Some(named.trim().to_owned()).filter(|name| !name.is_empty())
}

/// What went wrong, as docs/commands.md's three parts, ending with `exit`.
pub(super) fn failed(exit: Exit, what: &str, why: &str, instead: &str) -> Failure {
    Failure::new(exit, what).because(format!("{why}. {instead}"))
}

/// The gate's folder, holding the bundle and the request, with no result
/// from an earlier ask. The folder is this commit's alone, so it's kept
/// rather than made afresh: an ask asked again after a start that went
/// unanswered may find that start's `answer` still working in it, and
/// each file is put in place whole, by rename, so that answer reads the
/// old one or the new, never half of either. `bundled` writes the bundle
/// at the file it's given.
fn left(
    request: &Request,
    gate: &Path,
    bundled: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    fs::create_dir_all(gate).map_err(|error| format!("{}: {error}", gate.display()))?;
    match fs::remove_file(gate.join(RESULT)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {error}", gate.join(RESULT).display()));
        }
        _ => {}
    }
    // Hidden while it's written, since mycelium carries no hidden file.
    let writing = gate.join(format!(".{BUNDLE}.writing"));
    bundled(&writing)?;
    let size = fs::metadata(&writing).map_or(0, |meta| meta.len());
    if size > LARGEST_BUNDLE {
        return Err(format!(
            "the commits since origin's main are {size} bytes, past the {LARGEST_BUNDLE} a shared folder carries"
        ));
    }
    fs::rename(&writing, gate.join(BUNDLE)).map_err(|error| error.to_string())?;
    super::write_whole(gate, REQUEST, request.json().as_bytes())
}

/// Why mycelium didn't do what it was asked.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Said {
    /// The node answered no, so asking it again another way would only
    /// get round its no.
    Refused(String),
    /// mycelium couldn't start, or ended without the node's answer.
    Failed(String),
}

/// mycelium, run with `arguments`, what it said passed on to stderr.
pub(super) fn mycelium(arguments: &[&str]) -> Result<(), Said> {
    let output = Command::new("mycelium")
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| Said::Failed(format!("mycelium couldn't start: {error}")))?;
    let said = String::from_utf8_lossy(&output.stdout);
    eprint!("{said}");
    judged(
        output.status.success(),
        &said,
        &String::from_utf8_lossy(&output.stderr),
    )
}

/// The words mycelium's link puts in an `Err` when the machine asked gave
/// no answer, rather than a no: it didn't answer in time, or the link to it
/// dropped before or after the ask went (mycelium's `src/link/starts.rs`,
/// `send`, and `src/link/carried.rs` for a start relayed over a link).
/// They're looked for anywhere in the reply, since a relay may wrap them.
const UNANSWERED: [&str; 3] = [
    " didn't answer within ",
    " has just dropped",
    " dropped before it answered",
];

/// Whether the node's `Err` reply `why` says no answer came, which asking
/// again may get, rather than that the node said no.
fn unanswered(why: &str) -> bool {
    UNANSWERED.iter().any(|words| why.contains(words))
}

/// What a run of mycelium that `ran` cleanly or not comes to, from what it
/// `said` and its `errors`. The node's reply, where it printed one as
/// `{"Ok": …}` or `{"Err": …}`, decides whatever mycelium's exit: it ends
/// 0 once it has the reply, whatever that says, so a refused start read by
/// its exit alone left ask waiting for a gate that was never started. An
/// `Err` saying the machine didn't answer in time, or that the link to it
/// dropped, is no refusal but a failure, so the caller asks again: on 28
/// November a gating machine that "didn't answer within 90s" ended two
/// gates of #7485 as refused, saying asking again wouldn't change the
/// answer.
pub(super) fn judged(ran: bool, said: &str, errors: &str) -> Result<(), Said> {
    match reply(said) {
        Some(answer) => answer.map_err(|why| {
            if unanswered(&why) {
                Said::Failed(why)
            } else {
                Said::Refused(why)
            }
        }),
        None if ran => Ok(()),
        None => Err(Said::Failed(
            Some(errors.trim())
                .filter(|errors| !errors.is_empty())
                .map_or_else(
                    || "mycelium failed, saying nothing why".to_owned(),
                    str::to_owned,
                ),
        )),
    }
}

/// The words a machine refuses a start with when it hasn't the `gate`
/// folder the start names (mycelium's `hold::start::no_folder`), alone or
/// as the last words of a relay's refusal (its `lacks_folder`). The
/// machine names the folder as mycelium sent it, which is relative to
/// `home` where the gate is under it (its `said_within_home`), so the
/// name is matched that way.
fn lacks_folder(why: &str, gate: &Path, home: Option<&Path>) -> bool {
    let named = home
        .and_then(|home| gate.strip_prefix(home).ok())
        .unwrap_or(gate);
    why.ends_with(&format!(
        " has no folder {}, which the start names",
        named.display()
    ))
}

/// Whether a start that came to `said`, asked first `waited` ago, is asked
/// again: only a refusal for want of the gate's folder, which the share
/// may still be carrying, and only within [`CARRYING`]. Any other no is
/// the node's answer, and a start that failed may have started, so
/// starting it again could run two answers.
fn starts_again(
    said: &Result<(), Said>,
    gate: &Path,
    home: Option<&Path>,
    waited: Duration,
) -> bool {
    matches!(said, Err(Said::Refused(why)) if lacks_folder(why, gate, home)) && waited < CARRYING
}

/// The node's first reply in `said`: the whole of it read as one, where
/// mycelium printed it across lines, or else its first line that is one.
fn reply(said: &str) -> Option<Result<(), String>> {
    std::iter::once(said)
        .chain(said.lines())
        .filter_map(|text| serde_json::from_str::<serde_json::Value>(text).ok())
        .find_map(|value| {
            let object = value.as_object()?;
            if object.contains_key("Ok") {
                return Some(Ok(()));
            }
            let why = object.get("Err")?;
            let why = why.as_str().map_or_else(|| why.to_string(), str::to_owned);
            Some(Err(if why.trim().is_empty() {
                "the node refused, saying nothing why".to_owned()
            } else {
                why
            }))
        })
}

/// What `ask` tells of mycelium's `said`, as `what` failed: a refusal ends
/// as one, since asking again won't change the node's mind, and isn't
/// sent to check what can be reached, which didn't stop it.
pub(super) fn failed_by(said: Said, what: &str, instead: &str) -> Failure {
    match said {
        Said::Refused(why) => failed(
            Exit::Refused,
            what,
            &format!("the node refused: {why}"),
            "Asking again won't change its answer",
        ),
        Said::Failed(why) => failed(Exit::Unavailable, what, &why, instead),
    }
}

/// The result once it's there for `commit`, waited for at most `longest`.
fn waited(gate: &Path, commit: &str, longest: Duration) -> Option<Found> {
    let since = Instant::now();
    loop {
        let found = fs::read_to_string(gate.join(RESULT))
            .ok()
            .and_then(|text| Found::parse(&text))
            .filter(|found| found.commit == commit);
        if found.is_some() {
            return found;
        }
        if since.elapsed() >= longest {
            return None;
        }
        thread::sleep(LOOKING);
    }
}

/// `ask`: the gate of this tree's commit, asked of the machine that gates.
pub fn ask(arguments: &[String]) -> Result<(), Failure> {
    let asked = match asked(arguments) {
        Ok(asked) => asked,
        Err(why) => {
            return Err(crate::ended::usage(format!("ask can't read that: {why}"))
                .try_this("nix-offload ask --help"));
        }
    };
    let Some(on) = asked.on.clone().or_else(configured_machine) else {
        return Err(failed(
            Exit::Config,
            "ask doesn't know which machine gates",
            "neither --on nor nix-offload/gates-on names one",
            "Name it with --on, or set jitsusama.nix-offload.gatesOn in the machine's home.",
        ));
    };
    let Gated {
        commit,
        repo,
        base,
        history,
    } = gated_here(Path::new("."), &crate::scratch())?;
    let request = Request {
        repo,
        commit: commit.clone(),
        quest: asked.quest.clone(),
        session: asked.session.clone(),
    };
    let Some(gate) = super::folder(&asked.quest, &commit) else {
        return Err(failed(
            Exit::Config,
            "ask has nowhere to leave the gate's request",
            super::NO_SCRATCH,
            "Set HOME, or XDG_CACHE_HOME, to an absolute folder.",
        ));
    };
    let bundled = left(&request, &gate, |file| {
        history.bundled(&base, &commit, file)
    });
    // What was fetched is held in memory until it's dropped, and the
    // gate's answer may be an hour away.
    drop(history);
    if let Err(why) = bundled {
        return Err(failed(
            Exit::Bug,
            "ask couldn't leave the gate's request",
            &why,
            "Check the hypha's scratch folder.",
        ));
    }
    started(&asked.quest, &on, &commit, &gate)?;
    eprintln!(
        "nix-offload: asked {on} to gate {commit}; waiting for its result in {}",
        gate.display()
    );
    let Some(found) = waited(&gate, &commit, asked.longest) else {
        return Err(failed(
            NOT_YET,
            "ask had no result in time",
            &format!(
                "{} brought none back within {} s",
                on,
                asked.longest.as_secs()
            ),
            "Ask again later; a gate that passed meanwhile kept its pass.",
        ));
    };
    if let Ok(log) = fs::read_to_string(gate.join(LOG)) {
        eprint!("{log}");
    }
    println!("{}", found.said);
    crate::ended::coded(found.exit, || {
        format!("the gate of {commit} didn't pass, as the line above and its log say")
    })
}

/// What `ask` gates: a tree's commit, its repo on GitHub, and the commit
/// of origin's main it's bundled from, in the repository that holds it.
struct Gated {
    commit: String,
    repo: Repo,
    base: String,
    history: History,
}

/// The repository apart that the commits of the tree `top` are read in,
/// and the commit of origin's main they're bundled from: the one fetched
/// there from `url`, else the one the tree has, said so, or why neither.
fn since_main(top: &Path, url: &str, scratch: &Path) -> Result<(History, String), String> {
    let history = History::new(top, scratch).map_err(|why| format!("the tree {why}"))?;
    let base = match history.fetched(url, "main") {
        Ok(base) => base,
        Err(why) => {
            let instead = "so it bundles from the one it has";
            eprintln!("nix-offload: ask couldn't fetch origin's main, {instead}: {why}");
            let has = ["rev-parse", "--verify", "refs/remotes/origin/main^{commit}"];
            git(top, &has).map_err(|_| "it wasn't fetched, and the tree has none".to_owned())?
        }
    };
    Ok((history, base))
}

/// The commit of the tree at `here` and its repo on GitHub, once it's
/// committed whole and past origin's main, with what it's bundled from,
/// or why it can't be gated, already said.
fn gated_here(here: &Path, scratch: &Path) -> Result<Gated, Failure> {
    let git = |arguments: &[&str]| git(here, arguments);
    let commit = git(&["rev-parse", "--verify", "HEAD^{commit}"]).map_err(|why| {
        failed(
            Exit::NotFound,
            "ask needs a git tree with a commit",
            &why,
            "Run it in the tree to gate.",
        )
    })?;
    // Read apart from the tree's own repository, where git's status runs
    // the filter its config and attributes name (`archived/files.rs`).
    let top = git(&["rev-parse", "--show-toplevel"]).unwrap_or_default();
    let top = Path::new(&top);
    match crate::archived::unchanged(top, &commit, scratch) {
        Ok(true) => {}
        Ok(false) => {
            return Err(failed(
                REFUSES,
                "ask gates a commit",
                "the tree has changes not committed, which the gate wouldn't see",
                "Commit them, or set them aside, and ask again.",
            ));
        }
        Err(why) => {
            return Err(failed(
                Exit::NotFound,
                "ask couldn't read the tree's changes",
                &format!("the tree {why}"),
                "Run it in the tree to gate.",
            ));
        }
    }
    let url = git(&["remote", "get-url", "origin"]).unwrap_or_default();
    let Some(repo) = Repo::of_remote(&url) else {
        return Err(failed(
            REFUSES,
            "ask gates a repo on GitHub",
            "origin isn't a GitHub repo",
            "Point origin at the repo on GitHub.",
        ));
    };
    // Fetched and read apart from the tree's own repository, where a
    // fetch reaches the remote by what its config names
    // (`archived/history.rs`).
    let (history, base) = since_main(top, &url, scratch).map_err(|why| {
        failed(
            Exit::NotFound,
            "ask couldn't find origin's main",
            &why,
            "Fetch origin's main in the tree, and ask again.",
        )
    })?;
    if history.past(&base, &commit) == Ok(0) {
        return Err(failed(
            REFUSES,
            "ask has nothing to gate",
            "HEAD has no commit past origin's main",
            "Commit the change first.",
        ));
    }
    Ok(Gated {
        commit,
        repo,
        base,
        history,
    })
}

/// What mycelium is asked to start `answer` on `on` with, for `quest`'s
/// gate of `commit`, in the gate's folder `gate`. A start names its folder,
/// found at the same place under the answering machine's home, since one
/// naming none starts in that home, which the node's fence refuses as a
/// folder to write (13 gates on 28 November ended 126 that way). The
/// gate's own folder is the one `answer` works in, and the share carries
/// it there before the start; a path that isn't UTF-8 is named as near as
/// it can be, so it is found nowhere there and the strict start is
/// refused, as any start naming a folder the machine hasn't is.
fn answering(quest: &str, on: &str, commit: &str, gate: &Path) -> Vec<String> {
    starting(on, gate, &["nix-offload", "answer", quest, commit])
}

/// What mycelium is asked to start `command` on `on` with, in `folder`,
/// found at the same place under that machine's home, as [`answering`]
/// says why.
pub(super) fn starting(on: &str, folder: &Path, command: &[&str]) -> Vec<String> {
    let mut words: Vec<String> = ["start", "--need", &format!("machine={on}"), "--folder"]
        .map(str::to_owned)
        .into();
    words.push(folder.to_string_lossy().into_owned());
    words.push("--".to_owned());
    words.extend(command.iter().map(|word| (*word).to_owned()));
    words
}

/// `quest` shared to `on` and waited for, where both ends' mycelium can,
/// else shared plainly, or why not, already said.
pub(super) fn shared(quest: &str, on: &str) -> Result<(), Failure> {
    let sharing = "Check `mycelium machines` reaches the asked machine.";
    if mycelium(&["share", quest, "--to", on, "--wait"]).is_err() {
        mycelium(&["share", quest])
            .map_err(|said| failed_by(said, "it couldn't share the hypha", sharing))?;
    }
    Ok(())
}

/// The quest shared to `on` and `answer` started there for `commit`, in
/// the gate's folder `gate`, or why not, already said.
fn started(quest: &str, on: &str, commit: &str, gate: &Path) -> Result<(), Failure> {
    started_in(
        quest,
        on,
        gate,
        &answering(quest, on, commit, gate),
        "ask couldn't start the gate",
    )
}

/// The quest shared to `on` and the start `starting` asked there, in
/// `folder`, or why not, already said as `what` failed.
pub(super) fn started_in(
    quest: &str,
    on: &str,
    folder: &Path,
    starting: &[String],
    what: &str,
) -> Result<(), Failure> {
    // Shared to the machine and waited for, where both ends' mycelium
    // can; otherwise shared, and `answer` finds the gate once it crosses.
    // Any no to the narrow share falls back to the plain one, as before:
    // a node whose mycelium can't wait answers it with an `Err` too, and
    // a Mac's gate rests on the plain share. Only the start's no ends ask,
    // save a no for want of the folder, which the plain share may not have
    // carried yet, so the start is asked again a while (`starts_again`).
    shared(quest, on)?;
    let starting: Vec<&str> = starting.iter().map(String::as_str).collect();
    let home = env::var_os("HOME").map(PathBuf::from);
    let since = Instant::now();
    let mut said = mycelium(&starting);
    while starts_again(&said, folder, home.as_deref(), since.elapsed()) {
        eprintln!("nix-offload: {on} hasn't the folder yet, so it's started again");
        thread::sleep(CARRYING_EVERY);
        said = mycelium(&starting);
    }
    said.map_err(|said| failed_by(said, what, "Check `mycelium machines` says it's ready."))
}

#[cfg(test)]
mod tests;
