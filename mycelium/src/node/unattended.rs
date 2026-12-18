//! Which starts nobody attends, as the node itself says it of them.
//!
//! A start may say nobody attends its session
//! ([`crate::wire::Start::unattended`]), and the node keeps that on
//! its book's line whoever said it. An asker's word is only half of
//! it: a session nobody attends starts others, by a sprout, a fork
//! or a start of its own, and each of those would put to the person
//! what its starter may not, unless the word went with it. So the
//! node says it itself of every start asked from a hold its book
//! keeps so ([`Shared::says_unattended`]), of a fork of a session
//! in such a hold ([`Shared::runs_unattended`]), and of a session it
//! moves or brings back. A carry's line keeps the word as its session
//! leaves ([`Shared::left_kept`]); the arrival that carry asks
//! says it off that line, and so does the start that brings the
//! session back where the carry failed
//! ([`Shared::back_saying`]). A session a boot ended is begun
//! again by the word the line kept of its hold says
//! ([`super::comes_back::Line::unattended`]).
//!
//! Nothing here takes the word off a start: it only ever makes one
//! stricter, so no proof of who said it is asked.
//!
//! The word that a session is a rehearsal goes each of these roads
//! beside it, said of the same holds and off the same lines
//! ([`rehearsal`]), and neither word stands for the other. That
//! word hides what its session asks, so it is kept of fewer starts
//! than this one, and a start that bears it and is none of them
//! is refused.
//!
//! The node says nothing of a gate's start or a lend's
//! ([`crate::gate::asked`]) that its asker left the word out of: one
//! begins no session and asks nobody, and it is relayed to the
//! machine that made an agents' machine, whose node may be from before the
//! word and would be asked no start that says it.

use std::time::Duration;

use serde_json::Value;

use super::{Owned, Shared, asker, hold_run_in, own_hold, worker};
use crate::carry::{easing, kept};
use crate::hold;
use crate::record::Session;
use crate::store::Store;
use crate::wire::{By, Rehearsal, Start, Unattended};

#[path = "rehearsal.rs"]
mod rehearsal;
pub(super) use rehearsal::REHEARSAL;

/// The longest the person's carry waits for the look at the
/// process of the session it carries ([`Shared::owned_at_hand`]).
/// The look stands on the road of the person's own hand, where the
/// carry went at once before it, and one that never answers, as of
/// an open file under a mount that stopped answering, since the
/// proof makes each such path whole, would hold a carry the person
/// asked for good. The look reads the files of that one session's
/// process and of no other's ([`asker::one::owned_alone`]), which
/// took a fifth of a millisecond where it was timed, so this is
/// some twenty-five thousand times a look. Nothing is tried again
/// past it, and the look keeps its thread, and its place among the
/// node's looks ([`super::looks::Looks`]), until it answers.
const OWNED_WITHIN: Duration = Duration::from_secs(5);

/// The word a carry's line keeps where nobody attends its session,
/// one of this node's own ([`super::OWN_WORDS`]).
pub(super) const UNATTENDED: &str = "unattended";

/// The words of a carry's kept line that are this node's own and
/// there only where it has one to say: its hold, who started it,
/// that nobody attends it and that it is a rehearsal, written as
/// the carry is judged, and how the carry settled, laid on the line
/// as it is read. No caller's word stands for one
/// ([`Shared::carry_judged_from_here`]).
pub(super) const OWN_WORDS: [&str; 5] = ["held", "starter", UNATTENDED, REHEARSAL, "settle"];

/// Whether the carry's line `kept` says nobody attends its session.
fn left_unattended(kept: &kept::Kept) -> bool {
    kept.line.get(UNATTENDED) == Some(&Value::Bool(true))
}

impl<S: Store> Shared<S> {
    /// Whether this node's book keeps the start of the hold `held`
    /// here as one nobody attends, or, of a hold it keeps no line of
    /// yet, the hold's id was minted under that word
    /// ([`crate::node::starts::Starts::says`]).
    pub(super) fn kept_unattended(&self, held: &str) -> bool {
        self.starts.says(held, &self.machine).unattended
    }

