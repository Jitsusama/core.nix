//! The access points each card's chooser found worse, kept past a restart
//! of wifid, so a point found worse again after a switch restarts it is
//! kept off twice as long, as it would have been with no restart
//! (`choose::SPURNED_MOST`). Held in the chooser alone, they were
//! forgotten at each restart: from 25 to 29 Nov 2026 wifid restarted 25
//! times, and a radio holding call video for seconds, kept off one hour,
//! then two, then four within one run, was kept off an hour again at each
//! of seven tries that followed a restart.
//!
//! They're kept as the warnings are (warned.rs): in wifid's runtime
//! folder, which outlives a restart but not a boot, so a file from before
//! a boot is never there to be read; each time on the boot clock, which
//! the folder never outlives, in milliseconds since the machine started,
//! as an `Instant` means nothing to the next wifid; and written whole or
//! not at all, readable by wifid alone. Only a trusted network's points
//! are kept, as only its figures are (learn.rs): which access points a
//! machine was near, and when, would say where it has been (seen.rs).
//! Another's stay with the chooser and go with it.
//!
//! A file that can't be read, or isn't as wifid keeps it, is said and read
//! as none, as a point forgotten is only tried again sooner, as it was
//! before any were kept; the next point found worse or forgotten writes
//! the file whole again. Each card's chooser takes its points in once, as
//! it's first made: one made again for a card that went and came back
//! starts afresh, as a chooser always did.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::time::Duration;

use crate::boot::Instant;
use crate::choose::{self, Chooser, FoundWorse};
use crate::moves;
use crate::warned::{self, Unkept};

/// The file in wifid's runtime folder the points found worse are kept in.
/// It was `found-worse` until video was weighed during a call alone
/// (measure.rs): on 30 Nov 2026 a 5 GHz radio and a 2.4 GHz one were
/// found worse by their video alone, no call on, and kept off for two
/// hours and one, which that file would carry past the restart bringing
/// the change in, and double on the next try. It was
/// `found-worse-video-in-calls` until video went unweighed, call or none
/// (measure.rs), as a point found worse by a call's video alone would be
/// kept off as long past the restart bringing that in.
pub const FILE: &str = "found-worse-best-effort";

/// The files the points found worse were kept in before, let go of as
/// wifid starts, with any write of them cut short, as the next boot would.
const BEFORE: [&str; 2] = ["found-worse", "found-worse-video-in-calls"];

/// Lets go of the points found worse kept before in wifid's runtime
/// folder, and of any write of them cut short; each is tried whatever the
/// others do, and the first error said.
pub fn let_go_of_before(folder: &Path) -> io::Result<()> {
    BEFORE
        .map(|before| folder.join(before))
        .map(|before| [before.with_extension("partial"), before].map(fs::remove_file))
        .into_iter()
        .flatten()
        .find(|removed| {
            removed
                .as_ref()
                .is_err_and(|error| error.kind() != io::ErrorKind::NotFound)
        })
        .unwrap_or(Ok(()))
}

/// A point found worse, as kept: how many times running, until when its
/// last keep-off lasts, and until when that holds against a failing link,
/// in milliseconds on the boot clock, and the point its trial left.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct Kept {
    times: u32,
    until: u64,
    firm: u64,
    from: Option<String>,
}

/// Each card's points found worse, by the card's name, then the point's
/// address.
type Cards = BTreeMap<String, BTreeMap<String, Kept>>;

/// The points found worse on a trusted network, kept in a file.
pub struct Worse {
    file: PathBuf,
    kept: Cards,
    /// The cards whose chooser has taken in what was kept for it.
    taken: HashSet<String>,
}

/// What a chooser took in, for the journal: each point it keeps off or
/// counts as found worse, and each it forgot as no wifid would have kept
/// it so.
#[derive(Debug, Default, PartialEq)]
pub struct Taken {
    pub kept: Vec<String>,
    pub forgotten: Vec<String>,
}

impl Worse {
    /// The points found worse kept in this file, and, where it couldn't be
    /// read or isn't as wifid keeps it, what was forgotten, for the
    /// journal. No file says nothing, as no point was found worse since
    /// the boot.
    pub fn kept_in(file: &Path) -> (Worse, Option<String>) {
        let (kept, forgotten) = match warned::kept_in_file::<Cards>(file) {
            Ok(kept) => (kept, None),
            Err(unkept) => (Cards::new(), Some(forgotten(&unkept))),
        };
        let worse = Worse {
            file: file.to_path_buf(),
            kept,
            taken: HashSet::new(),
        };
        (worse, forgotten)
    }

