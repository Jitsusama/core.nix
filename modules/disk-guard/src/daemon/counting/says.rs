//! What the guard's log says of a pass of the night's count: as it
//! begins, since it reads gigabytes, and as it ends, with what it
//! read. On 12 December a count read 10 GB in 72 s beside a night's
//! job that packed a repository, the kernel gave up on reclaim
//! seventeen times, and the log held no word of the count.

use super::lock::Under;
use super::night::Ended;
use crate::journal::Line;
use std::path::Path;

/// As a pass begins at `at`, in wall seconds, of the night's count
/// `begun` at its own first: what it reads, and the lock it reads
/// `under` where its machine names one, by the file's path, and that
/// it walks a disk of another kind where its machine asks it to. It
/// carries its time, as its end does, so the two are told as one
/// pass's in a log others write between them.
pub(super) fn begins(at: f64, begun: f64, under: Option<(&Path, &Under)>, walks: bool) -> String {
    let now = crate::clock::stamp(at);
    let begins = if begun < at {
        format!("begun at {}, goes on at {now}", crate::clock::stamp(begun))
    } else {
        format!("begins at {now}")
    };
    let under = match under {
        None => String::new(),
        Some((path, Under::Held(_))) => {
            format!(", holding a lock on {} while it reads", path.display())
        }
        Some((path, Under::Absent)) => {
            format!(", holding no lock: {} isn't there", path.display())
        }
        Some((path, Under::Refused(why))) => {
            format!(", holding no lock on {}: {why}", path.display())
        }
    };
    let reads = if walks {
        "each Btrfs subvolume changed since its last, walks each class's roots on a disk \
         that keeps no trees"
    } else {
        "each subvolume changed since its last"
    };
    format!(
        "disk-guard: the count of the disks for their account {begins}: it reads the tree \
         of {reads}, and takes nothing{under}"
    )
}

/// As the pass begun at `at`, in wall seconds, ends as `ended` says,
/// the night `over` with it or not: what it read of how many disks,
/// by the journal's `lines` of it, and whether it goes on. A pass
/// that can't tell what one disk's count read can't tell the sum.
/// Where the night `walks`, a pass that stood down says what it lost.
pub(super) fn ended(at: f64, lines: &[Line], ended: Ended, over: bool, walks: bool) -> String {
    let walked = lines.iter().filter_map(|line| match line {
        Line::Walk { seconds, read, .. } => Some((*seconds, *read)),
        _ => None,
    });
    let (mut disks, mut seconds, mut all) = (0_usize, 0.0, Some(0_u64));
    for (took, read) in walked {
        disks += 1;
        seconds += took;
        all = all.zip(read).map(|(all, read)| all.saturating_add(read));
    }
    let read = all.map_or_else(|| "an amount not told here".to_owned(), crate::units::shown);
    let disks = match disks {
        1 => "1 disk".to_owned(),
        disks => format!("{disks} disks"),
    };
    let how = match (ended, over) {
        (Ended::Whole, _) => "every disk was tried, and the next count waits most of a day",
        (Ended::Nothing, _) => "no disk was counted",
        (Ended::OtherKinds, _) => "no disk is of a kind it reads",
        (Ended::Short, _) if walks => {
            "it stood down, keeping what it read of a disk's trees where a walk cut short \
             starts again, and goes on when it may"
        }
        (Ended::Short, _) => "it stood down, keeping what it read, and goes on when it may",
        (Ended::Moved, _) => {
            "a disk was moved as it read, and it goes on once the disk has been still five \
             minutes"
        }
        (Ended::Held, true) => "a disk stayed held by another count, and the night ends there",
        (Ended::Held, false) => "another count holds a disk, and it goes on five minutes on",
    };
    format!(
        "disk-guard: the count of the disks for their account reading since {} ended, \
         having read {read} in {seconds:.0} s of {disks}: {how}",
        crate::clock::stamp(at)
    )
}

/// What a count told to stand down keeps, as the line that tells it
/// says: a disk's trees are gone on from where they were read to, and
/// a walk of a disk that keeps none, where the night `walks`, keeps
/// nothing until its end.
pub(super) fn keeps(walks: bool) -> &'static str {
    if walks {
        "keeping what it read of a disk's trees, where a walk cut short starts again"
    } else {
        "keeping what it read"
    }
}

/// What tells a lock's holder on this kind of machine, the one step
/// a line about a held lock gives its reader.
#[cfg(target_os = "linux")]
const TELLS: &str = "which `lslocks` names";
#[cfg(target_os = "macos")]
const TELLS: &str = "which is among those `lsof` lists as holding the file open";

/// As a count that would begin waits for the lock on `path`, which
/// another holds: said as the wait begins and each hour it goes on.
/// It names what tells the holder, the one step its reader has.
pub(super) fn waits(path: &Path) -> String {
    format!(
        "disk-guard: the count of the disks for their account waits for whatever holds \
         the lock on {} to let it go, {TELLS}",
        path.display()
    )
}

