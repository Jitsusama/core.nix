//! The day's read for `cadence day`: every figure the loop judges, each
//! parsed from the text its source writes, so the parsing is tested
//! without the machine. judge.rs holds a day against the ones before it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{builders, gate, health, holders, machine};

pub mod passed;
pub mod phases;
mod switches;

pub use switches::switches;

/// One day's figures, kept as `day/<date>.json` in cadence's folder so the
/// next days are held against it.
#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Day {
    /// The local date the day ends on, as `2026-11-12`.
    pub date: String,
    /// The day's span, in seconds since the epoch.
    pub from: i64,
    pub to: i64,
    /// Each measure's figure, by its key in `measures()`.
    pub figures: BTreeMap<String, f64>,
    /// Each kind of thing that went wrong, by its key in `KINDS`, and how
    /// many times each one did: a program's crashes, a unit's failures, a
    /// check's flakes.
    pub named: BTreeMap<String, BTreeMap<String, u32>>,
    /// How many openings, keys, changes or drawers each of the launcher's
    /// figures stands on, by the figure's key (`speed::Read`). A count is
    /// no measure, so nothing judges one; it says whether its figure is
    /// judged (`thin`). A day kept before counts were holds none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counted: BTreeMap<String, u32>,
}

/// The fewest keys or drawers a day's figure of them, or a screen's, may
/// stand on and be held against other days, by the figure's key. Under
/// it the figure is the luck of a sitting: of the nine days to 17
/// December, the eight whose drawers read 20 to 32 ms stood on 172 to
/// 638 and the one that read 37 on 78; and over the eleven days to it
/// each screen's keys read in one band on 224 or more (15 to 22 ms on
/// the panel, 35 to 46 on the monitor) and out of it on 26 and 116,
/// with the panel's share past the bar at 8% on 138 against 0.4 to
/// 6.3%. A daemon's changes have none, being held to no days (`UNHELD`).
const LEAST: &[(&str, u32)] = &[
    ("launcher.drawers.presented", 150),
    ("launcher.keys.late", 150),
    ("launcher.keys.presented", 150),
];

/// The figures held to no days, whatever they stand on, each with why
/// as a day's record says it. Over the eleven days to 17 December a
/// daemon's changes read 15 ms on 244 and 35 on 379 where 84 read 41,
/// moving with which places changed: an agents change took 19.5 to 43
/// ms and a wifi change 22 to 111, and a place changed 150 times on
/// five of some 150 days of a place, so neither a least nor a place's
/// own days part a slow day from a day of other places.
const UNHELD: &[(&str, &str)] = &[(
    "launcher.changes.presented",
    "it moves with which places changed",
)];

/// Whether `key` is `figure`'s, or a screen's of it.
fn is_or_is_a_screens(key: &str, figure: &str) -> bool {
    key.strip_prefix(figure)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(".on."))
}

/// Why the figure at `key` is held to no days, where it is: such a
/// figure is said and held to its bar, where it has one, and is neither
/// worse nor better than other days.
#[must_use]
pub fn unheld(key: &str) -> Option<&'static str> {
    let (_, why) = UNHELD
        .iter()
        .find(|(figure, _)| is_or_is_a_screens(key, figure))?;
    Some(why)
}

impl Day {
    /// How many the figure at `key` stands on and the least it may, where
    /// it stands on fewer: such a figure is said and held to its bar, and
    /// neither judged against other days nor counted among them. None
    /// for a figure with no least, or with no count kept, as in a day
    /// kept before counts were, which is judged as it always was.
    #[must_use]
    pub fn thin(&self, key: &str) -> Option<(u32, u32)> {
        let (_, least) = LEAST
            .iter()
            .find(|(figure, _)| is_or_is_a_screens(key, figure))?;
        let count = *self.counted.get(key)?;
        (count < *least).then_some((count, *least))
    }
}

