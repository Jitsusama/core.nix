//! The end, on the machine that holds a session, of a join carried
//! through a pipe: `mycelium attach --piped ID`, which a node runs
//! for a terminal on another machine, by its link key where the hold
//! is on a machine it dials. And the end on the terminal's machine,
//! where that machine dials nothing: `mycelium attach --back TOKEN`,
//! which the dialler of its link runs there by its link key. And the
//! window itself on such a machine: an `attach --on` that waits to be
//! joined back, has its node ask the dialler, and joins through the
//! stream that comes ([`back_or`]).

use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use mycelium::client::Client;
use mycelium::hold::attach::gone_before_joining;
use mycelium::wire::join_back::{DIALLED, UNHELD};
use mycelium::wire::{JoinBack, Request, Response};
use mycelium::{hold, place, rejoin};

use super::{Far, Joining, asked_wrongly_by, ended_for, runtime};

/// How long a window waits on its node to say it is being joined
/// back: the node waits on the dialler's answer over their link.
const ASKED_WITHIN: Duration = Duration::from_secs(45);

/// How long a window waits on the stream once its node said which
/// machine joins it back: that machine's login here, by its link key.
const JOINED_WITHIN: Duration = Duration::from_secs(20);

/// How long a stream lasts at least to count as one that joined: a
/// session that ended reads as held for a moment yet, and each
/// stream to it ends as it begins.
const BRIEF: Duration = Duration::from_secs(3);

/// How many streams in a row may end as they begin before the window
/// is closed.
const BRIEF_MOST: u32 = 5;