/// As a count's hours end with it waiting still for the lock on
/// `path`: the night's count wasn't made. It asks for a hand, since
/// what holds a lock for a night may hold it every night.
pub(super) fn lost_to(path: &Path) -> String {
    format!(
        "{}disk-guard: the count of the disks for their account wasn't made this night: \
         its hours ended with the lock on {} held by another still, {TELLS}, \
         and a holder that never lets go costs every night's count",
        crate::WARNING_LEVEL,
        path.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: f64 = 1_796_850_000.0;

    fn walk(seconds: f64, read: Option<u64>) -> Line {
        Line::Walk {
            at: AT,
            step: "account",
            seconds,
            read,
            spared: Some(0),
            rested: None,
            short: None,
            cut_short: false,
        }
    }

    #[test]
    fn a_pass_says_when_it_begins_or_goes_on_and_what_it_reads_under() {
        let at = crate::clock::stamp(AT);
        let reads = "it reads the tree of each subvolume changed since its last, and takes nothing";
        let count = "disk-guard: the count of the disks for their account";
        assert_eq!(
            begins(AT, AT, None, false),
            format!("{count} begins at {at}: {reads}"),
            "a night's first pass, on a machine that names no lock"
        );
        assert_eq!(
            begins(AT, AT, None, true),
            format!(
                "{count} begins at {at}: it reads the tree of each Btrfs subvolume changed \
                 since its last, walks each class's roots on a disk that keeps no trees, and \
                 takes nothing"
            ),
            "on a machine that has a disk of another kind walked"
        );
        let begun = crate::clock::stamp(AT - 600.0);
        let lock = Path::new("/run/walk.lock");
        let file = tempfile::tempfile().unwrap();
        assert_eq!(
            begins(AT, AT - 600.0, Some((lock, &Under::Held(file))), false),
            format!(
                "{count} begun at {begun}, goes on at {at}: {reads}, holding a lock on \
                 /run/walk.lock while it reads"
            ),
            "a later pass of the night, under the lock"
        );
        let first = format!("{count} begins at {at}: {reads}, holding no lock");
        let no_file = std::io::Error::other("it is no file");
        assert_eq!(
            begins(AT, AT, Some((lock, &Under::Absent)), false),
            format!("{first}: /run/walk.lock isn't there"),
            "with no file to hold"
        );
        assert_eq!(
            begins(AT, AT, Some((lock, &Under::Refused(no_file))), false),
            format!("{first} on /run/walk.lock: it is no file"),
            "with what can't be held"
        );
    }

    #[test]
    fn a_pass_says_as_it_ends_what_it_read_of_how_many_disks_and_whether_it_goes_on() {
        let since = format!(
            "disk-guard: the count of the disks for their account reading since {} ended, \
             having read ",
            crate::clock::stamp(AT)
        );
        let gib = 1 << 30;
        let two = [walk(40.4, Some(gib)), walk(31.0, Some(2 * gib))];
        assert_eq!(
            ended(AT, &two, Ended::Whole, true, false),
            format!(
                "{since}3.0 GiB in 71 s of 2 disks: every disk was tried, and the next count \
                 waits most of a day"
            ),
            "the sum of what each disk's count read"
        );
        let untold = [walk(40.0, Some(gib)), walk(2.0, None)];
        assert_eq!(
            ended(AT, &untold, Ended::Short, false, false),
            format!(
                "{since}an amount not told here in 42 s of 2 disks: it stood down, keeping \
                 what it read, and goes on when it may"
            ),
            "one disk's read untold leaves the sum untold"
        );
        assert_eq!(
            ended(AT, &untold, Ended::Short, false, true),
            format!(
                "{since}an amount not told here in 42 s of 2 disks: it stood down, keeping \
                 what it read of a disk's trees where a walk cut short starts again, and \
                 goes on when it may"
            ),
            "a night that walks keeps nothing of a walk cut short, and says so"
        );
        assert_eq!(
            (super::keeps(false), super::keeps(true)),
            (
                "keeping what it read",
                "keeping what it read of a disk's trees, where a walk cut short starts again"
            ),
            "what a count told to stand down keeps"
        );
        let one = [walk(3.0, Some(0))];
        let ends = |ended, over| {
            let said = super::ended(AT, &one, ended, over, false);
            let how = said.strip_prefix(&format!("{since}0 B in 3 s of 1 disk: "));
            how.map(str::to_owned).unwrap_or(said)
        };
        let held = "another count holds a disk, and it goes on five minutes on";
        for (ended, over, how) in [
            (Ended::Nothing, true, "no disk was counted"),
            (Ended::OtherKinds, true, "no disk is of a kind it reads"),
            (
                Ended::Moved,
                false,
                "a disk was moved as it read, and it goes on once the disk has been still \
                 five minutes",
            ),
            (Ended::Held, false, held),
            (
                Ended::Held,
                true,
                "a disk stayed held by another count, and the night ends there",
            ),
        ] {
            assert_eq!(ends(ended, over), how, "each end in its own words");
        }
        assert_eq!(
            super::ended(AT, &[], Ended::Held, false, false),
            format!("{since}0 B in 0 s of 0 disks: {held}"),
            "a pass that read no disk"
        );
    }

    #[test]
    fn a_count_waiting_for_its_lock_names_the_file() {
        assert_eq!(
            waits(Path::new("/run/walk.lock")),
            format!(
                "disk-guard: the count of the disks for their account waits for whatever \
                 holds the lock on /run/walk.lock to let it go, {TELLS}"
            ),
            "so whoever reads the log knows what to look at, and with what"
        );
        assert_eq!(
            lost_to(Path::new("/run/walk.lock")),
            format!(
                "{}disk-guard: the count of the disks for their account wasn't made this \
                 night: its hours ended with the lock on /run/walk.lock held by another \
                 still, {TELLS}, and a holder that never lets go costs every night's count",
                crate::WARNING_LEVEL
            ),
            "a night lost to the lock asks for a hand"
        );
    }

    // The step a held lock's line gives is one its machine can take:
    // `lslocks` is Linux's alone.
    #[test]
    fn a_held_lock_s_line_names_a_tool_its_machine_has() {
        let tool = if cfg!(target_os = "linux") {
            "`lslocks`"
        } else {
            "`lsof`"
        };
        assert!(
            TELLS.contains(tool),
            "the line names no tool this kind of machine has: {TELLS}"
        );
    }
}
