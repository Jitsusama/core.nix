//! What each axis is read by: every source as text, each parsed by a
//! function of its own so it's tested without the machine, and the one
//! function that reads them all from the machine, cheaply.
//!
//! Long because every axis's reading sits here beside the one read of
//! the machine that feeds them all, so a source read twice shows.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

use super::messages::{self, Note};
use super::{Axis, Bar, Reading, shown};
use super::{
    asks, counted, faults, kept, landings, launcher, measure, network, plans, repository, responds,
};
use crate::day::Day;
use crate::mesh::{self, Mesh};
use crate::{DAY, command};

/// Everything the axes are read from, as text, so reading them is tested
/// without the machine.
#[derive(Debug, Default)]
pub struct Sources {
    /// The daily measures, oldest first.
    pub measures: Vec<String>,
    pub card: String,
    /// cadence's newest day, when one has been kept.
    pub day: Option<Day>,
    /// The systemd units failed now, one a line.
    pub failed: String,
    /// The mesh's messages of the last two days, so a question of
    /// cadence's a day old is there to count, and its presences that say
    /// live for a pi that's gone.
    pub messages: Vec<Note>,
    pub ghosts: Option<usize>,
    /// `$XDG_RUNTIME_DIR/jobs/quests.json`.
    pub quests: String,
    /// Each file under `mission/waiting/`.
    pub waiting: Vec<String>,
    /// `mission/asks.jsonl`, the orchestrator's record of his asks.
    pub asks: String,
    /// Why the asks list was left unread, when it was.
    pub asks_unread: Option<String>,
    /// `niri msg -j windows`, when niri answered.
    pub windows: Option<String>,
    /// `notices/notices.json`.
    pub notices: String,
    /// `/proc/pressure/cpu` and `/proc/meminfo`.
    pub pressure: String,
    pub meminfo: String,
    /// What spend is judged by: the changes that reached him, and the bill.
    pub landings: landings::Sources,
    /// The harness's changes, read the same way.
    pub harness: landings::Sources,
    /// The machine repository's changes, read the same way.
    pub machine: landings::Sources,
    /// The active quests and whether they're worked on and planned.
    pub plans: plans::Sources,
    /// What code-health and health have already counted.
    pub counted: counted::Sources,
    /// cadence day's findings ledger whole, closed entries too.
    pub ledger: String,
    /// Each of cadence's kept days' figures, by its date.
    pub dated: kept::Dated,
    /// How often health counted each launcher latency on the newest kept
    /// day, what a held fix's saving is counted over.
    pub often: kept::Often,
    /// What health's day file says the logs said went wrong.
    pub faults: faults::Faults,
    /// The network's two day files, the eero's and the shaper's.
    pub network: network::Sources,
    /// Now, in seconds, and the moment the reading's day began.
    pub now: i64,
    pub midnight: i64,
}

/// The ten axes, read from `s`.
#[must_use]
pub fn read(s: &Sources) -> Vec<Axis> {
    vec![
        resources(s),
        time(s),
        quality(s),
        collaboration(s),
        axis(
            "security",
            [
                vec![
                    counted::musts(&s.counted, s.now),
                    counted::holes(&s.counted),
                    faults::security(&s.faults),
                ],
                counted::asks(&s.counted),
            ]
            .concat(),
        ),
        organization(s),
        scale(s),
        axis(
            "polish",
            // Nothing counts how what he sees meets the design's bar yet,
            // so polish says so rather than borrow another axis's figure;
            // what it does count is how often the launcher fits his search.
            vec![
                launcher::missed(&s.counted),
                Reading::new(
                    "{} surfaces that failed the design's checks this week",
                    None,
                    "",
                    crate::KEEPER,
                )
                .bar(Bar::AtMost(0.0))
                .detail(Some(
                    "nothing counts this yet; Friday's blind-spot review takes it".into(),
                ))
                .his(),
            ],
        ),
        axis(
            "responsiveness",
            [
                launcher::readings(&s.counted),
                responds::stalls(s.day.as_ref().map(|d| &d.figures)),
                responds::responds(&s.counted),
                responds::places(&s.counted),
                vec![responds::typing(&s.counted)],
            ]
            .concat(),
        ),
        stress(s),
    ]
}