    /// The hold here that the asker of a start runs in, where it
    /// runs in one: the hold whose session sprouted it through the
    /// worker socket, as this node vouches, or the one hold the
    /// kernel shows the process at the other end of the connection
    /// below, while it is still that process
    /// ([`worker::asker_record`]). None for an ask of the node's
    /// own, and for a client that runs in no hold, as the person's
    /// terminal does.
    async fn asker_held(&self) -> Option<String> {
        if let Some(sprouted_from) = self.vouched_sprouted_from() {
            return Some(sprouted_from);
        }
        let client = (self.client?, self.client_started);
        let (held, processes) = (self.held.clone(), self.processes.clone());
        // Read off the node's serving thread, as a sprout's asker is.
        let read = move || worker::asker_record(&held, client, &processes);
        let record = tokio::task::spawn_blocking(read).await.ok()?.ok()?;
        Some(record.id)
    }

    /// Has `asked`, a start asked of this node by one judged `by`
    /// and relayed by no other, say nobody attends its session
    /// wherever this node knows so, whatever the ask said or left
    /// out: where its asker runs in a hold this node's book keeps so
    /// ([`Self::asker_held`]), as a sprout, a fork and a start that
    /// such a session asks each do; and where it is the arrival of a
    /// carry this node kept whose line says so
    /// ([`Self::words_left`]). The log says each start the node
    /// so marked, and by which. One that says the word already is
    /// left as it is, and one relayed here keeps what its relay
    /// said, which the node that counted it judged. A start whose
    /// command is exactly a gate's or a lend's is left as it is too:
    /// it begins no session, so there is nobody for the word to
    /// keep from the person, and an end from before the word would
    /// be asked no start that says it. It has `asked` say its
    /// session is a rehearsal by the same hold and the same line
    /// ([`Self::says_a_rehearsal`]), read once for both words.
    pub(super) async fn says_unattended(&self, by: By, asked: &mut Start) {
        let both = asked.unattended.said() && asked.rehearsal.said();
        if both || crate::gate::asked(&asked.command).is_ok() {
            return;
        }
        let from = self.asker_held().await;
        let left = self.arrival_left(by, asked);
        self.says_a_rehearsal(asked, from.as_deref(), left.as_ref());
        if asked.unattended.said() {
            return;
        }
        if let Some(held) = from.filter(|held| self.kept_unattended(held)) {
            said!(
                "a start asked from the hold {} is kept as one nobody attends, as that hold is",
                held.escape_debug()
            );
            asked.unattended = Unattended::Said;
        } else if let Some((session, _)) = left.filter(|(_, kept)| left_unattended(kept)) {
            said!(
                "the arrival of {} is kept as one nobody attends, as its carry's line says",
                session.escape_debug()
            );
            asked.unattended = Unattended::Said;
        }
    }

    /// The session `asked` carries away from here and the line this
    /// node kept of that carry, where it is the arrival of a carry
    /// this node kept, as a start's starter is read off one
    /// ([`Self::arrival_kept`]).
    pub(super) fn arrival_left(&self, by: By, asked: &Start) -> Option<(String, kept::Kept)> {
        let arrives = crate::carry::arrives(&asked.command)?;
        let kept = self.arrival_kept(by, asked)?;
        Some((arrives.session.to_owned(), kept))
    }

