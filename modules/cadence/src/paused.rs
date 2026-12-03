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
//! hour's journal. A pause is honoured up to [`AT_MOST`] ahead, a night's
//! length: one further off, or a first line that isn't a moment, is no
//! pause, so a mistyped date can't silence the hour for good, and the
//! hour says so in its journal and runs.

use std::io::ErrorKind;
use std::path::Path;

use jiff::Timestamp;

/// The pause's file, under the account's config folder.
pub const PAUSED: &str = "cadence/paused";

/// How far ahead a pause is honoured, in seconds: from the evening's stop
/// at 18:00 to 09:00, with an hour to spare.
pub const AT_MOST: i64 = 16 * 3600;

/// What the pause's file says at a moment.
#[derive(Debug, PartialEq, Eq)]
pub enum Pause {
    /// No file, or one naming a moment passed: nothing is paused.
    Off,
    /// Paused until `until`, in seconds, for `why`.
    Until { until: i64, why: String },
    /// A file that pauses nothing, saying why, so the hour's journal shows
    /// a pause someone meant and cadence didn't honour.
    Unheeded(String),
}

impl Pause {
    /// The pause `config_home` holds at `now`, in seconds.
    #[must_use]
    pub fn read(config_home: &Path, now: i64) -> Self {
        let at = config_home.join(PAUSED);
        let text = match std::fs::read_to_string(&at) {
            Ok(text) => text,
            Err(err) if err.kind() == ErrorKind::NotFound => return Self::Off,
            Err(err) => {
                return Self::Unheeded(format!("{} can't be read: {err}", at.display()));
            }
        };
        let (first, why) = text.split_once('\n').unwrap_or((text.as_str(), ""));
        let Ok(until) = first.trim().parse::<Timestamp>() else {
            return Self::Unheeded(format!(
                "{}'s first line, {:?}, isn't a moment with its offset, as \
                 2026-12-03T09:00:00-05:00",
                at.display(),
                first.trim()
            ));
        };
        let until = until.as_second();
        if until <= now {
            Self::Off
        } else if until - now > AT_MOST {
            Self::Unheeded(format!(
                "{} pauses until {first}, over {} hours ahead, further than a night",
                at.display(),
                AT_MOST / 3600
            ))
        } else {
            Self::Until {
                until,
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
            Self::Until { until, why } => {
                let at = Timestamp::from_second(*until)
                    .map_or_else(|_| until.to_string(), |t| t.to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 18:00 on Wednesday 2 December 2026 in Toronto, in seconds.
    const WED_2_DEC_1800: i64 = 1_796_252_400;

    fn paused(text: Option<&str>) -> (tempfile::TempDir, Pause) {
        let config = tempfile::tempdir().expect("a config folder");
        if let Some(text) = text {
            std::fs::create_dir_all(config.path().join("cadence")).expect("cadence's folder");
            std::fs::write(config.path().join(PAUSED), text).expect("the pause");
        }
        let pause = Pause::read(config.path(), WED_2_DEC_1800);
        (config, pause)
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
                why: "the overnight stop, until the morning".into()
            }
        );
        assert!(pause.holds(), "a pause until the morning didn't hold");
        let said = pause.said("the hour").unwrap_or_default();
        assert!(
            said.contains("the hour paused until 2026-12-03T14:00:00Z")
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
        let (_config, passed) = paused(Some("2026-12-02T17:59:00-05:00\nlast night's\n"));
        assert_eq!(passed, Pause::Off, "a pause past its moment held");
        assert_eq!(passed.said("the hour"), None);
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
}
