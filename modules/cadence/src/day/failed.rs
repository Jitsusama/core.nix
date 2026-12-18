//! The units that failed in a day, read from what the journal says of
//! each, and which of them the day leaves out: a run read at its own
//! end by whoever started it, and the account's manager timing out at
//! its stop limit as a boot ends. Apart from day.rs, which holds the
//! day's figures and what each measure reads, since who a failure is
//! told to changes for its own reasons.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::without_pids;
use crate::holders::{self, HeldBy};

/// What a day's failures read as.
#[derive(Debug, Default, PartialEq)]
pub struct Failures {
    /// Each unit that failed, with how often: what the day files.
    pub named: BTreeMap<String, u32>,
    /// Each start of systemd-run's that failed and is left out, by the
    /// name it would have been filed under, so a line the ledger opened
    /// for one before is closed (`findings/one_off.rs`).
    pub left: BTreeSet<String>,
}

/// One failure the journal says: its unit, the start it was of, and the
/// boot and the time it failed in, in microseconds since 1970.
struct Failure {
    unit: String,
    invocation: Option<String>,
    boot: Option<String>,
    at: Option<i64>,
}

/// Each failure `journalctl -o json` says, a system's and the account's
/// alike. The account's manager is none when its stop ran out of time
/// as its boot ended: it is given five seconds so a restart is quick,
/// and systemd says a manager still stopping its units then as failed
/// by `timeout`. The message doesn't say a stop from a start, so only a
/// timeout within [`AT_ITS_END`] of the last entry of a boot in `ended`
/// is taken for that limit; one at any other time, or in the boot still
/// running, is counted.
fn failures<'a>(json_lines: &'a str, ended: &'a Boots) -> impl Iterator<Item = Failure> + 'a {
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
    json_lines.lines().filter_map(|line| {
        let entry = serde_json::from_str::<Entry>(line).ok()?;
        let last = entry.boot.as_ref().and_then(|boot| ended.get(boot));
        let at = entry.at.as_ref().and_then(|at| at.parse::<i64>().ok());
        let limit = entry.result.as_deref() == Some("timeout")
            && last
                .zip(at)
                .is_some_and(|(last, at)| at <= *last && last - at <= AT_ITS_END);
        let manager = |unit: &String| unit.starts_with("user@") && unit.ends_with(".service");
        let unit = entry.unit.filter(|unit| !(limit && manager(unit)));
        Some(Failure {
            unit: entry.user_unit.or(unit)?,
            invocation: entry.user_invocation.or(entry.invocation),
            boot: entry.boot,
            at,
        })
    })
}

/// The most runs, or starts, the journal is asked of in one read: each
/// is a few words of one command.
const MOST_ASKED: usize = 256;

/// The most starts of one name the journal is asked of, so a unit that
/// fails all day takes no other's place among [`MOST_ASKED`].
const MOST_OF_A_NAME: usize = 16;

/// The runs among the failures of `json_lines` to ask the journal of,
/// whether each is meant to stay up (`holders::Standing`): each start
/// of systemd-run's in `runs` held only by the session its name
/// carries, [`MOST_ASKED`] at the most, since one not asked of is told.
#[must_use]
pub fn runs_to_ask(
    json_lines: &str,
    runs: &holders::Runs,
    held: &dyn Fn(&str) -> HeldBy,
) -> BTreeSet<String> {
    let started = |id: &String| runs.contains_key(id);
    failures(json_lines, &Boots::new())
        .filter(|failure| failure.invocation.as_ref().is_some_and(started))
        .map(|failure| failure.unit)
        .filter(|unit| held(unit) == HeldBy::ItsName)
        .take(MOST_ASKED)
        .collect()
}

/// The starts the failures of `json_lines` were of that aren't among
/// `runs`, to ask the journal of each by itself, whether systemd-run
/// made it: `runs` is read over two days, and a run begun before them
/// is a run all the same. [`MOST_OF_A_NAME`] of each name the day would
/// file, and [`MOST_ASKED`] in all, at the most.
#[must_use]
pub fn starts_unread(json_lines: &str, runs: &holders::Runs) -> BTreeSet<String> {
    let mut of_a_name: BTreeMap<String, usize> = BTreeMap::new();
    failures(json_lines, &Boots::new())
        .filter(|failure| !holders::a_run(&failure.unit))
        .filter_map(|failure| Some((without_pids(&failure.unit), failure.invocation?)))
        .filter(|(_, id)| !runs.contains_key(id))
        .filter(|(name, _)| {
            let asked = of_a_name.entry(name.clone()).or_default();
            *asked += 1;
            *asked <= MOST_OF_A_NAME
        })
        .map(|(_, id)| id)
        .take(MOST_ASKED)
        .collect()
}

/// Each unit that failed, from `journalctl -o json` of systemd's message
/// for a unit that failed ([`failures`]), but for runs, each read at its
/// own end by whoever started it: those `holders::a_run` names, and a
/// start of systemd-run's in `runs` that nobody `held`, that only the
/// session its name carries holds and `standing` says is a one-off, or
/// that is a red one, which has to fail (`holders::red`). So a session
/// is told of a program it meant to stay up, one a restart was scheduled
/// for or a timer's turn, and of any run an owner line holds, whatever
/// it is. A part of a name that's only digits, a scope's pid, is put as
/// `*`, so the agents' many work scopes are one name.
#[must_use]
pub fn failed_units(
    json_lines: &str,
    runs: &holders::Runs,
    standing: &holders::Standing,
    held: &dyn Fn(&str) -> HeldBy,
    ended: &Boots,
) -> Failures {
    let mut failed = Failures::default();
    for failure in failures(json_lines, ended) {
        let unit = &failure.unit;
        if holders::a_run(unit) {
            continue;
        }
        let started = |id: &String| runs.contains_key(id);
        let left = failure.invocation.as_ref().is_some_and(started)
            && match held(unit) {
                HeldBy::Nobody => true,
                HeldBy::ItsName => {
                    holders::red(unit)
                        || standing.one_off(unit, failure.boot.as_deref(), failure.at)
                }
                HeldBy::ALine => holders::red(unit),
            };
        if left {
            failed.left.insert(without_pids(unit));
        } else {
            *failed.named.entry(without_pids(unit)).or_insert(0) += 1;
        }
    }
    failed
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
