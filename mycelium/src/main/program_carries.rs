//! What `mycelium carry` takes of a program that asks a carry, and
//! the three asks it puts to this machine's node for one: the carry
//! said with a reason, the taking back of the order it left, and a
//! pass of a session's scratch taken ahead of its carry.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::ahead::Asked;
use mycelium::carry::{Standing, through};

use super::print_line;

#[path = "sends_ahead.rs"]
mod sends_ahead;

/// What a program says of the order its carry leaves.
#[derive(Debug, clap::Args)]
pub(super) struct Order {
    /// How many seconds the order stands through its session's
    /// refusal, 1 to 3600: a session that refuses keeps it and goes
    /// once nothing holds it, and the node carrying it on waits that
    /// long and ten minutes more. Taken only from a program in an
    /// agents' unit on the machine that made the one its sessions
    /// run on; unsaid, a refusal spends the order.
    #[arg(
        long,
        value_name = "SECONDS",
        requires = "why",
        conflicts_with_all = ["itself", "though_unshown"],
        value_parser = clap::value_parser!(u64).range(1..=3600)
    )]
    pub(super) stands: Option<u64>,
    /// Takes back the order a program's carry of this quest to
    /// `--to` left standing: each of its sessions is told, none is
    /// carried, and one that already left goes on.
    #[arg(long, conflicts_with_all = ["why", "stands", "itself", "though_unshown"])]
    pub(super) withdrawn: bool,
    /// Carries nothing: takes one pass of the scratch of SESSION,
    /// which runs on this machine, ahead to `--to`. This machine's
    /// node packs what changed since the last pass that stood
    /// there, sends it and has that machine lay it, so the carry
    /// that follows brings only what changed since. Prints one JSON
    /// line, `{"kind":"ahead","session","to"}` with `"stands"`, the
    /// pass that stands whole there, or `"not"`, why none was due;
    /// a pass that failed prints `{"kind":"failed","why"}` and
    /// exits 1.
    #[arg(
        long,
        value_name = "SESSION",
        conflicts_with_all = ["why", "stands", "withdrawn", "itself", "though_unshown"]
    )]
    pub(super) ahead: Option<String>,
}

impl Order {
    /// What came of the ask this says in a carry's place, of
    /// `quest` and the machine `to` at this machine's node at
    /// `socket`: the taking back of an order, or a pass ahead. None
    /// where it says neither, and a carry is asked.
    pub(super) fn asked_apart(
        &self,
        socket: &Path,
        (quest, to): (&str, &str),
    ) -> Option<io::Result<ExitCode>> {
        if self.withdrawn {
            return Some(Self::take_back(socket, (quest, to)).map(|()| ExitCode::SUCCESS));
        }
        let of = Asked {
            quest: quest.to_owned(),
            session: self.ahead.clone()?,
            to: to.to_owned(),
        };
        Some(sends_ahead::asked(socket, &of))
    }

    /// Whether a carry said with it is its node's whoever runs the
    /// command: only a node waits an order out.
    pub(super) fn is_its_nodes(&self) -> bool {
        self.stands.is_some()
    }

    /// Asks this machine's node at `socket` to have `quest`'s
    /// sessions carried to the machine `to` from the one they run
    /// on, for the reason `why` and with its order standing as this
    /// says ([`through::asked_for_a_reason`]), and the node judges
    /// who asks. A JSON line on standard output says first that the
    /// carry is a node's, which ending this command doesn't stop;
    /// the last is its answer, or a `find` line that failed.
    pub(super) fn carry(
        &self,
        socket: &Path,
        (quest, to): (&str, &str),
        why: &str,
    ) -> io::Result<()> {
        let standing = Standing {
            stands: self.stands,
            withdrawn: false,
        };
        let said = format!(
            "asking this machine's node to have {quest} carried to {to} from the machine \
             its sessions run on; a node carries it, so ending this command doesn't stop it"
        );
        answered(&said, || {
            through::asked_for_a_reason(socket, (quest, to), (why, standing))
        })
    }

    /// Asks this machine's node at `socket` to take back the order
    /// of `quest`'s sessions to the machine `to`
    /// ([`through::asked_withdrawn`]). A JSON line on standard
    /// output says first what is asked; the last is the node's
    /// answer, naming each session told, or a `find` line that
    /// failed.
    pub(super) fn take_back(socket: &Path, (quest, to): (&str, &str)) -> io::Result<()> {
        let said = format!(
            "asking this machine's node to take back the carry of {quest} to {to} that a \
             program ordered; a session that already left goes on"
        );
        answered(&said, || through::asked_withdrawn(socket, (quest, to)))
    }
}

/// Prints the `find` line `said`, then what `asked` answers: the
/// node's answer, or a `find` line that failed with its words.
fn answered(
    said: &str,
    asked: impl FnOnce() -> Result<serde_json::Value, String>,
) -> io::Result<()> {
    print_line(&serde_json::json!({"step": "find", "state": "doing", "said": said}))?;
    match asked() {
        Ok(carried) => print_line(&carried),
        Err(why) => {
            print_line(&serde_json::json!({"step": "find", "state": "failed", "said": why}))?;
            Err(io::Error::other(why))
        }
    }
}