fn resources(s: &Sources) -> Axis {
    // Spend is the bill per core or harness change that reached him and
    // stayed, beside how many reached him, so a cheaper day that brought
    // fewer is out.
    let (bill, changes, _) =
        landings::readings(&s.landings, &s.harness, s.now, &TimeZone::system());
    let figure = |key: &str| s.day.as_ref().and_then(|d| d.figures.get(key).copied());
    let (_, swap) = crate::records::memory(&s.meminfo);
    let now = crate::records::avg300(&s.pressure);
    let mut readings = vec![
        bill,
        changes,
        landings::harness(&s.harness, s.now, &TimeZone::system()),
        repository::reading(&s.machine, s.now, &TimeZone::system()),
        measure::rewrites(s.measures.last().map(String::as_str)),
        Reading::new(
            "agents' CPU pressure {} over the day",
            figure("pressure.cpu.jobs"),
            "%",
            "5FWIUS",
        )
        .bar(Bar::AtMost(15.0))
        .detail(now.map(|n| {
            format!(
                "the machine's {} now, {} GiB of swap",
                shown(n, "%"),
                shown(swap, "")
            )
        }))
        .from("cadence's day, lag-watch's figures"),
        Reading::new(
            "{} machine-wide out-of-memory kills over the day",
            figure("oom.machine"),
            "",
            "80ECO2",
        )
        .bar(Bar::AtMost(0.0))
        .from("cadence's day, the kernel's journal"),
        measure::one_call(s.measures.last().map(String::as_str)),
    ];
    readings.extend(network::eero(&s.network));
    readings.extend(network::shaper(&s.network));
    readings.extend(counted::held(&s.counted));
    axis("resources", readings)
}

fn time(s: &Sources) -> Axis {
    let waiting = card_waiting(&s.card);
    let on = card_median(&s.card, "Merge to on").or_else(|| {
        // None landed in the hour: the oldest still waiting is how long
        // merge to on is running.
        waiting.iter().copied().reduce(f64::max)
    });
    // His asks first, read from his words to his laptop; the card's
    // three follow, each starting at a merge he never sees.
    let mut readings = asks::readings(&s.asks, s.asks_unread.as_deref(), s.now);
    readings.extend([
        Reading::new("merge to on {}", on, " min", "80ECO2")
            .bar(Bar::AtMost(18.0))
            .detail((!waiting.is_empty()).then(|| match waiting.len() {
                1 => "1 merge not on yet".to_owned(),
                n => format!("{n} merges not on yet"),
            }))
            .from("cadence's card"),
        Reading::new(
            "last commit to merge {}",
            card_median(&s.card, "Last commit to merge"),
            " min",
            "80ECO2",
        )
        .bar(Bar::AtMost(20.0))
        .from("cadence's card"),
        Reading::new(
            "VM wait {}",
            card_median(&s.card, "VM wait"),
            " min",
            "5FWIUS",
        )
        .bar(Bar::AtMost(2.0))
        .from("cadence's card"),
    ]);
    axis("time to done", readings)
}

