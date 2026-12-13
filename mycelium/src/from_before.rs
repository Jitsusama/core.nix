//! What a session is told where the node behind its worker socket was
//! started before it took what the session asked there.

/// What a session that asked its node something through its worker
/// socket is told where that node was started before it did `what`,
/// said as "took a run" is, and answered `why`, or gave no reason
/// where `why` is none: who to tell, since a session starts no node
/// on any machine and a restart is a call that fails from where it
/// stands. It says "this machine": none of its callers holds its
/// machine's name, a worker socket's refusal naming none.
#[must_use]
pub fn told(what: &str, why: Option<&str>) -> String {
    let told = format!(
        "the node here was started before it {what} through its worker socket, and a session \
         starts no node: tell your orchestrator, as a finding, that this machine's node runs a \
         build from before it"
    );
    match why {
        Some(why) => format!("{told} ({why})"),
        None => told,
    }
}
