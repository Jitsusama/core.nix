//! The open view of a cell: what this node says of the sessions it
//! holds a whole presence of, to a cell that can't read them itself.
//! It is asked by a view's word where a document's name would stand
//! ([`View::Cell`], [`View::Cells`]), with a cell's id or address, or
//! a machine's name, where a quest's id would; it is no document and
//! names no quest.
//!
//! Of each cell it says only its id, its addresses, its machine, how
//! it stands and since when, when its last turn ended, its title as a
//! stub would say it, and of a cell on this machine whether it still
//! holds a process and how much memory that holds resident: never its
//! quest, its log, its folder, its fence or its working line. A
//! session writes its own presence, so each name is said only where
//! it is plain, each time as this node reads it and never as it was
//! written, and a session a stub alone tells of is no row.
//!
//! Which process is a session's is never the session's to say. The
//! node says one only of a hold kept here ([`Held`]), whose holder
//! wrote which program it started, where the kernel says that program
//! is the holder's child still, and where one session alone that
//! runs still, of all this node holds, is found in that hold
//! ([`Found`]). Of any other cell, one that says a host runs it
//! among them, neither is said, and what the node can't read is
//! unsaid, never said gone.
//!
//! So an agents' machine's node answers a session on its worker socket
//! itself for a cell of its own machine, and asks any other of the machine
//! it hangs from, alone, which holds each session's own word where such a
//! machine hears of most only as stubs ([`Shared::cells_read`]). No other
//! machine is asked and nothing is passed on through a third: a cell that
//! machine holds nothing of is said so in its words.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::open::{cut, plain};
use crate::forage;
use crate::hold::Held;
use crate::link::starts::QUEST_ANSWERED_WITHIN;
use crate::node::{Processes, Shared};
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{AskedBy, Cell, Cells, Document, Hypha, Reply, Response, View};

/// The most cells one answer says.
const CELLS_MOST: usize = 256;

/// The most letters of a cell's title, as a stub says it.
const TITLE_MOST: usize = 120;

/// The most letters of a cell's id, and of its machine's name.
const NAME_MOST: usize = 64;

/// The most addresses said of one cell.
const ADDRESSES_MOST: usize = 8;

/// The most processes one look reads of the kernel to add up what
/// runs below a hold's program. A session chooses how many it starts,
/// so past these nothing is added up and no memory is said.
const PROCESSES_MOST: usize = 8192;

/// What the kernel says of one process: its parent, and the memory it
/// holds resident, in bytes, where it says one.
type Process = (i32, Option<u64>);

/// What this node says of the process a session runs as: whether it
/// still holds one, and the memory that holds resident. Each is
/// unsaid where the node can't say it of its own knowledge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Stands {
    /// Whether its hold still runs a program.
    process: Option<bool>,
    /// The memory that program and all below it hold resident.
    memory: Option<u64>,
}

/// Whether `session` is one the view `view` asks for of `subject`:
/// each of the machine named so, or the one known by that id or
/// address. A quest's open view asks for no cell.
fn asked(view: View, subject: &str, session: &Session) -> bool {
    match view {
        View::Open => false,
        View::Cells => session.machine == subject,
        View::Cell => {
            let known = |address: &String| address.eq_ignore_ascii_case(subject);
            session.id == subject || addresses(session).iter().any(known)
        }
    }
}

/// The addresses `session` goes by, as its presence lists them and
/// then the one its record names, each once and only where it is an
/// address ([`forage::is_address`]), [`ADDRESSES_MOST`] at most.
fn addresses(session: &Session) -> Vec<String> {
    let listed = session.presence["addresses"].as_array();
    let listed = listed
        .into_iter()
        .flatten()
        .filter_map(|said| said.as_str());
    let mut addresses: Vec<String> = Vec::new();
    for address in listed.chain(std::iter::once(session.address.as_str())) {
        let known = addresses.iter().any(|kept| kept == address);
        if forage::is_address(address) && !known && addresses.len() < ADDRESSES_MOST {
            addresses.push(address.to_owned());
        }
    }
    addresses
}

