//! Who is joined to a conversation a pi host holds, as its node
//! counts the joins said to it: what that host is answered as it
//! asks of the conversation by its id, so it tells that the person
//! is at a conversation by nothing the conversation was handed.
//!
//! No node hears a conversation begin, since a host begins one at
//! its own socket, so nothing of a start is answered. The asker is
//! taken as the conversation's host by the proof its word for a
//! spawner is taken by ([`host`]), and any other is refused.

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use super::super::super::Shared;
use super::super::super::asker::host::{self, Term, Unproved};
use super::super::super::asker::{self, Claim, Processes};
use super::super::super::uncounted::Hosted;
use super::super::{Reply, Said};
use super::asker_hold;
use super::started::Starter;
use crate::declared::controls_escaped;
use crate::store::Store;

/// The most bytes a conversation is named in: an id is far shorter,
/// and one longer is refused before anything is weighed.
const LONGEST: usize = 256;

/// How much of the conversation it named a refusal says.
const SAID_CHARS: usize = 64;

/// How a refusal ends where no host is told on this machine or of
/// this process, which leaves a host one thing to do: hold the
/// conversation as it holds an answer that counts nothing.
const UNCOUNTED: &str = "; take no count as nobody proved there";

/// How the joins of a conversation a pi host holds stand
/// ([`joined`]).
#[derive(Debug, serde::Serialize)]
pub(in crate::node::worker) struct JoinsTold {
    /// The hold its asker, the host, runs in.
    held: String,
    /// Who began the conversation: nobody this node may name.
    by: Starter,
    /// The conversation asked of.
    conversation: String,
    /// How many joins of it stand: left out where this node can't
    /// count them, which never means that none does.
    #[serde(skip_serializing_if = "Option::is_none")]
    joined: Option<u32>,
    /// When the last join left, where none stands and this node
    /// kept when.
    #[serde(skip_serializing_if = "Option::is_none")]
    unjoined_since: Option<jiff::Timestamp>,
}

/// What the process `client` is answered that asks who is joined to
/// `conversation`: how the joins said to this node of it stand
/// ([`crate::node::joins::Standing::hosted`]), with the hold the
/// asker runs in, only while that process is proved the pi host
/// that holds the conversation. A presence here says a host holds
/// a session as that conversation, and the asker proves as that
/// session's host ([`holder`]). Where this node can't count the
/// joins, neither count is answered, never 0. A machine where no
/// host can be told from a command refuses before anything is read
/// of the asker, and an asker in no hold is refused as any ask of
/// its own hold is ([`asker_hold`]). The proof reads the asker's
/// files on a look of the node's own, by its bounds. It writes
/// nothing; a refusal of the proof's is said in the log
/// ([`refused`]).
pub(in crate::node::worker) async fn joined<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    conversation: &str,
) -> Reply {
    if conversation.len() > LONGEST {
        return Err(format!(
            "a conversation is named in at most {LONGEST} bytes; name it by its id"
        ));
    }
    let said = |why: &Unproved| refused(shared, why, conversation);
    let procs = host::heard(&shared.processes).map_err(|why| said(&why))?;
    let procs = procs.to_owned();
    let held = asker_hold(&shared.held, client, &shared.processes)?;
    let standing = shared.standing();
    let claims: Vec<Claim> = (standing.iter())
        .filter_map(|presence| Claim::of(&presence.session, &presence.body))
        .collect();
    let says = |presence: &crate::store::Presence| {
        let hosted = Hosted::said_by(&presence.body)?;
        (hosted.conversation == conversation).then(|| (presence.session.clone(), hosted.host))
    };
    let saying: Vec<(String, String)> = standing.iter().filter_map(says).collect();
    let processes = Arc::clone(&shared.processes);
    let (hosts, logs) = (shared.hosts.clone(), shared.logs.clone());
    let look = move || {
        let files = (&*processes, hosts.as_path(), logs.as_path());
        Ok(holder(&procs, client, &saying, &claims, files))
    };
    let what = "which pi host holds the conversation";
    let proved = shared.looks.answered(what, look).await?;
    let host = proved.map_err(|why| said(&why))?;
    let stand = (shared.lock().joins).hosted(&shared.machine, &host, conversation);
    Ok(Said::JoinedOwn(JoinsTold {
        held,
        by: Starter::Unknown,
        conversation: conversation.to_owned(),
        joined: stand.map(|(joined, _)| joined),
        unjoined_since: stand.and_then(|(_, left)| left),
    }))
}

