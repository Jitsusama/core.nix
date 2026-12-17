//! Whether the far end of a link can use a message, judged by where the
//! peers it names live: a link sends a message only where an addressee
//! or a member of a group it is sent to lives, where it answers a message
//! from there, or where its addressing can't be judged. An answer also
//! goes where one sent to the address that signed it would, to a far
//! end this one reached as a worker ([`Lives::following`]): a session moved to a
//! worker is sent what was said to it, and without what it answered
//! it is counted there as owing each answer. It goes so only while
//! no session on another machine holds that address, as a name is
//! held against a worker's word: what such a one answers is its own.
//! Over a link not a
//! worker's a message is held back only when every peer it names is known
//! to live elsewhere, so one for a peer no presence names goes there, as
//! it did before.
//!
//! A worker keeps only its own sessions' messages and passes none on, so
//! over a link to one a group is judged, and a message for a peer no
//! presence names, by its address, is held back until a session the
//! worker sends says it is reached by that address: one its presence
//! is judged by, 64 at most of those it lists that are spelled as an
//! address (the first, and of the rest those said last), its own
//! address where it lists it at all, or its own id. What the
//! session said counts ([`Reached`]),
//! whatever this end kept of it, since a worker's presence may be kept
//! without a name another session holds, held back to be judged, or not
//! taken at all, and its session hears its address on its machine all
//! the same. One for a group no presence names still goes, since a
//! session may hear a group its presence doesn't name. A peer's own
//! group, or one under it, is the exception: no session of a worker's
//! may list one, so none is ever named there, and a message for one
//! is judged as one for that peer's address is. Sent to every
//! worker, a message for such a peer was of use to none: each time a
//! peer ended, or its presence was gone for a moment, every room was
//! sent its last hour of messages. Presences cross a single
//! link, so any other far end may pass a message on to members this end
//! never heard of, as a node does for the machines linked only to it; a
//! message for a group always goes there. An address is judged over
//! every link, since a peer known at all is known on a direct link.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::Value;

use super::presence::heard::names::{long_gone, names_lapse};
use super::stubs;
use crate::forage;
use crate::mesh::within;
use crate::store::{Presence, Reading};

/// The addresses and groups of some machine's sessions, as presences name
/// them: addresses upper case and groups as the mesh reads them
/// ([`group_written`]), as targets are matched.
#[derive(Debug, Default)]
struct Members {
    addresses: HashSet<String>,
    groups: HashSet<String>,
}

/// The addresses a session a link's far end sent says messages reach it
/// by: those its presence is judged by, its own id, and the address it
/// always has where it lists it, upper case, as it said them, before
/// this end judged what it keeps of that presence.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Reached(HashSet<String>);

impl Reached {
    /// What `session`, whose presence says `body`, says it is reached
    /// by: its own id, and the addresses its presence is judged by
    /// ([`forage::judged_by`]), those spelled as an address and 64 of
    /// them at most: the first, its own, and of the rest those said
    /// last. A link holds this for each of a
    /// worker's sessions for as long as it lives, and a presence lists
    /// as many names as its frame holds, so read whole a worker could
    /// park a frame's worth for each; and a name past those judged is
    /// named in no refusal and kept in no presence, so it counts for
    /// nothing here either, and routing reads the one list judging
    /// does. The address it always has ([`super::sessions_own`]) is
    /// counted wherever its presence lists it, spelled as an address
    /// or not; one that doesn't list it isn't reached by it.
    #[must_use]
    pub fn said(session: &str, body: &Value) -> Self {
        let all = body.get("addresses").unwrap_or(&Value::Null);
        let listed = forage::judged_by(session, all);
        let own = super::sessions_own(session);
        let lists_own = all.as_array().is_some_and(|all| {
            (all.iter().filter_map(Value::as_str)).any(|one| one.eq_ignore_ascii_case(&own))
        });
        Self(
            std::iter::once(session)
                .chain(lists_own.then_some(own.as_str()))
                .chain(listed.iter().map(String::as_str))
                .map(str::to_ascii_uppercase)
                .collect(),
        )
    }
}

impl Members {
    /// Adds the addresses and groups `body`, a presence's, names. An
    /// address's case is folded as ASCII alone, as names are compared
    /// everywhere else, so no spelling folds by Unicode into another
    /// session's address.
    fn add(&mut self, body: &Value) {
        self.addresses.extend(addresses_of(body));
        self.groups.extend(names(body, "groups").map(group_written));
    }

