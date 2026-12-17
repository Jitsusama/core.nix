//! What the journal says of a handing the node didn't take, with the
//! node's own why.
//!
//! Journald makes an entry of each line the daemon writes, and an
//! entry under the daemon's stamp is read as the daemon's. The why
//! is the node's sentence, which may quote a session: said raw, a
//! line end in it would begin an entry of its own in words the
//! daemon never said. So each is said through `quoted`, on the one
//! line, as the let-go lines say theirs (`let_go.rs`).

use super::quoted;

/// The line of his answer kept for `address` that the node missed,
/// or refused where its session may be out of reach: it stays owed.
pub(super) fn answer(address: &str, why: &str) -> String {
    format!(
        "agents: couldn't hand the node the person's answer kept for {address}, so it is \
         handed again a minute on, or once its session reads in reach: {}",
        quoted(why)
    )
}

/// The line of his answer, handed as words, that the node missed or
/// didn't take: it stays owed.
pub(super) fn words(address: &str, why: &str) -> String {
    format!(
        "agents: couldn't hand the node his answer kept for {address} as words, so it is \
         handed again in a minute: {}",
        quoted(why)
    )
}

/// The line of his answer, handed as words, that the node refused
/// as no talk it takes: it is let go, and `bore` says what it was.
pub(super) fn words_let_go(address: &str, why: &str, bore: &str) -> String {
    format!(
        "agents: his answer kept for {address} wasn't given as words and is let go: \
         {}{bore}",
        quoted(why)
    )
}

#[cfg(test)]
mod tests {
    use super::super::tests::{AT, words};
    use super::super::tests::{NOON, answered_in_a_line, answered_unheard, asks, served};
    use super::super::{Gave, Heard, Kept};

    /// A why of the node's that carries a line end, the line after
    /// it shaped as one of the daemon's own, and a double quote.
    const WHY: &str =
        "no session goes by \"SKIFF\"\nagents: SKIFF's question at noon left: lost\r\n";

    /// That why as the journal says it.
    const SAID: &str = "no session goes by 'SKIFF' agents: SKIFF's question at noon left: lost";

    /// His answer kept for SKIFF, handed as words half a minute
    /// after its session stood quiet without the ask.
    fn worded() -> Kept {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert!(words(&kept, NOON + 31_000).is_some(), "nothing was handed");
        kept
    }

    /// The journal is read an entry a line, and an entry under the
    /// daemon's stamp is believed as the daemon's (V064CH,
    /// 2026-12-17). The node's why is another's text: with a line
    /// end in it, what follows would be an entry of its own, in
    /// words the daemon never said. Each line that ends on it says
    /// it on the one line.
    #[test]
    fn a_handing_the_node_did_not_take_is_said_on_one_line_whatever_its_why() {
        let mut kept = answered_unheard("aa");
        let _ = served(
            &mut kept,
            &[asks("SKIFF", AT, "aa")],
            Heard::Unheard,
            NOON + 5,
        );
        assert_eq!(kept.to_give(NOON + 5).len(), 1, "nothing was handed");
        let missed = kept.given("SKIFF", &Gave::Missed(WHY.to_owned()));
        let unhanded = worded().given("SKIFF", &Gave::Unhanded(WHY.to_owned()));
        let refused = worded().given("SKIFF", &Gave::Refused(WHY.to_owned()));
        let refused = refused.unwrap_or_default();
        let (refused, bore) = refused.split_at(refused.find(". It was asked").unwrap_or(0));
        assert_eq!(
            (missed, unhanded, refused, bore.lines().count()),
            (
                Some(format!(
                    "agents: couldn't hand the node the person's answer kept for SKIFF, so \
                     it is handed again a minute on, or once its session reads in reach: \
                     {SAID}"
                )),
                Some(format!(
                    "agents: couldn't hand the node his answer kept for SKIFF as words, so \
                     it is handed again in a minute: {SAID}"
                )),
                &*format!(
                    "agents: his answer kept for SKIFF wasn't given as words and is let go: \
                     {SAID}"
                ),
                1
            ),
            "a why of the node's with a line end in it, as the journal says a handing \
             missed, one as words missed, one as words refused, and how many lines what \
             that one bore is on"
        );
    }
}
