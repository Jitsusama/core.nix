//! What an update did for one package, as a person reads it and as
//! facts: a line and a fact for each way an update ends (run.rs), and
//! the lines of what went wrong beside it.

use std::time::SystemTime;

use serde_json::{Value, json};

use pi_packages::config::Package;
use pi_packages::follows::{self, Names};
use pi_packages::run::{Done, Outcome};

use crate::{SHORT, hold_fact, how_long, instant, minutes_until, name, short};

/// What an update did for one package, as a person reads it.
pub fn lines(package: &Package, outcome: &Outcome, now: SystemTime, named: bool) -> Vec<String> {
    let name = name(package);
    let mut lines = vec![match &outcome.done {
        Done::Current { commit } if named => format!("{name}: at {}, as named", short(commit)),
        Done::Current { commit } => match &package.follows {
            Some(reference) => {
                follows::stands(&name, short(commit), reference, package.folder.as_deref())
            }
            None => format!("{name}: at {}, its branch's head", short(commit)),
        },
        Done::Stays { commit, names } => follows::stays(
            &name,
            short(commit),
            package.follows.as_deref().unwrap_or("its ref"),
            names.as_ref().map(|names| names.cut(SHORT)).as_ref(),
        ),
        Done::Moved {
            from: Some(from),
            to,
        } => format!("{name}: moved from {} to {}", short(from), short(to)),
        Done::Moved { from: None, to } => format!("{name}: installed at {}", short(to)),
        Done::Rebuilt { commit } => format!(
            "{name}: {} built again, since its dependencies lay outside pi-packages' own store",
            short(commit)
        ),
        Done::Relaid { commit } => format!(
            "{name}: {} made again, since its settings turned it between a whole repository \
             and a folder of one",
            short(commit)
        ),
        Done::Busy => format!("{name}: another update holds it, so this one left it"),
        Done::OnHold { commit, hold } => format!(
            "{name}: {} waits, since swaps are held {}: {}; `pi-packages release` ends the hold",
            short(commit),
            how_long(now, hold),
            hold.why
        ),
        Done::Held { commit, until } => format!(
            "{name}: {} waits {} more minutes, since installs swap in at most once an hour; \
             `pi-packages update --now` swaps it in now",
            short(commit),
            minutes_until(now, *until)
        ),
        Done::Failed { commit, why } => format!(
            "{name}: {} not swapped in, current left as it was: {why}",
            short(commit)
        ),
        Done::Waits {
            commit,
            why,
            restarts,
        } => format!(
            "{name}: {} is built and waits, {}: {why}",
            short(commit),
            if *restarts {
                "since its swap restarts what its person meets"
            } else {
                "though its swap restarts nothing"
            }
        ),
        Done::TurnedBack { commit, to, why } => format!(
            "{name}: moved to {} and turned back to {}, which no update takes again \
             until one names it: {why}",
            short(commit),
            short(to)
        ),
        Done::KeptFrom {
            commit,
            turned,
            why,
        } => format!(
            "{name}: stays at {}, since {} was turned back: {why}; \
             `pi-packages update --now --at {name}={turned}` takes it again",
            short(commit),
            short(turned)
        ),
        Done::Unread { from, to, why } => format!(
            "{name}: moved from {} to {}, and how it went wasn't read: {why}",
            short(from),
            short(to)
        ),
    }];
    lines.extend(beside_lines(package, outcome));
    lines
}

/// What an update says of one package after what it did: that it
/// crossed, and what it couldn't fetch, warm or keep, and what it removed.
fn beside_lines(package: &Package, outcome: &Outcome) -> Vec<String> {
    let name = name(package);
    let mut lines = Vec::new();
    if let (
        true,
        Done::Moved {
            from: Some(from), ..
        },
    ) = (outcome.crossed, &outcome.done)
    {
        lines.push(follows::crossed(&name, &package.branch, short(from)));
    }
    if let Some(why) = &outcome.unfetched {
        lines.push(format!(
            "{name}: could not fetch, so used the last commit seen: {why}"
        ));
    }
    for why in &outcome.unwarmed {
        lines.push(format!(
            "{name}: a pi's cache was not warmed before the swap: {why}"
        ));
    }
    if let Some(why) = &outcome.unkept {
        lines.push(format!(
            "{name}: what became of its swap couldn't be kept for status to say: {why}"
        ));
    }
    if outcome.removed > 0 {
        lines.push(format!(
            "{name}: removed {} old versions nothing uses",
            outcome.removed
        ));
    }
    lines
}

/// What an update did for one package, as facts.
pub fn fact(package: &Package, outcome: &Outcome) -> Value {
    let names = match &outcome.done {
        Done::Stays { names, .. } => names.as_ref(),
        _ => None,
    };
    let apart = names.map(|names| matches!(names, Names::Apart(_)));
    let (restarts, turned) = match &outcome.done {
        Done::Waits { restarts, .. } => (Some(*restarts), None),
        Done::KeptFrom { turned, .. } => (None, Some(turned)),
        _ => (None, None),
    };
    let (done, commit, from, why, waits_until, hold) = match &outcome.done {
        Done::Current { commit } => ("current", Some(commit), None, None, None, None),
        Done::Stays { commit, .. } => ("stays", Some(commit), None, None, None, None),
        Done::Moved { from, to } => {
            let done = if from.is_some() { "moved" } else { "installed" };
            (done, Some(to), from.as_ref(), None, None, None)
        }
        // Either way `current` holds the same commit in a folder made anew.
        Done::Rebuilt { commit } | Done::Relaid { commit } => {
            ("rebuilt", Some(commit), None, None, None, None)
        }
        Done::Busy => ("busy", None, None, None, None, None),
        Done::Held { commit, until } => (
            "spaced",
            Some(commit),
            None,
            None,
            Some(instant(*until)),
            None,
        ),
        Done::OnHold { commit, hold } => (
            "on_hold",
            Some(commit),
            None,
            None,
            None,
            Some(hold_fact(hold)),
        ),
        Done::Failed { commit, why } => ("failed", Some(commit), None, Some(why), None, None),
        Done::Waits { commit, why, .. } => ("waits", Some(commit), None, Some(why), None, None),
        // `commit` is where `current` is now, and `from` the commit it
        // moved to and back from.
        Done::TurnedBack { commit, to, why } => {
            ("turned_back", Some(to), Some(commit), Some(why), None, None)
        }
        Done::KeptFrom { commit, why, .. } => {
            ("kept_from", Some(commit), None, Some(why), None, None)
        }
        Done::Unread { from, to, why } => ("unread", Some(to), Some(from), Some(why), None, None),
    };
    json!({
        "package": name(package),
        "done": done,
        "commit": commit,
        "follows": package.follows,
        "names": names.map(Names::commit),
        "apart": apart,
        "crossed": outcome.crossed,
        "from": from,
        "why": why,
        "restarts": restarts,
        "turned_back": turned,
        "unkept": outcome.unkept,
        "waits_until": waits_until,
        "hold": hold,
        "unfetched": outcome.unfetched,
        "unwarmed": outcome.unwarmed,
        "removed_versions": outcome.removed,
    })
}