/// A figure the loop reads each day, where more is always worse.
pub struct Measure {
    /// Its figure's key, or, with `*` in place of whose it is, each one's:
    /// `code.*.long-files` holds `code.core.long-files`, a repository's,
    /// and `launcher.keys.late.on.*` holds a screen's, as `DP-4@60Hz`. A
    /// key ending `.on.*` is each screen's of the figure before it.
    pub key: &'static str,
    /// Which of the loop's axes it reads: resources, time to done,
    /// quality, polish and the others the loop's research names.
    pub axis: &'static str,
    /// Where it's read from, so anyone can read it again.
    pub evidence: &'static str,
    /// What it is, as the note says it: "{says} went from 3 to 5".
    pub says: &'static str,
    /// What it's counted in, after the number: "%", " min", "".
    pub unit: &'static str,
    /// Past this it's a finding whatever the days before were.
    pub bar: Option<f64>,
    /// A move smaller than this is no move, however large a fifth of it.
    pub floor: f64,
}

const LAUNCHER: &str = "journalctl --user -u quickshell over the day, its launcher: lines";
const KILLS: &str = "journalctl -k --grep=oom-kill: over the day";
const STALLS: &str = "lag-watch's day files, each slice's mean cpu_some and memory_full";
const UPDATES: &str = "journalctl -u update-to-main.service over the day";

/// The launcher's share of keys past the bar on each screen, or pair of
/// screens, by `speed::launcher`'s `DP-4@60Hz+eDP-1@120Hz`.
const SCREENS: &str = "launcher.keys.late.on.*";

/// How a key ends whose measure is each screen's, or pair of screens'.
const ON_A_SCREEN: &str = ".on.*";

/// Screens as a note says them: `DP-4@60Hz+eDP-1` as "DP-4 at 60 Hz and
/// eDP-1".
fn on(screens: &str) -> String {
    screens
        .split('+')
        .map(|screen| match screen.split_once('@') {
            Some((output, hertz)) => {
                format!("{output} at {} Hz", hertz.trim_end_matches("Hz"))
            }
            None => screen.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

/// How much worse than its median a figure must be to be a regression.
pub const WORSE: f64 = 1.2;

impl Measure {
    /// Each of a day's figures this measure holds, by its key.
    pub fn read<'a>(&self, figures: &'a BTreeMap<String, f64>) -> Vec<(&'a str, f64)> {
        figures
            .iter()
            .filter(|(key, _)| self.holds(key))
            .map(|(key, now)| (key.as_str(), *now))
            .collect()
    }

    /// Whether this measure holds a figure's key.
    pub fn holds(&self, key: &str) -> bool {
        if self.key.contains('*') {
            self.whose(key).is_some()
        } else {
            key == self.key
        }
    }

    /// What a figure of this measure is, as a note says it.
    #[must_use]
    pub fn said(&self, key: &str) -> String {
        match self.whose(key) {
            None => self.says.to_owned(),
            // A disk is whose by its mount, which reads as where, not whose.
            Some(mount) if mount.starts_with('/') => format!("{} at {mount}", self.says),
            Some(screens) if self.key.ends_with(ON_A_SCREEN) => {
                format!("{} on {}", self.says, on(screens))
            }
            Some(whose) => format!("{whose}'s {}", self.says),
        }
    }

    /// Whose a figure is, when this measure is each repository's.
    fn whose<'k>(&self, key: &'k str) -> Option<&'k str> {
        let (before, after) = self.key.split_once('*')?;
        let whose = key.strip_prefix(before)?.strip_suffix(after)?;
        (!whose.is_empty()).then_some(whose)
    }

    /// How many times its median a figure must be to be a regression: a
    /// fifth over it, except for a repository's counts, of what it let in,
    /// which move only when someone adds or takes one away, so any rise
    /// past their floor is one. A repository's times, which drift day to
    /// day, take the fifth like any other time.
    pub fn worse(&self) -> f64 {
        if self.key.contains('*') && self.unit.is_empty() {
            1.0
        } else {
            WORSE
        }
    }
}

/// Every figure the day reads: the delivery cycle's here, the machine's
/// own from health in machine.rs, the builders' in builders.rs, the merge
/// gate's in gate.rs, how long gates took in day/passed.rs and where that
/// time went in day/phases.rs, and each repository's from code-health in
/// health.rs.
pub fn measures() -> impl Iterator<Item = &'static Measure> {
    MEASURES
        .iter()
        .chain(machine::MEASURES)
        .chain(builders::MEASURES)
        .chain(gate::MEASURES)
        .chain(passed::MEASURES)
        .chain(phases::MEASURES)
        .chain(health::MEASURES)
}