    /// Whether `target`, a message's, names one of these.
    fn named(&self, target: &Target) -> bool {
        match target {
            Target::Address(address) => self.addresses.contains(address),
            Target::Group(group) => self.groups.iter().any(|member| within(member, group)),
        }
    }
}

/// The words `body`, a presence's, lists as its `field`.
fn names<'a>(body: &'a Value, field: &str) -> impl Iterator<Item = &'a str> {
    body.get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

/// The addresses `body`, a presence's, names, upper case as they are
/// matched ([`Members::add`]).
fn addresses_of(body: &Value) -> impl Iterator<Item = String> + '_ {
    names(body, "addresses").map(str::to_ascii_uppercase)
}

/// A group `said` in a presence or as a message's target, as it is
/// matched: lower case, with `/` between its parts. The mesh reads
/// `.` and `/` alike there and writes a group in lower case as
/// Unicode lower-cases it, which is no case folding
/// ([`crate::mesh::group_for`]), and a worker's socket keeps the
/// groups a session lists as the mesh writes them, so one spelled
/// either way is the same group here as it is there. Unlike an
/// address, a group is no session's alone: listing one is how a
/// session joins it, so a spelling that folds into it takes nothing
/// a plain one wouldn't.
///
/// It is one rule for every word, a group to the mesh or not, and a
/// peer's own spelled as a group among them, which over a link not a
/// worker's is matched as any group is and never by the address it
/// names; a worker's link judges it by that address
/// ([`Target::peers_own`]). So two words that
/// matched by their letters in lower case, as every group once was
/// matched, still do: alike, one under the other, or a quest down
/// another's chain ([`within`]). The quest groups a worker's stub is
/// cut by are read so too ([`super::interest`]).
///
/// Each `.` is made a `/` before the case is lowered, and the order
/// holds the two spellings alike: Unicode lower-cases a capital
/// sigma by what follows it, and reads past a `.` to the next
/// letter but not past a `/`, so lowered first the one word spelled
/// both ways would come out as two.
pub(super) fn group_written(said: &str) -> String {
    said.replace('.', "/").to_lowercase()
}

/// What a message is sent to, where it can be judged.
#[derive(Debug)]
enum Target {
    /// A peer, by its address, upper case.
    Address(String),
    /// A group, as it is matched ([`group_written`]).
    Group(String),
}

impl Target {
    /// The target `to` names, or none where it can't be judged.
    fn of(to: &Value) -> Option<Self> {
        let to = to.as_str()?;
        if to.len() <= 1 {
            return None;
        }
        if let Some(address) = to.strip_prefix('@') {
            Some(Self::Address(address.to_ascii_uppercase()))
        } else if to.starts_with('#') {
            Some(Self::Group(group_written(to)))
        } else {
            None
        }
    }

    /// The address of the peer whose own group this is, or is under,
    /// upper case, which a link to a worker judges it by. A worker's
    /// session may list no such group, at its own node's socket or as
    /// this end keeps its presence, so none is ever named there; left
    /// a group it was known nowhere and went to every worker at once,
    /// as a message for a peer no presence names did. The mesh sends
    /// a peer what is sent to its own group, so it goes only where a
    /// session of the worker's is that peer. The group of every peer,
    /// named alone, is no one peer's and has none.
    fn peers_own(&self) -> Option<String> {
        let Self::Group(group) = self else {
            return None;
        };
        let under = group.strip_prefix("#peer/")?;
        let (peer, _) = under.split_once('/').unwrap_or((under, ""));
        (!peer.is_empty()).then(|| peer.to_ascii_uppercase())
    }
}

/// The most peers and groups a link keeps of a message it holds back
/// ([`Aim::of`]).
const MOST_AIMED: usize = 64;

/// The most bytes of names a link keeps of a message it holds back.
const MOST_AIMED_BYTES: usize = 4096;

/// The longest sender a link keeps, in bytes, of an answered message
/// or of an answer itself: one longer is no address a session lists.
/// An answered message's is then looked for again each minute rather
/// than kept; an answer's own is not kept at all, so such an answer
/// follows no sender.
const MOST_FROM: usize = 64;

/// What a link counts for each name it keeps beside the name's own
/// bytes, toward the most it keeps of them all ([`Aim::weight`]).
const NAME_WEIGHS: usize = 32;