/// The cells `sessions` as `here`'s node says them, with what `stands`
/// says of each one's process by its id: those that run still before
/// those ended, then by machine and id, [`CELLS_MOST`] at most, and
/// whether there were more. One whose id or machine isn't plain, or
/// holds something shaped like a token, isn't said.
fn said(here: &str, sessions: &[Session], stands: &BTreeMap<String, Stands>) -> Cells {
    let timed = |said: Option<&str>| {
        said.and_then(|said| said.parse::<jiff::Timestamp>().ok())
            .map(|at| at.to_string())
    };
    let named = |said: &str| plain(said).map(|said| cut(&said, NAME_MOST).0);
    let titled = |said: &str| plain(said).map(|said| cut(&said, TITLE_MOST).0);
    let mut cells: Vec<Cell> = (sessions.iter())
        .filter_map(|session| Some((session, named(&session.id)?, named(&session.machine)?)))
        .map(|(session, id, machine)| {
            let stands = stands.get(&session.id).copied().unwrap_or_default();
            Cell {
                id,
                addresses: addresses(session),
                machine,
                state: match session.state {
                    State::Busy => "busy",
                    State::Idle => "idle",
                    State::Ended => "ended",
                    State::Unreachable => "unreachable",
                }
                .to_owned(),
                since: timed(session.since.as_deref()),
                last_turn: timed(session.presence["usage"]["turns"]["last"]["at"].as_str()),
                title: (session.title.as_deref())
                    .and_then(titled)
                    .filter(|title| !title.is_empty()),
                process: stands.process,
                memory: stands.memory,
            }
        })
        .collect();
    cells.sort_by(|one, other| {
        let gone = |cell: &Cell| cell.state == "ended";
        (gone(one), &one.machine, &one.id).cmp(&(gone(other), &other.machine, &other.id))
    });
    let more = cells.len() > CELLS_MOST;
    cells.truncate(CELLS_MOST);
    Cells {
        machine: here.to_owned(),
        cells,
        more,
    }
}

/// What the kernel says of each process it listed, and which run
/// below which.
#[derive(Default)]
struct Kernel {
    /// Each process by its pid.
    said: BTreeMap<i32, Process>,
    /// The children of each process that has any.
    below: BTreeMap<i32, Vec<i32>>,
}

