//! What `mycelium regrow` takes, and the regrow it asks: of this
//! machine's node at its own socket, or, from a session whose node
//! runs as another account, at the worker socket that node told it.
//! Either answers once the session is present, or says why it
//! regrew none, and the command ends 1 on any refusal.

use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE;
use mycelium::wire::{NO_SUCH_ASK, Regrew, Regrow, Request};

use super::{Client, Output, answered_below, print_line};

#[derive(clap::Args)]
pub(super) struct Regrowing {
    /// The session, by its id or address.
    pub(super) session: String,
    #[command(flatten)]
    pub(super) output: Output,
}

/// What a node from before it regrew a session says of the ask,
/// within the words it refuses a line it reads no request in.
const UNKNOWN_TO_IT: &str = "unknown variant `Regrow`";

/// What the command says where its node is from before the ask.
const BEFORE_REGROW: &str = "this machine's node is from before it regrew a session, so it \
                             read no ask in this and nothing was ended or begun: it regrows \
                             one once it runs a build that does";

/// Whether `why` is a node from before it regrew a session saying
/// so, at its own socket or its worker socket: it opens as a line
/// that socket reads no ask in does, and names the word straight
/// after, so a refusal that only quotes those words is the node's
/// own.
fn from_before(why: &str) -> bool {
    let below = format!("{NO_SUCH_ASK}: ");
    [UNREAD_BY_AN_OLDER_NODE, below.as_str()]
        .iter()
        .any(|opens| {
            why.strip_prefix(opens)
                .is_some_and(|read| read.starts_with(UNKNOWN_TO_IT))
        })
}

/// Asks for the session `asked` names to be regrown, at the worker
/// socket `below` where this process was told one and else of the
/// node at `socket`, and says where it stands now: its machine, its
/// address, its new hold, the folder or tree it began in, the hold
/// that was ended for it where one was, and how long it took. Asked
/// for JSON, it prints the answer as it was given. It ends 1 where
/// nothing was regrown, the reason said.
pub(super) fn regrow(
    socket: &Path,
    below: Option<&Path>,
    asked: &Regrowing,
) -> io::Result<ExitCode> {
    let session = asked.session.clone();
    let answer = if let Some(worker) = below {
        let ask = serde_json::json!({"Regrow": {"session": session}});
        answered_below(worker, &ask, &|why| io::Error::other(why.to_string()))?
    } else {
        let ask = Request::Regrow(Regrow { session });
        serde_json::to_value(Client::connect(socket)?.answer(&ask)?)?
    };
    let regrew = serde_json::from_value::<Regrew>(answer["Ok"]["Regrew"].clone());
    if asked.output.json() {
        print_line(&answer)?;
        return Ok(ExitCode::from(u8::from(regrew.is_err())));
    }
    let Ok(regrew) = regrew else {
        let why = match answer["Err"].as_str() {
            Some(why) if from_before(why) => BEFORE_REGROW.to_owned(),
            Some(why) => why.to_owned(),
            None => match answer["Refused"]["why"].as_str() {
                Some(why) => why.to_owned(),
                None => format!("the node answered {answer}"),
            },
        };
        tell!("mycelium regrow: {why}");
        return Ok(ExitCode::from(1));
    };
    tell!("mycelium regrow: {}", said(&regrew));
    Ok(ExitCode::SUCCESS)
}

/// The one line that says a session regrown: where, as what, in
/// which hold and place, what was ended for it and how long it took.
fn said(regrew: &Regrew) -> String {
    let started = &regrew.started;
    let place = match &started.tree {
        Some(tree) => format!("the tree {}", tree.name),
        None => started.folder.display().to_string(),
    };
    let ended = match &regrew.ended {
        Some(ended) => format!("its hold {ended}, whose program was not presenting, was ended"),
        None => "no hold was ended for it".to_owned(),
    };
    format!(
        "{} regrew {} as {} in the hold {}, in {place}; {ended}; present after {:.1} s; join \
         it with: {}",
        started.machine,
        regrew.session,
        regrew.address,
        started.held,
        Duration::from_millis(regrew.took_ms).as_secs_f64(),
        started.attach.join(" ")
    )
}