/// What a link counts for each message it keeps names of beside
/// them, toward that most.
const AIM_WEIGHS: usize = 96;

/// What a message is judged by: what it is sent to and what it
/// answers. A link keeps this of each message it holds back, so
/// judging it again, as a presence at the other end moves or a minute
/// passes, reads no file: read from the store each time, a node
/// linked to 32 rooms made 340,000 reads a second on 5 December to
/// send 50 messages in a minute. The store keeps a message as it
/// first came, so what one names never moves under what is kept.
#[derive(Debug)]
pub struct Aim {
    /// Each it is sent to, none for one that can't be judged; none
    /// where it lists none at all.
    to: Option<Vec<Option<Target>>>,
    /// What it answers.
    answers: Answers,
    /// Who sent it, upper case, kept only of one that answers a
    /// message and only where no longer than [`MOST_FROM`].
    sender: Option<String>,
    /// How many it lists, and the bytes of their names, of the id it
    /// answers and of the sender kept, as the message spells them.
    names: (usize, usize),
}

/// The message a message answers, as far as it is known.
#[derive(Debug)]
enum Answers {
    /// It answers none.
    Nothing,
    /// It answers the message of this id, which the store has yet to
    /// hold, as it may come. Once it `waits`, having been looked for
    /// and not found, or found with a sender too long to keep, it is
    /// looked for no more until the minute says to
    /// ([`Aim::look_again`]), so no judging between reads for it.
    Unfound { id: String, waits: bool },
    /// It answers one from this peer, upper case, or one that names
    /// no sender.
    From(Option<String>),
}

impl Aim {
    /// What `body`, a message, is judged by, however much it names.
    fn whole(body: &Value) -> Self {
        let to = body.get("to").and_then(Value::as_array);
        let answers = body.get("re").and_then(Value::as_str);
        let named = |name: &Value| name.as_str().map_or(0, str::len);
        let sender = answers.and(body.get("from")).and_then(Value::as_str);
        let sender = sender.filter(|from| from.len() <= MOST_FROM);
        let bytes = to.into_iter().flatten().map(named).sum::<usize>()
            + body.get("re").map_or(0, named)
            + sender.map_or(0, str::len);
        Self {
            to: to.map(|to| to.iter().map(Target::of).collect()),
            answers: answers.map_or(Answers::Nothing, |id| Answers::Unfound {
                id: id.to_owned(),
                waits: false,
            }),
            sender: sender.map(str::to_ascii_uppercase),
            names: (to.map_or(0, Vec::len), bytes),
        }
    }

    /// This, for a link to keep while it holds its message back; none
    /// for one that names over [`MOST_AIMED`] or over
    /// [`MOST_AIMED_BYTES`] of names, which is read from the store to
    /// be judged instead, so what a link keeps of each held back is
    /// bounded whatever a message lists.
    fn kept(self) -> Option<Self> {
        let (listed, bytes) = self.names;
        (listed <= MOST_AIMED && bytes <= MOST_AIMED_BYTES).then_some(self)
    }

    /// The peers it is sent to, each by its address, upper case: for
    /// a line of the log that says whom a message set aside names
    /// ([`super::set_aside`]). A group it is sent to is none of them.
    pub fn peers(&self) -> impl Iterator<Item = &str> {
        (self.to.iter().flatten().flatten()).filter_map(|target| match target {
            Target::Address(address) => Some(address.as_str()),
            Target::Group(_) => None,
        })
    }

    /// What keeping this counts for, in bytes, toward the most a link
    /// keeps: its names and its own sender, where kept, as the message
    /// spells them, [`NAME_WEIGHS`] more for each name and
    /// [`AIM_WEIGHS`] for the message, which covers the sender kept of
    /// what it answers. It is the same however long the aim is kept.
    #[must_use]
    pub fn weight(&self) -> usize {
        let (listed, bytes) = self.names;
        bytes + listed * NAME_WEIGHS + AIM_WEIGHS
    }

    /// Whether it answers a message and its sender is kept, so it
    /// may yet go where that sender comes to live
    /// ([`Lives::following`]).
    #[must_use]
    pub const fn may_follow(&self) -> bool {
        self.sender.is_some()
    }