/// The delivery cycle's figures. The bars are docs/delivery.md's targets.
const MEASURES: &[Measure] = &[
    Measure {
        key: "oom.machine",
        axis: "resources",
        evidence: KILLS,
        says: "machine-wide out-of-memory kills",
        unit: "",
        bar: Some(0.0),
        floor: 1.0,
    },
    Measure {
        key: "oom.cgroup",
        axis: "resources",
        evidence: KILLS,
        says: "kills inside a slice's own memory limit",
        unit: "",
        bar: None,
        floor: 3.0,
    },
    Measure {
        key: "pressure.cpu.jobs",
        axis: "resources",
        evidence: STALLS,
        says: "the agents' jobs' CPU pressure",
        unit: "%",
        bar: Some(15.0),
        floor: 2.0,
    },
    Measure {
        key: "pressure.cpu.app",
        axis: "responsiveness",
        evidence: STALLS,
        says: "CPU pressure on Joel's apps",
        unit: "%",
        bar: Some(1.0),
        floor: 1.0,
    },
    Measure {
        key: "pressure.cpu.session",
        axis: "responsiveness",
        evidence: STALLS,
        says: "CPU pressure on Joel's session",
        unit: "%",
        bar: Some(1.0),
        floor: 1.0,
    },
    Measure {
        key: "pressure.memory.app",
        axis: "responsiveness",
        evidence: STALLS,
        says: "memory stalls of Joel's apps",
        unit: "%",
        bar: Some(1.0),
        floor: 0.2,
    },
    Measure {
        key: "pressure.memory.session",
        axis: "responsiveness",
        evidence: STALLS,
        says: "memory stalls of Joel's session",
        unit: "%",
        bar: Some(1.0),
        floor: 0.2,
    },
    Measure {
        key: "switch.minutes.median",
        axis: "time to done",
        evidence: UPDATES,
        says: "a switch's median length",
        unit: " min",
        bar: None,
        floor: 3.0,
    },
    Measure {
        key: "switch.minutes.longest",
        axis: "time to done",
        evidence: UPDATES,
        says: "the longest switch",
        unit: " min",
        bar: Some(60.0),
        floor: 10.0,
    },
    // The launcher's, against docs/design.md's Latency Budgets: 50 ms
    // from a key or a chord to its frame, and 30 ms from a chord to the
    // surface having the keys. They're read on responsiveness, where
    // `cadence axes` reads the launcher, so a finding lists on the axis
    // its reading does.
    Measure {
        key: "launcher.opening.presented",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "the launcher's median opening, chord to frame",
        unit: " ms",
        bar: Some(50.0),
        floor: 10.0,
    },
    Measure {
        key: "launcher.opening.usable",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "the launcher's median opening, chord to answering keys",
        unit: " ms",
        bar: Some(crate::speed::USABLE_WITHIN),
        floor: 30.0,
    },
    Measure {
        key: "launcher.keys.presented",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a key's median time in the launcher, key to frame",
        unit: " ms",
        bar: Some(50.0),
        floor: 5.0,
    },
    // Each screen's median apart: the day's own moves with the screen he
    // was at, so it's held to its bar and a screen's to its own days.
    Measure {
        key: "launcher.keys.presented.on.*",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a key's median time in the launcher, key to frame",
        unit: " ms",
        bar: None,
        floor: 5.0,
    },
    Measure {
        key: "launcher.keys.late",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "the launcher's keys past 50 ms",
        unit: "%",
        bar: None,
        floor: 5.0,
    },
    // Each screen's share apart, as `DP-4@60Hz`, so a day at the monitor is
    // judged against days at the monitor, its frames twice the panel's.
    Measure {
        key: SCREENS,
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "the launcher's keys past 50 ms",
        unit: "%",
        bar: None,
        floor: 5.0,
    },
    Measure {
        key: "launcher.changes.presented",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a daemon's change's median time in the launcher, line to frame",
        unit: " ms",
        bar: Some(50.0),
        floor: 5.0,
    },
    // A daemon's changes, the day's and each screen's, are held to no
    // days (`UNHELD`): the day's to its bar, and a screen's only said.
    Measure {
        key: "launcher.changes.presented.on.*",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a daemon's change's median time in the launcher, line to frame",
        unit: " ms",
        bar: None,
        floor: 5.0,
    },
    Measure {
        key: "launcher.drawers.presented",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a row's details' median time in the launcher, key to frame",
        unit: " ms",
        bar: Some(50.0),
        floor: 5.0,
    },
    // Each screen's apart, as a key's: on 16 and 17 December the panel's
    // drawers read 24 and 37 ms and the monitor's 44 and 46.
    Measure {
        key: "launcher.drawers.presented.on.*",
        axis: "responsiveness",
        evidence: LAUNCHER,
        says: "a row's details' median time in the launcher, key to frame",
        unit: " ms",
        bar: None,
        floor: 5.0,
    },
    // Only the pieces that aren't light: update-to-main leaves the light
    // ones, a written file or a folder of links, to the laptop by design,
    // and builds the rest here only when the builders can't.
    Measure {
        key: "switch.pieces.heavy",
        axis: "resources",
        evidence: UPDATES,
        says: "pieces that aren't light a switch built on the laptop",
        unit: "",
        bar: Some(0.0),
        floor: 1.0,
    },
];

