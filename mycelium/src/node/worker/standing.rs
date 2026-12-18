//! How sessions stand on this machine, as a worker asks it by their
//! ids: the node's own answer, through the worker socket.

use super::super::Shared;
use super::{Reply, Said, reads};
use crate::store::Store;

/// How each session of `asked` stands on this machine, as the node's
/// own socket answers it ([`Shared::stands`]), to any process the
/// worker socket admits, in a hold or in none: what purges the trees
/// cut for a worker's sessions runs in no hold. It says which of five ways
/// an id its asker names stands, and nothing a presence holds. The log says
/// that it was asked, never of which sessions nor of how many: a line is
/// left unsaid for a minute by its whole text ([`reads::told`]), and
/// whoever asks picks the count, so a line that said it was written at
/// every ask of another count.
pub(super) fn asked<S: Store>(shared: &Shared<S>, asked: &[String]) -> Reply {
    let stands = shared.stands(asked)?;
    reads::told("the worker's account asked how sessions stand here".to_owned());
    Ok(Said::Stands(stands))
}

/// Answers a connection whose first ask is how `asked` stand
/// ([`asked`]). One that hung up already hears nothing.
pub(super) async fn tell<S: Store>(
    shared: &Shared<S>,
    asked: &[String],
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let _ = super::write(&mut writing, &self::asked(shared, asked)).await;
}
