//! A stranger's run: a command whose code is not the person's own.

use crate::facts::Machine;

/// What follows a launcher's refusal of the words a machine declares
/// for a stranger's run, so its reader knows which words were read.
pub const ITS_WORDS: &str =
    " (these are its `runs_stranger`, the words a stranger's run goes through)";

/// What `machine` refuses a stranger's run with where its strict
/// fence declares no words for one.
#[must_use]
pub fn declares_none(_machine: &str) -> String {
    todo!()
}

/// What refuses a stranger's run that would be handed on to
/// `machine`, which says no words for one.
#[must_use]
pub fn says_none(_machine: &str) -> String {
    todo!()
}

/// What refuses an act of `machine` that its ask says is a
/// stranger's run.
#[must_use]
pub fn no_act(_machine: &str) -> String {
    todo!()
}

/// Why a command asks its node no stranger's run, where it asks
/// none: `named` the one machine it names, of `machines` as its
/// node lists them.
#[must_use]
pub fn unasked(_machines: &[Machine], _named: Option<&str>) -> Option<String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // KP0L6A's terms for each refusal: the machine first, under 240
    // characters with a name as long as a made machine's, and ending
    // on what a session can do, never on whose it is to mend.
    #[test]
    fn each_refusal_of_a_strangers_run_opens_with_its_machine_and_ends_on_a_way() {
        let long = format!("kestrel-{}", "9".repeat(27));
        let acts = format!("as `mycelium act NAME --on {long}`");
        let each = [
            (declares_none(&long), "and say the lack here as a finding"),
            (says_none(&long), "and say the lack there as a finding"),
            (no_act(&long), acts.as_str()),
        ];
        for (refusal, way) in each {
            assert!(
                refusal.starts_with(&long) && refusal.ends_with(way),
                "its machine first, and a way last: {refusal}"
            );
            assert!(
                refusal.chars().count() < 240,
                "under 240 characters with a name of 35: {refusal}"
            );
        }
    }
}
