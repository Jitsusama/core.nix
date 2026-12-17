//! How many times a name moved among the sessions a node holds: the
//! count whoever keeps the names every cell goes by holds them to.
//!
//! A node names each cell by its session's address and by each other
//! address the session lists, a holder's before another's and this
//! machine's before another machine's. The names are asked for at
//! every ask of the ties, the hubs and a weaving, and they move only
//! when a session comes, goes or changes one of the few words they are
//! made of. Most of what a session changes is none of those: it goes
//! from work to rest and back, and says another title, many times an
//! hour. So the sessions count each change that could move a name, and
//! the names are made anew only once the count has moved.

use serde_json::Value;

use super::State;
use crate::record::{Session, State as Standing};

/// The words of a session a name is made of: the machine that says
/// it, its address, whether it runs, the addresses it lists and the
/// subjects it declares. Whether it holds a subject is read of the
/// last three and its address, so two sessions alike in these five
/// are named alike wherever they stand among the others.
type Bearing<'a> = (&'a str, &'a str, bool, &'a Value, &'a Value);

/// The words of `session` a name is made of.
fn bearing(session: &Session) -> Bearing<'_> {
    let runs = matches!(session.state, Standing::Busy | Standing::Idle);
    let said = &session.presence;
    (
        session.machine.as_str(),
        session.address.as_str(),
        runs,
        &said["addresses"],
        &said["subjects"],
    )
}

/// Whether `session` in the place of `held`, or come where none was
/// held, differs from it in a word a name is made of.
pub(super) fn moved(held: Option<&Session>, session: &Session) -> bool {
    held.map(bearing) != Some(bearing(session))
}

impl State {
    /// How many times a session came, went or moved a word a name is
    /// made of, so whoever keeps the names the sessions go by knows
    /// whether they stand as it made them.
    #[must_use]
    pub fn named(&self) -> u64 {
        self.named
    }
}
