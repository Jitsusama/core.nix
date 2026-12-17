//! What the sayer of a worker's line is told once the line waited
//! here for its sender's presence and was let go.
//!
//! A line let go was said in this machine's log alone, so the
//! session that said it read it as sent: its own node answers a
//! line it can place nowhere, and judges nothing of one whose
//! sender it reads as standing, or as gone for a moment. So the
//! end that lets one go writes a finding under its node's name to
//! the name the line was signed with, saying which line, on which
//! machine it waited, why it went and a way that works. A link
//! sends a worker a line for an address only once a session of the
//! worker's says it is reached by it ([`crate::link::usable`]), so
//! the finding crosses as that session's presence does, which is
//! when a line said again is taken.
//!
//! A worker says what it likes and each telling is a finding
//! written here, so they are bounded as the tellings of a name
//! taken elsewhere are ([`End::tell_refused`]), and count with
//! them: a line is told by its id once a minute, only where its id
//! is one the mesh writes, and a link writes no more than
//! [`TOLD_A_MINUTE`] a minute. None is written where a session
//! that doesn't live through the worker answers to the name, which
//! would be told of words it never said, nor under a name that is
//! no one peer's address.

use serde_json::Value;

use super::{MOST, WAITS_FOR, Waits};
use crate::group::Group;
use crate::link::{
    End, Named, TOLD_A_MINUTE, answers_to, cut, id_said, now, quoted, refusal_said, stub_naming,
};
use crate::mesh;
use crate::record::Intent;
use crate::store::{self, Store};
use crate::wire::Draft;

/// The longest name a telling is said to, in bytes: no address a
/// session lists is longer.
const NAME_MOST: usize = 64;

/// Why a line that waited was let go.
#[derive(Clone, Copy)]
enum LetGo {
    /// Its time ran out with no presence of its sender's.
    AtItsTime,
    /// It was the oldest, and one more came than may wait.
    ForOneMore,
    /// Its link ended, and none stood as its time came.
    Unlinked,
}

/// The group a telling for whoever answers to `from` is said to;
/// none where `from` is no one peer's address. The name is the
/// worker's own word, so it is said only where a group may be
/// spelled with it, and no longer than [`NAME_MOST`].
fn peers_own(from: &str) -> Option<Group> {
    if from.len() > NAME_MOST || from.contains('.') {
        return None;
    }
    Group::new(format!("peer.{}", from.to_ascii_lowercase())).ok()
}

/// The finding `here`'s node tells whoever answers to `from` of the
/// line `id`, which the worker `other` said signed so and `here` let
/// go for `why`; none where `from` is no one peer's address
/// ([`peers_own`]).
fn let_go_told(here: &str, other: &str, id: &str, from: &str, why: LetGo) -> Option<Draft> {
    let group = peers_own(from)?;
    let secs = WAITS_FOR.as_secs();
    let waited = format!("for a session of {other}'s that answers to {from}");
    let why = match why {
        LetGo::AtItsTime => {
            format!("it waited {secs} s on {here} {waited}, and none was heard of")
        }
        LetGo::ForOneMore => format!(
            "it waited on {here} {waited} behind {MOST} more that waited so, and the oldest \
             goes for the next"
        ),
        LetGo::Unlinked => format!(
            "it waited on {here} {waited} as their link ended, and no link with {other} \
             stood {secs} s from when it was said"
        ),
    };
    Some(Draft {
        from: format!("mycelium@{}", here.replace('-', "_")),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "{here} let go of line {id}, said on {other} as {from}: {why}, so {here} took \
             it no further. If it was yours, say it again; a program that is no session \
             says its line with `mycelium send --program NAME`."
        ),
        // Not as an answer: the line let go may ask something, which
        // stays unanswered.
        re: None,
        realm: None,
        proposes: false,
    })
}

/// Whether a session that doesn't live through the worker `other`
/// answers to `from`, as `presences` have it, standing or not: a
/// telling said to the name would reach that session, which said
/// none of it. A stub another node told of a session on the
/// worker's machine is the worker's own ([`stub_naming`]).
fn anothers(presences: &[store::Presence], other: &str, from: &str) -> bool {
    presences.iter().any(|presence| {
        presence.elsewhere.as_deref() != Some(other)
            && !stub_naming(presence, other)
            && answers_to(presence, from)
    })
}

/// Why no telling is written of a line let go.
enum Untold {
    /// None is owed, and the line of its letting go says all there
    /// is: its id is none the mesh writes, its name no one peer's,
    /// or a session elsewhere answers to the name.
    Unowed,
    /// One was owed and isn't written, for this.
    Kept(String),
}

/// Writes in `store` the finding that tells whoever answers to
/// `from` of the line `id`, which `other` said and `here` let go
/// for `why`, judged by `presences`.
fn tell(
    store: &impl Store,
    here: &str,
    other: &str,
    id: &str,
    from: &str,
    why: LetGo,
    presences: &[store::Presence],
) -> Result<(), Untold> {
    if !quoted(id) || anothers(presences, other, from) {
        return Err(Untold::Unowed);
    }
    let draft = let_go_told(here, other, id, from, why).ok_or(Untold::Unowed)?;
    let (finding, said) = mesh::written(&draft, std::process::id());
    (store.put_message(&finding, &said).map(drop))
        .map_err(|error| Untold::Kept(format!("the store kept no telling: {error}")))
}