/// What the kernel says of process `pid` in its `status` under
/// `procs`: its parent, and the memory it holds resident; nothing of
/// one that isn't there, or that ended as its status was read.
///
/// # Errors
///
/// When its status can't be read though it is there, or names no
/// parent: that says nothing of whether the process runs.
fn process(procs: &Path, pid: i32) -> io::Result<Option<Process>> {
    let ended = |error: &io::Error| {
        let gone = rustix::io::Errno::SRCH.raw_os_error();
        error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(gone)
    };
    let status = match fs::read_to_string(procs.join(pid.to_string()).join("status")) {
        Ok(status) => status,
        Err(error) if ended(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    let field = |name: &str| {
        (status.lines())
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
    };
    let parent = field("PPid:").and_then(|parent| parent.parse::<i32>().ok());
    let parent = parent.ok_or_else(|| io::Error::other("its status names no parent"))?;
    let resident = field("VmRSS:")
        .and_then(|said| said.strip_suffix("kB"))
        .and_then(|kib| kib.trim().parse::<u64>().ok())
        .and_then(|kib| kib.checked_mul(1024));
    Ok(Some((parent, resident)))
}

/// What the kernel says of each process, as `procs`, Linux's `/proc`
/// or a stand-in, lists them, less any that ended as it was read; or
/// nothing where it lists more than `most`, can't be listed, or one
/// it lists can't be read, since what is added up from the rest
/// would then be short.
fn processes(procs: &Path, most: usize) -> Option<Kernel> {
    let listed: Vec<i32> = (fs::read_dir(procs).ok()?.flatten())
        .filter_map(|entry| entry.file_name().to_str()?.parse::<i32>().ok())
        .take(most + 1)
        .collect();
    if listed.len() > most {
        return None;
    }
    let mut kernel = Kernel::default();
    for pid in listed {
        if let Some(said) = process(procs, pid).ok()? {
            kernel.below.entry(said.0).or_default().push(pid);
            kernel.said.insert(pid, said);
        }
    }
    Some(kernel)
}

/// What `hold`'s program holds, as the kernel says under `procs`: no
/// process where the hold is parked or its program is gone; nothing
/// said where its status can't be read, or where the kernel names
/// another parent for that program than the hold's holder, since the
/// number is then another's; and else that it holds one, with the
/// memory the program and every process below it hold resident,
/// added up from `kernel`, or no memory where the kernel listed too
/// many to add up.
fn held_stands(hold: &Held, procs: &Path, kernel: Option<&Kernel>) -> Stands {
    let gone = Stands {
        process: Some(false),
        memory: None,
    };
    let program = i32::try_from(hold.pid).ok().filter(|pid| *pid > 1);
    let Some(program) = program.filter(|_| !hold.parked) else {
        return gone;
    };
    let parent = match process(procs, program) {
        Ok(Some((parent, _))) => parent,
        Ok(None) => return gone,
        Err(_) => return Stands::default(),
    };
    if u32::try_from(parent) != Ok(hold.holder) {
        return Stands::default();
    }
    let memory = kernel.and_then(|kernel| {
        let (mut below, mut seen) = (vec![program], BTreeSet::new());
        let mut resident: Option<u64> = None;
        while let Some(pid) = below.pop() {
            if !seen.insert(pid) {
                continue;
            }
            if let Some(bytes) = kernel.said.get(&pid).and_then(|(_, resident)| *resident) {
                resident = Some(resident.unwrap_or(0).saturating_add(bytes));
            }
            below.extend(kernel.below.get(&pid).into_iter().flatten());
        }
        resident
    });
    Stands {
        process: Some(true),
        memory,
    }
}

/// How many of this node's sessions are found in one hold: those
/// that run still, and all.
type Found = (usize, usize);

/// The hold `session` is found in, where it is one of `here`, this
/// machine: by its own process or the wake file its holder gave it,
/// or as a session a host runs that a hold joins to a window.
fn found_in<'a>(here: &str, session: &'a Session) -> Option<&'a str> {
    session.held.as_deref().filter(|_| session.machine == here)
}

/// Whether `session` says a host runs it, in any shape: a host's
/// sessions share the host's process, which says nothing of any one
/// of them, and a hold that joins one to a window runs none of it.
fn hosted(session: &Session) -> bool {
    let said = session.presence.get("hosted");
    session.host.is_some() || said.is_some_and(|hosted| !hosted.is_null())
}

/// How many of `sessions` are found in each hold of `here`'s
/// ([`found_in`]), those a host runs among them.
fn found<'a>(here: &str, sessions: impl Iterator<Item = &'a Session>) -> BTreeMap<String, Found> {
    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    for session in sessions {
        if let Some(held) = found_in(here, session) {
            let (runs, all) = found.entry(held.to_owned()).or_default();
            *runs += usize::from(session.state != State::Ended);
            *all += 1;
        }
    }
    found
}

/// What this node says of the process of each of `sessions`, by its
/// id: only of one no host runs ([`hosted`]) that is found in a hold
/// among `holds` ([`found_in`]) as the one session `found` counts
/// there that runs still, or as the one it counts at all where none
/// does, as a parked session is. So two that run found in one hold
/// are each unsaid, since one of them isn't in it, and a session
/// that ended leaves the one that runs in its hold said. `procs`
/// tells that hold's program ([`held_stands`]), adding up what runs
/// below it where the kernel lists [`PROCESSES_MOST`] processes or
/// fewer; with no `procs` to read, as on a Mac, all are unsaid.
fn bound(
    here: &str,
    sessions: &[Session],
    found: &BTreeMap<String, Found>,
    (holds, procs): (&[Held], Option<&Path>),
) -> BTreeMap<String, Stands> {
    let Some(procs) = procs else {
        return BTreeMap::new();
    };
    let alone = |session: &Session, id: &str| {
        let ended = session.state == State::Ended;
        match found.get(id) {
            Some((1, _)) => !ended,
            Some((0, 1)) => ended,
            _ => false,
        }
    };
    let held: Vec<(&Session, &Held)> = (sessions.iter())
        .filter(|session| !hosted(session))
        .filter_map(|session| {
            let id = found_in(here, session).filter(|id| alone(session, id))?;
            Some((session, holds.iter().find(|hold| hold.id == id)?))
        })
        .collect();
    if held.is_empty() {
        return BTreeMap::new();
    }
    let kernel = processes(procs, PROCESSES_MOST);
    (held.into_iter())
        .map(|(session, hold)| {
            let stands = held_stands(hold, procs, kernel.as_ref());
            (session.id.clone(), stands)
        })
        .collect()
}

