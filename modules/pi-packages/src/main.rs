//! pi-packages: each of pi's packages built into a version of its own and
//! swapped in whole (src/lib.rs says how).
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit: its help says each command, a bare line is
//! `status`, and `--json` answers each as one object naming its schema,
//! `pi-packages.<command>/1`, with `--format jsonl` a package a line. The
//! account's `pi-packages` names the settings with `--config FILE`, which
//! the unit's runs name themselves (home.nix).

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure, Format, Help, Room, layout};

use pi_packages::ask::{Asked, Named, asked, usage};
use pi_packages::config::{Config, Package};
use pi_packages::crossing::{self, Crossing};
use pi_packages::environment;
use pi_packages::follows::{self, Names};
use pi_packages::hold::{self, Hold};
use pi_packages::moves::{self, Move};
use pi_packages::run::{self, Done, Outcome, Pace};
use pi_packages::version::Place;

/// Characters of a commit worth showing.
const SHORT: usize = 8;

/// What it says of itself, set as help and read by the check.
fn help() -> Help {
    Help::new(
        "pi-packages",
        "builds pi's packages as versions and swaps each in whole",
    )
    .example("pi-packages", "where each package is, and any hold")
    .example(
        "pi-packages update --now",
        "each to its branch's head or its ref, swapped in now",
    )
    .example("pi-packages hold a demo", "swaps nothing until released")
    .subcommand(
        sub("status", "where each package's current is, and any hold")
            .example("pi-packages status", "the same as bare pi-packages"),
    )
    .subcommand(
        sub(
            "update",
            "each to its branch or ref, swapping hourly at most",
        )
        .example("pi-packages update", "builds each, swapping in on the hour")
        .example("pi-packages update --now", "swaps in now")
        .example(
            "pi-packages update --now --at KEY=COMMIT",
            "that package to that commit alone",
        )
        .option("--now", "swaps in now, unless a hold stands")
        .option(
            "--at KEY=COMMIT",
            "one package, KEY as status names it, to a whole commit on its line",
        )
        .exit(Exit::Failed, "a package wasn't updated"),
    )
    .subcommand(
        sub("sweep", "removes the versions no pi runs")
            .example("pi-packages sweep", "frees what no pi holds")
            .exit(Exit::Failed, "a version wasn't swept"),
    )
    .subcommand(
        sub("hold", "swaps nothing, however an update runs")
            .example("pi-packages hold a demo", "until released")
            .example("pi-packages hold --for 2h a demo", "for two hours")
            .argument("<why>...", "what it's held for, said with status")
            .option("--for LENGTH", "only that long, as 90m or 2h")
            .exit(Exit::Failed, "the hold couldn't be put"),
    )
    .subcommand(
        sub("release", "ends the hold")
            .example("pi-packages release", "updates swap in again")
            .exit(Exit::Failed, "the hold couldn't be ended"),
    )
    .option(
        "--config FILE",
        "the settings file the account's command gives",
    )
    .exit(
        Exit::Failed,
        "a package wasn't updated or swept, or a hold failed",
    )
    .exit(Exit::Config, "the settings couldn't be read")
}

/// A subcommand, reading the settings file as every one does.
fn sub(name: &str, about: &str) -> Help {
    Help::new(name, about)
        .option(
            "--config FILE",
            "the settings file the account's command gives",
        )
        .exit(Exit::Config, "the settings couldn't be read")
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), body)
}

fn body(context: &Context) -> Result<(), Failure> {
    let words: Vec<&str> = context.args.iter().map(String::as_str).collect();
    match asked(&words)? {
        Asked::Help if context.format().is_json() => said(context.answer(&help().json())),
        Asked::Help => said(context.say(&help().text(&context.out, context.room))),
        Asked::Update { file, pace, at } => update(context, &read(file)?, pace, at),
        Asked::Sweep(file) => sweep(context, &read(file)?),
        Asked::Status(file) => status(context, &read(file)?),
        Asked::Hold { file, why, length } => put_hold(context, &read(file)?, why, length),
        Asked::Release(file) => release(context, &read(file)?),
    }
}

fn read(file: &Path) -> Result<Config, Failure> {
    Config::read(file)
        .map_err(|why| Failure::new(Exit::Config, "the settings couldn't be read").because(why))
}

