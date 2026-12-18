//! The whole run sent to another machine, by `nix-offload there
//! --changed`, rather than evaluated and built beside the person's work.
//!
//! Where it goes is nix-offload's to say: a lent builder, or this machine
//! where it builds for itself, which runs four at once and turns the
//! fifth away, saying where to take it. Until 5 December a run turned
//! away so was told here that no builder took it and that `--here` runs
//! it on this machine, which would have run it beside the four, outside
//! their turns. So what nix-offload says of the machine is read
//! (`there --takes`), and such a run is told to go where nix-offload
//! said.
//!
//! A gate was turned away so too, though a script asks for it and reads
//! no words: on 8 December each gate that met four held turns ended 75
//! and was asked again by hand. So a run that builds, on a machine that
//! builds for itself, asks to wait its turn behind any kept for it
//! ([`WAITS_BEHIND`]), and nix-offload says while it waits where else
//! it could go. A run that only names what it would build still ends at
//! once, since `merge-net needs` and the net's comparison read its
//! answer within a minute.
//!
//! A machine that holds sessions evaluates none of a run, which
//! nix-offload says of it too ([`HOLDS_SESSIONS`]): on 18 December two
//! runs evaluating at once took one holding 74 sessions to a load of
//! 99.5. nix-offload turns away what it's sent there, saying where the
//! machine's runs go. `--here` would evaluate beside the sessions all
//! the same, so there it is refused, and a run that wasn't sent isn't
//! told that `--here` runs it.

use std::env;
use std::fs::File;
use std::path::Path;
use std::process::Command;

use terminal_kit::{Exit, Failure};

use crate::building::clean_commit;
use crate::{HERE, ORIGIN_MAIN, Options, first, turn};

/// What `nix-offload there --changed` exits with when nowhere took the
/// run.
const NOT_TAKEN: i32 = 75;

/// The word `nix-offload there --takes` adds on a machine that builds
/// for itself, where a run it takes runs on that machine.
const BUILDS_ITSELF: &str = "builds-itself";

/// The word `nix-offload there --takes` adds on a machine that holds
/// sessions now, where no run is evaluated.
const HOLDS_SESSIONS: &str = "holds-sessions";

/// The variable, with its value, that has a run wait for its turn on a
/// machine that builds for itself, as nix-offload reads it. Only a base
/// kept ahead of time sets it: main's keeper asks for it, and no session
/// reads its words to take the run elsewhere, so turned away with the
/// four turns held it left main's base unkept each minute it was asked.
const WAITS_HERE: (&str, &str) = ("NIX_OFFLOAD_WAITS_HERE", "1");

/// The same variable's value for a run that builds: it waits its turn
/// behind any run a turn is kept for, rather than being turned away. It
/// is set only where nix-offload says it takes it ([`TAKES_BEHIND`]):
/// an older one reads the value as not waiting, and the run would be
/// told here that it waits while it was turned away.
const WAITS_BEHIND: (&str, &str) = (WAITS_HERE.0, "after");

/// The word `nix-offload there --takes` says where it has a run told
/// [`WAITS_BEHIND`] wait.
const TAKES_BEHIND: &str = "waits-behind";

/// Where a run offered to another machine went.
pub enum Went {
    /// It ran there, and ended so.
    Ended(u8),
    /// It wasn't sent, or nowhere took it, so it runs here if asked to.
    Nowhere,
    /// This machine builds for itself and turned it away, nix-offload
    /// saying where to take it, and what the run ends as: it isn't run
    /// here outside the turns it was kept from.
    TurnedAway(Failure),
    /// This machine holds sessions, which no run is evaluated beside,
    /// and turned it away or was asked to run it, and what the run
    /// ends as.
    Held(Failure),
    /// It wasn't sent, or no builder took it, on a machine that holds
    /// sessions, so it runs nowhere, and what the run ends as.
    Unsent(Failure),
}

