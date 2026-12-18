//! The keeping of a presence the other end sent: what a worker's
//! lists that counts, whether the starter it says is kept, the
//! keeping itself, and the sessions held here that the other end's
//! word says live there too.

use crate::carry::easing;
use crate::forage;
use crate::link::before::Before;
use crate::link::presence::heard::moving::MOVES_WITHIN;
use crate::link::presence::heard::{names, vouched};
use crate::link::{End, Frame, cut, id_said, millis, now, stubs, usable};
use crate::listed::Why;
use crate::share::exchange::Exchange;
use crate::store::{Reading, Store};
use crate::{listed, mesh, store};
use serde_json::Value;
use std::io;

/// How many of the groups a worker's presence lists that don't count
/// a line names ([`End::counted`]).
const UNCOUNTED_SHOWN: usize = 3;

impl<S: Store> End<S> {
    /// Keeps the presence the other end sent of `session`, with the leases
    /// it holds and the id the link holds it by, unless it is one more
    /// than a worker keeps of another worker's ([`Self::past_few`]).
    /// One this machine's viewers show that this end has yet to name
    /// to the other end is then named ([`Self::shown_heard`]).
    pub(in crate::link) fn hear_presence(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
        (held, started_by): (Option<String>, Option<String>),
        before: Before,
    ) {
        if self.past_few(session) {
            return;
        }
        self.unproven.remove(session);
        let before = before.of_its_own(&body, &self.other);
        let before = before.keeping(self.said.rehearsal);
        let started_by = self.starter_kept(session, held.as_deref(), started_by);
        let body = Self::stamped(body, held, started_by, before);
        let put = self.keep_presence(session, body, leases);
        (self.refusals).room_for(session, |told| self.unkept.contains_key(told));
        if self.refusals.first(session, &put) {
            self.kept_or_counted(session, put);
        } else if put.is_err_and(|error| !store::waits_behind(&error)) {
            self.refusals.unsaid(&self.other);
        }
        self.shown_heard(session);
    }

    /// `frame` listing, where it is a presence a worker sent, only the
    /// groups that count ([`crate::listed`]): what the worker's own
    /// node holds its sessions to as each says its presence, held
    /// again here before anything is judged or kept of it, since that
    /// node may be older than the rule or not what it says it is. What
    /// is kept is what every session here reads of the worker's, and
    /// what a link judges a message to a group by ([`usable::Lives`]):
    /// a worker is carried one that a session within reach lists only
    /// where a session of its own is kept listing it. So one kept
    /// listing a peer's own group that the peer lists would be
    /// carried what is said to that peer, and a list of any length
    /// would be read at every message. The cut closes no more than
    /// that: a group no presence names goes over every link, a
    /// worker's too, though a peer's own, which none is kept listing,
    /// goes to a worker only as its address would
    /// ([`usable::Lives::judged`]). Groups that are no list are read
    /// as none; the
    /// machine's own names and a group listed twice are left out
    /// unsaid, as the worker's own node leaves them.
    ///
    /// How many don't count is said, with the first
    /// [`UNCOUNTED_SHOWN`] and why, a peer's own ahead of the rest,
    /// since those are the ones that could have carried another's
    /// words. It is said as the worker's own node says it of a
    /// session: when that is more than this link has said of the
    /// session and it said nothing of it in the last minute
    /// ([`listed::Said::rose`]). A peer's own are counted apart, so
    /// one first listed after a longer list of other words is said
    /// at once. Each is a count, not which were listed, so as many
    /// of other words in a later presence are said no more. The
    /// line is this end's only telling, so it says what was read,
    /// kept or not, and what it means of the worker's node: a
    /// presence then refused is said of too. The session's id is
    /// the worker's word as the groups are, so it is said cut as
    /// they are.
    pub(in crate::link) fn counted(&mut self, mut frame: Frame) -> Frame {
        if !self.worker {
            return frame;
        }
        let Frame::Presence { session, body, .. } = &mut frame else {
            return frame;
        };
        let Some(listed) = body.get("groups").filter(|listed| !listed.is_null()) else {
            return frame;
        };
        let (mut dropped, mut peers) = (0, 0);
        let (mut shown, mut others) = (Vec::new(), Vec::new());
        let mut uncounted = |said: &Value, why: Why| {
            dropped += 1;
            let among = if why == Why::Peers {
                peers += 1;
                &mut shown
            } else {
                &mut others
            };
            if among.len() < UNCOUNTED_SHOWN {
                // As JSON writes it, so what kind of word it was
                // shows; the log itself keeps it to one line.
                among.push(format!("{} ({})", cut(&said.to_string()), why.said()));
            }
        };
        let groups = if let Some(listed) = listed.as_array() {
            listed::counted(listed, |_, said, why| uncounted(said, why))
        } else {
            uncounted(listed, Why::NoList);
            Vec::new()
        };
        body["groups"] = Value::from(groups);
        if self.uncounted.rose(session, [dropped, peers]) {
            shown.extend(others);
            shown.truncate(UNCOUNTED_SHOWN);
            said!(
                "{} listed {dropped} groups for {} that a worker's session can't list, \
                 {peers} of them a peer's own, so its presence is read without them, \
                 and its node let them through: it is older than the rule, to be \
                 updated, or the session writes its presence past its node's worker \
                 socket, or the node is not what it says it is: {}",
                self.other,
                id_said(session),
                shown.join(", ")
            );
        }
        frame
    }

