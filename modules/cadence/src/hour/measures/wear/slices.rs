//! Who the kernel charges the drive's writes to: the bytes written since
//! boot by each slice of its cgroup tree, so a day past its target says
//! where its writes came from. On 8 December one laptop's drive took 2 TB
//! a day, and the kernel charged 72% of it to the root itself and to no
//! slice, so that share is said first and the slices after it, largest
//! first. A slice is named, never a unit: a slice keeps what its ended
//! units wrote, where a unit's count starts again each time it does.
//!
//! The drive is the row of the root's `io.stat` with the most written,
//! never the rows' sum: a device mapped over it, as an encrypted volume
//! is, counts the same bytes again on a row of its own.
//!
//! The counts start again at a boot, so each is kept with the boot it was
//! read in, and a day with a boot inside it says so and names no slice.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::terabytes;
use crate::records;

/// The kernel's cgroup tree.
const CGROUPS: &str = "/sys/fs/cgroup";

/// The kernel's name for this boot.
const BOOT: &str = "/proc/sys/kernel/random/boot_id";

/// The share the kernel charges to the root itself: what the drive took
/// less what every slice directly under the root wrote.
const NO_SLICE: &str = "no slice";

/// What `user.slice` wrote outside the slices of the account's own
/// service manager, which are each named apart.
const REST: &str = "the rest of user.slice";

/// How many slices are named after the share charged to none.
const NAMED: usize = 3;

/// The least a slice wrote in the day to be named, in bytes: under it
/// the figure would print as 0.0 TB.
const SHOWN: u64 = 50_000_000_000;

/// The kernel's count of the drive's bytes written in the boot `boot`,
/// by who it charges them to: the parts sum to what the drive took.
#[derive(Debug, Clone, PartialEq)]
pub struct Slices {
    pub boot: String,
    pub wrote: BTreeMap<String, u64>,
}

impl Slices {
    /// The counts as a kept line holds them.
    #[must_use]
    pub fn kept(&self) -> Value {
        json!({"boot": self.boot, "wrote": self.wrote})
    }

    /// The counts a kept line holds as `said`, or none where it holds
    /// something else there.
    #[must_use]
    pub fn from_kept(said: &Value) -> Option<Self> {
        let wrote = said["wrote"]
            .as_object()?
            .iter()
            .map(|(name, n)| Some((name.clone(), n.as_u64()?)))
            .collect::<Option<_>>()?;
        Some(Self {
            boot: said["boot"].as_str()?.to_owned(),
            wrote,
        })
    }
}

/// This hour's counts, or none where the boot's name or the kernel's tree
/// didn't read, as on a machine that has neither.
#[must_use]
pub fn read() -> Option<Slices> {
    // A machine with no name for its boot keeps no cgroup tree either,
    // so there is no count to read and the day says nothing by slice.
    let boot = fs::read_to_string(BOOT).ok()?;
    // With no cgroup of its own to read, user.slice is left whole, as it
    // is for a process outside any account's manager.
    let own = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    Some(Slices {
        boot: boot.trim().to_owned(),
        wrote: read_in(Path::new(CGROUPS), &own)?,
    })
}

/// The parts of what the drive took, from the cgroup tree at `root`, with
/// `own` this process's `/proc/self/cgroup`: each cgroup directly under
/// the root by its name, `user.slice` split into each cgroup directly
/// under the account's service manager and the rest, and what is charged
/// to none of them. None where the root's `io.stat` names no drive.
#[must_use]
pub fn read_in(root: &Path, own: &str) -> Option<BTreeMap<String, u64>> {
    // A tree with no io.stat at its root counts no bytes by device, as
    // an older kernel's doesn't, so nothing is said by slice.
    let (device, took) = drive(&fs::read_to_string(root.join("io.stat")).ok()?)?;
    let mut wrote = children(root, &device, "");
    let account = records::account(own);
    let account = account
        .as_deref()
        .and_then(|folder| folder.strip_prefix(CGROUPS))
        .map(|under| root.join(under.trim_start_matches('/')));
    // The account's slices are inside user.slice, which keeps the rest.
    if let Some(account) = account
        && let Some(whole) = wrote.remove("user.slice")
    {
        let users = children(&account, &device, "the user's ");
        wrote.insert(REST.to_owned(), whole.saturating_sub(sum(&users)));
        wrote.extend(users);
    }
    let charged = sum(&wrote);
    wrote.insert(NO_SLICE.to_owned(), took.saturating_sub(charged));
    Some(wrote)
}