impl Went {
    /// Whether a keep of a head that went so is kept, as main's keeper
    /// asks: not yet, where it's sent again in minutes, or why not,
    /// where it waits as long as a failure.
    pub fn kept(self) -> Result<bool, String> {
        match self {
            Self::Ended(0) => Ok(true),
            // No builder answered while a lender runs, as when a switch
            // replaces one, or a builder the keep is counted on lacks
            // its record: either is sent again in minutes. So is a
            // machine that builds for itself, having waited its longest
            // for a turn and given up.
            Self::Ended(crate::UNANSWERED) | Self::TurnedAway(_) => Ok(false),
            Self::Ended(_) => Err("the far side's run failed".to_owned()),
            // Not sent at all, for a reason that holds as long as the
            // head does, so it waits as long as a failure.
            Self::Nowhere | Self::Unsent(_) => Err("it wasn't sent to a builder".to_owned()),
            // No ask in minutes finds the sessions gone, and each one
            // fetches and names the checks beside them.
            Self::Held(_) => {
                Err("this machine holds sessions, so no head is kept on it".to_owned())
            }
        }
    }
}

/// How a run ends that nix-offload turned away on a machine that builds
/// for itself, which holds sessions where `held`.
fn turned_away(held: bool) -> Failure {
    let what = if held {
        "this machine holds sessions and turned the run away, so nothing was run here"
    } else {
        "this machine builds for itself and turned the run away, so nothing was run here"
    };
    Failure::new(Exit::TryAgain, what).because(WHERE_SAID)
}

/// How a run asked `--here` ends on a machine that holds sessions.
fn held_here() -> Failure {
    Failure::new(
        Exit::Refused,
        "this machine holds sessions, so --here evaluates nothing on it",
    )
    .because("leave --here out, and nix-offload says where the run goes")
}

/// A run that wasn't sent, for the reason said as it was found, which
/// its asker can put right, on a machine that holds sessions where
/// `held`.
fn unsent(held: bool) -> Went {
    if held {
        Went::Unsent(held_unsent(PUT_RIGHT))
    } else {
        Went::Nowhere
    }
}

/// The turn a run asked to evaluate on this machine takes (`turn.rs`),
/// or how it ends where it waited for one and the machine holds
/// sessions by then. A run let through while a mark stood waits as long
/// as the run ahead of it evaluates, on a machine whose sessions come
/// and go, and evaluated beside those laid since.
pub fn turn_here(lock: &Path) -> Result<File, Failure> {
    let mut waited = false;
    let turn = turn::taken(lock, || {
        waited = true;
        eprintln!("changed-checks: another run evaluates on this machine, so this waits its turn");
    })
    .map_err(crate::broke)?;
    if waited && holds_sessions_now() {
        return Err(held_here());
    }
    Ok(turn)
}

/// What a run that wasn't sent does next, on a machine that holds
/// sessions: each reason it is found unsent for is one its asker mends.
const PUT_RIGHT: &str = "put right what the line above says and ask again, without --here";

/// What a run no builder took does next, on a machine that holds
/// sessions: there is nothing of its own to mend, and asked again it
/// meets the same absent builder, counting the flake's checks first
/// each time, where nix-offload has just said where the machine's runs
/// go.
const WHERE_SAID: &str = "take it where nix-offload said, above";

/// How a run ends that went nowhere on a machine that holds sessions,
/// for the reason said as it was found, told `next` what to do.
fn held_unsent(next: &'static str) -> Failure {
    Failure::new(
        Exit::TryAgain,
        "the run went nowhere else and this machine holds sessions, so nothing was run here",
    )
    .because(next)
}

/// The run sent to another machine by `nix-offload there --changed`, and
/// how it ended there, or that it went nowhere: asked to run here,
/// already the far side's, a base whose merge base origin's main doesn't
/// hold, a nix-offload that doesn't take it, edits not yet in a commit,
/// or nowhere that took it. A run that only keeps a base is never worth
/// a builder of its own, so it goes only to one that stands, and needs a
/// nix-offload that takes `--never-ask`. On a machine that holds
/// sessions a run that went nowhere, asked to run here or not, is
/// turned away: only the far side's own run is evaluated where it is.
pub fn elsewhere(options: &Options, root: &str, base: &str, system: &str) -> Result<Went, String> {
    if env::var_os(HERE).is_some() {
        return Ok(Went::Nowhere);
    }
    let takes = takes().unwrap_or_default();
    let held = takes.lines().any(|line| line == HOLDS_SESSIONS);
    if options.here {
        return Ok(if held {
            Went::Held(held_here())
        } else {
            Went::Nowhere
        });
    }
    offered(options, root, base, system, takes)
}

