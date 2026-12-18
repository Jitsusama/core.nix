//! What `mycelium made` takes, and the word it says to this
//! machine's node for the program that made a machine.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use mycelium::wire::{MadeSaid, MadeWord, Request, Response};

use super::{Client, Environment, Exit, Lines};

/// How long the connect to the node is given. What is left of it
/// once connected is what the word is written in and, again, what
/// its answer is read in, so the command ends within twice this,
/// inside the five seconds a maker's program gives it.
const WITHIN: Duration = Duration::from_secs(2);

/// The most bytes of an answer read: two keys, one a line of words.
const ANSWER_AT_MOST: u64 = 64 * 1024;

/// What a node from before it took a maker's word says of one,
/// behind the words every node opens with of a line it reads no
/// request in ([`mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE`]).
const UNKNOWN_TO_IT: &str = "unknown variant `MadeSaid`";

/// What ends each word that the node kept nothing of, or may not
/// have: the way in says the same as the node next dials the make,
/// which may be no sooner than the node's next start.
const AT_ITS_DIAL: &str = "the machine's way in says what it did when this node next dials the \
                           make, which is at this node's next start where it keeps no link to it";

/// What ends a word the node answered nothing to: that it may be
/// said once more, by the call named, and what follows where it
/// isn't. It orders no saying, since the command can't tell a first
/// from a second.
fn once_more(place: &str, said: MadeWord) -> String {
    format!(
        "it may be said once more, {}, which moves nothing twice; left unsaid, {AT_ITS_DIAL}",
        said.call(place)
    )
}

/// Whether `why` is a node from before it took a maker's word
/// saying so: it opens as an unread line does and names the word
/// straight after, so a refusal that only quotes those words back,
/// as in a place or in whose words they are, is the node's own.
fn from_before(why: &str) -> bool {
    why.strip_prefix(mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE)
        .is_some_and(|read| read.starts_with(UNKNOWN_TO_IT))
}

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

/// The command's usage line: the call that is taught, the place
/// after `--`.
pub(super) const USAGE: &str = "mycelium made [OPTIONS] --by <BY> -- <PLACE> <SAID>";

/// The example its help ends on, in that shape.
pub(super) const EXAMPLE: &str = "Example:\n  mycelium made --by its-provider -- wren-7 stopped";

/// What a help flag beside another word of the command's ends on:
/// the call that says a word of any place.
const HELP_BESIDE_A_WORD: &str = "a help flag beside another word of made's is no call, so no node \
                                  is asked: after two dashes a place is a place whatever it is, \
                                  `mycelium made --by WORDS -- PLACE SAID`";

/// What `--by` given no words it could take ends on: the call that
/// says words of any kind.
const BY_TOOK_NO_WORDS: &str = "--by was given no words it could take, so no node is asked: \
                                words that open with a dash are joined to it by an equals sign, \
                                `mycelium made --by=WORDS -- PLACE SAID`";

/// The flags of mycelium's that take the word after them, which is
/// then no command's name.
const TAKE_THE_NEXT_WORD: [&str; 2] = ["--realm", "--socket"];

/// Whether `words`, a command line that asked this command's help,
/// holds a word of the command's beside the flag that asked it: any
/// word after the command's name but one help flag alone, the words
/// that ask that help as JSON set aside, since they say how the help
/// is printed and are no word of a maker's.
fn helped_beside_a_word(words: &[String]) -> bool {
    let words: Vec<&String> =
        super::helped_json::less_its_form(words).unwrap_or_else(|| words.iter().collect());
    let mut before = "";
    let mut words = words.into_iter().skip(1);
    for word in words.by_ref() {
        if word == "made" && !TAKE_THE_NEXT_WORD.contains(&before) {
            break;
        }
        before = word;
    }
    match (words.next(), words.next()) {
        (None, _) => false,
        (Some(only), None) => only != "-h" && only != "--help",
        (Some(_), Some(_)) => true,
    }
}

