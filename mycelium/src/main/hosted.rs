//! Joining a conversation a pi host on this machine holds.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::hold::journal::{Broke, SystemJournal};
use mycelium::ssh::By;
use mycelium::{hold, hosted_attach, place};

use super::runtime;

/// Says in `journal` that the attach of `session` through `host` of
/// `realm` broke, where `left` is a fault. However a host lets a window
/// go is no fault, one that can't be reached among them: the window
/// says it in words of its own and its holder may wait it out.
pub(super) fn break_journalled(
    journal: &SystemJournal,
    realm: &str,
    host: &str,
    session: &str,
    left: &io::Result<hosted_attach::Left>,
) {
    if let Err(why) = left {
        journal.broke(&Broke {
            realm: realm.to_owned(),
            host: host.to_owned(),
            session: session.to_owned(),
            why: why.to_string(),
        });
    }
}

/// Joins `session` through the pi host `host` of `realm` on this machine
/// until the host lets it go, exiting [`hold::holder::RELEASED`] when it
/// lets the conversation go back to plain pi, and [`hold::holder::GONE`]
/// when it stayed gone past its patience for a restart, never answered
/// the first join, isn't running here, or can't be reached, so a holder
/// keeps the window for it to come back, told so first
/// ([`hold::say_gone`]), and told whether the host was ever here since it
/// started ([`hold::say_reached`]), so the window says which. While it
/// joins, the node at `node` is told of the join whenever somebody is at
/// it ([`mycelium::viewed::told_while`]), a link key's ask as any
/// but one that key's words said, as `by`, is an agent's.
pub(super) fn attach_hosted(
    realm: &str,
    node: &Path,
    (host, session): (&str, &str),
    by: Option<By>,
) -> io::Result<ExitCode> {
    let runtime_dir = place::login_runtime().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "this login has no runtime folder")
    })?;
    let socket = hosted_attach::socket(&runtime_dir, realm, host)
        .map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))?;
    // A host started before the runtime folder moved still serves where it
    // was, until it restarts.
    let socket = place::found(
        &socket,
        place::former_runtime().and_then(|dir| hosted_attach::socket(&dir, realm, host).ok()),
    );
    if !socket.exists() {
        let how = if hold::reached_before(host) {
            tell!("mycelium: no pi host {host} is running here");
            hold::Gone::Away
        } else {
            tell!("mycelium: no pi host {host} has run here since this window opened");
            hold::Gone::Unseen
        };
        hold::say_gone(how);
        return Ok(ExitCode::from(hold::holder::GONE));
    }
    let runtime = runtime()?;
    let joining = hosted_attach::join_here(&socket, session);
    let telling = mycelium::viewed::told_while(node, (host, session), by, joining);
    let left = runtime.block_on(telling);
    // Typing is read on a thread of its own, waiting on a key nobody will
    // press now.
    runtime.shutdown_background();
    // The window says a fault as this returns and may close on it, as a
    // launcher's does, so the journal of this machine is told it first.
    break_journalled(&SystemJournal::here(), realm, host, session, &left);
    let left = left?;
    // A socket nobody listens on, as a host that crashed leaves, says no
    // host ran; any that answered, however late, did.
    let answered = !matches!(left, hosted_attach::Left::Unreachable);
    if answered {
        hold::say_reached(host);
    }
    match &left {
        hosted_attach::Left::Detached(why) => tell!("mycelium: {why}"),
        hosted_attach::Left::Released => {
            tell!("mycelium: the pi host {host} let the conversation go back to plain pi");
        }
        hosted_attach::Left::Gone => tell!("mycelium: the pi host {host} has gone"),
        hosted_attach::Left::Unreachable => tell!("mycelium: the pi host {host} can't be reached"),
        hosted_attach::Left::Unanswered(within) => {
            tell!("mycelium: the pi host {host} didn't answer the join in {within:?}");
        }
        // Joining here comes back from a suspend or a restart by itself.
        hosted_attach::Left::Suspended | hosted_attach::Left::Restarting => {}
    }
    if left.exit_code() == hold::holder::GONE {
        hold::say_gone(if answered || hold::reached_before(host) {
            hold::Gone::Away
        } else {
            hold::Gone::Unseen
        });
    }
    Ok(ExitCode::from(left.exit_code()))
}
