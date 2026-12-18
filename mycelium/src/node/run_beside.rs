//! A run that a machine beside this one asked. Its link's end let it and
//! marked it `proven` ([`Run::proven`]); a node that keeps which machine
//! made it believes that mark only of a link's end, and holds the run to
//! what is here. It names nothing of where it runs, so this machine alone
//! chooses, from its quest's id. It is counted apart from what is asked on
//! this machine, so no machine beside fills a machine its own sessions work
//! on. And it is stopped once it says too much or goes too long, so a
//! machine is owed no more of a sibling's run than these bounds. The count
//! and the bounds are of the run whole: what it started and left going in
//! its process group as it ended goes with it
//! ([`crate::run::here_without`]), and only what left that group is its
//! fence's to end. An act such a machine asks ([`super::acted`]) is
//! believed, weighed, counted and bounded so too, under no hypha: it
//! runs what this machine declares and enters no scratch.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

use tokio::sync::mpsc;

use super::spares::Ground;
use crate::facts::RunsBeside;
use crate::placement::Need;
use crate::wire::{Cores, Ran, Run};

/// How many runs one machine beside is run at once.
const AT_ONCE: usize = 4;

/// How many runs all the machines beside are run at once.
const AT_ONCE_FOR_ALL: usize = 8;

/// The most bytes such a run says, on its two outputs together.
const SAYS_AT_MOST: usize = 16 * 1024 * 1024;

/// How long such a run goes at most.
const GOES_AT_MOST: Duration = Duration::from_secs(2 * 60 * 60);

/// How many runs go here for each machine beside, and how many were taken
/// since this node started.
#[derive(Debug, Default)]
pub(super) struct Going {
    /// Those going now, by the machine that asked.
    machines: BTreeMap<String, usize>,
    /// How many were taken, each counted once as it began.
    taken: u64,
}

/// Why one more run isn't counted: as many go already for the machine
/// that asked as one is run at once, or for all such machines.
pub(super) enum Full {
    /// How many go for the machine that asked.
    Its(usize),
    /// How many go for every machine counted here.
    All(usize),
}

impl Going {
    /// Counts one more run going for `machine`, until it is said
    /// [`Self::ended`].
    ///
    /// # Errors
    ///
    /// When [`AT_ONCE`] go for it already, or [`AT_ONCE_FOR_ALL`] for
    /// all the machines beside, saying which.
    pub(super) fn takes(&mut self, machine: &str) -> Result<(), String> {
        self.counts(machine).map_err(|full| match full {
            Full::Its(its) => format!(
                "{its} runs for it go here already, the most one room beside is run at once"
            ),
            Full::All(all) => format!(
                "{all} runs for rooms beside go here already, the most they are run at once"
            ),
        })
    }

    /// Counts one more run going for `machine`, as [`Self::takes`]
    /// does, for an asker that says the refusal in its own words: a
    /// worker this machine dialled is counted here with the machines
    /// beside, in the same four and eight.
    ///
    /// # Errors
    ///
    /// When as many go already, saying which count is full.
    pub(super) fn counts(&mut self, machine: &str) -> Result<(), Full> {
        let going = &mut self.machines;
        let its = going.get(machine).copied().unwrap_or(0);
        if its >= AT_ONCE {
            return Err(Full::Its(its));
        }
        let all: usize = going.values().sum();
        if all >= AT_ONCE_FOR_ALL {
            return Err(Full::All(all));
        }
        *going.entry(machine.to_owned()).or_default() += 1;
        Ok(())
    }

    /// Counts one more run taken: one [`Self::takes`] counted that
    /// now begins, so one refused once its place was counted is none.
    pub(super) fn began(&mut self) {
        self.taken = self.taken.saturating_add(1);
    }

    /// What this machine says of them in its own facts: how many go
    /// now for each machine and how many were taken; nothing where none
    /// was, as a node from before this said nothing.
    pub(super) fn said(&self) -> Option<RunsBeside> {
        let count = |going: &usize| u32::try_from(*going).unwrap_or(u32::MAX);
        (self.taken > 0).then(|| RunsBeside {
            going: (self.machines.iter())
                .map(|(machine, going)| (machine.clone(), count(going)))
                .collect(),
            ran: self.taken,
        })
    }

    /// Counts one run fewer going for `machine`.
    pub(super) fn ended(&mut self, machine: &str) {
        if let Some(count) = self.machines.get_mut(machine) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.machines.remove(machine);
            }
        }
    }
}

/// The seconds a laid run a machine beside asks may run, where it
/// asks `asked`: no longer than such a run goes for at the most.
pub(super) fn life(asked: u64) -> u64 {
    asked.min(GOES_AT_MOST.as_secs())
}

/// What `run`, marked as one a machine beside asked of the machine `here`,
/// says that a link's end hands on of none ([`crate::link`] lets a run
/// that names no folder and a quest, that the person didn't ask, that
/// needs nothing of a machine but that it is this one, which its end
/// pins it to, and declares no fence): the first of them, or nothing
/// where it says none. What it tolerates is its own to say, as any
/// run's. The mark is all that lets such a run go, so
/// one that says more than the mark covers runs nothing, and none is
/// mended to fit. Who it says asks isn't among them: a node that
/// keeps its maker takes any other machine's run as a strictly fenced
/// agent's whatever it says. An act ([`Run::act`]) that names no command
/// and runs at no commit names no hypha and misses none: its end
/// hands it on under none, since it brings of its asker's only the
/// one word its row says it takes, which this machine judges as for
/// any asker.
pub(super) fn misses(run: &Run, here: &str) -> Option<String> {
    let here_alone = |need: &Need| matches!(need, Need::Machine(name) if name == here);
    let needs = &run.work.needs;
    let act = run.act.is_some() && run.command.is_empty() && run.commit.is_none();
    let missed = if run.folder.is_some() {
        "names a folder to run in, which this machine alone chooses"
    } else if run.quest.is_none() && !act {
        "names no hypha"
    } else if run.asked_by.is_some() {
        "is said asked by the person"
    } else if needs.is_empty() || !needs.iter().all(here_alone) {
        return Some(format!("needs other of a machine than that it is {here}"));
    } else if !run.work.prefers.is_empty() {
        "prefers something of a machine"
    } else if run.work.fence.is_some() {
        "declares a fence"
    } else {
        return None;
    };
    Some(missed.to_owned())
}

