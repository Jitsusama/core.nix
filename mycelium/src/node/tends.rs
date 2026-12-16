//! Which hold here tends which session a pi host here holds, as each
//! session's tender says its own. Yet to be written: what the cases
//! below name stands here in name alone, so they build and fail for
//! want of it.

use crate::wire::Tends;

/// What a tender is refused where the node reads no process at the
/// other end of its connection.
const UNTOLD: &str = "its node can't tell which process says it tends it";

/// Which hold tends which session now.
#[derive(Debug, Default)]
pub(super) struct Standing;

impl Standing {
    /// Keeps that `hold` tends `session`, answering the key its
    /// connection lets it go by.
    pub(super) fn tend(&self, _hold: &str, _session: &str) -> Result<u64, String> {
        todo!()
    }

    /// Lets go of the word keyed `key`, whose connection closed.
    pub(super) fn leaves(&self, _key: u64) {
        todo!()
    }
}

/// Why `here` takes no word of a session named so.
fn unnamed(_here: &str) -> String {
    todo!()
}

/// Why `here` names no hold for `session`.
fn unheld(_here: &str, _session: &str, _why: &str) -> String {
    todo!()
}

/// Why `here` names `hold` for no session it tends.
fn holds_its_own(_here: &str, _hold: &str, _own: &str) -> String {
    todo!()
}

/// Why `here` names no second hold for `session`.
fn tended_already(_here: &str, _session: &str, _other: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The longest a refusal may be, in characters.
    const LONGEST: usize = 240;

    // A refusal is read on one line of a log and in a tender's own,
    // so each stays under 240 characters whatever the machine, the
    // session and the holds are named, and ends on what to do.
    #[test]
    fn each_refusal_names_its_machine_first_and_stays_under_240_characters() {
        let here = "kestrel-of-a-name-as-long-as-any-is";
        let session = "k".repeat(Tends::SESSION_MOST);
        let hold = "sprout-1796972400000-0badcafe";
        let taken = "the process that asked can't be told from one that took its number since";
        for refusal in [
            unnamed(here),
            unheld(here, &session, UNTOLD),
            unheld(here, &session, taken),
            unheld(
                here,
                &session,
                "this process runs in more than one hold here",
            ),
            holds_its_own(here, hold, &session),
            tended_already(here, &session, hold),
        ] {
            assert!(refusal.starts_with(here), "{refusal}");
            assert!(
                refusal.chars().count() < LONGEST,
                "{} characters: {refusal}",
                refusal.chars().count()
            );
            assert!(
                !refusal.contains(&session),
                "the name isn't said back whole: {refusal}"
            );
        }
    }

    #[test]
    fn one_hold_tends_a_session_and_a_holds_later_word_takes_its_earliers_place() {
        let standing = Standing::default();
        let first = standing.tend("d1", "s-one").expect("the first is kept");
        assert_eq!(
            standing.tend("d2", "s-one"),
            Err("d1".to_owned()),
            "a second hold is refused by the first's name"
        );
        let again = standing.tend("d1", "s-two").expect("its later word");
        assert_ne!(first, again, "a key of its own");
        standing.leaves(first);
        assert_eq!(
            standing.tend("d2", "s-two"),
            Err("d1".to_owned()),
            "the earlier connection's end lets go of nothing the later said"
        );
        assert!(
            standing.tend("d2", "s-one").is_ok(),
            "and the session it named first is free"
        );
        standing.leaves(again);
        assert!(
            standing.tend("d3", "s-two").is_ok(),
            "as the later is, gone"
        );
    }
}