    /// What a carry's line keeps of whether nobody attends `leaving`,
    /// a session carried from here, and of whether it is a
    /// rehearsal: each word, where this node's book
    /// keeps the start of its hold so: the hold the process `owned`
    /// proved its own runs in, as a carry's line reads its starter
    /// ([`Self::starter_kept`]), or, with nothing proved or that
    /// proof failed, the one it is seen in ([`Self::held_in`]).
    /// Nothing where it is not kept so. A failed proof keeps no
    /// starter, which the log says, and by this it keeps each word
    /// all the same: a session can hold its own look, and one nobody
    /// attends would leave as one somebody attends by doing so. The
    /// first word only ever makes a start stricter, so reading it of
    /// the hold a session names hands nobody anything. The second
    /// hides what its session asks: a session whose presence names
    /// a rehearsal's hold that is not its own leaves as a rehearsal
    /// wherever no look proved its hold, which nothing here closes.
    fn words_left(
        &self,
        leaving: &Session,
        owned: Option<&Owned>,
    ) -> impl Iterator<Item = (String, Value)> {
        let held = match owned {
            Some(Ok(held)) => Some(held.as_str()),
            Some(Err(_)) | None => self.held_in(leaving),
        };
        let words = [
            (
                UNATTENDED,
                held.is_some_and(|held| self.kept_unattended(held)),
            ),
            (
                REHEARSAL,
                held.is_some_and(|held| self.kept_a_rehearsal(held)),
            ),
        ];
        let kept = words.into_iter().filter(|(_, kept)| *kept);
        kept.map(|(word, _)| (word.to_owned(), true.into()))
    }

    /// What a look at the process of `leaving`, a session here the
    /// person carries, proves of the hold it runs in ([`Owned`]): a
    /// session writes its presence, and by naming no hold in it, or
    /// another hold's wake file, one nobody attends would leave as
    /// one somebody attends, or with another hold's starter. None
    /// where that look proves no hold its own: who owns it can't be
    /// proved here, as of a session on a machine where no person
    /// works, whose presence names its node as its owner, or its
    /// process runs in no one hold of one session's, as a pi below
    /// another session's does. The person's carry is not refused
    /// for it, and its line's words are then read as with nothing
    /// proved ([`Self::left_kept`]), where a judged carry's line
    /// keeps none: by this look the person's carry loses no word it
    /// kept before but one a presence said against what its process
    /// proves.
    ///
    /// Where the look gives no answer within [`OWNED_WITHIN`] it is
    /// waited for no longer and the carry goes on, its proof failed:
    /// its line keeps no starter, and the log says why where it
    /// says the starter is not kept ([`Self::starter_kept`]); the
    /// word that nobody attends it is then read of the hold its
    /// presence names ([`Self::words_left`]). The look reads
    /// the files of the carried session's own process alone
    /// ([`Self::owned_alone`]), so only that process can hold it,
    /// and a session that holds its own look loses the starter its
    /// presence alone would have kept for it, and takes nothing from
    /// a session beside.
    ///
    /// The look is one of the node's own and goes by their bounds
    /// ([`Self::owned_alone`]): where none is begun, or the one
    /// begun ends with no answer, the carry goes on as it does past
    /// a look that never answers, its proof failed for that reason.
    pub(super) async fn owned_at_hand(&self, leaving: &Session) -> Option<Owned> {
        let session = easing::id(leaving);
        let looked = tokio::time::timeout(OWNED_WITHIN, self.owned_alone(session));
        let Ok(looked) = looked.await else {
            return Some(Err(format!(
                "the look at its process gave no answer within {} s",
                OWNED_WITHIN.as_secs()
            )));
        };
        match looked {
            Ok(proved) => proved.ok()?.ok().map(Ok),
            Err(unlooked) => Some(Err(unlooked)),
        }
    }

