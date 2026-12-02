//! Machines stopped on purpose, which a node reads unreachable as it reads
//! one lost: on 1 December a cloud machine stopped at 09:51 with its work
//! done was told to Joel as down while busy (WCJQSG 332d33f1), since its
//! node lists a stopped machine, an unlinked one and a lost one alike.
//!
//! Whatever stops a machine says so in `stopped/` in cadence's folder, a
//! file named for the machine as its node lists it, holding the time of the
//! stop in seconds since the epoch. A machine read down that was stopped
//! since it last read ready reads unread, so it's never told down, and once
//! it reads ready again the stop no longer speaks for it. The journal says
//! each such quiet once a spell, and `down.json` keeps the stop, so a stop
//! said wrongly is seen.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::{READ_GAP, Reading, Seen, Told};

/// The folder in cadence's own where stops are said.
const FOLDER: &str = "stopped";

/// The most a file saying a stop holds: a time in seconds and a line end
/// take a dozen, so anything longer is no stop.
const LONGEST: u64 = 64;

/// When each machine said stopped in `folder` was stopped; none for a file
/// whose time doesn't read, or for anything but a small plain file, as a
/// pipe or a device would hold the tick reading it.
#[must_use]
pub fn read(folder: &Path) -> BTreeMap<String, i64> {
    let Ok(entries) = fs::read_dir(folder.join(FOLDER)) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let machine = entry.file_name().into_string().ok()?;
            let path = entry.path();
            // One gone since it was listed says no stop: the machine is
            // told as any is, which a lost one should be.
            let kind = fs::metadata(&path).ok()?;
            if !kind.is_file() || kind.len() > LONGEST {
                return None;
            }
            // Likewise one that can't be read, or holds no time.
            let at = fs::read_to_string(&path).ok()?.trim().parse().ok()?;
            Some((machine, at))
        })
        .collect()
}

/// Reads as unread each machine of `seen` read down that `stops` says was
/// stopped since it last read ready, as `told` keeps it, and no later than
/// `now`, keeping its stop in `told`; with the journal's word for each
/// newly quiet. A node may read a machine ready for a tick or two after
/// it's stopped, until its link times out, so a stop counts back to
/// `READ_GAP` before that reading: one started again and lost within that
/// is quiet too, where a stop long before its last ready reading says
/// nothing.
pub fn quiet(
    seen: &mut [Seen],
    stops: &BTreeMap<String, i64>,
    told: &mut Told,
    now: i64,
) -> Vec<String> {
    let mut said = Vec::new();
    for one in seen.iter_mut().filter(|one| one.reading == Reading::Down) {
        let Some(&at) = stops.get(&one.machine) else {
            continue;
        };
        let spell = told.machines.entry(one.machine.clone()).or_default();
        let since_ready = spell.ready_at.is_none_or(|ready| at + READ_GAP >= ready);
        if at > now || !since_ready {
            continue;
        }
        one.reading = Reading::Unread;
        if spell.stopped_at != Some(at) {
            spell.stopped_at = Some(at);
            said.push(format!(
                "{} reads down but isn't told, as its file in {FOLDER}/ says it was stopped \
                 on purpose at {at}, since it last read ready",
                one.machine
            ));
        }
    }
    said
}

