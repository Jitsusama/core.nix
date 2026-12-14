//! Stubs: how a home node, one that is nobody's worker, lets the sessions
//! of a worker find those of every other machine it links. Each link
//! carries only its own machine's sessions, so a session on a laptop never
//! heard of one on a room the node lent, nor one room's of another's, and
//! its harness refused to write to it. A home node says to each link a
//! stub of each session living through another link, where either end is
//! a worker: a worker's to a peer, and a peer's and another worker's to a
//! worker, since two rooms seldom link each other and what one says to
//! the other crosses this node. Never a peer's to another peer, which
//! link each other themselves, and never a stub again, so a stub is one
//! hop. A stub told stands a while after the link that carried its
//! session drops, and as long again from a link let in with its
//! machine since ([`lapses_at`]), so a link back within that leaves
//! the session standing wherever its stub was told.
//!
//! A stub says only who the session is, built field by field, so nothing
//! added to a presence later crosses unasked: its id, the addresses this
//! node judged and kept that no other session standing goes by, the machine
//! it lives on as `relayedFrom`, its state, its title shown as a log line
//! shows it, and its fence where it is one of [`FENCES`] and the link isn't
//! one to a worker. It says no `at`: a stub that said the time it was written
//! would read at the node it lands on as a session of the machine that
//! relayed it, by its address or else its id, told again each time that
//! moved, and a stub is read by what else it says. It is in no group, which
//! it says as a list of none, since the mesh reads a presence only where it
//! lists its groups, and one that lists none at all reads as nobody: a send
//! to its address is then refused where the stub landed. It holds no lease
//! and is held by no holder, so no group send and no hold's count reaches
//! it. It gives no name the right to speak through the link it went over:
//! what is said to it still crosses this node, which judges each word as ever.
//!
//! A stub says the same to every link told it, but its fence to a worker,
//! so it is made once, with it and without, of what its session says and
//! shared by the links that read it, and one made again that says what it
//! said is the stub made before: a link sees by that alone that it has
//! nothing new to send. Made by each link at each pass, a node of 46 links
//! spent a fifth of a core on 5 December making them and as much again
//! judging each as moved: one is made again only where [`Was`] moved.
//!
//! Long because its tests, over half of it, each tell a link of a realm
//! of sessions made by hand.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::time::Instant;

use super::interest::quest_of;
use crate::facts::Machine;
use crate::store::folders::safe;
use crate::store::{Presence, Reading};

/// The field naming the machine a stub's session lives on, which only a
/// home node writes.
pub const RELAYED_FROM: &str = "relayedFrom";

/// The most stubs of one machine's sessions a link is told, since a room
/// can hold many lanes.
pub const MOST_FROM: usize = 64;

/// The most machines an end is heard to link, or says it links, and
/// the most of its sessions a worker that says it tells `many` tells
/// another. Until 8 December 2026 the most stubs a link was told in
/// all too ([`TOLD_MOST`]).
pub const MOST: usize = 256;

/// The most stubs a link is told in all: what a node keeps made
/// ([`KEPT_MOST`]), so a bound on what one link costs and no bar a
/// fleet in working order meets. At 256, with some 315 sessions on
/// rooms, every room's link was at its most and the newest sessions
/// on other rooms were told to none of them (8 December 2026): a
/// session a room holds no stub of is one its harness refuses to
/// write to, and nothing told its sender why.
pub const TOLD_MOST: usize = 4096;

/// The most characters of a title a stub carries.
const TITLE_MOST: usize = 120;

/// The fences a stub carries, as the harness writes them, so a machine
/// that is no worker can read what ground a room's lane runs on; any
/// other word is dropped, since none carries text a session chose. A
/// worker is told none ([`Stub`]).
const FENCES: [&str; 3] = ["none", "fence", "strict"];

/// The field a stub says its session's fence in.
const FENCE: &str = "fence";

/// The field a stub says its session's title in.
const TITLE: &str = "title";

/// A session's stub, as each kind of link is told it.
#[derive(Clone)]
struct Stub {
    /// As a machine that is no worker is told it.
    whole: Arc<Value>,
    /// As a link reached as a worker is told it, with no fence: a
    /// worker is lent, and told to one a fence said only which lanes
    /// of other machines run unfenced. And with no title where its
    /// session works on a quest this machine keeps home, whose title
    /// is said to no room. The same stub as `whole` where that says
    /// neither.
    bare: Arc<Value>,
}

impl Stub {
    /// `whole` with the stub a worker is told of it, `untitled` where
    /// its session's quest is kept home, each the one `before` held
    /// where that says the same: a fence that moves alone, or a title
    /// kept home, makes no worker's stub anew, so a worker's link
    /// still sees by the pointer that nothing it is told moved.
    fn new(whole: Value, untitled: bool, before: Option<&Self>) -> Self {
        let mut bare = whole.clone();
        let less = bare.as_object_mut().is_some_and(|said| {
            let fenced = said.remove(FENCE).is_some();
            let titled = untitled && said.remove(TITLE).is_some();
            fenced || titled
        });
        let bare = before
            .filter(|was| *was.bare == bare)
            .map_or_else(|| Arc::new(bare), |was| Arc::clone(&was.bare));
        let whole = match before.filter(|was| *was.whole == whole) {
            Some(was) => Arc::clone(&was.whole),
            None if less => Arc::new(whole),
            None => Arc::clone(&bare),
        };
        Self { whole, bare }
    }

    /// The stub a link is told, `bare` where it is one to a worker
    /// by its way in or to an end not known to read all
    /// ([`There::bare`]).
    fn told(&self, bare: bool) -> &Arc<Value> {
        if bare { &self.bare } else { &self.whole }
    }

    /// Whether this is the very stub `other` is, told to each kind
    /// of link as that is.
    fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.whole, &other.whole) && Arc::ptr_eq(&self.bare, &other.bare)
    }
}

/// What a link is told of the sessions living through the others.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Told {
    /// Each stub, by its session's id.
    pub stubs: BTreeMap<String, Arc<Value>>,
    /// Each session left unsaid, by its id, with why.
    pub unsaid: BTreeMap<String, String>,
    /// When the first of the stubs that stand with no link carrying
    /// their sessions stops standing ([`lapses_at`]), in milliseconds
    /// since the epoch, if any does: nothing moves in presence then,
    /// so the link told looks again by it.
    pub lapses: Option<i64>,
    /// How many stubs the link holds stand no longer for that alone:
    /// each ends there with its session's presence still kept here.
    pub lapsed: usize,
    /// The machines no stub was told of as ones the link told links
    /// itself, each with a stub made here ([`Spared`]).
    pub linked: BTreeSet<String>,
    /// Each stub that stands with no link carrying its session: since
    /// when its machine is out of reach, that machine, and until when
    /// the stub stands, which is asked again before what was chosen
    /// is told again unchosen ([`Chosen`]).
    stood: Vec<(i64, String, i64)>,
}

/// The stub of each presence of a reading, in the reading's order: none
/// of one no link is told a stub of. By its place and not its session,
/// since two presences may name one session, on two machines, and each
/// link is told the stub of the one its own rule lets by.
type Made = Vec<Option<Stub>>;

/// The most stubs kept to be said again as they were, past which only
/// those last made are.
const KEPT_MOST: usize = 4096;

/// What a session's stub was last made of, and the stub: all that a
/// stub says or leaves out comes of these, so while each stands the
/// stub does, and nothing of it is worked out again. Made once a
/// reading of presence, a node that read presence anew some ten times
/// a second spent a fifth of a core on 7 December making the stubs of
/// 475 sessions of which one had moved.
struct Was {
    /// Where what the session said lives, the very body: one that
    /// says anything else is another, since a store shares a body
    /// with every reading of it until its file changes. Its place is
    /// kept and not the body, so one let go of costs nothing here and
    /// nothing else comes to live where it did.
    body: Weak<Value>,
    /// The machine the session lives on.
    machine: String,
    /// The addresses it was told by: those it names that no other
    /// session standing went by.
    own: Vec<String>,
    /// Whether its session's quest was kept home from a room.
    untitled: bool,
    /// When that was last asked ([`MADE_STANDS`]).
    asked: Instant,
    /// The stub made of them.
    stub: Stub,
}

/// The addresses a body names ([`addresses`]), read once a body.
struct Named {
    /// The body, held so that nothing else comes to live where it does.
    body: Arc<Value>,
    /// The addresses it names.
    names: Arc<[String]>,
    /// The making that last asked for them ([`Before::making`]).
    making: u64,
}

/// What stubs were made of before, so a making works out again only
/// what moved.
#[derive(Default)]
struct Before {
    /// Each stub last made, by its session's id, with what it was
    /// made of.
    stubs: HashMap<String, Was>,
    /// The addresses each body of the last making names, by where the
    /// body lives.
    names: HashMap<usize, Named>,
    /// How many makings there have been.
    making: u64,
}

impl Before {
    /// The addresses `body`, a presence of `session`, names, read
    /// from it only where this is the first making to hold that very
    /// body.
    fn named(&mut self, session: &str, body: &Arc<Value>) -> Arc<[String]> {
        let making = self.making;
        let named = self
            .names
            .entry(Arc::as_ptr(body).addr())
            .or_insert_with(|| Named {
                body: Arc::clone(body),
                names: addresses(session, body).into(),
                making,
            });
        debug_assert!(
            Arc::ptr_eq(&named.body, body),
            "one body lives at one place"
        );
        named.making = making;
        Arc::clone(&named.names)
    }
}

/// The stubs made before.
#[derive(Default)]
struct Kept {
    /// What each stub last made was made of.
    stubs: Before,
    /// The stubs of the reading last asked for, its id, and when
    /// they were made.
    read: Option<(u64, Instant, Arc<Made>)>,
    /// What the stubs last made were, of each presence living
    /// elsewhere, in their order.
    shape: Vec<Shaped>,
    /// The number of the making that first had that shape
    /// ([`Kept::numbered`]), none made yet at nought.
    number: u64,
}

/// All that a link's stubs are chosen by of one presence living on
/// another machine and the stub made of it ([`chosen`]): a making
/// that leaves each of these as it was leaves every link's choice as
/// it was, however much else its sessions said.
struct Shaped {
    /// Its session.
    session: String,
    /// The machine it lives on.
    machine: String,
    /// Since when that machine is out of reach, if it is.
    since: Option<i64>,
    /// Its stub, if one was made, kept so that no other is ever the
    /// same by its pointers.
    stub: Option<Stub>,
}

impl Shaped {
    /// Whether `presence`, living on `machine`, and its `stub` are
    /// what this holds.
    fn is(&self, presence: &Presence, machine: &str, stub: Option<&Stub>) -> bool {
        let same = match (&self.stub, stub) {
            (None, None) => true,
            (Some(was), Some(stub)) => was.same(stub),
            _ => false,
        };
        same && self.since == presence.unreachable_since
            && self.session == presence.session
            && self.machine == machine
    }
}

/// The number last given to a making, over every thread: a link that
/// moved between threads then never takes one's making for another's.
static MAKINGS: AtomicU64 = AtomicU64::new(0);

impl Kept {
    /// Numbers the stubs `made` of `presences` anew where any that a
    /// link's are chosen by differs from the last made here
    /// ([`Shaped`]), and leaves the number where none does.
    fn numbered(&mut self, presences: &[Presence], made: &Made) {
        let elsewhere = || {
            let both = presences.iter().zip(made);
            both.filter_map(|(presence, stub)| {
                Some((presence, presence.elsewhere.as_deref()?, stub.as_ref()))
            })
        };
        let same = self.number != 0
            && self.shape.len() == elsewhere().count()
            && (self.shape.iter().zip(elsewhere()))
                .all(|(was, (presence, machine, stub))| was.is(presence, machine, stub));
        if same {
            return;
        }
        self.shape = elsewhere()
            .map(|(presence, machine, stub)| Shaped {
                session: presence.session.clone(),
                machine: machine.to_owned(),
                since: presence.unreachable_since,
                stub: stub.cloned(),
            })
            .collect();
        self.number = MAKINGS.fetch_add(1, Ordering::Relaxed) + 1;
    }
}

thread_local! {
    /// The stubs made before on this thread. A node runs on one, so
    /// every link of it shares them and none waits on another for
    /// them; a link on a thread of its own makes its own, which costs
    /// it only the making.
    static KEPT: RefCell<Kept> = RefCell::default();
}

/// How long the stubs made of one reading stand before they are made
/// again though the reading is the same, and how long a stub whose
/// session says what it said stands before its quest's mark is asked
/// again: whether a quest is kept home
/// is read from its README, which no reading tells of. It is shorter
/// than a reading of the mark stands, and both than a link's keep,
/// so with every link telling of presence each minute at the least a
/// mark laid with no presence moving shows in a worker's stubs
/// within two minutes.
const MADE_STANDS: Duration = Duration::from_secs(15);