/// Joins the session `far` names from this terminal by a stream the
/// machine that dialled this one's link dials back, where this
/// machine's node (`node`, its realm and socket) has it asked; and as `otherwise` joins
/// it where the node asks none, as where it dials the session's
/// machine itself, which is said only where the reason is another.
/// A session within a pi host is joined by `otherwise` alone.
pub(super) fn back_or(
    node: (&str, &Path),
    far: Far<'_>,
    waits: rejoin::Waits,
    otherwise: impl FnOnce(&str, &Path, Far<'_>, rejoin::Waits) -> io::Result<u8>,
) -> io::Result<ExitCode> {
    let held = match &far.target {
        rejoin::Target::Held(id) if hold::is_an_id(id) => Some(id.clone()),
        _ => None,
    };
    let unjoined = match held.map(|id| joined_back(node, far.on, &id, waits)) {
        Some(Ok(())) => return Ok(ExitCode::SUCCESS),
        Some(Err(why)) => why,
        None => None,
    };
    if let Some(why) = unjoined.filter(|why| !why.contains(DIALLED)) {
        tell!("mycelium: not joined back: {why}");
    }
    otherwise(node.0, node.1, far, waits).map(ExitCode::from)
}

/// Joins the session held as `id` on the machine `on` from this
/// terminal through streams dialled back, one after another, until
/// its machine says it is held no more, streams end as they begin
/// [`BRIEF_MOST`] times running, or no stream has come for as long
/// as a join waits on a way that dropped ([`rejoin::LEFT_AFTER`]).
/// Between two asks it waits as a join does between two tries
/// (`waits`): its first wait after a stream that held, and twice as
/// long after each that didn't, up to its most, each drawn from its
/// half up so windows that lost one link together ask again apart.
///
/// # Errors
///
/// Why no stream joined it at all, where one is known: nothing was
/// joined, and the terminal is as it was.
fn joined_back(
    node: (&str, &Path),
    on: &str,
    id: &str,
    waits: rejoin::Waits,
) -> Result<(), Option<String>> {
    let runtime = runtime().map_err(|error| Some(error.to_string()))?;
    let ended = joined_again(&runtime, node, (on, id), waits);
    // Typing is read on a thread of its own, waiting on a key nobody presses now.
    runtime.shutdown_background();
    ended
}

/// What [`joined_back`] does, on `runtime`.
fn joined_again(
    runtime: &tokio::runtime::Runtime,
    node: (&str, &Path),
    (on, id): (&str, &str),
    waits: rejoin::Waits,
) -> Result<(), Option<String>> {
    let (mut joined, mut brief, mut unjoined_since) = (false, 0, None);
    let mut wait = waits.first;
    loop {
        let began = Instant::now();
        let why = match joined_once(runtime, node, on, id) {
            Ok(()) => {
                joined = true;
                unjoined_since = None;
                brief = if began.elapsed() < BRIEF {
                    brief + 1
                } else {
                    0
                };
                if brief == BRIEF_MOST {
                    tell!(
                        "mycelium: each stream to {id} on {on} ended as it began, so the window \
                         leaves it"
                    );
                    return Ok(());
                }
                format!("the stream to {id} on {on} ended")
            }
            Err(why) if !joined => return Err(why),
            Err(Some(why)) if why.contains(UNHELD) => {
                tell!("mycelium: {id} on {on} is held no more");
                return Ok(());
            }
            Err(why) => why.unwrap_or_else(|| "this machine's node didn't answer".to_owned()),
        };
        let since = *unjoined_since.get_or_insert(began);
        if since.elapsed() >= rejoin::LEFT_AFTER {
            tell!("mycelium: nothing joined {id} on {on} since, so the window leaves it: {why}");
            return Ok(());
        }
        if since == began {
            tell!("mycelium: {why}; joining it again, and Ctrl+C leaves it");
        }
        if began.elapsed() >= waits.held {
            wait = waits.first;
        }
        let half = wait / 2;
        std::thread::sleep(half + half.mul_f64(mycelium::link::budget::afresh()));
        wait = (wait * 2).min(waits.most);
    }
}

/// Joins the session held as `id` on `on` once: waits at a socket of
/// this window's own, has the node at `node.1` ask the machine that
/// dialled this one's link to join it back, takes the stream of that
/// machine alone, and says the join through it until it ends.
///
/// # Errors
///
/// Why nothing joined it, in the node's words where it refused, and
/// none where no node answered.
fn joined_once(
    runtime: &tokio::runtime::Runtime,
    (realm, socket): (&str, &Path),
    on: &str,
    id: &str,
) -> Result<(), Option<String>> {
    let waiting = {
        let _within = runtime.enter();
        hold::back::Awaited::bound(&place::held(realm))
    };
    let waiting = waiting.map_err(|error| Some(format!("no window waits here: {error}")))?;
    let join = JoinBack {
        machine: on.to_owned(),
        held: id.to_owned(),
        token: waiting.token().to_owned(),
        from: None,
    };
    let asked = Client::connect_within(socket, ASKED_WITHIN)
        .and_then(|mut node| node.ask(&Request::JoinBack(join)));
    let from = match asked {
        Ok(Ok(Response::JoiningBack { from })) => from,
        Ok(Ok(_)) => return Err(Some("its node answered another ask".to_owned())),
        Ok(Err(why)) => return Err(Some(why)),
        Err(_) => return Err(None),
    };
    let stream = runtime
        .block_on(waiting.joined(JOINED_WITHIN, &from))
        .map_err(|_| {
            let within = JOINED_WITHIN.as_secs();
            Some(format!(
                "{from} joined no window here within {within} seconds"
            ))
        })?;
    let joined = runtime.block_on(hold::attach::join_through_here(stream));
    joined.map_err(|error| Some(error.to_string()))
}

/// Joins the session held as `id` in `realm` for a terminal elsewhere:
/// this command's input goes to its holder as it comes and what the
/// holder shows comes out, until the holder lets go or the input ends.
/// Nothing else is written out, which is the terminal's to draw, and a
/// hold that has ended is said as a link key's ask is told it.
pub(super) fn attach_piped(realm: &str, id: &str) -> io::Result<ExitCode> {
    if !hold::is_an_id(id) {
        return Err(asked_wrongly_by("attach --piped takes a hold's id"));
    }
    let dir = place::held(realm);
    let socket = hold::socket(&dir, id);
    if !socket.exists() {
        return Err(ended_for(&dir, id, Joining::OverALink));
    }
    let runtime = runtime()?;
    let (input, output) = (tokio::io::stdin(), tokio::io::stdout());
    let piped = runtime.block_on(hold::piped::piped(&socket, input, output));
    // Input is read on a thread of its own, waiting on bytes nobody sends now.
    runtime.shutdown_background();
    match piped {
        Err(error) if gone_before_joining(&error) => Err(ended_for(&dir, id, Joining::OverALink)),
        piped => piped.map(|()| ExitCode::SUCCESS),
    }
}

/// Joins back the window that waits by `token` in `realm`, for the
/// machine `from` where a link key proved one asks it: this command's
/// input goes to the window as it comes and what the window says
/// comes out, until either is over. A token no window waits by is
/// refused in the words the wait's own end gives. A window takes the
/// stream of the machine it asked alone, so one asked by no key is
/// let go by every window, as another machine's is.
pub(super) fn attach_back(realm: &str, token: &str, from: Option<&str>) -> io::Result<ExitCode> {
    if !hold::back::is_a_token(token) {
        return Err(asked_wrongly_by("attach --back takes a window's token"));
    }
    let runtime = runtime()?;
    let (input, output) = (tokio::io::stdin(), tokio::io::stdout());
    let dir = place::held(realm);
    let from = from.unwrap_or_default();
    let carried = runtime.block_on(hold::back::back(&dir, token, from, input, output));
    // Input is read on a thread of its own, waiting on bytes nobody sends now.
    runtime.shutdown_background();
    carried.map(|()| ExitCode::SUCCESS)
}
