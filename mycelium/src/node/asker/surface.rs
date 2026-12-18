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
//! A Mac keeps no control groups, and launchd starts each of its
//! jobs under a label where a service manager runs a unit. So there
//! the unit a machine declares is that label, and the asker is
//! proved the process launchd itself started under it
//! ([`launchds_job`]), which a process another left behind can't
//! be, though launchd is given it and it runs the same program;
//! and the one launchd itself says it runs as that label, which a
//! job begun under another label can't be, whatever label was laid
//! in its memory. Its program is told there by the name the kernel
//! gives its file, which for a file a store keeps under two names
//! may be the store's own link to it ([`names`]).
//!
//! Which program a process runs is asked by itself too
//! ([`Tells::runs`]), of the one program a machine declares as
//! saying where the person's keys go (`../marks/keyed.rs`): that
//! program runs in no unit and under no label, so its proof is
//! this part of a surface's and no other ([`portal`]).
//!
//! That program is the portal, which asks the node itself from a
//! terminal the person opened. So one surface's word is kept of a
//! second program: `portal`, of an asker proved the portal as its
//! word of the person's keys is, where it isn't proved the program
//! declared for surfaces. No other word is kept of it, and it is
//! kept of a sprout and a steer alone: a bid or an arrangement lets
//! something go out in the person's name, and is refused of it as
//! of any asker no unit proves (`../bidding.rs`). A line it
//! says the person typed to a cell lays no time of theirs
//! (`../marks/written.rs`), which its word of their keys there
//! does, and a start it says was typed is not kept as typed by it,
//! since it is proved by less than a surface's own program is.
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
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::unit::{job, launchd};
use super::{Processes, persons, unit};
use crate::declared::{Declared, NotKnown, ProvesSurfaces};
use crate::wire::{By, Sprout};

pub(in crate::node) mod portal;

/// The word the portal says of itself.
const PORTAL: &str = Sprout::PORTAL;

/// What the node reads of the surface a sprout says asks it.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::node) enum Read {
    /// The surface it names asks it: its asker runs in `unit` as the
    /// program this machine declares.
    Proved { surface: String, unit: String },
    /// The portal asks it: its asker is the program this machine
    /// declares as saying where the person's keys go, `but` not
    /// the one it declares as proving its surfaces, for the cause
    /// said, which an ask that keeps the portal's word of nobody
    /// is refused for.
    Portals { but: String },
    /// The word is dropped, and `why`; and why its asker isn't
    /// proved the portal either (`nor`), where the word is the
    /// portal's and that is another cause.
    Dropped {
        surface: String,
        why: String,
        nor: Option<String>,
    },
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
            Self::Portals { .. } => format!(
                "a {ask} is asked by the surface {PORTAL}: its asker is a process of the \
                 person's own that runs the program this machine declares as saying where \
                 the person's keys go"
            ),
            Self::Dropped { surface, why, nor } => format!(
                "a {ask} says the surface {surface} asks it, and the word is dropped: {why}{}; \
                 {GOES_ON}",
                nor.as_deref().map(not_the_portal).unwrap_or_default()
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
        Self::Dropped {
            surface: said,
            why,
            nor: None,
        }
    }

    /// The surface it proved asks, where it proved one.
    pub(in crate::node) fn proved(self) -> Option<String> {
        match self {
            Self::Proved { surface, .. } => Some(surface),
            Self::Portals { .. } => Some(PORTAL.to_owned()),
            Self::Dropped { .. } | Self::Misnamed => None,
        }
    }
}

/// What a line says after why a word is dropped, of an asker that
/// isn't proved the portal either, and why `nor`.
fn not_the_portal(nor: &str) -> String {
    format!(", and its asker isn't proved the portal: {nor}")
}

/// What the node reads of the surface a sprout `said` asks it, none
/// where it said none: proved where its asker, judged `by` what
/// marks the person, is the process `client` at its connection, read
/// again as the one that began when it connected, in the unit and
/// as the program this machine declares, as far as that is `known`.
/// The word `portal` of an asker not proved so is proved where its
/// asker is the portal ([`portal::proved`]), and else dropped
/// saying why it is neither, once where both are for one cause; an
/// agent's is weighed no further.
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
    let why = match proved(by, client, processes, known) {
        Ok(unit) => return Some(Read::Proved { surface, unit }),
        Err(why) => why,
    };
    let nor = if surface == PORTAL && by == By::Person {
        match portal::proved(client, true, processes, known) {
            Ok(()) => return Some(Read::Portals { but: why }),
            Err(not) => Some(not.dropped()).filter(|nor| *nor != why),
        }
    } else {
        None
    };
    Some(Read::Dropped { surface, why, nor })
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
            nor: None,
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