/// The bytes in `parts` together, held at the most countable.
fn sum(parts: &BTreeMap<String, u64>) -> u64 {
    parts.values().copied().fold(0, u64::saturating_add)
}

/// The device with the most written in an `io.stat`, and its bytes.
fn drive(stat: &str) -> Option<(String, u64)> {
    stat.lines()
        .filter_map(|row| {
            let (device, _) = row.split_once(' ')?;
            Some((device.to_owned(), wbytes(row)?))
        })
        .max_by_key(|(_, bytes)| *bytes)
        .filter(|(_, bytes)| *bytes > 0)
}

/// The bytes written a row of `io.stat` says.
fn wbytes(row: &str) -> Option<u64> {
    row.split_whitespace()
        .find_map(|field| field.strip_prefix("wbytes="))?
        .parse()
        .ok()
}

/// The bytes `device` took from each cgroup directly under `folder`, each
/// named `prefix` and its own name; one that wrote nothing is left out.
fn children(folder: &Path, device: &str, prefix: &str) -> BTreeMap<String, u64> {
    let Ok(entries) = fs::read_dir(folder) else {
        return BTreeMap::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            // A file beside the cgroups has no io.stat under it, and a
            // cgroup that ended since the folder was listed wrote nothing
            // more, so its bytes fall to the share charged to no slice.
            let stat = fs::read_to_string(entry.path().join("io.stat")).ok()?;
            let bytes = stat
                .lines()
                .find(|row| row.split(' ').next() == Some(device))
                .and_then(wbytes)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            (bytes > 0).then(|| (format!("{prefix}{name}"), bytes))
        })
        .collect()
}

/// The lines behind a day's writes that say who the kernel charged them
/// to, from the counts `now` and those kept a day ago: the share charged
/// to no slice first, then the slices that wrote most. Where the day
/// can't be read by slice, one line says why.
#[must_use]
pub fn day(now: &Slices, then: Option<&Slices>) -> Vec<String> {
    match parts(now, then) {
        Ok(parts) => said(&parts),
        Err(why) => vec![format!("by slice unread: {why}")],
    }
}

/// What each part wrote between `then` and `now`, or why that can't be
/// said: none kept then, a boot between them, a part gone since, whose
/// bytes the kernel now charges elsewhere, or one counting less.
fn parts(now: &Slices, then: Option<&Slices>) -> Result<BTreeMap<String, u64>, String> {
    let Some(then) = then else {
        return Err("no counts by slice were kept a day ago".to_owned());
    };
    if then.boot != now.boot {
        return Err("the machine booted within the day".to_owned());
    }
    if let Some(gone) = then
        .wrote
        .keys()
        .find(|name| !now.wrote.contains_key(*name))
    {
        return Err(format!("{gone} is gone since a day ago"));
    }
    now.wrote
        .iter()
        .map(|(name, bytes)| {
            let before = then.wrote.get(name).copied().unwrap_or(0);
            bytes
                .checked_sub(before)
                .map(|day| (name.clone(), day))
                .ok_or_else(|| format!("{name} counts less than a day ago"))
        })
        .collect()
}

