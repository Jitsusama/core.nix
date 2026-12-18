//! What `mycelium share` and `mycelium unshare` take, how a share
//! gives its quest to the machine it names, how an unshare stops
//! one, and how long past its bound a share told to wait may take to
//! answer.

use std::io;

use mycelium::share::reached::Reached;

use super::{Here, open, print_line};

/// How long past its bound a share told to wait may take to say what it
/// found: whoever runs it under a time of their own, as the harness's
/// spawn does, is answered before that time ends it having said nothing.
/// Longer than the wait's own last looks take where this machine's node
/// answers none of them, two asks of two seconds a look, so what those
/// find is still what is said.
pub(super) const SHARE_SAYS_PAST: std::time::Duration = std::time::Duration::from_secs(10);

/// A hypha to stop sending, and the one machine to stop sending it to,
/// if only one.
#[derive(clap::Args)]
pub(super) struct Unsharing {
    #[command(flatten)]
    pub(super) here: Here,
    /// The hypha's id, such as `QEST-20261112-HARBOR`.
    pub(super) quest: String,
    /// The machine to take it back from, by name; none stops its share.
    #[arg(long)]
    pub(super) from: Option<String>,
}

/// Stops sending a quest: to the one machine `--from` names, or to every
/// machine, printing a JSON line saying so.
pub(super) fn unshare(unsharing: Unsharing, realm: String) -> io::Result<()> {
    let Unsharing { here, quest, from } = unsharing;
    let (_, _, shares) = open(here, realm)?;
    match from.as_deref() {
        Some(from) => shares.take_back(from, &quest)?,
        None => shares.ledgers().stop(&quest)?,
    }
    print_line(&serde_json::json!({"quest": quest, "stopped": true, "from": from}))
}

/// Says on stderr what a share that found the machine holding its
/// hypha says of the READMEs above that the machine holds another
/// copy of ([`Reached::above_behind_said`]). Whatever asks a share
/// before a session leaves keeps what it says there in its log, so
/// no session leaves to read an older copy of its lead's README
/// with nothing said of it.
pub(super) fn above_behind_told(reached: &Reached) {
    if let Some(said) = reached.above_behind_said() {
        mycelium::lines::tell(&format!("mycelium: {said}"));
    }
}

/// A hypha to share, and the machine to wait for, if any.
#[derive(clap::Args)]
pub(super) struct Sharing {
    #[command(flatten)]
    pub(super) here: Here,
    /// The hypha's id, such as `QEST-20261112-HARBOR`.
    pub(super) quest: String,
    /// A folder of the hypha's scratch to share too, such as `notes`;
    /// none is shared unless named, but its handover, and one holding
    /// more than 10,000 files or 4 GiB is refused. A worker given the
    /// hypha only to read is sent none of it unasked, which a share
    /// with `--to` says as it answers.
    #[arg(long)]
    pub(super) scratch: Vec<String>,
    /// The machine to wait for, by name.
    #[arg(long, requires = "wait")]
    pub(super) to: Option<String>,
    /// Waits until `--to` holds what it is sent of the hypha's record
    /// and named scratch, and each README above it that it is served,
    /// at this machine's versions, failing past `--within`. For a
    /// worker given a session it counts a README above as held where
    /// the worker holds any copy, and the answer names as
    /// `above_behind` each one whose copy is not this machine's.
    #[arg(long, requires = "to")]
    pub(super) wait: bool,
    /// How many seconds to wait at most. Told none, the wait
    /// goes on while files land, and fails once 120 seconds
    /// pass in which `--to` holds none more. Past 120, a linked
    /// node slow to say it holds the hypha is given them all;
    /// at 120 or under, and told none, it is given 30.
    #[arg(long, requires = "wait")]
    pub(super) within: Option<u64>,
    /// Gives `--to`, a worker, the hypha for a session there: what a
    /// session there writes of its record comes home, as with
    /// `--write`, and it is sent what a worker left the hypha only to
    /// read is, so nothing of its scratch unasked, its handover among
    /// it, with its attachments whole. A machine given the hypha
    /// with `--write` stays given it whole, which the share says;
    /// `--write` gives one given it for a session the rest, and
    /// `--read` takes its writing back.
    // `--seat` is its older word, taken still and shown by no help:
    // every harness out types it, and the lines the node and this
    // command say of what it gives name it, until each installed
    // mycelium takes both words.
    #[arg(long = "for-a-session", alias = "seat", requires = "to")]
    #[arg(conflicts_with_all = ["write", "read", "attachments"])]
    pub(super) seat: bool,
    #[command(flatten)]
    pub(super) given: Given,
}

/// What a share gives the machine it names of its hypha.
#[derive(clap::Args, Clone, Copy)]
pub(super) struct Given {
    /// Gives the hypha to `--to`, a worker, to write as well as read, so
    /// what a session there writes of its record comes home: each file
    /// only where built on this machine's copy, and otherwise put beside
    /// it, never its harness log, and a removal only of a file that only
    /// workers wrote, kept here first. Sharing it again to that machine
    /// without `--write` leaves it given so, and `--read` takes the
    /// writing back.
    #[arg(long, requires = "to")]
    pub(super) write: bool,
    /// Takes back the writing `--to` was given with `--write` and leaves
    /// it the hypha to read, so what a session there wrote of it that
    /// this machine hasn't taken, and what it writes from then on, comes
    /// home no longer. With no `--attachments` it takes back the
    /// attachments `--to` was given whole as well. Either is taken back
    /// though the share is then refused. A share that says neither
    /// `--read` nor `--write` leaves both as they stand.
    #[arg(long, requires = "to", conflicts_with = "write")]
    pub(super) read: bool,
    /// Gives `--to`, a worker left the hypha only to read, its
    /// attachments whole: those over 256 KiB, which such a worker is
    /// otherwise not sent. Its scratch stays on this machine all the
    /// same. Sharing it again to that machine with neither `--read`
    /// nor `--write` leaves them given, `--read` with no
    /// `--attachments` takes them back, and `--write` gives the
    /// writing in their place.
    #[arg(long, requires = "read", conflicts_with = "write")]
    pub(super) attachments: bool,
}

impl Given {
    /// How the share gives its quest, by what it was asked.
    pub(super) fn gift(self) -> Gift {
        match (self.write, self.read, self.attachments) {
            (true, ..) => Gift::Write,
            (_, true, true) => Gift::Attached,
            (_, true, false) => Gift::Read,
            _ => Gift::Stands,
        }
    }
}

/// How a share gives its quest to the machine it names.
#[derive(Clone, Copy)]
pub(super) enum Gift {
    /// As it stands: to read, or to write where it was given so before.
    Stands,
    /// To write as well as read, whole.
    Write,
    /// For a session there: to write its record, sent what a reader
    /// is with its attachments whole, where it wasn't given it whole
    /// before.
    Session,
    /// Only to read, taking back the writing it was given, and the
    /// attachments it was given whole.
    Read,
    /// Only to read, as [`Self::Read`], with its attachments whole.
    Attached,
}
