//! The names a worker's presence may answer to: which a session
//! elsewhere holds against it and for how long, the keeping of one
//! without those taken, whether a session it names was carried to
//! it, and the giving back of a name once none holds it.

use crate::carry::easing;
use crate::link::presence::heard::moving::Moves;
use crate::link::presence::heard::unkept::{
    SETTLING_READS, UNSETTLED_SAID_EVERY, looks_after, unjudged,
};
use crate::link::tally::Counted;
use crate::link::{
    End, Frame, LOOK_EVERY, Refused, carried_in, kept_standing, millis, names, now, refusal_said,
    stands, stub_naming, usable, woken_here,
};
use crate::store::{Reading, Store};
use crate::{forage, store};
use serde_json::Value;
use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWrite;

/// How long this node may see a session's machine out of reach before
/// the session holds no name against a worker's word. A link drops for
/// minutes, as a machine's network moves, and a name is held through
/// that: given to another lane meanwhile, it would be taken from its
/// holder as that link came back. A machine gone for longer, stopped
/// or retired, may never leave the realm's records, and a session
/// there would hold its names for good against whichever session sits
/// on its quest since. It is of time a running node here has seen the
/// machine gone, as easing reads it ([`easing::seen_out_of_reach`]),
/// not of time the node was down: a node started after hours down
/// gives each machine that was linked as it stopped these minutes to
/// link again before the names of its sessions go. Easing's reading
/// counts more where it can't tell, and so does this: a machine out
/// of reach before a node was killed is counted through the time the
/// node was down, a mark this run never saw is timed from the drop,
/// and this machine asleep with the link down counts its sleep. Each
/// is a machine gone that long by the clock, and one that links again
/// holds its names again from then.
pub(in crate::link) const HOLDS_NAMES_OUT_OF_REACH: Duration = Duration::from_secs(600);

/// Whether this node has seen the machine of `presence`, another's,
/// out of reach for [`HOLDS_NAMES_OUT_OF_REACH`] by `now`, in
/// milliseconds since the epoch. A session there may be long ended,
/// which no link has said, and says and hears nothing here meanwhile.
pub(in crate::link) fn long_gone(presence: &store::Presence, now: i64) -> bool {
    presence.elsewhere.is_some()
        && easing::seen_out_of_reach(&presence.body, now)
            .is_some_and(|seen| seen >= millis(HOLDS_NAMES_OUT_OF_REACH))
}

/// Whether `presence` holds `name`, one it answers to, against a
/// worker's word at `now`: `name` is its own id and the store keeps
/// it standing ([`kept_standing`]), or it stands ([`stands`]) and
/// its machine isn't long gone ([`long_gone`]). Its id it holds for
/// as long as the store keeps it standing for the machine that has
/// it, whatever a worker says and though its own word says it
/// ended: let go sooner, the worker's word would reach a store
/// that refuses it, wait unkept and be said to the node as a
/// session held twice.
/// Should its machine link again it holds each name again where its
/// presence is taken as said, and a worker's session kept with one
/// meanwhile is told so at the next word it signs with it
/// ([`refused_to`]). A worker's session that comes back is judged as
/// any worker's is, so a name another worker's session was kept with
/// meanwhile stays that one's.
///
/// [`refused_to`]: crate::link::refused_to
pub(in crate::link) fn holds_name(presence: &store::Presence, name: &str, now: i64) -> bool {
    if name.eq_ignore_ascii_case(&presence.session) {
        return kept_standing(presence);
    }
    stands(presence) && !long_gone(presence, now)
}

/// When the first session among `presences` that holds its names
/// against a worker's word, on a machine out of reach, will hold them
/// no longer, by what this node has seen of that machine at `now`:
/// none where no session stands so.
pub(in crate::link) fn names_lapse(presences: &[store::Presence], now: i64) -> Option<i64> {
    let most = millis(HOLDS_NAMES_OUT_OF_REACH);
    presences
        .iter()
        .filter(|presence| presence.elsewhere.is_some() && stands(presence))
        .filter_map(|presence| easing::seen_out_of_reach(&presence.body, now))
        .filter(|seen| *seen < most)
        .map(|seen| now.saturating_add(most - seen))
        .min()
}