fn quality(s: &Sources) -> Axis {
    let crashes = s.day.as_ref().and_then(|d| d.named.get("crashes"));
    let most = crashes.map(|c| {
        let mut named: Vec<(&String, &u32)> = c.iter().collect();
        named.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        named
            .iter()
            .take(3)
            .map(|(name, n)| format!("{name} {n}"))
            .collect::<Vec<_>>()
            .join(", ")
    });
    let failed: Vec<&str> = s.failed.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut readings = vec![
        counted::crashes(&s.counted),
        // Every program's, ours with his, over cadence's day: a
        // stand-in beside his own, since agents' tests crash on purpose.
        Reading::new(
            "{} crashes of every program over the day",
            crashes.map(|c| f64::from(c.values().sum::<u32>())),
            "",
            "80ECO2",
        )
        .bar(Bar::AtMost(5.0))
        .detail(most.filter(|m| !m.is_empty()).map(|m| format!("most {m}")))
        .from("cadence's day, coredumpctl"),
        Reading::new(
            "{} units failed now",
            Some(count(failed.len())),
            "",
            "80ECO2",
        )
        .bar(Bar::AtMost(0.0))
        .detail((!failed.is_empty()).then(|| {
            failed
                .iter()
                .filter_map(|l| l.split_whitespace().next())
                .collect::<Vec<_>>()
                .join(", ")
        }))
        .from("systemctl --failed, the system's and the account's"),
        Reading::new(
            "the net {} behind main",
            card_net(&s.card),
            " min",
            "D5QEKR",
        )
        .bar(Bar::AtMost(60.0))
        .from("cadence's card"),
        landings::readings(&s.landings, &s.harness, s.now, &TimeZone::system()).2,
    ];
    // What the logs said went wrong, as Joel listed it on 11 November.
    readings.extend(faults::quality(&s.faults));
    readings.push(kept::came_back(&s.ledger, &s.dated, &s.often, s.now));
    axis("quality", readings)
}

/// How far back the mesh's messages are read, in seconds: two days, so a
/// question of cadence's left a day is there to count.
const MESSAGES_FOR: i64 = 2 * DAY;

/// The questions of `messages` with no answer from any peer: another's
/// asked in the last day, more than half an hour before `now`, and one of
/// cadence's hourly questions, by the ids in `asked`, more than a day
/// before it, within the two days read.
fn unanswered(messages: &[Note], now: i64, asked: &BTreeSet<String>) -> usize {
    let answered: BTreeSet<&str> = messages.iter().filter_map(|m| m.re.as_deref()).collect();
    let (day, asked_by) = ((now - DAY) * 1000, (now - 30 * 60) * 1000);
    messages
        .iter()
        .filter(|m| m.intent == "question" && !answered.contains(m.id.as_str()))
        .filter(|m| {
            mesh::stamped_at(&m.id).is_some_and(|at| {
                if messages::hourly(m, asked) {
                    at < day
                } else {
                    (day..asked_by).contains(&at)
                }
            })
        })
        .count()
}

fn collaboration(s: &Sources) -> Axis {
    let day = (s.now - DAY) * 1000;
    let recent: Vec<&Note> = s
        .messages
        .iter()
        .filter(|m| mesh::stamped_at(&m.id).is_some_and(|at| at >= day))
        .collect();
    let all = recent.len();
    let fyi = recent.iter().filter(|m| m.intent == "fyi").count();
    let unanswered = unanswered(&s.messages, s.now, &crate::findings::asked_in(&s.ledger));
    let read = all > 0;
    axis(
        "collaboration",
        vec![
            counted::corrected(&s.counted),
            Reading::new(
                "{} of the mesh's messages are fyi",
                read.then(|| percent(fyi, all)),
                "%",
                "85PKB2",
            )
            .bar(Bar::AtMost(40.0))
            .detail(read.then(|| {
                format!(
                    "{} of {} in the last day",
                    shown(count(fyi), ""),
                    shown(count(all), "")
                )
            }))
            .from("the mesh's messages"),
            Reading::new(
                "{} questions with no answer after 30 min, or a day for cadence's hourly ones",
                read.then_some(count(unanswered)),
                "",
                "85PKB2",
            )
            .bar(Bar::AtMost(0.0))
            .detail(Some(
                "asked over the last day, or the day before for cadence's, an answer from any \
                 peer counting"
                    .into(),
            ))
            .from("the mesh's messages"),
            counted::died(&s.counted),
        ],
    )
}

