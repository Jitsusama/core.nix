//! A session of this machine's as a room's node judges a line
//! against it ([`super`]): what it goes by, whether it runs or
//! parked, and every name the session it says leads it goes by; and
//! who leads whom among the sessions the node holds.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};

use jiff::Timestamp;
use serde_json::Value;

use crate::node::worker::stands;
use crate::record::{Session, State};

/// The most bytes of a name a session says leads it. An address is
/// shorter and so is an id the mesh writes; a longer word, one
/// with white space in it or an empty one names no session, and
/// is kept in no key.
const LEADER_MOST: usize = 64;

/// Whether `word`, what a session says leads it, may name a
/// session.
fn may_name(word: &str) -> bool {
    !word.is_empty() && word.len() <= LEADER_MOST && !word.contains(char::is_whitespace)
}

/// A session of this machine's, as a line is judged against it.
pub(super) struct SessionJudged {
    pub(super) session: String,
    pub(super) addresses: Vec<String>,
    pub(super) groups: Vec<String>,
    /// The name it says leads it, where it says one that may be a
    /// name, and each name a session held here that goes by that
    /// one goes by: one that runs or parked on a machine in reach
    /// or, where none such goes by it, one out of reach
    /// ([`Reach`]), less each name a session in reach goes by and
    /// each it left ([`Held::left`]).
    leader: Vec<String>,
    /// Whether its process runs, in a turn or waiting for one.
    pub(super) runs: bool,
    /// Whether its last word was that it parked, not that it ended.
    pub(super) parked: bool,
    /// Its session, what it goes by, the name it says leads it and
    /// what its leader goes by, which a line is judged against
    /// once: a seat that takes up another address or names its
    /// leader anew, or whose leader this node comes to hold or to
    /// hold under another name, is judged again.
    pub(super) key: String,
}

/// What `session` goes by: each address its presence lists, and the
/// one the node reads as its own.
fn goes_by(session: &Session) -> Vec<String> {
    let said = &session.presence;
    let listed = said.get("addresses").unwrap_or(&Value::Null);
    let mut addresses = crate::forage::judged_by(&session.id, listed);
    if !addresses.contains(&session.address) {
        addresses.push(session.address.clone());
    }
    addresses
}

/// Whether `session`'s last word was that it parked, not that it
/// ended.
fn parked(session: &Session) -> bool {
    let said = &session.presence;
    said.get("state").and_then(Value::as_str) == Some("parked")
        && said.get("ended").is_none_or(Value::is_null)
}

/// The machine a node runs on, and the boot that machine names
/// where it names one: read before the node's sessions are held,
/// since a machine may start a program to say it.
pub(super) type Here<'a> = (&'a str, Option<&'a str>);

/// How surely a session a node holds still is what its presence
/// says, least first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Reach {
    /// It ended: its presence says so, also where its machine has
    /// since gone out of reach.
    Ended,
    /// Whether it still is what it says is unknown. Its machine
    /// is out of reach, so it may have ended unseen; or its last
    /// word was that it parked on this machine in a boot before
    /// this one, where both name a boot ([`stands::wrote`]): the
    /// hold it parked in went with that boot, and its node may
    /// begin its session again or may not. Either way another
    /// session may have taken its address up.
    Out,
    /// It runs or parked, on a machine in reach.
    In,
}

impl Reach {
    fn of(session: &Session, (machine, boot): Here<'_>) -> Self {
        let said = &session.presence;
        let ended = || said.get("ended").is_some_and(|ended| !ended.is_null());
        let before = || session.machine == machine && !stands::wrote(said, boot);
        match session.state {
            State::Unreachable if ended() => Self::Ended,
            State::Unreachable => Self::Out,
            State::Ended if !parked(session) => Self::Ended,
            State::Ended if before() => Self::Out,
            _ => Self::In,
        }
    }
}