/// An answer said, or why it couldn't be.
fn said(done: std::io::Result<()>) -> Result<(), Failure> {
    done.map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })
}

/// One answer in the form asked: its lines for a person, its facts as one
/// object for `json`, and for `jsonl` a line of each kind it holds.
fn answer(
    context: &Context,
    text: &[String],
    whole: &Value,
    lines: &[(&str, Value)],
) -> Result<(), Failure> {
    said(match context.format() {
        Format::Jsonl => lines
            .iter()
            .try_for_each(|(kind, fields)| context.line(kind, fields)),
        format if format.is_json() => context.answer(whole),
        _ => context.say(&text.iter().fold(String::new(), |said, line| {
            said + &fitted(line, context.room) + "\n"
        })),
    })
}

/// How far in a line's words go on when its lead is too long to hang under.
const INSET: usize = 4;

/// A line set to the room: wrapped under the words after its lead, a
/// package's name or the hold, while that lead takes half the room at most,
/// and a few cells in past that. Into a pipe it's the line as it was.
fn fitted(line: &str, room: Room) -> String {
    let Some(cells) = room.cells() else {
        return line.to_owned();
    };
    if layout::width(line) <= cells {
        return line.to_owned();
    }
    match line.split_once(": ") {
        Some((lead, rest)) if layout::width(lead) + 2 <= cells / 2 => {
            format!(
                "{lead}: {}",
                layout::hung(rest, layout::width(lead) + 2, room)
            )
        }
        _ => layout::hung(line, INSET, room),
    }
}

/// A moment in RFC 3339.
fn instant(at: SystemTime) -> String {
    let seconds = at
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs();
    terminal_kit::time::rfc3339(i64::try_from(seconds).unwrap_or(i64::MAX))
}

/// What status says of the last crossing a package made, and the same
/// as facts. Its time is read as the file gives it, which a hand may
/// have written past any clock.
fn last_crossing(name: &str, last: &Crossing) -> (String, Value) {
    let at = terminal_kit::time::rfc3339(i64::try_from(last.at).unwrap_or(i64::MAX));
    let fact = json!({
        "at": at,
        "from": last.from,
        "to": last.to,
        "branch": last.branch,
    });
    (crossing::told(name, &last.cut(SHORT), &at), fact)
}

/// What status says of the last thing that became of a package's swaps,
/// and the same as facts.
fn last_move(name: &str, last: &Move) -> (String, Value) {
    let at = terminal_kit::time::rfc3339(i64::try_from(last.at).unwrap_or(i64::MAX));
    (last.told(name, &at, short), last.fact(&at))
}

/// How long a hold lasts, as a person reads it.
fn how_long(now: SystemTime, hold: &Hold) -> String {
    hold.until.map_or_else(
        || "until released".to_owned(),
        |until| format!("for {} more minutes", minutes_until(now, until)),
    )
}

/// A hold as facts: why, and until when, null when until released.
fn hold_fact(hold: &Hold) -> Value {
    json!({ "why": hold.why, "until": hold.until.map(instant) })
}

fn put_hold(
    context: &Context,
    config: &Config,
    why: String,
    length: Option<Duration>,
) -> Result<(), Failure> {
    let now = SystemTime::now();
    let hold = Hold {
        why,
        until: length.map(|length| now + length),
    };
    hold::put(config, &hold)
        .map_err(|why| Failure::new(Exit::Failed, "the hold couldn't be kept").because(why))?;
    let fact = hold_fact(&hold);
    answer(
        context,
        &[format!(
            "swaps are held {}: {}",
            how_long(now, &hold),
            hold.why
        )],
        &json!({ "schema": "pi-packages.hold/1", "hold": fact }),
        &[("hold", fact.clone())],
    )
}

fn release(context: &Context, config: &Config) -> Result<(), Failure> {
    let released = hold::release(config)
        .map_err(|why| Failure::new(Exit::Failed, "the hold couldn't be ended").because(why))?;
    let text = if released {
        "the hold is over; the next update swaps in what waited"
    } else {
        "no hold stood"
    };
    answer(
        context,
        &[text.to_owned()],
        &json!({ "schema": "pi-packages.release/1", "released": released }),
        &[("release", json!({ "released": released }))],
    )
}