    /// The starter `by` the other end said of `session` in its hold
    /// `held`, where this end keeps it: none where it said none, of a
    /// session in no hold, or by a word that is no address, since a
    /// starter means something only for a hold and only an address is
    /// a cell's. A worker's node is whoever runs on the machine lent,
    /// so its word is no book's: it is kept only of an address this
    /// machine's rows show on no machine but that one
    /// ([`usable::Known::shown_off`]), or of the one the row kept
    /// here of that session through that machine names already
    /// ([`names_already`]), or of one shown on another machine whose
    /// row, sent by that machine, lists this hold among those its
    /// session's cell started ([`vouched`]). So a worker speaks for
    /// its own sessions, and for a cell nothing here has heard of
    /// yet, and names a session of another machine's only where that
    /// machine's own book bears it out, and never one of this
    /// machine's, which would be told of a lane it never started;
    /// and a cell carried to another machine stays the starter of
    /// each lane it left, since keeping again a word kept already
    /// gives the worker none it lacked. One not kept is said once
    /// while the link stands, with the address. It is judged as the
    /// presence is heard, and one not kept is remembered and judged
    /// again as the rows move, until the starter's machine lists the
    /// hold or the lane says its presence anew. A lane whose starter
    /// shows elsewhere and is listed by no such row reads as started
    /// by nobody, and so does one whose row went in between: its end
    /// carried out, or its worker's node gone longer than a session
    /// it leaves unnamed is held. The rows are read only for a
    /// worker's word of a hold
    /// that is an address, since each presence kept moves them and
    /// the next ask reads them anew. The session's own row is asked
    /// first, and where every session lives is asked only for a
    /// word that row doesn't bear out: a working lane says its
    /// presence again every few seconds, and each asking walks the
    /// reading that one moved.
    pub(in crate::link) fn starter_kept(
        &mut self,
        session: &str,
        held: Option<&str>,
        by: Option<String>,
    ) -> Option<String> {
        self.starters_unkept.forget(session);
        let (by, held) = (by.filter(|by| forage::is_address(by))?, held?);
        if !self.hears_a_worker() {
            return Some(by);
        }
        let reading = self.store.reading();
        if names_already(&reading, session, &self.other, &by) {
            return Some(by);
        }
        #[cfg(test)]
        crate::link::built::one("starter_asked");
        let known = usable::known(&reading, now());
        let borne_out = || vouched::vouched(&vouched::vouching(&reading, &self.other), held, &by);
        if !known.shown_off(&by, &self.other) || (!known.shown_here(&by) && borne_out()) {
            return Some(by);
        }
        let word = (held, by.as_str());
        (self.starters_unkept).remember(&reading, &self.other, session, word);
        if self.starters_unkept.first() {
            said!(
                "{other} says {by} started {} there, and this machine's rows show that \
                 address on another machine than {other}, so its word of who started it \
                 is not kept while that address's machine lists no such hold: a lent \
                 machine's node speaks for its own sessions alone; said once while this \
                 link stands",
                id_said(held),
                other = self.other,
            );
        }
        None
    }

