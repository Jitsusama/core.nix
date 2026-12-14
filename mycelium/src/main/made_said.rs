//! What `mycelium made` takes, and the word it says to this
//! machine's node for the program that made a machine.

use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use mycelium::wire::{MadeSaid, MadeWord, Request, Response};

use super::{Client, Lines};

/// How long the connect to the node is given, and then the word and
/// its answer together: the command ends within twice this, inside
/// the five seconds a maker's program gives it.
const WITHIN: Duration = Duration::from_secs(2);

/// The most bytes of an answer read: two keys, one a line of words.
const ANSWER_AT_MOST: u64 = 64 * 1024;

/// What a node from before it took a maker's word says of one, in
/// the words its reader refuses a line by.
const UNKNOWN_TO_IT: &str = "unknown variant `MadeSaid`";

/// What ends each word that the node kept nothing of, or may not
/// have: a maker's program owes nothing more, since the way in
/// says the same as the node next dials.
const AT_ITS_DIAL: &str = "the machine's way in says what it did at its node's next dial";

/// What a maker's program did to a machine it made.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(super) enum MadeWordAsked {
    /// It stopped the machine, which keeps its disks.
    Stopped,
    /// It started the machine again.
    Started,
    /// It released the machine, which is gone for good.
    Released,
}

impl From<MadeWordAsked> for MadeWord {
    fn from(asked: MadeWordAsked) -> Self {
        match asked {
            MadeWordAsked::Stopped => Self::Stopped,
            MadeWordAsked::Started => Self::Started,
            MadeWordAsked::Released => Self::Released,
        }
    }
}

/// What `mycelium made` is asked to say.
#[derive(clap::Args)]
pub(super) struct MadeAsked {
    /// The place the maker's program gave the machine as it made it.
    place: String,
    /// What it did to the machine there.
    #[arg(value_enum)]
    said: MadeWordAsked,
    /// Who or what did it: one line of at most 200 characters.
    #[arg(long)]
    by: String,
    #[command(flatten)]
    lines: Lines,
}

/// Says `asked` to the node at `socket` and prints the one line it
/// answers, kept or not: a word the node kept nothing of is no
/// failure, the maker having done nothing wrong.
///
/// # Errors
///
/// The node's refusal, in its words; that the node is from before
/// it took a maker's word; or that it wasn't reached or didn't
/// answer within twice [`WITHIN`], where the word may yet be kept.
pub(super) fn say(socket: &Path, asked: MadeAsked) -> io::Result<()> {
    let MadeAsked {
        place,
        said,
        by,
        lines: Lines,
    } = asked;
    let said = said.into();
    let request = Request::MadeSaid(MadeSaid { place, said, by });
    let within = WITHIN.as_secs();
    let mut node = Client::connect_bounded(socket, WITHIN, ANSWER_AT_MOST).map_err(|error| {
        io::Error::other(format!(
            "this machine's node wasn't reached within {within} s ({error}), so it took \
             no word and nothing is lost: {AT_ITS_DIAL}"
        ))
    })?;
    let answered = node.ask(&request).map_err(|error| {
        io::Error::other(format!(
            "this machine's node was said a maker's word and didn't answer it whole \
             within {within} s ({error}), so it may have kept the word or not: \
             {AT_ITS_DIAL}"
        ))
    })?;
    match answered {
        Ok(Response::MadeSaid(answered)) => writeln!(io::stdout().lock(), "{}", answered.words),
        Ok(other) => Err(io::Error::other(format!(
            "the node answered a maker's word with {other:?}, so nothing is known kept: \
             {AT_ITS_DIAL}"
        ))),
        Err(why) if why.contains(UNKNOWN_TO_IT) => Err(io::Error::other(format!(
            "this machine's node runs a build from before it took a maker's word, so \
             nothing is kept and nothing is lost: {AT_ITS_DIAL}"
        ))),
        Err(why) => Err(io::Error::other(why)),
    }
}
