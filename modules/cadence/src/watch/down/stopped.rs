//! Machines stopped on purpose, which a node reads unreachable as it reads
//! one lost: on 1 December a cloud machine stopped at 09:51 with its work
//! done was told to Joel as down while busy (WCJQSG 332d33f1), since its
//! node lists a stopped machine, an unlinked one and a lost one alike.
//!
//! Whatever stops a machine says so in `stopped/` in cadence's folder, a
//! file named for the machine as its node lists it, holding the time of the
//! stop in seconds since the epoch. A machine read down that was stopped
//! since it last read ready reads unread, so it's never told down, and once
//! it reads ready again the stop no longer speaks for it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::{READ_GAP, Reading, Seen, Told};

/// The folder in cadence's own where stops are said.
const FOLDER: &str = "stopped";

/// When each machine said stopped in `folder` was stopped; none for a file
/// whose time doesn't read.
#[must_use]
pub fn read(folder: &Path) -> BTreeMap<String, i64> {
    let Ok(entries) = fs::read_dir(folder.join(FOLDER)) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let machine = entry.file_name().into_string().ok()?;
            // One gone since it was listed, or unreadable, says no stop: the
            // machine is told as any is, which a lost one should be.
            let at = fs::read_to_string(entry.path()).ok()?.trim().parse().ok()?;
            Some((machine, at))
        })
        .collect()
}

/// Reads as unread each machine of `seen` read down that `stops` says was
/// stopped since it last read ready, as `told` keeps it, and no later than
/// `now`. A node may read a machine ready for a tick or two after it's
/// stopped, until its link times out, so a stop counts back to `READ_GAP`
/// before that reading: one started again and lost within that is quiet
/// too, where a stop long before its last ready reading says nothing.
pub fn quiet(seen: &mut [Seen], stops: &BTreeMap<String, i64>, told: &Told, now: i64) {
    for one in seen.iter_mut().filter(|one| one.reading == Reading::Down) {
        let Some(&at) = stops.get(&one.machine) else {
            continue;
        };
        let ready = told
            .machines
            .get(&one.machine)
            .and_then(|spell| spell.ready_at);
        if at <= now && ready.is_none_or(|ready| at + READ_GAP >= ready) {
            one.reading = Reading::Unread;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Tell, due, tell};
    use super::*;

    const NOW: i64 = 1_795_200_000;

    fn yonder(reading: Reading) -> Seen {
        Seen {
            machine: "yonder".into(),
            realm: "work".into(),
            reading,
            working: Some(true),
            battery: Some(false),
            heard: Some(NOW),
        }
    }

    /// What's told over half an hour of `yonder` read down after reading
    /// ready and busy at `NOW`, with `stops` said, each tick told as a
    /// tick tells it.
    fn told_down(stops: &BTreeMap<String, i64>) -> usize {
        let work = vec!["work".to_owned()];
        let step = |seen: &[Seen], told: &mut Told, now| -> Vec<Tell> {
            let tells = due(seen, &work, &work, told, now, true);
            let sent: Result<(), ()> =
                tell(&tells, told, "ORCH", |_| None, |_| Some(7), |_, _| Ok(()));
            assert_eq!(sent, Ok(()), "a send that couldn't fail failed");
            tells
        };
        let mut told = Told::default();
        let mut tells = step(&[yonder(Reading::Ready)], &mut told, NOW).len();
        for minutes in (5..=30).step_by(5) {
            let now = NOW + minutes * 60;
            let mut seen = [yonder(Reading::Down)];
            quiet(&mut seen, stops, &told, now);
            tells += step(&seen, &mut told, now).len();
        }
        tells
    }

    fn stopped_at(at: i64) -> BTreeMap<String, i64> {
        BTreeMap::from([("yonder".to_owned(), at)])
    }

    #[test]
    fn a_busy_machine_stopped_on_purpose_is_never_told_down() {
        assert_eq!(
            told_down(&BTreeMap::new()),
            1,
            "a lost busy machine wasn't told"
        );
        assert_eq!(
            told_down(&stopped_at(NOW + 60)),
            0,
            "a machine stopped after it last read ready was told down"
        );
        // Stopped a minute before its node last read it ready.
        assert_eq!(
            told_down(&stopped_at(NOW - 60)),
            0,
            "a machine read ready a moment after its stop was told down"
        );
    }

    #[test]
    fn a_stop_before_its_last_ready_reading_or_yet_to_come_says_nothing() {
        assert_eq!(
            told_down(&stopped_at(NOW - READ_GAP - 60)),
            1,
            "a machine started again after its stop and lost wasn't told"
        );
        assert_eq!(
            told_down(&stopped_at(NOW + 3_600)),
            1,
            "a stop said for later quieted a machine lost now"
        );
    }

    #[test]
    fn stops_are_read_by_machine_and_a_time_that_doesnt_read_is_none() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join(FOLDER);
        fs::create_dir(&folder).expect("its stops folder");
        fs::write(folder.join("yonder"), "1796136679\n").expect("a stop");
        fs::write(folder.join("far"), "soon").expect("a stop unread");
        assert_eq!(read(root.path()), stopped_at(1_796_136_679));
        assert!(
            read(&root.path().join("none")).is_empty(),
            "a folder with no stops read some"
        );
    }
}