impl SessionJudged {
    pub(super) fn of(session: &Session) -> Self {
        let addresses = goes_by(session);
        let groups: Vec<String> = (session.presence.get("groups"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|group| group.as_str().map(str::to_owned))
            .collect();
        let leader = session
            .orchestrated_by
            .clone()
            .filter(|name| may_name(name));
        let key = [
            session.id.as_str(),
            &addresses.join(","),
            &groups.join(","),
            leader.as_deref().unwrap_or_default(),
        ]
        .join(" ");
        Self {
            key,
            session: session.id.clone(),
            addresses,
            groups,
            leader: leader.into_iter().collect(),
            runs: matches!(session.state, State::Busy | State::Idle),
            parked: parked(session),
        }
    }

    pub(super) fn goes_by(&self, address: &str) -> bool {
        (self.addresses.iter()).any(|own| own.eq_ignore_ascii_case(address))
    }

    /// Whether it says the session that sends as `from` leads it:
    /// its own word, so it opens no seat but itself. It names its
    /// leader by one name, and that is `from`, in any case, or
    /// another name of one session held here, one that runs or
    /// parked, that goes by both.
    pub(super) fn asks(&self, from: &str) -> bool {
        (self.leader.iter()).any(|name| name.eq_ignore_ascii_case(from))
    }

    /// Takes each name of each of `names` that holds the one this
    /// seat says leads it as its leader's too, and marks its key by
    /// them all: of those that hold it, only the ones in nearest
    /// reach, so a session out of reach lends a name only where
    /// none in reach goes by the one the seat says. And no name a
    /// nearer session goes by: the farther one may have left it to
    /// that one, which the seat never said leads it.
    fn led_by(&mut self, names: &[(Reach, Vec<String>)]) {
        let Some(said) = self.leader.first().cloned() else {
            return;
        };
        let its = |(_, names): &&(Reach, Vec<String>)| {
            names.iter().any(|own| own.eq_ignore_ascii_case(&said))
        };
        let nearest = names.iter().filter(its).map(|(reach, _)| *reach).max();
        let near = |(reach, _): &&(Reach, Vec<String>)| Some(*reach) == nearest;
        let taken = |name: &String| {
            let goes_by = |(reach, names): &(Reach, Vec<String>)| {
                Some(*reach) > nearest && names.iter().any(|own| own.eq_ignore_ascii_case(name))
            };
            names.iter().any(goes_by)
        };
        let more = (names.iter().filter(its).filter(near)).flat_map(|(_, names)| names);
        let more = more.filter(|name| !taken(name));
        self.leader
            .extend(more.map(|name| name.to_ascii_lowercase()));
        self.leader[1..].sort_unstable();
        self.leader.dedup();
        if self.leader.len() > 1 {
            let mut all = DefaultHasher::new();
            self.leader[1..].hash(&mut all);
            self.key = format!("{} {:x}", self.key, all.finish());
        }
    }
}

/// Who leads whom among the sessions a node holds, here or
/// elsewhere, each by its own presence's word.
pub(super) struct Leads {
    /// The name a session says leads it, or that it says none, by
    /// each address it goes by, with the rank of that word
    /// ([`Rank`]): where more than one session goes by an address,
    /// the word of highest rank, and of two of one rank that of
    /// the one read last.
    said: HashMap<String, (Rank, Option<String>)>,
}

/// How the word a session says of who leads it ranks against
/// another's that goes by the same address: by how surely the
/// session still is what it says ([`Reach`]), and then by whether
/// it names a leader, in a word that may name one ([`may_name`]).
/// One that ended leaves its address to the next, so its word is
/// below any of one that stands, also one that says none leads
/// it, and one out of reach may have ended unseen, so its word is
/// below any of one in reach; and a session that names none says
/// nothing of who leads one beside it that names one. Of two that
/// ended, alike in that, the one whose presence was written later
/// left the address last, where each says a time that reads, and
/// one that says none is below one that says one. Sessions are
/// read by id, so which of two of one rank is read last is no
/// judgement of either.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    reach: Reach,
    names: bool,
    /// When the presence of one that ended says it was written.
    ended: Option<Timestamp>,
}

/// A session a node holds, as who leads whom is read from it.
struct Held<'a> {
    session: &'a Session,
    /// Its seat, where it is one of this machine's.
    judged: Option<SessionJudged>,
    reach: Reach,
    /// What it goes by.
    names: Vec<String>,
    /// When its presence says it was written, where it says a time
    /// that reads: its own word, which its harness sets as it
    /// writes the presence anew, at each start of its process and
    /// each change of what it says, and which may stand still
    /// while it waits.
    written: Option<Timestamp>,
}

/// When the presence of each session that ended says it was
/// written, with what that session went by.
type Ends = [(Timestamp, Vec<String>)];

impl<'a> Held<'a> {
    fn of(session: &'a Session, here: Here<'_>) -> Self {
        let judged = (session.machine == here.0).then(|| SessionJudged::of(session));
        let names =
            (judged.as_ref()).map_or_else(|| goes_by(session), |judged| judged.addresses.clone());
        let written =
            (session.presence.get("at").and_then(Value::as_str)).and_then(|at| at.parse().ok());
        Self {
            session,
            judged,
            reach: Reach::of(session, here),
            names,
            written,
        }
    }

