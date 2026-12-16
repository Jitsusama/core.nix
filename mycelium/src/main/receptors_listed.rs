//! What is asked of the receptors, by the words after `receptors`, and
//! the list of them. `mycelium receptors` alone was a usage error, the
//! group having only what a receptor itself runs, though a person
//! types it to read how each receptor stands, as `mycelium cells`
//! alone lists the cells. So the group alone lists them, and
//! `mycelium receptors list` is the same said in full. Into a pipe it
//! is the rows `mycelium cells` draws under its «receptors» heading,
//! and with `-o json` the lines `mycelium cells -o json` prints for
//! them, each byte for byte, so a program that read them there reads
//! them here. At a terminal a person reads a table, each count under
//! the words the row says it by. The cases are
//! `tests/receptors_listed.rs`'s.

use std::io::{self, Write as _};
use std::path::Path;

use clap::Subcommand;
use mycelium::networks::{self, Cell, Is, Mycelium};
use terminal_kit::Align;

use super::{Output, ReceptorFound, ReceptorSaid, ReceptorWants};

/// What is said where no receptor says how it stands.
const NONE: &str = "no receptor says how it stands here";

/// What is asked of the receptors, by the words after `receptors`: the
/// list of them where nothing follows.
#[derive(clap::Args)]
#[command(args_conflicts_with_subcommands = true)]
pub(super) struct ReceptorsAsked {
    #[command(subcommand)]
    pub(super) act: Option<ReceptorAct>,
    #[command(flatten)]
    pub(super) output: Output,
}

/// What a receptor does, and the list of them.
#[derive(Subcommand)]
pub(super) enum ReceptorAct {
    /// Lists each receptor and how it stands.
    ///
    /// As `mycelium receptors` alone does: the rows `mycelium cells`
    /// draws under its receptors, and with `-o json` the lines it
    /// prints for them.
    #[command(after_help = "Example:\n  mycelium receptors list")]
    List {
        #[command(flatten)]
        output: Output,
    },
    /// Says how this receptor stands now.
    ///
    /// Written whole over what it said before, its counts and times
    /// alone. GitHub's, Slack's and reviews' changes, on a say given
    /// `--owner`, and calls'
    /// events, on every reading or quiet say, are written whole to a
    /// second file beside it, so such a say naming none empties that
    /// list. Any other word is refused.
    #[command(
        override_usage = "mycelium receptors say [OPTIONS] --state <STATE>\n       --every <EVERY> --pid <PID> <SOURCE>",
        after_help = "Example:\n  mycelium receptors say slack --state reading \\\n    --today 4 --addressed 2 --every 300 --pid 4242"
    )]
    Say(ReceptorSaid),
    /// Prints what this machine's cells want read of a source.
    ///
    /// The cover of every sense the node has taken of SOURCE, a unit a
    /// line in the order units sort by: each wanted unit once, a change
    /// wanted by its number beside its repository wanted whole, and
    /// nothing of which cell wants it. A receptor reads these and no
    /// more, and only of a run that ended well: one
    /// that didn't says nothing of what is wanted. No line and a run
    /// that ended well mean no sense of that source is taken here, as
    /// of a word no unit opens with, since no list of sources is kept.
    /// A worker machine's reader, with no node's socket, asks the worker
    /// socket it is told, where it is told the realm asked of too.
    #[command(after_help = "Example:\n  mycelium receptors wants changes")]
    Wants(ReceptorWants),
    /// Hands the node what a reader found a source's units hold now.
    ///
    /// Reads its input, a line a unit as the source says one, such as
    /// `{"unit": "changes/git.example/jsama/tern/12", "fields":
    /// {"checks": "passing"}, "ends": false}` for `changes`. The node
    /// keeps what each wanted unit holds and tells each cell that
    /// senses it what moved. A line of a unit no cell senses is
    /// dropped. One that is none of its source's is refused whole, the
    /// rest are still taken, and the run then ends 1. Prints how many
    /// units moved, held what they held, weren't wanted or were
    /// refused. Taken only from the person's own login, never a cell;
    /// or on a worker machine, through the worker socket the reader is
    /// told, from the account its lanes run as, and marked as its word.
    #[command(
        after_help = "Example:\n  mycelium receptors wants changes | a-reader | mycelium receptors found changes"
    )]
    Found(ReceptorFound),
}

/// The counts a receptor's row says, each under the words the row
/// says it by, in the row's order.
const COUNTS: [&str; 7] = [
    "this hour",
    "today",
    "to you",
    "wanted",
    "sensed by",
    "fed this hour",
    "fed today",
];

/// Which columns go first where the terminal is too narrow for them
/// all, by place: what it fed this hour, what it brought in this hour,
/// what it fed today, then how many units are wanted.
const GIVE_WAY: [usize; 4] = [7, 2, 8, 5];

/// A receptor's row of the table: its name, how it stands, and each
/// of [`COUNTS`], empty where nothing said it. Its name is its
/// source's and its machine's and how it stands one of a state's
/// words, as its cell was made, and the kit's table holds back what
/// a terminal would act on in either.
fn row(receptor: &Cell) -> Vec<String> {
    let counts = receptor.counts;
    let counted = receptor.counted.as_deref().copied().unwrap_or_default();
    let figures: [Option<u64>; 7] = [
        counts.map(|counts| counts.hour.into()),
        counts.map(|counts| counts.today.into()),
        counts.map(|counts| counts.addressed.into()),
        receptor.wanted,
        counted.sensed_by,
        counted.fed.map(|fed| fed.hour.into()),
        counted.fed.map(|fed| fed.today.into()),
    ];
    let state = receptor.state.as_deref().unwrap_or("unheard");
    let mut row = vec![receptor.name.clone(), state.to_owned()];
    row.extend(figures.map(|figure| figure.map(|count| count.to_string()).unwrap_or_default()));
    row
}

/// The receptors among `mycelium`'s cells as a person reads them, a
/// table, with no line where there is no receptor; and none where no
/// person reads stdout.
fn table(mycelium: &Mycelium) -> Option<Vec<String>> {
    let receptors = mycelium.cells.iter();
    let rows: Vec<Vec<String>> = receptors
        .filter(|cell| cell.is == Is::Receptor)
        .map(row)
        .collect();
    if rows.is_empty() {
        return Some(Vec::new());
    }
    let mut columns = vec![("receptor", Align::Left), ("state", Align::Left)];
    columns.extend(COUNTS.map(|count| (count, Align::Right)));
    super::tabled::table(&columns, &rows, &GIVE_WAY)
}

/// Lists each receptor of the realm and how it stands, read as
/// [`super::cells_read`] reads the cells: with `-o json` the line of
/// each as `mycelium cells -o json` prints it; for a person a table;
/// and otherwise the rows `mycelium cells` draws under its receptors.
/// Where there is none it says so in one line, and with `-o json`
/// prints no line.
pub(super) fn listed(
    socket: &Path,
    worker: Option<&Path>,
    realm: &str,
    output: &Output,
) -> io::Result<()> {
    let (mycelium, _) = super::cells_read(socket, worker, realm)?;
    if output.json() {
        let receptors = mycelium.cells.iter();
        return receptors
            .filter(|cell| cell.is == Is::Receptor)
            .try_for_each(super::print_line);
    }
    let rows = table(&mycelium).unwrap_or_else(|| networks::receptors(&mycelium, &super::look()));
    let mut out = io::stdout().lock();
    if rows.is_empty() {
        return writeln!(out, "{NONE}");
    }
    rows.iter().try_for_each(|row| writeln!(out, "{row}"))
}
