//! Which starts are rehearsals, as the node itself says it of them.
//!
//! A start may say its session is a rehearsal
//! ([`crate::wire::Start::rehearsal`]): a run of the true road by
//! which a session asks the person, whose asks must never show to
//! them. The word rides the carriage the word that nobody attends a
//! session rides ([`super`]), by every road that one goes and for
//! the same cause: a rehearsal starts others, and each would put to
//! the person what its starter may not. So the roads it goes are
//! that word's; this says what the book and a carry's line keep of
//! it, for each road in [`super`] to read beside its own word, and
//! which starts are kept as one.
//!
//! The book's line is the one place that says which session is a
//! rehearsal. A session says it of itself nowhere: one that could
//! would hide its own asks, and one that could unsay it would put a
//! rehearsal's asks to the person.
//!
//! Nor is it an asker's to say of work that stands: that would hide
//! what real work asks of the person. So a start that bears the
//! word, by its asker's saying or by this node's of a start asked
//! from a rehearsal's hold, is kept only where it makes its own
//! hypha ([`makes_none`]), and every other is refused and begins
//! nothing, never begun without the word
//! ([`Shared::keeps_no_rehearsal`]). Two starts bear it that are no
//! new session's: the arrival of a carry and this node's own
//! bringing back of a session, each of a session the book keeps so.
//!
//! What this can't hold: a session started so that then takes up a
//! hypha that stands by its own tool, which its harness refuses.

use serde_json::Value;

use super::Shared;
use crate::carry::kept;
use crate::store::Store;
use crate::wire::{By, Rehearsal, Start};

/// The word a carry's line, a hold's line and a session's row keep
/// where the session is a rehearsal, one of this node's own on a
/// carry's line ([`super::OWN_WORDS`]).
pub(in crate::node) const REHEARSAL: &str = "rehearsal";

/// What a start that bears the word is told where it `is` none
/// that makes its own hypha: what it is, that nothing was started
/// and why, how it came to bear the word, and what starts as one.
fn refused_as(is: &str) -> String {
    format!(
        "a start is kept as a rehearsal only where it makes its own hypha, and this one {is}, \
         so nothing was started: a rehearsal's asks are kept from the person, so none is \
         started onto work that stands. It says it is a rehearsal, or was asked from a \
         rehearsal's hold, whose node says so of every start asked from it. What starts as \
         one is a sprout that names no hypha to work and no id for one"
    )
}

/// What a start is that names the hypha its session works.
const WORKS_ONE: &str = "names the hypha its session works";

/// What a start is that names the id its hypha is made under: no
/// node can tell an id nobody made from one that stands.
const NAMES_AN_ID: &str = "names an id for its hypha";

/// What the start `command` runs is, where it makes no hypha of its
/// own, and none where it does: a sprout's own command
/// ([`crate::sprout::is_a_sprouts`]) whose seed names no hypha to
/// work, no id for one to be made under and no link, since a
/// session seeded with a link may take up the hypha that holds
/// that link's work, which no node knows of. A sprout's command
/// that hands over no seed that reads says its hypha only in the
/// words its session is told first, which no node reads.
fn makes_none(command: &[String]) -> Option<&'static str> {
    if !crate::sprout::is_a_sprouts(command) {
        return Some("is no sprout's own command");
    }
    let mut seeds = command.iter().filter_map(|word| {
        let seed = word.strip_prefix(crate::sprout::SEED_VARIABLE)?;
        serde_json::from_str::<serde_json::Map<String, Value>>(seed.strip_prefix('=')?).ok()
    });
    let Some(seed) = seeds.next_back() else {
        return Some("hands its session no seed, so nothing says which hypha it makes");
    };
    if seed.contains_key("quest") {
        Some(WORKS_ONE)
    } else if seed.contains_key("quest_as") {
        Some(NAMES_AN_ID)
    } else if seed.contains_key("link") {
        Some("is seeded with a link, which a hypha that stands may hold")
    } else {
        None
    }
}

/// Whether the carry's line `kept` says its session is a rehearsal.
pub(super) fn left_a_rehearsal(kept: &kept::Kept) -> bool {
    kept.line.get(REHEARSAL) == Some(&Value::Bool(true))
}

impl<S: Store> Shared<S> {
    /// Whether this node's book keeps the start of the hold `held`
    /// here as a rehearsal's, or, of a hold it keeps no line of yet,
    /// the hold's id was minted under that word
    /// ([`crate::node::starts::Starts::says`]).
    pub(in crate::node) fn kept_a_rehearsal(&self, held: &str) -> bool {
        self.starts.says(held, &self.machine).rehearsal
    }

