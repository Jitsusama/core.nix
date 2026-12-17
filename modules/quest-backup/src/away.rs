//! Since when this machine has watched Joel away, and whether it slept
//! since the last run, each kept in a file beside the backup's own
//! history.
//!
//! A long chain starts again once he has been away an hour, as at night
//! (chain/). rhythm's last minute of him says how long ago he was last
//! seen, by the clock on the wall, and a machine asleep sees nothing: a
//! night with the lid shut reads as eight hours away, and the run at
//! waking would seal the machine's whole history as he sits down. Then it
//! waits for him to leave again, with every hour's bundle behind it
//! (publish/).
//!
//! So an hour away is an hour the machine was awake to watch. The first
//! run that finds him away notes how long the machine had been awake, by
//! a clock that stands still while it sleeps, and a later run counts from
//! there. A run that finds him there forgets the note, a call counting
//! as him there, and one that finds the machine slept or started again
//! since, or rhythm having seen him since, notes afresh; so does the first
//! for a chain that has only now grown long, since nothing is kept for a
//! short one. He had already been away `within` at the first of them, so
//! the machine need only have watched the rest of the hour, and the run
//! that notes never calls the hour watched, however long `within` is.
//!
//! The pieces of a bundle already waiting go up once he is away now, with
//! no hour to watch, and the run at waking would read him away as well:
//! no mark until his first key, and minutes a night old. So every run
//! notes how long the machine has slept so far, and the first after it
//! slept or started tells the signs (`woke`, presence.rs), which count
//! him there for that run. A note that is there and reads as none says
//! the same, as a run cut down while writing one would leave, so each is
//! written whole beside the old and then moved over it.
//!
//! A sleep is told two ways, since the kernel's word for it is all the
//! first has: its clock that runs through a sleep is ahead of the one
//! that stands still in it, or the clock on the wall has gone further
//! than the machine was awake. The second also takes a clock set forward
//! over a minute for a sleep, which costs one wait.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::error::{Doing, Result};
use crate::presence::{Look, Presence, Sign};
use crate::repository::Repository;
use crate::system::{SLEPT, asleep, awake, started};

/// The file a run that first finds him away keeps the moment in.
const SINCE: &str = "away-since";

/// The file every run keeps the moment it looked in.
const LOOKED: &str = "last-run";

fn file(repository: &Repository) -> PathBuf {
    repository.git_dir().join(SINCE)
}

/// A moment: how long the machine had been awake and asleep since it
/// started, the time in seconds since 1970, and which start of the
/// machine it was.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Moment {
    awake: i64,
    asleep: i64,
    time: u64,
    started: String,
}

impl Moment {
    /// Now, or None on a machine that can't say how long it has been
    /// awake.
    fn now() -> Option<Moment> {
        Some(Moment {
            awake: awake()?,
            asleep: asleep().unwrap_or(0),
            time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            started: started(),
        })
    }

    /// The moment a file keeps, or None for no file or one that reads as
    /// none.
    fn kept(file: &Path) -> Option<Moment> {
        // A note gone or unreadable is no moment noted: the run notes one
        // afresh and waits (`kept_by`), so a note lost costs only a wait.
        Moment::read(&fs::read_to_string(file).ok()?)
    }

    /// The moment these words are, or None when they are none.
    fn read(kept: &str) -> Option<Moment> {
        let mut fields = kept.split_whitespace();
        Some(Moment {
            awake: fields.next()?.parse().ok()?,
            asleep: fields.next()?.parse().ok()?,
            time: fields.next()?.parse().ok()?,
            started: fields.next().unwrap_or_default().to_owned(),
        })
    }

    /// Keep this moment in a file, written whole beside it and moved over
    /// it, so a run cut down part-way leaves the old one or the new.
    fn keep(&self, file: &Path) -> Result<()> {
        let beside = file.with_extension("new");
        fs::write(
            &beside,
            format!(
                "{} {} {} {}\n",
                self.awake, self.asleep, self.time, self.started
            ),
        )
        .and_then(|()| fs::rename(&beside, file))
        .doing(|| format!("writing {}", file.display()))
    }

    /// Whether this moment follows an earlier one with the machine awake
    /// all the while between: the same start of it, no sleep by the
    /// kernel's clocks, neither clock gone backwards, and awake as long
    /// as the time between, give or take `SLEPT`. A damaged file reads as
    /// not watched, which costs a wait, where a time before the machine
    /// started would have read as hours watched.
    fn watched_since(&self, earlier: &Moment) -> bool {
        let awake = self.awake.saturating_sub(earlier.awake);
        let passed = self
            .time
            .checked_sub(earlier.time)
            .and_then(|passed| i64::try_from(passed).ok());
        self.started == earlier.started
            && self.asleep.saturating_sub(earlier.asleep) < SLEPT
            && awake >= 0
            && passed.is_some_and(|passed| passed.saturating_sub(awake).abs() < SLEPT)
    }
}