    /// Keeps `body`, the presence the other end sent of `session`, with
    /// `leases`, or holds it among the unkept to put again when the store
    /// refuses it for a session another record stands for: this
    /// machine's own, carried there while it still lives here, or a third
    /// machine's, carried from there before that machine's word of its
    /// end came, or said by that machine itself where the other end's is
    /// a stub of it. Each goes once its record does, and the other end
    /// won't say it again unless it changes, so dropping it would leave
    /// the session unseen here. Two records go here: the word of a
    /// machine long out of reach that stands in the way of a stub
    /// the machine that made this one tells ([`Self::left_behind`]),
    /// and the word of a worker whose node told of the session's
    /// carry to the other end's ([`Self::lets_go_moved`]).
    ///
    /// With it goes what the other end last said its node holds the
    /// session stuck on ([`Heard::stuck_of`]), whole and
    /// unread, for the store to keep beside the presence or let go
    /// as past what it keeps of one: none where the other end's last
    /// whole word of the session said none, which takes back what
    /// was kept. It is the word last said and not the one that came
    /// with `body`, so a presence held unkept, or kept again as a
    /// name comes free, is put with what the other end's node says
    /// now.
    ///
    /// [`Heard::stuck_of`]: crate::link::presence::told::patch::Heard::stuck_of
    pub(in crate::link) fn keep_presence(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
    ) -> io::Result<()> {
        let stuck = self.heard_bodies.stuck_of(session).cloned();
        let stuck = stuck.as_ref();
        let mut put = (self.store).put_presence_stuck(session, &self.other, &body, stuck);
        let went = put.as_ref().is_err_and(anothers_to_say)
            && (self.left_behind(session, &body) || self.lets_go_moved(session));
        if went {
            put = (self.store).put_presence_stuck(session, &self.other, &body, stuck);
        }
        match &put {
            Ok(()) => {
                self.unkept.remove(session);
                self.refused_since.kept(session);
                self.refusals.forget(session);
                self.carried.insert(session.to_owned());
                self.moving.remove(session);
                // Kept, it stands again, so an end held for it is none.
                self.returned(session);
                if let Some(leases) = leases {
                    self.kept(
                        session,
                        self.store.put_leases(session, &self.other, &leases),
                    );
                }
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                self.refused_since.refused(session);
                self.unkept.insert(session.to_owned(), (body, leases));
            }
            // The word in its way went for it, so it waits for the
            // next put: dropped here, the session would stand under
            // no machine until the other end said it anew. That put
            // comes as the word's going moves presence, and one that
            // fails so too falls to the arm below.
            Err(_) if went => {
                self.unkept.insert(session.to_owned(), (body, leases));
            }
            Err(_) => {
                self.refused_since.kept(session);
                self.unkept.remove(session);
            }
        }
        put
    }