    /// Has the chooser of `card`, first made, take in the points that card
    /// found worse before wifid restarted, `now` on the boot clock, and
    /// says each, once a card. One whose times reach past any keep-off
    /// wasn't kept by wifid, so is forgotten and said.
    pub fn take_in(&mut self, card: &str, chooser: &mut Chooser, now: Instant) -> Taken {
        let mut taken = Taken::default();
        if !self.taken.insert(card.to_owned()) {
            return taken;
        }
        let Some(points) = self.kept.get(card) else {
            return taken;
        };
        let mut found = Vec::new();
        for (point, kept) in points {
            match found_worse(point, kept, now) {
                Some(worse) => found.push(worse),
                None => taken.forgotten.push(format!(
                    "forgets that {card} found {point} worse, as its keep-off would outlast any; \
                     {card} tries it as though never found worse"
                )),
            }
        }
        let times: Vec<(String, u32)> = found
            .iter()
            .filter(|found| now < found.until + choose::SPURNED_MOST)
            .map(|found| (found.point.clone(), found.times))
            .collect();
        chooser.took_in(found, now);
        for (point, times) in times {
            taken.kept.push(said(card, chooser, (&point, times), now));
        }
        taken
    }

    /// Keeps what the chooser of `card` found worse on a trusted network,
    /// where that changed since it was last kept, in place of what was
    /// kept for the card before, and writes the file where that differs
    /// from what it holds.
    pub fn keep(&mut self, card: &str, chooser: &mut Chooser) -> io::Result<()> {
        let Some(found) = chooser.found_worse() else {
            return Ok(());
        };
        let points: BTreeMap<String, Kept> = found
            .into_iter()
            .map(|found| {
                let kept = Kept {
                    times: found.times,
                    until: millis(found.until),
                    firm: millis(found.firm),
                    from: found.from,
                };
                (found.point, kept)
            })
            .collect();
        if self
            .kept
            .get(card)
            .map_or(points.is_empty(), |kept| *kept == points)
        {
            return Ok(());
        }
        if points.is_empty() {
            self.kept.remove(card);
        } else {
            self.kept.insert(card.to_owned(), points);
        }
        warned::keep_whole(&self.file, &self.kept)
    }
}

/// What the journal says of a file whose points weren't read back.
fn forgotten(unkept: &Unkept) -> String {
    format!(
        "forgets the access points found worse before it restarted, as {unkept}; each is tried \
         as though never found worse, and the file is written again once one is"
    )
}

/// A point found worse as kept, as the chooser keeps it, `now` on the boot
/// clock, or none where its times reach past any keep-off from now, as no
/// wifid would have kept them.
fn found_worse(point: &str, kept: &Kept, now: Instant) -> Option<FoundWorse> {
    let most = millis(now).saturating_add(millis_of(choose::SPURNED_MOST));
    if kept.until > most || kept.firm > most {
        return None;
    }
    Some(FoundWorse {
        point: point.to_owned(),
        times: kept.times,
        until: instant(kept.until, now)?,
        firm: instant(kept.firm, now)?,
        from: kept.from.clone(),
    })
}

/// What the journal says of a point a chooser took in: how long it keeps
/// it off, or, its keep-off over, how long it would should the point be
/// found worse again.
fn said(card: &str, chooser: &Chooser, (point, times): (&str, u32), now: Instant) -> String {
    if let Some(left) = chooser.kept_for(point, now) {
        return format!(
            "{card} keeps off {point} for {}, as found worse before wifid restarted",
            moves::how_long(left)
        );
    }
    let next = chooser.kept_off_next(point, now);
    let running = if times == 1 {
        "once".to_owned()
    } else {
        format!("{times} times running")
    };
    format!(
        "{card} keeps off {point} for {} if it's found worse again, as found worse {running} \
         before wifid restarted",
        moves::how_long(next)
    )
}

/// An instant in milliseconds on the boot clock, as kept, rounded up, as
/// a keep-off lasts until it has none left.
fn millis(at: Instant) -> u64 {
    u64::try_from(at.since_boot().as_nanos().div_ceil(1_000_000)).unwrap_or(u64::MAX)
}

/// A duration in whole milliseconds, as many as a `u64` holds.
fn millis_of(lasts: Duration) -> u64 {
    u64::try_from(lasts.as_millis()).unwrap_or(u64::MAX)
}