fn organization(s: &Sources) -> Axis {
    let day_ago = (s.now - DAY) * 1000;
    let mut old = 0;
    let mut minutes = 0.0;
    for file in &s.waiting {
        let Ok(waiting) = serde_json::from_str::<Value>(file) else {
            continue;
        };
        for item in waiting["items"].as_array().into_iter().flatten() {
            minutes += item["minutes"].as_f64().unwrap_or(0.0);
            let raised = item["raisedAt"]
                .as_str()
                .and_then(|at| at.parse::<Timestamp>().ok());
            if raised.is_some_and(|at| at.as_millisecond() < day_ago) {
                old += 1;
            }
        }
    }
    axis(
        "organization",
        vec![
            Reading::new("{} quests at driving", driving(&s.quests), "", "WCJQSG")
                .bar(Bar::AtMost(5.0))
                .from("the jobs sorter's quests.json"),
            Reading::new(
                "{} asks waiting on Joel over a day",
                Some(f64::from(old)),
                "",
                "WCJQSG",
            )
            .bar(Bar::AtMost(0.0))
            .detail(Some(format!(
                "{} min of his time asked in all",
                shown(minutes, "")
            )))
            .from("mission's waiting files")
            .his(),
            plans::reading(&s.plans),
        ],
    )
}

fn scale(s: &Sources) -> Axis {
    axis(
        "scale",
        vec![
            Reading::new(
                "{} pi windows",
                s.windows.as_deref().and_then(pi_windows),
                "",
                "OSPHT4",
            )
            .bar(Bar::AtMost(12.0))
            .from("niri's windows")
            .his(),
            Reading::new(
                "{} sessions listed live whose pi is gone",
                s.ghosts.map(count),
                "",
                "85PKB2",
            )
            .bar(Bar::AtMost(0.0))
            .from("the mesh's presences"),
        ],
    )
}

fn stress(s: &Sources) -> Axis {
    let (cleared, by_hand) = notices(&s.notices, s.midnight * 1000);
    let left = cleared + by_hand;
    axis(
        "stress",
        vec![
            Reading::new(
                "{} of notices cleared themselves today",
                (left > 0).then(|| percent(cleared, left)),
                "%",
                "2RCBOJ",
            )
            .bar(Bar::AtLeast(70.0))
            .detail(Some(format!("{by_hand} he cleared by hand")))
            .from("the notices' record"),
            counted::pained(&s.counted),
        ],
    )
}

fn axis(name: &'static str, readings: Vec<Reading>) -> Axis {
    Axis {
        name,
        readings,
        findings: Vec::new(),
    }
}

fn percent(part: usize, all: usize) -> f64 {
    100.0 * count(part) / count(all)
}

/// A count as a figure. No count here comes near `u32`'s top, which
/// `f64` holds exactly.
pub(super) fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The median the card's line starting `what` says, none when it says
/// none.
fn card_median(card: &str, what: &str) -> Option<f64> {
    let line = card.lines().find(|l| l.starts_with(what))?;
    let rest = line.split("): ").nth(1)?.strip_prefix("median ")?;
    rest.split([',', ' ']).next()?.parse().ok()
}