    /// Whether it has left a name it lists: it is out of reach,
    /// so it may have ended unseen, and a session that ended
    /// went by a name `same` takes for that one and says a later
    /// time than its own, so that one took the name up after it.
    /// What is the same name is the caller's to say, since a name
    /// lent is matched in any case and a word of who leads one is
    /// found letter for letter. One in reach holds
    /// each name it lists whatever an ended one says, since a
    /// session that waits may write no presence anew, so an
    /// older time of its own tells of nothing left. Where its own
    /// time does not read nothing is left, and an end that says
    /// none that reads is in no `ends`: a seat woken once for a
    /// name its leader left costs less than one left asleep on
    /// its leader's question.
    fn left(&self, ends: &Ends, same: impl Fn(&str) -> bool) -> bool {
        let later = |own: Timestamp| {
            let took = |(at, names): &(Timestamp, Vec<String>)| {
                *at > own && names.iter().any(|one| same(one))
            };
            ends.iter().any(took)
        };
        self.reach == Reach::Out && self.written.is_some_and(later)
    }
}

impl Leads {
    /// The address the session that goes by `address` says leads it.
    pub(super) fn leader_of(&self, address: &str) -> Option<&String> {
        self.said.get(address)?.1.as_ref()
    }
}

/// The seats of `machine` among `sessions`, each with what its
/// leader goes by, and who leads whom among them all. A session
/// that ended goes by no name here: one that ended while it listed
/// an address may be followed by another that takes that address
/// up, and its other names are no names of that one. What it said
/// of who leads it stands, since word of its end is judged after.
/// A park of this machine's that an earlier boot wrote is out of
/// reach in both, until its session is begun again. And a session
/// out of reach holds no name it left ([`Held::left`]): it lends
/// none such and holds none for a seat that says it, in whatever
/// letters the one that ended listed it, and says nothing of who
/// leads it where that one listed it letter for letter, since its
/// word is found by those letters. What stands under them then is
/// the word of whoever else lists them, ranked as any two are
/// ([`Rank`]): one in reach, then another out of reach that has
/// not left them, then those that ended, an older one's that names
/// a leader over a later one's that names none.
pub(super) fn read<'a>(
    sessions: impl Iterator<Item = &'a Session>,
    here: Here<'_>,
) -> (Vec<SessionJudged>, Leads) {
    let held: Vec<_> = sessions.map(|session| Held::of(session, here)).collect();
    let ended = |one: &Held<'_>| (one.reach == Reach::Ended).then_some(one.written).flatten();
    let ends: Vec<_> = (held.iter())
        .filter_map(|one| Some((ended(one)?, one.names.clone())))
        .collect();
    let (mut ours, mut said, mut names) = (Vec::new(), HashMap::new(), Vec::new());
    for one in held {
        let rank = Rank {
            reach: one.reach,
            names: one.session.orchestrated_by.as_deref().is_some_and(may_name),
            ended: ended(&one),
        };
        let says = |name: &&String| !one.left(&ends, |took| took == name.as_str());
        for led in one.names.iter().filter(says) {
            if said.get(led).is_none_or(|(kept, _)| rank >= *kept) {
                said.insert(led.clone(), (rank, one.session.orchestrated_by.clone()));
            }
        }
        let lends = |name: &&String| !one.left(&ends, |took| took.eq_ignore_ascii_case(name));
        let mut its: Vec<String> = one.names.iter().filter(lends).cloned().collect();
        ours.extend(one.judged);
        if one.reach > Reach::Ended {
            its.push(one.session.id.clone());
            names.push((one.reach, its));
        }
    }
    for judged in &mut ours {
        judged.led_by(&names);
    }
    (ours, Leads { said })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::{Reach, SessionJudged};
    use crate::node::worker::tests::presence;
    use crate::store::Presence;

    /// How surely session 0a11 still is what `said` says, to a
    /// node of skiff that names `boot` where it names one: held
    /// on `elsewhere` where that names a machine, and on skiff
    /// with no process of its own left otherwise, its machine
    /// out of reach where `far`.
    fn reach(said: Value, elsewhere: Option<&str>, far: bool, boot: Option<&str>) -> Reach {
        let held = Presence {
            session: "0a11".to_owned(),
            body: Arc::new(said),
            elsewhere: elsewhere.map(str::to_owned),
            lives: elsewhere.is_some(),
            unreachable_since: far.then_some(1),
        };
        let session = crate::mesh::session(&held, "skiff").expect("a session");
        Reach::of(&session, ("skiff", boot))
    }

    /// A presence of session 0a11 that says it parked, its owner
    /// naming `boot` where that names one.
    fn park(boot: Option<&str>) -> Value {
        let mut said = presence("0a11", "7WRKR1");
        said["state"] = json!("parked");
        if let Some(boot) = boot {
            said["owner"] = json!({"pid": 1, "bootId": boot});
        }
        said
    }

    // Our council on the change that read a park an earlier boot
    // wrote as out of reach (000124, 10 December 2026): each case
    // of such a park asks this machine its boot and returns early
    // where it names none, so on such a machine nothing held the
    // rule. It is given the boot its caller read, and reads a park
    // as out of reach only where this machine wrote it and the
    // machine and the park each name a boot, and not the same one.
    #[test]
    fn a_park_is_out_of_reach_only_where_this_machine_wrote_it_in_a_boot_before_the_one_it_names() {
        let now = Some("this-boot");
        let before = Some("an-earlier-boot");
        assert!(
            reach(park(before), None, false, now) == Reach::Out,
            "a park this machine wrote a boot ago"
        );
        for (said, elsewhere, boot, why) in [
            (park(now), None, now, "a park of this boot"),
            (park(None), None, now, "a park that names no boot"),
            (park(before), None, None, "a machine that names no boot"),
            (park(before), Some("tern"), now, "another machine's park"),
        ] {
            assert!(reach(said, elsewhere, false, boot) == Reach::In, "{why}");
        }
    }

    // The same council: a session out of reach is read as ended
    // where its presence says so and as out of reach otherwise,
    // parked before or not, and an `ended` that says nothing is no
    // word of an end.
    #[test]
    fn a_session_out_of_reach_ended_only_where_its_presence_says_when() {
        for parked in [false, true] {
            let mut said = if parked {
                park(None)
            } else {
                presence("0a11", "7WRKR1")
            };
            let far = |said: &Value| reach(said.clone(), Some("wren"), true, Some("this-boot"));
            assert!(far(&said) == Reach::Out, "none said, parked: {parked}");
            said["ended"] = Value::Null;
            assert!(far(&said) == Reach::Out, "a null, parked: {parked}");
            said["ended"] = json!("2026-11-24T07:05:00Z");
            assert!(far(&said) == Reach::Ended, "a time, parked: {parked}");
        }
    }

    /// Session 05f6 of skiff as a seat, saying `leader` leads it.
    fn led_by(leader: &str) -> SessionJudged {
        let mut said = presence("05f6", "3WRKR5");
        said["orchestratedBy"] = json!(leader);
        judged(said)
    }

    /// Session 05f6 of skiff as a seat, its presence saying `said`.
    fn judged(said: Value) -> SessionJudged {
        let presence = Presence {
            session: "05f6".to_owned(),
            body: Arc::new(said),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        SessionJudged::of(&crate::mesh::session(&presence, "skiff").expect("a session"))
    }

    // A seat goes by what its presence is judged by, as its node's
    // gate holds it (`forage::judged_by`): the first it lists and of
    // the rest those it lists last, 64 in all. Until 11 December
    // 2026 it went by the first 64, so a line for the newest of one
    // that listed more was judged against no seat.
    #[test]
    fn a_session_that_lists_more_than_are_kept_goes_by_its_first_and_its_newest() {
        let mut said = presence("05f6", "3WRKR5");
        let older = (1..=70).map(|nth| format!("PAST{nth:02}"));
        let listed: Vec<String> = std::iter::once("3WRKR5".to_owned()).chain(older).collect();
        said["addresses"] = json!(listed);

        let session = judged(said);

        for name in ["3wrkr5", "PAST08", "PAST70"] {
            assert!(session.goes_by(name), "it goes by {name}");
        }
        assert!(
            !session.goes_by("PAST07"),
            "and not by its oldest past the 64"
        );
    }

    // Our council on the change that put a seat's leader in its key
    // (000118, 10 December 2026): who leads a seat is the seat's
    // own word, which nothing cuts or shapes, and each line still
    // to be judged keeps the key of each seat it was judged
    // against. A word too long to be a name, or broken by a space,
    // names no session: it is kept in no key.
    #[test]
    fn a_word_too_long_or_broken_to_name_a_session_is_kept_in_no_sessions_key() {
        let longest = "o".repeat(64);
        for name in ["7WRKR1", longest.as_str()] {
            let key = led_by(name).key;
            assert!(key.ends_with(name), "a name is part of its key: {key}");
        }
        for word in ["o".repeat(65), "7WRKR1 and more".to_owned()] {
            let key = led_by(&word).key;
            assert!(
                !key.contains(&word),
                "a word of {} letters is kept in its key",
                word.len()
            );
        }
    }

    // Who a presence says leads its session is no part of what a
    // line is judged against: the session's key is the same with
    // that word and without it.
    #[test]
    fn a_sessions_key_says_nothing_of_who_its_presence_says_leads_it() {
        let mut said = presence("05f6", "3WRKR5");
        let plain = judged(said.clone()).key;
        said["orchestratedBy"] = json!("7WRKR1");
        assert_eq!(
            judged(said).key,
            plain,
            "a leader named is kept in no session's key"
        );
    }
}