/// The stubs of `reading`'s sessions at `now` ([`make`]), made only by
/// the first link to ask for that reading, and again once they have
/// stood [`MADE_STANDS`]: one that stood as they were made and stands
/// no longer is still among them, and left out as each link's are
/// chosen. With them, the number of the making they first were as
/// they are ([`Kept::numbered`]): while it stands, nothing a link's
/// are chosen by has moved in them.
fn made(
    reading: &Reading,
    now: i64,
    linked: impl Fn(&str) -> Option<i64>,
    home: impl Fn(&str, &str) -> bool,
) -> (Arc<Made>, u64) {
    KEPT.with_borrow_mut(|kept| {
        if let Some((id, at, made)) = &kept.read
            && *id == reading.id
            && at.elapsed() < MADE_STANDS
        {
            return (Arc::clone(made), kept.number);
        }
        let made = Arc::new(make(&reading.presences, &mut kept.stubs, now, linked, home));
        kept.read = Some((reading.id, Instant::now(), Arc::clone(&made)));
        kept.numbered(&reading.presences, &made);
        (made, kept.number)
    })
}

/// A stub of each of `presences` that lives on another machine, is
/// carried by a link at `now` or was until a little before
/// ([`living`]), and is no stub already, whichever link is told it,
/// each in its presence's place. One whose session says the very body
/// it said, on the machine it lived on, and goes by the addresses it
/// went by is the stub in `before`, with nothing worked out again but
/// its quest's mark each [`MADE_STANDS`]; one that says what the stub
/// of its session in `before` says is that stub too, and `before` then
/// holds each made. Of one session held on two machines `before` holds
/// the stub last made, so one of the two is made anew at each making,
/// as one was before any was kept. When a link was last let in with a machine is asked of
/// `linked` once a machine, and only of one whose own hold is spent.
/// Whether a quest is kept home from a room is asked of `home`, by
/// the id a session says it works on ([`quest_of`]) and the machine
/// the session lives on: a worker's stub of such a session says no
/// title, which is the quest's own.
fn make(
    presences: &[Presence],
    before: &mut Before,
    now: i64,
    linked: impl Fn(&str) -> Option<i64>,
    home: impl Fn(&str, &str) -> bool,
) -> Made {
    before.making += 1;
    let held = held_by(presences, now, before);
    let linked = asked_once(linked);
    let mut made: Made = Vec::with_capacity(presences.len());
    let mut anew: Vec<(&str, Was)> = Vec::new();
    let mut stood: Vec<&str> = Vec::new();
    for presence in presences {
        let told = living(presence, now, &linked) && presence.body.get(RELAYED_FROM).is_none();
        let Some(machine) = presence.elsewhere.as_deref().filter(|_| told) else {
            made.push(None);
            continue;
        };
        let own = own_of(&before.named(&presence.session, &presence.body), &held);
        let was = before.stubs.get(&presence.session);
        let stands = was.filter(|was| {
            std::ptr::eq(was.body.as_ptr(), Arc::as_ptr(&presence.body))
                && was.machine == machine
                && was.own == own
        });
        let asked = stands.filter(|was| was.asked.elapsed() < MADE_STANDS);
        let untitled = asked.map_or_else(
            || quest_of(&presence.body).is_some_and(|quest| home(quest, machine)),
            |was| was.untitled,
        );
        let stub = stands.filter(|was| was.untitled == untitled).map_or_else(
            || {
                let whole = stub_of(presence, machine, &own);
                Stub::new(whole, untitled, was.map(|was| &was.stub))
            },
            |was| was.stub.clone(),
        );
        made.push(Some(stub.clone()));
        if asked.is_none() {
            let was = Was {
                body: Arc::downgrade(&presence.body),
                machine: machine.to_owned(),
                own,
                untitled,
                asked: Instant::now(),
                stub,
            };
            anew.push((&presence.session, was));
        } else {
            stood.push(&presence.session);
        }
    }
    let making = before.making;
    before.names.retain(|_, named| named.making == making);
    if before.stubs.len() + anew.len() > KEPT_MOST {
        // Past the most, only this making's are kept: those that
        // stood, and those made anew, which follow.
        let stood: HashSet<&str> = stood.into_iter().collect();
        (before.stubs).retain(|session, _| stood.contains(session.as_str()));
    }
    for (session, was) in anew {
        before.stubs.insert(session.to_owned(), was);
    }
    made
}

/// The machines each end of a link links itself, as each says them
/// with its machine.
#[derive(Debug, Default)]
pub struct Linked {
    /// Those this end says: each it found last ([`linked`]), and each
    /// it said before whose leaving waits ([`Self::saying`]).
    pub here: Vec<String>,
    /// Each machine said still though found no longer, with when it
    /// was first missed.
    pub leaving: BTreeMap<String, Instant>,
    /// This end's machine as it last said it, kept only by an end that
    /// says which machines it links, to say again as they move.
    pub said: Option<Box<Machine>>,
    /// Those the other end said last, as kept ([`links_heard`]).
    pub there: BTreeSet<String>,
    /// Those of the facts the frame now being heard was said after,
    /// where it is heard ahead of them ([`links_said`]): what a word
    /// of a session on another machine is weighed by in place of
    /// `there`, for that one frame. None while no frame is heard,
    /// and where it passed no facts of the other end's own.
    pub passed: Option<BTreeSet<String>>,
    /// Those that the other end's own facts still waiting to be
    /// heard name, while facts of its are heard: the sweep of what
    /// it told of machines it links no longer spares their rows, for
    /// that one frame, and `there` is kept as the facts heard say.
    /// None while no facts are heard.
    pub waiting: Option<BTreeSet<String>>,
    /// Whether the log was told that some it said were dropped, so it
    /// is said once for as long as the link stands.
    pub dropped: bool,
    /// Whether the log was told that some it named as machines its
    /// links stand with were dropped, said once likewise.
    pub unnamed: bool,
    /// The other end's machine as this end last wrote it to the store.
    pub kept: Option<Written>,
    /// The machines this end holds as ones the other links itself.
    pub spared: Spared,
    /// Whether the other end takes a word of who lives on the
    /// machines this end links itself
    /// ([`super::membership::Hello::lists`]).
    pub lists: bool,
}

/// How long a machine the other end of a link linked itself is held
/// as one it links still ([`Spared`]): as long as a worker's home
/// holds a session's end, and five times the four seconds that were
/// the longest a link between two rooms was read to stay down on 7
/// December 2026. Longer leaves an end that let a machine's own word
/// go, as when that machine's node takes a build, knowing none of its
/// sessions for as long. It is sized by those gaps and not by that
/// hold of an end, which it equals: neither waits on the other. Nor
/// does it cover a node slow to start again, whose sessions say
/// their presence again 31 seconds after they went: an end that
/// links it is told its sessions as they return and has them ended
/// as it says it links their machine, once, as before there was a
/// hold.
pub const SPARED_FOR: Duration = Duration::from_secs(20);

/// The machines a link's other end is told no stub of, as ones it
/// links itself ([`chosen`]), each with when a choosing first found
/// it one no longer, if one has.
///
/// A machine stops being one as the other end says it links it no
/// longer, or as more of its sessions are held here than
/// [`MOST_FROM`], and either may turn back a moment on: two rooms
/// that dial each other lost their link and made it again every few
/// seconds, each saying the other gone and back, and a machine at
/// its most crosses it as a session starts or ends. Each turn told
/// the other end every session of that machine, or ended each there
/// again, some 240 of each a minute to one room. So one spared
/// stays spared until every choosing for [`SPARED_FOR`] found it no
/// such machine, and one found such again meanwhile cost nothing
/// either way, its time starting over the next it is found none. One
/// told is spared by the first choosing that finds
/// it linked, as ever.
///
/// What that costs: an end that truly links a machine no longer is
/// told its sessions that much later. Until then it knows them by
/// that machine's own word, out of reach, which is what it knew
/// before too, since a stub of a session it holds by its machine's
/// own word waits there unkept; only where that word was let go
/// meanwhile does it know nothing of them for as long as the hold.
///
/// Nothing else bounds the hold while its link stands: a machine
/// found such again inside every [`SPARED_FOR`] is told of here for
/// as long as that lasts by no stub, and no line of the log says
/// so. It is kept with the link, in memory, so a link made again
/// holds none and tells each stub until the end says what it
/// links. Where the end says it links a machine by turns, the end
/// hears of it by its own word at each. Where it crosses
/// [`MOST_FROM`] and back so often, the end links it throughout and
/// goes without those of its sessions that machine doesn't tell it
/// itself: none where both say they tell `many`, each then telling
/// the other [`MOST`], and those past [`MOST_FROM`] with an older
/// end.
#[derive(Debug, Default)]
pub struct Spared(BTreeMap<String, Option<Instant>>);

impl Spared {
    /// The machines held at `now` as ones the other end links
    /// itself: each the last choosing spared, and each one before it
    /// did that none has found such since, for less than
    /// [`SPARED_FOR`].
    pub fn held(&self, now: Instant) -> BTreeSet<String> {
        let stands = |since: &Option<Instant>| {
            since.is_none_or(|since| now.duration_since(since) < SPARED_FOR)
        };
        (self.0.iter())
            .filter(|(_, since)| stands(since))
            .map(|(machine, _)| machine.clone())
            .collect()
    }

    /// Keeps what a choosing made at `now` found: `linked`, the
    /// machines it spared as ones the other end links itself. Each
    /// spared before and found such no longer is held from when a
    /// choosing first found it so, and let go once that is
    /// [`SPARED_FOR`] past, which the choosing at `now` told it by
    /// ([`Self::held`]).
    pub fn keep(&mut self, linked: BTreeSet<String>, now: Instant) {
        self.0.retain(|machine, since| {
            linked.contains(machine) || now.duration_since(*since.get_or_insert(now)) < SPARED_FOR
        });
        self.0
            .extend(linked.into_iter().map(|machine| (machine, None)));
    }

    /// Whether a machine held is due to be let go at `now`, its
    /// sessions told: nothing moves in presence then, so a look asks.
    pub fn due(&self, now: Instant) -> bool {
        (self.0.values().flatten()).any(|since| now.duration_since(*since) >= SPARED_FOR)
    }
}

/// A machine as an end last wrote it to the store, the machines it
/// links held apart. An end says its machine again, as it last said
/// it, each time those move, and a word is written only where it says
/// more than the last written ([`Self::more`]): anything else of the
/// machine, or a machine linked that the record lacks. So the record
/// gains a link as it is said, and loses one as of the last word that
/// said more, which each keep's is, measured anew: a minute old at
/// most where the other end keeps as this build does.
///
/// That serves the two that read them there. The node judges a line
/// that reached nobody a minute after it was kept, by whether the
/// worker it was said on linked its reader's machine: a link missing
/// there has the line's sender told wrongly that it went nowhere,
/// where one that stands a minute too long only has a sender told
/// nothing. A view counts the rooms that link another. The stubs told
/// on a link are chosen of what that link heard, never of the record.
/// At home, where every room's link is heard on one thread, rooms'
/// records were written every two seconds, each a whole file told to
/// every watcher of the store, where a keep says a machine once a
/// minute.
#[derive(Debug)]
pub struct Written {
    /// The machine, less the machines it links.
    bare: Box<Machine>,
    /// The machines it links.
    links: Vec<String>,
}

impl Written {
    /// `said`, as just written.
    pub fn of(said: &Machine) -> Self {
        let mut bare = Box::new(said.clone());
        let links = std::mem::take(&mut bare.links);
        Self { bare, links }
    }

    /// What `said` says more than this. When this end heard
    /// whether the person is at the machine
    /// ([`crate::facts::HereMark::heard`]) moves with each saying,
    /// so it is set aside: a word said again unchanged is written
    /// with the links the last written had and what it gained
    /// ([`More::Links`]), which rewrites nothing but when it was
    /// heard.
    pub fn more(&self, said: &Machine) -> More {
        let mut bare = said.clone();
        bare.links.clear();
        let heard_then = (self.bare.here_mark.as_ref()).and_then(|mark| mark.heard);
        let heard_now = bare
            .here_mark
            .as_mut()
            .map(|mark| std::mem::replace(&mut mark.heard, heard_then));
        if *self.bare != bare {
            return More::Else;
        }
        let heard_again = heard_now.is_some_and(|heard| heard != heard_then);
        let gained = |one: &&String| !self.links.contains(one);
        let mut all = self.links.clone();
        all.extend(said.links.iter().filter(gained).cloned());
        if all.len() == self.links.len() && !heard_again {
            return More::Nothing;
        }
        all.sort_unstable();
        all.dedup();
        if all.len() > MOST {
            More::Else
        } else {
            More::Links(all)
        }
    }
}