/// What becomes of a worker's presence `frame` once `taken`, the names
/// of its that a session living elsewhere answers to, are judged: taken
/// as it is where it lists only addresses judged and none taken, dropped
/// where its own id is taken, and otherwise taken by its id with only
/// the addresses judged and not taken ([`without_names`]).
/// A quest's code is the address of every session started on it, so two
/// lanes of one quest on two machines each say it: the later is still kept
/// and reached by its id, and speaks as no name another holds.
pub(in crate::link) fn kept_named(other: &str, frame: &Frame, taken: &[String]) -> Option<Refused> {
    let Frame::Presence { session, body, .. } = frame else {
        return None;
    };
    let why = if taken.is_empty() {
        format!("{other} spoke for {session} with addresses no session is judged by")
    } else {
        format!(
            "{other} spoke for {session} as {}, which a session living elsewhere answers to",
            taken.join(", ")
        )
    };
    let Some(kept) = without_names(session, body, taken) else {
        return Some(Refused::Dropped(format!("{why}, so a worker can't")));
    };
    if kept == *body {
        return None;
    }
    let mut frame = frame.clone();
    if let Frame::Presence { body, .. } = &mut frame {
        *body = kept;
    }
    Some(Refused::Renamed(Box::new(frame), why))
}

/// `body`, a presence of `session`, listing only the addresses [`names`]
/// judged, less each `taken` names, or none where `session`'s own id is
/// taken, since a worker holding a living session's id would be heard as
/// that session. What is kept lists exactly what was judged, so routing,
/// speaking and listing read one list: an entry past those judged, or one
/// no address is spelled as, is never heard as another session's.
pub(in crate::link) fn without_names(
    session: &str,
    body: &Value,
    taken: &[String],
) -> Option<Value> {
    let is_taken = |name: &str| taken.iter().any(|taken| taken.eq_ignore_ascii_case(name));
    if is_taken(session) {
        return None;
    }
    let mut body = body.clone();
    if let Some(addresses) = body.get_mut("addresses") {
        *addresses = forage::judged_by(session, addresses)
            .into_iter()
            .filter(|address| !is_taken(address.as_str()))
            .map(Value::String)
            .collect();
    }
    Some(body)
}

/// Whether `presence` may answer to one of `its`, by what it says
/// alone: its id is one, or its `addresses` list says one, in either
/// case. The names it answers to are its id and some of what that
/// list says ([`forage::judged_by`]), so one this says no of holds
/// none of `its` and its names needn't be built to know it; one it
/// says yes of may hold none either, which its names settle. A node
/// hears a presence every few seconds from each working lane and
/// holds it against every session it knows of, nearly all of which
/// share no name with it.
pub(in crate::link) fn may_answer_to(presence: &store::Presence, its: &[String]) -> bool {
    let among = |name: &str| its.iter().any(|one| one.eq_ignore_ascii_case(name));
    let listed = presence.body.get("addresses").and_then(Value::as_array);
    among(&presence.session)
        || (listed.into_iter().flatten())
            .filter_map(Value::as_str)
            .any(among)
}