/// A kind of thing that goes wrong by name, judged by whether a name is
/// new: one not seen in the days before.
pub struct Kind {
    pub key: &'static str,
    pub axis: &'static str,
    pub evidence: &'static str,
    /// "{says} {name}, N times".
    pub says: &'static str,
    /// For a kind whose names come back every day, the least move in a
    /// name's count that's a move: past it and a fifth over its median,
    /// a name seen before is worse too. None judges only new names.
    pub floor: Option<f64>,
}

pub const KINDS: &[Kind] = &[
    Kind {
        key: "crashes",
        axis: "quality",
        evidence: "coredumpctl list over the day, by program",
        says: "a crash of",
        floor: None,
    },
    Kind {
        key: "failed",
        axis: "quality",
        evidence: "journalctl MESSAGE_ID=d9b373ed55a64feb8242e02dbe79a49c over the day, by unit",
        says: "a failure of",
        floor: None,
    },
    // A service that says no ready line has its restarts timed only to
    // its start, so its owner is told once, as it's new, to add one.
    Kind {
        key: "unstamped",
        axis: "polish",
        evidence: "health's ~/.local/state/health/<date>.json, its unstamped",
        says: "restarts with no ready line from",
        floor: None,
    },
    Kind {
        key: "flaky",
        axis: "quality",
        evidence: "nix-offload's there.jsonl, a check failed and passed at one commit",
        says: "a flake in",
        floor: None,
    },
    Kind {
        key: "code.queued-on",
        axis: "time to done",
        evidence: "merge-net's answers.jsonl, the files each hold and run again turned on",
        // Its names are a cause and a zone, as `held:modules/repos`: held
        // back behind another's gate, or sent to run again as main moved.
        says: "changes queued on",
        // The launcher's pytest file held 11 changes back by 09:50 on 12
        // November, as it had most days, so only a new name was ever said.
        floor: Some(3.0),
    },
];

/// The axis a finding's key reads and where it's read from: its
/// measure's, or for `crashes:biome` its kind's.
#[must_use]
pub fn about(key: &str) -> Option<(&'static str, &'static str)> {
    let kind = key.split_once(':').map_or(key, |(kind, _)| kind);
    measures()
        .find(|m| m.holds(key))
        .map(|m| (m.axis, m.evidence))
        .or_else(|| {
            KINDS
                .iter()
                .find(|k| k.key == kind)
                .map(|k| (k.axis, k.evidence))
        })
}