/// Whether `subject` may name what the view `view` is asked of: a
/// machine's name, or a cell's id or address, each letters, digits,
/// `-` and `_`, [`NAME_MOST`] at most. A quest's open view names a
/// quest, which this doesn't judge.
fn names(view: View, subject: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_');
    let shaped = !subject.is_empty() && subject.len() <= NAME_MOST && subject.chars().all(plain);
    match view {
        View::Open => false,
        View::Cell | View::Cells => shaped,
    }
}

/// What the log calls the view `view`.
const fn called(view: View) -> &'static str {
    match view {
        View::Cell => "the view of a cell",
        View::Cells | View::Open => "the view of a machine's cells",
    }
}

impl<S: Store> Shared<S> {
    /// The cells the view `view` asks for of `subject`, as this node
    /// says them ([`said`]): each session it holds a whole presence
    /// of that lives or is parked on the machine named so, or the one
    /// known by that id or address. What is said of a cell's process
    /// is read off this node's thread, in a turn of its own, of this
    /// machine's own holds ([`bound`]).
    ///
    /// # Errors
    ///
    /// When `subject` names nothing such a view is asked of, when one
    /// cell is asked for and this node holds none by that id or
    /// address, when no turn came for the look within the wait
    /// ([`super::Documents::turn`]), and when the look stopped.
    async fn cells(&self, view: View, subject: &str) -> Result<Cells, String> {
        let here = self.machine.clone();
        if !names(view, subject) {
            return Err(match view {
                View::Cell => "no cell goes by an id or an address so".to_owned(),
                View::Cells | View::Open => "no machine is named so".to_owned(),
            });
        }
        // How many of this node's sessions are found in each hold is
        // counted over all it holds, not those asked for alone, so a
        // session that says another's hold blanks both, whichever is
        // asked for.
        let (sessions, found) = {
            let inner = self.lock();
            let found = found(&here, inner.state.each_session());
            let asked = |session: &&Session| asked(view, subject, session);
            let sessions: Vec<Session> = (inner.state.each_session())
                .filter(asked)
                .cloned()
                .collect();
            (sessions, found)
        };
        if view == View::Cell && sessions.is_empty() {
            return Err(format!(
                "{here}'s node holds no session by that id or address"
            ));
        }
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.clone()),
            Processes::Listed(_) | Processes::Unattended(_) => None,
        };
        // The look reads a folder and the kernel's list, which an
        // asker sizes, so it takes one of the turns this node reads
        // its documents in and holds it until it ends.
        let turn = self.documents.turn().await?;
        let held = self.held.clone();
        let look = move || {
            let _turn = turn;
            let holds = crate::hold::held(&held);
            let stands = bound(&here, &sessions, &found, (&holds, procs.as_deref()));
            said(&here, &sessions, &stands)
        };
        (tokio::task::spawn_blocking(look).await)
            .map_err(|error| format!("the look at this machine's cells stopped: {error}"))
    }

    /// Whether what the view `view` is asked of, `subject`, is this
    /// machine's own: the cells of this machine, or one cell this node
    /// holds that runs here still. Only this node can say whether
    /// such a cell still holds a process, so it answers for it
    /// itself; one that ended here may run elsewhere since, as a
    /// carried session does, which the machine above knows.
    fn cells_are_here(&self, view: View, subject: &str) -> bool {
        match view {
            View::Open => false,
            View::Cells => subject == self.machine,
            View::Cell => {
                let inner = self.lock();
                let ours = |session: &Session| {
                    let runs = session.machine == self.machine && session.state != State::Ended;
                    runs && asked(view, subject, session)
                };
                inner.state.each_session().any(ours)
            }
        }
    }

    /// The answer to a client of this node's own socket that asked
    /// for the view `view` of `subject` ([`Self::cells`]), beside no
    /// record, since it is of no quest. The log says who asked, as
    /// `asker` and the link's end's word `named` name them, for which
    /// view and how it went: never what it was asked of, which is the
    /// asker's to choose, nor a word of what was said.
    pub(super) async fn cells_asked(
        &self,
        (asker, named): (&str, Option<&AskedBy>),
        view: View,
        subject: &str,
    ) -> Reply {
        let cells = self.cells(view, subject).await;
        let called = called(view);
        let went = if cells.is_ok() {
            "which was said"
        } else {
            "and was refused"
        };
        let did = format!("asked for {called}, {went}");
        match named {
            Some(named) => self.documents.told_named(asker, named, &did),
            None => self.documents.told(format!("mycelium: {asker} {did}")),
        }
        cells.map(|cells| {
            Response::Hypha(Box::new(Hypha {
                record: Value::Null,
                document: Some(Document::Cells(Box::new(cells))),
            }))
        })
    }

    /// The view `view` of `of`, a cell or a machine, for `by`, a
    /// reader on the worker socket, and the machine that answered
    /// where that isn't this one: this node's own answer where it is
    /// asked of this machine's cells or hangs from no machine, and
    /// else what the machine it hangs from answers, taken only where
    /// it is that view's own answer ([`View::answers`]). The log
    /// says which reader read which view and of which machine, never
    /// what it held, nor what it was asked of, which is the reader's
    /// to choose.
    ///
    /// # Errors
    ///
    /// When `of` names nothing such a view is asked of, when this
    /// node refuses its own answer ([`Self::cells`]), and when the
    /// machine it hangs from can't be asked, refuses, or answers
    /// anything but the view.
    pub(in crate::node) async fn cells_read(
        &self,
        by: &str,
        view: View,
        of: &str,
    ) -> Result<(Option<Document>, Option<String>), String> {
        let called = called(view);
        let here = &self.machine;
        let lender = self.lends_from.clone();
        let Some(lender) = lender.filter(|_| names(view, of) && !self.cells_are_here(view, of))
        else {
            let cells = self.cells(view, of).await;
            let went = if cells.is_ok() { "read" } else { "was refused" };
            let told = format!("{went} {called}, which {here} answers itself");
            self.hyphae.told_of(by, &told);
            return Ok((Some(Document::Cells(Box::new(cells?))), None));
        };
        let Some(_turn) = self.hyphae.asking().await else {
            return Err(format!(
                "this node is asking {lender} for as many hyphae as it asks at once; ask again"
            ));
        };
        let refused = |why: &str| {
            let told = format!("asked {lender} for {called} and was refused");
            self.hyphae.told_of(by, &told);
            format!(
                "{called} is asked of {lender}, the machine this node hangs from, which holds \
                 each session's own word: {why}"
            )
        };
        let asked = (of, Some(view.word()), by);
        let said = (self.asks).hypha_within(&lender, asked, QUEST_ANSWERED_WITHIN);
        match said.await {
            Err(unsent) => Err(refused(&unsent.why)),
            Ok(Err(why)) => Err(refused(&why)),
            Ok(Ok(Response::Hypha(answer))) if view.answers(&answer) => {
                let told = format!("read {called} from {lender}");
                self.hyphae.told_of(by, &told);
                Ok((answer.document, Some(lender.to_string())))
            }
            Ok(Ok(_)) => Err(refused(&format!(
                "{lender} answered no view of a cell that this node reads"
            ))),
        }
    }
}
