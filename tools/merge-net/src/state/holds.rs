//! The holds that stand at once, kept in the hold's one file.
//!
//! The net mends nothing itself, so a second break can come while the
//! first still stands, and each is held until its own test is mended.
//! A switch reads one file, `hold.json`, so the holds are kept there as
//! one: the first with the next under its `behind`, and so on. One that
//! stops switches always stands before one that lets them through, a
//! hold whose search couldn't tell or whose merge the machine already
//! runs, so the file a switch reads is there while any hold stops it.

use serde_json::Value;

use super::State;

impl State {
    /// Every hold that stands, the one a switch reads first, each without
    /// those behind it.
    pub fn holds(&self) -> Vec<Value> {
        let mut holds = Vec::new();
        let mut next = self.hold();
        while let Some(mut hold) = next {
            next = hold
                .as_object_mut()
                .and_then(|kept| kept.remove("behind"))
                .filter(Value::is_object);
            holds.push(hold);
        }
        holds
    }

    /// The hold on `test`, if one stands.
    pub fn hold_of(&self, test: &str) -> Option<Value> {
        self.holds().into_iter().find(|hold| hold["test"] == test)
    }

    /// Keep `holds` as the holds that stand, in their order but for those
    /// that let switches through, which go behind those that stop them.
    /// None clears the hold.
    pub fn set_holds(&self, holds: Vec<Value>) -> Result<(), String> {
        let (stops, lets): (Vec<Value>, Vec<Value>) = holds.into_iter().partition(stops_switches);
        let mut first: Option<Value> = None;
        for mut hold in stops.into_iter().chain(lets).rev() {
            if let Some(behind) = first.take() {
                hold["behind"] = behind;
            }
            first = Some(hold);
        }
        match first {
            Some(hold) => self.set_hold(&hold),
            None => self.clear_hold(),
        }
    }
}

/// Whether `hold` stops switches: one whose search couldn't tell which
/// merge broke its test, or whose merge the machine already runs, lets
/// them through.
fn stops_switches(hold: &Value) -> bool {
    hold["unsettled"] != true && hold["already_runs"] != true
}
