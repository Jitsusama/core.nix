//! What `mycelium sprout` takes.

use std::path::PathBuf;

use mycelium::placement::Need;

use super::{Output, model, need};

#[derive(clap::Args)]
pub(super) struct Sprouting {
    /// The machine it starts on, by name; if none, where placement
    /// chooses, where its folder is a repository's own checkout under
    /// `~/src` fetching from a remote or a bare repository's trunk (this
    /// one where the machine chosen hasn't it), else this one. Name this
    /// one for work on what a checkout holds uncommitted. From a
    /// worker's session, a room beside its own, with `--in` its zone.
    #[arg(long)]
    pub(super) on: Option<String>,
    /// What the machine it starts on must be, as for `place`, such as
    /// `cloud`; given again for each. Where no `--on` names one, it
    /// starts on whichever meets them, made for the person if none does.
    /// From a worker's session they choose no machine: it starts below
    /// its own hold, or on the room `--on` names, only where that
    /// machine is what they say, and none is made for it.
    #[arg(long = "need", value_parser = need)]
    pub(super) needs: Vec<Need>,
    /// The model its session runs on, as pi names one, such as
    /// `anthropic/claude-fable-5-2`; if none, the one the machine it
    /// starts on chooses.
    #[arg(long, value_parser = model)]
    pub(super) model: Option<mycelium::wire::Model>,
    /// The folder it works in, or a place by name, such as
    /// `//system/reef` or `reef`; or `none`, for work with no
    /// repository, which begins in a folder of its own on whichever
    /// machine placement chooses, where no folder or place is so named.
    /// Or a repository by its host, such as `example.com:owner/skiff`
    /// or `github:owner/skiff`, which begins in its checkout here, and
    /// where no checkout here is of it begins with none, its session
    /// told to clone it.
    /// A folder said from `~` is the one in this account's home. From
    /// a worker's session `none` begins it on its own machine, below
    /// no tree.
    #[arg(long = "in")]
    pub(super) folder: Option<PathBuf>,
    /// The cell it comes from, by its address or its quest's id, which
    /// its quest is tied to on the map: one to forty letters, digits
    /// and dashes, opening with no dash. A session that makes its
    /// quest from a seed is tied by an address alone: a quest's id is
    /// left out of the seed, and the log of the node asked says so.
    #[arg(long)]
    pub(super) from: Option<String>,
    /// From a worker's session: a name for this one start, given
    /// again when asking again after no answer came, so the lane
    /// already beginning is joined, not begun twice. With `--on` and
    /// none, it is asked under a fresh name, said where the ask fails.
    #[arg(long)]
    pub(super) once: Option<String>,
    /// From a cell's session: what the person typed that this
    /// start is asked for, as that session says it, in JSON:
    /// `{"line": the SHA-256 of the typed line, "at": when it was
    /// typed, in milliseconds, "changes": [what it asks a look at,
    /// one to eight]}`. The lane is told it as that session's
    /// word, beside how its hold stood then as the node read it;
    /// one that could not be so is left out, as is one said by a
    /// command the session fenced or started through a shell, and
    /// the lane starts all the same.
    #[arg(long)]
    pub(super) typed: Option<String>,
    /// The quest its session works, by that quest's id, where one is
    /// already made for the work: its session is told to load that
    /// quest and make none, and where the load is refused there, to
    /// say so to the session that asked and do nothing more. Without
    /// it, its session makes a quest of its own. This shares no
    /// quest: one made on another machine than the session starts
    /// on is shared with that machine first, by `mycelium share
    /// QUEST --to MACHINE`. A node older than the option starts
    /// nothing for it, and this command says so.
    #[arg(long, value_name = "ID")]
    pub(super) quest: Option<String>,
    /// Joins it from this terminal once it starts, rather than leaving it
    /// running in no window for Go To to open when it is wanted.
    #[arg(long)]
    pub(super) join: bool,
    #[command(flatten)]
    pub(super) output: Output,
    /// The work: a link alone, or words. Options go before them or among
    /// them; words that open with a dash go after `--`.
    #[arg(required = true)]
    pub(super) words: Vec<String>,
}