/// Whether the machine slept or started since the last run looked, which
/// this run then is. One never asked before says it didn't, since nothing
/// says it did, and a repository not yet made keeps nothing. A last look
/// that is there and can't be read, or reads as none, says it did: a run
/// cut down as the machine went off is the likeliest to have left one.
pub fn woke(git_dir: &Path) -> Result<bool> {
    if !git_dir.is_dir() {
        return Ok(false);
    }
    let Some(now) = Moment::now() else {
        return Ok(false);
    };
    let file = git_dir.join(LOOKED);
    let woke = match fs::read_to_string(&file) {
        Ok(last) => Moment::read(&last).is_none_or(|last| !now.watched_since(&last)),
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    };
    now.keep(&file)?;
    Ok(woke)
}

/// Forget when a run first found him away, so the next that does starts
/// the watch afresh.
pub fn forget(repository: &Repository) -> Result<()> {
    let file = file(repository);
    match fs::remove_file(&file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(error).doing(|| format!("removing {}", file.display()))
        }
        _ => Ok(()),
    }
}

/// The sign that he has not been away this long, or None once he has:
/// no sign of him now, rhythm's last minute of him that old, and the
/// machine awake to watch for all of it but the `within` he had been gone
/// when an earlier run first found him away.
pub fn kept_by(
    repository: &Repository,
    presence: &Presence,
    long: Duration,
) -> Result<Option<Sign>> {
    // One look says both, so minutes that read for the one can't be gone
    // for the other.
    let seen_ago = match presence.look() {
        Look::Here(sign) => {
            forget(repository)?;
            return Ok(Some(sign));
        }
        Look::Away(seen_ago) => seen_ago,
    };
    let lately = seen_ago
        .is_some_and(|ago| ago <= long)
        .then_some(Sign::Seen);
    let not_yet = Ok(lately.or(Some(Sign::Unwatched)));
    let Some(now) = Moment::now() else {
        return not_yet;
    };
    let seen_at = seen_ago.map(|ago| now.time.saturating_sub(ago.as_secs()));
    let file = file(repository);
    let first = Moment::kept(&file).filter(|first| {
        now.watched_since(first) && seen_at.is_none_or(|seen_at| seen_at <= first.time)
    });
    let Some(first) = first else {
        now.keep(&file)?;
        return not_yet;
    };
    if lately.is_some() {
        return Ok(lately);
    }
    let watched = u64::try_from(now.awake.saturating_sub(first.awake)).unwrap_or(0);
    let needed = long.saturating_sub(presence.within).as_secs();
    Ok((watched < needed).then_some(Sign::Unwatched))
}

/// A moment this long ago, with the machine awake this much of the time
/// since and asleep the rest.
#[cfg(test)]
fn earlier(ago: Duration, awake_of_it: Duration) -> Moment {
    let now = Moment::now().unwrap();
    let awake = i64::try_from(awake_of_it.as_secs()).unwrap();
    let asleep = i64::try_from(ago.as_secs()).unwrap() - awake;
    Moment {
        awake: now.awake - awake,
        asleep: now.asleep - asleep,
        time: now.time - ago.as_secs(),
        started: now.started,
    }
}

/// Keep that a run first found him away this long ago, with the machine
/// awake this much of it and asleep the rest.
#[cfg(test)]
pub fn found_away(repository: &Repository, ago: Duration, awake_of_it: Duration) {
    earlier(ago, awake_of_it).keep(&file(repository)).unwrap();
}

