//! A pause of cadence's asking: while [`PAUSED`] in the account's config
//! folder names a moment still ahead, the timer's hour reads and sends
//! nothing, and the tick wakes no idle session, while every alarm still
//! goes out. On the night of 2 December the hour was stopped by hand, its
//! timer stopped and then a drop-in written, and each of three switches
//! started it again: rounds at 22:31, 23:14 and 00:20 sent lines to
//! sessions told to rest until 09:00. A file outlives a switch, which
//! restarts units but writes no file it doesn't declare, and ends by
//! itself at the moment it names, so nobody has to remember to start the
//! hour again.
//!
//! Its first line is that moment, with its offset, as
//! `2026-12-03T09:00:00-05:00`; the rest says why, for whoever reads the
//! hour's journal. A pause is honoured only when its moment lies at most
//! [`AT_MOST`] ahead, a night's length, of both now and when the file was
//! last written. So a moment further off, a mistyped date included, is
//! never a pause, not even once its moment draws near, and nor is a first
//! line that isn't a moment, a moment already past when it was written,
//! or a path that isn't a plain file; the hour says so in its journal and
//! runs.

use std::io::{ErrorKind, Read};
use std::path::Path;
use std::time::UNIX_EPOCH;

use jiff::Timestamp;

/// The pause's file, under the account's config folder.
pub const PAUSED: &str = "cadence/paused";

/// How far ahead a pause is honoured, in seconds: from the evening's stop
/// at 18:00 to 09:00, with an hour to spare.
pub const AT_MOST: i64 = 16 * 3600;

/// How far after the moment it is read for a pause may be dated, in
/// seconds: a tick's longest run, its unit's ten minutes, since the tick
/// reads the pause with the moment it began.
pub const LATE_AT_MOST: i64 = 600;

/// The most of the file read, in bytes: a moment and a reason.
const READ_AT_MOST: u64 = 4096;

/// What the pause's file says at a moment.
#[derive(Debug, PartialEq, Eq)]
pub enum Pause {
    /// No file, or one naming a moment passed: nothing is paused.
    Off,
    /// Paused until `until`, in seconds, written as `at`, for `why`.
    Until { until: i64, at: String, why: String },
    /// A file that pauses nothing, saying why, so the hour's journal shows
    /// a pause someone meant and cadence didn't honour.
    Unheeded(String),
}

impl Pause {
    /// The pause `config_home` holds at `now`, in seconds.
    #[must_use]
    pub fn read(config_home: &Path, now: i64) -> Self {
        let path = config_home.join(PAUSED);
        let unread = |err: std::io::Error| {
            Self::Unheeded(format!("{} can't be read: {err}", path.display()))
        };
        // Only a plain file, and only its start, so a pipe or an endless
        // stream there can't hold the tick and every alarm behind it.
        let meta = match std::fs::metadata(&path) {
            Ok(meta) => meta,
            Err(err) if err.kind() == ErrorKind::NotFound => return Self::Off,
            Err(err) => return unread(err),
        };
        if !meta.is_file() {
            return Self::Unheeded(format!("{} isn't a plain file", path.display()));
        }
        let mut text = String::new();
        if let Err(err) = std::fs::File::open(&path)
            .and_then(|file| file.take(READ_AT_MOST).read_to_string(&mut text))
        {
            return unread(err);
        }
        let (first, why) = text.split_once('\n').unwrap_or((text.as_str(), ""));
        let at = first.trim();
        let Ok(until) = at.parse::<Timestamp>() else {
            return Self::Unheeded(format!(
                "{}'s first line, {at:?}, isn't a moment with its offset, as \
                 2026-12-03T09:00:00-05:00",
                path.display()
            ));
        };
        let until = until.as_second();
        // When it was written, so a pause too far ahead stays refused as
        // its moment draws near. A time unread, or one past now by more
        // than a tick's run, can't say how far ahead it was written, so it
        // pauses nothing.
        let written = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_secs()).ok());
        let Some(written) = written
            .filter(|written| *written <= now + LATE_AT_MOST)
            .map(|written| written.min(now))
        else {
            return Self::Unheeded(format!(
                "{} is dated after now, or its time can't be read, so how far ahead it was \
                 written is unknown",
                path.display()
            ));
        };
        if until <= written {
            return Self::Unheeded(format!(
                "{} pauses until {at}, already past when it was written",
                path.display()
            ));
        }
        if until <= now {
            return Self::Off;
        }
        if until - written > AT_MOST {
            Self::Unheeded(format!(
                "{} pauses until {at}, over {} hours past when it was written, further than a \
                 night",
                path.display(),
                AT_MOST / 3600
            ))
        } else {
            Self::Until {
                until,
                at: at.to_owned(),
                why: why.trim().to_owned(),
            }
        }
    }

    /// The line the journal is given, for `what` paused or not: none
    /// where nothing is paused.
    #[must_use]
    pub fn said(&self, what: &str) -> Option<String> {
        match self {
            Self::Off => None,
            Self::Until { at, why, .. } => {
                let why = if why.is_empty() {
                    "no reason given"
                } else {
                    why
                };
                Some(format!("cadence: {what} paused until {at}: {why}"))
            }
            Self::Unheeded(why) => Some(format!("cadence: {what} runs, as no pause holds: {why}")),
        }
    }

    /// Whether it pauses anything.
    #[must_use]
    pub const fn holds(&self) -> bool {
        matches!(self, Self::Until { .. })
    }
}