/// Which launcher the run `asked` goes through, and what it is told:
/// where it is one a worker machine beside asked, `beside`, the cores
/// it says beside its work ([`Run::cores`]), none where it says none,
/// and nothing at all of a run no such machine asked, which goes
/// through no such launcher; and whether it is a stranger's.
pub(super) fn told(beside: bool, asked: &Run) -> (Option<Told>, bool) {
    let told = beside.then_some(Told(asked.cores));
    (told, asked.stranger.is_strangers())
}

/// What the launcher of a worker machine beside's run is told of
/// it: the cores it said, none where it said none.
#[derive(Clone, Copy, Debug)]
pub(super) struct Told(pub(super) Option<Cores>);

/// Hands on what a machine beside's run says, from `said`, until it says
/// how it ended, its reader lets go, it has said more than [`SAYS_AT_MOST`]
/// bytes or [`GOES_AT_MOST`] has passed. Either bound stops it, as its
/// reader letting go does, by letting `said` go, and its reader is told
/// which as its end; no piece past the bound is handed on.
pub(super) fn bounded(mut said: mpsc::Receiver<Ran>) -> mpsc::Receiver<Ran> {
    let (ran, heard) = mpsc::channel(crate::run::BACKLOG);
    tokio::spawn(async move {
        let handing = async {
            let mut left = SAYS_AT_MOST;
            while let Some(next) = said.recv().await {
                let Some(less) = left.checked_sub(size(&next)) else {
                    return Some(
                        "it said more than 16 MiB, the most a room beside's run says, so it \
                         was stopped",
                    );
                };
                left = less;
                let ends = next.ends();
                if ran.send(next).await.is_err() || ends {
                    break;
                }
            }
            None
        };
        let stopped = tokio::select! {
            stopped = handing => stopped,
            () = ran.closed() => None,
            () = tokio::time::sleep(GOES_AT_MOST) => Some(
                "it ran longer than two hours, the most a room beside's run goes, so it was \
                 stopped",
            ),
        };
        // Stopped before its reader is told, which may be slow to
        // take it.
        drop(said);
        if let Some(why) = stopped {
            let _ = ran.send(Ran::Failed(why.to_owned())).await;
        }
    });
    heard
}

/// What is wrong with `ground`, where the folder a worker machine
/// beside's run `asked` enters was judged to stand, told `temporary`:
/// nothing where it is the folder this machine chose for the run
/// itself ([`stands_in`]). That is the folder its commit was laid in
/// for a run at a commit, which names it by then, and the scratch of
/// its quest, or the one kept for that machine, for any other.
pub(super) fn strays(
    asked: &Run,
    ground: Option<&Ground>,
    temporary: Option<&Path>,
) -> Option<&'static str> {
    let (chosen, other) = if asked.commit.is_some() {
        let other = "the folder it would enter isn't the one its commit was laid in";
        (asked.folder.as_deref(), other)
    } else if asked.made_alike {
        // One let on which machine made both machines has no quest's
        // scratch, so it is told of its machine's.
        let other = "the folder it would enter isn't the scratch kept for that room itself";
        (temporary, other)
    } else {
        (
            temporary,
            "the folder it would enter isn't the scratch of its hypha itself",
        )
    };
    (!stands_in(ground, temporary, chosen)).then_some(other)
}

/// Whether `ground`, where the folder a machine beside's run enters was
/// judged to stand, is `chosen` itself, a folder in or at `temporary`,
/// the scratch it is told: in no work tree, and the folder of that
/// very name by the kernel's own path for what was opened, below no
/// link. The scratch is told as a path, which a session of that quest
/// may change before the run enters it, and a commit is laid by a
/// program that may leave a link where its folder should be, so what
/// was entered is read again.
fn stands_in(ground: Option<&Ground>, temporary: Option<&Path>, chosen: Option<&Path>) -> bool {
    let (Some(Ground::Plain(entered)), Some(temporary), Some(chosen)) = (ground, temporary, chosen)
    else {
        return false;
    };
    // The scratch they all lie in, two above: `<scratch>/<quest>/tmp`.
    let Some(scratch) = temporary.ancestors().nth(2) else {
        return false;
    };
    let Ok(below) = chosen.strip_prefix(scratch) else {
        return false;
    };
    fs::canonicalize(scratch).is_ok_and(|real| real.join(below) == *entered)
}

/// How many bytes of a run's output `ran` carries, read of its base64:
/// three for each four letters, less its padding.
fn size(ran: &Ran) -> usize {
    let (Ran::Out(piece) | Ran::Err(piece)) = ran else {
        return 0;
    };
    let padding = piece.bytes().rev().take_while(|byte| *byte == b'=').count();
    (piece.len() / 4 * 3).saturating_sub(padding)
}