/// What a machine's kernel tells of a process that its node proves
/// a declared program by.
#[derive(Clone, Copy)]
pub(in crate::node) enum Tells<'node> {
    /// The unit each process runs in and the program it runs, in
    /// its folder of processes.
    Units(&'node Path),
    /// Which process launchd itself started and the program each
    /// runs, by the tools under this root, where no control group
    /// is kept.
    Jobs(&'node Path),
}

/// Why a process isn't read as running a program.
pub(in crate::node) enum NotRun {
    /// The kernel names no program of it, and why.
    Unread(String),
    /// It runs another, as the kernel names it.
    Another(PathBuf),
}

impl<'node> Tells<'node> {
    /// What the kernel of `processes` tells, whoever works on the
    /// machine: none where it names neither a unit nor a program
    /// of a process, as a Mac's that tells nothing of the node's
    /// own process.
    pub(in crate::node) fn of(processes: &'node Processes) -> Option<Self> {
        match processes.kernel() {
            Processes::Folder(procs) => Some(Self::Units(procs)),
            Processes::Listed(root) if job::tells(root) => Some(Self::Jobs(root)),
            _ => None,
        }
    }

    /// That process `pid` runs the file `leads`, where a declared
    /// program leads now: by the link its folder holds to its
    /// program, or by the name a Mac's kernel gives the file it
    /// runs, which may be the store's own link to it ([`names`]).
    /// Else why it isn't read as running it.
    pub(in crate::node) fn runs(self, pid: i32, leads: &Path) -> Result<(), NotRun> {
        let found = match self {
            Self::Units(procs) => fs::read_link(procs.join(pid.to_string()).join("exe"))
                .map_err(|error| NotRun::Unread(error.to_string()))?,
            Self::Jobs(root) => job::told(root, pid)
                .and_then(|told| told.program)
                .ok_or_else(|| NotRun::Unread(UNTOLD_PROGRAM.to_owned()))?,
        };
        // A folder of processes names a program by the one name it
        // was started by, so a second name is taken of a Mac alone.
        let linked = || matches!(self, Self::Jobs(_)) && names(&found, leads);
        if found == leads || linked() {
            return Ok(());
        }
        Err(NotRun::Another(found))
    }
}

/// Why the program of a process isn't read where a Mac's kernel
/// tells none of it.
const UNTOLD_PROGRAM: &str = "this machine's kernel tells nothing of it";

/// What this machine's node proves a surface by, where it can prove
/// one at all: what its kernel tells of a process, the unit it runs
/// in or that launchd itself started it, and what the machine
/// declares as proving its surfaces, as far as that is `known`;
/// else why it proves none, whoever asks.
fn proves_by<'node>(
    processes: &'node Processes,
    known: &'node Result<Option<Declared>, NotKnown>,
) -> Result<(Tells<'node>, &'node ProvesSurfaces), String> {
    let declared = known
        .as_ref()
        .map_err(|NotKnown| "what this machine declares gave no answer as it was read")?;
    let proves = declared
        .as_ref()
        .and_then(|declared| declared.proves_surfaces.as_ref())
        .ok_or("this machine declares nothing as proving its surfaces")?;
    let tells = Tells::of(processes).ok_or("this machine's kernel names no unit of a process")?;
    Ok((tells, proves))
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
    let (tells, proves) = proves_by(processes, known)?;
    let pid = client.ok_or(UNNAMED)?;
    match tells {
        Tells::Units(procs) => {
            in_its_unit(&procs.join(pid.to_string()), proves)?;
            runs_its_program(tells, pid, proves)?;
        }
        Tells::Jobs(root) => launchds_job(root, pid, proves)?,
    }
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

/// That process `pid` runs the program `proves` names, read where
/// that leads now, as the kernel names the one it runs by what it
/// `tells`; else which it runs, beside where the declared one
/// leads.
fn runs_its_program(tells: Tells<'_>, pid: i32, proves: &ProvesSurfaces) -> Result<(), String> {
    let leads = leads(proves)?;
    tells.runs(pid, &leads).map_err(|not| match not {
        NotRun::Unread(why) => format!("the program its asker runs couldn't be read: {why}"),
        NotRun::Another(found) => format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine \
             declares as proving its surfaces",
            found.display(),
            leads.display(),
            proves.program.display()
        ),
    })
}

