//! Readings another program already counts, read from what it writes
//! rather than counted again: the lines where Joel sounded pained, which
//! health counts in its day file;
//! the security musts not on it and holes open, which ISXEG8 files in the
//! ledger; the asks for a secret, which health counts from secret-asks's
//! journal; the disk and memory the machine held, from health's day file;
//! and the agents he corrected or lost. How fast the machine answers him
//! keeps a file of its own, responds.rs, which reads these same sources;
//! so do the daily measure's readings, measure.rs, and the launcher's,
//! launcher.rs. Each stays unread until its program has written a day.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use jiff::Timestamp;
use jiff::tz::TimeZone;

use super::{Bar, Reading, open, shown};
use crate::findings::Entry;

/// Everything these readings are read from.
#[derive(Debug, Default)]
pub struct Sources {
    /// The ledger's open findings, when cadence day has kept one.
    pub findings: Option<Vec<Entry>>,
    /// Today's figures from health's day file, when it wrote one.
    pub health: Option<BTreeMap<String, f64>>,
    /// The parent that held the most defunct children today, as health's
    /// day file names it: its command and pid.
    pub defunct_parent: Option<String>,
}

/// ISXEG8's musts its owner isn't on: the security entries it filed with
/// `cadence owe`, holes aside, that the day found it not on, or whose
/// outside time is before `now`. A date of its own is no target (Joel, 4
/// December), so one filed with none counts only once the day finds its
/// owner not on it. Cadence day's own findings carry no kind and are left
/// out, so an asks figure judged late isn't counted as a must as well.
#[must_use]
pub fn musts(s: &Sources, now: i64) -> Reading {
    let late = s.findings.as_ref().map(|all| {
        all.iter()
            .filter(|f| f.axis == "security")
            .filter(|f| f.late || (crate::owe::beats_an_outside_time(f) && f.due < now))
            .filter(|f| f.kind.as_deref().is_some_and(|kind| kind != "hole"))
            .count()
    });
    Reading::new(
        "{} security musts not on it or past an outside time",
        late.map(count),
        "",
        "ISXEG8",
    )
    .bar(Bar::AtMost(0.0))
    .from("the ledger's security musts, as their owner files them")
}

/// The security holes known and not yet closed, as ISXEG8 files them with
/// kind "hole". An entry says what kind of hole and where, never a secret,
/// a path to one or a command line, so naming them here shows nothing.
#[must_use]
pub fn holes(s: &Sources) -> Reading {
    let open = s.findings.as_ref().map(|all| {
        all.iter()
            .filter(|f| f.axis == "security" && f.kind.as_deref() == Some("hole"))
            .count()
    });
    Reading::new(
        "{} security holes known and open",
        open.map(count),
        "",
        "ISXEG8",
    )
    .bar(Bar::AtMost(0.0))
    .from("the ledger's security holes, as their owner files them")
}

/// The asks for a secret today, as health counts them from secret-asks:
/// an ask is worth its interruption only while asks stay rare, read before
/// they're answered, asked once, and never one a minted token would have
/// spared. The first three are what Joel saw and did, so they're his side.
#[must_use]
pub fn asks(s: &Sources) -> Vec<Reading> {
    let figure = |key: &str| s.health.as_ref().and_then(|f| f.get(key).copied());
    let from = "health's day file, from secret-asks";
    vec![
        Reading::new(
            "{} asks for a secret shown to Joel today",
            figure("health.asks.shown"),
            "",
            "ISXEG8",
        )
        .bar(Bar::AtMost(3.0))
        .from(from)
        .his(),
        Reading::new(
            "{} asks said yes to before they could be read",
            figure("health.asks.unread-yeses"),
            "",
            "ISXEG8",
        )
        .bar(Bar::AtMost(0.0))
        .from(from)
        .his(),
        Reading::new(
            "{} asks for an item and command already asked for today",
            figure("health.asks.again"),
            "",
            "ISXEG8",
        )
        .bar(Bar::AtMost(0.0))
        .from(from)
        .his(),
        Reading::new(
            "{} of asks a minted token would have spared",
            figure("health.asks.avoidable-percent"),
            "%",
            "ISXEG8",
        )
        .bar(Bar::AtMost(0.0))
        .from(from),
    ]
}