/// Keep that the last run looked this long ago, with the machine awake
/// this much of it and asleep the rest.
#[cfg(test)]
pub fn last_ran(git_dir: &Path, ago: Duration, awake_of_it: Duration) {
    earlier(ago, awake_of_it)
        .keep(&git_dir.join(LOOKED))
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Tools;
    use crate::scratch::Scratch;
    use crate::testing::seen_last;

    const TEN_MINUTES: Duration = Duration::from_mins(10);
    const AN_HOUR: Duration = Duration::from_hours(1);

    fn repository(folder: &Scratch) -> Repository {
        Repository::new(folder.path(), &Tools::default())
    }

    /// rhythm's last minute of him this long ago, and nothing else.
    fn last_seen(folder: &Scratch, ago: Duration) -> Presence {
        Presence {
            seen: Some(seen_last(folder.path(), ago)),
            within: TEN_MINUTES,
            ..Presence::unknown()
        }
    }

    /// Whether the note kept is of this moment, give or take the test's
    /// own seconds.
    fn noted_now(repository: &Repository) -> bool {
        noted(repository).is_some_and(|first| (awake().unwrap() - first.awake).abs() <= 5)
    }

    /// Fails unless the run kept no sign of him but an hour not yet
    /// watched, and noted when he was first found away as now.
    fn assert_the_watch_began_afresh(kept: Option<Sign>, repository: &Repository) {
        assert_eq!(kept, Some(Sign::Unwatched));
        assert!(
            noted_now(repository),
            "when he was first found away wasn't noted as now"
        );
    }

    fn noted(repository: &Repository) -> Option<Moment> {
        Moment::kept(&file(repository))
    }

    #[test]
    fn test_the_first_run_to_find_him_away_only_notes_it() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Unwatched));
        assert!(
            noted_now(&repository),
            "when he was first found away wasn't noted as now"
        );
    }

    #[test]
    fn test_he_is_away_an_hour_once_the_machine_has_watched_the_rest_of_it() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_mins(70));
        found_away(
            &repository,
            Duration::from_mins(55),
            Duration::from_mins(55),
        );

        assert_eq!(kept_by(&repository, &presence, AN_HOUR).unwrap(), None);
    }

    #[test]
    fn test_half_the_hour_watched_is_not_yet_an_hour_away() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_mins(70));
        found_away(
            &repository,
            Duration::from_mins(30),
            Duration::from_mins(30),
        );

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Unwatched));
        assert!(!noted_now(&repository), "the watch began again");
    }

    #[test]
    fn test_a_sleep_the_clock_on_the_wall_doesnt_show_is_told_by_the_kernel() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));
        // Asleep eight hours since by the kernel's clocks, and 55 minutes
        // ago by the wall, as with its clock set back while it slept.
        Moment {
            time: Moment::now().unwrap().time - 55 * 60,
            ..earlier(Duration::from_hours(9), Duration::from_mins(55))
        }
        .keep(&file(&repository))
        .unwrap();

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_the_watch_began_afresh(kept, &repository);
    }

    #[test]
    fn test_a_sleep_the_kernel_doesnt_tell_of_shows_in_the_clock_on_the_wall() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));
        // Nine hours ago by the wall, 55 minutes of them awake, and the
        // kernel's clocks saying it never slept, as after a sleep its
        // clock that runs through one wasn't told of.
        Moment {
            asleep: Moment::now().unwrap().asleep,
            ..earlier(Duration::from_hours(9), Duration::from_mins(55))
        }
        .keep(&file(&repository))
        .unwrap();

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_the_watch_began_afresh(kept, &repository);
    }

    #[test]
    fn test_a_note_the_machine_slept_after_is_started_afresh() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));
        // A run found him away in the evening, and the machine watched
        // most of the hour before it slept: the run at waking would
        // otherwise count the hour done as he sits down.
        found_away(
            &repository,
            Duration::from_hours(9),
            Duration::from_mins(55),
        );

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_the_watch_began_afresh(kept, &repository);
    }

    #[test]
    fn test_the_run_that_notes_never_calls_the_hour_watched() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        // Told he counts as there for two hours after rhythm's last
        // minute, which leaves none of the hour to watch.
        let presence = Presence {
            within: Duration::from_hours(2),
            ..last_seen(&folder, Duration::from_hours(9))
        };

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Unwatched));
    }

    #[test]
    fn test_a_call_is_him_there_though_rhythm_last_saw_him_a_while_ago() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        found_away(
            &repository,
            Duration::from_mins(40),
            Duration::from_mins(40),
        );
        let presence = Presence {
            call: ["sh", "-c", "exit 0"].map(str::to_owned).to_vec(),
            ..last_seen(&folder, Duration::from_mins(50))
        };

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Call));
        assert_eq!(noted(&repository), None);
    }

    #[test]
    fn test_a_damaged_note_costs_a_wait() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));
        let now = Moment::now().unwrap();
        // Awake since long before the machine started, by a note an hour
        // old.
        Moment {
            awake: -10_000_000,
            time: now.time - 3600,
            ..now
        }
        .keep(&file(&repository))
        .unwrap();

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_the_watch_began_afresh(kept, &repository);
    }

    #[test]
    fn test_a_run_that_finds_him_there_forgets_he_was_away() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        found_away(&repository, AN_HOUR, AN_HOUR);
        let presence = last_seen(&folder, Duration::from_mins(3));

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Seen));
        assert_eq!(noted(&repository), None);
    }

    #[test]
    fn test_away_ten_minutes_starts_the_watch_though_not_yet_an_hour() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_mins(20));

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Seen));
        assert!(
            noted_now(&repository),
            "when he was first found away wasn't noted as now"
        );
    }

    #[test]
    fn test_rhythm_seeing_him_since_starts_the_watch_afresh() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        // Found away three hours ago; back for a while two hours ago.
        found_away(
            &repository,
            Duration::from_hours(3),
            Duration::from_hours(3),
        );
        let presence = last_seen(&folder, Duration::from_hours(2));

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Unwatched));
        assert!(
            noted_now(&repository),
            "when he was first found away wasn't noted as now"
        );
    }

    #[test]
    fn test_a_machine_started_again_since_starts_the_watch_afresh() {
        let folder = Scratch::new().unwrap();
        let repository = repository(&folder);
        let presence = last_seen(&folder, Duration::from_hours(9));
        let now = Moment::now().unwrap();
        Moment {
            awake: now.awake - 3600,
            time: now.time - 3600,
            started: "another-start".to_owned(),
            ..now
        }
        .keep(&file(&repository))
        .unwrap();

        let kept = kept_by(&repository, &presence, AN_HOUR).unwrap();

        assert_eq!(kept, Some(Sign::Unwatched));
        assert_eq!(
            noted(&repository).map(|first| first.started),
            Some(started())
        );
    }

    #[test]
    fn test_the_first_run_after_the_machine_slept_says_it_woke_and_the_next_doesnt() {
        let folder = Scratch::new().unwrap();
        last_ran(folder.path(), Duration::from_hours(9), AN_HOUR);

        assert!(
            woke(folder.path()).unwrap(),
            "the first run after nine hours asleep didn't say the machine woke"
        );
        assert!(
            !woke(folder.path()).unwrap(),
            "the run after that one said the machine woke again"
        );
    }

    #[test]
    fn test_a_run_an_hour_after_the_last_with_the_machine_awake_didnt_wake() {
        let folder = Scratch::new().unwrap();
        last_ran(folder.path(), AN_HOUR, AN_HOUR);

        assert!(
            !woke(folder.path()).unwrap(),
            "an hour awake since the last run read as the machine waking"
        );
    }

    #[test]
    fn test_the_first_run_after_the_machine_started_again_says_it_woke() {
        let folder = Scratch::new().unwrap();
        let now = Moment::now().unwrap();
        Moment {
            started: "another-start".to_owned(),
            ..now
        }
        .keep(&folder.join(LOOKED))
        .unwrap();

        assert!(
            woke(folder.path()).unwrap(),
            "a run after the machine started again didn't say it woke"
        );
    }

    #[test]
    fn test_a_run_with_no_last_run_kept_didnt_wake_and_keeps_its_own() {
        let folder = Scratch::new().unwrap();
        let not_made = folder.join("not-made.git");

        assert!(
            !woke(folder.path()).unwrap(),
            "a run with no last run kept said the machine woke"
        );
        assert_ne!(Moment::kept(&folder.join(LOOKED)), None);
        assert!(
            !woke(&not_made).unwrap(),
            "a folder not made read as the machine waking"
        );
        assert!(
            !not_made.exists(),
            "looking made the folder it was asked about"
        );
    }

    #[test]
    fn test_a_last_run_that_is_there_and_reads_as_none_says_it_woke() {
        let folder = Scratch::new().unwrap();
        // As a run cut down while writing it left one: empty, or part.
        for cut_short in ["", "3600 0"] {
            fs::write(folder.join(LOOKED), cut_short).unwrap();

            assert!(woke(folder.path()).unwrap(), "{cut_short:?}");
            assert!(!woke(folder.path()).unwrap(), "the run after");
        }
    }

    #[test]
    fn test_a_moment_is_kept_whole_and_leaves_nothing_beside_it() {
        let folder = Scratch::new().unwrap();
        let file = folder.join(LOOKED);
        fs::write(&file, "what was kept before").unwrap();
        let now = Moment::now().unwrap();

        now.keep(&file).unwrap();

        assert_eq!(Moment::kept(&file), Some(now));
        let kept: Vec<_> = fs::read_dir(folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(kept, [LOOKED]);
    }
}
