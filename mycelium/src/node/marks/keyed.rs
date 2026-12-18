//! The portal's word that the person's keys went to a cell
//! (`Keyed`), at the node's own socket: taken from the one program
//! this machine declares as saying it ([`declared::ProvesKeys`]) and
//! from no other process, and kept as a line of the person's to that
//! cell (`written.rs`), by the address and the machine this node's
//! own record lists the cell under, never by the word's.
//!
//! A key the person types in a window joined to a session is seen
//! by one program alone, the portal that hands it on to the
//! session's terminal, on this machine or through a link. That
//! program runs in no unit of its own, in the scope of whatever
//! terminal the person opened it in, so it is proved by less than a
//! surface is: its asker is the person's own by every mark the node
//! reads of a process, runs the program the declared path leads to,
//! and is still the process that connected. That is one proof
//! ([`portal::proved`]), by which the portal's word that it asks is
//! taken too (`../asker/surface.rs`). Which program it runs is read
//! as a surface's is: from the kernel's folder of processes, or on
//! a Mac, which keeps none, from what its kernel tells of the
//! process, by the declared file's own name or its store's link to
//! it.
//!
//! Known wrong: that holds against habit and mistake alone. A
//! process of the person's account that no fence holds can start
//! that program on a terminal of its own making and write keys to
//! it, and the program can't tell those keys from the person's.
//! And a portal started before a switch moved the declared program
//! still runs the one from before, so its word is refused until it
//! is started again. On a Mac the node tells the person's own by
//! fewer marks than on Linux, and whatever it tells so that runs
//! the declared program is taken as the portal.
//!
//! The word bears no key and no word of the person's, and its answer
//! says how many seconds its asker leaves before the next for that
//! cell ([`AGAIN_S`]). One sooner is taken all the same: one time is
//! kept an address, so it grows nothing. A word that follows the
//! line kept for its cell inside [`ONE_LINE`] is more of that line,
//! not a line of its own, so keys that go on begin no count again
//! of an act whose row counts its runs for a line (`most_a_line`).

use std::sync::Arc;
use std::time::Duration;

use super::super::asker::surface::portal::{self, Not};
use super::super::{Processes, Shared};
use super::named;
use super::own::AGAIN;
use crate::declared::{self, Declared, NotKnown};
use crate::store::Store;
use crate::wire::marked::{Keyed, KeysKept};
use crate::wire::{By, Reply, Response};

/// How many seconds the node asks the portal to leave between two
/// words of one cell: the time kept is then at most this much older
/// than the person's last key there, which only refuses an act
/// sooner.
const AGAIN_S: u32 = 5;

/// How long after the line kept for a cell a word of it is more of
/// that line, for an act whose row counts its runs for one line
/// (`written.rs`): three of the seconds between two words
/// ([`AGAIN_S`]), so a word that came late begins no line, and keys
/// that rested longer do.
const ONE_LINE: Duration = Duration::from_secs(15);

/// Why the node of a machine no person works on takes the word from
/// nobody, after its machine's name.
const UNWORKED: &str = "is a machine no person works on, so no key of the person's is handed \
                        on here and it takes no `Keyed`: say it to the node of the machine the \
                        person sits at";

/// Why no asker is proved while what the machine declares gives no
/// answer, after its machine's name as the owner of the read.
const UNREAD: &str = "read of what it declares gave no answer as `Keyed` was asked, so who \
                      asks isn't proved: ask again";

/// Why a machine that declares no program for the word takes it
/// from nobody, after its machine's name.
const UNDECLARED: &str = "declares nothing as proving the person's keys, so it takes no \
                          `Keyed`: have its declaration name the portal's program as \
                          `proves_keys`";

/// Why the word is taken of no asker the kernel names no process
/// for, after its machine's name.
const UNNAMED: &str = "can't tell which process is at the other end, so it takes no `Keyed`: \
                       say it from the portal's own process on this machine";

/// Why the word is taken of no asker read as another's than the
/// person's, after its machine's name.
const NOT_THE_PERSONS: &str = "takes `Keyed` only from a process of the person's own login, \
                               and this asker isn't read as one: say it from the portal in a \
                               terminal the person opened";

