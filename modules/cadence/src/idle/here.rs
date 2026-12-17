//! What a tick reads of the machine it runs on, beside the mesh's
//! folders: how busy the machine is, and which sessions its node says it
//! holds. The tick ran
//! on the person's machine alone until 17 December, where a presence's
//! owner is the session's own pi or its host. On a machine a node made,
//! a presence is the node's to write and its owner is the node, so a
//! pid asked whether it is a pi answered no for every session there, and
//! none had been asked since 10 December: 33 idle cells nobody leads
//! stood unasked at 02:29Z on the 17th. So a session runs here by what
//! this machine's node says of it, where the tick is told a realm to ask
//! (GEC99M bd49c6e1, KP0L6A 13d6148e).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::watch::down;

/// How busy a machine is at a tick: its load over the last minute, as
/// `/proc/loadavg` opens, and the processors the machine has online.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Load {
    pub one: f64,
    pub processors: u32,
}

impl Load {
    /// The load `loadavg` says, a `/proc/loadavg`'s text, on a machine
    /// of so many `processors`; none where it opens with no number, or
    /// the machine names no processor, since a bound unread holds
    /// nothing.
    #[must_use]
    pub fn parsed(loadavg: &str, processors: u32) -> Option<Self> {
        let one: f64 = loadavg.split_whitespace().next()?.parse().ok()?;
        (one.is_finite() && one >= 0.0 && processors > 0).then_some(Self { one, processors })
    }

    /// Whether the machine is too busy for a tick to ask as it would:
    /// its load at or over half its processors. Each session asked
    /// starts a turn, and on a machine already working half its
    /// processors a turn more slows every one under way, so the tick
    /// holds its asks and the first tick under makes them. One is asked
    /// through it all the same, the longest idle, once idle two hours
    /// (`asks::wakes`): a machine that builds all day is over its bound
    /// all day, 42.38 and 47.55 on 48 processors an hour apart on 17
    /// December, and nothing may hide a stopped session for good
    /// (CGFUHT 51d0f219).
    #[must_use]
    pub fn holds(self) -> bool {
        self.one * 2.0 >= f64::from(self.processors)
    }

    /// How the journal's line of a tick this load holds opens: the load
    /// and the processors. `words::held` ends it with how many asks
    /// were held and whether one was made through it.
    #[must_use]
    pub fn said(self) -> String {
        format!(
            "cadence: this machine's load is {:.2} on {} processors, at or over half of them",
            self.one, self.processors
        )
    }

    /// This machine's load now, on the processors it has online, said
    /// to the journal by `journal` where it can't be read.
    fn read(journal: &mut impl FnMut(&str)) -> Option<Self> {
        Self::read_from(
            Path::new("/proc/loadavg"),
            Path::new("/sys/devices/system/cpu/online"),
            journal,
        )
    }

    /// The load the file `loadavg` says, on the processors the file
    /// `processors` says are online, each as the kernel keeps it. The
    /// processors are the machine's, as its load is, and never those
    /// the tick's own process may use: a unit bounded to one
    /// processor is told it has one, and one in a slice bounded to
    /// eight is told eight. The first tick a made machine ran, on 17
    /// December, under such a bound, said «47.83 on 1 processors» on a
    /// machine of 48, which would hold every ask at any load of a half
    /// or more, and the person's machine, of 16, ran its tick in a
    /// slice of eight (CGFUHT f16d0038). Where either can't be read,
    /// as on a machine with no `/proc`, there is no load, the journal
    /// is told why, and no ask is held: never a count guessed.
    fn read_from(
        loadavg: &Path,
        processors: &Path,
        journal: &mut impl FnMut(&str),
    ) -> Option<Self> {
        let said = |file: &Path| {
            fs::read_to_string(file).map_err(|err| format!("{}: {err}", file.display()))
        };
        let read = said(loadavg).and_then(|load| {
            let counted = said(processors)?;
            let count = online(&counted).ok_or_else(|| {
                let counted = counted.trim();
                format!("{} counts no processors: `{counted}`", processors.display())
            })?;
            Self::parsed(&load, count).ok_or_else(|| {
                let load = load.trim();
                format!("{} opens with no load: `{load}`", loadavg.display())
            })
        });
        read.map_err(|why| journal(&unread(&why))).ok()
    }
}

/// What the journal is told at a tick whose machine's load couldn't be
/// read, for `why`.
fn unread(why: &str) -> String {
    format!(
        "cadence: this machine's load couldn't be read ({why}), so no ask is held for it at \
         this tick."
    )
}

/// How many processors a machine has online, from what its kernel says
/// in `/sys/devices/system/cpu/online`: numbers and ranges of them
/// between commas, as `0-47` or `0-3,8-11`. None where it reads as
/// anything else, or as more than a count holds.
#[must_use]
pub fn online(said: &str) -> Option<u32> {
    said.trim().split(',').try_fold(0_u32, |count, part| {
        let (first, last) = part.split_once('-').unwrap_or((part, part));
        let first: u32 = first.parse().ok()?;
        let last: u32 = last.parse().ok()?;
        count.checked_add(last.checked_sub(first)?.checked_add(1)?)
    })
}