fn short(commit: &str) -> &str {
    commit.get(..SHORT).unwrap_or(commit)
}

fn name(package: &Package) -> String {
    package.key.to_string_lossy().into_owned()
}

/// Whole minutes from `now` to `until`, rounded up, so a wait never reads
/// as none.
fn minutes_until(now: SystemTime, until: SystemTime) -> u64 {
    until
        .duration_since(now)
        .unwrap_or(Duration::ZERO)
        .as_secs()
        .div_ceil(60)
}

/// What an update did for one package, as a person reads it.
fn outcome_lines(
    package: &Package,
    outcome: &Outcome,
    now: SystemTime,
    named: bool,
) -> Vec<String> {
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
fn outcome_fact(package: &Package, outcome: &Outcome) -> Value {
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

fn update(
    context: &Context,
    config: &Config,
    pace: Pace,
    at: Option<Named>,
) -> Result<(), Failure> {
    let mut failed = Vec::new();
    let mut text = Vec::new();
    let mut lines = Vec::new();
    let now = SystemTime::now();
    let updated = match at {
        None => run::update(config, now, pace),
        Some(named) => vec![
            run::update_at(config, now, pace, named.key, named.commit)
                .ok_or_else(|| no_package(config, named.key))?,
        ],
    };
    for (package, outcome) in updated {
        let name = name(&package);
        let fact = match outcome {
            Err(why) => {
                text.push(format!("{name}: not updated: {why}"));
                failed.push(name.clone());
                json!({ "package": name, "done": "not_updated", "why": why })
            }
            Ok(outcome) => {
                text.extend(outcome_lines(&package, &outcome, now, at.is_some()));
                // A swap turned back or left unread fails the run, so
                // whatever started it says so as it says any failure.
                if matches!(
                    outcome.done,
                    Done::Failed { .. } | Done::TurnedBack { .. } | Done::Unread { .. }
                ) {
                    failed.push(name.clone());
                }
                outcome_fact(&package, &outcome)
            }
        };
        lines.push(("package", fact));
    }
    // One line each age-out, which the daily disk figure counts.
    let aged = run::age_jiti(config, now).map(|aged| {
        let days = run::JITI_KEEPS.as_secs() / (24 * 3600);
        text.push(format!(
            "jiti: removed {} files, {} bytes, older than {days} days",
            aged.files, aged.bytes
        ));
        json!({ "removed_files": aged.files, "removed_bytes": aged.bytes, "older_than_days": days })
    });
    let packages: Vec<Value> = lines.iter().map(|(_, fact)| fact.clone()).collect();
    if let Some(aged) = &aged {
        lines.push(("jiti", aged.clone()));
    }
    answer(
        context,
        &text,
        &json!({ "schema": "pi-packages.update/1", "packages": packages, "jiti_aged": aged }),
        &lines,
    )?;
    unless_failed(&failed, "not every package was updated", "not updated")
}

/// `--at` named a key no package has, saying the keys there are.
fn no_package(config: &Config, key: &Path) -> Failure {
    let keys: Vec<String> = config.packages.iter().map(name).collect();
    usage(format!("no package is {}", key.display()))
        .because(format!("the packages are {}", keys.join(", ")))
}

/// A failure naming each package that failed, if any did.
fn unless_failed(failed: &[String], what: &str, said: &str) -> Result<(), Failure> {
    if failed.is_empty() {
        Ok(())
    } else {
        Err(Failure::new(Exit::Failed, what)
            .because(format!("{said}: {}", failed.join(", ")))
            .try_this("pi-packages update"))
    }
}

fn sweep(context: &Context, config: &Config) -> Result<(), Failure> {
    let mut failed = Vec::new();
    let mut text = Vec::new();
    let mut lines = Vec::new();
    for (package, removed) in run::sweep(config) {
        let name = name(&package);
        let fact = match removed {
            Ok(Some(removed)) => {
                if removed > 0 {
                    text.push(format!(
                        "{name}: removed {removed} old versions nothing uses"
                    ));
                }
                json!({ "package": name, "done": "swept", "removed_versions": removed })
            }
            Ok(None) => {
                text.push(format!(
                    "{name}: an update holds it, and removes what it can"
                ));
                json!({ "package": name, "done": "busy", "removed_versions": null })
            }
            Err(why) => {
                text.push(format!("{name}: nothing removed: {why}"));
                failed.push(name.clone());
                json!({ "package": name, "done": "failed", "removed_versions": 0, "why": why })
            }
        };
        lines.push(("package", fact));
    }
    let packages: Vec<Value> = lines.iter().map(|(_, fact)| fact.clone()).collect();
    answer(
        context,
        &text,
        &json!({ "schema": "pi-packages.sweep/1", "packages": packages }),
        &lines,
    )?;
    unless_failed(&failed, "not every package was swept", "nothing removed")
}

fn status(context: &Context, config: &Config) -> Result<(), Failure> {
    let now = SystemTime::now();
    let standing = hold::standing(config, now);
    let mut text = Vec::new();
    let mut lines = Vec::new();
    if let Some(hold) = &standing {
        text.push(format!(
            "swaps are held {}: {}",
            how_long(now, hold),
            hold.why
        ));
        lines.push(("hold", hold_fact(hold)));
    }
    let env = environment::build_env(config);
    for package in &config.packages {
        let name = name(package);
        let place = Place::of(config, package);
        let current = place.current_commit();
        let at = match &current {
            Some(commit) => format!("{name}: current is {}", short(commit)),
            None => format!("{name}: nothing installed yet"),
        };
        // What the ref names as the mirror last fetched it, so a ref
        // that was never moved, or was taken away, is seen here.
        let names = package
            .follows
            .as_ref()
            .map(|reference| (reference, follows::named(config, &place, reference, &env)));
        text.push(match &names {
            Some((reference, names)) => {
                let cut = names
                    .clone()
                    .map(|commit| commit.map(|commit| short(&commit).to_owned()));
                format!("{at}; {}", follows::told(reference, &cut))
            }
            None => at,
        });
        let names = names.and_then(|(_, names)| names.ok().flatten());
        // The last time `current` crossed to a branch that didn't hold
        // what it left, which the update that did it said once.
        let crossed = match crossing::last(&place) {
            Ok(last) => last.as_ref().map(|last| last_crossing(&name, last)),
            Err(why) => Some((
                format!("{name}: its crossings couldn't be read: {why}"),
                json!({ "unread": why }),
            )),
        };
        let crossed = crossed.map(|(line, fact)| {
            text.push(line);
            fact
        });
        // What became of its last swap: a move, a wait or a turn back.
        let moved = match moves::last(&place) {
            Ok(last) => last.as_ref().map(|last| last_move(&name, last)),
            Err(why) => Some((
                format!("{name}: what became of its swaps couldn't be read: {why}"),
                json!({ "unread": why }),
            )),
        };
        let moved = moved.map(|(line, fact)| {
            text.push(line);
            fact
        });
        lines.push((
            "package",
            json!({
                "package": name,
                "current": current,
                "follows": package.follows,
                "names": names,
                "last_crossing": crossed,
                "last_move": moved,
            }),
        ));
    }
    let packages: Vec<Value> = lines
        .iter()
        .filter(|(kind, _)| *kind == "package")
        .map(|(_, fact)| fact.clone())
        .collect();
    answer(
        context,
        &text,
        &json!({
            "schema": "pi-packages.status/1",
            "hold": standing.as_ref().map(hold_fact),
            "packages": packages,
        }),
        &lines,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: &str = "swaps are held until released: a demo of the launcher at three, \
                        so nothing moves under it";

    /// A package on `main`, and what an update that moved it between
    /// two commits did, crossing or not.
    fn moved(crossed: bool) -> (Package, Outcome) {
        let package = Package {
            url: "https://example.com/harness".to_owned(),
            branch: "main".to_owned(),
            key: "example.com/harness".into(),
            folder: None,
            follows: None,
            guard: None,
        };
        let outcome = Outcome {
            done: Done::Moved {
                from: Some("0123456789abcdef".to_owned()),
                to: "fedcba9876543210".to_owned(),
            },
            crossed,
            removed: 0,
            unfetched: None,
            unwarmed: Vec::new(),
            unkept: None,
        };
        (package, outcome)
    }

    #[test]
    fn an_update_that_crossed_says_so_in_a_line_of_its_own_and_as_a_fact() {
        let (package, crossing) = moved(true);
        let (_, along) = moved(false);
        let now = SystemTime::now();

        let said = outcome_lines(&package, &crossing, now, false);
        let plain = outcome_lines(&package, &along, now, false);

        assert_eq!(
            said,
            [
                "example.com/harness: moved from 01234567 to fedcba98",
                "example.com/harness: main doesn't hold 01234567, which was installed, so \
                 nothing says what it moved to is the newer",
            ],
            "a crossing wasn't said after its move, by the branch and what it left"
        );
        assert_eq!(
            plain,
            ["example.com/harness: moved from 01234567 to fedcba98"],
            "a move along the branch said more than that it moved"
        );
        assert_eq!(
            outcome_fact(&package, &crossing)["crossed"],
            json!(true),
            "a crossing wasn't among the update's facts"
        );
        assert_eq!(
            outcome_fact(&package, &along)["crossed"],
            json!(false),
            "a move along the branch was a crossing among the update's facts"
        );
    }

    #[test]
    fn status_says_the_last_crossing_by_its_time_its_commits_and_its_branch() {
        let last = Crossing {
            at: 86_400,
            from: "0123456789abcdef".to_owned(),
            to: "fedcba9876543210".to_owned(),
            branch: "main".to_owned(),
        };

        let (line, fact) = last_crossing("example.com/harness", &last);

        assert_eq!(
            line,
            "example.com/harness: last crossed at 1970-01-02T00:00:00Z, from 01234567 to \
             fedcba98 of main, which didn't hold 01234567",
            "the last crossing is said some other way"
        );
        assert_eq!(
            fact,
            json!({
                "at": "1970-01-02T00:00:00Z",
                "from": "0123456789abcdef",
                "to": "fedcba9876543210",
                "branch": "main",
            }),
            "the last crossing's facts are some others"
        );
    }

    #[test]
    fn a_crossing_kept_with_a_time_no_clock_reaches_is_still_said() {
        // The file is one a hand can write, and status reads it for
        // every package.
        let last = Crossing {
            at: u64::MAX,
            from: "0123456789abcdef".to_owned(),
            to: "fedcba9876543210".to_owned(),
            branch: "main".to_owned(),
        };

        let (line, _) = last_crossing("example.com/harness", &last);

        assert!(
            line.ends_with("from 01234567 to fedcba98 of main, which didn't hold 01234567"),
            "a crossing with a time past the clock's range wasn't said: {line}"
        );
    }

    #[test]
    fn a_long_line_wraps_under_the_words_after_its_lead() {
        let line = "example.com/harness: not updated: its mirror couldn't be fetched from \
                    example.com, which didn't answer";
        let lines: Vec<String> = fitted(line, Room::Cells(60))
            .lines()
            .map(str::to_owned)
            .collect();
        let lead = "example.com/harness: ".len();
        assert!(lines.len() > 1, "it should wrap at 60: {lines:?}");
        for line in &lines {
            assert!(layout::width(line) <= 60, "{line:?} runs past 60");
        }
        for line in &lines[1..] {
            assert_eq!(
                &line[..lead],
                " ".repeat(lead),
                "{line:?} should hang under its lead"
            );
        }
    }

    #[test]
    fn a_lead_past_half_the_room_hangs_a_few_cells_in() {
        let lines: Vec<String> = fitted(HELD, Room::Cells(60))
            .lines()
            .map(str::to_owned)
            .collect();
        assert!(lines.len() > 1, "it should wrap at 60: {lines:?}");
        for line in &lines[1..] {
            assert!(
                line.starts_with("    ") && !line.starts_with("     "),
                "{line:?} should start 4 in"
            );
        }
    }

    #[test]
    fn into_a_pipe_a_line_is_as_it_was() {
        assert_eq!(
            fitted(HELD, Room::Unbounded),
            HELD,
            "a pipe should take the line whole"
        );
    }

    #[test]
    fn a_line_that_fits_is_left_alone() {
        let line = "example.com/harness: current is 0123abcd";
        assert_eq!(
            fitted(line, Room::Cells(60)),
            line,
            "a short line should stay as it is"
        );
    }
}
