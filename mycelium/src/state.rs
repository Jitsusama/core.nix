//! What one node holds in memory for its clients: the sessions it knows of
//! and the latest messages, each change returned as the event a watch
//! sends.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::group::{Group, Pattern};
use crate::record::{Message, Session, State as Standing};
use crate::unanswered::{Open, Unanswered};
use crate::wire::Event;

/// How many messages the node keeps in memory, oldest let go first. The
/// mesh keeps a week of them, a few thousand, so this holds all of them
/// with room to spare.
pub const KEPT_MESSAGES: usize = 50_000;

#[cfg(test)]
thread_local! {
    /// How many sessions this thread copied whole to hand out.
    pub(crate) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The sessions and messages one node holds.
#[derive(Debug, Default)]
pub struct State {
    sessions: BTreeMap<String, Session>,
    /// How many times the sessions have been set.
    sessions_set: u64,
    /// Each shared, so a reader takes them all while the node is locked
    /// by counting each once more, and reads them once it is let go.
    messages: VecDeque<Arc<Message>>,
    message_ids: HashSet<String>,
    /// What waits among the messages, kept as each comes.
    unanswered: Unanswered,
}

impl State {
    /// Every session, by id.
    pub fn sessions(&self) -> Vec<Session> {
        #[cfg(test)]
        COPIED.set(COPIED.get() + self.sessions.len());
        self.sessions.values().cloned().collect()
    }

    /// Every session, by id, as held.
    pub fn each_session(&self) -> impl Iterator<Item = &Session> {
        self.sessions.values()
    }

    /// Every message held, in the order they were sent.
    pub fn messages(&self) -> impl Iterator<Item = &Message> {
        self.messages.iter().map(AsRef::as_ref)
    }

    /// Every message held, in the order they were sent, shared, to read
    /// once the node is let go: 50,000 take well under a millisecond, as
    /// `tests/ties.rs` measures.
    #[must_use]
    pub fn shared_messages(&self) -> Vec<Arc<Message>> {
        self.messages.iter().cloned().collect()
    }

    /// What each session says it works on, by its address, for those that
    /// say: a session on `machine` before one of the same address
    /// elsewhere, as a cell there is the one murmuring there.
    pub fn purposes(&self, machine: &str) -> HashMap<String, String> {
        let mut purposes = HashMap::new();
        let (here, elsewhere): (Vec<&Session>, Vec<&Session>) = self
            .sessions
            .values()
            .partition(|session| session.machine == machine);
        for session in elsewhere.into_iter().chain(here) {
            if let Some(working_on) = &session.working_on {
                purposes.insert(session.address.clone(), working_on.clone());
            }
        }
        purposes
    }

    /// Takes `sessions` as every session there is, returning an event for
    /// each that changed, came or went. Of two that claim one id, one is
    /// held by rule ([`one_each`]), as on no machine of theirs.
    pub fn set_sessions(&mut self, sessions: Vec<Session>) -> Vec<Event> {
        self.set_sessions_on(None, sessions)
    }

    /// Takes `sessions` as every session there is, as
    /// [`Self::set_sessions`] does, on `here`, the machine the node runs
    /// on: of two living claimants of one id, the one here is held.
    pub fn set_sessions_here(&mut self, here: &str, sessions: Vec<Session>) -> Vec<Event> {
        self.set_sessions_on(Some(here), sessions)
    }

    /// Takes `sessions` as every session there is, each id's claimants
    /// taken apart first, so the one held is always the one the rule
    /// holds and a judgement of the same claimants moves nothing.
    fn set_sessions_on(&mut self, here: Option<&str>, sessions: Vec<Session>) -> Vec<Event> {
        let sessions = one_each(here, sessions);
        let ids: HashSet<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
        let gone = self.gone(|id| ids.contains(id));
        self.settle(gone, sessions)
    }

    /// Takes `moved` as every session that changed or came since the
    /// sessions were last set, and each held whose id `stands` does not
    /// say as one that went: an event for each that changed, came or
    /// went, as [`Self::set_sessions`] gives them for every session
    /// there is. Its caller holds that each session it does not give
    /// stands as the last set left it ([`Self::sessions_set`]).
    pub fn set_moved(&mut self, stands: impl Fn(&str) -> bool, moved: Vec<Session>) -> Vec<Event> {
        let gone = self.gone(stands);
        self.settle(gone, moved)
    }

    /// How many times the sessions have been set, so whoever keeps what
    /// it set them from knows whether they are still as it left them.
    #[must_use]
    pub fn sessions_set(&self) -> u64 {
        self.sessions_set
    }

    /// The ids of the sessions held that `stands` does not say.
    fn gone(&self, stands: impl Fn(&str) -> bool) -> Vec<String> {
        let held = self.sessions.keys();
        held.filter(|id| !stands(id)).cloned().collect()
    }

    /// Forgets the sessions `gone` and takes each of `sessions` that is
    /// not held as it is, with an event for each.
    fn settle(&mut self, gone: Vec<String>, sessions: Vec<Session>) -> Vec<Event> {
        self.sessions_set += 1;
        let mut events = Vec::new();
        for id in gone {
            self.sessions.remove(&id);
            events.push(Event::SessionForgotten { id });
        }
        for session in sessions {
            if self.sessions.get(&session.id) != Some(&session) {
                self.sessions.insert(session.id.clone(), session.clone());
                events.push(Event::SessionChanged {
                    session: Box::new(session),
                });
            }
        }
        events
    }

    /// Keeps `message` unless it is already held, returning it if it is new,
    /// its time said in [one form](in_one_form). Messages are kept in the
    /// order they were sent, however late one arrives, as one caught up
    /// over a link does.
    pub fn add_message(&mut self, message: Message) -> Option<Message> {
        if !self.message_ids.insert(message.id.clone()) {
            return None;
        }
        let message = in_one_form(message, jiff::Timestamp::now());
        let at = self
            .messages
            .partition_point(|held| sent_first(held, &message));
        self.messages.insert(at, Arc::new(message.clone()));
        self.unanswered
            .add(&message, jiff::Timestamp::now().as_millisecond());
        while self.messages.len() > KEPT_MESSAGES {
            if let Some(gone) = self.messages.pop_front() {
                self.message_ids.remove(&gone.id);
            }
        }
        Some(message)
    }

    /// The questions waiting and holds standing among the messages held,
    /// as `now` stands, oldest first, a peer going by every address
    /// `aliases` gives it.
    pub fn unanswered(&self, aliases: impl Fn(&str) -> Vec<String>, now: i64) -> Vec<Open> {
        self.unanswered.open(aliases, now)
    }

    /// Whether the message `id` is held.
    #[must_use]
    pub fn holds_message(&self, id: &str) -> bool {
        self.message_ids.contains(id)
    }

    /// Keeps many messages at once, as when a node first reads its store.
    pub fn add_messages(&mut self, messages: Vec<Message>) {
        let heard = jiff::Timestamp::now();
        let mut messages: Vec<Message> = messages
            .into_iter()
            .map(|message| in_one_form(message, heard))
            .collect();
        messages.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
        for message in messages {
            self.add_message(message);
        }
    }

    /// The latest `limit` messages to the groups `groups` hears, oldest
    /// first.
    pub fn recent(&self, groups: &Pattern, limit: usize) -> Vec<Message> {
        self.recent_where(groups, limit, |_| true)
    }

    /// The latest `limit` messages to the groups `groups` hears that
    /// `keeps` keeps, oldest first: one it doesn't keep is passed over
    /// before any is counted, so as many as were asked for are found
    /// where the node holds them.
    pub fn recent_where(
        &self,
        groups: &Pattern,
        limit: usize,
        keeps: impl Fn(&Message) -> bool,
    ) -> Vec<Message> {
        let mut found: Vec<Message> = self
            .messages
            .iter()
            .rev()
            .filter(|message| message.groups.iter().any(|group| groups.matches(group)))
            .filter(|message| keeps(message))
            .take(limit)
            .map(|message| Message::clone(message))
            .collect();
        found.reverse();
        found
    }

    /// The latest `each` messages of every group, oldest first: what each
    /// conversation was saying lately, however quiet the others are. A
    /// message to several groups is among them while it is among the
    /// latest of any. Each is the one held, shared and not copied, so
    /// one handed out twice is known for the same without being read.
    #[must_use]
    pub fn latest_by_group(&self, each: usize) -> Vec<Arc<Message>> {
        let mut counted: HashMap<&Group, usize> = HashMap::new();
        let mut found: Vec<Arc<Message>> = self
            .messages
            .iter()
            .rev()
            .filter(|message| {
                let mut latest = false;
                for group in &message.groups {
                    let count = counted.entry(group).or_default();
                    latest |= *count < each;
                    *count += 1;
                }
                latest
            })
            .map(Arc::clone)
            .collect();
        found.reverse();
        found
    }
}

/// `message` with its time said in UTC to the millisecond, as
/// `2026-11-16T17:00:00.000Z`, so the order of the times held is the
/// order of their words: one written with an offset, or more finely,
/// would otherwise sort apart from when it was sent. A time that is no
/// time is when it was `heard`, which it then stays.
fn in_one_form(mut message: Message, heard: jiff::Timestamp) -> Message {
    let sent = message.at.parse::<jiff::Timestamp>().unwrap_or(heard);
    message.at = format!("{sent:.3}");
    message
}

/// Whether `held` was sent before `message`, by time and then by id.
fn sent_first(held: &Message, message: &Message) -> bool {
    (&held.at, &held.id) < (&message.at, &message.id)
}

/// Whether `session` runs, busy or idle, and its presence doesn't say
/// it parked: what makes it one of a quest's double, and what holds it
/// over another claimant of its id that doesn't.
#[must_use]
pub fn lives(session: &Session) -> bool {
    matches!(session.state, Standing::Busy | Standing::Idle)
        && session.presence["state"] != "parked"
}

/// `sessions` with one of each id, where the first of it was in their
/// order, each the claimant the rule holds: a living one over one that
/// isn't; of two living, the one on `here`; else the least by machine;
/// else the one whose presence says it was written last, one whose `at`
/// reads as no time after any that does; and of two alike in all of
/// that, the later given, as the store lists them, whichever moved. A
/// lead's word of 9 December 2026: a parked leaving record must never
/// stand over the living one elsewhere.
fn one_each(here: Option<&str>, sessions: Vec<Session>) -> Vec<Session> {
    let rank = |session: &Session| {
        (
            !lives(session),
            here != Some(session.machine.as_str()),
            session.machine.clone(),
            std::cmp::Reverse(session.at.parse::<jiff::Timestamp>().ok()),
        )
    };
    let mut each: Vec<Session> = Vec::with_capacity(sessions.len());
    let mut at: HashMap<String, usize> = HashMap::with_capacity(sessions.len());
    for session in sessions {
        match at.get(&session.id) {
            Some(&kept) if rank(&session) <= rank(&each[kept]) => each[kept] = session,
            Some(_) => {}
            None => {
                at.insert(session.id.clone(), each.len());
                each.push(session);
            }
        }
    }
    each
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::Group;
    use crate::record::State as Standing;

    /// Times a second apart, the first at index one.
    const AT: [&str; 5] = [
        "2026-10-26T20:00:00Z",
        "2026-10-26T20:00:01Z",
        "2026-10-26T20:00:02Z",
        "2026-10-26T20:00:03Z",
        "2026-10-26T20:00:04Z",
    ];

    fn message(id: &str, at: &str, group: &str) -> Message {
        Message {
            id: id.to_owned(),
            at: at.to_owned(),
            from: "4UHC5Q".to_owned(),
            groups: vec![Group::new(group).expect("the test names a valid group")],
            intent: None,
            text: format!("message {id}"),
            re: None,
            supersedes: None,
            from_realm: None,
            for_realm: None,
            ends_hold: false,
            pid: None,
            hosted: false,
            invite: None,
            rest: serde_json::Map::new(),
        }
    }

    fn session(id: &str, state: Standing) -> Session {
        Session {
            id: id.to_owned(),
            address: id.to_uppercase(),
            machine: "skiff".to_owned(),
            title: None,
            working_on: None,
            groups: Vec::new(),
            state,
            step: None,
            since: None,
            orchestrated_by: None,
            quest: None,
            wants: None,
            landings: Vec::new(),
            doing: None,
            mission: None,
            events: Vec::new(),
            window: None,
            held: None,
            started_by: None,
            owner: None,
            starter_quest: None,
            made_by: None,
            asked_by: None,
            returning: None,
            held_before: Vec::new(),
            joined: None,
            unjoined_since: None,
            attach: None,
            host: None,
            conversation: None,
            twice: Vec::new(),
            at: "2026-10-26T20:00:00Z".to_owned(),
            presence: serde_json::Value::Null.into(),
        }
    }

    #[test]
    fn a_purpose_is_what_a_session_says_it_works_on_here_first() {
        let mut state = State::default();
        let working = |id: &str, machine: &str, on: Option<&str>| Session {
            address: "KP0L6A".to_owned(),
            machine: machine.to_owned(),
            working_on: on.map(str::to_owned),
            ..session(id, Standing::Idle)
        };
        state.set_sessions(vec![
            working("a", "skiff", Some("the murmur kind")),
            working("b", "kestrel", Some("the tide")),
            working("c", "skiff", None),
        ]);
        assert_eq!(
            state.purposes("skiff"),
            HashMap::from([("KP0L6A".to_owned(), "the murmur kind".to_owned())]),
            "the session here says it, and one saying nothing says no other"
        );
    }

    #[test]
    fn a_message_is_kept_once() {
        let mut state = State::default();
        assert!(
            state.add_message(message("a", AT[1], "quest.x")).is_some(),
            "a new message is kept"
        );
        assert!(
            state.add_message(message("a", AT[1], "quest.x")).is_none(),
            "a repeat is dropped"
        );
        assert_eq!(state.recent(&Pattern::everything(), 10).len(), 1);
    }

    #[test]
    fn each_groups_latest_are_kept_however_quiet_the_others() {
        let mut state = State::default();
        state.add_messages(vec![
            message("a1", AT[1], "quest.a"),
            message("b1", AT[2], "quest.b"),
            message("b2", AT[3], "quest.b"),
            message("b3", AT[4], "quest.b"),
        ]);
        let ids: Vec<String> = state
            .latest_by_group(2)
            .into_iter()
            .map(|message| message.id.clone())
            .collect();
        assert_eq!(
            ids,
            ["a1", "b2", "b3"],
            "a quiet group's last message stays beside a busy one's latest two, oldest first"
        );
    }

    #[test]
    fn the_latest_handed_out_are_the_ones_held_and_no_copies() {
        let mut state = State::default();
        state.add_messages(vec![
            message("a1", AT[1], "quest.a"),
            message("b1", AT[2], "quest.b"),
        ]);
        let once = state.latest_by_group(2);
        let again = state.latest_by_group(2);
        assert_eq!(once.len(), 2, "both are among the latest");
        assert!(
            once.iter()
                .zip(&again)
                .all(|(one, same)| Arc::ptr_eq(one, same)),
            "asked twice, each is the very message held, which a keeper knows without reading it"
        );
    }

    #[test]
    fn recent_messages_come_oldest_first_from_the_groups_asked_for() {
        let mut state = State::default();
        state.add_messages(vec![
            message("c", AT[3], "quest.x"),
            message("a", AT[1], "quest.x"),
            message("b", AT[2], "peer.y"),
            message("d", AT[4], "quest.x"),
        ]);
        let quests = Pattern::new("quest.*").expect("the test names a valid pattern");
        let ids: Vec<String> = state.recent(&quests, 2).into_iter().map(|m| m.id).collect();
        assert_eq!(ids, ["c", "d"]);
    }

    #[test]
    fn a_message_arriving_late_takes_its_place_by_when_it_was_sent() {
        let mut state = State::default();
        state.add_message(message("b", "2026-10-26T20:00:02Z", "quest.x"));
        state.add_message(message("c", "2026-10-26T20:00:03Z", "quest.x"));
        state.add_message(message("a", "2026-10-26T20:00:01Z", "quest.x"));
        let ids: Vec<String> = state
            .recent(&Pattern::everything(), 2)
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, ["b", "c"], "the latest two, not the last to arrive");
    }

    #[test]
    fn each_time_is_held_in_one_form_so_its_words_sort_as_it_was_sent() {
        let mut state = State::default();
        state.add_messages(vec![
            message("a", "2026-10-26T20:00:00.5Z", "quest.x"),
            message("b", "2026-10-26T15:00:01-05:00", "quest.x"),
        ]);
        let heard = state
            .add_message(message("c", "no time", "quest.x"))
            .expect("a new message");
        let held: Vec<(&str, &str)> = state
            .messages()
            .map(|message| (message.id.as_str(), message.at.as_str()))
            .collect();
        assert_eq!(
            held[..2],
            [
                ("a", "2026-10-26T20:00:00.500Z"),
                ("b", "2026-10-26T20:00:01.000Z")
            ],
            "in UTC to the millisecond, in the order they were sent"
        );
        let at: jiff::Timestamp = heard.at.parse().expect("no time is when it was heard");
        let ago = jiff::Timestamp::now().as_millisecond() - at.as_millisecond();
        assert!((0..60_000).contains(&ago), "heard {ago} ms ago");
        assert_eq!(held[2], ("c", heard.at.as_str()), "held as it was told");
    }

    #[test]
    fn only_what_changed_among_sessions_is_sent() {
        let mut state = State::default();
        assert_eq!(
            state.set_sessions(vec![session("a", Standing::Idle)]).len(),
            1
        );
        assert!(
            state
                .set_sessions(vec![session("a", Standing::Idle)])
                .is_empty(),
            "nothing changed"
        );
        assert_eq!(
            state.set_sessions(vec![session("b", Standing::Busy)]),
            [
                Event::SessionForgotten { id: "a".to_owned() },
                Event::SessionChanged {
                    session: Box::new(session("b", Standing::Busy))
                },
            ]
        );
    }

    // A judgement that gives only the sessions that moved is told as
    // one that gives every session is: an event for each that went,
    // then one for each given that changed or came, in the order they
    // are given, and none for one that stands, whether it is not
    // given or is given saying what it said, as a presence read as
    // another body that says the same is. They are given here out of
    // the order of their ids, the one that came before the one that
    // changed, so a state that told them by id would tell another
    // order than the one held.
    #[test]
    fn the_sessions_that_moved_alone_are_told_as_every_session_given_is() {
        let idle = |id: &str| session(id, Standing::Idle);
        let mut whole = State::default();
        let mut moved = State::default();
        whole.set_sessions(vec![idle("a"), idle("b"), idle("c"), idle("e")]);
        moved.set_sessions(vec![idle("a"), idle("b"), idle("c"), idle("e")]);

        // One changes, one goes and one comes; two stand, one of them
        // given as moved though it says what it said.
        let busy = session("b", Standing::Busy);
        let given = vec![idle("e"), idle("d"), busy.clone(), idle("a")];
        let by_whole = whole.set_sessions(given);
        let came = vec![idle("d"), busy.clone(), idle("a")];
        let by_moved = moved.set_moved(|id| id != "c", came);
        let changed = |session: Session| Event::SessionChanged {
            session: Box::new(session),
        };
        assert_eq!(
            by_moved,
            [
                Event::SessionForgotten { id: "c".to_owned() },
                changed(idle("d")),
                changed(busy),
            ],
            "the one gone, then the one come and the one changed as they were given"
        );
        assert_eq!(by_moved, by_whole, "told as when every session is given");
        assert_eq!(moved.sessions(), whole.sessions(), "and held the same");
        assert_eq!(
            (moved.sessions_set(), whole.sessions_set()),
            (2, 2),
            "each counted as a setting of the sessions"
        );
        let stood = moved.set_moved(|_| true, Vec::new());
        assert!(stood.is_empty(), "and nothing is told where none moved");
    }

    /// A session of `id` on `machine` as `state` says it stands.
    fn claimant(id: &str, machine: &str, state: Standing) -> Session {
        Session {
            machine: machine.to_owned(),
            ..session(id, state)
        }
    }

    /// Which machine's claimant of `id` `state` holds.
    fn held_on(state: &State, id: &str) -> Option<String> {
        (state.each_session())
            .find(|session| session.id == id)
            .map(|session| session.machine.clone())
    }

    #[test]
    fn two_sessions_of_one_id_judged_again_as_they_were_say_nothing() {
        // A lead's word of 9 December 2026: each judgement while both
        // stood wrote each over the other, so a watch was told of the
        // session twice every judgement though nothing had moved.
        let mut state = State::default();
        let both = || {
            vec![
                claimant("a", "kestrel", Standing::Busy),
                claimant("a", "skiff", Standing::Idle),
            ]
        };
        state.set_sessions(both());
        assert_eq!(
            state.set_sessions(both()),
            Vec::new(),
            "the same two judged again move nothing"
        );
    }

    #[test]
    fn of_two_sessions_of_one_id_the_living_one_is_held_whichever_comes_first() {
        let parked = Session {
            presence: serde_json::json!({"state": "parked"}).into(),
            ..claimant("a", "kestrel", Standing::Idle)
        };
        for (gone, how) in [
            (claimant("a", "kestrel", Standing::Ended), "ended"),
            (parked, "parked"),
        ] {
            let living = claimant("a", "skiff", Standing::Busy);
            for given in [
                vec![living.clone(), gone.clone()],
                vec![gone.clone(), living.clone()],
            ] {
                let mut state = State::default();
                state.set_sessions(given);
                assert_eq!(
                    held_on(&state, "a").as_deref(),
                    Some("skiff"),
                    "the living one stands over one {how} on kestrel"
                );
            }
        }
    }

    #[test]
    fn of_two_living_sessions_of_one_id_on_one_machine_the_later_said_is_held() {
        let stamped = |at: &str| Session {
            at: at.to_owned(),
            ..claimant("a", "kestrel", Standing::Idle)
        };
        let (earlier, later, unread) = (
            stamped("2026-12-09T17:00:00Z"),
            stamped("2026-12-09T17:00:05Z"),
            stamped("not a time"),
        );
        for (one, other, held) in [
            (&earlier, &later, &later.at),
            (&unread, &earlier, &earlier.at),
        ] {
            for given in [
                vec![one.clone(), other.clone()],
                vec![other.clone(), one.clone()],
            ] {
                let mut state = State::default();
                state.set_sessions(given);
                let at = (state.each_session())
                    .find(|session| session.id == "a")
                    .map(|session| session.at.clone());
                assert_eq!(
                    at.as_ref(),
                    Some(held),
                    "the one said last stands, and one whose stamp reads as no time stands under any"
                );
            }
        }
    }

    #[test]
    fn of_two_living_sessions_of_one_id_the_least_by_machine_is_held_whichever_comes_first() {
        let (kestrel, skiff) = (
            claimant("a", "kestrel", Standing::Idle),
            claimant("a", "skiff", Standing::Busy),
        );
        for given in [
            vec![kestrel.clone(), skiff.clone()],
            vec![skiff.clone(), kestrel.clone()],
        ] {
            let mut state = State::default();
            state.set_sessions(given);
            assert_eq!(
                held_on(&state, "a").as_deref(),
                Some("kestrel"),
                "the least by machine, by rule and not by order"
            );
        }
    }

    #[test]
    fn the_claimant_held_is_told_where_the_first_of_its_id_was_given() {
        // A test lead's row of 10 December 2026: the one held of an id
        // takes the place its first claimant had in the order given,
        // not its own, so what a watch is told keeps that order.
        let mut state = State::default();
        let told = state.set_sessions(vec![
            claimant("a", "kestrel", Standing::Ended),
            claimant("b", "tern", Standing::Busy),
            claimant("a", "skiff", Standing::Busy),
        ]);
        let told: Vec<(&str, &str)> = (told.iter())
            .filter_map(|event| match event {
                Event::SessionChanged { session } => {
                    Some((session.id.as_str(), session.machine.as_str()))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            told,
            [("a", "skiff"), ("b", "tern")],
            "skiff's a, held, is told first, where kestrel's a was given"
        );
    }

    #[test]
    fn the_held_middle_one_of_three_claimants_alone_is_told_in_the_first_ones_place() {
        // A test lead's row of 10 December 2026: with the one held
        // given between two that aren't, neither the first nor the
        // last takes its place, and nothing else is told beside.
        let mut state = State::default();
        let skiff = claimant("a", "skiff", Standing::Busy);
        let tern = claimant("b", "tern", Standing::Busy);
        let told = state.set_sessions(vec![
            claimant("a", "kestrel", Standing::Ended),
            tern.clone(),
            skiff.clone(),
            claimant("a", "wren", Standing::Ended),
        ]);
        let changed = |session: Session| Event::SessionChanged {
            session: Box::new(session),
        };
        assert_eq!(
            told,
            [changed(skiff), changed(tern)],
            "skiff's a alone, where kestrel's a was given, then tern's b"
        );
    }

    #[test]
    fn the_held_last_one_of_three_claimants_alone_is_told_in_the_first_ones_place() {
        // A test lead's row of 10 December 2026: with the one held
        // given last of three, after one that isn't, it still takes
        // the first one's place, and nothing else is told beside.
        let mut state = State::default();
        let skiff = claimant("a", "skiff", Standing::Busy);
        let tern = claimant("b", "tern", Standing::Busy);
        let told = state.set_sessions(vec![
            claimant("a", "kestrel", Standing::Ended),
            tern.clone(),
            claimant("a", "wren", Standing::Ended),
            skiff.clone(),
        ]);
        let changed = |session: Session| Event::SessionChanged {
            session: Box::new(session),
        };
        assert_eq!(
            told,
            [changed(skiff), changed(tern)],
            "skiff's a alone, where kestrel's a was given, then tern's b"
        );
    }

    #[test]
    fn the_claimant_held_here_is_told_where_the_first_of_its_id_was_given() {
        // A test lead's row of 10 December 2026: where both live and
        // the one held is held for being here, it too takes the place
        // its first claimant had in the order given.
        let mut state = State::default();
        let skiff = claimant("a", "skiff", Standing::Busy);
        let tern = claimant("b", "tern", Standing::Busy);
        let told = state.set_sessions_here(
            "skiff",
            vec![
                claimant("a", "kestrel", Standing::Busy),
                tern.clone(),
                skiff.clone(),
            ],
        );
        let changed = |session: Session| Event::SessionChanged {
            session: Box::new(session),
        };
        assert_eq!(
            told,
            [changed(skiff), changed(tern)],
            "skiff's a, held here, where kestrel's a was given, then tern's b"
        );
    }
}