/// What a machine said again says more than the last written
/// ([`Written::more`]).
#[derive(Debug, PartialEq, Eq)]
pub enum More {
    /// Nothing, so it isn't written.
    Nothing,
    /// Only a machine it links, or when its word of the person was
    /// heard: these, the ones it says with the ones
    /// the last written linked. It is written linking them all, so
    /// links that drop and come back by turns, as a room's all do
    /// after it restarts, are each written once and not at each
    /// return. Where they would be more than [`MOST`], another
    /// machine's words growing its record here, it is
    /// [`Self::Else`].
    Links(Vec<String>),
    /// Something else of the machine, so it is written as said.
    Else,
}

impl Linked {
    /// The machines to say this end links, `found` among its presences
    /// now ([`linked`]): each of them, and each it said last that is
    /// found no longer, while this machine's own link with it `stands`
    /// and it has stayed out for less than `held`; [`MOST`] at most,
    /// those found first, in the order of their names.
    ///
    /// A sibling's end may say its one session ended and say it again
    /// a moment on, and its machine said gone and back had the node
    /// that tells stubs send a stub of the session and end it again,
    /// for every such return. So one that leaves is said gone only
    /// once it stayed out, and a session of it that truly ended is
    /// said so that much later, which costs nothing: it has none left
    /// to be told a stub of. One whose link stands no more is said
    /// gone at once, whether or not a presence is held through it,
    /// since for as long as it is said the node that tells stubs tells
    /// this machine none of its sessions, and holds them back a
    /// while more from the choosing that first finds it said no
    /// longer ([`Spared`]): a wait here would be added to that one,
    /// so there is none.
    pub fn saying(
        &mut self,
        found: Vec<String>,
        stands: impl Fn(&str) -> bool,
        held: Duration,
    ) -> Vec<String> {
        let now = Instant::now();
        let mut leaving = BTreeMap::new();
        for machine in &self.here {
            if found.contains(machine) || !stands(machine) {
                continue;
            }
            let since = self.leaving.get(machine).copied().unwrap_or(now);
            if now.duration_since(since) < held {
                leaving.insert(machine.clone(), since);
            }
        }
        self.leaving = leaving;
        // Those found come first at the bound: one with no session
        // left takes no place from one that has.
        let room = MOST.saturating_sub(found.len());
        let said: BTreeSet<String> = (found.into_iter())
            .chain(self.leaving.keys().take(room).cloned())
            .collect();
        said.into_iter().collect()
    }

    /// Whether a machine said still is due to be said gone: it stayed
    /// out `held`, or this machine's own link with it `stands` no
    /// more. No change in presence says either, so a look asks.
    pub fn leaves_due(&self, stands: impl Fn(&str) -> bool, held: Duration) -> bool {
        let now = Instant::now();
        (self.leaving.iter())
            .any(|(machine, since)| now.duration_since(*since) >= held || !stands(machine))
    }
}

/// The longest name kept of those an end says ([`links_heard`]), in
/// bytes: a machine's record is a file under its name, and no file's
/// name is longer, so no machine this one could link is dropped by
/// it.
const LONGEST_NAME: usize = 255;

/// Keeps of `said`, the machines an end says it links itself, each
/// that is a machine's name as a way's is ([`safe`]) and no longer
/// than [`LONGEST_NAME`], [`MOST`] at most, and answers how many
/// were dropped: what an end says is bounded where it is heard, in
/// how many names and in how long each is, since no line of a link
/// after its hello is held to a length.
pub fn links_heard<Name: AsRef<str>>(said: &mut Vec<Name>) -> usize {
    let all = said.len();
    said.retain(|name| {
        let name = name.as_ref();
        name.len() <= LONGEST_NAME && safe(name).is_ok()
    });
    said.truncate(MOST);
    all - said.len()
}

/// The machines the facts `said` name as ones the end `other` links
/// itself, as an end that hears them keeps them: none of facts that
/// name another machine, which say nothing of `other`, and else
/// each that [`links_heard`] keeps. The one judgement of which
/// machines an end links, for the facts it hears and for those a
/// word of a session is heard ahead of, so the two can't come to
/// differ.
pub fn links_said(other: &str, said: &Machine) -> Option<BTreeSet<String>> {
    if said.name != other {
        return None;
    }
    let mut links: Vec<&str> = said.links.iter().map(String::as_str).collect();
    links_heard(&mut links);
    Some(links.into_iter().map(str::to_owned).collect())
}

/// The machine a link is with, as its stubs are chosen: its name,
/// whether the link is one to a worker, and the machines it says tell
/// it their sessions themselves ([`linked`]).
#[derive(Clone, Copy)]
pub struct There<'a> {
    /// Its name.
    pub name: &'a str,
    /// Whether the link is one to a worker.
    pub worker: bool,
    /// Whether it is told each stub as a worker is told it, bare: it
    /// is one by its way in, or isn't known to be a machine that
    /// reads all.
    pub bare: bool,
    /// The machines it said it links itself.
    pub links: &'a BTreeSet<String>,
    /// Those held as ones it links itself still ([`Spared::held`]).
    pub held: &'a BTreeSet<String>,
}

/// The machines whose own word of a living session is among
/// `presences`, in reach now, but `there`: those this machine links
/// itself, which an end whose node tells no stubs says to `there` with
/// its machine, [`MOST`] at most, in the order of their names.
pub fn linked(presences: &[Presence], there: &str) -> Vec<String> {
    let names: BTreeSet<&str> = presences
        .iter()
        .filter(|presence| {
            presence.lives
                && presence.unreachable_since.is_none()
                && presence.body.get(RELAYED_FROM).is_none()
        })
        .filter_map(|presence| presence.elsewhere.as_deref())
        .filter(|machine| *machine != there)
        .collect();
    names.into_iter().take(MOST).map(str::to_owned).collect()
}

/// What a room tells the machine that made it, `maker`, of who lives
/// on the machines it links itself ([`super::shown`]): a stub, as a
/// worker is told one, with no fence, of each session among
/// `presences` living in reach by its own machine's word, which says
/// of none told that it ended ([`super::says_ended`]), on a machine
/// that is neither `maker` nor among `theirs`, those the maker said
/// its own links reach too. Each lists no more addresses than a
/// maker's row says ([`super::shown`], its `row_says`). No more than
/// [`MOST_FROM`] of one machine, the first by their ids, with how many
/// were left over that.
pub fn beside(
    presences: &[Presence],
    maker: &str,
    theirs: &BTreeSet<String>,
) -> (BTreeMap<String, Value>, usize) {
    let told = |presence: &&Presence| {
        presence.lives
            && !super::says_ended(&presence.body)
            && presence.unreachable_since.is_none()
            && presence.body.get(RELAYED_FROM).is_none()
            && (presence.elsewhere.as_deref())
                .is_some_and(|machine| machine != maker && !theirs.contains(machine))
    };
    let mut of: BTreeMap<&str, BTreeMap<&str, &Presence>> = BTreeMap::new();
    for presence in presences.iter().filter(told) {
        let machine = presence.elsewhere.as_deref().unwrap_or_default();
        (of.entry(machine).or_default()).insert(&presence.session, presence);
    }
    if of.is_empty() {
        return (BTreeMap::new(), 0);
    }
    let held = held_by(presences, super::now(), &mut Before::default());
    let (mut stubs, mut left) = (BTreeMap::new(), 0);
    for (machine, sessions) in of {
        left += sessions.len().saturating_sub(MOST_FROM);
        for (session, presence) in sessions.into_iter().take(MOST_FROM) {
            let own = own_of(&addresses(&presence.session, &presence.body), &held);
            let own = super::shown::row_says(&presence.session, &own);
            let mut stub = stub_of(presence, machine, &own);
            if let Some(said) = stub.as_object_mut() {
                said.remove(FENCE);
            }
            stubs.insert(session.to_owned(), stub);
        }
    }
    (stubs, left)
}

/// The machines a session of which is among `presences` marked out of
/// reach: no link of this machine's own with one of them stands,
/// whatever else says so, since a link that ends, or a node that stops
/// with its links, marks each session held through it.
pub fn out_of_reach(presences: &[Presence]) -> BTreeSet<&str> {
    presences
        .iter()
        .filter(|presence| presence.unreachable_since.is_some())
        .filter_map(|presence| presence.elsewhere.as_deref())
        .collect()
}

/// What `there` is told of `reading`'s sessions at `now`, in
/// milliseconds since the epoch, as [`chosen`] says, each stub the one
/// every link of its kind, a worker's or not, is told of that reading
/// ([`made`]). `linked` says when a link was last let in with a
/// machine, in the same measure, and `home` whether a quest, by its
/// id, is kept home from a room that is told of a session on it
/// living on a machine, by its name ([`make`]).
///
/// What was chosen is `kept` for the link and told again unchosen
/// for as long as all it was chosen by stands ([`Chosen`]): a node
/// of 73 links chose each link's anew at each of its looks, a
/// second apart, from some 450 sessions of which none had moved.
pub fn chosen_for(
    reading: &Reading,
    there: There<'_>,
    is_worker: impl Fn(&str) -> bool,
    told_before: impl Fn(&str) -> bool,
    (linked, home): (impl Fn(&str) -> Option<i64>, impl Fn(&str, &str) -> bool),
    now: i64,
    kept: &mut Chosen,
) -> Told {
    let (made, number) = made(reading, now, &linked, home);
    let linked = asked_once(linked);
    if let Some(choice) = &kept.0
        && choice.stands(number, there, &is_worker, &linked, now)
    {
        return choice.told.clone();
    }
    #[cfg(test)]
    super::built::one("chosen");
    let asked: RefCell<HashMap<String, bool>> = RefCell::default();
    let is_worker = |machine: &str| {
        let known = asked.borrow().get(machine).copied();
        known.unwrap_or_else(|| {
            let worker = is_worker(machine);
            asked.borrow_mut().insert(machine.to_owned(), worker);
            worker
        })
    };
    let told = chosen(
        (&reading.presences, &made),
        there,
        is_worker,
        told_before,
        &linked,
        now,
    );
    // One that told of a stub standing no longer is chosen again:
    // its link ends that stub, and is then told of it no more.
    kept.0 = (told.lapsed == 0).then(|| Choice {
        made: number,
        name: there.name.to_owned(),
        worker: there.worker,
        bare: there.bare,
        links: there.links.clone(),
        held: there.held.clone(),
        workers: asked.into_inner().into_iter().collect(),
        told: told.clone(),
    });
    told
}

/// What `there` is told of `reading`, as [`chosen_for`] says, chosen
/// anew: for a test that keeps nothing between two askings.
#[cfg(test)]
pub fn told_of(
    reading: &Reading,
    there: There<'_>,
    is_worker: impl Fn(&str) -> bool,
    told_before: impl Fn(&str) -> bool,
    held: (impl Fn(&str) -> Option<i64>, impl Fn(&str, &str) -> bool),
    now: i64,
) -> Told {
    let mut kept = Chosen::default();
    chosen_for(reading, there, is_worker, told_before, held, now, &mut kept)
}

/// The stubs last chosen for a link, which the link keeps and is
/// told again, unchosen, for as long as all they were chosen by
/// stands ([`Choice::stands`]). Which sessions the link was told of
/// before is the one thing not kept here: the link forgets what was
/// chosen as it begins or stops telling of a session
/// ([`Self::forget`]).
#[derive(Default)]
pub struct Chosen(Option<Choice>);

