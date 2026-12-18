//! What `mycelium carry` takes of a program that asks a carry, and
//! the two asks it puts to this machine's node for one: the carry
//! said with a reason, and the taking back of the order it left.

use std::io;
use std::path::Path;

use mycelium::carry::{Standing, through};

use super::print_line;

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
    // The session a pass ahead is taken of, which no word says yet.
    #[arg(skip)]
    pub(super) ahead: Option<String>,
}

impl Order {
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
