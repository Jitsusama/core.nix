//! What every cgroup holds at one moment, and which grew between two:
//! behind whom a stall of the apps was (src/stalls.rs), and which app
//! waited.
//!
//! A cgroup's memory.current holds all below it too, so what it holds
//! itself is that less its children's: a program's own memory, or, for
//! a slice, the cache of the files that units since ended read, which
//! the kernel leaves to the cgroup above. It's one small file a cgroup,
//! 1.9 ms over the 105 of a machine in the cloud, and no memory.stat,
//! which the kernel adds up across the processors to say.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::pressure;

/// The least a cgroup's memory grows by to be named, 16 MiB: under it,
/// two files of one reading read milliseconds apart differ by as much.
const GREW: u64 = 16 << 20;

/// How many cgroups that grew, and programs that waited, a stall names.
const NAMED: usize = 3;

/// What every cgroup holds at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reading {
    /// Unix nanoseconds.
    pub at: i64,
    /// The bytes each cgroup holds that none below it does, by its path.
    pub held: BTreeMap<String, u64>,
    /// How long each program in the slice has waited for memory, in
    /// microseconds, by its cgroup's path.
    pub waited: BTreeMap<String, u64>,
}

impl Reading {
    /// The cgroups below `root` as they stand at `at`, with the programs
    /// of the slice in the folder `slice`.
    pub fn of(root: &Path, slice: &Path, at: i64) -> Self {
        let mut reading = Reading {
            at,
            ..Reading::default()
        };
        let cgroups = root.join("sys/fs/cgroup");
        reading.walk(&cgroups, &cgroups, slice);
        reading
    }

    /// Takes what the cgroup in `dir` and each below it holds, and how
    /// long each program in `slice` has waited, and gives what `dir`
    /// holds in all. A cgroup's own share is read after its children's,
    /// so the two are as near in time as they can be.
    fn walk(&mut self, cgroups: &Path, dir: &Path, slice: &Path) -> u64 {
        let below = below(dir);
        let name = || name(cgroups, dir);
        if below.is_empty()
            && dir.starts_with(slice)
            && dir != slice
            && let Some(waited) = wait(dir)
        {
            self.waited.insert(name(), waited);
        }
        let children: u64 = below.iter().map(|dir| self.walk(cgroups, dir, slice)).sum();
        // The root, a cgroup without the memory controller and one that
        // ended since its folder was listed say no figure, and aren't
        // among the cgroups that hold memory; what's below one of them
        // still counts to the cgroup above it.
        let holds: Option<u64> = fs::read_to_string(dir.join("memory.current"))
            .ok()
            .and_then(|bytes| bytes.trim().parse().ok());
        if let Some(holds) = holds {
            self.held.insert(name(), holds.saturating_sub(children));
        }
        holds.unwrap_or(children)
    }

    /// The cgroups whose memory grew most since `before`, each with the
    /// bytes it grew by, largest first. One that wasn't there then grew
    /// by all it holds. One that's gone since left what it held to the
    /// nearest cgroup above it that's still there, which is no growth of
    /// that one's: units come and go 200 a minute, and a slice would
    /// otherwise grow by the cache of each that ended.
    pub fn grew(&self, before: &Reading) -> Vec<(String, u64)> {
        let mut then = before.held.clone();
        for (gone, left) in &before.held {
            if self.held.contains_key(gone) {
                continue;
            }
            let heir = above(gone).find(|cgroup| self.held.contains_key(*cgroup));
            if let Some(held) = heir.and_then(|heir| then.get_mut(heir)) {
                *held += left;
            }
        }
        most(&self.held, &then, GREW)
    }

    /// The slice's programs that waited most since `before`, each with
    /// its microseconds, longest first. `seen` is what each had waited
    /// as the stalled seconds read it, so one that ended before this
    /// reading is named by that, and one started again by both its runs.
    pub fn stalled(&self, before: &Reading, seen: &Waits) -> Vec<(String, u64)> {
        let mut seen = seen.clone();
        seen.read(&self.waited);
        most(&seen.all(), &before.waited, 1)
    }
}