impl Chosen {
    /// Forgets what was chosen, so the next asked for is chosen anew:
    /// as the link is told of a session it wasn't, or of one no more,
    /// which a stub out of reach and the order at a cap are chosen by.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

/// What a link was told, and all it was chosen by beside which
/// sessions the link was told of before.
struct Choice {
    /// The number of the stubs' making ([`Kept::numbered`]).
    made: u64,
    /// The machine the link is with, as [`There`] names it.
    name: String,
    /// Whether the link is one to a worker.
    worker: bool,
    /// Whether it is told each stub bare.
    bare: bool,
    /// The machines it said it links itself.
    links: BTreeSet<String>,
    /// Those held as ones it links itself still.
    held: BTreeSet<String>,
    /// Each machine asked of whether it is a worker, and the answer.
    workers: Vec<(String, bool)>,
    /// What it was told.
    told: Told,
}

impl Choice {
    /// Whether the stubs of the making `made`, chosen for `there` at
    /// `now`, would be these: the making is the one these were chosen
    /// from, `there` is as it was, each machine asked of is a worker
    /// or none as `is_worker` said then, and each stub that stood with
    /// no link carrying its session stands until when it did, by
    /// `linked` ([`stands_until`]). Nothing else chooses them but
    /// which sessions the link was told of ([`Chosen::forget`]): one
    /// out of reach that the link holds no stub of is left out at any
    /// time, and one that stood no longer was never kept.
    fn stands(
        &self,
        made: u64,
        there: There<'_>,
        is_worker: &impl Fn(&str) -> bool,
        linked: &impl Fn(&str) -> Option<i64>,
        now: i64,
    ) -> bool {
        let there_stands = self.name == there.name
            && self.worker == there.worker
            && self.bare == there.bare
            && self.links == *there.links
            && self.held == *there.held;
        let mut workers = self.workers.iter();
        let mut stood = self.told.stood.iter();
        self.made == made
            && there_stands
            && workers.all(|(machine, worker)| is_worker(machine) == *worker)
            && stood.all(|(since, machine, until)| {
                stands_until(*since, machine, now, linked) == Some(*until)
            })
    }
}

/// What `there` is told of `presences`, as [`chosen`] says, for a test
/// that holds no reading.
#[cfg(test)]
pub fn told(
    presences: &[Presence],
    there: &str,
    worker: bool,
    is_worker: impl Fn(&str) -> bool,
    told_before: impl Fn(&str) -> bool,
) -> Told {
    let now = super::now();
    let made =
        KEPT.with_borrow_mut(|kept| make(presences, &mut kept.stubs, now, |_| None, |_, _| false));
    let there = There {
        name: there,
        worker,
        bare: worker,
        links: &BTreeSet::new(),
        held: &BTreeSet::new(),
    };
    chosen(
        (presences, &made),
        there,
        is_worker,
        told_before,
        |_| None,
        now,
    )
}

/// What `there`, a link to a worker or not, is told of `presences` at
/// `now`, each by the stub in its place in `made`, which holds none of
/// a session that doesn't live, wasn't carried of late or is a stub
/// already: a stub of each session living through another link, where
/// `there` or the machine it lives on is a worker, as `is_worker` says,
/// but none of `there`'s own, and none that is a stub already.
///
/// Nor is `there` told one of a machine it says it links itself, which
/// tells it of the session by its own word, the nearer of the two: two
/// rooms that link each other heard of each other's sessions twice.
/// A machine with more sessions here than [`MOST_FROM`], in reach or
/// standing, keeps its stubs all the same, since over their own link
/// `there` may be told fewer of them than this node tells it, and
/// other ones. A machine `there.held` names is told of no more than
/// one it links itself: it was one at a choosing not long past, and
/// is held as one for a while ([`Spared`]), and each found one now
/// is named in what this answers, for the link to hold so.
///
/// One no link carries now, its machine out of reach, is told only
/// where `told_before` says `there` holds its stub already, and only
/// until [`lapses_at`], `linked` saying when a link was last let in
/// with its machine: a link that drops and comes back inside the
/// hold, as a worker's node replaced as it runs has its do, then ends
/// no session and begins none anew at the machines told of it. One new
/// to `there` has no stub to stand, so it waits for the session's
/// presence, and a session that went with its machine reads as living
/// that much longer where it was told. Nor does one stand whose
/// session another machine carries now, as one carried from a room to
/// another is on both until the first lets it go: the stub of the one
/// a link carries is the one told. `told_before` knows a stub by its
/// session alone, so where the one carried ends first, the one out of
/// reach is told in its place for what is left of its hold.
///
/// An address another session standing goes by, living, parked or woken,
/// on any machine, this one's own and `there`'s included, is left off its
/// stub, so a stub never stands for a name another holds where it lands;
/// one left with none is told by its id alone, which is its own. Any past
/// [`MOST_FROM`] of its machine or [`TOLD_MOST`] in all is left unsaid. Those
/// of machines that are no worker go first, told before or new, since a
/// worker heard of them before it heard of any other worker's and many
/// rooms shouldn't crowd them out: one new at a cap takes the place of
/// another worker's, which then ends at the far end. Among each, those
/// `told_before` says `there` was told keep their place first, so one
/// new of the same kind can't take it and end a living session there,
/// and the rest go in the order of their ids.
fn chosen(
    (presences, made): (&[Presence], &Made),
    there: There<'_>,
    is_worker: impl Fn(&str) -> bool,
    told_before: impl Fn(&str) -> bool,
    linked: impl Fn(&str) -> Option<i64>,
    now: i64,
) -> Told {
    let (mut lapses, mut ended): (Option<i64>, usize) = (None, 0);
    let mut stood = Vec::new();
    let linked = asked_once(linked);
    let carried: HashSet<&str> = presences
        .iter()
        .zip(made)
        .filter(|(presence, stub)| stub.is_some() && presence.unreachable_since.is_none())
        .map(|(presence, _)| presence.session.as_str())
        .collect();
    let mut sorted: Vec<(bool, bool, &str, &Presence, &Stub)> = presences
        .iter()
        .zip(made)
        .filter_map(|(presence, stub)| {
            let machine = presence.elsewhere.as_deref()?;
            let new = !told_before(&presence.session);
            // Judged before its stub is taken: a reading made since
            // the hold was spent, or before a link was let in that
            // would hold it on, has none of it, and it ends here all
            // the same, counted, and brings no look.
            if let Some(since) = presence.unreachable_since {
                if new || machine == there.name || carried.contains(presence.session.as_str()) {
                    return None;
                }
                let stands = stub
                    .as_ref()
                    .and_then(|_| stands_until(since, machine, now, &linked));
                let Some(until) = stands else {
                    ended += 1;
                    return None;
                };
                lapses = Some(lapses.map_or(until, |first| first.min(until)));
                stood.push((since, machine.to_owned(), until));
            }
            let stub = stub.as_ref()?;
            Some((new, is_worker(machine), machine, presence, stub))
        })
        .collect();
    sorted.sort_by(|one, other| {
        (one.1, one.0)
            .cmp(&(other.1, other.0))
            .then_with(|| one.3.session.cmp(&other.3.session))
    });
    let mut told = Told {
        lapses,
        lapsed: ended,
        stood,
        ..Told::default()
    };
    // Counted over every stub made, told to this link or not: of a
    // machine out of reach only those told before are told, never
    // more than a link's most.
    let mut held: HashMap<&str, usize> = HashMap::new();
    if !there.links.is_empty() {
        let stubbed = presences
            .iter()
            .zip(made)
            .filter(|(_, stub)| stub.is_some());
        for machine in stubbed.filter_map(|(presence, _)| presence.elsewhere.as_deref()) {
            *held.entry(machine).or_default() += 1;
        }
    }
    let links_itself = |machine: &str| {
        there.links.contains(machine) && held.get(machine).is_some_and(|held| *held <= MOST_FROM)
    };
    let mut from: HashMap<&str, usize> = HashMap::new();
    for (_, of_worker, machine, presence, stub) in sorted {
        if machine == there.name || !(there.worker || of_worker) {
            continue;
        }
        if links_itself(machine) {
            if !told.linked.contains(machine) {
                told.linked.insert(machine.to_owned());
            }
            continue;
        }
        if there.held.contains(machine) {
            continue;
        }
        let count = from.entry(machine).or_default();
        let full = if *count >= MOST_FROM {
            Some(format!("{machine} already has {MOST_FROM} told"))
        } else if told.stubs.len() >= TOLD_MOST {
            Some(format!("{TOLD_MOST} are told in all"))
        } else {
            None
        };
        if let Some(full) = full {
            told.unsaid.insert(presence.session.clone(), full);
            continue;
        }
        *count += 1;
        told.stubs
            .insert(presence.session.clone(), Arc::clone(stub.told(there.bare)));
    }
    told
}

/// What `linked` says of each machine, asked once a machine: it reads
/// the store, and a machine out of reach may carry many sessions.
fn asked_once(linked: impl Fn(&str) -> Option<i64>) -> impl Fn(&str) -> Option<i64> {
    let asked: RefCell<HashMap<String, Option<i64>>> = RefCell::default();
    move |machine| {
        let known = asked.borrow().get(machine).copied();
        known.unwrap_or_else(|| {
            let at = linked(machine);
            asked.borrow_mut().insert(machine.to_owned(), at);
            at
        })
    }
}

/// Whether `presence` lives and a link carries it at `now`, or a stub
/// of it told still stands ([`stands_until`]): never one whose own
/// word says it ended ([`super::says_ended`]), since a stub holds no
/// `ended` and reads where it lands as a session there to send to.
fn living(presence: &Presence, now: i64, linked: impl Fn(&str) -> Option<i64>) -> bool {
    presence.lives
        && !super::says_ended(&presence.body)
        && presence.unreachable_since.is_none_or(|since| {
            let machine = presence.elsewhere.as_deref().unwrap_or_default();
            stands_until(since, machine, now, linked).is_some()
        })
}

/// Until when a stub told of a session of `machine`, out of reach since
/// `since`, stands at `now`, or none where it stands no longer
/// ([`lapses_at`]). A mark dated more than a look ahead of `now`, as
/// a clock stepped back leaves one, stands for nothing: it would stand
/// for as long as the clock was behind and the hold besides. One a
/// moment ahead stands, since a node dates each of several drops in one
/// millisecond a millisecond on. `linked` is asked when a
/// link was last let in with `machine` only once the hold from the
/// drop is spent, since it reads the store, so the answer may be that
/// hold's end where a link back has since made it later: whoever looks
/// again by it then learns the later one. Nor is it asked once no link
/// back could hold the stub on, so a machine long gone costs no read.
fn stands_until(
    since: i64,
    machine: &str,
    now: i64,
    linked: impl Fn(&str) -> Option<i64>,
) -> Option<i64> {
    let look = i64::try_from(super::LOOK_EVERY.as_millis()).unwrap_or(i64::MAX);
    if since > now.saturating_add(look) {
        return None;
    }
    let dropped = lapses_at(since, None);
    if now < dropped {
        return Some(dropped);
    }
    if now >= lapses_at(since, Some(i64::MAX)) {
        return None;
    }
    let until = lapses_at(since, linked(machine));
    (now < until).then_some(until)
}

/// When a stub told of a session out of reach since `since` stops
/// standing, both in milliseconds since the epoch: as long after as a
/// home node holds a worker's word that a session ended
/// ([`super::ENDS_AFTER`]), which was sized by how long a worker's node
/// replaced as it runs is without its sessions. Where a link was let in
/// with its machine since, at `linked`, it is counted from then, and
/// two looks more: a home node holds each session such a link leaves
/// unnamed that long from its `Have`, and lets go at the look after of
/// one that hasn't said its presence again, so the stub ends with the
/// record and never before it, while that node's looks take under a
/// second: a look comes a second after the last ended, so a longer
/// one lets go that much later. A node back inside the hold then has
/// its sessions' next try inside it wherever their stubs were told, as
/// it has at home. One back later has its sessions end where their
/// stubs were told, and begin again as each says its presence. The
/// mark of its first drop stays however often its link drops again, so
/// a link let in once the drop's own hold is spent counts as let in at
/// that hold's end: no stub stands past twice the hold and two looks
/// from its drop, though its machine links again and again and never
/// says its sessions.
fn lapses_at(since: i64, linked: Option<i64>) -> i64 {
    let held = i64::try_from(super::ENDS_AFTER.as_millis()).unwrap_or(i64::MAX);
    let dropped = since.saturating_add(held);
    match linked.filter(|at| *at > since) {
        Some(at) => {
            let looks = i64::try_from((super::LOOK_EVERY * 2).as_millis()).unwrap_or(i64::MAX);
            at.min(dropped).saturating_add(held).saturating_add(looks)
        }
        None => dropped,
    }
}

/// How many sessions standing go by each address, upper case, as
/// addresses are matched: living, parked this boot or woken here, as a
/// worker's word of an id is judged ([`super::kept_standing`]), less the
/// addresses of one on a machine long out of reach at `now`, or of
/// one whose own word says it ended, which holds none against such
/// a word and its id still ([`super::holds_name`]): a lane kept
/// with a name so is told with it.
/// A session answers to its own id too ([`super::names`]), so an id
/// counts as one of its names, once.
fn held_by(presences: &[Presence], now: i64, before: &mut Before) -> HashMap<String, usize> {
    let mut held = HashMap::new();
    for presence in (presences.iter()).filter(|presence| super::kept_standing(presence)) {
        let names = before.named(&presence.session, &presence.body);
        for name in names.iter() {
            if super::holds_name(presence, name, now) {
                *held.entry(name.clone()).or_default() += 1;
            }
        }
        let id = presence.session.to_ascii_uppercase();
        if !names.contains(&id) {
            *held.entry(id).or_default() += 1;
        }
    }
    held
}

/// Those of the addresses `names` that no other session standing goes
/// by, as `held` counts them: the ones a stub is told by.
fn own_of(names: &[String], held: &HashMap<String, usize>) -> Vec<String> {
    let alone = |address: &&String| held.get(*address).copied().unwrap_or_default() <= 1;
    names.iter().filter(alone).cloned().collect()
}

/// The addresses `body`, a presence of `session`, is judged by
/// ([`crate::forage::judged_by`]), upper case, each once, in the order
/// it said them. A stub lists them so, and the node that holds only
/// the stub judges it by the same list its session's own node does:
/// laid by spelling, the one a session signs with was no longer first,
/// and of more than are judged the stub's node kept another 64.
fn addresses(session: &str, body: &Value) -> Vec<String> {
    #[cfg(test)]
    super::built::one("names");
    let listed = body.get("addresses").unwrap_or(&Value::Null);
    let mut named: Vec<String> = Vec::new();
    for address in crate::forage::judged_by(session, listed) {
        let address = address.to_ascii_uppercase();
        if !named.contains(&address) {
            named.push(address);
        }
    }
    named
}

/// The stub of `presence`, living on `machine`, with only the addresses
/// `own`, those no other session standing goes by ([`own_of`]), which
/// may be none, and its groups, which are none, said as a list so the
/// mesh reads it.
fn stub_of(presence: &Presence, machine: &str, own: &[String]) -> Value {
    #[cfg(test)]
    super::built::one("stub");
    let mut stub = Map::new();
    stub.insert("session".to_owned(), json!(presence.session));
    stub.insert("addresses".to_owned(), json!(own));
    stub.insert("groups".to_owned(), json!([]));
    stub.insert(RELAYED_FROM.to_owned(), json!(machine));
    let body = &presence.body;
    if let Some(state) = body.get("state").and_then(Value::as_str) {
        stub.insert("state".to_owned(), json!(shown(state)));
    }
    if let Some(title) = body.get("title").and_then(Value::as_str) {
        stub.insert("title".to_owned(), json!(shown(title)));
    }
    if let Some(fence) = body
        .get(FENCE)
        .and_then(Value::as_str)
        .filter(|fence| FENCES.contains(fence))
    {
        stub.insert(FENCE.to_owned(), json!(fence));
    }
    Value::Object(stub)
}

/// `text` as a log line shows it, its controls escaped, cut to
/// [`TITLE_MOST`] characters.
pub(super) fn shown(text: &str) -> String {
    let cut: String = text.chars().take(TITLE_MOST).collect();
    crate::declared::controls_escaped(&cut)
}

/// Whether the mesh reads `body` as a presence, for a test: its harness
/// takes one only where it names its session and lists its addresses and
/// its groups, each a list of words, and reads any other as nobody, so a
/// send to its address is refused as naming no session.
#[cfg(test)]
pub(super) fn read_by_the_mesh(body: &Value) -> bool {
    let words = |field: &str| {
        body.get(field)
            .and_then(Value::as_array)
            .is_some_and(|list| list.iter().all(Value::is_string))
    };
    body.get("session").is_some_and(Value::is_string) && words("addresses") && words("groups")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn presence(session: &str, elsewhere: Option<&str>, body: Value) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(body),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    /// Kestrel and wren are workers; tern is a peer.
    fn workers(machine: &str) -> bool {
        matches!(machine, "kestrel" | "wren")
    }

    fn lane(session: &str, machine: &str, addresses: &[&str]) -> Presence {
        presence(
            session,
            Some(machine),
            json!({
                "session": session,
                "addresses": addresses,
                "groups": ["#quest/root/q1", "#machine"],
                "title": "a lane",
                "state": "idle",
                "at": 1,
                "prompt": "what it was asked",
                "cwd": "/basin/trees/q1",
                "env": {"TOKEN": "x"},
            }),
        )
    }

    #[test]
    fn a_peer_hears_each_workers_sessions_and_a_worker_everyone_elses() {
        // Proves a link to a peer is told the sessions living on workers
        // and none of another peer's, a link to a worker those living on
        // peers and on the other workers, and neither its own nor this
        // machine's own. On 4 December a seat on one room was refused each
        // send to a seat on another, of which it held no presence.
        let presences = [
            lane("k1", "kestrel", &["K1K1K1"]),
            lane("w1", "wren", &["W1W1W1"]),
            lane("t1", "tern", &["T1T1T1"]),
            presence(
                "h1",
                None,
                json!({"session": "h1", "addresses": ["H1H1H1"]}),
            ),
        ];

        let to_tern = told(&presences, "tern", false, workers, |_| false);
        let to_kestrel = told(&presences, "kestrel", true, workers, |_| false);
        let to_osprey = told(&presences, "osprey", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs.keys().collect::<Vec<_>>(),
            ["k1", "w1"],
            "a peer hears every worker's: {to_tern:?}"
        );
        assert_eq!(
            to_kestrel.stubs.keys().collect::<Vec<_>>(),
            ["t1", "w1"],
            "a worker hears the peer's and the other worker's: {to_kestrel:?}"
        );
        assert_eq!(
            to_osprey.stubs.keys().collect::<Vec<_>>(),
            ["k1", "w1"],
            "a peer hears nothing of another peer's: {to_osprey:?}"
        );
        assert_eq!(
            to_kestrel.stubs["w1"][RELAYED_FROM], "wren",
            "and is told which machine it lives on"
        );
    }

    // A fence says what ground a lane runs on, and a worker was told
    // it of every lane living through another link: a room so learnt
    // which of a laptop's lanes, and of another room's, ran unfenced
    // (R-stub-tells-worker-other-lanes-fence).
    #[test]
    fn a_worker_is_told_no_fence_of_another_links_session() {
        let fenced = |session: &str, machine: &str, fence: &str| {
            let mut lane = lane(session, machine, &[]);
            Arc::make_mut(&mut lane.body)["fence"] = json!(fence);
            lane
        };
        let lanes = [
            fenced("fence-t1", "tern", "none"),
            fenced("fence-w1", "wren", "strict"),
            lane("fence-w2", "wren", &[]),
        ];

        let to_kestrel = told(&lanes, "kestrel", true, workers, |_| false);
        let to_tern = told(&lanes, "tern", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs["fence-w1"]["fence"], "strict",
            "a machine that is no worker is told a worker's lane's fence"
        );
        for session in ["fence-t1", "fence-w1"] {
            let stub = &to_kestrel.stubs[session];
            assert!(
                stub.get("fence").is_none(),
                "a worker was told the fence of another link's session: {stub}"
            );
        }
        let mut bare = (*to_tern.stubs["fence-w1"]).clone();
        bare.as_object_mut().expect("a stub").remove("fence");
        assert_eq!(
            *to_kestrel.stubs["fence-w1"], bare,
            "a worker's stub says all the rest as any other's does"
        );
        // A lane that says no fence is one stub, whoever is told it.
        assert!(
            Arc::ptr_eq(&to_kestrel.stubs["fence-w2"], &to_tern.stubs["fence-w2"]),
            "a stub with no fence was made twice"
        );
        // And a worker's is made once, as every stub is.
        let again = told(&lanes, "kestrel", true, workers, |_| true);
        assert!(
            Arc::ptr_eq(&to_kestrel.stubs["fence-w1"], &again.stubs["fence-w1"]),
            "a worker's stub said again as it was was made anew"
        );
        // Its fence alone moved, a worker's stub says what it said,
        // so it is the one made before; the other kind says the new.
        let mut moved = lanes.clone();
        Arc::make_mut(&mut moved[1].body)["fence"] = json!("none");
        let after = told(&moved, "kestrel", true, workers, |_| true);
        assert!(
            Arc::ptr_eq(&to_kestrel.stubs["fence-w1"], &after.stubs["fence-w1"]),
            "a fence that moved made a worker's stub anew"
        );
        let to_tern = told(&moved, "tern", false, workers, |_| true);
        assert_eq!(
            to_tern.stubs["fence-w1"]["fence"], "none",
            "a machine that is no worker is told the fence that moved"
        );
    }

    #[test]
    fn a_stub_said_again_as_it_was_is_the_one_made_before() {
        // Proves a stub made again of a session that says what it said
        // is the very stub made before, for every link told it, so a
        // link that sent it sees nothing moved without reading it; one
        // whose session changed is made anew, and the others' stand. On
        // 5 December a node of 46 links spent a fifth of a core making
        // each stub anew for each link at each change of presence, and
        // as much again judging each as though it had moved.
        let lanes = || {
            [
                lane("once-k1", "kestrel", &["K1ONCE"]),
                lane("once-w1", "wren", &["W1ONCE"]),
            ]
        };

        let first = told(&lanes(), "tern", false, workers, |_| false);
        let again = told(&lanes(), "tern", false, workers, |_| true);
        let to_wren = told(&lanes(), "wren", true, workers, |_| false);

        assert!(
            Arc::ptr_eq(&first.stubs["once-k1"], &again.stubs["once-k1"]),
            "said again as it was, it is the stub made before"
        );
        assert!(
            Arc::ptr_eq(&first.stubs["once-k1"], &to_wren.stubs["once-k1"]),
            "and the one every other link is told"
        );

        let mut moved = lanes();
        Arc::make_mut(&mut moved[0].body)["title"] = json!("another lane");
        let after = told(&moved, "tern", false, workers, |_| true);

        assert_eq!(
            after.stubs["once-k1"]["title"], "another lane",
            "one whose session changed says what it says now"
        );
        assert!(
            Arc::ptr_eq(&first.stubs["once-w1"], &after.stubs["once-w1"]),
            "and the other's stands as made"
        );

        // One reading's stubs are made by the first link to ask for it,
        // and are those made before of sessions that say the same.
        let reading = Reading::new(lanes().to_vec());
        let unlinked = BTreeSet::new();
        let of = |name: &str, worker| {
            let there = There {
                name,
                worker,
                bare: worker,
                links: &unlinked,
                held: &unlinked,
            };
            told_of(
                &reading,
                there,
                workers,
                |_| false,
                (|_| None, |_, _| false),
                0,
            )
        };
        assert!(
            Arc::ptr_eq(
                &of("tern", false).stubs["once-k1"],
                &of("wren", true).stubs["once-k1"]
            ),
            "one reading's stub is the same for every link told it"
        );
        assert!(
            Arc::ptr_eq(&first.stubs["once-w1"], &of("tern", false).stubs["once-w1"]),
            "and the one made before the reading"
        );

        // Two presences may name one session, on two machines: each
        // link is told the stub of the one its own rule lets by, never
        // the other's, which may be its own machine's.
        let twins = Reading::new(vec![
            lane("twin", "kestrel", &["TWINK1"]),
            lane("twin", "wren", &["TWINW1"]),
        ]);
        let from = |name: &str| {
            let there = There {
                name,
                worker: true,
                bare: true,
                links: &unlinked,
                held: &unlinked,
            };
            let told = told_of(
                &twins,
                there,
                workers,
                |_| false,
                (|_| None, |_, _| false),
                0,
            );
            told.stubs["twin"][RELAYED_FROM].clone()
        };
        assert_eq!(from("wren"), "kestrel", "wren is told kestrel's");
        assert_eq!(from("kestrel"), "wren", "and kestrel wren's");
    }

    /// What tern, a peer, is told of `reading`'s sessions.
    fn told_tern(reading: &Reading) -> Told {
        let there = There {
            name: "tern",
            worker: false,
            bare: false,
            links: &BTreeSet::new(),
            held: &BTreeSet::new(),
        };
        told_of(
            reading,
            there,
            workers,
            |_| true,
            (|_| None, |_, _| false),
            0,
        )
    }

    #[test]
    fn a_stub_is_made_once_of_what_a_session_says_however_often_presence_is_read() {
        // Proves a reading of presence makes a stub only of a session
        // that says something it didn't, and reads the addresses only
        // of one that does: every other session's stands as made, and
        // is the very stub told before. A home node reads presence
        // anew at each change to any session, about ten a second on
        // 7 December 2026, and made a stub of each of some 475
        // sessions living elsewhere at each: three quarters of what
        // telling of presence cost its one thread, a fifth of it all.
        const LANES: usize = 8;
        let lanes: Vec<Presence> = (0..LANES)
            .map(|n| lane(&format!("made-k{n}"), "kestrel", &[&format!("K{n}MADE")]))
            .collect();
        let first = told_tern(&Reading::new(lanes.clone()));
        super::super::built::taken("stub");

        // One session says another title, and a second only ticks:
        // each is a body of its own now, the rest the bodies they were.
        let mut moved = lanes;
        Arc::make_mut(&mut moved[0].body)["title"] = json!("another lane");
        Arc::make_mut(&mut moved[1].body)["at"] = json!(2);
        let again = told_tern(&Reading::new(moved.clone()));
        let [stubs, names] = super::super::built::taken_each(["stub", "names"]);
        assert_eq!(
            stubs, 2,
            "a reading in which two of {LANES} sessions moved made {stubs} stubs"
        );
        assert_eq!(
            names, 2,
            "and read the addresses of {names} sessions, where two had moved"
        );
        assert_eq!(
            again.stubs["made-k0"]["title"], "another lane",
            "the one that moved says what it says now"
        );
        for n in 1..LANES {
            let session = format!("made-k{n}");
            assert!(
                Arc::ptr_eq(&first.stubs[&session], &again.stubs[&session]),
                "{session}, which said nothing new, is the stub told before"
            );
        }

        // A name another session comes to go by is left off the stub
        // of one that said nothing new itself: it is made again.
        let mut taken = moved;
        Arc::make_mut(&mut taken[2].body)["addresses"] = json!(["K3MADE"]);
        let after = told_tern(&Reading::new(taken));
        assert_eq!(
            after.stubs["made-k3"]["addresses"],
            json!([]),
            "a name two sessions go by now is on neither's stub"
        );
        assert_eq!(
            after.stubs["made-k4"]["addresses"],
            json!(["K4MADE"]),
            "and a name still one session's own stays on its stub"
        );
    }

    #[test]
    fn stubs_past_the_most_kept_stand_while_their_sessions_say_nothing_new() {
        // Proves the bound on the stubs kept costs a node of more
        // sessions than it nothing while they say nothing new: each
        // reading's stubs are the very stubs of the reading before,
        // so no link reads any as moved.
        let lanes: Vec<Presence> = (0..=KEPT_MOST)
            .map(|n| lane(&format!("most-k{n}"), "kestrel", &[]))
            .collect();
        let first = told_tern(&Reading::new(lanes.clone()));
        assert!(!first.stubs.is_empty(), "tern is told some of them");
        super::super::built::taken("stub");
        for reading in 2..=4 {
            let again = told_tern(&Reading::new(lanes.clone()));
            assert_eq!(
                super::super::built::taken("stub"),
                0,
                "reading {reading}, in which no session moved, made no stub"
            );
            for (session, stub) in &first.stubs {
                assert!(
                    Arc::ptr_eq(stub, &again.stubs[session]),
                    "{session} is the stub first told at reading {reading}"
                );
            }
        }
    }

    #[test]
    fn a_stub_says_who_a_session_is_and_nothing_else() {
        // Proves a stub is built of its allowed fields alone: none of its
        // session's groups, no prompt, folder or environment, no time it
        // was heard at, a title cut and its controls escaped, and the
        // machine it lives on as `relayedFrom`.
        let mut long = lane("k1", "kestrel", &["K1K1K1"]);
        let title = format!("line\u{1b}[2J{}", "x".repeat(200));
        Arc::make_mut(&mut long.body)["title"] = json!(title);
        Arc::make_mut(&mut long.body)["fence"] = json!("fence");
        let mut loose = lane("k2", "kestrel", &["K2K2K2"]);
        Arc::make_mut(&mut loose.body)["fence"] = json!("open to all");
        // As a harness writes it, where the other lane's is a number.
        Arc::make_mut(&mut loose.body)["at"] = json!("2026-12-05T02:00:00Z");

        let to_tern = told(&[long, loose], "tern", false, workers, |_| false);
        let stub = &to_tern.stubs["k1"];

        let mut fields: Vec<&String> = stub.as_object().map(|s| s.keys().collect()).unwrap();
        fields.sort();
        assert_eq!(
            fields,
            [
                "addresses",
                "fence",
                "groups",
                RELAYED_FROM,
                "session",
                "state",
                "title"
            ],
            "only who it is, and its fence, crosses: {stub}"
        );
        assert_eq!(stub["groups"], json!([]), "none of its groups crosses");
        assert_eq!(stub["fence"], "fence", "a fence crosses as it is");
        assert!(
            to_tern.stubs["k2"].get("fence").is_none(),
            "a word no fence is never crosses"
        );
        assert!(
            to_tern.stubs["k2"].get("at").is_none(),
            "the time a harness writes crossed: {}",
            to_tern.stubs["k2"]
        );
        assert_eq!(stub[RELAYED_FROM], "kestrel");
        let shown = stub["title"].as_str().unwrap();
        assert!(
            !shown.contains('\u{1b}'),
            "its controls are escaped: {shown}"
        );
        assert!(shown.chars().count() < 140, "it is cut: {shown}");
    }

    #[test]
    fn a_stub_is_a_presence_the_mesh_reads() {
        // Proves each stub, a worker's told to a peer and a peer's told to
        // a worker, one left with no address too, is a presence the mesh
        // reads, in no group: on 4 December a room held the stub of every
        // session on a laptop, each naming no groups at all, and its
        // harness read each as nobody and refused every send to one.
        let presences = [
            lane("k1", "kestrel", &["K1K1K1"]),
            lane("k2", "kestrel", &["T1T1T1"]),
            lane("t1", "tern", &["T1T1T1"]),
        ];

        let to_tern = told(&presences, "tern", false, workers, |_| false);
        let to_kestrel = told(&presences, "kestrel", true, workers, |_| false);

        let stubs: Vec<&Arc<Value>> = to_tern
            .stubs
            .values()
            .chain(to_kestrel.stubs.values())
            .collect();
        assert_eq!(stubs.len(), 3, "{to_tern:?} {to_kestrel:?}");
        for stub in stubs {
            assert!(
                read_by_the_mesh(stub),
                "the mesh reads it as nobody: {stub}"
            );
            assert_eq!(stub["groups"], json!([]), "and it is in no group: {stub}");
        }
    }

    #[test]
    fn a_stub_is_one_hop_and_none_is_new_of_a_session_no_link_carries() {
        // Proves a session already a stub is never told on, nor one
        // ended, nor one out of reach to a link never told it, so a
        // stub is one hop and begins only with a link that carries its
        // session.
        let mut stubbed = lane("k1", "kestrel", &["K1K1K1"]);
        Arc::make_mut(&mut stubbed.body)[RELAYED_FROM] = json!("osprey");
        let mut ended = lane("k2", "kestrel", &["K2K2K2"]);
        ended.lives = false;
        let mut unreached = lane("k3", "kestrel", &["K3K3K3"]);
        unreached.unreachable_since = Some(1);

        let to_tern = told(&[stubbed, ended, unreached], "tern", false, workers, |_| {
            false
        });

        assert!(to_tern.stubs.is_empty(), "none is told: {to_tern:?}");
    }

    #[test]
    fn no_stub_is_told_of_a_session_whose_word_says_it_ended() {
        // A pi that goes on to another session, a new one, one
        // resumed or one it rolls over to, says the one it left
        // ended, as that session's last word, and runs on: its own
        // machine reads the word as living while its writer runs,
        // and another reads it as living whatever it says. A stub
        // holds no `ended`, so where one was told the far end read
        // a living session and took what was sent to it. And the
        // session that sits on its quest since goes by the quest's
        // address as it did, so that one was told by its id alone.
        let mut left = lane("k1", "kestrel", &["K1K1K1"]);
        Arc::make_mut(&mut left.body)["ended"] = json!("2026-12-01T05:00:00Z");
        let presences = [left, lane("k2", "kestrel", &["K1K1K1"])];

        let to_tern = told(&presences, "tern", false, workers, |_| false);
        let (to_a_maker, _) = beside(&presences, "tern", &BTreeSet::new());

        assert_eq!(
            to_tern.stubs.keys().collect::<Vec<_>>(),
            ["k2"],
            "a stub is told of the one that says it ended: {to_tern:?}"
        );
        assert_eq!(
            to_tern.stubs["k2"]["addresses"],
            json!(["K1K1K1"]),
            "the one that ended holds the name of the one that lives"
        );
        assert_eq!(
            to_a_maker.keys().collect::<Vec<_>>(),
            ["k2"],
            "a room tells its maker of the one that says it ended: {to_a_maker:?}"
        );
        assert_eq!(
            to_a_maker["k2"]["addresses"],
            json!(["K1K1K1"]),
            "and there it holds the name of the one that lives"
        );
    }

    #[test]
    fn a_session_whose_word_says_it_ended_holds_its_id_from_one_that_goes_by_it() {
        // Its own id it holds for as long as the store keeps it
        // standing, as where a worker's word of a name is judged:
        // a session that goes by that id as an address is told
        // without it, as it was while the first said no end (our
        // council on the ended word's mend, 000115: F29).
        let mut left = lane("k1", "kestrel", &["K1K1K1"]);
        Arc::make_mut(&mut left.body)["ended"] = json!("2026-12-01T05:00:00Z");
        let presences = [left, lane("k2", "kestrel", &["K1", "K2K2K2"])];

        let to_tern = told(&presences, "tern", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs["k2"]["addresses"],
            json!(["K2K2K2"]),
            "one that says it ended holds its own id no longer: {to_tern:?}"
        );
    }

    #[test]
    fn a_stub_stands_for_no_mark_ahead_of_the_clock_nor_over_a_twin_in_reach() {
        // Proves a stub told stands through its session's link being
        // down only where the mark of that reads right: one dated
        // ahead of the clock, as a clock stepped back leaves it, stood
        // for as long as the clock was behind and the hold besides
        // (our round on #975, F13). And that where two machines carry
        // one session, as one carried from a room to another is until
        // the first lets it go, the one out of reach never stands in
        // the place of the one a link carries, whichever the store
        // reads first (F16). One out of reach inside the hold stands,
        // and one past it doesn't. One dated a moment ahead stands
        // too, since the node dates each of several drops in one
        // millisecond a millisecond on.
        let now = crate::link::now();
        let marked = |session: &str, machine: &str, since: i64| Presence {
            unreachable_since: Some(since),
            ..lane(session, machine, &[])
        };
        let presences = [
            marked("k1", "kestrel", now - 1_000),
            marked("k2", "kestrel", now - 60_000),
            marked("k3", "kestrel", now + 60_000),
            lane("k4", "tern", &[]),
            marked("k4", "kestrel", now - 1_000),
            marked("k5", "kestrel", now - 1_000),
            lane("k5", "wren", &[]),
            marked("k6", "kestrel", now + 200),
        ];

        let to_osprey = told(&presences, "osprey", true, workers, |_| true);

        assert_eq!(
            to_osprey.stubs.keys().collect::<Vec<_>>(),
            ["k1", "k4", "k5", "k6"],
            "only one whose mark is inside the hold stands: {to_osprey:?}"
        );
        assert_eq!(
            to_osprey.stubs["k4"][RELAYED_FROM], "tern",
            "one out of reach stood over its twin a link carries: {to_osprey:?}"
        );
        assert_eq!(
            to_osprey.stubs["k5"][RELAYED_FROM], "wren",
            "whichever the store read first: {to_osprey:?}"
        );
    }

    #[test]
    fn a_stub_never_stands_for_a_name_another_standing_session_goes_by() {
        // Proves an address a session of the link's own machine, this
        // machine, or any other goes by, living or parked, is left off a
        // stub, and a stub left with none is told by its id alone, which
        // is its own, so the session there keeps the name and this one is
        // still reached.
        // Parked here, as the store holds one: its own, living no more,
        // its state parked (the #744 round, B).
        let parked = Presence {
            lives: false,
            ..presence(
                "p1",
                None,
                json!({"session": "p1", "addresses": ["P1P1P1"], "state": "parked"}),
            )
        };
        let presences = [
            lane("k1", "kestrel", &["Q1Q1Q1", "K1K1K1"]),
            lane("k2", "kestrel", &["H1H1H1"]),
            lane("k3", "kestrel", &["P1P1P1", "K3K3K3"]),
            lane("k4", "kestrel", &["TERN01", "K4K4K4"]),
            lane("t1", "tern", &["Q1Q1Q1"]),
            lane("tern01", "tern", &["T1T1T1"]),
            parked,
            presence(
                "h1",
                None,
                json!({"session": "h1", "addresses": ["h1h1h1"]}),
            ),
        ];

        let to_tern = told(&presences, "tern", false, workers, |_| false);

        assert_eq!(to_tern.stubs["k1"]["addresses"], json!(["K1K1K1"]));
        assert_eq!(
            to_tern.stubs["k2"]["addresses"],
            json!([]),
            "told by its id alone: {to_tern:?}"
        );
        assert_eq!(
            to_tern.stubs["k3"]["addresses"],
            json!(["K3K3K3"]),
            "and never as a name a parked session holds: {to_tern:?}"
        );
        // The #744 round (A): a session answers to its id, so no stub
        // goes by another's.
        assert_eq!(
            to_tern.stubs["k4"]["addresses"],
            json!(["K4K4K4"]),
            "nor as another session's id: {to_tern:?}"
        );
        assert!(to_tern.unsaid.is_empty(), "{to_tern:?}");
    }

    #[test]
    fn a_stub_names_what_its_session_is_judged_by_in_the_order_it_said() {
        // Proves a stub names its session's addresses as the session
        // said them, the one it signs with first and each once, and of
        // more than a presence is judged by only those its own node
        // judges ([`crate::forage::judged_by`]), where a home node
        // tells it; a room tells its maker those in the same order,
        // and of more than a maker's row says the first and the newest.
        // Laid by spelling, as each was until 11 December, the node
        // that held only the stub judged another 64 than the session's
        // own node did, and reached the session by none of the names
        // it had taken last.
        let said = ["ZULU01", "ALFA01", "mike01", "ALFA01"];
        let many: Vec<String> = (0..70).rev().map(|n| format!("TERN{n:02}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let presences = [lane("k1", "kestrel", &said), lane("k2", "kestrel", &many)];
        let judged = crate::forage::judged_by("k2", &json!(many));

        let to_tern = told(&presences, "tern", false, workers, |_| false);
        let (to_a_maker, _) = beside(&presences, "osprey", &BTreeSet::new());

        assert_eq!(
            to_tern.stubs["k1"]["addresses"],
            json!(["ZULU01", "ALFA01", "MIKE01"]),
            "a home node's stub lists them otherwise than its session said them"
        );
        assert_eq!(
            to_tern.stubs["k2"]["addresses"],
            json!(judged),
            "a home node's stub lists other than the 64 its session is judged by here"
        );
        assert_eq!(
            to_a_maker["k1"]["addresses"],
            json!(["ZULU01", "ALFA01", "MIKE01"]),
            "a room's stub lists them otherwise than its session said them"
        );
        assert_eq!(
            to_a_maker["k2"]["addresses"],
            json!([
                "TERN69", "TERN06", "TERN05", "TERN04", "TERN03", "TERN02", "TERN01", "TERN00"
            ]),
            "a room's stub lists other than the first and the newest seven its maker takes"
        );
    }

    #[test]
    fn a_stub_names_what_another_session_lists_and_is_no_longer_judged_by() {
        // Proves an address counts against another session's stub only
        // where the session that lists it is still judged by it. One
        // listing seventy-one is judged by the first and the newest
        // sixty-three, so each of its seven oldest is free for another
        // session to go by, and that one's stub names it; an address
        // both are judged by is still told of neither.
        let many: Vec<String> = ["KEST00".to_owned()]
            .into_iter()
            .chain((1..=70).map(|n| format!("PAST{n:02}")))
            .collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let presences = [
            lane("k1", "kestrel", &many),
            lane("k2", "kestrel", &["ZULU01", "PAST01", "PAST70"]),
        ];

        let to_tern = told(&presences, "tern", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs["k2"]["addresses"],
            json!(["ZULU01", "PAST01"]),
            "a name its lister let go was held against another, or a shared one was told"
        );
        let of_many = to_tern.stubs["k1"]["addresses"].as_array().expect("a list");
        assert!(
            !of_many.contains(&json!("PAST01")),
            "one let go is listed: {of_many:?}"
        );
        assert!(
            !of_many.contains(&json!("PAST70")),
            "a shared one is told: {of_many:?}"
        );
        assert_eq!(
            of_many.len(),
            63,
            "the first and the newest 63, less the shared one"
        );
    }

    #[test]
    fn a_stub_keeps_its_sessions_own_address_and_says_a_name_once_in_any_case() {
        // Proves a stub of a session listing more than are judged keeps
        // the address the session always has, though it stands among
        // the oldest, in both makings; and that a name is judged as
        // said and only then laid in capitals and said once, so one
        // said again in small letters among the newest costs a home
        // node's stub that place, as it costs the session's own node.
        // A room's row is cut from the list already said once, so the
        // name said twice costs it none of its eight.
        let lane_of = "20261205-0a1b2c3dkest0002";
        let mut said = vec!["SIGN01".to_owned(), "KEST0002".to_owned()];
        said.extend((1..=67).map(|n| format!("PAST{n:02}")));
        said.push("past67".to_owned());
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        let presences = [lane(lane_of, "kestrel", &said)];
        let mut judged = vec!["SIGN01".to_owned(), "KEST0002".to_owned()];
        judged.extend((7..=67).map(|n| format!("PAST{n:02}")));

        let to_tern = told(&presences, "tern", false, workers, |_| false);
        let (to_a_maker, _) = beside(&presences, "osprey", &BTreeSet::new());

        assert_eq!(
            to_tern.stubs[lane_of]["addresses"],
            json!(judged),
            "a home node's stub: not the first, its own and the newest, each once"
        );
        assert_eq!(
            to_a_maker[lane_of]["addresses"],
            json!([
                "SIGN01", "KEST0002", "PAST62", "PAST63", "PAST64", "PAST65", "PAST66", "PAST67"
            ]),
            "a room's stub: not the first, its own and the newest six, each once"
        );
    }

    #[test]
    fn a_machine_tells_its_maker_of_a_session_in_a_row_its_maker_takes() {
        // Proves what a room tells its maker of a session on a room
        // beside it is a row that maker keeps, however many addresses
        // the session lists. A maker took a row of eight at most
        // ([`super::super::shown::told`]) and refused one of nine, so
        // a session that had taken nine names showed at no maker: it
        // was told as its node judges it, sixty-four at most. A maker
        // has since come to keep eight of a longer row, which one
        // built before does not, so the row itself is held to eight.
        let lane_of = "20261205-0a1b2c3dkest0002";
        let mut said = vec!["SIGN01".to_owned(), "KEST0002".to_owned()];
        said.extend((1..=7).map(|n| format!("PAST{n:02}")));
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        let presences = [lane(lane_of, "kestrel", &said)];
        let links = BTreeSet::from(["kestrel".to_owned()]);
        let door = super::super::shown::Door {
            here: "osprey",
            teller: "tern",
            links: &links,
        };

        let (to_a_maker, _) = beside(&presences, "osprey", &BTreeSet::new());
        let row = (lane_of, &to_a_maker[lane_of], true);
        let refused = super::super::shown::told(row, door, |_| true).err();

        assert_eq!(
            refused, None,
            "its maker refuses the row a room tells of a session of nine addresses"
        );
        assert_eq!(
            to_a_maker[lane_of]["addresses"],
            json!([
                "SIGN01", "KEST0002", "PAST02", "PAST03", "PAST04", "PAST05", "PAST06", "PAST07"
            ]),
            "the row lists other than the first, its own and the newest six"
        );
    }

    #[test]
    fn a_machines_row_is_cut_from_the_names_its_session_alone_goes_by() {
        // Proves a room takes out the addresses another standing
        // session goes by before it cuts a row to what its maker
        // keeps, so the row is filled from the older names the
        // session alone goes by. Cut first, a session whose newest
        // names another goes by too is told by fewer than eight,
        // though it holds more its maker could reach it by. Council
        // 000177 (F5): the two steps swapped passed every case.
        let lane_of = "20261205-0a1b2c3dkest0002";
        let mut said = vec!["SIGN01".to_owned(), "KEST0002".to_owned()];
        said.extend((1..=10).map(|n| format!("PAST{n:02}")));
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        let presences = [
            lane(lane_of, "kestrel", &said),
            lane("k2", "kestrel", &["ZULU01", "PAST08", "PAST09", "PAST10"]),
        ];

        let (to_a_maker, _) = beside(&presences, "osprey", &BTreeSet::new());

        assert_eq!(
            to_a_maker[lane_of]["addresses"],
            json!([
                "SIGN01", "KEST0002", "PAST02", "PAST03", "PAST04", "PAST05", "PAST06", "PAST07"
            ]),
            "the row isn't the first, its own and the newest six of those it alone goes by"
        );
    }

    #[test]
    fn a_machines_row_leads_with_the_first_name_its_session_alone_goes_by() {
        // Proves which address leads a room's row where another
        // standing session goes by the one its session signs with: the
        // next it lists, kept as the first is, with its own and the
        // newest of the rest. The page at first said «the first its
        // session lists» of every row.
        let lane_of = "20261205-0a1b2c3dkest0002";
        let mut said = vec!["SIGN01".to_owned(), "NEXT01".to_owned()];
        said.extend((1..=9).map(|n| format!("PAST{n:02}")));
        said.push("KEST0002".to_owned());
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        let presences = [
            lane(lane_of, "kestrel", &said),
            lane("k2", "kestrel", &["SIGN01"]),
        ];

        let (to_a_maker, _) = beside(&presences, "osprey", &BTreeSet::new());

        assert_eq!(
            to_a_maker[lane_of]["addresses"],
            json!([
                "NEXT01", "PAST04", "PAST05", "PAST06", "PAST07", "PAST08", "PAST09", "KEST0002"
            ]),
            "the row isn't the first left, the newest six and its own, with no shared name"
        );
    }

    #[test]
    fn a_link_is_told_no_more_than_its_caps() {
        // Proves no more than MOST_FROM of one machine's sessions are told
        // a link, the first by their ids, and the rest are said unsaid.
        let presences: Vec<Presence> = (0..MOST_FROM + 3)
            .map(|n| lane(&format!("k{n:03}"), "kestrel", &[&format!("K{n:03}")]))
            .chain([lane("w1", "wren", &["W1W1W1"])])
            .collect();

        let to_tern = told(&presences, "tern", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs.len(),
            MOST_FROM + 1,
            "kestrel's capped, wren's told"
        );
        assert!(to_tern.stubs.contains_key("k000") && to_tern.stubs.contains_key("w1"));
        assert_eq!(to_tern.unsaid.len(), 3, "{:?}", to_tern.unsaid.keys());
        assert!(
            to_tern
                .unsaid
                .values()
                .all(|why| why == &format!("kestrel already has {MOST_FROM} told")),
            "which cap is said: {:?}",
            to_tern.unsaid
        );
    }

    #[test]
    fn a_link_is_told_no_more_than_its_cap_in_all() {
        // The #744 round (D): the cap over every machine had no test.
        // One machine more than fill it, each at its own most.
        const MACHINES: usize = TOLD_MOST / MOST_FROM + 1;
        let presences: Vec<Presence> = (0..MACHINES)
            .flat_map(|machine| {
                (0..MOST_FROM).map(move |n| {
                    lane(
                        &format!("m{machine:02}s{n:03}"),
                        &format!("kestrel{machine:02}"),
                        &[&format!("M{machine:02}{n:03}")],
                    )
                })
            })
            .collect();

        let to_tern = told(
            &presences,
            "tern",
            false,
            |machine| machine.starts_with("kestrel"),
            |_| false,
        );

        assert_eq!(to_tern.stubs.len(), TOLD_MOST, "capped in all");
        assert_eq!(to_tern.unsaid.len(), MACHINES * MOST_FROM - TOLD_MOST);
        assert!(
            to_tern
                .unsaid
                .values()
                .all(|why| why == &format!("{TOLD_MOST} are told in all")),
            "which cap is said: {:?}",
            to_tern.unsaid
        );
    }

    // KP0L6A (fbff18fb, 8 December 2026): the fleet held some 315
    // sessions on rooms, each room was told 256 of those living
    // elsewhere, and the newest on other rooms were left out at every
    // room at once, so a session there could write to none of them
    // and nothing told it why.
    #[test]
    fn a_machine_is_told_of_every_session_of_a_fleet_of_machines() {
        let presences: Vec<Presence> = (0..60)
            .flat_map(|room| {
                (0..8).map(move |n| {
                    lane(
                        &format!("r{room:02}s{n}"),
                        &format!("kestrel{room:02}"),
                        &[&format!("R{room:02}S0{n}")],
                    )
                })
            })
            .collect();

        let to_tern = told(
            &presences,
            "tern",
            true,
            |machine| machine.starts_with("kestrel") || machine == "tern",
            |_| false,
        );

        assert_eq!(
            to_tern.stubs.len(),
            480,
            "each session of the fleet is told"
        );
        assert!(to_tern.unsaid.is_empty(), "{:?}", to_tern.unsaid.keys());
    }

    #[test]
    fn a_worker_is_told_a_peers_sessions_ahead_of_other_workers_at_the_cap() {
        // A worker hears of other workers' sessions too, and many rooms
        // hold more lanes than a link is told in all: a peer's sessions,
        // which a worker heard of before any of theirs, keep their place
        // ahead of them, whatever the ids and whoever was told first.
        let presences: Vec<Presence> = (0..=TOLD_MOST / MOST_FROM)
            .flat_map(|machine| {
                (0..MOST_FROM).map(move |n| {
                    lane(
                        &format!("m{machine:02}s{n:03}"),
                        &format!("kestrel{machine:02}"),
                        &[&format!("M{machine:02}{n:03}")],
                    )
                })
            })
            .chain((0..3).map(|n| lane(&format!("z{n}"), "osprey", &[&format!("Z{n}Z{n}Z{n}")])))
            .collect();

        let to_wren = told(
            &presences,
            "wren",
            true,
            |machine| machine.starts_with("kestrel") || machine == "wren",
            |_| false,
        );

        assert_eq!(
            to_wren.stubs.len(),
            TOLD_MOST,
            "a worker is told of other workers' sessions, up to the cap"
        );
        assert!(
            (0..3).all(|n| to_wren.stubs.contains_key(&format!("z{n}"))),
            "with each of a peer's among them, though their ids sort last"
        );

        // Our round on it (F1, F10, F11, F17, F24): a link whose most were
        // other workers' already left a peer's new session unsaid for as
        // long as they lived, so a room never heard of a laptop's lane.
        let to_wren = told(
            &presences,
            "wren",
            true,
            |machine| machine.starts_with("kestrel") || machine == "wren",
            |session| session.starts_with('m'),
        );
        assert!(
            (0..3).all(|n| to_wren.stubs.contains_key(&format!("z{n}"))),
            "a peer's new sessions are told though other workers' filled the cap first"
        );
        assert_eq!(to_wren.stubs.len(), TOLD_MOST, "and the cap still holds");
    }

    // A lane kept with a name whose holder's machine is long out of
    // reach was told to every other link without it, as a name two
    // sessions go by, so no session past its own room could reach it
    // by the name it was given.
    #[test]
    fn a_session_long_out_of_reach_takes_no_address_from_a_lane_told() {
        let now = jiff::Timestamp::now().as_millisecond();
        let left = now - 9 * 3_600_000;
        let gone = |session: &str, machine: &str, name: &str, seen_for: i64| Presence {
            unreachable_since: Some(left),
            ..presence(
                session,
                Some(machine),
                json!({
                    "session": session,
                    "addresses": [name],
                    "unreachableSince": left,
                    "unreachableSeen": now - seen_for,
                }),
            )
        };
        // This node has seen heron gone eleven minutes and kite one.
        let presences = [
            gone("heron61", "heron", "QUEST61", 11 * 60_000),
            gone("kite61", "kite", "QUEST62", 60_000),
            lane("w1", "wren", &["QUEST61", "QUEST62", "W1W1W1"]),
        ];

        let to_tern = told(&presences, "tern", false, workers, |_| false);

        assert_eq!(
            to_tern.stubs["w1"]["addresses"],
            json!(["QUEST61", "W1W1W1"]),
            "a name whose holder is long out of reach is the lane's alone, and one \
             whose holder's link dropped a minute ago is two sessions' still"
        );
    }

    #[test]
    fn a_stub_told_keeps_its_place_at_a_cap_ahead_of_a_new_one() {
        // Our round on #739 (A): a new session whose id sorts first took
        // a told stub's place at a cap, so the far end heard a living
        // session end.
        let presences: Vec<Presence> = (1..=MOST_FROM)
            .map(|n| lane(&format!("k{n:03}"), "kestrel", &[&format!("K{n:03}")]))
            .chain([lane("k000", "kestrel", &["K000"])])
            .collect();

        let to_tern = told(&presences, "tern", false, workers, |session| {
            session != "k000"
        });

        assert!(
            !to_tern.stubs.contains_key("k000"),
            "the new one waits: {:?}",
            to_tern.unsaid
        );
        assert_eq!(to_tern.stubs.len(), MOST_FROM, "every one told stays");
        assert!(to_tern.unsaid.contains_key("k000"));
    }

    #[test]
    fn a_machine_gone_keeps_the_stubs_its_many_sessions_were_told_by() {
        // The round on the stubs a room links itself: of a machine out
        // of reach only the stubs a link was told were counted, never
        // more than a link is told, so a room that linked it was told
        // every one had ended the moment this node's own link dropped.
        let now = crate::link::now();
        let presences: Vec<Presence> = (0..=MOST_FROM)
            .map(|n| Presence {
                unreachable_since: Some(now - 1_000),
                ..lane(&format!("w{n:03}"), "wren", &[&format!("W{n:03}")])
            })
            .collect();
        let made = KEPT
            .with_borrow_mut(|kept| make(&presences, &mut kept.stubs, now, |_| None, |_, _| false));
        let links = BTreeSet::from(["wren".to_owned()]);
        let kestrel = There {
            name: "kestrel",
            worker: true,
            bare: true,
            links: &links,
            held: &BTreeSet::new(),
        };
        let last = format!("w{MOST_FROM:03}");

        let to_kestrel = chosen(
            (&presences, &made),
            kestrel,
            workers,
            |session| session != last,
            |_| None,
            now,
        );

        assert_eq!(
            to_kestrel.stubs.len(),
            MOST_FROM,
            "wren has more sessions here than a link is told, in reach or not, so \
             each stub told stands through the hold"
        );
    }

    /// The machines named, as a choosing found them or holds them.
    fn machines(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    // The hold's own edges, which the tests of a home's end reach
    // only through a link and looks a second apart (the rounds on the
    // hold, 000084 F7 and 000085 F22, F29, F37 and F43): a machine
    // found no such one is held until the hold is past and not a
    // moment longer, is due from then, and the choosing that tells it
    // lets it go.
    #[tokio::test(start_paused = true)]
    async fn a_machine_spared_is_held_as_long_as_the_hold_and_no_longer() {
        let mut spared = Spared::default();
        spared.keep(machines(&["wren"]), Instant::now());
        spared.keep(BTreeSet::new(), Instant::now());

        tokio::time::advance(SPARED_FOR.saturating_sub(Duration::from_millis(1))).await;
        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (machines(&["wren"]), false),
            "a moment short of the hold it is held, and nothing is due"
        );

        tokio::time::advance(Duration::from_millis(1)).await;
        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (BTreeSet::new(), true),
            "at the hold it is held no longer, and a choosing is due"
        );
        spared.keep(BTreeSet::new(), Instant::now());
        assert!(
            !spared.due(Instant::now()),
            "the choosing that told it let it go, so none is due for it again"
        );
    }

    // Each return starts the hold over: a time kept from the first
    // leaving would be spent at the second, a part of the hold on.
    #[tokio::test(start_paused = true)]
    async fn a_machine_found_linked_again_is_held_afresh_the_next_time_it_isnt() {
        let (most, rest) = (SPARED_FOR * 3 / 4, SPARED_FOR / 4);
        let mut spared = Spared::default();
        spared.keep(machines(&["wren"]), Instant::now());
        spared.keep(BTreeSet::new(), Instant::now());
        tokio::time::advance(most).await;
        spared.keep(machines(&["wren"]), Instant::now());
        spared.keep(BTreeSet::new(), Instant::now());
        tokio::time::advance(most).await;

        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (machines(&["wren"]), false),
            "out three quarters of the hold this time, whatever it was the last"
        );
        tokio::time::advance(rest).await;
        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (BTreeSet::new(), true),
            "and let go when this time's hold is past"
        );
    }

