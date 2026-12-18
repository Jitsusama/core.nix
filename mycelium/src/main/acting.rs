//! `mycelium act NAME --on MACHINE [--input] [-- WORD]`: the act
//! asked of this machine's node by its name and its machine, with
//! the one word it takes where it takes one and this command's
//! standard input where it is fed, or, by a session a worker's
//! node holds, which has no node's socket, of the worker socket its
//! node named to it.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::wire::Request;

use super::below::fed_below;
use super::{DIDNT_RUN, Went, asked_once};

/// What `mycelium act` is asked with.
#[derive(clap::Args)]
pub(super) struct Acted {
    /// The act's name, as its machine declares it: small letters,
    /// digits and dashes.
    name: String,
    /// The machine that runs it, by name.
    #[arg(long)]
    on: String,
    /// Feed it this command's standard input, read whole first,
    /// where its machine says it is fed: as many bytes as the act
    /// names at most.
    #[arg(long)]
    input: bool,
    /// Have this machine's node keep the ask: it writes the act
    /// down, prints one line that names what it kept and ends 0,
    /// and asks the act's machine until the act has run there. Read
    /// how it ended and what it wrote with `mycelium ran NAME`. Ask
    /// kept only an act that writes nothing twice.
    #[arg(long)]
    kept: bool,
    /// The one word it is asked with, after `--`, where its machine
    /// says it takes one: an https address on a host the act names,
    /// or a path from the root under a folder it names.
    #[arg(last = true, value_name = "WORD")]
    with: Option<String>,
}

/// What `mycelium act` says where this machine's node is from before
/// named acts and read no request in the ask, so no machine was asked
/// anything: what would mend that and whose it is to bring about. No
/// ask mends it, so who is told ends it ([`act_refused`]).
const ACTS_UNKNOWN_HERE: &str = "this machine's node is from before named acts, so nothing \
                                 ran. What mends it is a build of mycelium here that has \
                                 them, this command's build or a later, which is for \
                                 whoever keeps this machine to bring about. No ask from \
                                 here runs an act until then: ";

/// What `mycelium act` says where this machine's node reads named
/// acts and no word with one, so no machine was asked anything: what
/// would mend that and whose it is, as [`ACTS_UNKNOWN_HERE`] does.
const WORD_UNKNOWN_HERE: &str = "this machine's node is from before an act's word, so \
                                 nothing ran. What mends it is a build of mycelium here that \
                                 reads one, this command's build or a later, which is for \
                                 whoever keeps this machine to bring about. No ask from \
                                 here hands an act a word until then: ";

/// What `mycelium act` says where this machine's node reads named
/// acts and no input with one, so no machine was asked anything and
/// none of the input was sent: what would mend that and whose it
/// is, as [`ACTS_UNKNOWN_HERE`] does.
const INPUT_UNKNOWN_HERE: &str = "this machine's node is from before an act's input, so \
                                  nothing ran. What mends it is a build of mycelium here \
                                  that feeds an act its input, this command's build or a \
                                  later, which is for whoever keeps this machine to bring \
                                  about. No ask from here feeds an act until then: ";

/// What `mycelium act` says where this machine's node reads named
/// acts and keeps none, so nothing was written down and no machine
/// was asked anything: what would mend that and whose it is, as
/// [`ACTS_UNKNOWN_HERE`] does.
const KEPT_UNKNOWN_HERE: &str = "this machine's node is from before a kept act, so nothing \
                                 was kept and nothing ran. What mends it is a build of \
                                 mycelium here that keeps one, this command's build or a \
                                 later, which is for whoever keeps this machine to bring \
                                 about. No ask from here is kept until then: ";

/// Why the node sent an act nowhere, as `mycelium act` says it:
/// `why`, its own words, but where they are a node's that reads no
/// such request ([`ACTS_UNKNOWN_HERE`], then who is told), no word
/// with one ([`WORD_UNKNOWN_HERE`], then the same), no input with
/// one ([`INPUT_UNKNOWN_HERE`], then the same) or keeps none
/// ([`KEPT_UNKNOWN_HERE`], then the same).
fn act_refused(why: &str) -> String {
    if why.starts_with("not a request: unknown variant `Act`") {
        format!("{ACTS_UNKNOWN_HERE}{}", mycelium::acts::TELLS)
    } else if why.starts_with("not a request: unknown field `with`") {
        format!("{WORD_UNKNOWN_HERE}{}", mycelium::acts::TELLS)
    } else if why.starts_with("not a request: unknown field `fed`") {
        format!("{INPUT_UNKNOWN_HERE}{}", mycelium::acts::TELLS)
    } else if why.starts_with("not a request: unknown field `kept`") {
        format!("{KEPT_UNKNOWN_HERE}{}", mycelium::acts::TELLS)
    } else {
        why.to_owned()
    }
}

/// Asks the node to run the act `asked` names on the machine it
/// names, writing what it writes as it comes, and ends as it ended,
/// or as a run that couldn't run does ([`DIDNT_RUN`]), saying why. It
/// is asked once: an act refused, or one no node could be asked for,
/// is never asked again here. Asked with `--input` it is fed this
/// command's standard input, which is read whole before anything is
/// asked: one longer than a run is fed is refused with nothing
/// asked, and what its row lets it be fed is its machine's to say.
/// A worker machine's session can't open
/// the node's own socket, so it asks the worker socket its node told
/// it for the realm it is held in, `below`, as a run of that
/// socket's that names the act in a command's place
/// ([`fed_below`]); any other asks `socket`.
///
/// # Errors
///
/// Where its input can't be read, the worker socket can't be asked,
/// or its answer can't be read.
pub(super) fn act_there(socket: &Path, below: Option<&Path>, asked: Acted) -> io::Result<ExitCode> {
    let input = if asked.input {
        match mycelium::run::fed::whole(io::stdin().lock())? {
            Ok(input) => Some(input),
            Err(why) => {
                tell!("mycelium act: {why}");
                return Ok(ExitCode::from(DIDNT_RUN));
            }
        }
    } else {
        None
    };
    let fed = input.as_ref().map(|input| input.len() as u64);
    if let Some(worker) = below {
        let mut ask = serde_json::json!({"on": asked.on, "act": asked.name});
        let mut took = "took an act";
        if let Some(word) = asked.with {
            ask["with"] = word.into();
            took = "took an act's word";
        }
        if let Some(bytes) = fed {
            ask["fed"] = bytes.into();
            took = "took an act's input";
        }
        if asked.kept {
            ask["kept"] = true.into();
            took = "kept an act";
        }
        return fed_below(worker, &ask, ("mycelium act", took), input);
    }
    let act = mycelium::wire::Act {
        name: asked.name,
        on: asked.on,
        with: asked.with,
        fed,
        kept: asked.kept,
    };
    let code = match asked_once(socket, &Request::Act(act), input) {
        Ok(Went::Ended { code, .. }) => code,
        Ok(Went::Refused(why)) => {
            tell!("mycelium act: {}", act_refused(&why));
            DIDNT_RUN
        }
        Ok(Went::Unanswered { why, .. }) => {
            tell!("mycelium act: no node was asked, so nothing ran: {why}");
            DIDNT_RUN
        }
        // Once the node was asked the act may run, whatever failed.
        Err(error) => {
            tell!(
                "mycelium act: the node was asked, and its answer was lost, so the act may \
                 have run: {error}"
            );
            DIDNT_RUN
        }
    };
    Ok(ExitCode::from(code))
}