/// How long each program of a slice has waited, by its cgroup's path,
/// over readings taken one after another. A cgroup's total only rises,
/// so one that fell is another cgroup under the name of one that ended,
/// a unit started again, and what the ended one had waited is kept
/// beside it. A program gone since a reading keeps its last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waits {
    /// What each cgroup had waited when last read, in microseconds.
    pub last: BTreeMap<String, u64>,
    /// What the cgroups that bore each name before that one had waited.
    pub ended: BTreeMap<String, u64>,
}

impl Waits {
    /// Takes what each program says it has waited `now`.
    pub fn read(&mut self, now: &BTreeMap<String, u64>) {
        for (program, us) in now {
            if let Some(then) = self.last.insert(program.clone(), *us)
                && *us < then
            {
                *self.ended.entry(program.clone()).or_default() += then;
            }
        }
    }

    /// What every cgroup that bore each name has waited in all.
    fn all(&self) -> BTreeMap<String, u64> {
        let ended = |program| self.ended.get(program).copied().unwrap_or(0);
        self.last
            .iter()
            .map(|(program, us)| (program.clone(), us + ended(program)))
            .collect()
    }
}

/// How long each program in the folder `slice` has waited for memory, in
/// microseconds, by its cgroup's path below `root`'s cgroups: the
/// slice's own files and no other cgroup's, which a stalled second can
/// afford where every cgroup's it can't.
pub fn waited(root: &Path, slice: &Path) -> BTreeMap<String, u64> {
    let mut waited = BTreeMap::new();
    let mut left = vec![slice.to_path_buf()];
    while let Some(dir) = left.pop() {
        let below = below(&dir);
        if below.is_empty()
            && dir != slice
            && let Some(us) = wait(&dir)
        {
            waited.insert(name(&root.join("sys/fs/cgroup"), &dir), us);
        }
        left.extend(below);
    }
    waited
}

/// The cgroups directly below the one in `dir`.
fn below(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// The cgroup in `dir` by its path below `cgroups`.
fn name(cgroups: &Path, dir: &Path) -> String {
    dir.strip_prefix(cgroups)
        .unwrap_or(dir)
        .display()
        .to_string()
}

/// How long the program in `dir` has waited for memory, where it says.
fn wait(dir: &Path) -> Option<u64> {
    // A program that ended since its folder was listed, or one the
    // kernel keeps no pressure for, waited for nothing to name.
    let pressure = fs::read_to_string(dir.join("memory.pressure")).ok()?;
    Some(pressure::totals(&pressure)?.some)
}

/// The few of `now` that rose most since `then`, by `least` or more.
fn most(
    now: &BTreeMap<String, u64>,
    then: &BTreeMap<String, u64>,
    least: u64,
) -> Vec<(String, u64)> {
    let mut rises: Vec<(String, u64)> = now
        .iter()
        .map(|(name, now)| {
            let then = then.get(name).copied().unwrap_or(0);
            (name.clone(), now.saturating_sub(then))
        })
        .filter(|(_, rise)| *rise >= least)
        .collect();
    rises.sort_by_key(|(_, rise)| std::cmp::Reverse(*rise));
    rises.truncate(NAMED);
    rises
}

/// The cgroups above `cgroup`, nearest first.
fn above(cgroup: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(cgroup), |below| Some(below.rsplit_once('/')?.0)).skip(1)
}

