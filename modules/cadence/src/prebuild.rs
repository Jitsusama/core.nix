//! Telling whoever switches the machine that its prebuild keeps failing.
//! From 08:13 to 17:02 on 30 November every one of the drive's prebuilds
//! failed, 64 tries, because a pi-host runtime wasn't in the store, and
//! only the prebuild's own log knew (16V6F4, 0e16d8a1). The prebuild
//! loop writes what its newest build did to `integration/prebuild.json`
//! under the state folder, whole, as `tip`, `rc`, `at`, `failingSince`
//! and `error`, the build's first error line; `failingSince` is null once
//! a build passes. A spell failing past `FAILING_FOR` is told once, by
//! when it began, so a failure that clears by itself is no news and one
//! that stays is heard within the half hour.
//!
//! The loop writes only when a build ends, and builds only when main
//! moves, so a quiet night leaves `at` hours old with nothing wrong. A
//! loop that stopped, or hangs on a build, leaves its last pass standing:
//! that's told once main has been past the build's tip for `STALE_FOR`
//! (16V6F4's bar, 022dd17c, about two and a half of 30 November's
//! slowest build), counted from whichever came later, main's merge or
//! the build.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Where the prebuild loop keeps its newest build, under the state folder.
pub const FILE: &str = "integration/prebuild.json";

/// The record of the spells told, in cadence's own folder.
pub const TOLD: &str = "prebuilds-told.json";

/// How long the prebuild may fail before it's told: one build or two
/// failing on a lender's hiccup clears by the next.
const FAILING_FOR: i64 = 20 * 60;

/// How long a spell told is remembered: past any spell still failing
/// unheard, as a week of failing is.
const REMEMBER: i64 = 7 * 24 * 3600;

/// How long main may stand past the newest build's tip before the loop
/// is told stopped: 30 November's builds took 9 to 36 minutes.
const STALE_FOR: i64 = 90 * 60;

/// Core's main as cadence's own clone of it last fetched: its tip, and
/// when main first moved past the build, the commit time of the oldest
/// merge the build lacks, so later merges don't put the clock back. It's
/// given only
/// once main stands past the build's tip, which the clone holds as its
/// strict ancestor: a clone that lags or can't fetch, or a tip it doesn't
/// know, can't say the loop fell behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Main {
    pub tip: String,
    pub at: i64,
}

/// How much of the build's error is quoted: its first line is enough to
/// say what failed, and a store path or two fits.
const QUOTED: usize = 300;

/// The newest build, as the prebuild loop writes it.
#[derive(Debug, Deserialize)]
struct Build {
    tip: String,
    rc: i64,
    at: String,
    #[serde(rename = "failingSince")]
    failing_since: Option<String>,
    error: Option<String>,
}

/// The spells told, by when each began as the file says it, and when told.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Told {
    #[serde(default)]
    pub spells: BTreeMap<String, i64>,
}

impl Told {
    /// The record kept at `path`, empty when it was never written.
    ///
    /// # Errors
    ///
    /// When the record can't be read, or isn't JSON of its shape
    /// (`InvalidData`), which the tick sets aside and reads as none told.
    pub fn read(path: &Path) -> io::Result<Self> {
        crate::whole::read_kept(path)
    }
}

/// A line to send, remembered in [`Told`] under `key`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tell {
    pub key: String,
    pub text: String,
}

/// The spell to tell of the newest build `written`, none when it passed,
/// failed under `FAILING_FOR`, or was told; remembered in `told`. A pass
/// main has stood past for `STALE_FOR` is told too, once for each build,
/// where `main` is known. A file that can't be read, or isn't a build of
/// its shape, is told once too, under its error, as the loop writing it
/// would then fail unheard.
#[must_use]
pub fn due(
    written: Result<&str, &str>,
    main: Option<&Main>,
    told: &mut Told,
    now: i64,
) -> Option<Tell> {
    told.spells.retain(|_, at| now - *at < REMEMBER);
    let (key, text) = match written
        .map_err(clean)
        .and_then(|written| said(written, main, now))
    {
        Ok(None) => return None,
        Ok(Some(said)) => said,
        Err(why) => (
            format!("unread:{}", unplaced(&why)),
            format!("Cadence: this machine's prebuild record {FILE} can't be read: {why}"),
        ),
    };
    if told.spells.contains_key(&key) {
        return None;
    }
    told.spells.insert(key.clone(), now);
    Some(Tell { key, text })
}