    // No test held two machines at once (000085 F28): each is held
    // from its own leaving, and the choosing that lets the first go
    // keeps the other.
    #[tokio::test(start_paused = true)]
    async fn two_machines_spared_are_each_held_from_their_own_leaving() {
        let half = SPARED_FOR / 2;
        let mut spared = Spared::default();
        spared.keep(machines(&["gull", "wren"]), Instant::now());
        spared.keep(machines(&["wren"]), Instant::now());
        tokio::time::advance(half).await;
        spared.keep(BTreeSet::new(), Instant::now());
        tokio::time::advance(half).await;

        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (machines(&["wren"]), true),
            "gull's hold is past and wren's half spent"
        );
        spared.keep(BTreeSet::new(), Instant::now());
        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (machines(&["wren"]), false),
            "gull told, wren is held on and nothing is due"
        );
        tokio::time::advance(half).await;
        assert_eq!(
            (spared.held(Instant::now()), spared.due(Instant::now())),
            (BTreeSet::new(), true),
            "and wren's hold ends at its own time"
        );
    }

    // What the hold does to a choosing, by itself (000085 F22): a
    // machine held is told of no more than one the other end links,
    // though that end says nothing of it now, and isn't named as
    // found linked, which would start its hold over without end.
    #[test]
    fn a_machine_held_is_told_no_stub_of_and_is_not_found_linked_by_it() {
        let now = crate::link::now();
        let presences = [
            lane("w1", "wren", &["W1W1W1"]),
            lane("t1", "tern", &["T1T1T1"]),
        ];
        let made = KEPT
            .with_borrow_mut(|kept| make(&presences, &mut kept.stubs, now, |_| None, |_, _| false));
        let to_kestrel = |links: &BTreeSet<String>, held: &BTreeSet<String>| {
            let kestrel = There {
                name: "kestrel",
                worker: true,
                bare: true,
                links,
                held,
            };
            let told = chosen(
                (&presences, &made),
                kestrel,
                workers,
                |_| false,
                |_| None,
                now,
            );
            (told.stubs.into_keys().collect::<Vec<_>>(), told.linked)
        };
        let (none, wren) = (BTreeSet::new(), machines(&["wren"]));

        assert_eq!(
            to_kestrel(&none, &wren),
            (vec!["t1".to_owned()], BTreeSet::new()),
            "wren is held, so none of its sessions is told, and it isn't found linked"
        );
        assert_eq!(
            to_kestrel(&wren, &wren),
            (vec!["t1".to_owned()], machines(&["wren"])),
            "held and said linked again, it is found linked, which starts its hold over"
        );
        assert_eq!(
            to_kestrel(&none, &none),
            (vec!["t1".to_owned(), "w1".to_owned()], BTreeSet::new()),
            "and held no longer, its session is told"
        );
    }

    /// `count` machines' names that begin with `letter`, in order.
    fn named(letter: char, count: usize) -> Vec<String> {
        (0..count).map(|n| format!("{letter}{n:03}")).collect()
    }

    #[tokio::test(start_paused = true)]
    async fn a_machine_that_came_back_waits_afresh_the_next_time_it_leaves() {
        // The round on a room saying a sibling gone once it stayed out:
        // a sibling on an older build ends and returns many times an
        // hour, and a wait kept from its last return would be spent
        // when it next left, so the second return moved what is said.
        let held = Duration::from_secs(20);
        let wren = || vec!["wren".to_owned()];
        let mut linked = Linked::default();
        linked.here = linked.saying(wren(), |_| true, held);
        linked.here = linked.saying(Vec::new(), |_| true, held);
        assert_eq!(linked.here, wren(), "wren left and is said still");

        tokio::time::advance(Duration::from_secs(15)).await;
        linked.here = linked.saying(wren(), |_| true, held);
        assert!(linked.leaving.is_empty(), "wren came back, so none waits");
        linked.here = linked.saying(Vec::new(), |_| true, held);
        tokio::time::advance(Duration::from_secs(15)).await;

        assert!(
            !linked.leaves_due(|_| true, held),
            "wren has been out 15 seconds this time, whatever it was the last"
        );
        assert_eq!(
            linked.saying(Vec::new(), |_| true, held),
            wren(),
            "so it is said still"
        );
        tokio::time::advance(Duration::from_secs(5)).await;
        assert!(linked.leaves_due(|_| true, held), "its time is up");
        assert!(
            linked.saying(Vec::new(), |_| true, held).is_empty(),
            "and it is said gone"
        );
    }

    #[test]
    fn a_machine_said_still_takes_no_place_from_one_found_at_the_most_said() {
        // The same round: what is said was cut to its most by name over
        // those found and those said still together, so machines with
        // no session left pushed out ones that had, and their home went
        // on telling this machine stubs of sessions it holds itself.
        let held = Duration::from_secs(20);
        let mut linked = Linked::default();
        linked.here = linked.saying(named('a', MOST), |_| true, held);

        let found = named('b', MOST);
        linked.here = linked.saying(found.clone(), |_| true, held);
        assert_eq!(
            linked.here, found,
            "each machine found is said, and none of those that left"
        );

        linked.here = linked.saying(named('b', MOST - 1), |_| true, held);
        assert_eq!(
            linked.here, found,
            "one that left is said still where there is room for it"
        );
    }
}