    /// Whether `body`, a line said before a link to a machine never
    /// linked, may be owed to a session that comes to live there:
    /// each it is sent to is a peer, by its address or by its own
    /// group as a worker's link judges that (`Target::peers_own`),
    /// one at the least, and it may follow its sender
    /// ([`Self::may_follow`]) or is `young`, sent within the hour a
    /// line is held. One for any other group, for nobody or for
    /// what can't be judged is talk from before that machine was
    /// linked, and never its to hear.
    #[must_use]
    pub fn owed_from_before(body: &Value, young: bool) -> bool {
        let aim = Self::whole(body);
        let a_peer = |one: &Target| matches!(one, Target::Address(_)) || one.peers_own().is_some();
        let peers = |to: &Vec<Option<Target>>| {
            !to.is_empty() && to.iter().all(|one| one.as_ref().is_some_and(a_peer))
        };
        aim.to.as_ref().is_some_and(peers) && (young || aim.may_follow())
    }

    /// Has the message this answers looked for again at its next
    /// judging, where it wasn't found: once a minute, as it may have
    /// come since.
    pub fn look_again(&mut self) {
        if let Answers::Unfound { waits, .. } = &mut self.answers {
            *waits = false;
        }
    }
}

/// How long a presence out of reach still counts where it was, in
/// milliseconds: a node starting again marks every far machine out of
/// reach from the moment its links dropped, and they come back over
/// seconds, so one link's catch-up judged with the rest still down took
/// every peer on them as known nowhere. On 3 December that sent about
/// 7 MB of messages held back for other machines to each of 28 rooms
/// in the three minutes after a restart. A machine down longer than this
/// is gone as before, and a message for its peers goes where it may be
/// carried on.
pub const UNREACHED_STILL_COUNTS: i64 = 10 * 60 * 1000;

/// Where the sessions of every machine known live, as one reading of
/// presence holds them at one moment: all of what a message is judged
/// by that is the same over every link. On 7 December 2026 each of a
/// node's forty-six links built it of every presence at each pass
/// that judged a message, 18.4% of its busiest thread; it is built
/// once for a reading ([`known`]) and each link judges by it.
#[derive(Debug, Default)]
pub struct Known {
    /// Those of every presence this machine holds, its own included.
    anywhere: Members,
    /// Those of the presences each other machine sent, by its name.
    sent_by: HashMap<String, Members>,
    /// Those of a machine that sent none.
    nobody: Members,
    /// The addresses of this machine's own sessions that live. One
    /// that has ended shows its address nowhere: a cell that ran here
    /// and runs on another machine now left such a row behind.
    here: HashSet<String>,
    /// The addresses of the sessions of each other machine out of
    /// reach too long to count above, by its name: a message goes by
    /// none of them, and each is still a session of that machine's
    /// and of no other ([`Self::shown_off`]).
    beyond: HashMap<String, HashSet<String>>,
    /// The machines of the sessions that hold each address, upper
    /// case, against a worker's word, none for this machine
    /// ([`Self::held_elsewhere`]).
    holders: HashMap<String, HashSet<Option<Arc<str>>>>,
    /// Whether the reading it was built of came up short
    /// ([`Self::read`]), so none read holding an address is not none
    /// there.
    short: bool,
    /// When it was built.
    from: i64,
    /// When the first presence it counts, of a machine out of reach,
    /// counts no more ([`UNREACHED_STILL_COUNTS`]), or the first
    /// session that holds an address on one holds it no longer
    /// ([`names_lapse`]), so one built then would differ.
    until: i64,
}

impl Known {
    /// Where the sessions of `presences` live at `now`. A presence from
    /// a machine no link has reached for [`UNREACHED_STILL_COUNTS`] counts
    /// nowhere, since it says only where its peer was, so a message for
    /// that peer goes as though no presence named it and a far end that
    /// can carry it on gets it, which a worker can't. One out of reach for
    /// less counts where it was, as its machine is likely only linking
    /// again.
    #[must_use]
    pub fn of(presences: &[Presence], now: i64) -> Self {
        #[cfg(test)]
        super::built::one("lives");
        let mut known = Self {
            from: now,
            until: i64::MAX,
            ..Self::default()
        };
        if let Some(lapses) = names_lapse(presences, now) {
            known.until = lapses;
        }
        for presence in presences {
            known.holds(presence, now);
            if let Some(since) = presence.unreachable_since {
                if now.saturating_sub(since) >= UNREACHED_STILL_COUNTS {
                    if let Some(machine) = &presence.elsewhere {
                        let shown = known.beyond.entry(machine.clone()).or_default();
                        shown.extend(addresses_of(&presence.body));
                    }
                    continue;
                }
                known.until = (known.until).min(since.saturating_add(UNREACHED_STILL_COUNTS));
            }
            if let Some(machine) = &presence.elsewhere {
                let sent = known.sent_by.entry(machine.clone()).or_default();
                sent.add(&presence.body);
            } else if presence.lives {
                known.here.extend(addresses_of(&presence.body));
            }
            known.anywhere.add(&presence.body);
        }
        known
    }