/// The tip of core the newest build `written` was of, as the loop wrote
/// it; none when it isn't a build of its shape.
#[must_use]
pub fn built(written: &str) -> Option<String> {
    serde_json::from_str::<Build>(written)
        .ok()
        .map(|build| build.tip)
}

/// The spell `written` holds and what's told of it at `now`, none when
/// it isn't one to tell; why not when it can't be read.
fn said(written: &str, main: Option<&Main>, now: i64) -> Result<Option<(String, String)>, String> {
    let build: Build = serde_json::from_str(written).map_err(|err| clean(&err.to_string()))?;
    let Some(since) = build.failing_since.clone() else {
        return stale(&build, main, now);
    };
    let began =
        seconds(&since).ok_or_else(|| format!("failingSince {} isn't a time", clean(&since)))?;
    if now - began < FAILING_FOR {
        return Ok(None);
    }
    let minutes = (now - began) / 60;
    let tip: String = build.tip.chars().take(12).collect();
    let error = build
        .error
        .as_deref()
        .map_or_else(|| "it gave no error line".to_owned(), clean);
    let text = format!(
        "Cadence: this machine's prebuild has failed since {since}, {minutes} min, its newest at {} \
         on core {} with rc {}: {error}",
        clean(&build.at),
        clean(&tip),
        build.rc,
        since = clean(&since),
    );
    Ok(Some((since, text)))
}

/// What's told of a pass `build` that `main` has stood past for
/// `STALE_FOR`, keyed by the build's time so each is told once; none
/// while main is the build's tip, or unknown.
fn stale(build: &Build, main: Option<&Main>, now: i64) -> Result<Option<(String, String)>, String> {
    let Some(main) = main.filter(|main| main.tip != build.tip) else {
        return Ok(None);
    };
    let at = seconds(&build.at).ok_or_else(|| format!("at {} isn't a time", clean(&build.at)))?;
    let behind = now - at.max(main.at);
    if behind < STALE_FOR {
        return Ok(None);
    }
    let short = |tip: &str| clean(&tip.chars().take(12).collect::<String>());
    let text = format!(
        "Cadence: this machine's prebuild hasn't built core's main {} in {} min: its newest build, \
         at {}, is of core {}, so its loop looks stopped, or stuck on a build",
        short(&main.tip),
        behind / 60,
        clean(&build.at),
        short(&build.tip),
    );
    Ok(Some((format!("stale:{}", build.at), text)))
}

/// `why` without the place serde names it at, " at line L column C": a
/// record of a drifted shape tears at a place that moves with each
/// build's words, so keyed by it, one fault would be told every tick.
fn unplaced(why: &str) -> &str {
    let placed = |at: &usize| {
        why[at + " at line ".len()..]
            .split_once(" column ")
            .is_some_and(|(line, column)| {
                line.parse::<u64>().is_ok() && column.parse::<u64>().is_ok()
            })
    };
    why.rfind(" at line ")
        .filter(placed)
        .map_or(why, |at| &why[..at])
}

/// `at`, an ISO time with its offset, in seconds since the epoch.
fn seconds(at: &str) -> Option<i64> {
    at.parse::<Timestamp>().ok().map(Timestamp::as_second)
}

