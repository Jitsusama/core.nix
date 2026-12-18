//! The one line a pass asked sent prints: what a program that
//! orders a move reads to know which pass stands whole where its
//! session will land, in the keys the session's harness says a pass
//! in.

use serde_json::{Value, json};

use super::{Asked, Outcome};

/// The line `outcome` is printed as for the pass `of`: its session
/// and the machine it went to with `stands`, the pass that stands
/// whole there, or `not`, why none was due; and a pass that failed
/// as `failed` with its why.
#[must_use]
pub fn line(of: &Asked, outcome: &Outcome) -> Value {
    match outcome {
        Outcome::Stands(pass) => {
            json!({"kind": "ahead", "session": of.session, "to": of.to, "stands": pass})
        }
        Outcome::Not(why) => {
            json!({"kind": "ahead", "session": of.session, "to": of.to, "not": why})
        }
        Outcome::Failed(why) => json!({"kind": "failed", "why": why}),
    }
}

/// Whether `outcome` is one a command ends well on: every one but a
/// pass that failed.
#[must_use]
pub const fn ended_well(outcome: &Outcome) -> bool {
    !matches!(outcome, Outcome::Failed(_))
}
