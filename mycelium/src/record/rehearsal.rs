//! Which want a list of the person's leaves out: a rehearsal's, as
//! its session's row and the want itself both say.
//!
//! A rehearsal is a run of the true road that is no real work. Its
//! session is started as one, and its node says so in its row by
//! its book of starts alone; what it puts to its person its harness
//! marks as a rehearsal's. Such a want is kept, written and
//! answered as any want is, and its session is listed with its word
//! wherever sessions are: only what counts and shows the wants that
//! need the person passes over it, by the one rule here.

use serde_json::Value;

use super::{Session, Want};

/// The key a session's row says it is a rehearsal under, and a want
/// that it is a rehearsal's.
pub const REHEARSAL: &str = "rehearsal";

/// Whether a want is left out of what a node lists as needing its
/// person: only where its session's row says the session is a
/// rehearsal (`rows`) and the want says it is a rehearsal's
/// (`wants`). The row's word is its node's and the want's is its
/// harness's, so a fault of either alone shows the want: a real ask
/// hidden costs its person more than a rehearsal's shown.
#[must_use]
pub const fn left_out(rows: bool, wants: bool) -> bool {
    rows && wants
}

impl Session {
    /// What it waits on its person for, as a list of the person's
    /// counts it: its want, but one left out ([`left_out`]).
    #[must_use]
    pub fn shown_want(&self) -> Option<&Want> {
        let want = self.wants.as_ref()?;
        (!left_out(self.rehearsal, want.rehearsal)).then_some(want)
    }
}

/// What `row`, a session's record as a node writes it, waits on its
/// person for, as a list of the person's counts it: its want, and
/// null where it has none or that is left out ([`left_out`]). Either
/// word is said only by `true`.
#[must_use]
pub fn shown_want(row: &Value) -> &Value {
    static NONE: Value = Value::Null;
    let said = |word: &Value| word.as_bool() == Some(true);
    let want = &row["wants"];
    if left_out(said(&row[REHEARSAL]), said(&want[REHEARSAL])) {
        &NONE
    } else {
        want
    }
}