/// Tells the sayer of each of `lapsed`, the worker `machine`'s lines
/// that waited as its link ended and that no link came for
/// ([`super::let_go_lapsed`]), under `here`'s node's name, and
/// answers how many were told. No end stands to count them by: a
/// machine has at most what its links left waiting to lapse, a
/// link's [`MOST`] while links take turns. A reading of presence
/// that came up short tells none, since it can't say who else
/// answers to a name.
pub(super) fn tell_lapsed(
    store: &impl Store,
    here: &str,
    machine: &str,
    lapsed: &[Waits],
) -> usize {
    let reading = store.reading();
    if !reading.whole || reading.left_out {
        return 0;
    }
    let told = |(_, id, body): &&Waits| {
        (body.get("from").and_then(Value::as_str)).is_some_and(|from| {
            tell(
                store,
                here,
                machine,
                id,
                from,
                LetGo::Unlinked,
                &reading.presences,
            )
            .is_ok()
        })
    };
    lapsed.iter().filter(told).count()
}

impl<S: Store> End<S> {
    /// Tells whoever answers to `from` that the worker's line `id`,
    /// signed so, waited here and was let go for `why`, and says in
    /// the log that it did, or why it couldn't where a telling was
    /// owed. It is judged by `presences` where the caller holds a
    /// reading, and else by one made here, which tells none where
    /// it came up short. Each telling counts toward the most this
    /// link writes by id in a minute, and a line told within the
    /// minute isn't told again ([`Self::tell_refused`]). One owed
    /// no telling by its id or its name alone is judged so before
    /// any reading is made, so a worker that says many of them
    /// costs this end none.
    fn tell_let_go(
        &mut self,
        id: &str,
        from: &str,
        why: LetGo,
        presences: Option<&[store::Presence]>,
    ) {
        let at = now();
        while (self.told_by_id.front()).is_some_and(|(told, _)| at - told >= 60_000) {
            self.told_by_id.pop_front();
        }
        let (here, other) = (self.here.as_str(), self.other.as_str());
        let told = if !quoted(id) || peers_own(from).is_none() {
            Err(Untold::Unowed)
        } else if self.told_by_id.iter().any(|(_, told)| told == id) {
            Err(Untold::Kept("it was told by its id already".to_owned()))
        } else if self.told_by_id.len() >= TOLD_A_MINUTE {
            let full = "this link wrote all the tellings by id it may in a minute";
            Err(Untold::Kept(full.to_owned()))
        } else if let Some(presences) = presences {
            tell(&self.store, here, other, id, from, why, presences)
        } else {
            let reading = self.store.reading();
            if reading.whole && !reading.left_out {
                tell(&self.store, here, other, id, from, why, &reading.presences)
            } else {
                let short = "the presences held, which say who else answers to it, came up short";
                Err(Untold::Kept(short.to_owned()))
            }
        };
        match told {
            Ok(()) => {
                self.told_by_id.push_back((at, id.to_owned()));
                said!(
                    "{}",
                    refusal_said(
                        &format!(
                            "{} wrote whoever answers to {} that {}'s line {} waited here \
                             and went no further",
                            self.here,
                            cut(from),
                            self.other,
                            id_said(id)
                        ),
                        "which crosses once a session there says that name"
                    )
                );
            }
            Err(Untold::Kept(why)) => said!(
                "{}",
                refusal_said(
                    &format!(
                        "{} wrote nobody that {}'s line {} waited here and went no further, \
                         since {why}",
                        self.here,
                        self.other,
                        id_said(id)
                    ),
                    "so its sayer reads it as sent"
                )
            ),
            Err(Untold::Unowed) => {}
        }
    }

    /// Lets go the worker's line `id`, signed `from`, whose time ran
    /// out as it waited, and says so: by who holds its name now
    /// where `named` has a session elsewhere answering to it
    /// ([`Self::taken_since`]), which is told nothing here, and else
    /// as one whose sender holds no presence, whose sayer is told
    /// first ([`Self::tell_let_go`]), judged by `presences`.
    pub(in crate::link) fn let_go_at_its_time(
        &mut self,
        id: &str,
        from: Option<&str>,
        named: &Named,
        presences: &[store::Presence],
    ) {
        let name = from.map(str::to_ascii_lowercase);
        let holds = name.as_ref().and_then(|name| named.elsewhere.get(name));
        let signed = from.unwrap_or("no session");
        let why = match holds {
            Some((session, machine)) => self.taken_since(id, signed, session, machine.as_deref()),
            None => format!(
                "{} within {} s of it",
                self.without_presence(id, signed),
                WAITS_FOR.as_secs()
            ),
        };
        said!("{}", refusal_said(&why, "so it isn't taken"));
        if holds.is_none()
            && let Some(from) = from
        {
            self.tell_let_go(id, from, LetGo::AtItsTime, Some(presences));
        }
    }

    /// Says `let_go`, the oldest of a worker's messages that waited,
    /// let go for one more where too many wait, and tells its sayer
    /// ([`Self::tell_let_go`]).
    pub(in crate::link) fn let_go_said(&mut self, let_go: Option<Waits>) {
        let Some((_, id, body)) = let_go else {
            return;
        };
        said!(
            "{}",
            refusal_said(
                &format!(
                    "{} said {}, which waited for its sender's presence behind {} more",
                    self.other,
                    id_said(&id),
                    MOST
                ),
                "so it isn't taken"
            )
        );
        if let Some(from) = body.get("from").and_then(Value::as_str) {
            self.tell_let_go(&id, from, LetGo::ForOneMore, None);
        }
    }
}
