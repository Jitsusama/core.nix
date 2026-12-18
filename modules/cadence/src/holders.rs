//! Who holds a unit, from its owner lines and its own name: the unit
//! watch, the day's failed units and health's units with no ready line
//! all ask `owner`, so a unit is held the same way wherever it's found,
//! except that a failure is held by a line for the day's key for it
//! first, by the tick as by the day (`told`). On
//! 17 November 66 open findings had no holder, among them units a
//! session had named for itself and runs whose starter reads their end.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use crate::findings::{has_a_line, owner_of};

pub mod standing;

pub use standing::Standing;

/// The owner of `unit`: whoever `owners` names for `unit:<unit>`, or,
/// failing that, for `unstamped:<unit>` or `failed:<unit>`, since the
/// session that owns a unit's readiness or its failures owns the unit; or
/// else the session its name carries, one of `known`. On 1 December the
/// unit watch sent a failed unit named only by a `failed:` line to the
/// watcher (80ECO2 393fd352).
#[must_use]
pub fn owner(
    unit: &str,
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
) -> Option<String> {
    lined(unit, owners).or_else(|| address(unit, known))
}

/// What holds a unit, as the day asks before it files a run's failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldBy {
    /// Nobody: no line names an owner for it, and its name carries no
    /// session the mesh knows.
    Nobody,
    /// Only the session its name carries: its starter's own word.
    ItsName,
    /// One of Joel's owner lines.
    ALine,
}

/// What holds `unit`, by the two ways [`owner`] asks in turn.
#[must_use]
pub fn held(unit: &str, owners: &BTreeMap<String, String>, known: &BTreeSet<String>) -> HeldBy {
    if lined(unit, owners).is_some() {
        HeldBy::ALine
    } else if address(unit, known).is_some() {
        HeldBy::ItsName
    } else {
        HeldBy::Nobody
    }
}

/// The owner one of Joel's owner lines names for `unit`, as [`owner`]
/// reads them, and none where only its name carries a session: whoever
/// starts a unit picks its name, so that is the starter's word, not his.
/// The first of the three kinds any line is for speaks for the unit, an
/// address or none: a line naming none keeps the unit from the kinds
/// after it as it keeps it from a wider line of its own kind. Read one
/// kind after another until one named an address, a blank `unit:` line
/// handed its unit to a broad `unstamped:` line's owner.
#[must_use]
pub fn lined(unit: &str, owners: &BTreeMap<String, String>) -> Option<String> {
    spoken_under(unit, owners).and_then(|key| owner_of(&key, owners))
}

/// The key `unit` is spoken for under: the first of the three kinds any
/// line of `owners` is for, and none where none is.
fn spoken_under(unit: &str, owners: &BTreeMap<String, String>) -> Option<String> {
    ["unit", "unstamped", "failed"]
        .iter()
        .map(|kind| format!("{kind}:{unit}"))
        .find(|key| has_a_line(key, owners))
}

/// Whether any line of `owners` speaks for `unit`, name an address or
/// not (see [`lined`]).
pub(crate) fn spoken_for(unit: &str, owners: &BTreeMap<String, String>) -> bool {
    spoken_under(unit, owners).is_some()
}

/// Who is told of the tick's broken unit `unit`, whose spell is `key`: a
/// failure goes first to whoever a `failed:` line names for the key the
/// day files it under, its digit parts starred, as the day's finding
/// does, so a line copied from that finding reaches the tick too; then,
/// as anything else, to `owner` of its own name, so a line for the name
/// as it runs (`unit:user@1000.service`) still holds it, as it did before.
/// The day sees only the starred name and holds a run by the name as it
/// runs, so such a line holds the tick's alarm alone, and a run held by a
/// starred line alone is the tick's to tell, the day's to leave. Before,
/// a broad `unstamped:` line outranked a failure's own `failed:` line in
/// the tick alone (1OGSE7's rounds of 1 December). A line for the day's
/// key that names no address leaves the failure to the session the
/// unit's name carries, as the day leaves its finding.
#[must_use]
pub fn told(
    key: &str,
    unit: &str,
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
) -> Option<String> {
    let filed = key
        .strip_prefix("failed:")
        .map(|failed| format!("failed:{}", crate::day::without_pids(failed)));
    match filed.filter(|filed| has_a_line(filed, owners)) {
        Some(filed) => owner_of(&filed, owners).or_else(|| address(unit, known)),
        None => owner(unit, owners, known),
    }
}