/// The instant a time kept in milliseconds on the boot clock falls on,
/// `now` being on the same clock.
fn instant(kept: u64, now: Instant) -> Option<Instant> {
    let boot = now.checked_sub(now.since_boot())?;
    Some(boot + Duration::from_millis(kept))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use crate::choose::tests::{DESK, HOUR, found_worse_twice, stood_on_ch52, tried_ch52_and_back};
    use crate::measure::Measured;

    const CARD: &str = "wlan2";

    /// A chooser on a network, trusted or not, whose card tried ch52 off
    /// the desk's 2.4 GHz radio and went back twice, each try as the last
    /// keep-off ended, and when it went back the second time.
    fn found_worse_twice_on(trusted: bool, start: Instant) -> (Chooser, Instant) {
        let mut chooser = Chooser::default();
        chooser.on_network("home", trusted);
        let first = tried_ch52_and_back(&mut chooser, start);
        let ended = chooser.kept_for(DESK, first).unwrap_or_default();
        let second = tried_ch52_and_back(&mut chooser, first + ended);
        (chooser, second)
    }

    #[test]
    fn the_points_found_worse_before_are_let_go_of_with_any_write_cut_short() {
        let folder = tempfile::tempdir().expect("a folder");
        let before = [
            "found-worse",
            "found-worse.partial",
            "found-worse-video-in-calls",
            "found-worse-video-in-calls.partial",
        ];
        for file in before.into_iter().chain([FILE]) {
            std::fs::write(folder.path().join(file), "{}").expect("written");
        }
        let_go_of_before(folder.path()).expect("let go of");
        for file in before {
            assert!(!folder.path().join(file).exists(), "{file} is gone");
        }
        assert!(
            folder.path().join(FILE).exists(),
            "the points kept now stay"
        );
        let_go_of_before(folder.path()).expect("nothing left to let go of is no error");
    }

    #[test]
    fn a_point_found_worse_twice_before_a_restart_is_kept_off_4_hours_the_third_time() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, second) = found_worse_twice_on(true, Instant::now());
        let (mut worse, _) = Worse::kept_in(&file);
        worse.keep(CARD, &mut chooser).expect("kept");

        // wifid restarts an hour into the two-hour keep-off.
        let restarted = second + HOUR;
        let (mut again, forgotten) = Worse::kept_in(&file);
        let mut fresh = Chooser::default();
        let taken = again.take_in(CARD, &mut fresh, restarted);
        fresh.on_network("home", true);
        let ended = restarted + HOUR + Duration::from_secs(1);
        let third = tried_ch52_and_back(&mut fresh, ended);

        assert!(
            forgotten.is_none() && taken.forgotten.is_empty(),
            "a file wifid wrote was said forgotten: {forgotten:?}, {taken:?}"
        );
        assert_eq!(
            taken.kept,
            vec![format!(
                "{CARD} keeps off {DESK} for 60 minutes, as found worse before wifid restarted"
            )],
            "the keep-off taken in wasn't said with the time it has left"
        );
        assert_eq!(
            fresh.kept_for(DESK, third),
            Some(HOUR * 4),
            "a point found worse twice before a restart wasn't kept off 4 h the third time"
        );
        assert_eq!(
            fs::metadata(&file).expect("a file").permissions().mode() & 0o777,
            0o600,
            "the points a card found worse were readable past wifid"
        );
    }

    #[test]
    fn a_point_whose_keep_off_ended_before_a_restart_still_counts_as_found_worse() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, second) = found_worse_twice_on(true, Instant::now());
        let (mut worse, _) = Worse::kept_in(&file);
        worse.keep(CARD, &mut chooser).expect("kept");

        let restarted = second + HOUR * 3;
        let mut fresh = Chooser::default();
        let taken = Worse::kept_in(&file).0.take_in(CARD, &mut fresh, restarted);

        assert_eq!(
            taken.kept,
            vec![format!(
                "{CARD} keeps off {DESK} for 4 hours if it's found worse again, as found worse \
                 2 times running before wifid restarted"
            )],
            "a point counted as found worse, its keep-off over, wasn't said so"
        );
        assert!(
            fresh.kept_for(DESK, restarted).is_none(),
            "a point whose keep-off ended before the restart was kept off after it"
        );
    }

    #[test]
    fn an_untrusted_network_s_points_found_worse_are_never_written() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, _) = found_worse_twice_on(false, Instant::now());
        let (mut worse, _) = Worse::kept_in(&file);

        worse.keep(CARD, &mut chooser).expect("kept");

        assert!(
            !file.exists(),
            "a point found worse on an untrusted network was written: {:?}",
            fs::read_to_string(&file)
        );
    }

    #[test]
    fn a_file_cut_short_or_not_json_reads_as_none_and_says_so() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, second) = found_worse_twice_on(true, Instant::now());
        let (mut worse, _) = Worse::kept_in(&file);
        worse.keep(CARD, &mut chooser).expect("kept");
        let whole = fs::read(&file).expect("a file");
        let half = whole.len() / 2;

        for kept in [&whole[..half], b"not as wifid keeps them".as_slice()] {
            fs::write(&file, kept).expect("a file");
            let (mut read, forgotten) = Worse::kept_in(&file);
            let mut fresh = Chooser::default();
            let taken = read.take_in(CARD, &mut fresh, second);

            assert!(
                forgotten
                    .as_deref()
                    .is_some_and(|forgotten| forgotten.starts_with(
                        "forgets the access points found worse before it restarted, as they aren't \
                     as it keeps them"
                    )),
                "a file not as wifid keeps it wasn't said forgotten: {forgotten:?}"
            );
            assert!(
                taken == Taken::default() && fresh.kept_for(DESK, second).is_none(),
                "a file not as wifid keeps it kept a point off: {taken:?}"
            );
        }
    }

    #[test]
    fn a_trial_that_stands_forgets_its_point_on_the_disk_too() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, second) = found_worse_twice_on(true, Instant::now());
        let (mut worse, _) = Worse::kept_in(&file);
        worse.keep(CARD, &mut chooser).expect("kept");

        let well = carried_well();
        let stood = stood_on_ch52(&mut chooser, second + HOUR * 2, &well, None);
        worse.keep(CARD, &mut chooser).expect("kept");
        let mut fresh = Chooser::default();
        let taken = Worse::kept_in(&file).0.take_in(CARD, &mut fresh, stood);

        assert!(
            taken.kept.is_empty(),
            "a point forgotten as its trial stood was taken in after a restart: {taken:?}"
        );
        assert!(
            !fs::read_to_string(&file).expect("a file").contains(DESK),
            "a point forgotten as its trial stood stayed on the disk"
        );
    }

    #[test]
    fn a_kept_point_past_any_keep_off_is_said_and_forgotten() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let now = Instant::now();
        let past = millis(now) + millis_of(choose::SPURNED_MOST) + 1;
        let kept = Cards::from([(
            CARD.to_owned(),
            BTreeMap::from([(
                DESK.to_owned(),
                Kept {
                    times: 3,
                    until: past,
                    firm: past,
                    from: None,
                },
            )]),
        )]);
        fs::write(&file, serde_json::to_vec(&kept).expect("json")).expect("a file");
        let mut fresh = Chooser::default();

        let taken = Worse::kept_in(&file).0.take_in(CARD, &mut fresh, now);

        assert_eq!(
            taken.forgotten,
            vec![format!(
                "forgets that {CARD} found {DESK} worse, as its keep-off would outlast any; \
                 {CARD} tries it as though never found worse"
            )],
            "a point kept past any keep-off wasn't said forgotten"
        );
        assert!(
            taken.kept.is_empty() && fresh.kept_for(DESK, now).is_none(),
            "a point kept past any keep-off was kept off: {taken:?}"
        );
    }

    #[test]
    fn a_card_takes_in_what_was_kept_for_it_once() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join(FILE);
        let (mut chooser, second) = found_worse_twice(Instant::now());
        chooser.on_network("home", true);
        // Found worse a third time on a trusted network, so kept.
        let third = tried_ch52_and_back(&mut chooser, second + HOUR * 2);
        let (mut worse, _) = Worse::kept_in(&file);
        worse.keep(CARD, &mut chooser).expect("kept");
        let (mut read, _) = Worse::kept_in(&file);

        let first = read.take_in(CARD, &mut Chooser::default(), third);
        let again = read.take_in(CARD, &mut Chooser::default(), third);

        assert!(
            first.kept.len() == 1 && again == Taken::default(),
            "a card's chooser didn't take in its points once alone: {first:?}, {again:?}"
        );
    }

    /// What ch52 carried on a trial that stood carrying well.
    fn carried_well() -> Measured {
        Measured {
            echoes: 120,
            p50: Some(Duration::from_millis(5)),
            p95: Some(Duration::from_millis(15)),
            lost: 0.0,
            retried: Some(1.0),
            failed: Some(0.0),
            signal: Some(-50),
            moving: Some(200),
            room: None,
        }
    }
}