impl<S: Store> End<S> {
    /// The names a worker's presence of `session`, saying `body`, shares
    /// with a session living or parked here or through another link: its
    /// id or any address it answers to. A worker writes its
    /// presence as it likes, so one taking a living session's name would
    /// let it send as that session, and only the label on its words would
    /// tell them apart; a parked one is woken by what is sent it, so its
    /// name is as taken.
    ///
    /// A session still living or woken here under the same id that this
    /// machine's node carried to the worker's machine has come up there
    /// before it ends here, so it isn't taken: the store holds the worker's presence
    /// back until it ends here, and an idle one says it only once, so
    /// dropping it would lose it. Any other worker saying that id would
    /// take the session's name the moment it ended here, so it is taken.
    /// A stub another node told of that very session as living on the
    /// worker's machine ([`stub_naming`]) is that node's word of it, no
    /// other session, so it takes no name either: the store keeps the
    /// worker's own word in the stub's place
    /// ([`store::Store::put_presence`]).
    /// Nor does that very session standing through another worker
    /// whose node told of its carry to the worker's machine
    /// ([`Self::moved_from`]): it has come up there before it ends
    /// where it was, and its presence there is let go for the
    /// worker's word as that is kept ([`Self::lets_go_moved`]).
    /// It is judged by `standing`, the presences the store holds, and
    /// `carried`, whether this node carried a session to it, and can't
    /// be where `carried` can't say.
    ///
    /// Who goes by each of its names is asked first of what the
    /// node's links keep of that reading ([`usable::known`]): a
    /// working lane says its presence every few seconds, nearly
    /// always with names no session but the worker's own goes by,
    /// and held against every session standing each cost the more
    /// for every session the node knows of. Only where a session
    /// the worker didn't send goes by one of them are the sessions
    /// standing asked which, and whether it is one passed over.
    pub(in crate::link) fn taken_names(
        &self,
        standing: &Reading,
        session: &str,
        body: &Value,
        carried: impl Fn(&str) -> io::Result<bool>,
    ) -> io::Result<Vec<String>> {
        let its = names(session, body);
        let mut taken: Vec<String> = Vec::new();
        let now = now();
        let known = usable::known(standing, now);
        let gone_by =
            |name: &String| known.goes_by_apart_from(&name.to_ascii_uppercase(), &self.other);
        if !its.iter().any(gone_by) {
            return Ok(taken);
        }
        for presence in standing.presences.iter().filter(|presence| {
            kept_standing(presence) && presence.elsewhere.as_deref() != Some(self.other.as_str())
        }) {
            if presence.session == session
                && (presence.lives || woken_here(presence))
                && presence.elsewhere.is_none()
                && carried(session)?
            {
                continue;
            }
            if presence.session == session && stub_naming(presence, &self.other) {
                continue;
            }
            let one = std::slice::from_ref(presence);
            if presence.session == session && self.moved_from(one, session).is_some() {
                continue;
            }
            // Asked of what it says before its names are built: nearly
            // every session standing shares no name with the one heard.
            if !may_answer_to(presence, &its) {
                continue;
            }
            #[cfg(test)]
            crate::link::built::one("answers");
            for name in names(&presence.session, &presence.body) {
                let named = |of: &[String]| of.iter().any(|said| said.eq_ignore_ascii_case(&name));
                if holds_name(presence, &name, now) && named(&its) && !named(&taken) {
                    taken.push(name);
                }
            }
        }
        Ok(taken)
    }

    /// What refuses `frame`, a worker's presence, by `reading`: each name a
    /// session standing elsewhere answers to is taken off it, and which
    /// were is kept for as long as it stands ([`Self::stripped`]).
    pub(in crate::link) fn presence_judged(
        &mut self,
        frame: &Frame,
        reading: &Reading,
    ) -> Option<Refused> {
        let Frame::Presence { session, body, .. } = frame else {
            return None;
        };
        let taken = match self.taken_names(reading, session, body, |session| {
            self.carried_to_it(session)
        }) {
            Ok(taken) => taken,
            Err(error) => return Some(unjudged(&self.other, session, &error)),
        };
        // Its id is taken by that very session, standing through
        // another worker: dropped, it would never be seen, since an
        // idle session says its presence once. It waits only so long,
        // so a worker can't sit on another's id for good.
        if taken.iter().any(|name| name.eq_ignore_ascii_case(session))
            && let Some(machine) = self.moving_from(&reading.presences, session)
        {
            let why = format!(
                "{} spoke for {session}, which stands through {machine}",
                self.other
            );
            let moves = self.moves_still(session, &machine);
            if matches!(moves, Moves::Waits) {
                return Some(Refused::Moving(why));
            }
            self.unkept.remove(session);
            return Some(match moves.why_not() {
                Some(why_not) => Refused::Dropped(format!("{why} {why_not}")),
                None => Refused::Unsaid,
            });
        }
        // It stands through no other worker now, so no wait of its
        // is remembered.
        self.moving.remove(session);
        self.stripped.remove(session);
        self.renamed.remove(session);
        if !taken.is_empty() {
            self.stripped.insert(session.clone(), taken.clone());
        }
        kept_named(&self.other, frame, &taken)
    }

    /// Says `why` `frame`, a worker's presence, is kept by its id without
    /// a name, and keeps it as it said it where a name another session
    /// holds was taken off it, to judge again as the sessions here move
    /// ([`Self::names_back`]). What it said its node holds the session
    /// stuck on is taken off the word kept here: the end keeps the one
    /// last said apart, and puts every keeping of the session with
    /// that ([`Self::keep_presence`]).
    pub(in crate::link) fn keep_renamed(&mut self, mut frame: Frame, why: &str) {
        said!(
            "{}",
            refusal_said(why, "so it is kept by its id without it")
        );
        if let Frame::Presence { session, stuck, .. } = &mut frame
            && self.stripped.contains_key(&session[..])
        {
            *stuck = None;
            let session = session.clone();
            self.renamed.insert(session, frame);
        }
    }