/// [`elsewhere`], for a run that isn't the far side's and wasn't asked
/// to run here, `takes` being what this machine's nix-offload says it
/// takes.
fn offered(
    options: &Options,
    root: &str,
    base: &str,
    system: &str,
    takes: String,
) -> Result<Went, String> {
    let held = takes.lines().any(|line| line == HOLDS_SESSIONS);
    // The far side fetches origin's main, so it has any commit main holds,
    // and the merge base is what the comparison starts from either way.
    let holds = Command::new("git")
        .args(["-C", root, "merge-base", "--is-ancestor", base, ORIGIN_MAIN])
        .status()
        .is_ok_and(|status| status.success());
    if options.base != ORIGIN_MAIN && !holds {
        eprintln!(
            "changed-checks: origin's main doesn't hold {}, so the run isn't sent",
            base.get(..12).unwrap_or(base)
        );
        return Ok(unsent(held));
    }
    let Some(takes) = taken(options, takes) else {
        eprintln!("changed-checks: this machine's nix-offload doesn't take the run");
        return Ok(unsent(held));
    };
    // The far side checks a commit, so edits not yet in one would be passed
    // over for the last commit's checks.
    if clean_commit()?.is_none() {
        eprintln!("changed-checks: uncommitted changes aren't sent; commit to send the run");
        return Ok(unsent(held));
    }
    // A cgroup that can't be read names no unit, so the run isn't the
    // net's and one asked to go first is told it waits its turn instead.
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let first = match first::first(options.first, &takes, &cgroup) {
        first::First::Yes => true,
        first::First::No => false,
        first::First::Refused(why) => {
            eprintln!("changed-checks: {why}");
            false
        }
    };
    let itself = said_builds_itself(&takes);
    // Council 000053, F2: set to no word, as a wrapper's `"${WAIT:-}"`
    // sets it, the variable asks nothing, which is how nix-offload reads
    // it. Read here as asked, a gate so started was sent with no wait
    // and took a free turn ahead of every gate waiting behind.
    let set = env::var_os(WAITS_HERE.0);
    let asked = set.as_deref().filter(|value| !value.is_empty());
    let behind = itself && takes.lines().any(|line| line == TAKES_BEHIND);
    let waits = waits(options, behind, first, asked.is_some());
    let inherited = asked.is_some_and(|value| value == WAITS_BEHIND.1);
    // Council 000046, F20: a gate's own value reaches whatever the gate
    // starts, and a run among those that builds nothing would wait up to
    // an hour behind, where its asker reads its answer within a minute.
    // Council 000053, F1: nor does such a run carry a word that declines
    // the wait, since it waits for nothing: with `0` set by a session, as
    // a gate's own line tells one to, `merge-net needs` was turned away
    // for a gate's mark with a turn free. Council 000058, F1: nor the
    // word that has a run wait with those kept to the machine, which
    // would hold it up to an hour, turning other runs away meanwhile,
    // for an answer read within a minute. So it carries none, and the
    // variable set to no word is taken off any run, so what it asks
    // rests on no other program's reading of it (000058, F9).
    let named = !options.build && !options.keep_base;
    let unasked = set.is_some() && (named || asked.is_none());
    // Said of the value that reaches nix-offload, whoever set it, where
    // nix-offload takes it: an older one turns away a run that inherits
    // the word as it does one sent it (`TAKES_BEHIND`).
    let waits_behind =
        waits == Some(WAITS_BEHIND) || (behind && waits.is_none() && inherited && !unasked);
    // Council 000059, F7 and F13: an asker's own `1` has a run that
    // builds wait with those kept to the machine, and that run was told
    // nothing of the wait; on one that builds nothing the word was
    // dropped unsaid. Council 000061, F3: only where this machine builds
    // for itself, since sent to a lent builder the word meant no wait.
    let kept = itself && asked.is_some_and(|value| value == WAITS_HERE.1);
    if named && kept {
        eprintln!(
            "changed-checks: this run builds nothing and waits for no turn, so {}={} isn't \
             passed on",
            WAITS_HERE.0, WAITS_HERE.1
        );
    }
    // A base kept ahead waits with the kept as well, and is told nothing:
    // its asker reads no words of it.
    if held && itself {
        eprintln!(
            "changed-checks: this machine holds sessions, so none of the run is evaluated \
             here and nix-offload says where it goes"
        );
    } else if held {
        eprintln!(
            "changed-checks: sending the run elsewhere; this machine holds sessions, so \
             --here evaluates nothing on it"
        );
    } else if itself && (waits_behind || (kept && options.build && !options.keep_base)) {
        eprintln!(
            "changed-checks: this machine builds for itself, so nix-offload runs it here in \
             its turn, which it waits for where every turn is held; {}=0 has it turned away \
             at once instead",
            WAITS_HERE.0
        );
    } else if itself {
        eprintln!(
            "changed-checks: this machine builds for itself, so nix-offload runs it here in \
             its turn"
        );
    } else {
        eprintln!("changed-checks: sending the run elsewhere; --here runs it on this machine");
    }
    let mut offload = Command::new("nix-offload");
    // Before what this run sets is given: a base kept ahead waits
    // whatever its asker set.
    if unasked {
        offload.env_remove(WAITS_HERE.0);
    }
    offload
        .arg("there")
        .args(options.keep_base.then_some("--never-ask"))
        .args(first.then_some("--first"))
        .arg("--changed")
        .args(given(options, base, system))
        .envs(waits)
        .current_dir(root);
    let status = offload
        .status()
        .map_err(|error| format!("running nix-offload: {error}"))?;
    Ok(went(status.code(), itself, holds_sessions_now))
}