    /// Whether a session going by `address` is shown on a machine
    /// other than `there`: this one, where it lives, or another whose
    /// presences this machine holds, however long that machine has
    /// been out of reach. It is what a lent machine's word of who
    /// started a hold of its own is judged by ([`super`]): `there`
    /// may speak for its own sessions, and for an address shown
    /// nowhere, and for no other machine's. An address is compared as
    /// every address is, upper case by ASCII alone.
    #[must_use]
    pub fn shown_off(&self, address: &str, there: &str) -> bool {
        let address = address.to_ascii_uppercase();
        let off = |machine: &String| machine != there;
        self.here.contains(&address)
            || (self.sent_by.iter())
                .any(|(machine, sent)| off(machine) && sent.addresses.contains(&address))
            || (self.beyond.iter()).any(|(machine, shown)| off(machine) && shown.contains(&address))
    }

    /// Whether a session on a machine other than `there` holds
    /// `address`, upper case, as a name is held against a worker's
    /// word ([`holds_name`]): one that stands, here or on a machine
    /// this node hasn't seen out of reach ten minutes. One parked
    /// here stands, and one whose word says it ended doesn't. One a
    /// machine long out of reach showed holds nothing, so a session
    /// carried from a machine that stopped before it said the
    /// session ended is held up by the row it left no longer than a
    /// name is. It is so too where the reading came up short, which
    /// may have left out the session that holds it, as no name is
    /// given back of one ([`Reading::whole`]); a file read as no
    /// presence leaves a reading whole, and its session holds
    /// nothing.
    ///
    /// [`holds_name`]: crate::link::presence::heard::names::holds_name
    fn held_elsewhere(&self, address: &str, there: &str) -> bool {
        let held = self.holders.get(address);
        self.short || held.is_some_and(|by| by.iter().any(|on| on.as_deref() != Some(there)))
    }

    /// Counts `presence` as holding each address it is judged by
    /// ([`forage::judged_by`]), where its session holds a name
    /// against a worker's word at `now`, for the machine it lives
    /// on: for a stub another node told of it, the machine that node
    /// named ([`stubs::RELAYED_FROM`]).
    fn holds(&mut self, presence: &Presence, now: i64) {
        if !super::stands(presence) || long_gone(presence, now) {
            return;
        }
        let told = (presence.body.get(stubs::RELAYED_FROM)).and_then(Value::as_str);
        let on = (presence.elsewhere.as_deref()).map(|sent| Arc::from(told.unwrap_or(sent)));
        let listed = presence.body.get("addresses").unwrap_or(&Value::Null);
        for address in forage::judged_by(&presence.session, listed) {
            let held = self.holders.entry(address.to_ascii_uppercase());
            held.or_default().insert(on.clone());
        }
    }

    /// [`Self::of`] the presences of `reading`, which holds every
    /// answer from following where it came up short
    /// ([`Self::held_elsewhere`]).
    fn read(reading: &Reading, now: i64) -> Self {
        Self {
            short: !reading.whole,
            ..Self::of(&reading.presences, now)
        }
    }

    /// Whether one built of the same presences at `now` would hold what
    /// this does: no presence it counts has since been out of reach too
    /// long to count, and the clock hasn't gone back past its building.
    const fn stands_at(&self, now: i64) -> bool {
        self.from <= now && now < self.until
    }
}

thread_local! {
    /// What this thread last built of a reading, and that reading's id.
    /// A node's links share one thread, so they share this; a reading's
    /// id is never another's in its process.
    static BUILT: RefCell<Option<(u64, Arc<Known>)>> = const { RefCell::new(None) };
}