    /// Takes again, as if the other end had said it anew, the last whole
    /// presence of each session kept without a name another session held,
    /// where one of those names is held by none now, as once that session
    /// ends. The other end says a presence again only as it changes, so
    /// without this an idle lane stripped of its quest's code would never
    /// answer to it, though nobody else did. What it last said is judged
    /// as ever, by the same settled reading, so a name still taken stays
    /// off it. When a holder out of reach will next hold its names no
    /// longer is read here alone ([`names_lapse`]): this runs at each
    /// change the store tells as one in presence, a lane's own
    /// keeping without a name among them, and at each catch-up: the
    /// one a rescan brings, as the folders' store tells what its
    /// watch lost, since that may have been a holder's machine marked
    /// out of reach, and each minute's, since a watch may lose that
    /// and tell nothing; and at the look that finds the time read
    /// last has come. Where presence moves through every reading
    /// made, or one fails or comes up short, the time stands as last
    /// read and a look judges again: after two, then four, doubling
    /// to [`UNSETTLED_LOOKS_MOST`], since what moved presence need
    /// tell this end nothing more, and for as long no time read last
    /// brings a pass of its own. A reading that came up short leaves
    /// out each file it couldn't read, a holder's among them, so it
    /// gives no name back, for as long as the store counts it short
    /// ([`Reading::whole`]): a file it has given up on, as one
    /// unread alone for half a minute, leaves a reading whole and its
    /// session read as none.
    ///
    /// [`UNSETTLED_LOOKS_MOST`]: crate::link::presence::heard::unkept::UNSETTLED_LOOKS_MOST
    pub(in crate::link) async fn names_back(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if self.renamed.is_empty() {
            self.names_lapse = None;
            self.names_next = None;
            self.names_unsettled = 0;
            return Ok(());
        }
        let settled = self.settled_presence().await;
        let Some(reading) = settled.filter(|reading| reading.whole) else {
            // Said once a run, and again hourly while none is made.
            if self.names_unsettled.is_multiple_of(UNSETTLED_SAID_EVERY) {
                said!(
                    "gave {} no name back, with no whole reading presence didn't move \
                     through, {} passes in a row; looks judge again until one is made",
                    self.other,
                    self.names_unsettled + 1
                );
            }
            self.names_unsettled = self.names_unsettled.saturating_add(1);
            let wait = LOOK_EVERY * looks_after(self.names_unsettled);
            self.names_next = Some(tokio::time::Instant::now() + wait);
            return Ok(());
        };
        self.names_unsettled = 0;
        self.names_next = None;
        self.names_lapse = names_lapse(&reading.presences, now());
        let mut back = Vec::new();
        for (session, frame) in &self.renamed {
            let Frame::Presence { body, .. } = frame else {
                continue;
            };
            let Ok(taken) = self.taken_names(&reading, session, body, |session| {
                self.carried_to_it(session)
            }) else {
                continue;
            };
            let freed = self
                .stripped
                .get(session)
                .is_some_and(|stripped| stripped.iter().any(|name| !taken.contains(name)));
            if freed {
                back.push(session.clone());
            }
        }
        for session in back {
            let Some(frame) = self.renamed.remove(&session) else {
                continue;
            };
            said!(
                "{} spoke for {} as a name another session held, which none does now, \
                 so it is judged again",
                self.other,
                crate::declared::controls_escaped(&session)
            );
            match self.presence_judged(&frame, &reading) {
                Some(refused) => self.take_refused(frame, refused, writing).await?,
                None => self.take_presence(frame, writing).await?,
            }
        }
        Ok(())
    }

    /// A reading presence didn't move through, to give a name back by, or
    /// none where it can't be read or keeps moving: a session here parking
    /// as it is made must never have its name given to a worker's lane
    /// ([`Self::settled_reading`]). None is asked for again at a look
    /// ([`Self::names_back`]), as what moved presence, or kept it
    /// unread, may tell this end nothing more.
    async fn settled_presence(&mut self) -> Option<Arc<Reading>> {
        for _ in 0..SETTLING_READS {
            let moved = self.store.presence_moved();
            let reading = self.reading().await.ok()?;
            if self.store.presence_moved() == moved {
                return Some(reading);
            }
        }
        None
    }

    /// Whether this machine's node carried `session` to the other end's
    /// machine within the last day, as the carries it told of say, or why
    /// they can't be read. Those are kept in the store before the carry's
    /// start is asked, and stand through a link that drops, as an end's
    /// own word of the starts it asked wouldn't.
    fn carried_to_it(&self, session: &str) -> io::Result<bool> {
        carried_in(
            &self.store.told_carries_of(&self.here),
            &self.other,
            session,
        )
    }
}
