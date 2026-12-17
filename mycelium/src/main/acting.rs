//! `mycelium act NAME --on MACHINE`: the act asked of this machine's
//! node by its name and its machine, or, by a session a worker's
//! node holds, which has no node's socket, of the worker socket its
//! node named to it.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::wire::Request;

use super::{Acted, DIDNT_RUN, Went, asked_once, run_below};

/// What `mycelium act` says where this machine's node is from before
/// named acts and read no request in the ask, so no machine was asked
/// anything: what would mend that and whose it is to bring about. No
/// ask mends it, so who is told ends it ([`act_refused`]).
const ACTS_UNKNOWN_HERE: &str = "this machine's node is from before named acts, so nothing \
                                 ran. What mends it is a build of mycelium here that has \
                                 them, this command's build or a later, which is for \
                                 whoever keeps this machine to bring about. No ask from \
                                 here runs an act until then: ";

/// Why the node sent an act nowhere, as `mycelium act` says it:
/// `why`, its own words, but where they are a node's that reads no
/// such request ([`ACTS_UNKNOWN_HERE`], then who is told).
fn act_refused(why: &str) -> String {
    if why.starts_with("not a request: unknown variant `Act`") {
        format!("{ACTS_UNKNOWN_HERE}{}", mycelium::acts::TELLS)
    } else {
        why.to_owned()
    }
}

/// Asks the node to run the act `asked` names on the machine it
/// names, writing what it writes as it comes, and ends as it ended,
/// or as a run that couldn't run does ([`DIDNT_RUN`]), saying why. It
/// is asked once: an act refused, or one no node could be asked for,
/// is never asked again here. A worker machine's session can't open
/// the node's own socket, so it asks the worker socket its node told
/// it for the realm it is held in, `below`, as a run of that
/// socket's that names the act in a command's place
/// ([`run_below`]); any other asks `socket`.
///
/// # Errors
///
/// Where the worker socket can't be asked, or its answer can't be
/// read.
pub(super) fn act_there(socket: &Path, below: Option<&Path>, asked: Acted) -> io::Result<ExitCode> {
    if let Some(worker) = below {
        let ask = serde_json::json!({"on": asked.on, "act": asked.name});
        return run_below(worker, &ask, ("mycelium act", "took an act"));
    }
    let act = mycelium::wire::Act {
        name: asked.name,
        on: asked.on,
    };
    let code = match asked_once(socket, &Request::Act(act), None) {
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
