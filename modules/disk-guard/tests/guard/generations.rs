use disk_guard::band::Band;
use disk_guard::generations::{Boot, Expired, entries, expire, expired, profiles};
use rustix::fs::{AtFlags, CWD, Timespec, Timestamps, utimensat};
use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const DAY: f64 = 86400.0;
const NOW: f64 = 100.0 * DAY;

/// The day a generation was made in, as a case counts them: whole days
/// from the epoch.
fn day(made: f64) -> f64 {
    (made / DAY).floor()
}

/// A profile `name` in `dir` with a generation for each `(number, days
/// ago)`, the current one being `current`, each pointing at its own system.
fn profile(dir: &Path, name: &str, generations: &[(u32, f64)], current: u32) -> PathBuf {
    profile_at(dir, name, generations, current, NOW)
}

/// The same, its ages counted back from `now`.
pub(crate) fn profile_at(
    dir: &Path,
    name: &str,
    generations: &[(u32, f64)],
    current: u32,
    now: f64,
) -> PathBuf {
    for &(number, ago) in generations {
        let link = dir.join(format!("{name}-{number}-link"));
        symlink(format!("/nix/store/{number}-system"), &link).unwrap();
        let at = Timespec {
            tv_sec: crate::whole_seconds(now - ago * DAY),
            tv_nsec: 0,
        };
        let times = Timestamps {
            last_access: at,
            last_modification: at,
        };
        utimensat(CWD, &link, &times, AtFlags::SYMLINK_NOFOLLOW).unwrap();
    }
    symlink(format!("{name}-{current}-link"), dir.join(name)).unwrap();
    dir.join(name)
}

#[test]
fn profiles_are_read_with_their_generations_and_the_current_one() {
    let dir = tempfile::tempdir().unwrap();
    profile(dir.path(), "system", &[(1, 9.0), (2, 8.0), (10, 1.0)], 10);
    fs::create_dir_all(dir.path().join("per-user/root")).unwrap();
    profile(&dir.path().join("per-user/root"), "profile", &[(3, 2.0)], 3);
    // A profile pointing straight into the store has no generations.
    symlink("/nix/store/abc-nix", dir.path().join("default")).unwrap();
    let mut found = profiles(dir.path()).unwrap();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(found.len(), 2, "{found:?}");
    let root = &found[0];
    assert_eq!(root.path, dir.path().join("per-user/root/profile"));
    let system = &found[1];
    assert_eq!(system.name, "system");
    assert_eq!(system.current, Some(10));
    let numbers: Vec<u32> = system.generations.iter().map(|g| g.number).collect();
    assert_eq!(numbers, [1, 2, 10], "oldest first, by number not by name");
    assert_eq!(
        system.generations[0].target,
        PathBuf::from("/nix/store/1-system")
    );
    crate::assert_exactly(system.generations[0].made, NOW - 9.0 * DAY);
}

#[test]
fn boot_entries_name_the_generations_they_boot() {
    let dir = tempfile::tempdir().unwrap();
    let linux = dir.path().join("EFI/Linux");
    let loader = dir.path().join("loader/entries");
    fs::create_dir_all(&linux).unwrap();
    fs::create_dir_all(&loader).unwrap();
    for name in [
        "nixos-generation-84-abcdefghijklmnop.efi",
        "nixos-generation-85-specialisation-quiet-abcdefgh.efi",
        "nixos-generation-86-qrstuvwx+3-1.efi",
        "other-loader.efi",
    ] {
        fs::write(linux.join(name), "").unwrap();
    }
    fs::write(loader.join("nixos-generation-12.conf"), "").unwrap();
    fs::write(loader.join("nixos-generation-13+2.conf"), "").unwrap();
    assert_eq!(
        entries(dir.path()).unwrap(),
        BTreeSet::from([12, 13, 84, 85, 86])
    );
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        entries(empty.path()).unwrap(),
        BTreeSet::new(),
        "a loader of neither kind"
    );
    entries(&empty.path().join("gone")).expect_err("a missing boot partition was read");
}