/// Writes `text` as the pause in `config_home`, dated as written at
/// `written`, in seconds, for a test to read as of any moment.
#[cfg(test)]
pub fn write(config_home: &Path, text: &str, written: i64) {
    let path = config_home.join(PAUSED);
    std::fs::create_dir_all(path.parent().expect("cadence's folder")).expect("cadence's folder");
    std::fs::write(&path, text).expect("the pause");
    let at = UNIX_EPOCH + std::time::Duration::from_secs(written.unsigned_abs());
    std::fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(at))
        .expect("the pause's time");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 18:00 on Wednesday 2 December 2026 in Toronto, in seconds.
    const WED_2_DEC_1800: i64 = 1_796_252_400;

    /// The pause `text` holds, written at 18:00 on 2 December and read
    /// `later` seconds after.
    fn paused_at(text: Option<&str>, later: i64) -> (tempfile::TempDir, Pause) {
        let config = tempfile::tempdir().expect("a config folder");
        if let Some(text) = text {
            write(config.path(), text, WED_2_DEC_1800);
        }
        let pause = Pause::read(config.path(), WED_2_DEC_1800 + later);
        (config, pause)
    }

    fn paused(text: Option<&str>) -> (tempfile::TempDir, Pause) {
        paused_at(text, 0)
    }

    #[test]
    fn a_pause_holds_until_the_moment_it_names_and_says_why() {
        let (_config, pause) = paused(Some(
            "2026-12-03T09:00:00-05:00\nthe overnight stop, until the morning\n",
        ));
        assert_eq!(
            pause,
            Pause::Until {
                until: WED_2_DEC_1800 + 15 * 3600,
                at: "2026-12-03T09:00:00-05:00".into(),
                why: "the overnight stop, until the morning".into()
            }
        );
        assert!(pause.holds(), "a pause until the morning didn't hold");
        let said = pause.said("the hour").unwrap_or_default();
        assert!(
            said.contains("the hour paused until 2026-12-03T09:00:00-05:00")
                && said.ends_with("the overnight stop, until the morning"),
            "{said}"
        );
        let (_config, bare) = paused(Some("2026-12-03T09:00:00-05:00"));
        assert!(
            bare.holds()
                && bare
                    .said("the hour")
                    .is_some_and(|s| s.ends_with("no reason given")),
            "a pause with no reason didn't hold: {bare:?}"
        );
    }

    #[test]
    fn no_file_or_a_moment_passed_pauses_nothing() {
        assert_eq!(paused(None).1, Pause::Off);
        let (_config, lifted) = paused_at(Some("2026-12-03T09:00:00-05:00\n"), 15 * 3600);
        assert_eq!(lifted, Pause::Off, "a pause held at its own moment");
        assert_eq!(lifted.said("the hour"), None, "a lifted pause was said");
    }

    /// A moment already past as it is written, a year or a month mistyped,
    /// is said, so the journal shows the pause meant and not kept.
    #[test]
    fn a_pause_past_when_it_was_written_is_unheeded_and_said() {
        for later in [0, 15 * 3600] {
            let (_config, pause) = paused_at(
                Some("2025-12-03T09:00:00-05:00\nthe overnight stop\n"),
                later,
            );
            assert!(
                !pause.holds()
                    && pause
                        .said("the hour")
                        .is_some_and(|s| s.contains("already past when it was written")),
                "a pause past as it was written wasn't said {later} s on: {pause:?}"
            );
        }
    }

    /// What isn't a plain file, as a pipe would be, pauses nothing and is
    /// said, rather than read and waited on.
    #[test]
    fn a_pause_that_isnt_a_plain_file_is_unheeded_and_said() {
        let config = tempfile::tempdir().expect("a config folder");
        std::fs::create_dir_all(config.path().join(PAUSED)).expect("a folder in its place");
        let pause = Pause::read(config.path(), WED_2_DEC_1800);
        assert!(
            pause
                .said("the hour")
                .is_some_and(|s| s.contains("isn't a plain file")),
            "a folder at the pause's path wasn't said: {pause:?}"
        );
    }

    /// A path that can't be looked at for a reason other than its absence,
    /// here a file where its folder should be, pauses nothing and is said.
    #[test]
    fn a_pause_whose_path_cant_be_looked_at_is_unheeded_and_said() {
        let config = tempfile::tempdir().expect("a config folder");
        std::fs::write(config.path().join("cadence"), "").expect("a file in its folder's place");
        let pause = Pause::read(config.path(), WED_2_DEC_1800);
        assert!(
            pause
                .said("the hour")
                .is_some_and(|s| s.contains("can't be read")),
            "a pause path that can't be looked at wasn't said: {pause:?}"
        );
    }

    /// Only its start is read, so a file without end can't hold the tick.
    #[test]
    fn only_a_pauses_start_is_read() {
        let config = tempfile::tempdir().expect("a config folder");
        let long = format!("2026-12-03T09:00:00-05:00\n{}", "x".repeat(10_000));
        write(config.path(), &long, WED_2_DEC_1800);
        let Pause::Until { why, .. } = Pause::read(config.path(), WED_2_DEC_1800) else {
            panic!("a long pause didn't hold");
        };
        assert!(
            why.len() < 4096,
            "the whole of a long pause was read: {} bytes",
            why.len()
        );
    }

    #[test]
    fn a_pause_unread_or_past_a_night_ahead_is_unheeded_and_said() {
        for (text, says) in [
            ("tomorrow at nine\nthe stop\n", "isn't a moment"),
            ("2026-12-03T09:00:00\nno offset\n", "isn't a moment"),
            (
                "2026-12-04T09:00:00-05:00\na day and a night\n",
                "further than a night",
            ),
            ("", "isn't a moment"),
        ] {
            let (_config, pause) = paused(Some(text));
            assert!(!pause.holds(), "{text:?} paused the hour");
            let said = pause.said("the hour").unwrap_or_default();
            assert!(
                said.starts_with("cadence: the hour runs, as no pause holds: ")
                    && said.contains(says),
                "{text:?} said {said:?}"
            );
        }
        let (_config, edge) = paused(Some("2026-12-03T10:00:00-05:00\n"));
        assert!(edge.holds(), "a pause exactly a night ahead wasn't held");
    }

    /// A file dated after now, from a clock running fast or a copy keeping
    /// its time, can't say how far ahead it was written, so a moment a
    /// night ahead of now in it pauses nothing.
    #[test]
    fn a_pause_dated_after_now_is_unheeded() {
        let config = tempfile::tempdir().expect("a config folder");
        write(
            config.path(),
            "2026-12-03T09:00:00-05:00\n",
            WED_2_DEC_1800 + 6 * 3600,
        );
        let pause = Pause::read(config.path(), WED_2_DEC_1800 + 3600);
        assert!(
            !pause.holds()
                && pause
                    .said("the hour")
                    .is_some_and(|s| s.contains("is dated after now")),
            "a pause dated after now held: {pause:?}"
        );
        // Written while a tick runs, a little after the moment it began.
        let config = tempfile::tempdir().expect("a config folder");
        write(
            config.path(),
            "2026-12-03T09:00:00-05:00\n",
            WED_2_DEC_1800 + 300,
        );
        let pause = Pause::read(config.path(), WED_2_DEC_1800);
        assert!(
            pause.holds(),
            "a pause written during the tick didn't hold: {pause:?}"
        );
    }

    /// A moment mistyped a day on, written on the evening of 2 December,
    /// is still refused the next evening, once it lies within a night of
    /// now, rather than silencing a night nobody asked for.
    #[test]
    fn a_pause_refused_as_too_far_stays_refused_as_its_moment_nears() {
        let typo = "2026-12-04T09:00:00-05:00\nmeant the 3rd\n";
        for later in [0, 15 * 3600, 30 * 3600] {
            let (_config, pause) = paused_at(Some(typo), later);
            assert!(
                !pause.holds()
                    && pause
                        .said("the hour")
                        .is_some_and(|s| s.contains("further than a night")),
                "a far pause held {later} s after it was written: {pause:?}"
            );
        }
    }
}