/// Each program that dumped core, by the name of its file, from
/// `coredumpctl --json=short list`.
#[must_use]
pub fn crashes(json: &str) -> BTreeMap<String, u32> {
    #[derive(Deserialize)]
    struct Dump {
        exe: Option<String>,
    }
    let dumps: Vec<Dump> = serde_json::from_str(json).unwrap_or_default();
    let mut named = BTreeMap::new();
    for dump in dumps {
        let Some(exe) = dump.exe else { continue };
        let name = exe.rsplit('/').next().unwrap_or(&exe).to_owned();
        *named.entry(name).or_insert(0) += 1;
    }
    named
}

/// Each unit that failed, from `journalctl -o json` of systemd's message
/// for a unit that failed, a system's and the account's alike, but for
/// runs: those `holders::a_run` names, and a start of systemd-run's in
/// `runs` that nobody `held`, since a session that names a run for itself
/// or holds it by an owner line is told, unless the run is a red one,
/// which has to fail (`holders::red`). A part of its name that's only
/// digits, a scope's pid, is put as `*`, so the agents' many work scopes
/// are one name. Nor is the account's manager one when its stop ran out
/// of time as its boot ended: it is given five seconds so a restart is
/// quick, and systemd says a manager still stopping its units then as
/// failed by `timeout`. The message doesn't say a stop from a start, so
/// only a timeout within [`AT_ITS_END`] of the last entry of a boot in
/// `ended` is taken for that limit; one at any other time, or in the
/// boot still running, is counted.
#[must_use]
pub fn failed_units(
    json_lines: &str,
    runs: &holders::Runs,
    held: &dyn Fn(&str) -> bool,
    ended: &Boots,
) -> BTreeMap<String, u32> {
    #[derive(Deserialize)]
    struct Entry {
        #[serde(rename = "UNIT")]
        unit: Option<String>,
        #[serde(rename = "USER_UNIT")]
        user_unit: Option<String>,
        #[serde(rename = "INVOCATION_ID")]
        invocation: Option<String>,
        #[serde(rename = "USER_INVOCATION_ID")]
        user_invocation: Option<String>,
        #[serde(rename = "UNIT_RESULT")]
        result: Option<String>,
        #[serde(rename = "_BOOT_ID")]
        boot: Option<String>,
        #[serde(rename = "__REALTIME_TIMESTAMP")]
        at: Option<String>,
    }
    let mut named = BTreeMap::new();
    for line in json_lines.lines() {
        let Ok(entry) = serde_json::from_str::<Entry>(line) else {
            continue;
        };
        let last = entry.boot.as_ref().and_then(|boot| ended.get(boot));
        let at = entry.at.as_ref().and_then(|at| at.parse::<i64>().ok());
        let limit = entry.result.as_deref() == Some("timeout")
            && last
                .zip(at)
                .is_some_and(|(last, at)| at <= *last && last - at <= AT_ITS_END);
        let manager = |unit: &String| unit.starts_with("user@") && unit.ends_with(".service");
        let unit = entry.unit.filter(|unit| !(limit && manager(unit)));
        let Some(unit) = entry.user_unit.or(unit) else {
            continue;
        };
        let invocation = entry.user_invocation.or(entry.invocation);
        let a_run = invocation.is_some_and(|id| runs.contains_key(&id))
            && (!held(&unit) || holders::red(&unit));
        if holders::a_run(&unit) || a_run {
            continue;
        }
        *named.entry(without_pids(&unit)).or_insert(0) += 1;
    }
    named
}

/// Each boot that has ended, by its id, with when its last entry was
/// written, in microseconds since 1970.
pub type Boots = BTreeMap<String, i64>;

/// How long before its boot's last entry the account's manager may time
/// out and be taken for its stop limit, in microseconds: five minutes.
/// On 10 December the boot's last entry came 0.65 s after it.
const AT_ITS_END: i64 = 300_000_000;