#[test]
fn what_stays_and_what_goes_routinely_and_on_a_filling_disk() {
    let dir = tempfile::tempdir().unwrap();
    let ages = [
        (1, 30.0),
        (2, 29.0),
        (3, 20.0),
        (4, 3.0),
        (5, 2.0),
        (6, 2.0),
        (7, 1.0),
        (8, 1.0),
    ];
    profile(dir.path(), "system", &ages, 4);
    let system = &profiles(dir.path()).unwrap()[0];
    let in_use = [PathBuf::from("/nix/store/2-system")];
    let boot = Boot::Entries(BTreeSet::from([3]));
    let expired = expired(system, &in_use, &boot, 2, 7.0 * DAY, NOW, day);
    // 4 is current, 2 is in use, 3 has a boot entry, 7 and 8 the newest two.
    assert_eq!(expired.routine, [1], "and 5 and 6 are under a week old");
    assert_eq!(expired.filling, [5], "which a filling disk takes too");
    assert_eq!(expired.nearly_full, [6], "the last made in its day");
}

// On 9 December 2026 eleven passes on a laptop each took every
// generation under a week old but the newest five, on a disk read that
// day at 22.4% free against a filling line at 25%: the way back to any
// system of the week before went with the first.
#[test]
fn the_newest_generation_made_in_each_day_stays_until_the_disk_is_nearly_full() {
    let dir = tempfile::tempdir().unwrap();
    let ages = [
        (1, 30.0),
        (2, 6.5),
        (3, 6.2),
        (4, 5.9),
        (5, 3.5),
        (6, 3.4),
        (7, 3.1),
        (8, 1.5),
        (9, 0.6),
        (10, 0.5),
        (11, 0.4),
        (12, 0.1),
    ];
    profile(dir.path(), "system", &ages, 12);
    let system = &profiles(dir.path()).unwrap()[0];
    let expired = expired(system, &[], &Boot::NotBooted, 2, 7.0 * DAY, NOW, day);
    assert_eq!(
        expired,
        Expired {
            routine: vec![1],
            filling: vec![2, 5, 6, 9, 10],
            nearly_full: vec![3, 4, 7, 8],
        },
        "3, 4, 7 and 8 are the last made in their days, and the last made today is \
         among the newest two, which stay anyway"
    );
    let taken = [
        Band::Healthy,
        Band::Filling,
        Band::NearlyFull,
        Band::CriticallyFull,
    ]
    .map(|band| expired.young(band));
    let all = vec![2, 3, 4, 5, 6, 7, 8, 9, 10];
    assert_eq!(
        taken,
        [vec![], vec![2, 5, 6, 9, 10], all.clone(), all],
        "the young a disk judged healthy, filling, nearly full and critically full lets go"
    );
}

// A profile's owner dates its links, and a day's last may bear the
// lowest number: the last made counts, not the highest numbered.
#[test]
fn a_day_keeps_the_generation_made_last_in_it_whatever_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let ages = [(1, 3.1), (2, 3.4), (3, 3.5), (4, 0.2), (5, 0.1)];
    profile(dir.path(), "system", &ages, 5);
    let system = &profiles(dir.path()).unwrap()[0];
    let expired = expired(system, &[], &Boot::NotBooted, 1, 7.0 * DAY, NOW, day);
    assert_eq!(
        (expired.filling, expired.nearly_full),
        (vec![2, 3, 4], vec![1]),
        "1 was made last of its day's three"
    );
}

#[test]
fn an_unreadable_boot_partition_expires_nothing_of_the_system() {
    let dir = tempfile::tempdir().unwrap();
    profile(dir.path(), "system", &[(1, 30.0), (2, 29.0), (3, 1.0)], 3);
    let system = &profiles(dir.path()).unwrap()[0];
    let unread = expired(system, &[], &Boot::Unreadable, 1, 7.0 * DAY, NOW, day);
    assert_eq!(unread, Expired::default(), "with the boot partition unread");
    let unbooted = expired(system, &[], &Boot::NotBooted, 1, 7.0 * DAY, NOW, day);
    assert_eq!(
        unbooted.routine,
        [1, 2],
        "a profile nothing boots needs no entries"
    );
}

#[test]
fn generations_are_deleted_through_nix_env() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    crate::garbage::script(
        &bin.join("nix-env"),
        &format!(
            "[ \"$1\" = -p ] || exit 9\necho \"$*\" > {}\n",
            dir.path().join("asked").display()
        ),
    );
    expire(&bin.join("nix"), Path::new("/p/system"), &[1, 5], false).unwrap();
    let asked = fs::read_to_string(dir.path().join("asked")).unwrap();
    assert_eq!(asked, "-p /p/system --delete-generations 1 5\n");
    crate::garbage::script(
        &bin.join("nix-env"),
        "echo 'error: lock held' >&2; exit 1\n",
    );
    let failed = expire(&bin.join("nix"), Path::new("/p/system"), &[1], false).unwrap_err();
    assert_eq!(failed, "nix-env failed: error: lock held");
}
