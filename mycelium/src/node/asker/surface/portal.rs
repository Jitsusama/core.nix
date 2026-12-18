//! The portal the person runs, proved of the process at a
//! connection: the one program this machine declares as saying
//! where the person's keys go ([`declared::ProvesKeys`]).
//!
//! That program runs in no unit of its own and under no label, in
//! the scope of whatever terminal the person opened it in, so it is
//! proved by less than the program a machine declares as proving
//! its surfaces: its asker is the person's own by every mark the
//! node reads of a process, runs the program the declared path
//! leads to ([`Tells::runs`]), and is still the process that
//! connected. Two words are taken of it and no other: that the
//! person's keys went to a cell (`../../marks/keyed.rs`), and that
//! the surface `portal` asks ([`super::read`]), each saying why it
//! isn't in its own words ([`Not`]).
//!
//! Known wrong: that holds against habit and mistake alone. A
//! process of the person's account that no fence holds can start
//! that program on a terminal of its own making and write keys to
//! it, and the program can't tell those keys from the person's. A
//! portal started before a switch moved the declared program still
//! runs the one from before, so its word isn't taken until it is
//! started again. On a Mac the node tells the person's own by fewer
//! marks than on Linux, and whatever it tells so that runs the
//! declared program is taken as the portal.

use std::fs;

use super::super::{Processes, persons_own};
use super::Tells;
use crate::declared::{Declared, NotKnown};

/// Why the process at a connection isn't proved the portal.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::node) enum Not {
    /// What the machine declares gave no answer as it was read.
    Unread,
    /// The machine declares no program as saying where the
    /// person's keys go.
    Undeclared,
    /// Nothing names the process at the connection.
    Unnamed,
    /// The process isn't read as one of the person's own login.
    Anothers,
    /// The machine's kernel names no program of a process, as a
    /// Mac's that tells nothing of the node's own process.
    NoPrograms,
    /// The declared program leads nowhere.
    LeadsNowhere,
    /// The process, by its number, isn't read as running the
    /// declared program: it runs another, has ended, or was never
    /// this account's to read.
    Another(i32),
    /// The process isn't known to be the one that connected, in
    /// the words that says so.
    Moved(String),
}

impl Not {
    /// Why a surface's word is dropped for it, as the node's log
    /// and a refusal say it of an asker.
    pub(super) fn dropped(&self) -> String {
        /// How the declared program is told of.
        const DECLARED: &str = "the program this machine declares as saying where the \
                                person's keys go";
        match self {
            Self::Unread => "what this machine declares gave no answer as it was read".to_owned(),
            Self::Undeclared => {
                "this machine declares nothing as saying where the person's keys go".to_owned()
            }
            Self::Unnamed => super::UNNAMED.to_owned(),
            Self::Anothers => "it isn't read as a process of the person's own login".to_owned(),
            Self::NoPrograms => "this machine's kernel names no program of a process".to_owned(),
            Self::LeadsNowhere => format!("{DECLARED} leads nowhere"),
            Self::Another(pid) => format!("process {pid} isn't read as running {DECLARED}"),
            Self::Moved(why) => why.clone(),
        }
    }
}

/// That the asker is the portal the person runs: the process
/// `client` at the connection, its number and its start as read
/// when the connection was taken up, judged `persons` own by what
/// claims it and told the person's by its forebears and its unit
/// ([`persons_own`]), running the program this machine declares, as
/// far as that is `known`, read where it leads now and held to the
/// program the kernel names of that process ([`Tells::runs`]), and
/// still that process once all of it is read. Else why not.
pub(in crate::node) fn proved(
    (client, started): (Option<i32>, Option<u64>),
    persons: bool,
    processes: &Processes,
    known: &Result<Option<Declared>, NotKnown>,
) -> Result<(), Not> {
    let declared = known.as_ref().map_err(|NotKnown| Not::Unread)?;
    let proves = declared
        .as_ref()
        .and_then(|declared| declared.proves_keys.as_ref())
        .ok_or(Not::Undeclared)?;
    let pid = client.ok_or(Not::Unnamed)?;
    if !persons || persons_own(Some(pid), processes, "").is_err() {
        return Err(Not::Anothers);
    }
    let tells = Tells::of(processes).ok_or(Not::NoPrograms)?;
    let leads = fs::canonicalize(&proves.program).map_err(|_| Not::LeadsNowhere)?;
    // A process whose program can't be read has ended, or was never
    // this account's to read: either way it isn't read as running
    // the declared one.
    if tells.runs(pid, &leads).is_err() {
        return Err(Not::Another(pid));
    }
    crate::node::worker::still_the_asker((pid, started), processes).map_err(Not::Moved)
}
