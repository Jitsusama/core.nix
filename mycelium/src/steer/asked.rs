//! Who asked a steer: what its own words claim of it, and what the
//! node lays on its line once it proved which of the person's
//! surfaces asked.

use serde_json::{Value, json};

use super::Steer;

/// The field of a steer's line saying who asked it, as the node that
/// wrote the line proved it: the person, by which surface, and when
/// on that node's clock, in milliseconds. The node alone lays it
/// ([`Steer::asked_by`]): it is none of the fields a steer's own
/// words are read for, so one said there is passed over.
const ASKED: &str = "asked";

impl Steer {
    /// Lays on its line that the person asked it by `surface`, as the
    /// node proved `at`, and says whether it did: a wake leaves no
    /// line in an inbox, so nothing is laid on one.
    pub fn asked_by(&mut self, surface: &str, at: i64) -> bool {
        if self.only_wakes() {
            return false;
        }
        let asked = json!({"by": "person", "surface": surface, "at": at});
        self.body.insert(ASKED.to_owned(), asked);
        true
    }
}

/// Whether `said` claims to be from the person, as the harness reads a
/// steer's `from`: naming nobody, Joel, or the person, in any case.
#[must_use]
pub fn claims_the_person(said: &Value) -> bool {
    let from = said.get("from").and_then(Value::as_str).unwrap_or("");
    from.is_empty() || from.eq_ignore_ascii_case("joel") || from.eq_ignore_ascii_case("person")
}