/// A cgroup by the last two parts of its path, its slice and itself, as
/// the programs holding most memory are named (src/pressure.rs). One
/// that isn't below an account's manager is said to be the machine's:
/// the machine and the account each have a background.slice, and a unit
/// of the same name in each.
pub fn short(cgroup: &str) -> String {
    let parts: Vec<&str> = cgroup.rsplit('/').take(2).collect();
    let name = parts.into_iter().rev().collect::<Vec<_>>().join("/");
    let managed = above(cgroup).any(|cgroup| {
        let unit = cgroup.rsplit('/').next().unwrap_or(cgroup);
        unit.starts_with("user@") && unit.ends_with(".service")
    });
    if managed {
        name
    } else {
        format!("the machine's {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::{MANAGER, MIB, Machine, pressure};

    fn read(machine: &Machine) -> Reading {
        Reading::of(machine.root(), &machine.apps(), 7)
    }

    #[test]
    fn a_reading_says_when_it_was_taken() {
        assert_eq!(read(&Machine::new()).at, 7);
    }

    // A slice's figure holds its children's, so what it holds itself is
    // the rest: what programs that ended left it. One that holds nothing
    // of its own is there all the same; the manager, which says no
    // figure here, isn't, and what's below it still isn't user.slice's
    // own.
    #[test]
    fn each_cgroup_holds_what_none_below_it_does() {
        let machine = Machine::new();
        let background = format!("{MANAGER}/background.slice");
        machine
            .holds("system.slice", 40 * MIB)
            .holds("system.slice/sshd.service", 40 * MIB)
            .holds("user.slice", 1000 * MIB)
            .holds(&background, 900 * MIB)
            .holds(&format!("{background}/quest-backup.service"), 600 * MIB)
            .holds(&format!("{background}/cadence.service"), 100 * MIB);

        let held = read(&machine).held;

        assert_eq!(
            held.into_iter().collect::<Vec<_>>(),
            [
                ("system.slice".to_owned(), 0),
                ("system.slice/sshd.service".to_owned(), 40 * MIB),
                ("user.slice".to_owned(), 100 * MIB),
                (background.clone(), 200 * MIB),
                (format!("{background}/cadence.service"), 100 * MIB),
                (format!("{background}/quest-backup.service"), 600 * MIB),
            ]
        );
    }

    // Read with every cgroup, as a stall ends, or the slice's alone, as
    // a stalled second does: the same programs, and none outside it.
    #[test]
    fn each_program_in_the_slice_says_how_long_it_waited() {
        let machine = Machine::new();
        let app = format!("{MANAGER}/app.slice");
        let file = |cgroup: &str| format!("sys/fs/cgroup/{cgroup}/memory.pressure");
        machine
            .says(&file(&app), &pressure(9000))
            .says(&file(&format!("{app}/app-slack.scope")), &pressure(5901))
            .says(
                &file(&format!("{app}/app-dbus.slice/dbus.service")),
                &pressure(3),
            )
            .says(
                &file(&format!("{MANAGER}/jobs.slice/a.service")),
                &pressure(8),
            )
            .says(&file("system.slice/sshd.service"), &pressure(77));

        let alone = waited(machine.root(), &machine.apps());
        let waited = read(&machine).waited;

        assert_eq!(alone, waited);
        assert_eq!(
            waited.into_iter().collect::<Vec<_>>(),
            [
                (format!("{app}/app-dbus.slice/dbus.service"), 3),
                (format!("{app}/app-slack.scope"), 5901),
            ]
        );
    }

    fn reading(held: &[(&str, u64)], waited: &[(&str, u64)]) -> Reading {
        let map = |pairs: &[(&str, u64)]| {
            pairs
                .iter()
                .map(|(name, amount)| ((*name).to_owned(), *amount))
                .collect()
        };
        Reading {
            held: map(held),
            waited: map(waited),
            ..Reading::default()
        }
    }

    // One born since grew by all it holds, one gone since by nothing, and
    // growth under 16 MiB is two files read a moment apart.
    #[test]
    fn a_cgroup_that_grew_by_16_mib_or_more_is_named_largest_first() {
        let before = reading(
            &[
                ("a/steady.service", 500 * MIB),
                ("a/grows.service", 100 * MIB),
                ("a/gone.service", 900 * MIB),
                ("a/shrinks.service", 300 * MIB),
                ("a/barely.service", 10 * MIB),
                ("a/least.service", 4 * MIB),
            ],
            &[],
        );
        let after = reading(
            &[
                ("a/steady.service", 500 * MIB),
                ("a/grows.service", 164 * MIB),
                ("a/shrinks.service", 100 * MIB),
                ("a/barely.service", 26 * MIB - 1),
                ("a/born.scope", 1312 * MIB),
                ("a/least.service", 20 * MIB),
            ],
            &[],
        );

        let grew = after.grew(&before);

        assert_eq!(
            grew,
            [
                ("a/born.scope".to_owned(), 1312 * MIB),
                ("a/grows.service".to_owned(), 64 * MIB),
                ("a/least.service".to_owned(), 16 * MIB),
            ]
        );
    }

    // The jobs slice held 100 MiB of its own and two units under it 900
    // and 50; both ended, one of them a slice down, and the slice holds
    // their cache now, with 30 MiB a unit born and gone between the two
    // readings left it: 30 MiB grew, not 980.
    #[test]
    fn what_a_cgroup_gone_since_left_the_one_above_it_is_no_growth_of_that_one() {
        let before = reading(
            &[
                ("u/jobs.slice", 100 * MIB),
                ("u/jobs.slice/run-1.scope", 900 * MIB),
                ("u/jobs.slice/tier.slice", 0),
                ("u/jobs.slice/tier.slice/run-2.scope", 50 * MIB),
            ],
            &[],
        );
        let after = reading(&[("u/jobs.slice", 1080 * MIB)], &[]);

        let grew = after.grew(&before);

        assert_eq!(grew, [("u/jobs.slice".to_owned(), 30 * MIB)]);
    }

    #[test]
    fn no_more_than_three_cgroups_that_grew_are_named() {
        let grown: Vec<(String, u64)> = (1..=5)
            .map(|n| (format!("a/{n}.scope"), n * 100 * MIB))
            .collect();
        let held: Vec<(&str, u64)> = grown.iter().map(|(name, b)| (name.as_str(), *b)).collect();

        let grew = reading(&held, &[]).grew(&Reading::default());

        let names: Vec<&str> = grew.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["a/5.scope", "a/4.scope", "a/3.scope"]);
    }

    // The machine and the account each run a guard in a slice named
    // background.slice, and at 05:45Z on 18 December 2026 a stall named
    // «background.slice/disk-guard.service» for one of them, which the
    // guard's keeper couldn't tell from the other.
    #[test]
    fn a_cgroup_outside_an_account_s_manager_is_named_as_the_machine_s() {
        let named: Vec<String> = [
            format!("{MANAGER}/background.slice/disk-guard.service"),
            "background.slice/disk-guard.service".to_owned(),
            format!("{MANAGER}/app.slice/app-dbus.slice/dbus.service"),
            "system.slice".to_owned(),
            MANAGER.to_owned(),
        ]
        .iter()
        .map(|cgroup| short(cgroup))
        .collect();

        assert_eq!(
            named,
            [
                "background.slice/disk-guard.service",
                "the machine's background.slice/disk-guard.service",
                "app-dbus.slice/dbus.service",
                "the machine's system.slice",
                "the machine's user-1000.slice/user@1000.service",
            ]
        );
    }

    // At 05:45Z on 18 December 2026 the apps waited 6,159 µs and the
    // stall named no app: the one that waited had ended by the reading
    // the stall took as it ended. One a stalled second saw is named by
    // what it had waited then, and one seen both then and at the end by
    // the later.
    #[test]
    fn an_app_that_ended_before_the_stall_did_is_named_by_what_a_stalled_second_saw() {
        let before = reading(&[], &[("app.slice/slack.scope", 100)]);
        let seen = Waits {
            last: [
                ("app.slice/short.service".to_owned(), 6159),
                ("app.slice/slack.scope".to_owned(), 110),
            ]
            .into(),
            ..Waits::default()
        };
        let after = reading(&[], &[("app.slice/slack.scope", 130)]);

        let stalled = after.stalled(&before, &seen);

        assert_eq!(
            stalled,
            [
                ("app.slice/short.service".to_owned(), 6159),
                ("app.slice/slack.scope".to_owned(), 30),
            ]
        );
    }

    // A unit started again before a stall's first stalled second, or
    // twice inside one: each fall adds what the ended cgroup had waited.
    #[test]
    fn a_total_that_fell_adds_to_what_the_cgroups_before_it_had_waited() {
        let mut waits = Waits::default();

        for us in [9000, 9500, 300, 450, 20] {
            waits.read(&[("app.slice/a.service".to_owned(), us)].into());
        }

        assert_eq!(
            waits.all(),
            [("app.slice/a.service".to_owned(), 9500 + 450 + 20)].into()
        );
    }

    #[test]
    fn the_programs_that_waited_at_all_are_named_longest_first() {
        let before = reading(
            &[],
            &[
                ("app.slice/quiet.scope", 40),
                ("app.slice/slack.scope", 100),
            ],
        );
        let after = reading(
            &[],
            &[
                ("app.slice/quiet.scope", 40),
                ("app.slice/slack.scope", 101),
                ("app.slice/chrome.scope", 5901),
            ],
        );

        let stalled = after.stalled(&before, &Waits::default());

        assert_eq!(
            stalled,
            [
                ("app.slice/chrome.scope".to_owned(), 5901),
                ("app.slice/slack.scope".to_owned(), 1),
            ]
        );
    }
}
