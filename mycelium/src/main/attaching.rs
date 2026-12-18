//! What `mycelium attach` takes: which session it joins, and where.

/// Which session `attach` joins, and where.
#[derive(clap::Args)]
pub(super) struct Attaching {
    /// A held session's id, as `holds` lists it; or a cell's name, its
    /// address or words of its title, as `cells` finds it. None joins
    /// the cell that has needed you longest.
    #[arg(conflicts_with = "host")]
    pub(super) id: Vec<String>,
    /// The pi host holding the conversation, by its key, such as
    /// `work-attended`.
    #[arg(long, requires = "session")]
    pub(super) host: Option<String>,
    /// The conversation's pi session id within that host.
    #[arg(long, requires = "host")]
    pub(super) session: Option<String>,
    /// The machine it runs on, when it isn't this one.
    #[arg(long)]
    pub(super) on: Option<String>,
    /// With `--on`, the words that join it from here, after `--`.
    #[arg(last = true, requires = "on")]
    pub(super) words: Vec<String>,
    /// With `--on`, the first wait to join again, in milliseconds.
    #[arg(long, hide = true, requires = "on")]
    pub(super) first_wait: Option<u64>,
    /// A machine this node's link reaches, to open the cell named through
    /// while no link of this node's reaches the machine that holds it.
    #[arg(long, conflicts_with_all = ["on", "host"])]
    pub(super) through: Option<String>,
    /// With `--on` and a hold's id, joins it by the words this
    /// machine's node says join it over its own link, as a machine
    /// that reaches this one by its provider's program asks it to
    /// for `attach --through`. It is that machine's word and no
    /// person's, so the help lists it nowhere.
    #[arg(
        long,
        hide = true,
        requires = "on",
        conflicts_with_all = ["words", "host", "first_wait"]
    )]
    pub(super) through_here: bool,
    /// Joins the hold named for a terminal on another machine: this
    /// command's input goes to its holder and what the holder shows
    /// comes out. A node's word, never the person's.
    #[arg(
        long,
        hide = true,
        requires = "id",
        conflicts_with_all = ["on", "host", "through"]
    )]
    pub(super) piped: bool,
    /// Joins back the window that waits here by this token: this
    /// command's input goes to the window and what the window says
    /// comes out. A node's word, never the person's.
    #[arg(
        long,
        hide = true,
        value_name = "TOKEN",
        conflicts_with_all = ["id", "on", "host", "through", "piped"]
    )]
    pub(super) back: Option<String>,
}