    /// Lets go of the word held of `session` where `body`, the other
    /// end's stub of it, is to take its place, and answers whether it
    /// went. It goes where the other end made this machine, by a record
    /// laid as the machine was made, this node has seen the machine
    /// whose word is held out of reach for as long as its names are
    /// held ([`names::long_gone`], ten minutes), and no link with that
    /// machine stands or was let in within those minutes.
    ///
    /// A session that moved is said ended by the machine it left,
    /// over that machine's own link. A machine released says nothing
    /// more, so its word of a session that moved before it went stood
    /// here for good: the session was listed on a machine that is
    /// gone, and the maker's word of where it lives was refused at
    /// each making of its link. The maker tells a stub of a session
    /// only while it holds the word of the machine the stub names,
    /// and that machine's link stands, which a silent one does for
    /// three minutes, or dropped no longer ago than a stub stands
    /// through ([`stubs`]), a little over two. So its stub is of a
    /// machine the maker heard within six minutes, and the word
    /// held is of one this node has seen gone for ten: of the two
    /// the stub is the word that can still be so.
    ///
    /// A link that drops marks its machine's sessions out of reach at
    /// once, and is made again within seconds: a word so marked stands,
    /// as does one in reach, whose machine says of its own sessions
    /// what is so. The ten minutes are counted as a name's are
    /// ([`names::HOLDS_NAMES_OUT_OF_REACH`]): of time a running node
    /// here saw the machine gone, so one started after an hour down
    /// gives each machine that was linked as it stopped its ten minutes
    /// to link again, and by the clock where the node can't tell, as
    /// for a mark no run of it has seen. A node that is stopped sees
    /// nothing, and a link that outlives it reads the marks the node
    /// put away from the drop, by the clock, so a machine linked as the
    /// node stopped has its ten minutes of the stop and no more. A node
    /// killed leaves what it saw on the mark, so its time down counts
    /// as seen. The count is a session's own: it ends as its machine's
    /// link says that session again, and no sooner. A link that dropped
    /// before it said the session leaves a mark that bears a time seen
    /// as it was; one that bears none takes the drop as its time seen
    /// where the node keeps that link, so the count runs from then,
    /// beside what earlier runs saw.
    ///
    /// A machine linked again holds its claim before it has said each
    /// session again, so a word whose mark still stands then is left to
    /// that link, and for ten minutes from when that link last stood
    /// or was let in, since it may drop before it has said the session
    /// and leave the mark as old as it was ([`store::last_linked`]). A
    /// word held came over a link, which left its mark as it was let
    /// in: where none reads, when its machine was last linked can't be
    /// told and the word is left. The word is judged by the reading
    /// every link shares and again under the machine's claim, so a
    /// link of its machine's that came and went between the two is
    /// read.
    ///
    /// The stub waits among the unkept meanwhile and is put again as
    /// presence moves and at each minute's catch-up, so it lands once
    /// the word has been seen out of reach that long.
    ///
    /// An end that made nothing here tells a stub as any machine may
    /// and takes no session by it, nor does one kept as the maker on
    /// its own first word ([`Places::maker_said_first`]), which a
    /// machine beside this one may say before its maker does; a record
    /// a build older than that mark kept so bears none and reads as
    /// laid. The record is read as the stub is put, its name and its
    /// mark ([`Self::unread_as_its_maker`]), since a hand may have
    /// mended it after this link opened. Only a stub does this: a
    /// machine's own word of a session come to live on it is refused as
    /// before.
    ///
    /// A word let go is said, with whose it was, before the stub is put
    /// again: a put that then fails, otherwise than as another's word
    /// refuses it, leaves the stub waiting for the next put, which the
    /// word's going brings, and the log says that failure after. Where
    /// that put fails so too the stub is let go and the log says so
    /// again: the session then stands under no machine here until the
    /// other end says it anew. A removal that found the word gone
    /// already let nothing go, and where presence stood still through
    /// it says nothing, and the stub waits as any refused; where
    /// another hand moved presence meanwhile it reads as a word let go
    /// and is said as one, and the stub put again lands where the word
    /// is gone and waits where another's stands. A claim or a removal
    /// that ends in an error is said once for as long as the stub
    /// waits, whether or not the word went before the error: the
    /// folders let a word go before its leases, which then stand under
    /// the old machine's name.
    ///
    /// The reading is asked on the link's own thread, after a put that
    /// read the session's record there itself, and only for a maker's
    /// stub refused outright, at each put of one, before it is known
    /// how long the word has been gone: it is the one every link
    /// shares until presence moves, which each word let go does, so a
    /// link whose maker tells many such stubs at once reads the
    /// presences once for each.
    ///
    /// [`Places::maker_said_first`]: crate::share::exchange::Places::maker_said_first
    fn left_behind(&mut self, session: &str, body: &Value) -> bool {
        let Some(lives_on) = body.get(stubs::RELAYED_FROM).and_then(Value::as_str) else {
            return false;
        };
        let made = (self.exchange.as_ref()).is_some_and(Exchange::made_by_the_other);
        if !made || self.unread_as_its_maker().is_some() {
            return false;
        }
        // Judged first by the reading every link shares, so a stub
        // whose word in the way stands asks for no claim.
        let Some((whose, _)) = self.gone_holder(session, lives_on) else {
            return false;
        };
        // A link holds its machine's claim for as long as it runs, and
        // this holds it until the word has gone, no longer: the stub is
        // put again past it. While it is held, what asks whether a link
        // with that machine stands reads that one does.
        let _claim = match self.store.claim(&whose) {
            Ok(Some(claim)) => claim,
            Ok(None) => return false,
            Err(error) => return self.not_let_go(session, &whose, &error),
        };
        let seen = match self.gone_holder(session, lives_on) {
            Some((still, seen)) if still == whose => seen,
            _ => return false,
        };
        let moved = self.store.presence_moved();
        if let Err(error) = self.store.remove_presence(session, &whose) {
            return self.not_let_go(session, &whose, &error);
        }
        // A removal that found no word to let go answers as one that
        // let it go, and leaves presence where it was.
        if self.store.presence_moved() == moved {
            return false;
        }
        said!(
            "{other}, which made {here}, says {} lives on {}, and {whose}, whose word of it \
             was held on {here}, has been seen out of reach for {} min: let {whose}'s word \
             of it go for {other}'s",
            id_said(session),
            cut(lives_on),
            seen / 60_000,
            other = self.other,
            here = self.here,
        );
        true
    }

    /// The machine whose word of `session` stands in the way of a
    /// stub naming `lives_on`, and for how long this node has seen
    /// it out of reach, where that word may go for the stub
    /// ([`gone_for`]). None where a link with the machine stood or
    /// was let in within the ten minutes, nor where no mark of its
    /// last link reads, which doesn't say it was never linked.
    fn gone_holder(&self, session: &str, lives_on: &str) -> Option<(String, i64)> {
        let reading = self.store.reading();
        let at = now();
        let mut held = (reading.presences.iter()).filter(|one| one.session == session);
        let (whose, seen) = held.find_map(|one| gone_for(one, lives_on, at))?;
        let long_unlinked = store::last_linked(&self.store, whose).is_some_and(|linked| {
            at.saturating_sub(linked) >= millis(names::HOLDS_NAMES_OUT_OF_REACH)
        });
        long_unlinked.then(|| (whose.to_owned(), seen))
    }

