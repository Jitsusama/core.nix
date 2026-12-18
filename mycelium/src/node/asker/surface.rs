//! Which of the person's surfaces asks, as the node proves it. A
//! sprout says a surface by one word, and the word is kept only
//! where the process at its connection is the one program this
//! machine declares as proving its surfaces
//! ([`crate::declared::ProvesSurfaces`]), running in the unit it
//! declares for it, and is the person's by every other mark. That
//! program answers for each surface that asks through it; the node
//! proves it alone. A word the node can't prove is dropped, its log
//! saying why, and the ask goes on as one that named no surface.
//!
//! One word of a sprout's is proved by less: `command`, which the
//! `mycelium sprout` command says where the person asks and no
//! session does. Whatever program of the person's says it to the
//! node's own socket is a command of theirs, so the node keeps it of
//! any asker that is the person's by every mark and is still the
//! process that connected, on every machine alike
//! ([`of_a_sprout`]). One such asker is a session's all the same, a
//! process in a service a command started
//! ([`persons::commanded`]), and the word is dropped of it.
//!
//! As the rest of who asks, this is a fence against habit and
//! mistakes, not a boundary: a process of the account that no fence
//! holds can set itself in that unit and run that program.

use std::fs;
use std::path::Path;

use super::{Processes, persons, unit};
use crate::declared::{Declared, NotKnown, ProvesSurfaces};
use crate::wire::{By, Sprout};

/// What the node reads of the surface a sprout says asks it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::node) enum Read {
    /// The surface it names asks it: its asker runs in `unit` as the
    /// program this machine declares.
    Proved { surface: String, unit: String },
    /// The word is dropped, and `why`.
    Dropped { surface: String, why: String },
    /// What it said is no word a surface is named by, which a log
    /// says none of, and is dropped.
    Misnamed,
}

impl Read {
    /// The one line the node's log says of it, of `ask`, the ask that
    /// said it: a sprout or a steer.
    pub(in crate::node) fn line(&self, ask: &str) -> String {
        /// How an ask whose word is dropped goes on.
        const GOES_ON: &str = "it goes on as one that named no surface";
        match self {
            Self::Proved { surface, unit } => format!(
                "a {ask} is asked by the surface {surface}: its asker runs in the unit {unit} \
                 as the program this machine declares as proving its surfaces"
            ),
            Self::Dropped { surface, why } => format!(
                "a {ask} says the surface {surface} asks it, and the word is dropped: {why}; \
                 {GOES_ON}"
            ),
            Self::Misnamed => format!(
                "a {ask} names the surface that asks it in no word of lowercase letters, \
                 {} at most, and the word is dropped; {GOES_ON}",
                Sprout::SURFACE_LONGEST
            ),
        }
    }

    /// What is read of the surface `said` where its asker couldn't
    /// be read at all, as `why` says: dropped, as a word the node
    /// can't prove is.
    pub(in crate::node) fn unread(said: String, why: String) -> Self {
        if !Sprout::is_a_surface(&said) {
            return Self::Misnamed;
        }
        Self::Dropped { surface: said, why }
    }

    /// The surface it proved asks, where it proved one.
    pub(in crate::node) fn proved(self) -> Option<String> {
        match self {
            Self::Proved { surface, .. } => Some(surface),
            Self::Dropped { .. } | Self::Misnamed => None,
        }
    }
}

/// What the node reads of the surface a sprout `said` asks it, none
/// where it said none: proved where its asker, judged `by` what
/// marks the person, is the process `client` at its connection, read
/// again as the one that began when it connected, in the unit and
/// as the program this machine declares, as far as that is `known`.
pub(in crate::node) fn read(
    said: Option<String>,
    by: By,
    client: (Option<i32>, Option<u64>),
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
) -> Option<Read> {
    let surface = said?;
    if !Sprout::is_a_surface(&surface) {
        return Some(Read::Misnamed);
    }
    Some(match proved(by, client, processes, known) {
        Ok(unit) => Read::Proved { surface, unit },
        Err(why) => Read::Dropped { surface, why },
    })
}

/// The word the `mycelium sprout` command says of itself.
const COMMAND: &str = Sprout::COMMAND;

/// What the node reads of the surface a sprout says asks it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::node) enum OfASprout {
    /// The command asks it: its asker is a process of the person's
    /// own, and still the one that connected.
    Commanded,
    /// Any other word, read as every ask's is.
    Read(Read),
}

impl OfASprout {
    /// The one line the node's log says of it.
    pub(in crate::node) fn line(&self) -> String {
        match self {
            Self::Commanded => format!(
                "a sprout is asked by the surface {COMMAND}: its asker is a process of the \
                 person's own, which is all the word says of it"
            ),
            Self::Read(read) => read.line("sprout"),
        }
    }

    /// Whether it proved its asker the program this machine
    /// declares as proving its surfaces, in the unit declared for
    /// it: not so of the command's own word, which any process of
    /// the person's says.
    pub(in crate::node) const fn by_the_declared(&self) -> bool {
        matches!(self, Self::Read(Read::Proved { .. }))
    }

    /// The surface it proved asks, where it proved one.
    pub(in crate::node) fn proved(self) -> Option<String> {
        match self {
            Self::Commanded => Some(COMMAND.to_owned()),
            Self::Read(read) => read.proved(),
        }
    }
}