/// The day's `parts` as the card says them.
fn said(parts: &BTreeMap<String, u64>) -> Vec<String> {
    let none = parts.get(NO_SLICE).copied().unwrap_or(0);
    let mut lines = vec![format!(
        "{:.1} TB of the kernel's {:.1} TB charged to no slice",
        terabytes(none),
        terabytes(sum(parts))
    )];
    let mut slices: Vec<(&String, u64)> = parts
        .iter()
        .filter(|(name, bytes)| name.as_str() != NO_SLICE && **bytes >= SHOWN)
        .map(|(name, bytes)| (name, *bytes))
        .collect();
    // Sorting is stable, so slices that wrote the same stay in name order.
    slices.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    let most: Vec<String> = slices
        .iter()
        .take(NAMED)
        .map(|(name, bytes)| format!("{name} {:.1} TB", terabytes(*bytes)))
        .collect();
    if !most.is_empty() {
        lines.push(format!("most after it: {}", most.join(", ")));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The drive's row on a made-up machine, and a volume mapped over it.
    const DRIVE: &str = "259:0";
    const MAPPED: &str = "254:0";

    /// This process's cgroup, as a job under the account's manager has it.
    const OWN: &str = "0::/user.slice/user-1000.slice/user@1000.service/jobs.slice/hour.service\n";

    const GB: u64 = 1_000_000_000;

    /// A cgroup at `folder` whose `io.stat` says `rows`, each a device
    /// and the bytes written to it.
    fn a_cgroup(folder: &Path, rows: &[(&str, u64)]) {
        fs::create_dir_all(folder).expect("the cgroup's folder wasn't made");
        let rows: Vec<String> = rows
            .iter()
            .map(|(device, bytes)| format!("{device} rbytes=7 wbytes={bytes} rios=1 wios=1\n"))
            .collect();
        let stat = rows.concat();
        fs::write(folder.join("io.stat"), stat).expect("the cgroup's io.stat wasn't written");
    }

    /// A tree as one laptop's read: the drive and a volume mapped over
    /// it at the root, two slices under it, and two under the account's
    /// manager inside `user.slice`.
    fn a_tree() -> tempfile::TempDir {
        let tree = tempfile::tempdir().expect("no folder for the tree");
        let root = tree.path();
        fs::write(
            root.join("io.stat"),
            format!(
                "7:1 \n{MAPPED} wbytes={} wios=3\n{DRIVE} rbytes=1 wbytes={} cost.vrate=96.84\n",
                999 * GB,
                1000 * GB
            ),
        )
        .expect("the root's io.stat wasn't written");
        a_cgroup(&root.join("system.slice"), &[(DRIVE, 30 * GB)]);
        a_cgroup(&root.join("machine.slice"), &[(DRIVE, 0)]);
        a_cgroup(&root.join("dev-hugepages.mount"), &[]);
        a_cgroup(&root.join("user.slice"), &[(MAPPED, 5), (DRIVE, 400 * GB)]);
        let account = root.join("user.slice/user-1000.slice/user@1000.service");
        a_cgroup(&account.join("jobs.slice"), &[(DRIVE, 200 * GB)]);
        a_cgroup(&account.join("agents.slice"), &[(DRIVE, 120 * GB)]);
        tree
    }

    /// The counts read in `boot`, each part by its name.
    fn counts(boot: &str, wrote: &[(&str, u64)]) -> Slices {
        Slices {
            boot: boot.to_owned(),
            wrote: wrote
                .iter()
                .map(|(name, bytes)| ((*name).to_owned(), *bytes))
                .collect(),
        }
    }

    #[test]
    fn the_parts_are_the_drives_row_in_each_slice_the_accounts_apart_and_the_rest_to_none() {
        let tree = a_tree();
        let wrote = read_in(tree.path(), OWN).expect("the tree named no drive");
        assert_eq!(
            wrote,
            counts(
                "",
                &[
                    (NO_SLICE, 570 * GB),
                    ("system.slice", 30 * GB),
                    (REST, 80 * GB),
                    ("the user's agents.slice", 120 * GB),
                    ("the user's jobs.slice", 200 * GB),
                ]
            )
            .wrote,
            "the mapped volume's row was read, a slice that wrote nothing kept, or the \
             account's slices counted twice"
        );
        assert_eq!(
            sum(&wrote),
            1000 * GB,
            "the parts don't sum to what the drive took"
        );
    }

    #[test]
    fn a_process_outside_an_accounts_manager_leaves_user_slice_whole() {
        let tree = a_tree();
        let wrote = read_in(tree.path(), "0::/system.slice/hour.service\n")
            .expect("the tree named no drive");
        assert_eq!(
            wrote,
            counts(
                "",
                &[
                    (NO_SLICE, 570 * GB),
                    ("system.slice", 30 * GB),
                    ("user.slice", 400 * GB),
                ]
            )
            .wrote,
            "user.slice was split with no account's manager to split it by"
        );
    }

    #[test]
    fn a_root_that_names_no_drive_or_has_no_io_stat_reads_as_none() {
        let tree = tempfile::tempdir().expect("no folder for the tree");
        assert_eq!(
            read_in(tree.path(), OWN),
            None,
            "a tree with no io.stat at its root was read"
        );
        fs::write(tree.path().join("io.stat"), "7:1 \n7:0 rbytes=4 wbytes=0\n")
            .expect("the root's io.stat wasn't written");
        assert_eq!(
            read_in(tree.path(), OWN),
            None,
            "a root whose devices wrote nothing named a drive"
        );
    }

    #[test]
    fn a_day_says_the_share_charged_to_no_slice_first_then_the_three_that_wrote_most() {
        let then = counts(
            "boot-one",
            &[
                (NO_SLICE, 100 * GB),
                ("system.slice", 10 * GB),
                ("build.slice", 5 * GB),
                ("the user's jobs.slice", 50 * GB),
            ],
        );
        let now = counts(
            "boot-one",
            &[
                (NO_SLICE, 1600 * GB),
                ("system.slice", 110 * GB),
                ("build.slice", 45 * GB),
                ("background.slice", 100 * GB),
                ("the user's agents.slice", 200 * GB),
                ("the user's jobs.slice", 350 * GB),
            ],
        );
        assert_eq!(
            day(&now, Some(&then)),
            [
                "1.5 TB of the kernel's 2.2 TB charged to no slice",
                "most after it: the user's jobs.slice 0.3 TB, the user's agents.slice 0.2 TB, \
                 background.slice 0.1 TB",
            ],
            "a slice new since counted from other than nought, one under 50 GB was named, \
             or ties left name order"
        );
    }

    #[test]
    fn a_day_with_no_slice_past_fifty_gigabytes_says_only_the_share_charged_to_none() {
        let then = counts("boot-one", &[(NO_SLICE, 0), ("system.slice", GB)]);
        let now = counts(
            "boot-one",
            &[(NO_SLICE, 900 * GB), ("system.slice", 50 * GB)],
        );
        assert_eq!(
            day(&now, Some(&then)),
            ["0.9 TB of the kernel's 0.9 TB charged to no slice"],
            "a slice that wrote 49 GB in the day was named"
        );
    }

    #[test]
    fn a_day_that_cant_be_read_by_slice_says_why_and_names_none() {
        let now = counts("boot-two", &[(NO_SLICE, 9 * GB), ("system.slice", 4 * GB)]);
        let same = |wrote: &[(&str, u64)]| counts("boot-two", wrote);
        for (then, why) in [
            (None, "no counts by slice were kept a day ago"),
            (
                Some(counts("boot-one", &[(NO_SLICE, GB)])),
                "the machine booted within the day",
            ),
            (
                Some(same(&[(NO_SLICE, GB), ("build.slice", GB)])),
                "build.slice is gone since a day ago",
            ),
            (
                Some(same(&[(NO_SLICE, GB), ("system.slice", 5 * GB)])),
                "system.slice counts less than a day ago",
            ),
        ] {
            assert_eq!(
                day(&now, then.as_ref()),
                [format!("by slice unread: {why}")],
                "a day unreadable by slice named one, or gave another reason"
            );
        }
    }

    #[test]
    fn counts_kept_read_back_as_they_were_and_another_shape_reads_as_none() {
        let kept = counts("boot-one", &[(NO_SLICE, 7), ("system.slice", 3)]);
        assert_eq!(
            Slices::from_kept(&kept.kept()),
            Some(kept),
            "the counts kept didn't read back as they were"
        );
        for other in [
            json!({"wrote": {"system.slice": 3}}),
            json!({"boot": "boot-one", "wrote": {"system.slice": "three"}}),
            json!({"boot": "boot-one"}),
            json!("boot-one"),
        ] {
            assert_eq!(
                Slices::from_kept(&other),
                None,
                "{other} read as counts by slice"
            );
        }
    }
}