/// How long each merge not on yet has waited, in minutes, from the card.
fn card_waiting(card: &str) -> Vec<f64> {
    card.lines()
        .find_map(|l| l.trim_start().strip_prefix("not on yet: "))
        .map(|list| {
            list.split(", ")
                .filter_map(|m| m.split_whitespace().nth(1)?.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// How long ago the merge the net tests was made, in minutes: zero when
/// it's caught up with main.
fn card_net(card: &str) -> Option<f64> {
    let line = card.lines().find(|l| l.starts_with("The net "))?;
    if line.starts_with("The net is caught up") {
        return Some(0.0);
    }
    let rest = line.rsplit("merged ").next()?;
    rest.split_whitespace().next()?.parse().ok()
}

/// How many quests are at driving, which the jobs sorter weighs at 400.
fn driving(quests: &str) -> Option<f64> {
    let weights: BTreeMap<String, f64> = serde_json::from_str(quests).ok()?;
    Some(count(weights.values().filter(|w| **w >= 400.0).count()))
}

/// How many of niri's windows are pi's: a session's, a spawned one's or
/// a host's.
fn pi_windows(windows: &str) -> Option<f64> {
    let windows: Vec<Value> = serde_json::from_str(windows).ok()?;
    Some(count(
        windows
            .iter()
            .filter(|w| w["app_id"].as_str().is_some_and(|a| a.starts_with("pi-")))
            .count(),
    ))
}

/// Of the notices that left since `since` (in milliseconds), how many
/// cleared themselves and how many were dismissed by hand.
fn notices(record: &str, since: i64) -> (usize, usize) {
    let record: Value = serde_json::from_str(record).unwrap_or_default();
    let left = |how: &str| {
        record["notices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|n| n["at"].as_i64().is_some_and(|at| at >= since))
            .filter(|n| n["left"].as_str() == Some(how))
            .count()
    };
    (left("expired"), left("dismissed"))
}

/// How many presences of this machine's say busy or listening for a pi
/// that isn't running this boot.
fn ghosts(mesh: &Mesh) -> usize {
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .map(|b| b.trim().to_owned())
        .unwrap_or_default();
    let here = terminal_kit::environment::machine();
    ghostly(&mesh.all(), &here, &boot, |pid| {
        Path::new(&format!("/proc/{pid}")).exists()
    })
}

/// How many of `presences` say busy or listening for a pi that isn't
/// running in `boot` on the machine `here`, as `exists` says of a pid.
/// One mirrored from another machine, as a seat in a room is, names that
/// machine's boot and pid, or none, so nothing here says it's a ghost
/// and it isn't counted: counted, every seat at work in a room was one.
fn ghostly(
    presences: &[mesh::Presence],
    here: &str,
    boot: &str,
    exists: impl Fn(u32) -> bool,
) -> usize {
    presences
        .iter()
        .filter(|p| p.state == "busy" || p.state == "listening")
        .filter(|p| !crate::hour::put::mirrored(p, here))
        .filter(|p| {
            let this_boot = p
                .owner
                .as_ref()
                .and_then(|o| o.boot_id.as_deref())
                .is_some_and(|b| b == boot);
            !(this_boot && mesh::alive(Some(p), &exists))
        })
        .count()
}

/// cadence's kept days, in no order.
fn kept_days(folder: &Path) -> Vec<Day> {
    fs::read_dir(folder.join("day"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_slice::<Day>(&fs::read(e.path()).ok()?).ok())
        .collect()
}

/// How often health counted each launcher latency on the newest kept day,
/// so a fix's saving is counted over the same day as its figures.
fn often_on(state_home: &Path, days: &[Day]) -> kept::Often {
    days.iter()
        .max_by_key(|d| d.to)
        .map_or_else(kept::Often::new, |d| {
            let health = state_home.join(format!("health/{}.json", d.date));
            kept::often(&fs::read_to_string(health).unwrap_or_default())
        })
}

/// What a source's thread read, its panic carried on as this thread's, so
/// reading side by side fails as reading in a row would.
fn joined<T>(thread: std::thread::ScopedJoinHandle<'_, T>) -> T {
    thread
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// Where cadence keeps what it can make again: `$XDG_CACHE_HOME`, else
/// `~/.cache`.
/// The account's runtime folder, where daemons keep what they serve.
pub(super) fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map_or_else(
        || {
            use std::os::unix::fs::MetadataExt;
            let uid = fs::metadata("/proc/self").map_or(0, |m| m.uid());
            PathBuf::from(format!("/run/user/{uid}"))
        },
        PathBuf::from,
    )
}

pub(super) fn cache_home() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".cache"),
        PathBuf::from,
    )
}

/// Reads every source from the machine, each cheaply: files, and a few
/// commands that answer at once. The slow ones, git's logs and the
/// journal behind the landings, the quest store and the mesh's day, are
/// read side by side, since on a busy machine each waits on the disk
/// and in a row they took seconds.
#[must_use]
pub fn gather(folder: &Path, state_home: &Path, now: i64) -> Sources {
    let text = |path: PathBuf| fs::read_to_string(path).unwrap_or_default();
    let mut measures: Vec<PathBuf> = fs::read_dir(state_home.join("pi/agentic-harness.pi/measure"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    measures.sort();
    let measures = measures
        .into_iter()
        .rev()
        .take(14)
        .rev()
        .map(text)
        .collect();
    let midnight = Timestamp::from_second(now)
        .ok()
        .and_then(|t| t.to_zoned(TimeZone::system()).start_of_day().ok())
        .map_or(now - DAY, |z| z.timestamp().as_second());
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let runtime = runtime_dir();
    let (messages, landings, harness, machine, plans, counted) = std::thread::scope(|s| {
        let messages = s.spawn(|| {
            messages::read(
                &mesh.root,
                now - MESSAGES_FOR,
                Some(&cache_home().join("cadence/mesh-notes.json")),
            )
        });
        let landings = s.spawn(|| landings::gather(folder, &runtime, now));
        let harness = s.spawn(|| landings::gather_harness(now));
        let machine =
            s.spawn(|| repository::gather(now, &cache_home().join("cadence/repository.json")));
        let plans = s.spawn(plans::gather);
        let counted = s.spawn(|| counted::gather(folder, state_home, now));
        (
            joined(messages),
            joined(landings),
            joined(harness),
            joined(machine),
            joined(plans),
            joined(counted),
        )
    });
    let days = kept_days(folder);
    let gathered = asks::gather(state_home);
    Sources {
        often: often_on(state_home, &days),
        measures,
        card: crate::hour::fresh_card(folder, now),
        dated: days
            .iter()
            .map(|d| (d.date.clone(), d.figures.clone()))
            .collect(),
        day: days.into_iter().max_by_key(|d| d.to),
        failed: failed_now(),
        messages,
        ghosts: Some(ghosts(&mesh)),
        quests: text(runtime.join("jobs/quests.json")),
        waiting: fs::read_dir(state_home.join("mission/waiting"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| text(e.path()))
            .collect(),
        asks: gathered.0,
        asks_unread: gathered.1,
        windows: command("niri", &["msg", "-j", "windows"]).ok(),
        notices: text(state_home.join("notices/notices.json")),
        pressure: text(PathBuf::from("/proc/pressure/cpu")),
        meminfo: text(PathBuf::from("/proc/meminfo")),
        landings,
        harness,
        machine,
        plans,
        counted,
        ledger: text(folder.join("findings.jsonl")),
        faults: faults::gather(state_home, now),
        network: network::gather(
            state_home,
            &Timestamp::from_second(now)
                .map(|t| {
                    t.to_zoned(TimeZone::system())
                        .strftime("%Y-%m-%d")
                        .to_string()
                })
                .unwrap_or_default(),
        ),
        now,
        midnight,
    }
}

/// The units failed now, the system's and then the account's, one a line
/// as `systemctl --failed` says them, but for the scopes the unit watch
/// leaves out as emptied.
fn failed_now() -> String {
    ["--system", "--user"]
        .iter()
        .filter_map(|scope| {
            let listed =
                command("systemctl", &[scope, "--failed", "--plain", "--no-legend"]).ok()?;
            Some(crate::units::still_down(&listed, |unit| {
                command("systemctl", &[scope, "show", "-p", "Result", unit]).unwrap_or_default()
            }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: &str = "Card at 19:20 (the hour since 18:20)
Core: 18 merged (0 tests or docs only).
Last commit to merge, outside boot (target median 20): median 0.9, p90 1.3, max 1.8 min (n 16).
Merge to on (target median 18): none.
  not on yet: #3438 0 min, #3433 3 min, #3363 177 min
  switches: 0, last at none
VM runs: 71, 61 passed.
VM wait for a builder (target median 2): median 0.0, p90 0.0, max 0.4 min (n 71).
The net tests 6f8501688 (9 merges behind main), merged 28 min ago.
";

    #[test]
    fn the_card_says_its_medians_and_what_waits() {
        assert_eq!(card_median(CARD, "Last commit to merge"), Some(0.9));
        assert_eq!(card_median(CARD, "VM wait"), Some(0.0));
        assert_eq!(card_median(CARD, "Merge to on"), None);
        assert_eq!(card_waiting(CARD), vec![0.0, 3.0, 177.0]);
        assert_eq!(card_net(CARD), Some(28.0));
        assert_eq!(card_net("The net is caught up with main.\n"), Some(0.0));
    }

    #[test]
    fn with_none_on_in_the_hour_the_oldest_waiting_is_merge_to_on() {
        let s = Sources {
            card: CARD.into(),
            ..Sources::default()
        };
        // His asks' two come first, and the card's merge to on after them.
        let on = &time(&s).readings[2];
        assert_eq!(on.now, Some(177.0));
        assert_eq!(on.detail.as_deref(), Some("3 merges not on yet"));
        assert!(on.out(), "a merge waiting 177 min was in spec");
    }

    #[test]
    fn with_no_bill_or_changes_spend_is_unread_rather_than_fine() {
        let spend = &resources(&Sources::default()).readings[0];
        assert_eq!(
            spend.words(),
            "the bill per core or harness change that reached you and stayed: no reading yet"
        );
        assert!(!spend.out(), "an unread bill was out");
    }

    /// A ghost is a presence of this machine's, one naming it among
    /// them, that says it's at work for a pi gone or of another boot; a
    /// seat mirrored from a room, one parked and one whose pi runs in
    /// this boot aren't. Three here against two in a room, so counting
    /// the room's instead is told apart.
    #[test]
    fn only_this_machines_seats_at_work_with_no_pi_this_boot_are_ghosts() {
        let seat = |state: &str, boot: &str, pid: u32, on: Option<&str>| -> mesh::Presence {
            serde_json::from_value(serde_json::json!({
                "session": "s", "addresses": ["SEAT01"], "state": state,
                "owner": {"pid": pid, "bootId": boot}, "machine": on,
            }))
            .expect("a presence is read from its record")
        };
        let room: mesh::Presence = serde_json::from_value(serde_json::json!({
            "session": "s", "addresses": ["ROOM01"], "state": "busy", "machine": "a-room",
        }))
        .expect("a presence is read from its record");
        let presences = [
            seat("busy", "this", 1, None),
            seat("busy", "this", 2, None),
            seat("listening", "last", 1, None),
            seat("parked", "last", 2, None),
            seat("busy", "last", 1, Some("here")),
            seat("listening", "last", 2, Some("a-room")),
            room,
        ];
        assert_eq!(
            ghostly(&presences, "here", "this", |pid| pid == 1),
            3,
            "a seat in a room, one parked or one running was a ghost, or one gone or of \
             another boot wasn't"
        );
    }

    #[test]
    fn notices_that_left_today_are_split_by_how() {
        let record = r#"{"next":4,"notices":[
            {"at":5000,"left":"expired"},{"at":6000,"left":"dismissed"},
            {"at":7000,"left":"dismissed"},{"at":100,"left":"expired"},
            {"at":8000,"left":null}]}"#;
        assert_eq!(notices(record, 1000), (1, 2));
    }

    #[test]
    fn driving_quests_and_pi_windows_are_counted() {
        assert_eq!(driving(r#"{"A":400,"B":200,"C":400}"#), Some(2.0));
        let windows = r#"[{"app_id":"pi-session.1"},{"app_id":"slack"},{"app_id":"pi-hosted.x"}]"#;
        assert_eq!(pi_windows(windows), Some(2.0));
    }

    #[test]
    fn a_question_answered_by_anyone_is_not_counted() {
        const NOW: i64 = 200_000;
        let old = (NOW - 3600) * 1000;
        let note = |id: String, intent: &str, re: Option<&str>| Note {
            id,
            intent: intent.into(),
            re: re.map(str::to_owned),
            ..Note::default()
        };
        let asked = format!("{old}-A-1-aa");
        let hourly = format!("{old}-CADENCE-1-ee");
        let s = Sources {
            now: NOW,
            ledger: ledger_asking(&[&hourly]),
            messages: vec![
                note(asked.clone(), "question", None),
                note(format!("{old}-B-1-bb"), "question", None),
                note(format!("{}-C-1-cc", (NOW - 1) * 1000), "question", None),
                note(format!("{old}-D-1-dd"), "fyi", Some(&asked)),
                // Since 26 November the hour asks each red line's owner as
                // a question giving them a day, not half an hour.
                Note {
                    from: crate::FROM.into(),
                    ..note(hourly.clone(), "question", None)
                },
                // An fyi from the day before is read, for cadence's
                // questions, but isn't of the last day's share.
                note(format!("{}-E-1-ff", (NOW - DAY - 60) * 1000), "fyi", None),
            ],
            ..Sources::default()
        };
        // The agents he corrected come first, from health; the mesh's two
        // follow.
        let readings = collaboration(&s).readings;
        assert_eq!(readings[1].now, Some(20.0), "one fyi of five");
        // B alone: A was answered, C was asked under 30 min ago, and the
        // hour's own an hour ago has its day.
        assert_eq!(readings[2].now, Some(1.0), "B alone is unanswered");
    }

    #[test]
    fn a_question_of_cadences_read_from_the_mesh_counts_once_a_day_old() {
        const NOW: i64 = 1_794_441_600;
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join("mesh-workflow/messages");
        std::fs::create_dir_all(&folder).expect("the messages folder");
        let write = |id: &str, from: &str| {
            let body = format!(r#"{{"id":"{id}","intent":"question","from":"{from}"}}"#);
            std::fs::write(folder.join(format!("{id}.json")), body).expect("a message");
        };
        let stamp =
            |ago: i64, from: &str, tag: &str| format!("{}-{from}-1-{tag}", (NOW - ago) * 1000);
        // Cadence's hourly 25 h old counts; its hourly an hour old doesn't
        // yet; another's 25 h old is past the day the others are counted
        // over; an alarm of cadence's own the ledger never asked gets no
        // day; and one whose body claims cadence sent it under another's
        // file, or claims an hourly id under another file's name, isn't
        // read, so it can't stand in for a question of cadence's.
        let (old, new) = (
            stamp(DAY + 3600, crate::FROM, "aa"),
            stamp(3600, crate::FROM, "bb"),
        );
        write(&old, crate::FROM);
        write(&new, crate::FROM);
        write(&stamp(DAY + 3600, "BBBBBB", "cc"), "BBBBBB");
        write(&stamp(3600, "BBBBBB", "dd"), crate::FROM);
        write(&stamp(3600, crate::FROM, "ee"), crate::FROM);
        // Its body names its file's own sender, so only the id kept in its
        // file's name can turn it away.
        let claimed = format!(r#"{{"id":"{old}","intent":"fyi","from":"CCCCCC"}}"#);
        std::fs::write(
            folder.join(format!("{}.json", stamp(60, "CCCCCC", "ff"))),
            claimed,
        )
        .expect("a message claiming another's id");
        let read = messages::read(root.path(), NOW - MESSAGES_FOR, None);
        assert_eq!(
            read.len(),
            4,
            "the reader didn't keep two days, its own: {read:?}"
        );
        let asked: BTreeSet<String> = crate::findings::asked_in(&ledger_asking(&[&old, &new]));
        assert_eq!(
            unanswered(&read, NOW, &asked),
            2,
            "cadence's day-old question and its alarm weren't the two unanswered"
        );
    }

    /// A ledger whose entries were asked in the questions `ids`.
    fn ledger_asking(ids: &[&str]) -> String {
        ids.iter()
            .map(|id| {
                serde_json::json!({"key": "hour:x", "owner": "A", "first": "", "last": "",
                    "last_to": 0, "due": 0, "words": "", "axis": "", "evidence": "",
                    "fell_when": "", "open": true, "told": null, "late": false, "asked": [id]})
                .to_string()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn an_old_ask_waiting_on_joel_is_counted() {
        let file = r#"{"v":2,"items":[
            {"id":"a","raisedAt":"2026-11-08T03:41:59.182Z","minutes":5},
            {"id":"b","raisedAt":"2026-11-12T00:00:00Z","minutes":20}]}"#;
        let s = Sources {
            now: 1_794_444_000,
            waiting: vec![file.into()],
            ..Sources::default()
        };
        let asks = &organization(&s).readings[1];
        assert_eq!(asks.now, Some(1.0));
        assert_eq!(
            asks.detail.as_deref(),
            Some("25 min of his time asked in all")
        );
    }
}