/// The boots that have ended, from `journalctl --list-boots -o json`:
/// each but the one `running`, which /proc names with dashes the
/// journal's ids don't hold. Why not, where the list doesn't parse or
/// the running boot isn't known: its reader then says so and takes no
/// timeout for a boot's end, so each is counted.
///
/// # Errors
///
/// When `running` names no boot, or `json` isn't the list of boots.
pub fn boots_ended(json: &str, running: &str) -> Result<Boots, String> {
    #[derive(Deserialize)]
    struct Boot {
        boot_id: String,
        last_entry: i64,
    }
    let running = running.trim().replace('-', "");
    if running.is_empty() {
        return Err("the boot now running has no id".to_owned());
    }
    let boots = serde_json::from_str::<Vec<Boot>>(json)
        .map_err(|error| format!("the list of boots doesn't read: {error}"))?;
    Ok(boots
        .into_iter()
        .filter(|boot| boot.boot_id != running)
        .map(|boot| (boot.boot_id, boot.last_entry))
        .collect())
}

/// The boots that ended as they were `read`, and none where they
/// weren't, with the line cadence's journal then says: every timeout
/// of the account's manager is counted, so a `user@*.service` finding
/// back after a reboot has its cause there, in the journal alone.
#[must_use]
pub fn boots_known(read: Result<Boots, String>) -> (Boots, Option<String>) {
    match read {
        Ok(ended) => (ended, None),
        Err(why) => (
            Boots::new(),
            Some(format!(
                "cadence: the boots that ended are unread, so each timeout of the account's \
                 manager is counted as a failed unit, its stop limit at a reboot too: {why}"
            )),
        ),
    }
}

/// A unit's name with each part that is a number said as `*`, so the
/// instances of one template are one name. A part of digits joined by
/// underscores is a number too: a socket's service for one connection
/// is named by pids and by a pair so joined.
pub(crate) fn without_pids(unit: &str) -> String {
    let mut name = String::new();
    let mut part = String::new();
    for c in unit.chars().chain(std::iter::once('\0')) {
        if c == '-' || c == '.' || c == '@' || c == '\0' {
            let digits = part.chars().any(|d| d.is_ascii_digit())
                && part.chars().all(|d| d.is_ascii_digit() || d == '_');
            name.push_str(if digits { "*" } else { &part });
            if c != '\0' {
                name.push(c);
            }
            part.clear();
        } else {
            part.push(c);
        }
    }
    name
}

/// The kernel's out-of-memory kills, from `journalctl -k -o short-unix
/// --grep=oom-kill:`: machine-wide ones, and ones inside a cgroup's own
/// limit.
#[must_use]
pub fn oom_kills(kernel: &str) -> (u32, u32) {
    let kills = kernel.lines().filter(|line| line.contains("oom-kill:"));
    kills.fold((0, 0), |(machine, cgroup), line| {
        if line.contains("CONSTRAINT_MEMCG") {
            (machine, cgroup + 1)
        } else {
            (machine + 1, cgroup)
        }
    })
}

/// The mean of each slice's stalls over lag-watch's records that ended
/// between `from` and `to`, from its day files' lines, keyed as
/// `pressure.cpu.app`: its `cpu_some` and `memory_full`, in percent.
#[must_use]
pub fn pressure(lines: &str, from: i64, to: i64) -> BTreeMap<String, f64> {
    #[derive(Deserialize)]
    struct Stall {
        cpu_some: f64,
        memory_full: f64,
    }
    #[derive(Deserialize)]
    struct Record {
        ended: i64,
        stalls: BTreeMap<String, Stall>,
    }
    let mut sums: BTreeMap<String, (f64, u32)> = BTreeMap::new();
    for line in lines.lines() {
        let Ok(record) = serde_json::from_str::<Record>(line) else {
            continue;
        };
        if record.ended <= from || record.ended > to {
            continue;
        }
        for (slice, stall) in record.stalls {
            for (kind, value) in [("cpu", stall.cpu_some), ("memory", stall.memory_full)] {
                let sum = sums.entry(format!("pressure.{kind}.{slice}")).or_default();
                sum.0 += value;
                sum.1 += 1;
            }
        }
    }
    sums.into_iter()
        .map(|(key, (sum, n))| (key, sum / f64::from(n)))
        .collect()
}

/// The middle of `values`, or nothing when there are none.
#[must_use]
pub fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(sorted[n / 2]),
        _ => Some(f64::midpoint(sorted[n / 2 - 1], sorted[n / 2])),
    }
}

#[cfg(test)]
mod tests;