    /// Says, the first time for as long as the stub of `session`
    /// waits, that letting go of `whose` word of it ended in `error`,
    /// and answers that the word is not known to have gone.
    fn not_let_go(&mut self, session: &str, whose: &str, error: &io::Error) -> bool {
        if self.refused_since.first_unlet(session) {
            said!(
                "letting go of {whose}'s word of {}, held on {}, for the stub {} tells of \
                 it ended in an error, so the stub waits to be put again: {error}",
                id_said(session),
                self.here,
                self.other
            );
        }
        false
    }

    /// Says to this machine's node the sessions held here that the
    /// other end's word, refused for as long as a word may take to
    /// move between machines, says live there ([`twice`]), each time
    /// they change: a word refused for less may be a carry still on
    /// its way. One whose own word here says it ended is none of them
    /// ([`twice::Ended`]): the store holds its id against the other
    /// end's word for as long as it keeps the word standing
    /// ([`kept_standing`]), and no session.
    /// That is read from the store's presences only while there is
    /// one to say and only once for each move of presence, away from
    /// the thread the links share ([`Self::reading`]): a word may
    /// stand refused for as long as a pi runs, and a look that read
    /// for it each second would hold this link deaf for each reading
    /// a slow disk drew out. Where they can't be read, what was last
    /// read stands until presence moves again.
    ///
    /// [`twice`]: crate::link::twice
    /// [`twice::Ended`]: crate::link::twice::Ended
    /// [`kept_standing`]: crate::link::kept_standing
    pub(in crate::link) async fn say_twice(&mut self) {
        let mut twice = self.refused_since.twice(&self.unkept, MOVES_WITHIN);
        if !twice.is_empty() {
            let moved = self.store.presence_moved();
            if !self.ended_here.read_at(moved) {
                let reading = self.reading().await.ok();
                self.ended_here.read(reading.as_deref(), moved);
            }
            twice.retain(|session| !self.ended_here.holds(session));
        }
        self.twice_on.send_if_modified(|said| {
            let moved = *said != twice;
            if moved {
                *said = twice;
            }
            moved
        });
    }
}

/// Whose word `held` is, and for how long, in milliseconds, this
/// node has seen that machine out of reach by `now`, where a stub
/// its maker tells of the session as living on `lives_on` may take
/// its place: the machine is long gone as a name's holder is
/// ([`names::long_gone`]). A machine's own word that the stub agrees
/// with is none: the store has such a stub wait behind it, and where
/// it refuses the stub outright the word is this machine's to judge
/// by its own session, not the maker's to take.
fn gone_for<'held>(
    held: &'held store::Presence,
    lives_on: &str,
    now: i64,
) -> Option<(&'held str, i64)> {
    let whose = held.elsewhere.as_deref()?;
    let own_word = held.body.get(stubs::RELAYED_FROM).is_none();
    if (own_word && whose == lives_on) || !names::long_gone(held, now) {
        return None;
    }
    Some((whose, easing::seen_out_of_reach(&held.body, now)?))
}

/// Whether the presence `reading` holds of `session`, kept through
/// `machine`, names `by` as the session's starter, in whatever case,
/// as every address is compared. A row speaks for the one session it
/// is of and the one machine that carries it: another machine's is
/// that machine's word, and another session's names its own starter.
/// A row is marked as a machine's by a link with that machine alone
/// ([`End::keep_presence`]), a stub it tells of another's session
/// too, and the starter in it is one this judge kept; so the row
/// says nothing a third machine said, and what else writes one runs
/// as this store's account on this machine. The hold is not asked
/// after, since a worker says that id as it likes and the row is
/// one whichever it says.
fn names_already(reading: &Reading, session: &str, machine: &str, by: &str) -> bool {
    (reading.presences.iter())
        .filter(|presence| presence.session == session)
        .filter(|presence| presence.elsewhere.as_deref() == Some(machine))
        .filter_map(|presence| presence.body.get(mesh::STARTED_BY_AS)?.as_str())
        .any(|kept| kept.eq_ignore_ascii_case(by))
}

/// Whether `refused`, a refusal of [`Store::put_presence`], says the
/// session is another machine's to say, and is no stub that only
/// waits behind its machine's own word.
fn anothers_to_say(refused: &io::Error) -> bool {
    refused.kind() == io::ErrorKind::PermissionDenied && !store::waits_behind(refused)
}
