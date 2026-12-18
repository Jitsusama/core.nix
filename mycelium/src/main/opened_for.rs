//! A session on another machine, opened through this one for a
//! machine that didn't make it: one whose link key a hand pinned
//! here, of a session this machine's node joins by a provider's
//! program.
//!
//! A machine opens a session on the machine beside it for the one
//! that made it ([`super::opened_through`]). A machine that lends
//! others was made by none, so a window on a machine of the
//! person's own that dials it, and is told of the sessions on the
//! machines it lends only as stubs, had nothing to be opened
//! through. A key a hand pinned is the person's word of which
//! machine holds it, where a way's key is the word of whichever
//! machine passed the way on, and one that keeps copies is a
//! machine lent to keep them. And a provider's program reaches
//! only what this machine's own provider lends it, where SSH
//! reaches whatever a way named. So such a key is opened the
//! sessions this machine's node joins by that program, and no
//! other, and only where it keeps no machine as its maker: one
//! another made is lent, and opens for that one alone.
//!
//! What isn't opened is told in one sentence, whether its node
//! reads no such hold, says no words for it now, or joins it over
//! SSH: so the ask is no way to learn what is held where. The last
//! is a key asking what it may not, and is kept among the keys
//! refused, for this machine's person.

use std::ffi::OsStr;
use std::io;
use std::path::Path;

use super::{Stands, Unopened, cause_of, said_to_join, stands_of};

/// What this machine opens for a key a hand pinned, of a machine
/// that didn't make it.
const OPENS_FOR_A_HAND: &str = "this machine opens a session on another for a key a hand \
                                pinned only where a provider's program reaches that machine";

/// Whether a key's line was written by a hand, of a machine that
/// keeps no copies: it says no `way` its key came from, in any
/// word, and not that its machine keeps `copies`.
const fn by_a_hand(way: Option<&OsStr>, copies: bool) -> bool {
    way.is_none() && !copies
}

/// That the node at this machine's socket didn't say `what` of
/// itself, for `why`, so no session on `machine` is opened: told
/// as one missed, and kept too where what answered runs as another
/// account ([`cause_of`]).
pub(super) fn unsaid(machine: &str, what: &str, why: &io::Error) -> Unopened {
    let said = format!(
        "this machine's node didn't say {what} ({why}), so no session on {machine} is \
         opened through it now"
    );
    match cause_of(why) {
        Some(cause) => Unopened::Anothers {
            said,
            cause: cause.to_owned(),
        },
        None => Unopened::Missed(said),
    }
}

/// Why no machine is read as the one that made this one where its
/// node keeps no record of any: a machine nothing made, as one that
/// lends others is.
pub(super) const MADE_BY_NONE: &str = "no machine is kept as the one that made this one";

/// Whether `kept`, why a key was read as no maker's, says this
/// machine was made by none ([`MADE_BY_NONE`]), and not by another
/// machine or by one whose word of it no hand has checked.
fn made_by_none(kept: &str) -> bool {
    kept.ends_with(MADE_BY_NONE)
}

/// Whether this machine opens a session on another for a key not
/// read as its maker's, by what its line says and by `kept`, why it
/// was read so: a hand's key ([`by_a_hand`]), on a machine none
/// made ([`made_by_none`]). A machine another made is lent, and
/// opens for that one alone.
pub(super) fn opens_for_a_hand(way: Option<&OsStr>, copies: bool, kept: &str) -> bool {
    by_a_hand(way, copies) && made_by_none(kept)
}