/// The states a node says of a session it holds that runs: at rest
/// between turns, or in one. One ended, or on a machine the node can't
/// reach, runs nowhere a line reaches.
const RUNS: [&str; 2] = ["idle", "busy"];

/// The sessions a node says run on the machine `here`, by id, from what
/// `mycelium sessions -o json` printed; none where that reads as no list
/// of sessions, so the caller can tell a node unread from one holding
/// nobody.
#[must_use]
pub fn held(said: &str, here: &str) -> Option<BTreeSet<String>> {
    let read: serde_json::Value = serde_json::from_str(said).ok()?;
    let sessions = read["Ok"]["Sessions"].as_array()?;
    Some(
        sessions
            .iter()
            .filter(|s| s["machine"].as_str() == Some(here))
            .filter(|s| {
                s["state"]
                    .as_str()
                    .is_some_and(|state| RUNS.contains(&state))
            })
            .filter_map(|s| s["id"].as_str().map(str::to_owned))
            .collect(),
    )
}

/// What a tick reads of its machine.
#[derive(Debug, Default)]
pub struct Here {
    /// How busy it is, where that could be read.
    pub load: Option<Load>,
    /// The sessions its node says run here, where the tick was told a
    /// realm to ask and the node answered: each runs whatever its
    /// presence's owner is. None where no node was asked, as on the
    /// person's machine, whose sessions are read by their pids alone.
    pub held: Option<BTreeSet<String>>,
    /// This boot's id, which a presence's owner names where its session
    /// runs here; none on a machine with no `/proc` to say one, where
    /// no presence reads as this boot's and nobody is asked.
    pub boot: Option<String>,
}