/// The key of the pi host the process `client` is proved to be, by
/// the first of `saying` it holds: each a session whose presence
/// says a host holds it as the conversation asked of, with that
/// host's key. The session is proved its process's own alone
/// ([`asker::one::owned_alone`]), so no other session's files are
/// read, and the process its host as a spawner's is
/// ([`host::holds`]), among the processes in `procs`, by a claim
/// that says the host by that key: the joins are counted under it,
/// so it is the key the host's own record bears and no other word
/// of the presence's.
fn holder(
    procs: &Path,
    client: (i32, Option<u64>),
    saying: &[(String, String)],
    claims: &[Claim],
    (processes, hosts, logs): (&Processes, &Path, &Path),
) -> Result<String, Unproved> {
    // The term goes unsaid in this answer's words, so it is the
    // proof's first whatever fails here.
    let mut why = Unproved::NoHost(client.0, Term::Owner);
    let Some(ticks) = client.1 else {
        return Err(why);
    };
    for (session, key) in saying {
        let alone = asker::one::owned_alone(claims, processes, hosts, logs, session);
        let Ok((owner, _)) = alone else {
            continue;
        };
        let owners = [(session.clone(), owner)];
        let keyed: Vec<Claim> = (claims.iter())
            .filter(|claim| claim.host.as_deref() == Some(key.as_str()))
            .cloned()
            .collect();
        match host::holds(procs, (client.0, ticks), session, &owners, &keyed) {
            Ok(()) => return Ok(key.clone()),
            Err(opened @ Unproved::Opened(_)) => why = opened,
            Err(_) => {}
        }
    }
    Err(why)
}

/// What an asker not proved the host of `conversation` is refused
/// with, for `why`. It is said on the node's stderr too, since a
/// host refused may be a command trying: once for each reason, its
/// digits aside, and again an hour on, kept as the refusals of a
/// host's word for a spawner are
/// ([`asker::Spawners::first_refusal`]). The conversation named
/// leads the line, cut short and its control characters escaped,
/// since anyone may name one. No reason kept names it, so askers
/// that name many each say no more, and none holds a word a process
/// chose, so each is said as it is. The asker reads the reason and
/// what is left it to do ([`UNCOUNTED`]); the log, the reason alone.
fn refused<S: Store>(shared: &Shared<S>, why: &Unproved, conversation: &str) -> String {
    let cut: String = conversation.chars().take(SAID_CHARS).collect();
    let named = controls_escaped(&cut);
    let kept = match why {
        Unproved::Unattended => "this machine runs unattended, where every run is told its \
                                 agent, so no host is told of its conversation"
            .to_owned(),
        Unproved::Startless => "this machine can't say when a process started, so no host is \
                                told of its conversation"
            .to_owned(),
        Unproved::Traced(why) => format!("{why}, so a host's ask can't be told from a command's"),
        Unproved::NoHost(pid, _) => {
            format!("process {pid} is no pi host this node proved holds that conversation")
        }
        Unproved::Opened(why) => format!("{why}, so its ask can't be told from a command's"),
    };
    if shared.spawners.first_refusal(&kept, Instant::now()) {
        said!("mycelium: who is joined to conversation {named} isn't told: {kept}");
    }
    match why {
        Unproved::NoHost(pid, _) => format!(
            "process {pid} is no pi host this node proved holds conversation {named}, so it \
             is not told who is joined to it; ask with no `conversation` to read the start \
             of your own hold"
        ),
        _ => format!("{kept}{UNCOUNTED}"),
    }
}