#[cfg(test)]
mod tests {
    use super::super::{Tell, tell, watched};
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
            held: None,
        }
    }

    /// What's told, and what the journal says, of `yonder` read ready and
    /// busy at each of `ready` and then down every five minutes for half an
    /// hour, with `stops` said, each tick watched and told as a tick does;
    /// with its spells after.
    fn told_down(stops: &BTreeMap<String, i64>, ready: &[i64]) -> (usize, Vec<String>, Told) {
        let work = vec!["work".to_owned()];
        let mut told = Told::default();
        let mut lines = Vec::new();
        let mut tells = 0;
        let mut step = |reading, told: &mut Told, now| {
            let (due, said): (Vec<Tell>, _) =
                watched(&[yonder(reading)], stops, &work, &work, told, now, true);
            let sent: Result<(), ()> =
                tell(&due, told, "ORCH", |_| None, |_| Some(7), |_, _| Ok(()));
            assert_eq!(sent, Ok(()), "a send that couldn't fail failed");
            tells += due.len();
            lines.extend(said);
        };
        for &at in ready {
            step(Reading::Ready, &mut told, at);
        }
        let last = ready.last().copied().unwrap_or(NOW);
        for minutes in (5..=30).step_by(5) {
            step(Reading::Down, &mut told, last + minutes * 60);
        }
        (tells, lines, told)
    }

    fn stopped_at(at: i64) -> BTreeMap<String, i64> {
        BTreeMap::from([("yonder".to_owned(), at)])
    }

    fn told_after(at: i64) -> usize {
        told_down(&stopped_at(at), &[NOW]).0
    }

    #[test]
    fn a_busy_machine_stopped_on_purpose_is_never_told_down() {
        assert_eq!(
            told_down(&BTreeMap::new(), &[NOW]).0,
            1,
            "a lost busy machine wasn't told"
        );
        assert_eq!(
            told_after(NOW + 60),
            0,
            "a machine stopped after it last read ready was told down"
        );
        assert_eq!(
            told_after(NOW - READ_GAP),
            0,
            "a machine read ready while its link timed out after its stop was told down"
        );
        // Read down from five minutes on, it's ripe at fifteen, the tick
        // its stop is said for.
        assert_eq!(
            told_after(NOW + 900),
            0,
            "a machine stopped the moment it would be told was told down"
        );
    }

    #[test]
    fn a_stop_long_before_its_last_ready_reading_or_yet_to_come_says_nothing() {
        assert_eq!(
            told_after(NOW - READ_GAP - 1),
            1,
            "a stop before its machine's link could time out quieted it"
        );
        assert_eq!(
            told_after(NOW + 901),
            1,
            "a stop said for after the tick it's told quieted a machine lost then"
        );
    }

    #[test]
    fn a_machine_started_again_after_its_stop_and_lost_is_told() {
        let stop = NOW - 3_600;
        let stops = stopped_at(stop);
        let work = vec!["work".to_owned()];
        let mut told = Told::default();
        let tick = |reading, told: &mut Told, now| {
            let due = watched(&[yonder(reading)], &stops, &work, &work, told, now, true).0;
            let sent: Result<(), ()> =
                tell(&due, told, "ORCH", |_| None, |_| Some(7), |_, _| Ok(()));
            assert_eq!(sent, Ok(()), "a send that couldn't fail failed");
            due
        };
        tick(Reading::Ready, &mut told, stop - 60);
        for minutes in [5, 10, 15] {
            tick(Reading::Down, &mut told, stop + minutes * 60);
        }
        assert_eq!(
            told.machines["yonder"].stopped_at,
            Some(stop),
            "a machine down after its stop wasn't kept quiet by it"
        );
        for minutes in (20..=60).step_by(10) {
            tick(Reading::Ready, &mut told, stop + minutes * 60);
        }
        let tells: usize = (5..=30)
            .step_by(5)
            .map(|minutes| tick(Reading::Down, &mut told, NOW + minutes * 60).len())
            .sum();
        assert_eq!(
            tells, 1,
            "a machine quiet after its stop, up again, then lost wasn't told"
        );
    }

    #[test]
    fn a_stop_speaks_only_for_its_own_machine() {
        let far = BTreeMap::from([("far".to_owned(), NOW + 60)]);
        assert_eq!(
            told_down(&far, &[NOW]).0,
            1,
            "another machine's stop quieted a lost busy one"
        );
    }

    #[test]
    fn a_quiet_stop_is_said_once_and_kept_until_it_reads_ready() {
        let (_, lines, mut told) = told_down(&stopped_at(NOW + 60), &[NOW]);
        assert_eq!(
            lines.len(),
            1,
            "a quiet stop wasn't said once a spell: {lines:?}"
        );
        assert!(
            lines[0].starts_with("yonder reads down but isn't told"),
            "the journal didn't name the machine quieted: {lines:?}"
        );
        assert_eq!(
            told.machines["yonder"].stopped_at,
            Some(NOW + 60),
            "the stop that quieted a machine wasn't kept"
        );
        // Its stop is still said, as a stop's file outlives it.
        let work = vec!["work".to_owned()];
        watched(
            &[yonder(Reading::Ready)],
            &stopped_at(NOW + 60),
            &work,
            &work,
            &mut told,
            NOW + 3_600,
            true,
        );
        assert_eq!(
            told.machines["yonder"].stopped_at, None,
            "a machine ready again kept the stop that quieted it"
        );
    }

    #[test]
    fn stops_are_read_by_machine_and_only_a_small_plain_file_says_one() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let folder = root.path().join(FOLDER);
        fs::create_dir(&folder).expect("its stops folder");
        fs::write(folder.join("yonder"), "1796136679\n").expect("a stop");
        fs::write(folder.join("far"), "soon").expect("a stop unread");
        fs::write(folder.join("blank"), "").expect("a stop empty");
        let long = format!("{:>65}", 1_796_136_679);
        fs::write(folder.join("long"), long).expect("a stop too long");
        fs::create_dir(folder.join("within")).expect("a folder in the stops");
        let piped = folder.join("piped");
        let made = std::process::Command::new("mkfifo")
            .arg(&piped)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe");
        // A time fed down the pipe, so a read of it says a stop rather than
        // hangs; with none reading, the writer waits until the run ends.
        std::thread::spawn(move || fs::write(piped, "1796136679\n"));
        assert_eq!(
            read(root.path()),
            stopped_at(1_796_136_679),
            "stops read other than the one small plain file holding a time"
        );
        assert!(
            read(&root.path().join("none")).is_empty(),
            "a folder with no stops read some"
        );
    }
}