impl Here {
    /// This machine as a tick finds it, asking `realm`'s node which
    /// sessions it holds where a realm is named. A node that doesn't
    /// answer in the time every ask of one keeps, or answers no list,
    /// is said to the journal by `journal`: its sessions are then read
    /// by their pids alone, which on a machine a node made asks nobody.
    pub fn read(realm: Option<&str>, journal: &mut impl FnMut(&str)) -> Self {
        let held = realm.and_then(|realm| {
            let asked = ["--realm", realm, "sessions", "-o", "json"];
            let said = down::answer("mycelium", &asked, down::ASK_WITHIN);
            let held = said.map_err(|err| err.to_string()).and_then(|said| {
                held(&said, &terminal_kit::environment::machine())
                    .ok_or_else(|| "it answered no list of sessions".to_owned())
            });
            held.map_err(|why| {
                journal(&format!(
                    "cadence: the {realm} realm's node didn't say which sessions it holds \
                     here ({why}), so each is read by its presence's pid alone at this tick."
                ));
            })
            .ok()
        });
        // A machine with no `/proc`, as a Mac, names no boot: no
        // presence is of this boot there, so its tick asks nobody.
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").ok();
        Self {
            load: Load::read(journal),
            held,
            boot: boot.map(|id| id.trim().to_owned()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_is_too_busy_from_half_its_processors_up() {
        for (loadavg, processors, holds, why) in [
            (
                "23.99 18.93 37.31 5/1901 196",
                48,
                Some(false),
                "just under half",
            ),
            (
                "24.00 18.93 37.31 5/1901 196",
                48,
                Some(true),
                "half to the hundredth",
            ),
            (
                "42.38 27.06 30.08 30/3371 861",
                48,
                Some(true),
                "well over half",
            ),
            (
                "0.00 0.01 0.05 1/100 7",
                1,
                Some(false),
                "one processor at rest",
            ),
            (
                "0.50 0.01 0.05 1/100 7",
                1,
                Some(true),
                "one processor half busy",
            ),
            ("", 48, None, "no words"),
            ("busy 1 2", 48, None, "a word for a number"),
            ("NaN 1 2", 48, None, "no number at all"),
            ("-1.00 1 2", 48, None, "a load under nought"),
            ("1.00 1 2", 0, None, "a machine naming no processor"),
        ] {
            assert_eq!(
                Load::parsed(loadavg, processors).map(Load::holds),
                holds,
                "{why}: `{loadavg}` on {processors} processors"
            );
        }
    }

    #[test]
    fn a_busy_machine_is_said_with_its_load_and_its_processors() {
        let load = Load::parsed("42.38 27.06 30.08 30/3371 861", 48).expect("a load");
        assert_eq!(
            load.said(),
            "cadence: this machine's load is 42.38 on 48 processors, at or over half of them"
        );
    }

    #[test]
    fn a_machines_processors_are_those_its_kernel_says_are_online() {
        for (said, count, why) in [
            ("0-47\n", Some(48), "one range"),
            ("0\n", Some(1), "one processor"),
            ("0-3,8-11\n", Some(8), "two ranges"),
            ("0,2-3,7\n", Some(4), "numbers and a range"),
            ("", None, "no words"),
            ("\n", None, "a blank line"),
            ("3-1\n", None, "a range that ends before it begins"),
            ("0-many\n", None, "a word for a number"),
            ("0-3,\n", None, "a list that ends on a comma"),
            ("0-4294967295\n", None, "more than a count holds"),
        ] {
            assert_eq!(online(said), count, "{why}: `{}`", said.trim_end());
        }
    }

    #[test]
    fn a_load_is_read_on_the_machines_processors_whatever_its_own_process_may_use() {
        let folder = tempfile::tempdir().expect("a folder");
        let loadavg = folder.path().join("loadavg");
        let processors = folder.path().join("online");
        fs::write(&loadavg, "47.83 32.41 31.21 36/4913 1770261\n").expect("a load");
        // More processors than any machine these cases run on has, so
        // a count of what this process may use can't pass for it.
        fs::write(&processors, "0-999\n").expect("its processors");
        let mut journal = Vec::new();
        let read = Load::read_from(&loadavg, &processors, &mut |note: &str| {
            journal.push(note.to_owned());
        });
        assert_eq!(
            read.map(|load| (load.said(), load.holds())),
            Some((
                "cadence: this machine's load is 47.83 on 1000 processors, at or over half of \
                 them"
                    .to_owned(),
                false
            )),
            "a load wasn't read on the processors the machine's own file says are online"
        );
        assert_eq!(journal, Vec::<String>::new(), "a load read was said unread");
    }

    #[test]
    fn a_load_unread_holds_nothing_and_tells_the_journal_why() {
        let folder = tempfile::tempdir().expect("a folder");
        let loadavg = folder.path().join("loadavg");
        let processors = folder.path().join("online");
        let none = folder.path().join("none");
        fs::write(&loadavg, "47.83 32.41 31.21 36/4913 1770261\n").expect("a load");
        fs::write(&processors, "0-47\n").expect("its processors");
        let wordless = folder.path().join("wordless");
        fs::write(&wordless, "busy\n").expect("a file");
        let at = |file: &Path| file.display().to_string();
        for (load, count, why, which) in [
            (
                &none,
                &processors,
                format!("{}: No such file or directory (os error 2)", at(&none)),
                "a machine keeping no load",
            ),
            (
                &loadavg,
                &none,
                format!("{}: No such file or directory (os error 2)", at(&none)),
                "a machine whose processors no file counts",
            ),
            (
                &loadavg,
                &wordless,
                format!("{} counts no processors: `busy`", at(&wordless)),
                "a count that is no count",
            ),
            (
                &wordless,
                &processors,
                format!("{} opens with no load: `busy`", at(&wordless)),
                "a load that is no number",
            ),
        ] {
            let mut journal = Vec::new();
            let read = Load::read_from(load, count, &mut |note: &str| {
                journal.push(note.to_owned());
            });
            assert_eq!(read, None, "{which} was read as having a load");
            assert_eq!(
                journal,
                vec![format!(
                    "cadence: this machine's load couldn't be read ({why}), so no ask is held \
                     for it at this tick."
                )],
                "{which} didn't tell the journal why, once"
            );
        }
    }

    #[test]
    fn a_node_holds_here_each_session_it_says_runs_on_this_machine() {
        let said = serde_json::json!({"Ok": {"Sessions": [
            {"id": "s-idle", "machine": "worker-a", "state": "idle"},
            {"id": "s-busy", "machine": "worker-a", "state": "busy"},
            {"id": "s-ended", "machine": "worker-a", "state": "ended"},
            {"id": "s-lost", "machine": "worker-a", "state": "unreachable"},
            {"id": "s-there", "machine": "worker-b", "state": "idle"},
            {"id": "s-nowhere", "state": "idle"},
            {"machine": "worker-a", "state": "idle"},
        ]}})
        .to_string();
        let held_on = |machine: &str| held(&said, machine).map(|ids| ids.into_iter().collect());
        assert_eq!(
            held_on("worker-a"),
            Some(vec!["s-busy".to_owned(), "s-idle".to_owned()]),
            "a node's sessions at rest or in a turn on this machine weren't the ones held \
             here, or one ended, unreachable or on another machine was"
        );
        assert_eq!(
            held_on("laptop"),
            Some(Vec::<String>::new()),
            "a node naming no session on this machine wasn't read as holding nobody here"
        );
        for (said, why) in [
            ("", "no words"),
            ("{\"Err\": \"no node\"}", "an error"),
            ("{\"Ok\": {\"Sessions\": 4}}", "a number for its sessions"),
        ] {
            assert_eq!(
                held(said, "worker-a"),
                None,
                "{why} read as a list of sessions"
            );
        }
    }
}