/// The lines Joel typed today that sounded pained, as health counts them.
/// Each is a pain point the loop learns from, so the bar is none.
#[must_use]
pub fn pained(s: &Sources) -> Reading {
    Reading::new(
        "{} lines where Joel sounded pained today",
        s.health
            .as_ref()
            .and_then(|figures| figures.get("health.words.errors").copied()),
        "",
        crate::KEEPER,
    )
    .bar(Bar::AtMost(0.0))
    .from("health's day file")
    .his()
}

/// His programs' crashes today, as health splits them since 12 November:
/// a core dump from his apps' or his desktop's slice is his, and any other
/// ours, such as an agent's test that ran sway 39 times that day
/// (80ECO2). Any crash of his is a pain point, so the bar is none; ours
/// are said beside it, and judged on cadence's day as a stand-in.
#[must_use]
pub fn crashes(s: &Sources) -> Reading {
    let figure = |key: &str| s.health.as_ref().and_then(|f| f.get(key).copied());
    Reading::new(
        "{} crashes of his programs today",
        figure("health.crashes.his"),
        "",
        "80ECO2",
    )
    .bar(Bar::AtMost(0.0))
    .detail(figure("health.crashes.ours").map(|ours| format!("ours {}", shown(ours, ""))))
    .from("health's day file, by the slice each ran in")
    .his()
}

/// What the machine held, from health's day file: the fullest disk, held to
/// the disk guard's nearly-full band, the most pi held at once and the
/// most one shell held. The memory peaks carry no bar until the split of resources sets
/// one, so they're shown and never in spec.
#[must_use]
pub fn held(s: &Sources) -> Vec<Reading> {
    let figure = |key: &str| s.health.as_ref().and_then(|f| f.get(key).copied());
    let from = "health's day file";
    vec![
        Reading::new(
            "the fullest disk {} in use",
            figure("health.disk.most-used-percent"),
            "%",
            "80ECO2",
        )
        .bar(Bar::AtMost(90.0))
        .from(from),
        Reading::new(
            "the most pi held at once {}",
            figure("health.memory.pi.most-mib"),
            " MiB",
            "80ECO2",
        )
        .from(from),
        // One copy's most: two shells stand for a moment at a hand-over,
        // and health's most-mib is their sum.
        Reading::new(
            "the most one shell held {}",
            figure("health.memory.quickshell.copy-most-mib"),
            " MiB",
            "80ECO2",
        )
        .from(from),
        // On 16 November 469 unreaped children of pi's mesh census left
        // a Mac at a load of 155 and broke its ssh; twenty under one
        // parent is already a leak, well before that.
        Reading::new(
            "the most defunct children under one parent {}",
            figure("health.defunct.most-under-one-parent"),
            "",
            "80ECO2",
        )
        .bar(Bar::AtMost(20.0))
        .detail(s.defunct_parent.as_ref().map(|p| format!("under {p}")))
        .from(from),
    ]
}

/// The agents he stopped or corrected in the day's worst moments, as the
/// pain-points detector signs them on his sessions and health counts them
/// (80ECO2, from 13 November); a correction outside one isn't counted. Most of the week's pained lines that named no place were
/// him correcting an agent's judgement (the first blind-spot review,
/// 2026-11-13), so this is collaboration read from his side, and every
/// one is a pain point: the bar is none. The keeper, who routes his
/// pains, owns it.
#[must_use]
pub fn corrected(s: &Sources) -> Reading {
    let figure = |key: &str| s.health.as_ref().and_then(|f| f.get(key).copied());
    let stopped = figure("health.feel.stopped");
    let corrections = figure("health.feel.corrections");
    let both = stopped.zip(corrections);
    Reading::new(
        "agents he stopped or corrected in the day's worst moments {}",
        both.map(|(s, c)| s + c),
        "",
        crate::KEEPER,
    )
    .bar(Bar::AtMost(0.0))
    .detail(both.map(|(s, c)| {
        format!(
            "{} stopped mid-turn, {} corrected",
            shown(s, ""),
            shown(c, "")
        )
    }))
    .from("health's day file, from its feel of his tasks")
    .his()
}