/// Whether nix-offload says this machine holds sessions now, asked
/// afresh, or not where it can't be asked.
fn holds_sessions_now() -> bool {
    takes().is_some_and(|takes| takes.lines().any(|line| line == HOLDS_SESSIONS))
}

/// Where a run went that nix-offload ended with `code`, on a machine
/// that builds for itself where `itself`. One nothing took is sorted by
/// whether the machine holds sessions now, `held`, asked only then: the
/// run may have waited an hour for its turn, or minutes for a builder,
/// on a machine whose sessions come and go, so what the machine said
/// before the run was sent told a keep turned away for sessions that it
/// got no turn, and one turned away for the turns that sessions held
/// it. nix-offload ends each the same, so this sorts by what the
/// machine holds and not by why the run ended: one cut short as the
/// sessions came reads as turned away for them.
fn went(code: Option<i32>, itself: bool, held: impl FnOnce() -> bool) -> Went {
    match code {
        Some(NOT_TAKEN) if itself => {
            if held() {
                Went::Held(turned_away(true))
            } else {
                Went::TurnedAway(turned_away(false))
            }
        }
        Some(NOT_TAKEN) => {
            eprintln!("changed-checks: no builder took the run");
            if held() {
                Went::Unsent(held_unsent(WHERE_SAID))
            } else {
                Went::Nowhere
            }
        }
        Some(code) => Went::Ended(u8::try_from(code).unwrap_or(1)),
        None => Went::Ended(1),
    }
}

/// How the run is told to wait for a turn where it runs, or none where
/// it is left as its asker set it (`asked`, a word and not an empty
/// value), which `elsewhere` takes off a run that builds nothing, or is
/// turned away at once: a
/// base kept ahead waits with the runs a turn is kept for; a run that
/// builds, on a machine that builds for itself and has such a run wait
/// (`behind`), waits behind them. One sent `first` is left as it was
/// before 8 December, turned away with every turn held: nix-offload
/// gives it no place ahead among the turns here, and the net, which
/// alone may ask for it, says a run turned away as one of its own.
fn waits(
    options: &Options,
    behind: bool,
    first: bool,
    asked: bool,
) -> Option<(&'static str, &'static str)> {
    if options.keep_base {
        Some(WAITS_HERE)
    } else if behind && options.build && !first && !asked {
        Some(WAITS_BEHIND)
    } else {
        None
    }
}

/// `words`, what this machine's nix-offload says it takes (`there
/// --takes`), a word a line, or none when it doesn't take this run: any
/// run needs `--changed` taken, and one keeping a base `--never-ask` too.
fn taken(options: &Options, words: String) -> Option<String> {
    let wanted: &[&str] = if options.keep_base {
        &["changed", "never-ask"]
    } else {
        &["changed"]
    };
    wanted
        .iter()
        .all(|word| words.lines().any(|line| line == *word))
        .then_some(words)
}

