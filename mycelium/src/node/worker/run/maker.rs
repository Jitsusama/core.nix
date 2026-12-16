//! A run asked of the machine that made this one, which is no
//! worker beside it ([`sprout::lacking`] refuses it as this
//! machine's home): the one machine that reaches the person's
//! others, so a session here could run a command on a worker beside
//! its own and nowhere a person works. It is asked of that machine
//! as a strictly fenced agent's, whatever fence its asker's hold
//! runs in, as a lane sprouted there is ([`sprout::maker`]): a
//! person's things may be there, and placement sends no agent's run
//! to looser ground. That machine's own end of the link says strict
//! again, counts it and places it, whatever this says.

use super::super::super::Shared;
use super::sprout;
use crate::store::Store;

/// Whether `named` is the machine that made this one, as this node
/// reads it for itself ([`sprout::maker::made_this`]), which the
/// run `hold` asks is then asked of.
///
/// # Errors
///
/// Where it is and no link here reaches it now, in a line that ends
/// on what its asker can do.
pub(super) fn names_it<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    named: &str,
) -> Result<bool, String> {
    if !sprout::maker::made_this(shared, named) {
        return Ok(false);
    }
    let here = &shared.machine;
    if !shared.asks.reached().iter().any(|one| one == named) {
        return Err(format!(
            "no link here reaches {named}, which made {here}, so {hold} runs nothing there \
             now: ask again once one does"
        ));
    }
    Ok(true)
}