/// Where the sessions of `reading` live at `now` ([`Known::of`]), built
/// by the first on this thread to ask it of that reading and shared
/// with each that asks after, until the store reads presence anew or a
/// machine out of reach has been so too long to count. A reading that
/// came up short may have left out the session that holds an address
/// ([`Known::held_elsewhere`]).
#[must_use]
pub fn known(reading: &Reading, now: i64) -> Arc<Known> {
    BUILT.with_borrow_mut(|built| {
        if let Some((id, known)) = built
            && *id == reading.id
            && known.stands_at(now)
        {
            return Arc::clone(known);
        }
        let known = Arc::new(Known::read(reading, now));
        *built = Some((reading.id, Arc::clone(&known)));
        known
    })
}

/// Where the sessions a link's far end and every machine known live.
#[derive(Debug)]
pub struct Lives {
    /// Whether the far end is a worker, which passes no message on, so
    /// a group can be judged by its members there.
    worker: bool,
    /// Where the sessions of every machine known live.
    known: Arc<Known>,
    /// The link's far end, whose presences stand for it.
    there: String,
    /// The addresses the sessions the far end sent over this link say
    /// they are reached by ([`Reached`]), where the link told of them
    /// ([`Lives::hearing`]).
    said: HashSet<String>,
    /// Whether an answer goes to the far end for its own sender's
    /// sake ([`Lives::following`]).
    follows: bool,
}

impl Lives {
    /// Where sessions live as `known` holds them, those `there` sent
    /// standing for the link's far end, a `worker` or not.
    #[must_use]
    pub fn among(known: Arc<Known>, there: &str, worker: bool) -> Self {
        Self {
            worker,
            known,
            there: there.to_owned(),
            said: HashSet::new(),
            follows: false,
        }
    }

    /// Has an answer go to the far end where one sent to its own
    /// sender's address would, or not, as `follows` says. A link
    /// says so where its end
    /// reached the far end as a worker, by its way in, which is the
    /// road a message sent to a session takes to the worker it moved
    /// to: the presences such a far end sent are its own sessions',
    /// it takes what this end sends unjudged, and this end passes it
    /// each word it can use. And where both ends are workers and
    /// the link proved the far one: a worker tells of no session but
    /// its own, and that end takes an answer of a session this one
    /// carried to it. Over any other link the far end's
    /// presences may be another machine's that it only told of, where
    /// an answer sent after them went back the way it came, and a
    /// worker beside a worker refuses each other word signed with a
    /// name a session elsewhere answers to.
    #[must_use]
    pub const fn following(mut self, follows: bool) -> Self {
        self.follows = follows;
        self
    }

    /// Whether `sender`, an answer's own, lives at the far end as an
    /// address a message is sent to does: a presence that end sent
    /// names it, or none anywhere does and a session that end sent
    /// says it is reached by it. Not where a session on another
    /// machine holds it ([`Known::held_elsewhere`]): a worker's
    /// lane kept with a name before a session came to hold it lists
    /// it still, and that holder's answers are its own. Never where
    /// an answer follows no sender ([`Self::following`]).
    fn followed(&self, sender: Option<&String>) -> bool {
        let named = |from: &String| self.there().addresses.contains(from);
        let said = |from: &String| {
            self.said.contains(from) && !self.known.anywhere.addresses.contains(from)
        };
        let held = |from: &String| self.known.held_elsewhere(from, &self.there);
        self.follows && sender.is_some_and(|from| (named(from) || said(from)) && !held(from))
    }

    /// Whether `body` is an answer whose own sender lives at the far
    /// end, as an answer that follows its sender is judged
    /// ([`Self::following`]), whoever else it is for.
    #[must_use]
    pub fn follows_its_sender(&self, body: &Value) -> bool {
        self.followed(Aim::whole(body).sender.as_ref())
    }

    /// Whether the far end can use `body` for nothing but that its
    /// own sender lives there: no peer it names does, and
    /// what it answers, as `earlier` finds it, came from none there.
    /// A link notes such a message as held at the far end and not as
    /// sent to it, so its sender is still told where it reached
    /// nobody it was for.
    #[must_use]
    pub fn for_its_sender_alone(
        &self,
        body: &Value,
        earlier: impl FnOnce(&str) -> Option<Value>,
    ) -> bool {
        // Asked of each line a link sends: where no answer follows,
        // nothing is built to say so.
        if !self.follows {
            return false;
        }
        let mut aim = Aim::whole(body);
        self.followed(aim.sender.take().as_ref()) && !self.aimed(&mut aim, earlier)
    }