/// Where the program `proves` names leads now; else that it leads
/// nowhere, and why.
fn leads(proves: &ProvesSurfaces) -> Result<PathBuf, String> {
    fs::canonicalize(&proves.program).map_err(|error| {
        format!(
            "{}, the program this machine declares as proving its surfaces, leads nowhere: \
             {error}",
            proves.program.display()
        )
    })
}

/// The folder a store keeps one name in for each file it holds, so
/// that files alike are one file under two names.
const LINKS: &str = ".links";

/// Whether `found`, the name a Mac's kernel gives the file an
/// asker runs, is the store's own link to the file `leads` names.
///
/// A file with two names is told by whichever the kernel last found
/// it by, so the declared program may be named as the store's own
/// link to it. That name is taken only where it lies in a folder
/// [`LINKS`] of a folder the program lies under and is the same
/// file: a name anywhere else is one the asker could have laid
/// where its own program was, after it began.
fn names(found: &Path, leads: &Path) -> bool {
    let kept = |folder: &Path| found.parent() == Some(&folder.join(LINKS));
    let one_file = || match (fs::symlink_metadata(found), fs::metadata(leads)) {
        (Ok(found), Ok(leads)) => found.dev() == leads.dev() && found.ino() == leads.ino(),
        _ => false,
    };
    leads.ancestors().skip(1).any(kept) && one_file()
}

/// Why a word is dropped of an asker the kernel tells nothing of.
const UNTOLD: &str = "this machine's kernel tells nothing of its asker, as it tells nothing of a \
                      process that has ended";

/// The longest label a log line says.
const LABEL_LONGEST: usize = 255;

/// That process `pid` is the job `proves` names, on a machine whose
/// kernel keeps no control groups and tells what [`job`] reads, its
/// tools under `root`: it runs the declared program, by either name
/// a store keeps of it ([`Tells::runs`]); its own memory
/// holds the declared label, read only once the program is proved,
/// since a process writes its own; launchd itself started it, which
/// no process another left behind can say; and launchd itself names
/// it as the process it runs as that label, which no job begun
/// under another can say. All four are told of one process, the
/// kernel's own number for it read again after them. Else why it
/// isn't.
fn launchds_job(root: &Path, pid: i32, proves: &ProvesSurfaces) -> Result<(), String> {
    let declared = &proves.unit;
    let told = job::told(root, pid).ok_or(UNTOLD)?;
    runs_its_program(Tells::Jobs(root), pid, proves)?;
    let said = |label: &&str| {
        (1..=LABEL_LONGEST).contains(&label.len())
            && label.chars().all(|letter| letter.is_ascii_graphic())
    };
    match told.label.as_deref().filter(said) {
        Some(found) if found == declared => {}
        Some(found) => {
            return Err(format!(
                "its asker holds launchd's label {found}, not {declared}, which this machine \
                 declares as proving its surfaces"
            ));
        }
        None => {
            return Err(format!(
                "its asker holds no label of launchd's, not {declared}, which this machine \
                 declares as proving its surfaces"
            ));
        }
    }
    match told.launchds_own {
        Some(true) => {}
        Some(false) => {
            return Err(format!(
                "its asker holds launchd's label {declared}, which this machine declares as \
                 proving its surfaces, but launchd didn't start it itself"
            ));
        }
        None => {
            return Err(
                "this machine's kernel tells nothing of launchd, which would have started its \
                 asker"
                    .to_owned(),
            );
        }
    }
    match launchd::runs(root, declared) {
        Some(runs) if runs == pid => {}
        Some(_) => {
            return Err(format!(
                "its asker holds launchd's label {declared}, which this machine declares as \
                 proving its surfaces, but launchd runs another process as that label"
            ));
        }
        None => {
            return Err(format!(
                "launchd names no process that it runs as {declared}, which this machine \
                 declares as proving its surfaces"
            ));
        }
    }
    let again = job::told(root, pid).map(|again| again.unique);
    if again != Some(told.unique) {
        return Err(UNTOLD.to_owned());
    }
    Ok(())
}
