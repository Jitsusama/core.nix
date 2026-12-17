//! When a session's process started, as its record says, and whether
//! it lives or runs still, apart from `src/workspaces.rs` so that
//! stays under 800 lines.

use crate::activity::Process;
use crate::snapshots::Boot;
use serde::Deserialize;

/// When a session's record says its process started: in clock ticks
/// since boot, as Linux keeps it, or in wall seconds, as the second a
/// Mac's record notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Began {
    Ticks(u64),
    Wall(f64),
}

/// A session's process: its pid, the boot it ran in, and when it started,
/// in clock ticks since boot, as `/proc/<pid>/stat` gives it. Records from
/// before the harness kept the ticks have none.
#[derive(Deserialize)]
pub(super) struct Started {
    pid: u32,
    #[serde(rename = "bootToken")]
    boot: Option<String>,
    #[serde(rename = "startTicks")]
    ticks: Option<u64>,
    /// When it started, to the second in local time, as a Mac's ps gives
    /// it: `Sun Nov 15 17:43:08 2026`.
    #[serde(rename = "startToken")]
    token: Option<String>,
}

impl Started {
    /// Whether the process lives in the boot `boot` as the one its
    /// record says started, which `alive` says of a pid and its start:
    /// by its ticks where the record keeps them, else by the second it
    /// noted, as `runs` reads one. Read by its boot alone, a record
    /// that keeps no ticks would live until the next boot whether its
    /// process ended or not, and one that names no boot, as a Mac's
    /// may, never would. So another boot's process is no live one's,
    /// and one that names no boot is judged by its start. One of this
    /// boot that says no start can't be ruled out, so lives; one that
    /// says neither says nothing to live by.
    pub(super) fn lives(&self, boot: &str, alive: impl Fn(u32, Began) -> bool) -> bool {
        if self.boot.as_deref().is_some_and(|kept| kept != boot) {
            return false;
        }
        let noted = || self.token.as_deref().and_then(lstart).map(Began::Wall);
        match self.ticks.map(Began::Ticks).or_else(noted) {
            Some(began) => alive(self.pid, began),
            None => self.boot.is_some(),
        }
    }

    /// Whether the process runs as the one that started then: by its
    /// start ticks where the record keeps them, as on Linux, else by the
    /// second it noted, as on a Mac. One that can't be read can't be ruled
    /// out, so runs, as does a record that says neither.
    pub(super) fn runs(&self, processes: &[Process], boot: &Boot) -> bool {
        let noted = self.token.as_deref().and_then(lstart);
        processes
            .iter()
            .filter(|process| process.pid == self.pid)
            .any(|process| {
                !process.readable
                    || match (self.ticks, noted) {
                        (Some(ticks), _) => process.start_ticks == ticks,
                        (None, Some(noted)) => {
                            let since =
                                boot.wall + crate::units::float(process.start_ticks) / boot.ticks;
                            // The note drops the fraction of its second.
                            (-1.0..2.0).contains(&(since - noted))
                        }
                        (None, None) => true,
                    }
            })
    }
}

/// The wall seconds of a local time as `ps -o lstart` gives it.
fn lstart(token: &str) -> Option<f64> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let [_, month, day, time, year] = token.split_whitespace().collect::<Vec<_>>()[..] else {
        return None;
    };
    let month = MONTHS.iter().position(|name| *name == month)?;
    let mut time = time.split(':').map(str::parse::<i32>);
    let (Some(Ok(hour)), Some(Ok(minute)), Some(Ok(second)), None) =
        (time.next(), time.next(), time.next(), time.next())
    else {
        return None;
    };
    let month = i32::try_from(month).ok()? + 1;
    crate::clock::local([
        year.parse().ok()?,
        month,
        day.parse().ok()?,
        hour,
        minute,
        second,
    ])
}