/// Why the word is taken on no machine whose kernel names no
/// program of a process, as a Mac's that tells nothing of the
/// node's own process, after its machine's name as the owner of
/// the kernel.
const NO_PROGRAMS: &str = "kernel names no program of a process, so its node can't prove the \
                           portal and takes no `Keyed`: say it on a machine whose kernel does, \
                           as Linux does";

/// Why the word is taken of nobody while the declared program leads
/// nowhere, after its machine's name.
const LEADS_NOWHERE: &str = "declares a program as `proves_keys` that leads nowhere, so it \
                             takes no `Keyed`: say it again once the program stands where the \
                             declaration names it";

/// The most letters of a cell's address, and of the machine it is
/// said to stand on, that the refusal of a cell this node lists none
/// of says back, so that it stays under 240 characters whatever is
/// asked.
const SAID_BACK: (usize, usize) = (32, 40);

/// Why the word is taken of no process but the declared program's:
/// `here` first, then the process `pid` that asked.
fn another(here: &str, pid: i32) -> String {
    format!(
        "{here} takes `Keyed` only from the program it declares as `proves_keys`, and \
         process {pid} isn't read as running it: say it from the installed portal's own \
         process"
    )
}

/// Why nothing is kept of keys said handed to a cell `here` lists
/// none of, as `said` names it.
fn unlisted(here: &str, said: &Keyed) -> String {
    let address: String = said.address.chars().take(SAID_BACK.0).collect();
    let machine: String = said.machine.chars().take(SAID_BACK.1).collect();
    format!(
        "{here} lists no session at {address} on {machine}, so nothing is kept: say both as \
         its record of the cell names them"
    )
}

/// That the asker of the word is the portal the person runs
/// ([`portal::proved`]): the process `client` at the connection,
/// judged `persons` own, running the program this machine declares
/// as far as that is `known`, and still the process that
/// connected. Else why not, in the word's own refusal, after the
/// name of the machine `here`.
fn proved(
    client: (Option<i32>, Option<u64>),
    persons: bool,
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
    here: &str,
) -> Result<(), String> {
    let refused = |why: &str| format!("{here} {why}");
    portal::proved(client, persons, processes, known).map_err(|not| match not {
        Not::Unread => format!("{here}'s {UNREAD}"),
        Not::Undeclared => refused(UNDECLARED),
        Not::Unnamed => refused(UNNAMED),
        Not::Anothers => refused(NOT_THE_PERSONS),
        Not::NoPrograms => format!("{here}'s {NO_PROGRAMS}"),
        Not::LeadsNowhere => refused(LEADS_NOWHERE),
        Not::Another(pid) => another(here, pid),
        Not::Moved(why) => format!("{why}: {AGAIN}"),
    })
}

impl<S: Store> Shared<S> {
    /// Keeps that the person wrote, now, to the cell `said` names,
    /// where the process at the connection's other end is proved
    /// the portal the person runs ([`proved`]) and this node lists a
    /// session at that address on that machine: by the address and
    /// the machine of its own record of that session, on its own
    /// clock (`written.rs`). It answers the seconds its asker leaves
    /// before the next word of that cell. A machine no person works
    /// on takes the word from nobody, whatever it declares.
    pub(super) async fn keyed(&self, said: Keyed) -> Reply {
        let here = named(&self.machine);
        if self.processes.is_unattended() {
            return Err(format!("{here} {UNWORKED}"));
        }
        let persons = matches!(self.judged().await, Ok((By::Person, _)));
        let peer = (self.client, self.client_started);
        let (processes, declared_at) = (Arc::clone(&self.processes), self.declared.clone());
        let at = here.clone();
        let look = move || {
            let known = declared::known(&declared_at);
            proved(peer, persons, &processes, &known, &at)
        };
        self.looked_for_a_mark(look).await??;
        // Read in place and none copied: the word comes every few
        // seconds while the person types.
        let listed = (self.lock().state.each_session())
            .find(|one| {
                one.address.eq_ignore_ascii_case(&said.address) && one.machine == said.machine
            })
            .map(|cell| (cell.address.clone(), cell.machine.clone()));
        let Some((address, machine)) = listed else {
            return Err(unlisted(&here, &said));
        };
        self.marks.keys_went_to(&address, &machine, ONE_LINE);
        Ok(Response::Keyed(KeysKept { again_s: AGAIN_S }))
    }
}