/// What the node reads of the surface a sprout `said` asks it, none
/// where it said none. The command's own word is proved of an asker
/// judged the person's `by` every mark that is still the process
/// `client` at its connection, whatever program it runs, whatever
/// this machine declares and whatever unit it runs in but a service
/// a command started; any other word is read as [`read`] reads it.
pub(in crate::node) fn of_a_sprout(
    said: Option<String>,
    by: By,
    client: (Option<i32>, Option<u64>),
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
) -> Option<OfASprout> {
    if said.as_deref() != Some(COMMAND) {
        return read(said, by, client, processes, known).map(OfASprout::Read);
    }
    Some(match commanded(by, client, processes) {
        Ok(()) => OfASprout::Commanded,
        Err(why) => OfASprout::Read(Read::Dropped {
            surface: COMMAND.to_owned(),
            why,
        }),
    })
}

/// That the asker is a command of the person's own; else why it
/// isn't.
fn commanded(
    by: By,
    (client, started): (Option<i32>, Option<u64>),
    processes: &Processes,
) -> Result<(), String> {
    if by != By::Person {
        return Err(AN_AGENTS.to_owned());
    }
    let pid = client.ok_or(UNNAMED)?;
    crate::node::worker::still_the_asker((pid, started), processes)?;
    // A session starts such a service for a run that must outlive
    // it, and the person's manager starts it, so no mark of a
    // session is left on what runs there.
    match persons::commanded(pid, processes) {
        Some(unit) => Err(format!("its asker runs in {}", persons::told(&unit))),
        None => Ok(()),
    }
}

/// Why a word is dropped of an asker that isn't the person's.
const AN_AGENTS: &str = "its asker is an agent's process";

/// Why a word is dropped of a connection the kernel names no process
/// at.
const UNNAMED: &str = "nothing names the process that asks it";

/// What this machine's node proves a surface by, where it can prove
/// one at all: the kernel's folder of processes, which names the
/// unit each runs in, and what the machine declares as proving its
/// surfaces, as far as that is `known`; else why it proves none,
/// whoever asks.
fn proves_by<'node>(
    processes: &'node Processes,
    known: &'node Result<Option<Declared>, NotKnown>,
) -> Result<(&'node Path, &'node ProvesSurfaces), String> {
    let declared = known
        .as_ref()
        .map_err(|NotKnown| "what this machine declares gave no answer as it was read")?;
    let proves = declared
        .as_ref()
        .and_then(|declared| declared.proves_surfaces.as_ref())
        .ok_or("this machine declares nothing as proving its surfaces")?;
    let Processes::Folder(procs) = processes.kernel() else {
        return Err("this machine's kernel names no unit of a process".to_owned());
    };
    Ok((procs.as_path(), proves))
}

/// Whether this machine's node can prove a surface of any asker
/// ([`proves_by`]): where it can't, no steer asked here bears one,
/// so a pick made here is one no other machine's node passes on.
pub(in crate::node) fn can_prove(
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
) -> bool {
    proves_by(processes, known).is_ok()
}

/// The unit the asker runs in, where it is proved the program this
/// machine declares as proving its surfaces; else why it isn't.
fn proved(
    by: By,
    (client, started): (Option<i32>, Option<u64>),
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
) -> Result<String, String> {
    if by != By::Person {
        return Err(AN_AGENTS.to_owned());
    }
    let (procs, proves) = proves_by(processes, known)?;
    let pid = client.ok_or(UNNAMED)?;
    let process = procs.join(pid.to_string());
    in_its_unit(&process, proves)?;
    runs_its_program(&process, proves)?;
    crate::node::worker::still_the_asker((pid, started), processes)?;
    Ok(proves.unit.clone())
}

/// That the process whose folder is `process` runs in the unit
/// `proves` names, whole; else which it runs in.
fn in_its_unit(process: &Path, proves: &ProvesSurfaces) -> Result<(), String> {
    let cgroup = fs::read_to_string(process.join("cgroup"))
        .map_err(|error| format!("the unit its asker runs in couldn't be read: {error}"))?;
    let declared = &proves.unit;
    match cgroup.lines().find_map(unit::below_manager) {
        Some(found) if found == declared => Ok(()),
        Some(found) => Err(format!(
            "its asker runs in the unit {found}, not in {declared}, which this machine \
             declares as proving its surfaces"
        )),
        None => Err(format!(
            "its asker runs in no unit of the person's service manager, not in {declared}, \
             which this machine declares as proving its surfaces"
        )),
    }
}

/// That the process whose folder is `process` runs the program
/// `proves` names, read where that leads now; else which it runs.
fn runs_its_program(process: &Path, proves: &ProvesSurfaces) -> Result<(), String> {
    let declared = proves.program.display();
    let leads = fs::canonicalize(&proves.program).map_err(|error| {
        format!(
            "{declared}, the program this machine declares as proving its surfaces, leads \
             nowhere: {error}"
        )
    })?;
    let found = fs::read_link(process.join("exe"))
        .map_err(|error| format!("the program its asker runs couldn't be read: {error}"))?;
    if found == leads {
        return Ok(());
    }
    Err(format!(
        "its asker runs the program {}, not {}, where {declared} leads, which this machine \
         declares as proving its surfaces",
        found.display(),
        leads.display()
    ))
}