/// The agents' sessions health saw end without parking today, each a
/// session whose work stopped where it stood rather than being put down:
/// an agent lost mid-task is work that didn't reach him, so the bar is
/// none. Read from our side, since he may not have been waiting on it.
#[must_use]
pub fn died(s: &Sources) -> Reading {
    Reading::new(
        "{} agents died today without parking",
        s.health
            .as_ref()
            .and_then(|f| f.get("health.agents.died").copied()),
        "",
        "85PKB2",
    )
    .bar(Bar::AtMost(0.0))
    .from("health's day file, from pi's sessions")
}

/// Health's day file for the day `now` falls in, on this machine's clock.
#[must_use]
pub fn health_file(state_home: &Path, now: i64) -> std::path::PathBuf {
    let date = Timestamp::from_second(now)
        .map(|t| {
            t.to_zoned(TimeZone::system())
                .strftime("%Y-%m-%d")
                .to_string()
        })
        .unwrap_or_default();
    state_home.join(format!("health/{date}.json"))
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Reads the ledger in `folder`, whether code-health has written, and
/// health's file for the day `now` falls in: files only.
#[must_use]
pub fn gather(folder: &Path, state_home: &Path, now: i64) -> Sources {
    Sources {
        findings: folder
            .join(crate::findings::KEPT)
            .exists()
            .then(|| open::gather(folder)),
        health: fs::read_to_string(health_file(state_home, now))
            .ok()
            .map(|json| healths(&json)),
        defunct_parent: fs::read_to_string(health_file(state_home, now))
            .ok()
            .and_then(|json| defunct_parent(&json)),
    }
}

/// The parent health's day file names as holding the most defunct
/// children, as `command (pid N)`; none when it names no command.
fn defunct_parent(json: &str) -> Option<String> {
    let written = serde_json::from_str::<serde_json::Value>(json).ok()?;
    let defunct = written.get("defunct")?;
    let command = defunct.get("command")?.as_str()?;
    Some(
        match defunct.get("pid").and_then(serde_json::Value::as_u64) {
            Some(pid) => format!("{command} (pid {pid})"),
            None => command.to_owned(),
        },
    )
}

/// Every figure in health's day file, as `health.<figure>`. Cadence day's
/// own reader keeps only the figures it holds a bar for, which leaves out
/// programs opening, daemons and pi starting, and switch restarts, all of
/// which responsiveness reads; so the axes read the file whole.
fn healths(json: &str) -> BTreeMap<String, f64> {
    let Ok(written) = serde_json::from_str::<serde_json::Value>(json) else {
        return BTreeMap::new();
    };
    written
        .get("figures")
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(key, figure)| Some((format!("health.{key}"), figure.as_f64()?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ledger entry; `kind` is a filed entry's, or null for cadence's own.
    fn on(key: &str, axis: &str, due: i64, kind: &str) -> Entry {
        serde_json::from_str(&format!(
            r#"{{"key":"{key}","first":"2026-11-12","last":"2026-11-12","last_to":0,
            "due":{due},"words":"rose","axis":"{axis}","evidence":"","fell_when":"",
            "open":true,"late":false,"kind":{kind}}}"#
        ))
        .expect("a finding parses")
    }

    #[test]
    fn musts_are_the_filed_security_musts_not_on_it_or_past_an_outside_time() {
        let filed = |mut f: Entry, said: &str| {
            f.evidence = format!("filed by ISXEG8 with `cadence owe`{said}");
            f
        };
        let outside = |f: Entry| filed(f, "");
        // Said late, so only its kind keeps a hole or a finding of the
        // day's own out of the count.
        let late = |mut f: Entry| {
            f.late = true;
            f
        };
        let s = Sources {
            findings: Some(vec![
                outside(on("security:polkit", "security", 100, r#""must""#)),
                outside(on("security:asks", "security", 300, r#""must""#)),
                on("security:keys", "security", 100, r#""must""#),
                filed(
                    on("security:sshd", "security", 100, r#""must""#),
                    ", with no outside time",
                ),
                late(on("security:sudo", "security", 300, r#""must""#)),
                late(on("security:fence", "security", 100, r#""hole""#)),
                late(on("health.asks.again", "security", 100, "null")),
                outside(on("crashes:biome", "quality", 100, r#""must""#)),
            ]),
            ..Sources::default()
        };
        assert_eq!(
            musts(&s, 200).words(),
            "2 security musts not on it or past an outside time, at most 0",
            "a must past its outside time, or one the day found its owner not on, \
             wasn't counted, or one filed with no outside time was counted by its date"
        );
        assert_eq!(
            holes(&s).words(),
            "1 security hole known and open, at most 0"
        );
        assert_eq!(musts(&Sources::default(), 200).figure(), None);
    }

    #[test]
    fn asks_come_from_healths_figures() {
        let s = Sources {
            health: Some(BTreeMap::from([
                ("health.asks.shown".to_owned(), 4.0),
                ("health.asks.unread-yeses".to_owned(), 1.0),
            ])),
            ..Sources::default()
        };
        let words: Vec<String> = asks(&s).iter().map(Reading::words).collect();
        assert_eq!(
            words,
            [
                "4 asks for a secret shown to Joel today, at most 3",
                "1 ask said yes to before they could be read, at most 0",
                "asks for an item and command already asked for today: no reading yet",
                "of asks a minted token would have spared: no reading yet",
            ]
        );
    }

    #[test]
    fn only_his_programs_crashes_are_judged_his() {
        let s = Sources {
            health: Some(BTreeMap::from([
                ("health.crashes.his".to_owned(), 1.0),
                ("health.crashes.ours".to_owned(), 69.0),
            ])),
            ..Sources::default()
        };
        let read = crashes(&s);
        assert_eq!(read.words(), "1 crash of his programs today, at most 0");
        assert_eq!(read.detail.as_deref(), Some("ours 69"));
        assert!(read.out() && read.his, "a crash of his is out, on his side");
        assert!(
            crashes(&Sources::default()).figure().is_none(),
            "a day before the split reads unread, not as none"
        );
    }

    #[test]
    fn what_the_machine_held_comes_from_healths_figures() {
        let s = Sources {
            health: Some(BTreeMap::from([
                ("health.disk.most-used-percent".to_owned(), 93.0),
                ("health.memory.pi.most-mib".to_owned(), 4096.0),
            ])),
            ..Sources::default()
        };
        // Two shells stand for a moment as one hands over to the next,
        // and their sum, 863 MiB on 11 December, isn't what a shell held.
        let both = Sources {
            health: Some(BTreeMap::from([
                ("health.memory.quickshell.most-mib".to_owned(), 863.0),
                ("health.memory.quickshell.copy-most-mib".to_owned(), 478.0),
            ])),
            ..Sources::default()
        };
        // A day health wrote before it kept one copy's most holds the
        // sum alone, which is never read in its place.
        let summed = Sources {
            health: Some(BTreeMap::from([(
                "health.memory.quickshell.most-mib".to_owned(),
                863.0,
            )])),
            ..Sources::default()
        };
        let shell = |s: &Sources| {
            held(s)
                .iter()
                .map(Reading::words)
                .find(|words| words.starts_with("the most one shell held"))
        };
        assert_eq!(
            shell(&both).as_deref(),
            Some("the most one shell held 478 MiB"),
            "the shell's row reads every copy's sum, not the most one held"
        );
        assert_eq!(
            shell(&summed).as_deref(),
            Some("the most one shell held: no reading yet"),
            "the shell's row fell back to every copy's sum where no copy's most was kept"
        );
        let read = held(&s);
        let words: Vec<String> = read.iter().map(Reading::words).collect();
        assert_eq!(
            words,
            [
                "the fullest disk 93% in use, at most 90%",
                "the most pi held at once 4,096 MiB",
                "the most one shell held: no reading yet",
                "the most defunct children under one parent: no reading yet",
            ]
        );
        assert_eq!(
            read.iter().map(Reading::out).collect::<Vec<_>>(),
            [true, false, false, false],
            "only the disk has a bar to be past"
        );
    }

    /// On 16 November a Mac held 469 defunct children of pi's mesh
    /// census and its load reached 155; past 20 under one parent is out,
    /// and the reading names the parent so its owner knows it at once.
    #[test]
    fn defunct_children_under_one_parent_are_held_to_twenty_naming_it() {
        let day = r#"{"figures":{"defunct.most-under-one-parent":469},
            "defunct":{"most":469,"pid":4242,"command":"node pi","at":1794817980}}"#;
        let s = Sources {
            health: Some(healths(day)),
            defunct_parent: defunct_parent(day),
            ..Sources::default()
        };
        let read = held(&s);
        let defunct = read.last().expect("held() ends with the defunct children");
        assert_eq!(
            defunct.words(),
            "the most defunct children under one parent 469, at most 20"
        );
        assert!(defunct.out(), "469 is past a bar of 20");
        assert_eq!(
            defunct.detail.as_deref(),
            Some("under node pi (pid 4242)"),
            "the reading names the parent that kept them"
        );
    }

    #[test]
    fn a_day_file_without_defunct_children_names_no_parent() {
        assert_eq!(defunct_parent(r#"{"figures":{}}"#), None);
        assert_eq!(defunct_parent("not json"), None);
        assert_eq!(
            defunct_parent(r#"{"defunct":{"most":3,"pid":7}}"#),
            None,
            "no command, no name"
        );
    }

    #[test]
    fn agents_gone_without_parking_are_held_to_none_from_our_side() {
        let s = Sources {
            health: Some(BTreeMap::from([("health.agents.died".to_owned(), 5.0)])),
            ..Sources::default()
        };
        let lost = died(&s);
        assert_eq!(
            lost.words(),
            "5 agents died today without parking, at most 0"
        );
        assert!(
            lost.out() && !lost.his,
            "a lost agent was in spec, or read from his side"
        );
        assert_eq!(
            died(&Sources::default()).now,
            None,
            "before health counts them, it reads unread, not none"
        );
    }

    #[test]
    fn the_agents_he_stopped_or_corrected_are_his_side() {
        let s = Sources {
            health: Some(BTreeMap::from([
                ("health.feel.stopped".to_owned(), 2.0),
                ("health.feel.corrections".to_owned(), 3.0),
            ])),
            ..Sources::default()
        };
        let read = corrected(&s);
        assert_eq!(
            read.words(),
            "agents he stopped or corrected in the day's worst moments 5, at most 0"
        );
        assert_eq!(
            read.detail.as_deref(),
            Some("2 stopped mid-turn, 3 corrected")
        );
        assert!(
            read.his && read.out(),
            "five agents corrected was in spec, or read from our side"
        );
        assert_eq!(
            corrected(&Sources::default()).now,
            None,
            "before health counts them, it reads unread, not none"
        );
    }

    #[test]
    fn healths_figures_are_read_whole() {
        let figures = healths(
            r#"{"date": "2026-11-12", "figures": {"boot.seconds": 27.0,
                "launches.pi.p99-ms": 28572, "switch.restart.slowest-ms": 4200}}"#,
        );
        assert_eq!(
            figures,
            BTreeMap::from([
                ("health.boot.seconds".to_owned(), 27.0),
                ("health.launches.pi.p99-ms".to_owned(), 28_572.0),
                ("health.switch.restart.slowest-ms".to_owned(), 4_200.0),
            ]),
            "a figure the axes read was lost because cadence day holds no bar for it"
        );
        assert!(
            healths("not json").is_empty(),
            "an unread file gives no figures"
        );
    }

    #[test]
    fn pained_lines_come_from_healths_figure() {
        let s = Sources {
            health: Some(BTreeMap::from([("health.words.errors".to_owned(), 1.0)])),
            ..Sources::default()
        };
        assert_eq!(
            pained(&s).words(),
            "1 line where Joel sounded pained today, at most 0"
        );
        assert_eq!(pained(&Sources::default()).figure(), None);
    }
}
