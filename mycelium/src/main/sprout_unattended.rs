//! What `mycelium sprout --unattended` says of a node from before a
//! sprout said nobody attends its session, at either socket, and how
//! such a node's refusal is known. Kept apart from `sprouting.rs`,
//! which declares it, for that file's length.

use std::io;

use mycelium::wire::{Answer, NO_SUCH_ASK};

/// What `mycelium sprout --unattended` says where the node it asked is
/// from before a sprout said nobody attends its session, at either
/// socket: that node refused the whole ask, so nothing began, and the
/// command asks nothing in its stead, since the same ask without the
/// word starts a lane somebody attends. No call mends it, so it says
/// what would and whose that is to bring about, and who is told ends
/// it ([`before_unattended`]).
const BEFORE_UNATTENDED: &str = "the node here is older than --unattended, so nothing was \
                                 started: it would start the lane as one somebody attends. \
                                 What mends it is a build of mycelium here that keeps the \
                                 word, this command's build or a later, which is for whoever \
                                 keeps this machine to bring about. No call starts such a \
                                 lane on this machine until then: ";

/// What refuses a sprout that said nobody attends its session, once a
/// node from before the word has refused it ([`BEFORE_UNATTENDED`],
/// then who is told).
pub(super) fn before_unattended() -> io::Error {
    io::Error::other(format!("{BEFORE_UNATTENDED}{}", mycelium::acts::TELLS))
}

/// Whether `answer` is how a node from before a sprout said nobody
/// attends its session refuses, at its own socket, the sprout that
/// says so: as a request it can't read, naming that key, or, where it
/// is from before a sprout was a node's own to judge, naming the
/// sprout itself. The command asks that node for the start it judged
/// here, which such a node reads without the word, so it is asked
/// nothing more either.
pub(super) fn refused_before_unattended(answer: &Answer) -> bool {
    let unread = "not a request: unknown field `unattended`";
    let no_sprouts = |why: &str| why.starts_with("not a request") && why.contains("Sprout");
    matches!(answer, Answer::Err(why) if why.starts_with(unread) || no_sprouts(why))
}

/// Whether `answer` is how a worker socket from before a sprout said
/// nobody attends its lane refuses the `ask` that says so: as an ask
/// it can't read, naming that key, so nothing of it began. No other
/// refusal is this, nor this one of an ask that said no such word.
pub(super) fn below_before_unattended(ask: &serde_json::Value, answer: &serde_json::Value) -> bool {
    let refused = answer.get("Err").and_then(serde_json::Value::as_str);
    ask["Sprout"].get("unattended").is_some()
        && refused
            .and_then(|why| why.strip_prefix(NO_SUCH_ASK))
            .is_some_and(|why| why.starts_with(": unknown field `unattended`"))
}