/// `text` on one line with no control characters, cut at `QUOTED`.
fn clean(text: &str) -> String {
    let flat = text.replace(char::is_control, " ");
    let mut cut: String = flat.chars().take(QUOTED).collect();
    if flat.chars().count() > QUOTED {
        cut.push_str(" (cut short)");
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 30 November 2026, 17:00 EST.
    const NOW: i64 = 1_796_076_000;
    const SINCE: &str = "2026-11-30T16:30:00-05:00";
    const TIP: &str = "3cea3295cac3d5bbd1d3a6fd0e4bb5b8c4e6d0aa";
    const MAIN: &str = "4d57f8250a1b2c3d4e5f60718293a4b5c6d7e8f9";

    /// [`super::due`] with main unknown, as most cases read.
    fn due(written: Result<&str, &str>, told: &mut Told, now: i64) -> Option<Tell> {
        super::due(written, None, told, now)
    }

    /// A pass of `TIP` that ended at `at`.
    fn passed_at(at: &str) -> String {
        serde_json::json!({
            "tip": TIP, "rc": 0, "at": at, "failingSince": null, "error": null
        })
        .to_string()
    }

    /// Main at `tip`, merged `ago` seconds before `NOW`.
    fn main(tip: &str, ago: i64) -> Main {
        Main {
            tip: tip.to_owned(),
            at: NOW - ago,
        }
    }

    #[test]
    fn main_standing_past_a_pass_for_ninety_minutes_is_told_once_for_that_build() {
        let mut told = Told::default();
        let pass = passed_at("2026-11-30T13:00:00-05:00");
        let tell = super::due(Ok(&pass), Some(&main(MAIN, 100 * 60)), &mut told, NOW)
            .expect("main 100 minutes past the build wasn't told");
        assert_eq!(
            tell.text,
            "Cadence: this machine's prebuild hasn't built core's main 4d57f8250a1b in 100 min: its \
             newest build, at 2026-11-30T13:00:00-05:00, is of core 3cea3295cac3, so its loop \
             looks stopped, or stuck on a build"
        );
        assert_eq!(
            super::due(Ok(&pass), Some(&main(MAIN, 100 * 60)), &mut told, NOW + 300),
            None,
            "the same stale build was told again"
        );
        let later = passed_at("2026-11-30T15:20:00-05:00");
        assert!(
            super::due(
                Ok(&later),
                Some(&main(MAIN, 100 * 60)),
                &mut told,
                NOW + 3 * 3600
            )
            .is_some(),
            "a later build gone stale wasn't told"
        );
    }

    #[test]
    fn a_quiet_night_a_fresh_merge_or_main_unknown_is_no_news() {
        let night = passed_at("2026-11-30T09:00:00-05:00");
        assert_eq!(
            super::due(
                Ok(&night),
                Some(&main(TIP, 8 * 3600)),
                &mut Told::default(),
                NOW
            ),
            None,
            "a pass of main's own tip, hours old, was told"
        );
        assert_eq!(
            super::due(
                Ok(&night),
                Some(&main(MAIN, 89 * 60)),
                &mut Told::default(),
                NOW
            ),
            None,
            "main merged 89 minutes ago, after a quiet night, was told"
        );
        assert!(
            super::due(
                Ok(&night),
                Some(&main(MAIN, 90 * 60)),
                &mut Told::default(),
                NOW
            )
            .is_some(),
            "main merged 90 minutes ago wasn't told"
        );
        assert_eq!(
            due(Ok(&night), &mut Told::default(), NOW),
            None,
            "with main unknown, a pass was told"
        );
        let building = passed_at("2026-11-30T16:00:00-05:00");
        assert_eq!(
            super::due(
                Ok(&building),
                Some(&main(MAIN, 3 * 3600)),
                &mut Told::default(),
                NOW
            ),
            None,
            "a build 60 minutes ago, after main moved, was told"
        );
    }

    fn build(failing_since: Option<&str>, error: &str) -> String {
        serde_json::json!({
            "tip": TIP, "rc": 1, "at": "2026-11-30T16:58:00-05:00",
            "failingSince": failing_since, "error": error,
            "path": null, "log": "/tmp/prebuild.log"
        })
        .to_string()
    }

    #[test]
    fn a_spell_failing_past_twenty_minutes_is_told_once_naming_its_error() {
        let mut told = Told::default();
        let failing = build(
            Some(SINCE),
            "error: path '/nix/store/2gqmhpff-pi-host' is not valid",
        );
        let tell = due(Ok(&failing), &mut told, NOW).expect("a spell of 30 minutes told");
        assert_eq!(tell.key, SINCE, "the spell wasn't kept by when it began");
        assert_eq!(
            tell.text,
            "Cadence: this machine's prebuild has failed since 2026-11-30T16:30:00-05:00, 30 min, \
             its newest at 2026-11-30T16:58:00-05:00 on core 3cea3295cac3 with rc 1: \
             error: path '/nix/store/2gqmhpff-pi-host' is not valid"
        );
        assert_eq!(
            due(Ok(&failing), &mut told, NOW + 300),
            None,
            "the same spell was told again"
        );
        let again = build(Some("2026-11-30T17:10:00-05:00"), "error: another");
        assert!(
            due(Ok(&again), &mut told, NOW + 1800).is_some(),
            "a new spell after a pass wasn't told"
        );
    }

    #[test]
    fn a_spell_under_twenty_minutes_or_a_pass_is_no_news() {
        let mut told = Told::default();
        let young = build(Some("2026-11-30T16:41:00-05:00"), "error: x");
        assert_eq!(
            due(Ok(&young), &mut told, NOW),
            None,
            "19 minutes failing was told"
        );
        assert!(
            due(Ok(&young), &mut told, NOW + 60).is_some(),
            "20 minutes failing wasn't told"
        );
        let passed = serde_json::json!({
            "tip": TIP, "rc": 0, "at": "2026-11-30T16:58:00-05:00",
            "failingSince": null, "error": null
        })
        .to_string();
        assert_eq!(
            due(Ok(&passed), &mut Told::default(), NOW),
            None,
            "a pass was told"
        );
    }

    #[test]
    fn a_record_of_a_drifted_shape_is_told_once_wherever_it_tears() {
        // json! writes its keys in order, so the error comes before rc and
        // moves where rc tears.
        let drifted = |error: &str| {
            serde_json::json!({
                "tip": TIP, "rc": "1", "at": "2026-11-30T16:58:00-05:00",
                "failingSince": SINCE, "error": error
            })
            .to_string()
        };
        assert!(
            drifted("a").find("\"rc\"") != drifted("a longer error").find("\"rc\""),
            "the two records tear at one place, so the test proves nothing"
        );
        let mut told = Told::default();
        let tell = due(Ok(&drifted("a")), &mut told, NOW).expect("a drifted record told");
        assert!(
            tell.text.contains("at line 1 column"),
            "the tell lost where it tore: {}",
            tell.text
        );
        assert_eq!(
            due(Ok(&drifted("a longer error")), &mut told, NOW + 60),
            None,
            "the same fault, torn at another column, was told again"
        );
    }

    #[test]
    fn a_spell_with_no_error_line_says_so() {
        let silent = serde_json::json!({
            "tip": TIP, "rc": 1, "at": "2026-11-30T16:58:00-05:00",
            "failingSince": SINCE, "error": null
        })
        .to_string();
        let tell = due(Ok(&silent), &mut Told::default(), NOW).expect("a spell told");
        assert!(
            tell.text.ends_with("with rc 1: it gave no error line"),
            "a spell with no error line didn't say so: {}",
            tell.text
        );
    }

    #[test]
    fn a_record_that_won_t_read_is_told_once_and_an_error_quoted_on_one_line() {
        let mut told = Told::default();
        let tell = due(Ok("{\"tip\":"), &mut told, NOW).expect("a torn record told");
        assert!(
            tell.text.starts_with(
                "Cadence: this machine's prebuild record integration/prebuild.json can't be read: "
            ),
            "{}",
            tell.text
        );
        assert_eq!(
            due(Ok("{\"tip\":"), &mut told, NOW + 300),
            None,
            "told again"
        );
        let denied = due(Err("Permission denied"), &mut Told::default(), NOW).expect("told");
        assert!(
            denied.text.ends_with("can't be read: Permission denied"),
            "a record it couldn't open wasn't told: {}",
            denied.text
        );
        let untimed = build(Some("half past four"), "error: x");
        let tell = due(Ok(&untimed), &mut Told::default(), NOW).expect("an untimed spell told");
        assert!(
            tell.text
                .ends_with("failingSince half past four isn't a time"),
            "{}",
            tell.text
        );
        let long = format!("error: a\nb\u{1b}[31m{}", "x".repeat(400));
        let tell = due(Ok(&build(Some(SINCE), &long)), &mut Told::default(), NOW).expect("told");
        assert!(
            !tell.text.contains(char::is_control) && tell.text.ends_with(" (cut short)"),
            "the error wasn't quoted clean and short: {}",
            tell.text
        );
    }

    #[test]
    fn a_spell_told_is_forgotten_after_a_week() {
        let mut told = Told::default();
        let failing = build(Some(SINCE), "error: x");
        assert!(
            due(Ok(&failing), &mut told, NOW).is_some(),
            "not told at first"
        );
        assert_eq!(
            due(Ok(&failing), &mut told, NOW + REMEMBER - 1),
            None,
            "forgotten within the week"
        );
        assert!(
            due(Ok(&failing), &mut told, NOW + REMEMBER).is_some(),
            "a week on, still failing, it wasn't told again"
        );
    }
}