    /// The hold the process proved to own `session` runs in
    /// ([`Owned`]), by a look that proves that one session's claim
    /// and counts the others beside it, reading no file of their
    /// processes ([`asker::one::owned_alone`]), and no fence; or
    /// that who owns `session` can't be proved.
    ///
    /// The look goes by the bounds of every look this node takes at
    /// its sessions' processes
    /// ([`super::looks::Looks::answered_or_why`]), asked for that
    /// one session, so one given up on keeps a place
    /// among them until it answers, and while one asked for
    /// `session` is so kept no second is begun for it
    /// ([`super::looks::Looks::still_out`]): a session that holds
    /// its own look keeps one place and one thread however often it
    /// is carried, and the sessions of a node keep no more among
    /// them than the node's looks may.
    ///
    /// # Errors
    ///
    /// Why no look answered: one asked for `session` before was
    /// given up on and is still out, none could be begun, or the
    /// one begun ended before it answered.
    async fn owned_alone(&self, session: &str) -> Result<Result<Owned, String>, String> {
        let what = format!("the hold {} runs in", session.escape_debug());
        if self.looks.still_out(&what) {
            return Err(
                "a look at its process that was given up on has not answered, so no second \
                 is begun"
                    .to_owned(),
            );
        }
        let claims = self.claims();
        let (processes, hosts, logs, session) = (
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            session.to_owned(),
        );
        let folder = self.held.clone();
        // What the look itself refuses is its answer, told apart
        // from a look that gave none.
        let look = move || {
            let own = asker::one::owned_alone(&claims, &processes, &hosts, &logs, &session);
            Ok(own
                .map(|(pid, beside)| hold_run_in(&hold::held(&folder), (pid, &beside), &processes)))
        };
        self.looks.answered_or_why(&what, look).await
    }

    /// This node's own words of `leaving` that a carry's line keeps,
    /// a judged carry's as it is judged and the person's as it is
    /// kept, read of the same hold: who started it
    /// ([`Self::starter_kept`]), and that nobody attends it or that
    /// it is a rehearsal ([`Self::words_left`]). A move changes the
    /// machine a session runs on and nothing of who answers it, so
    /// the line keeps each word whoever asked the carry. Each reads
    /// that hold
    /// of the process `owned` proved the session's own, where its
    /// look proved one ([`Self::owned_at_hand`] for the person's).
    pub(super) fn left_kept(
        &self,
        leaving: &Session,
        owned: Option<&Owned>,
    ) -> impl Iterator<Item = (String, Value)> {
        let starter = self.starter_kept(leaving, owned);
        (starter.into_iter()).chain(self.words_left(leaving, owned))
    }

    /// The hold `session`, one here, runs in: the hold its presence
    /// names of itself ([`own_hold`]), or, where that names none
    /// and this node launches its machine's sessions, the hold this
    /// node's own word sees that presence in ([`Self::hold_by_wake`]),
    /// if its record places the session there. Another session's place of
    /// the same hold moves nothing, unlike a starter's reading
    /// ([`Self::hold_left`]): a hold nobody attends is so for each session
    /// in it.
    fn held_in<'a>(&self, session: &'a Session) -> Option<&'a str> {
        if let Some(held) = own_hold(session) {
            return Some(held);
        }
        let by_wake = Self::hold_by_wake(session).filter(|_| self.launches_as.is_some())?;
        self.in_holds.sits(&session.id, by_wake).then_some(by_wake)
    }

    /// Whether `session`, one here, runs in a hold this node's book
    /// keeps as one nobody attends ([`Self::held_in`]): what a fork
    /// of it says of the session it starts.
    pub(super) fn runs_unattended(&self, session: &Session) -> bool {
        (self.held_in(session)).is_some_and(|held| self.kept_unattended(held))
    }

    /// Whether `session`, one here, runs in a hold this node's book
    /// keeps as a rehearsal's, read as [`Self::runs_unattended`] is
    /// and said of a fork of it beside that.
    pub(super) fn runs_a_rehearsal(&self, session: &Session) -> bool {
        (self.held_in(session)).is_some_and(|held| self.kept_a_rehearsal(held))
    }

    /// Whether the newest carry this node kept of `session` from
    /// here says nobody attends it, and whether it says the session
    /// is a rehearsal: what the start that brings it back says,
    /// where that carry failed with nothing started
    /// ([`Self::back_start`]).
    pub(super) fn back_saying(&self, session: &str) -> (Unattended, Rehearsal) {
        let carries = self.carries_looked_at();
        let newest = (carries.iter())
            .find(|kept| kept.said("session") == session && kept.said("from") == self.machine);
        let rehearsal = newest.is_some_and(rehearsal::left_a_rehearsal);
        (newest.is_some_and(left_unattended).into(), rehearsal.into())
    }
}