/// Whether the tick tells of `unit` failing to anyone but the watcher,
/// as `told` routes it: the tick keeps a run by it, so a run is kept by
/// the line that routes it.
#[must_use]
pub fn holds_failed(
    unit: &str,
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
) -> bool {
    told(&format!("failed:{unit}"), unit, owners, known).is_some()
}

/// The session address a unit's name carries, as a session names the
/// units it starts for itself (`garbage-bound-mon-2af2dh.service`): a
/// dash-separated part that is one of the `known` sessions' addresses.
/// The mesh has to know it, since device names such as `virbr0` and
/// `tpmrm0` look like addresses too, and a plain word such as `camera`
/// would if an address were all letters.
pub fn address(unit: &str, known: &BTreeSet<String>) -> Option<String> {
    let stem = unit.rsplit_once('.').map_or(unit, |(stem, _)| stem);
    stem.split('-')
        .filter(|part| {
            part.len() == 6
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        .map(str::to_ascii_uppercase)
        .find(|part| known.contains(part))
}

/// Whether `unit` is one run started for whoever ran it, which reads its
/// end itself: merge-net's reruns of a check, and an unnamed transient
/// unit, which systemd-run calls `run-p<pid>-i<id>.service` and pi's
/// commands are. An unnamed one says nobody's name, so no owner could be
/// told; whoever ran it has its exit. On 17 November these were among
/// the failed units nobody held, so they're never told.
pub fn a_run(unit: &str) -> bool {
    if unit.starts_with("merge-net-rerun-") {
        return true;
    }
    let stem = unit.strip_suffix(".service").unwrap_or(unit);
    stem.strip_prefix("run-p")
        .and_then(|rest| rest.split_once("-i"))
        .is_some_and(|(pid, id)| {
            !pid.is_empty()
                && !id.is_empty()
                && pid.bytes().all(|b| b.is_ascii_digit())
                && id.bytes().all(|b| b.is_ascii_digit())
        })
}

/// What systemd-run starts a unit's description with when it's given
/// none of its own: `[systemd-run] ` and the command.
const SYSTEMD_RUN: &str = "[systemd-run] ";

/// Whether `unit`, described as `description`, is one run that systemd-run
/// started as a service, named or not, which whoever started it reads the
/// end of, as the sessions' `systemd-run --unit=NAME` runs are. On 18
/// November 9 of the 13 failed units nobody held were such runs, all told
/// to the watcher. A run given a description of its own says what it's
/// for, so it's told; so is a scope, as an app opened from the desktop is
/// one, and nobody reads its end.
pub fn started_by_systemd_run(unit: &str, description: &str) -> bool {
    unit.ends_with(".service") && description.starts_with(SYSTEMD_RUN)
}

/// Whether `unit` is a red run by its name: a dash-separated part of it
/// is `red`, or `red` and digits, as `y2ybts-first-red2-1234.service`. A
/// red run is a test with its case's line mutated, which has to fail to
/// show the case bites, so its failing is its starter's proof, not a
/// fault; Y2YBTS's were told to it as failures on 19 November. Only a run
/// systemd-run started is asked, so a service named so is still told.
pub fn red(unit: &str) -> bool {
    let stem = unit.rsplit_once('.').map_or(unit, |(stem, _)| stem);
    stem.split('-').any(|part| {
        part.strip_prefix("red")
            .is_some_and(|rest| rest.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// systemd's message that a unit started, `Started <description>.`,
/// which is where a run's description is kept once the run is gone.
pub const STARTED: &str = "39f53479d3a045ac8e11786248231fbf";

/// The runs systemd-run started, each by the invocation id systemd gave
/// that one start, with its unit's name.
pub type Runs = BTreeMap<String, String>;

/// The runs systemd-run started, from `journalctl -o json` of systemd's
/// message that a unit started, since a run started with `--collect` is
/// gone once it fails. Only a start a manager wrote counts: the system's,
/// pid 1, or the account `uid`'s, from its own `init.scope`, because any
/// process can write an entry's other fields and so could hide a unit's
/// failures. systemd names the unit before its description when it's set
/// to, so both shapes are read.
#[must_use]
pub fn systemd_runs(json_lines: &str, uid: u32) -> Runs {
    #[derive(Deserialize)]
    struct Entry {
        #[serde(rename = "MESSAGE")]
        message: Option<String>,
        #[serde(rename = "UNIT")]
        unit: Option<String>,
        #[serde(rename = "USER_UNIT")]
        user_unit: Option<String>,
        #[serde(rename = "INVOCATION_ID")]
        invocation: Option<String>,
        #[serde(rename = "USER_INVOCATION_ID")]
        user_invocation: Option<String>,
        #[serde(rename = "_PID")]
        pid: Option<String>,
        #[serde(rename = "_SYSTEMD_CGROUP")]
        cgroup: Option<String>,
    }
    let manager = format!("/user.slice/user-{uid}.slice/user@{uid}.service/init.scope");
    let mut runs = Runs::new();
    for entry in json_lines
        .lines()
        .filter_map(|l| serde_json::from_str::<Entry>(l).ok())
    {
        // Each manager names its own units in its own field.
        let (unit, invocation) = if entry.pid.as_deref() == Some("1") {
            (entry.unit, entry.invocation)
        } else if entry.cgroup.as_deref() == Some(manager.as_str()) {
            (entry.user_unit, entry.user_invocation)
        } else {
            continue;
        };
        let (Some(unit), Some(invocation), Some(message)) = (unit, invocation, entry.message)
        else {
            continue;
        };
        let Some(said) = message.strip_prefix("Started ") else {
            continue;
        };
        let description = said.strip_prefix(&format!("{unit} - ")).unwrap_or(said);
        if started_by_systemd_run(&unit, description) {
            runs.insert(invocation, unit);
        }
    }
    runs
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The sessions the mesh knows, as `owner` is given them.
    pub(crate) fn known() -> BTreeSet<String> {
        ["2AF2DH", "B8RBNW", "S99IA2", "KQZWVB"]
            .map(str::to_owned)
            .into()
    }

    #[test]
    fn a_unit_is_held_by_a_line_before_its_name_and_else_by_nobody() {
        let owners: BTreeMap<String, String> = [
            ("failed:p3w9k-", "S99IA2"),
            ("unit:b8rbnw-guard.service", "S99IA2"),
            ("failed:garbage-", ""),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        let known = known();
        assert_eq!(
            [
                "p3w9k-stall-rec2.service",
                "b8rbnw-guard.service",
                "relink-kqzwvb.service",
                "garbage-bound-mon-2af2dh.service",
                "p3w9-lead-j.service",
                "garbage-sweep.service",
            ]
            .map(|unit| held(unit, &owners, &known)),
            [
                HeldBy::ALine,
                HeldBy::ALine,
                HeldBy::ItsName,
                HeldBy::ItsName,
                HeldBy::Nobody,
                HeldBy::Nobody,
            ],
            "a line didn't hold its unit before the unit's name, a name the mesh knows \
             didn't hold where no line names an owner, or a unit neither holds was held"
        );
    }

    #[test]
    fn a_run_is_the_nets_rerun_or_a_command_pi_ran() {
        for run in [
            "merge-net-rerun-worktree-github-Jitsusama-core-nix-jitsusama-repos-serve.service",
            "run-p178036-i50400995.service",
        ] {
            assert!(a_run(run), "{run}: a run, never told");
        }
        for unit in [
            "merge-net.service",
            "run-parts.service",
            "run-p12-ix.service",
            "run-px-i12.service",
            "run-p-i12.service",
        ] {
            assert!(!a_run(unit), "{unit}: not a run, so it's told");
        }
    }

    #[test]
    fn a_run_named_red_is_one_that_has_to_fail() {
        for unit in [
            "y2ybts-first-red2-123655.service",
            "red-case.service",
            "t04-red.service",
        ] {
            assert!(red(unit), "{unit} wasn't read as a red run");
        }
        for unit in [
            "redshift.service",
            "y2ybts-reds-1.service",
            "shred-2.service",
            "red2x-1.service",
            "camera.service",
        ] {
            assert!(!red(unit), "{unit} was taken for a red run");
        }
    }

    #[test]
    fn a_unit_systemd_run_described_is_a_run() {
        assert!(
            started_by_systemd_run(
                "spent-check1.service",
                "[systemd-run] /run/current-system/sw/bin/bash -c \"x\""
            ),
            "systemd-run's own description wasn't a run"
        );
        for description in [
            "Measures the hour's shipping",
            "systemd-run",
            "[systemd-run]x",
            "[Systemd-run] x",
            "Runs [systemd-run] jobs",
            "",
        ] {
            assert!(
                !started_by_systemd_run("spent-check1.service", description),
                "{description:?}: a unit that says what it's for was taken for a run"
            );
        }
        assert!(
            !started_by_systemd_run("app-gio-mpv-1234.scope", "[systemd-run] mpv film.mkv"),
            "an app opened from the desktop, a scope nobody reads the end of, was a run"
        );
    }

    #[test]
    fn a_run_is_read_from_its_managers_start_alone() {
        // A start's line: who wrote it, the field its unit is named in, the
        // unit, its invocation id and what it said.
        let start = |by: &str, field: &str, unit: &str, id: &str, said: &str| {
            let invocation = if field == "UNIT" {
                "INVOCATION_ID"
            } else {
                "USER_INVOCATION_ID"
            };
            format!(
                "{{{by},\"{field}\":\"{unit}\",\"{invocation}\":\"{id}\",\
                 \"MESSAGE\":\"Started {said}.\"}}\n"
            )
        };
        let cgroup = |path: &str| format!("\"_SYSTEMD_CGROUP\":\"/user.slice/{path}\"");
        let account = cgroup("user-1000.slice/user@1000.service/init.scope");
        let system = "\"_PID\":\"1\"";
        let app = format!(
            "\"_PID\":\"4242\",{}",
            cgroup("user-1000.slice/user@1000.service/app.slice/x.scope")
        );
        let other = cgroup("user-1001.slice/user@1001.service/init.scope");
        let run = "[systemd-run] /bin/true";
        let started = [
            // The account's run, and the system's, each in its own field.
            start(&account, "USER_UNIT", "spent-check1.service", "a1", run),
            start(system, "UNIT", "relay-guard-2.service", "b2", run),
            // systemd set to name the unit before its description.
            start(
                &account,
                "USER_UNIT",
                "q16-rc47-build.service",
                "c3",
                &format!("q16-rc47-build.service - {run}"),
            ),
            // Written by a process that isn't a manager, or by another
            // account's, or naming a unit in the other manager's field.
            start(&app, "UNIT", "sshd.service", "d4", run),
            start(&other, "USER_UNIT", "nginx.service", "e5", run),
            start(system, "USER_UNIT", "nginx.service", "f6", run),
            // A service that says what it's for, and a scope.
            start(&account, "USER_UNIT", "camera.service", "g7", "Camera"),
            start(&account, "USER_UNIT", "app-gio-mpv-1.scope", "h8", run),
            "not json\n".to_owned(),
        ]
        .concat();
        assert_eq!(
            systemd_runs(&started, 1000),
            Runs::from([
                ("a1".to_owned(), "spent-check1.service".to_owned()),
                ("b2".to_owned(), "relay-guard-2.service".to_owned()),
                ("c3".to_owned(), "q16-rc47-build.service".to_owned()),
            ]),
            "a run a manager started wasn't read, or a start no manager wrote was believed"
        );
    }

    #[test]
    fn a_unit_named_for_a_session_is_that_sessions() {
        let owners: BTreeMap<String, String> = [(
            "unit:world-cadence-mt-2af2dh.service".to_owned(),
            "80ECO2".to_owned(),
        )]
        .into_iter()
        .collect();
        let known = known();
        assert_eq!(
            owner("garbage-bound-mon-2af2dh.service", &owners, &known).as_deref(),
            Some("2AF2DH"),
            "its address last"
        );
        assert_eq!(
            owner("b8rbnw-guard.service", &owners, &known).as_deref(),
            Some("B8RBNW"),
            "its address first"
        );
        assert_eq!(
            owner("world-cadence-mt-2af2dh.service", &owners, &known).as_deref(),
            Some("80ECO2"),
            "an owner line comes before the name"
        );
        assert_eq!(
            owner("relink-kqzwvb.service", &owners, &known).as_deref(),
            Some("KQZWVB"),
            "an address of letters alone"
        );
        for plain in [
            "camera.service",
            "system.service",
            "code-site.service",
            "t-crash-probe.service",
            "libvirt-virbr0.service",
            "tpm-tpmrm0.service",
            "guard-2af2dhx.service",
            "guard-2AF2DH.service",
        ] {
            assert_eq!(
                owner(plain, &owners, &known),
                None,
                "{plain}: no address the mesh knows in it"
            );
        }
    }

    #[test]
    fn a_units_owner_is_its_own_or_its_readiness_owner() {
        let owners: BTreeMap<String, String> = [
            ("unit:google.service", "RTOIMQ"),
            ("unstamped:google.service", "OTHER1"),
            ("unstamped:slack-unreads.service", "RCTRF8"),
            ("failed:wharf-git-maintenance-", "2AF2DH"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        assert_eq!(
            owner("google.service", &owners, &known()).as_deref(),
            Some("RTOIMQ"),
            "its own"
        );
        assert_eq!(
            owner("slack-unreads.service", &owners, &known()).as_deref(),
            Some("RCTRF8"),
            "its readiness owner"
        );
        assert_eq!(
            owner("wharf-git-maintenance-health.service", &owners, &known()).as_deref(),
            Some("2AF2DH"),
            "its failures' owner"
        );
        assert_eq!(
            owner("people.service", &owners, &known()),
            None,
            "none named"
        );
    }

    #[test]
    fn a_line_naming_no_address_keeps_its_unit_from_the_kinds_after_it() {
        let owners: BTreeMap<String, String> = [
            ("unit:google.service", " "),
            ("unstamped:google.service", "OTHER1"),
            ("unstamped:garbage-", ""),
            ("failed:garbage-", "OTHER1"),
            ("failed:serve-a-*.service", ""),
            ("unstamped:serve-", "OTHER1"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        let known = known();
        assert_eq!(
            [
                owner("google.service", &owners, &known),
                owner("garbage-bound-mon-2af2dh.service", &owners, &known),
                owner("serve-b-1234.service", &owners, &known),
            ],
            [None, Some("2AF2DH".to_owned()), Some("OTHER1".to_owned())],
            "a unit whose own line names no address went to the owner of a kind after \
             it, its name's session wasn't asked, or a unit no blank line is for lost \
             its owner"
        );
        let serve = "serve-a-1234.service";
        assert_eq!(
            (
                told(&format!("failed:{serve}"), serve, &owners, &known),
                crate::findings::holder("failed:serve-a-*.service", &owners, &known),
                crate::findings::lined("failed:google.service", &owners),
            ),
            (None, None, None),
            "a failure whose day's key names no address was told to the owner of its \
             readiness, by the tick or the day, or a finding of a unit kept from every \
             owner was ranked under one"
        );
    }

    /// A line for the day's key naming no address leaves a failure to the
    /// session its unit's name carries, by the tick as by the day, with
    /// a broad readiness line for the same unit never asked.
    #[test]
    fn a_failure_under_a_blank_line_is_its_names_session_s_by_tick_and_day() {
        let owners: BTreeMap<String, String> =
            [("failed:garbage-", ""), ("unstamped:garbage-", "OTHER1")]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect();
        let known = known();
        let unit = "garbage-bound-mon-2af2dh.service";
        let key = format!("failed:{unit}");
        assert_eq!(
            (
                told(&key, unit, &owners, &known),
                crate::findings::holder(&key, &owners, &known),
            ),
            (Some("2AF2DH".to_owned()), Some("2AF2DH".to_owned())),
            "a failure under a blank line for its day's key didn't reach the session \
             its unit's name carries, by the tick or by the day"
        );
        assert_eq!(
            (
                told(&key, unit, &owners, &BTreeSet::new()),
                crate::findings::holder(&key, &owners, &BTreeSet::new()),
            ),
            (None, None),
            "with no session the mesh knows in its name, a failure under a blank \
             line went to the owner of its readiness"
        );
    }

    #[test]
    fn the_tick_tells_a_failure_by_the_days_key_then_its_own_name() {
        let owners: BTreeMap<String, String> = [
            ("unstamped:world-", "OTHER1"),
            ("failed:wharf-git-maintenance-", "2AF2DH"),
            ("failed:serve-a-*.service", "RTOIMQ"),
            ("unit:google.service", "RCTRF8"),
            ("unit:user@1000.service", "B8RBNW"),
            ("failed:postgresql-16.service", "S99IA2"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect();
        let known = known();
        for (unit, day_key, held_by) in [
            (
                "wharf-git-maintenance-health.service",
                "failed:wharf-git-maintenance-health.service",
                "2AF2DH",
            ),
            ("serve-a-1234.service", "failed:serve-a-*.service", "RTOIMQ"),
            ("google.service", "failed:google.service", "RCTRF8"),
        ] {
            let tick = told(&format!("failed:{unit}"), unit, &owners, &known);
            assert_eq!(tick.as_deref(), Some(held_by), "{unit}: the tick");
            let day = crate::findings::holder(day_key, &owners, &known);
            assert_eq!(day, tick, "{unit}: the day and the tick");
        }
        for (unit, held_by) in [
            ("user@1000.service", "B8RBNW"),
            ("postgresql-16.service", "S99IA2"),
        ] {
            let tick = told(&format!("failed:{unit}"), unit, &owners, &known);
            assert_eq!(
                tick.as_deref(),
                Some(held_by),
                "{unit}: a line for its name"
            );
        }
        assert!(
            holds_failed("serve-a-1234.service", &owners, &known),
            "a run a line from the day's key routes is kept"
        );
        assert!(
            !holds_failed("serve-b-1234.service", &owners, &known),
            "a run nobody holds is left to whoever ran it"
        );
        assert_eq!(
            told("daemon:world-sync", "world-sync.service", &owners, &known).as_deref(),
            Some("OTHER1"),
            "a daemon, held as any unit"
        );
    }
}