/// What clap's `error` ends as where this command says it in its own
/// words, and nothing where clap's own stand: its help asked beside
/// another word of its own, which printed and ended 0 a maker's
/// program reads as its word said, and `--by` given no words it could
/// take. Each ends as a call asked wrongly, in one line that ends on
/// the call that works, written whole however narrow the terminal:
/// a call broken over two lines copies as none. It is marked an
/// error where stderr is the journal's, as a run's error is, so a
/// search of the journal for errors finds a word that was never
/// said. Help is printed as ever where a help flag is the command's
/// one word, or where it has none, as in `mycelium help made`.
pub(super) fn no_call(error: &clap::Error) -> Option<ExitCode> {
    use clap::error::{ContextKind, ContextValue, ErrorKind};
    let words = || -> Vec<String> {
        std::env::args_os()
            .map(|word| word.to_string_lossy().into_owned())
            .collect()
    };
    let why = match error.kind() {
        ErrorKind::DisplayHelp if error.render().to_string().contains(USAGE) => {
            helped_beside_a_word(&words()).then_some(HELP_BESIDE_A_WORD)?
        }
        // clap says no usage with a value it wants, so the command
        // is the one the line's words walk to.
        ErrorKind::InvalidValue => {
            let of_by = matches!(
                error.get(ContextKind::InvalidArg),
                Some(ContextValue::String(arg)) if arg == "--by <BY>"
            );
            let of_made = || {
                super::reached(&words())
                    .0
                    .last()
                    .is_some_and(|name| name == "made")
            };
            (of_by && of_made()).then_some(BY_TOOK_NO_WORDS)?
        }
        _ => return None,
    };
    let mark = if Environment::here().journal {
        "<3>"
    } else {
        ""
    };
    tell!("{mark}mycelium: {why}");
    Some(ExitCode::from(Exit::Usage.code()))
}

/// What `mycelium made` is asked to say.
#[derive(clap::Args)]
pub(super) struct MadeAsked {
    /// The place the maker's program gave the machine as it made it,
    /// written after `--` with `--by` before it, as `mycelium made
    /// --by WORDS -- PLACE SAID`. Written bare, a place that is a
    /// flag of this command's or of mycelium's, a cluster of its
    /// short letters or `--` is read as that flag and ends 64 with
    /// no node asked.
    #[arg(allow_hyphen_values = true)]
    place: String,
    /// What it did to the machine there.
    #[arg(value_enum)]
    said: MadeWordAsked,
    /// Who or what did it: one line of at most 200 characters.
    /// Words that open with a dash are joined to it by an equals
    /// sign, as `--by=WORDS`.
    #[arg(long)]
    by: String,
    #[command(flatten)]
    lines: Lines,
}

/// Says `asked` to the node at `socket` and prints the one line it
/// answers, kept or not: a word the node kept nothing of is no
/// failure, the maker having done nothing wrong. Where the node
/// wasn't reached, or answered nothing whole in time, it says so
/// and ends as not now ([`Exit::TryAgain`]), by which a maker's
/// program tells a word it may say once more from one refused.
///
/// # Errors
///
/// The node's refusal, in its words, or that the node is from
/// before it took a maker's word.
pub(super) fn say(socket: &Path, asked: MadeAsked) -> io::Result<ExitCode> {
    let MadeAsked {
        place,
        said,
        by,
        lines: Lines,
    } = asked;
    let said = said.into();
    let again = once_more(&place, said);
    let not_now = |why: String| -> io::Result<ExitCode> {
        tell!("mycelium: {why}: {again}");
        Ok(ExitCode::from(Exit::TryAgain.code()))
    };
    let request = Request::MadeSaid(MadeSaid { place, said, by });
    let mut node = match Client::connect_bounded(socket, WITHIN, ANSWER_AT_MOST) {
        Ok(node) => node,
        Err(error) => {
            return not_now(format!(
                "this machine's node wasn't reached within {} s ({error}), so it took no word",
                WITHIN.as_secs()
            ));
        }
    };
    let answered = match node.ask(&request) {
        Ok(answered) => answered,
        Err(error) => {
            return not_now(format!(
                "this machine's node was said a maker's word and didn't answer it whole in \
                 the time this command gives a word, {} s at the most ({error}), so it may \
                 have kept the word or not",
                (WITHIN * 2).as_secs()
            ));
        }
    };
    match answered {
        Ok(Response::MadeSaid(answered)) => {
            writeln!(io::stdout().lock(), "{}", answered.words)?;
            Ok(ExitCode::SUCCESS)
        }
        Ok(_) => Err(io::Error::other(format!(
            "the node answered a maker's word as it answers another ask, so nothing is \
             known kept: {AT_ITS_DIAL}"
        ))),
        Err(why) if from_before(&why) => Err(io::Error::other(format!(
            "this machine's node runs a build from before it took a maker's word, so \
             nothing is kept: {AT_ITS_DIAL}"
        ))),
        Err(why) => Err(io::Error::other(why)),
    }
}