/// What this machine's nix-offload says it takes, a word a line, or
/// none when it can't be asked: it isn't there to start, or ends badly.
fn takes() -> Option<String> {
    let takes = Command::new("nix-offload")
        .args(["there", "--takes"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    takes
        .status
        .success()
        .then(|| String::from_utf8_lossy(&takes.stdout).into_owned())
}

/// Whether nix-offload says this machine builds for itself, so a run it
/// takes runs here in its turn rather than on a lent builder, or none
/// when it couldn't be asked.
pub fn builds_itself() -> Option<bool> {
    takes().map(|takes| said_builds_itself(&takes))
}

/// Whether `takes`, what nix-offload said it takes, says the machine
/// builds for itself.
fn said_builds_itself(takes: &str) -> bool {
    takes.lines().any(|line| line == BUILDS_ITSELF)
}

/// The run's arguments as the far side is given them: its base as the
/// merge base's commit `base`, which a ref named only here, such as a
/// branch, wouldn't be there; its system named, `system` unless the run
/// named one, since the far side may be another system, which would name
/// its own; and no `--first`, which is asked of nix-offload, never of the
/// far side's run.
fn given(options: &Options, base: &str, system: &str) -> Vec<String> {
    let mut given = Vec::new();
    let mut each = options.given.iter();
    while let Some(word) = each.next() {
        if word == "--first" {
            continue;
        }
        given.push(word.clone());
        if word == "--base" {
            each.next();
            given.push(base.to_owned());
        }
    }
    if options.system.is_none() {
        given.extend(["--system".to_owned(), system.to_owned()]);
    }
    given
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keep_waits_as_long_as_a_failure_on_a_machine_that_holds_sessions() {
        // Sent again in minutes, as a keep turned away for the turns
        // is, it fetched and named the checks beside the sessions each
        // time, and was said to have got no turn.
        let held = "this machine holds sessions, so no head is kept on it";
        for ended in [held_here(), turned_away(true)] {
            let what = ended.what.clone();
            assert_eq!(
                Went::Held(ended).kept(),
                Err(held.to_owned()),
                "a keep that ended «{what}» is sent again in minutes"
            );
        }
        assert_eq!(
            Went::TurnedAway(turned_away(false)).kept(),
            Ok(false),
            "a keep turned away for the turns isn't sent again in minutes"
        );
        // One no builder took isn't kept for want of a builder, which
        // is so whatever the machine holds.
        assert_eq!(
            Went::Unsent(held_unsent(PUT_RIGHT)).kept(),
            Err("it wasn't sent to a builder".to_owned())
        );
    }

    #[test]
    fn a_run_turned_away_is_sorted_by_what_the_machine_holds_after_it() {
        // What a keep that went so is told, which is all a keeper reads
        // of it: sent again in minutes, or why it waits as a failure.
        let soon = Ok(false);
        let sessions = Err("this machine holds sessions, so no head is kept on it".to_owned());
        let untaken = Err("it wasn't sent to a builder".to_owned());
        let failed = Err("the far side's run failed".to_owned());
        let unasked = || -> bool { panic!("the machine was asked what it holds") };
        assert_eq!(went(Some(75), true, || true).kept(), sessions);
        assert_eq!(went(Some(75), true, || false).kept(), soon);
        // One no builder took is told what the machine holds now too,
        // since `--here` runs it only where it holds none.
        assert!(
            matches!(went(Some(75), false, || true), Went::Unsent(_)),
            "a run no builder took, beside sessions, wasn't left unsent"
        );
        assert!(
            matches!(went(Some(75), false, || false), Went::Nowhere),
            "a run no builder took, beside no sessions, wasn't left to run here"
        );
        assert_eq!(went(Some(75), false, || true).kept(), untaken);
        // Only a run nothing took is worth a second ask.
        assert_eq!(went(Some(0), true, unasked).kept(), Ok(true));
        assert_eq!(went(Some(69), true, unasked).kept(), soon);
        assert_eq!(went(Some(1), true, unasked).kept(), failed);
        assert_eq!(went(None, true, unasked).kept(), failed);
    }
}