    /// Why `asked`, a start as this node counts it, asked by one
    /// judged `by` and relayed by the machine `relayed` names, with
    /// whether a link's key proved that relay, is refused for the
    /// word it bears; nothing of one that bears none, or that makes
    /// its own hypha ([`makes_none`]). The arrival of a carry is kept
    /// where the line this node kept of that carry says so, or a
    /// proved relay passes it on, which read its own; and this
    /// node's own bringing back of a session, after a boot or a
    /// carry that failed, is kept as the line it was read off says.
    /// Any other start is told what it is ([`refused_as`]).
    fn keeps_no_rehearsal(
        &self,
        asked: &Start,
        by: By,
        relayed: Option<(&str, bool)>,
    ) -> Option<String> {
        if !asked.rehearsal.said() {
            return None;
        }
        let is = if crate::carry::arrives(&asked.command).is_some() {
            let left = self.arrival_left(by, asked);
            match relayed {
                Some((_, true)) => return None,
                Some((_, false)) => "is the arrival of a carry relayed by an end no key proved",
                None if left.is_some_and(|(_, kept)| left_a_rehearsal(&kept)) => return None,
                None => "is the arrival of a carry whose line here says no such thing",
            }
        } else if self.brought_back(asked).is_some() {
            return None;
        } else {
            makes_none(&asked.command)?
        };
        Some(refused_as(is))
    }

    /// Why the start `asked` is refused before the book admits it,
    /// where anything refuses it: the session it brings back is one
    /// its holder brings back itself, `parked` or `turning`
    /// ([`crate::node::left_to_its_holder`]); what it names is unfit
    /// ([`crate::node::start_unfit`]); or it bears the word that its session
    /// is a rehearsal and is no start kept as one
    /// ([`Self::keeps_no_rehearsal`]), asked by one judged `by` and
    /// relayed as `relayed` says.
    pub(in crate::node) fn unfit(
        &self,
        (parked, turning): (Option<String>, Option<String>),
        asked: &Start,
        (by, relayed): (By, Option<(&str, bool)>),
    ) -> Option<String> {
        crate::node::left_to_its_holder(parked, turning)
            .or_else(|| crate::node::start_unfit(asked))
            .or_else(|| self.keeps_no_rehearsal(asked, by, relayed))
    }

    /// Holds `asked`, a start relayed by the machine `relay` names, with
    /// whether a link's key proved it, that this node takes as the
    /// person's, to the same rule ([`Self::keeps_no_rehearsal`]): such
    /// a start is booked by no road that counts it, so it is judged
    /// here, before anything of it is booked or begun.
    ///
    /// # Errors
    ///
    /// In the words its asker hears ([`refused_as`]), which the log
    /// says with the machine that relayed it.
    pub(in crate::node) fn relay_keeps_its_rehearsal(
        &self,
        asked: &Start,
        by: By,
        relay: (&str, bool),
    ) -> Result<(), String> {
        let Some(why) = self.keeps_no_rehearsal(asked, by, Some(relay)) else {
            return Ok(());
        };
        said!("a start relayed from {:?}: {why}", relay.0);
        Err(why)
    }

    /// Holds a sprout asked at a worker socket from the hold `from`
    /// to making its own hypha, where its lane would be a rehearsal:
    /// it `said` so, or the book keeps its asker's hold so. One that
    /// names the hypha its lane works (`quest`), or an id for one
    /// (`under`), is refused here, before anything is given or cut
    /// for it.
    ///
    /// # Errors
    ///
    /// In the words its asker hears ([`refused_as`]), which the log
    /// says with the hold it was asked from.
    pub(in crate::node) fn lane_makes_its_hypha(
        &self,
        from: &str,
        said: bool,
        (quest, under): (Option<&str>, Option<&str>),
    ) -> Result<(), String> {
        let is = match (quest, under) {
            (Some(_), _) => WORKS_ONE,
            (None, Some(_)) => NAMES_AN_ID,
            (None, None) => return Ok(()),
        };
        if !(said || self.kept_a_rehearsal(from)) {
            return Ok(());
        }
        let why = refused_as(is);
        said!(
            "a sprout asked from the hold {}: {why}",
            from.escape_debug()
        );
        Err(why)
    }

    /// Has `asked` say its session is a rehearsal where this node
    /// knows so, as it has it say nobody attends its session
    /// ([`Self::says_unattended`]): where its asker runs in `from`,
    /// a hold this node's book keeps so, and where it is the arrival
    /// of a carry this node kept whose line, `left`, says so. The
    /// log says each start the node so marked, and by which. One
    /// that says the word already is left as it is.
    pub(super) fn says_a_rehearsal(
        &self,
        asked: &mut Start,
        from: Option<&str>,
        left: Option<&(String, kept::Kept)>,
    ) {
        if asked.rehearsal.said() {
            return;
        }
        if let Some(held) = from.filter(|held| self.kept_a_rehearsal(held)) {
            said!(
                "a start asked from the hold {} is kept as a rehearsal, as that hold is",
                held.escape_debug()
            );
            asked.rehearsal = Rehearsal::Said;
        } else if let Some((session, _)) = left.filter(|(_, kept)| left_a_rehearsal(kept)) {
            said!(
                "the arrival of {} is kept as a rehearsal, as its carry's line says",
                session.escape_debug()
            );
            asked.rehearsal = Rehearsal::Said;
        }
    }
}
