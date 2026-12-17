//! What `mycelium start` takes, and the start it asks the node for.

use std::io;
use std::path::{Path, PathBuf};

use mycelium::wire::{Request, Start};

use super::{Asked, address, print_reply, said_within_home, title};

#[derive(clap::Args)]
pub(super) struct Starting {
    /// What the machine must be, as for `place`.
    #[command(flatten)]
    work: Asked,
    /// The folder it starts in, found at the same place under the home of
    /// the machine it starts on when it is under this one's; if none,
    /// that machine's home. One that machine hasn't is refused where the
    /// start is asked in a fence, as a cell's is, of a machine that
    /// begins sessions under another account's home, as a worker machine does;
    /// any other begins in that machine's home.
    #[arg(long)]
    folder: Option<PathBuf>,
    /// Makes a machine for it from a provider's offer that costs money,
    /// where no machine of the realm takes it. One that costs nothing is
    /// made without it, as is one for the person's own start that names
    /// a machine or needs the cloud.
    #[arg(long)]
    may_cost: bool,
    /// A name for this one start, given again when asking again after no
    /// answer came, so the start already landing is joined, not started
    /// twice.
    #[arg(long)]
    once: Option<String>,
    /// What its cell is called on the map in place of its window's
    /// name: one line of at most 120 characters, with no control
    /// characters. It is kept with the start, and goes with it to the
    /// machine it starts on.
    #[arg(long, value_parser = title)]
    pub(super) title: Option<String>,
    /// The cell that owns the work, by its address, kept with the start
    /// and shown with its session as the owner you name. Only the
    /// starter, the session asking, is proven.
    #[arg(long, value_parser = address)]
    pub(super) owner: Option<String>,
    /// The cell that asked for this one, by its address, where the
    /// session asking starts it for another: kept with the start beside
    /// the starter, as your word alone, which nothing proves, for a map
    /// to draw. The person is `--made-by-person`: `person` here names a
    /// cell. A start joined to an earlier one by `--once` keeps what
    /// that one said; one asked again of a machine that never answered
    /// is kept here as said this time.
    #[arg(
        long,
        value_name = "ADDRESS",
        value_parser = address,
        conflicts_with = "made_by_person"
    )]
    made_by: Option<String>,
    /// Says the person asked for this one, where the session asking
    /// starts it for them: kept with the start as `--made-by` is, as
    /// your word alone.
    #[arg(long)]
    made_by_person: bool,
    /// The program and its arguments, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

/// Asks the node to start `command` where placement says `work` should
/// go, in `folder` as it stands under home there, or in home.
pub(super) fn start(socket: &Path, asked: Starting) -> io::Result<()> {
    print_reply(socket, &Request::Start(start_asked(asked)?))
}

/// The start `asked` asks the node for, its folder said as it stands
/// under home.
pub(super) fn start_asked(asked: Starting) -> io::Result<Start> {
    Ok(Start {
        work: asked.work.into(),
        folder: said_within_home(asked.folder)?,
        strict: false,
        command: asked.command,
        may_cost: asked.may_cost,
        carries: false,
        none_joined: false.into(),
        behind: false.into(),
        once: asked.once,
        title: asked.title,
        owner: asked.owner,
        zone: None,
        made_by: match asked.made_by {
            Some(cell) => Some(mycelium::wire::Maker::Cell(cell)),
            None => asked
                .made_by_person
                .then_some(mycelium::wire::Maker::Person),
        },
        asked: None,
        starter: None,
        arrival_kept: false.into(),
        // The command has no word for it yet, so it says nothing:
        // the node says it of a start asked from a hold it keeps so.
        unattended: mycelium::wire::Unattended::Unsaid,
    })
}
