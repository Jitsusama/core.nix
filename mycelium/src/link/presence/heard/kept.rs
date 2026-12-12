//! The keeping of a presence the other end sent: what a worker's
//! lists that counts, whether the starter it says is kept, the
//! keeping itself, and the sessions held here that the other end's
//! word says live there too.

use crate::link::before::Before;
use crate::link::presence::heard::moving::MOVES_WITHIN;
use crate::link::{End, Frame, UNCOUNTED_SHOWN, cut, id_said, now, usable};
use crate::listed::Why;
use crate::store::Store;
use crate::{listed, store};
use serde_json::Value;
use std::io;

impl<S: Store> End<S> {
    /// Keeps the presence the other end sent of `session`, with the leases
    /// it holds and the id the link holds it by, unless it is one more
    /// than a worker keeps of another worker's ([`Self::past_few`]).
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
        let body = self.stamped(body, held, started_by, before);
        let put = self.keep_presence(session, body, leases);
        (self.refusals).room_for(session, |told| self.unkept.contains_key(told));
        if self.refusals.first(session, &put) {
            self.kept(session, put);
        } else if put.is_err_and(|error| !store::waits_behind(&error)) {
            self.refusals.unsaid(&self.other);
        }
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

    /// The starter `by` the other end said of its hold `held`, where
    /// this end keeps it. A worker's node is whoever runs on the
    /// machine lent, so its word is no book's: it is kept only of an
    /// address this machine's rows show on no machine but that one
    /// ([`usable::Known::shown_off`]). So a worker speaks for its own
    /// sessions, and for a cell nothing here has heard of yet, and
    /// never names a session of this machine's or of another's, which
    /// would be told of a lane it never started. Until 11 December
    /// 2026 none of a worker's word was kept, and a lane one of its
    /// sessions sprouted read here as started by nobody. One not kept
    /// is said once while the link stands, with the address. It is
    /// judged as the presence is heard and not again until the other
    /// end says that presence anew, so a starter kept while no row
    /// showed its address stays after another machine comes to show
    /// it. The rows are read only for a worker's word of a hold that
    /// is an address, since each presence kept moves them and the
    /// next ask reads them anew.
    pub(in crate::link) fn starter_kept(&mut self, by: String, held: &str) -> Option<String> {
        if !self.hears_a_worker() {
            return Some(by);
        }
        let known = usable::known(&self.store.reading(), now());
        if !known.shown_off(&by, &self.other) {
            return Some(by);
        }
        let before = self.starters_unkept;
        self.starters_unkept = before.saturating_add(1);
        if before == 0 {
            said!(
                "{other} says {by} started {} there, and this machine's rows show that \
                 address on another machine than {other}, so its word of who started it \
                 is not kept: a lent machine's node speaks for its own sessions alone; \
                 said once while this link stands",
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
    /// the session unseen here.
    pub(in crate::link) fn keep_presence(
        &mut self,
        session: &str,
        body: Value,
        leases: Option<Vec<Value>>,
    ) -> io::Result<()> {
        let put = self.store.put_presence(session, &self.other, &body);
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
            Err(_) => {
                self.refused_since.kept(session);
                self.unkept.remove(session);
            }
        }
        put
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