    /// Those whose presences the link's far end sent.
    fn there(&self) -> &Members {
        let sent = self.known.sent_by.get(&self.there);
        sent.unwrap_or(&self.known.nobody)
    }

    /// Counts what each of `said`, the sessions the far end sent over
    /// this link, says it is reached by, so a worker is sent a message
    /// for a peer no presence names once a session of its own says it
    /// is reached by that address ([`Reached::said`]).
    #[must_use]
    pub fn hearing<'a>(mut self, said: impl IntoIterator<Item = &'a Reached>) -> Self {
        for Reached(addresses) in said {
            self.said.extend(addresses.iter().cloned());
        }
        self
    }

    /// Whether the far end can use `body`, a message: some peer it is
    /// sent to lives there, or it is sent to what can't be judged, or to
    /// a group known nowhere, or to a peer known nowhere that, where
    /// the far end is a worker, a session it sent says it is reached
    /// by, or, over a link not a worker's, to any group, or it answers
    /// a message, as `earlier` finds it, from a peer there, or answers
    /// any and, where an answer follows its sender
    /// ([`Self::following`]), its own sender lives there. A worker is
    /// sent one for a peer's own group as it is one for that peer
    /// ([`Target::peers_own`]).
    ///
    /// With that, what it was judged by, for a link that holds it
    /// back to keep ([`Aim::kept`]): with who sent the message it
    /// answers where `earlier` found it, or that it wasn't found, so
    /// the next judging reads for neither.
    #[must_use]
    pub fn judged(
        &self,
        body: &Value,
        earlier: impl FnOnce(&str) -> Option<Value>,
    ) -> (bool, Option<Aim>) {
        let mut aim = Aim::whole(body);
        (self.aimed(&mut aim, earlier), aim.kept())
    }

    /// Whether the far end can use the message `aim` was kept of, as
    /// [`Self::judged`] judges it whole: a message it answers that
    /// `earlier` finds is kept in `aim` once found, so it is looked
    /// for no more, and one it doesn't find is looked for again only
    /// once the minute says to ([`Aim::look_again`]).
    #[must_use]
    pub fn aimed(&self, aim: &mut Aim, earlier: impl FnOnce(&str) -> Option<Value>) -> bool {
        let Some(to) = &aim.to else {
            return true;
        };
        if to.is_empty() {
            return true;
        }
        let (there, anywhere) = (self.there(), &self.known.anywhere);
        for target in to {
            let Some(target) = target else {
                return true;
            };
            if !self.worker && matches!(target, Target::Group(_)) {
                return true;
            }
            // Only a worker's link judges a group, so this is one: a
            // peer's own group goes as its address would, held back
            // until a session the worker sent says the address while
            // no presence names it.
            if let Some(peer) = target.peers_own() {
                let known = anywhere.addresses.contains(&peer);
                if there.addresses.contains(&peer) || (!known && self.said.contains(&peer)) {
                    return true;
                }
                continue;
            }
            // A worker passes nothing on, so a peer known nowhere is no
            // reason to send it there, unless a session it sent says it
            // is reached by that address. A group known nowhere still
            // goes, since a session may hear one its presence doesn't
            // name.
            let held = self.worker
                && matches!(target, Target::Address(address) if !self.said.contains(address));
            if there.named(target) || (!held && !anywhere.named(target)) {
                return true;
            }
        }
        // An answer follows its sender, ahead of any read for what it
        // answers: the question went where that session lives.
        if self.followed(aim.sender.as_ref()) {
            return true;
        }
        let found = match &mut aim.answers {
            Answers::Unfound { id, waits } if !*waits => {
                *waits = true;
                earlier(id)
            }
            _ => None,
        };
        if let Some(answered) = found {
            let from = answered.get("from").and_then(Value::as_str);
            let from = from.map(str::to_ascii_uppercase);
            if from.as_ref().is_some_and(|from| from.len() > MOST_FROM) {
                // Too long to keep: judged by it this once.
                return from.is_some_and(|from| there.addresses.contains(&from));
            }
            aim.answers = Answers::From(from);
        }
        matches!(&aim.answers, Answers::From(Some(from)) if there.addresses.contains(from))
    }
}

#[cfg(test)]
mod tests;