/// The words that join, from this machine, the session held by the
/// id on the machine `asked` names in its realm, as the node at
/// `socket` says them, for `from`, a machine that didn't make this
/// one and whose key a hand pinned here ([`by_a_hand`]); or that
/// none is opened, told in one sentence whatever kept them back
/// ([`by_its_program`]), what is kept of it handed to `keep`. The
/// node is asked only where it runs as `account`, as for a maker's
/// key ([`super::through_here`]).
pub(super) fn for_a_hands_key(
    (socket, account): (&Path, u32),
    from: &str,
    asked: (&str, &str, &str),
    keep: impl FnOnce(&str),
) -> Result<Vec<String>, Unopened> {
    let stands = stands_of(socket, account).map_err(|(what, why)| unsaid(asked.1, what, &why))?;
    by_its_program(&stands, from, asked).map_err(|(told, kept)| {
        if let Some(kept) = kept {
            keep(&kept);
        }
        Unopened::Missed(told)
    })
}

/// The words this machine's node says join, in the realm, the
/// session held by the id on the machine `asked` names, among what
/// it `stands` as, where they run a provider's program: the node's
/// own words, of which `asked` only picks. Or what the key is told,
/// the same whether its node reads no such hold, says no words for
/// it now or joins it over SSH, and after it, of the last alone,
/// what is kept among the keys refused, naming `from`: SSH reaches
/// whatever machine a way named, and a session there is opened for
/// this machine's maker alone.
fn by_its_program(
    stands: &Stands,
    from: &str,
    asked: (&str, &str, &str),
) -> Result<Vec<String>, (String, Option<String>)> {
    let (_, machine, id) = asked;
    let told = format!(
        "{OPENS_FOR_A_HAND}, and none joins {id} on {machine}: look with `mycelium sessions`"
    );
    let Ok(words) = said_to_join(stands, asked) else {
        return Err((told, None));
    };
    let program = words.first().map(Path::new).and_then(Path::file_name);
    if program.is_some_and(|program| program != "ssh") {
        return Ok(words);
    }
    let kept =
        format!("{OPENS_FOR_A_HAND}; {from} asked for one on {machine}, which is joined over SSH");
    Err((told, Some(kept)))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use mycelium::record::Session;

    use super::super::OPENS_ONLY_FOR;
    use super::{MADE_BY_NONE, OPENS_FOR_A_HAND, Stands, by_a_hand, by_its_program, made_by_none};

    fn words(said: &str) -> Vec<String> {
        said.split(' ').map(str::to_owned).collect()
    }

    /// What skiff's node stands as: itself, and a session held on
    /// heron that it says `joins`.
    fn skiff_stands(joins: Option<&str>) -> Stands {
        let mut session: Session = serde_json::from_value(serde_json::json!({
            "id": "h-1",
            "address": "HERON1",
            "machine": "heron",
            "groups": [],
            "state": "idle",
            "at": "2026-12-06T21:00:00Z",
            "held": "7bf12940",
        }))
        .expect("a session");
        session.attach = joins.map(words);
        Stands {
            sessions: vec![session],
            here: "skiff".to_owned(),
        }
    }

    /// What heron's hold is asked as on skiff.
    const HERONS: (&str, &str, &str) = ("work", "heron", "7bf12940");

    /// What skiff's node says joins heron's hold by the program that
    /// lends heron, wrapped to join again.
    const LENT: &str = "mycelium --realm work attach --on heron 7bf12940 -- lends run heron -- \
                        mycelium --realm work attach 7bf12940";

    /// What skiff's node says joins heron's hold over SSH.
    const OVER_SSH: &str = "mycelium --realm work attach --on heron 7bf12940 -- ssh -t -- \
                            worker@192.0.2.9 mycelium --realm work attach 7bf12940";

    // A Mac that dials home was told of the sessions on the machines
    // home lends, and its window on one was refused at home as asked
    // by no maker: nothing opened a session home's own node joins.
    #[test]
    fn a_hands_key_is_opened_a_session_a_provider_s_program_reaches() {
        let stood = skiff_stands(Some(LENT));
        assert_eq!(
            by_its_program(&stood, "kestrel", HERONS),
            Ok(words(
                "lends run heron -- mycelium --realm work attach 7bf12940"
            )),
            "the node's own words, their wrap left off for the end that asked"
        );
    }

    // SSH reaches whatever machine a way named, so a session there
    // stays its maker's to open, and the key that asked is kept.
    #[test]
    fn a_hands_key_is_opened_no_session_its_node_joins_over_ssh() {
        for said in [OVER_SSH, "ssh -t -- worker@192.0.2.9 true"] {
            let stood = skiff_stands(Some(said));
            let refused = by_its_program(&stood, "kestrel", HERONS);
            let Err((_, Some(kept))) = refused else {
                panic!("a session joined over SSH is refused a hand's key and kept: {refused:?}");
            };
            assert_eq!(
                kept,
                format!(
                    "{OPENS_FOR_A_HAND}; kestrel asked for one on heron, which is joined over SSH"
                ),
                "kept with who asked, for this machine's person"
            );
        }
    }

    // The ask is no way to learn what is held where: a hold that
    // isn't there, one no link reaches and one joined over SSH are
    // told alike.
    #[test]
    fn a_hands_key_is_told_one_sentence_whatever_keeps_a_session_back() {
        let told = |stood: &Stands, asked| {
            let (told, kept) = by_its_program(stood, "kestrel", asked).expect_err("none is opened");
            (told, kept.is_some())
        };
        let none = |machine: &str, id: &str| {
            format!(
                "{OPENS_FOR_A_HAND}, and none joins {id} on {machine}: look with `mycelium \
                 sessions`"
            )
        };
        let lent = skiff_stands(Some(LENT));
        assert_eq!(
            told(&lent, ("work", "heron", "00000000")),
            (none("heron", "00000000"), false),
            "a hold its node reads none of"
        );
        assert_eq!(
            told(&lent, ("work", "tern", "7bf12940")),
            (none("tern", "7bf12940"), false),
            "a machine its node reads none of"
        );
        assert_eq!(
            told(&skiff_stands(None), HERONS),
            (none("heron", "7bf12940"), false),
            "a hold on a machine no link reaches now"
        );
        assert_eq!(
            told(&skiff_stands(Some(OVER_SSH)), HERONS),
            (none("heron", "7bf12940"), true),
            "a hold joined over SSH, told as the others and kept"
        );
        let longest = none(&"h".repeat(63), "7bf12940");
        assert!(longest.len() < 240, "under 240 characters: {longest}");
        assert!(
            longest.starts_with("this machine opens a session on another "),
            "it opens as what a maker's key alone is given does: {longest}"
        );
    }

    // A machine another made opens a session for that one alone,
    // and one whose maker no hand has checked, or whose node shares
    // nothing, for none: a hand's key is opened one only by a
    // machine none made.
    #[test]
    fn a_hands_key_is_opened_a_session_only_by_a_machine_none_made() {
        assert!(
            made_by_none(&format!("{OPENS_ONLY_FOR}, and {MADE_BY_NONE}")),
            "a machine that keeps no maker"
        );
        for why in [
            "which osprey isn't: kestrel is kept as that one",
            "and kestrel is kept as the one that did on its own first word",
            "and this machine's node shares nothing",
        ] {
            assert!(
                !made_by_none(&format!("{OPENS_ONLY_FOR}, {why}")),
                "a machine refusing since {why}"
            );
        }
    }

    // A way's key is the word of whichever machine passed the way
    // on, and a machine that keeps copies is lent to keep them:
    // neither is a hand's word of a machine of the person's own.
    #[test]
    fn a_ways_key_and_a_copy_keepers_are_no_hands() {
        let way = Some(OsStr::new("osprey"));
        assert!(by_a_hand(None, false), "a line that says neither");
        for (way, copies) in [(way, false), (Some(OsStr::new("")), false), (None, true)] {
            assert!(
                !by_a_hand(way, copies),
                "a line that says a way ({way:?}) or copies ({copies})"
            );
        }
    }
}
