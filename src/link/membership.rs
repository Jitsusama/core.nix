//! Membership: which machines a node links with. A link's two ends each
//! say who they are first, and each end's membership admits the other or
//! refuses it before anything else crosses.
//!
//! A machine's identity today is what SSH proved when the link was dialled,
//! so membership checks only what each end says of itself. When links run
//! over keys of their own, membership is where a realm's enrolled keys are
//! checked, behind the same trait.
//!
//! Long because its tests, a third of it, try each wrap of a
//! membership apart: one held off, one a key proved, and one whose
//! key was pinned from a way.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;
use std::{fs, io, process};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::store::folders::safe;

/// What this end of a link speaks; an end refuses one that speaks another.
pub const VERSION: u32 = 1;

/// What an end of a link says of itself, first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says on the wire what an end knows of, apart, so an older end leaves it out"
)]
pub struct Hello {
    /// Its machine's name.
    pub machine: String,
    /// Its realm.
    pub realm: String,
    /// The link's version it speaks.
    pub version: u32,
    /// Whether it says what its machine is, and keeps what the other end
    /// says; an end older than this does neither, and would end a link
    /// that sent it.
    #[serde(default)]
    pub facts: bool,
    /// Whether it carries starts, asked of its machine's node and
    /// answered; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub starts: bool,
    /// Whether it carries steers, writing them into its sessions' inboxes
    /// and carrying talks' replies back; an end older than this does
    /// neither, and would end a link that sent one.
    #[serde(default)]
    pub steers: bool,
    /// Whether its way to the other end's machine can release that machine
    /// once it hands over, as a provider's program can a machine it lent;
    /// only an end that dialled one says so, and an end older than this
    /// is never handed over to.
    #[serde(default)]
    pub releases: bool,
    /// Whether it carries asks to update its machine, handing one to its
    /// node when its key proved who asked and refusing it otherwise; an
    /// end older than this does neither, and would end a link that asked.
    #[serde(default)]
    pub updates: bool,
    /// Whether it carries runs, handing one to its node when its key
    /// proved who asked and refusing it otherwise, and streaming back what
    /// it says; an end older than this does neither, and would end a link
    /// that asked.
    #[serde(default)]
    pub runs: bool,
    /// Whether it carries the person's carry of a quest's sessions off
    /// its machine, running the carry there when its key proved the
    /// machine and the asking end saw the person ask, and refusing it
    /// otherwise; an end older than this does neither, and would end a
    /// link that asked.
    #[serde(default)]
    pub carries: bool,
    /// Whether it tells of the carries its machine's node ordered, and
    /// keeps those the other end tells of so the person sees them from
    /// here; an end older than this does neither, and would end a link
    /// that told it.
    #[serde(default)]
    pub shows: bool,
    /// Whether it carries an end of a session held on its machine, ending
    /// it there when its key proved the machine and the asker may end
    /// it, and refusing it otherwise; an end older than this does
    /// neither, and would end a link that asked.
    #[serde(default)]
    pub ends: bool,
    /// Whether it carries the end a starting cell asks of its own start,
    /// asking its node, which ends it only where it booked that start as
    /// an agent's relayed from the asking end's machine; an end older
    /// than this can't read who asks, and would end a link that asked.
    #[serde(default)]
    pub ends_starts: bool,
    /// Whether it carries the end a starting cell's orchestrator asks of
    /// that cell's start once the cell has ended, asking its node, which
    /// ends it as a starter's end, but not while the session it holds is
    /// at work or has steers unread; an end older than this can't read
    /// who asks, and would end a link that asked.
    #[serde(default)]
    pub ends_orphans: bool,
    /// Whether its node judges a reopening relayed to it, taking pi's
    /// bare resume of a session only where that session ended there; an
    /// end older than this takes one as any start, so none is asked of it.
    #[serde(default)]
    pub reopens: bool,
    /// Whether it carries lends of model calls, handing a worker's to its
    /// machine's lender and streaming back what it answers, and refusing
    /// every other machine's; an end older than this does neither, and
    /// would end a link that asked.
    #[serde(default)]
    pub lends: bool,
    /// Whether it keeps a session the other end parked as parked, its
    /// process gone and its address still there to send to, so it hears
    /// of one; an end older than this would take one as running.
    #[serde(default)]
    pub parks: bool,
    /// Whether its node runs the person's run sent to it as an agent's
    /// (`asked_by`) through a shell that reads no profile of its home and
    /// finds no tool there; an end older than this drops `asked_by` and
    /// runs it through the login shell, profile and all, so none is asked
    /// of it.
    #[serde(default)]
    pub plain_runs: bool,
    /// Whether it hands the lend it is handed on to its node, which lends
    /// its own sessions from it where it came from the machine that node
    /// borrows from; an end older than this would end a link that handed
    /// it one.
    #[serde(default)]
    pub hands: bool,
    /// Whether it takes a presence it was sent as what moved of it since
    /// ([`Frame::Patch`](super::Frame::Patch)), making it whole against
    /// the presence last heard; an end older than this would skip one and
    /// keep the presence it last had, so none is sent it.
    #[serde(default)]
    pub patches: bool,
    /// Whether it carries asks to take a signed build
    /// ([`Frame::Take`](super::Frame::Take)), handing one to its node
    /// when its key proved the machine whose node was asked and refusing
    /// it otherwise; an end older than this does neither, and would end
    /// a link that asked.
    #[serde(default)]
    pub takes: bool,
    /// Whether it carries asks to take pi as it carries other takes; an
    /// end older than this reads one as a take it can't read, which
    /// ends its link, so none is asked of it.
    #[serde(default)]
    pub takes_pi: bool,
    /// Whether it asks its node how the take of the build its
    /// machine runs went ([`Frame::Stood`](super::Frame::Stood)), or
    /// refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub stood: bool,
    /// Whether it hands its node an ask to lay or lift the mark that
    /// keeps its machine on the build it runs
    /// ([`Frame::Stays`](super::Frame::Stays)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub stays: bool,
    /// Whether it hands its node the other end's ask whether an
    /// arrival began no session here
    /// ([`Frame::Unbegun`](super::Frame::Unbegun)), or refuses it
    /// saying why; an end older than this skips the frame, as one it
    /// can't read, so the asker would wait on an answer that never
    /// comes, and none is asked of it.
    #[serde(default)]
    pub unbegun: bool,
    /// Whether it weighs an arrival the other end would ask, as it
    /// would answer one, and starts nothing
    /// ([`Frame::Weigh`](super::Frame::Weigh)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub weighs: bool,
    /// Whether it hands its node the other end's ask how sessions
    /// stand here ([`Frame::Stands`](super::Frame::Stands)), or
    /// refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub stands: bool,
    /// Whether it hands its node a secret's value the other end's
    /// machine sends it ([`Frame::Secret`](super::Frame::Secret)),
    /// or refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so no value is sent to it.
    #[serde(default)]
    pub secrets: bool,
    /// Whether it hands its node the other end's ask that a stop's
    /// record be kept or dropped
    /// ([`Frame::Stops`](super::Frame::Stops)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub stops: bool,
    /// Whether it hands its node the other end's ask that its
    /// agents' starts be stopped, resumed or listed
    /// ([`Frame::StartsOf`](super::Frame::StartsOf)), or refuses it
    /// saying why; an end older than this skips the frame, as one it
    /// can't read, so the asker would wait on an answer that never
    /// comes, and none is asked of it.
    #[serde(default)]
    pub starts_of: bool,
    /// Whether it hands its node the other end's ask for a session's
    /// entries ([`Frame::Entries`](super::Frame::Entries)), or
    /// refuses it saying why; an end older than this skips the frame,
    /// as one it can't read, so the asker would wait on an answer
    /// that never comes, and none is asked of it.
    #[serde(default)]
    pub entries: bool,
    /// Whether it answers a quest asked of its node
    /// ([`Frame::Hypha`](super::Frame::Hypha)), or refuses it saying
    /// why; an end older than this skips the frame, as one it can't
    /// read, so the asker would wait on an answer that never comes,
    /// and none is asked of it.
    #[serde(default)]
    pub hyphae: bool,
    /// Whether it answers what a room asks to be told of an outside
    /// source its machine reads ([`Frame::Senses`](super::Frame::Senses)),
    /// or refuses it saying why; an end older than this skips the
    /// frame, as one it can't read, so the asker would wait on an
    /// answer that never comes, and none is asked of it.
    #[serde(default)]
    pub senses: bool,
    /// Whether it reads the answer to a view asked of a quest
    /// ([`crate::wire::View`]), of whatever kind: an end older than
    /// this can't read one, and ends its link at the frame it rides
    /// in, so none is asked of it and none is answered it.
    #[serde(default)]
    pub views: bool,
    /// Whether it says the ways its machine holds to machines like its
    /// own and keeps those it is said ([`Frame::Ways`](super::Frame::Ways));
    /// an end older than this skips the frame, as one it can't read, so
    /// none is sent it.
    #[serde(default)]
    pub ways: bool,
    /// Whether it tells a worker, where its own machine is one, up to
    /// [`stubs::MOST`](super::stubs::MOST) of its machine's sessions,
    /// those past the first [`stubs::MOST_FROM`](super::stubs::MOST_FROM)
    /// as who they are alone, and keeps as many of a worker's; an end
    /// older than this keeps the fewer, so no more are told it.
    #[serde(default)]
    pub many: bool,
    /// Whether it admits the arrival of a seat that carries itself
    /// from a room beside its machine, by its maker's word that the
    /// room was given the quest, and opens its refusal of an arrival
    /// with [`NOTHING_STARTED`](crate::wire::NOTHING_STARTED) to an
    /// end that says this too; an end older than this admits only an
    /// arrival its maker told of and refuses in words of its own, so
    /// no seat is parked toward it.
    #[serde(default)]
    pub seats: bool,
    /// Whether it tells its node of every take that names its
    /// machine, or says it is passed on, as one passed on, which its
    /// machine's mark holds, from any end but the machine that made
    /// it and whatever it holds the asker as; an end older than this
    /// may hand one heard ahead of its asker's facts to its node as
    /// a plain take, which no mark holds, so it is asked no build by
    /// name.
    #[serde(default)]
    pub brakes: bool,
    /// Whether its end hands its node the start of a session that a
    /// room its machine made carries back to it, while a carry it
    /// asked that room itself for the person stands unanswered, and
    /// asks no carry back of a worker it would start nothing for; an
    /// end older than this refuses that start as each a worker asks,
    /// so a room asked to carry back to it carries none.
    #[serde(default)]
    pub homes: bool,
    /// Whether it takes a worker's word of a session living on a
    /// machine that worker links itself ([`super::shown`]): kept for
    /// its node's list alone where that node tells stubs, and let go,
    /// said once a session, where not. An end older than this says in
    /// its log each such word it lets go, and a room says one again
    /// as its session's state moves, so none is told it.
    #[serde(default)]
    pub lists: bool,
}

/// Which machines a node links with.
pub trait Membership: Send + Sync + 'static {
    /// What this end says of itself.
    fn hello(&self) -> Hello;

    /// Admits the other end, or says why not.
    fn admit(&self, other: &Hello) -> Result<(), String>;

    /// Whether the other end is proven to be the machine it says by more
    /// than its hello, as a pinned key proves it, so it may ask this
    /// machine to update. None is, unless the membership says so.
    fn proves(&self) -> bool {
        false
    }

    /// What pinned the key that proves the other end to its name,
    /// where one does: a hand, unless the membership says a way
    /// passed on to this machine did ([`FromAWay`]).
    fn pinned(&self) -> Pinned {
        Pinned::ByAHand
    }

    /// Whether the other end is a machine that keeps copies of the
    /// quests shared with it, for this one to read a quest from
    /// where the quest's home can't be asked. None is, unless the
    /// membership says so ([`KeepsCopies`]). It says nothing of
    /// which machine, nor that it is the only one: whoever reads it
    /// holds it to the machine the link admitted, and to there
    /// being one.
    fn keeps_copies(&self) -> bool {
        false
    }

    /// The name the key that proves the other end is pinned to,
    /// where a key proves it ([`Proven`]): the one name that key
    /// lets in, for what asks a name ahead of [`Self::admit`] to
    /// hold the key to. None is said, unless the membership says so.
    fn keyed_to(&self) -> Option<&str> {
        None
    }

    /// Which machine passed on the way the other end's key was
    /// pinned from, where what started this end named one
    /// ([`PassedOnBy`]): that machine's word is all such a key
    /// holds its far end by, so what reads it holds the name to the
    /// machine it trusts for that. None is named, unless the
    /// membership says so.
    fn passed_on_by(&self) -> Option<&str> {
        None
    }

    /// Why the end this membership admitted is admitted no longer, if
    /// it isn't, for a link that stands to end saying it. None is
    /// turned away once admitted, unless the membership says so.
    fn withdrawn(&self) -> Option<String> {
        None
    }
}

/// The most minutes a machine is held off at one word, so a hold a
/// hand forgot ends by itself within the half hour.
pub const HELD_OFF_MOST: u32 = 30;

/// The machines this one holds off for a while: a file a machine, by
/// its name, in a folder of the node's own, holding the time its hold
/// ends as RFC 3339 says it to the second. A time that has passed,
/// that doesn't read or that is further off than any word could have
/// set holds nothing, so no file there outlasts [`HELD_OFF_MOST`]
/// minutes, whoever wrote it, and a hold ends by itself through any
/// restart.
#[derive(Debug, Clone)]
pub struct HeldOff(pub PathBuf);

impl HeldOff {
    /// Until when `machine` is held off as of `now`, if it is.
    #[must_use]
    pub fn until(&self, machine: &str, now: Timestamp) -> Option<Timestamp> {
        let kept = fs::read_to_string(self.0.join(safe(machine).ok()?)).ok()?;
        let until: Timestamp = kept.trim().parse().ok()?;
        (now < until && until <= furthest(now)?).then_some(until)
    }

    /// Holds `machine` off for `minutes` from `now`, whatever it was
    /// held for before: answers until when it was, if it was, and
    /// until when it is.
    ///
    /// # Errors
    ///
    /// When `minutes` are none or more than [`HELD_OFF_MOST`], the
    /// name is none a machine goes by, or the hold can't be written.
    pub fn hold(
        &self,
        machine: &str,
        minutes: u32,
        now: Timestamp,
    ) -> io::Result<(Option<Timestamp>, Timestamp)> {
        if minutes == 0 || minutes > HELD_OFF_MOST {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "a machine is held off for 1 to {HELD_OFF_MOST} minutes at a word, and \
                     {minutes} were asked"
                ),
            ));
        }
        let file = self.0.join(safe(machine)?);
        let stood = self.until(machine, now);
        let until = Timestamp::from_second(now.as_second() + i64::from(minutes) * 60)
            .map_err(io::Error::other)?;
        fs::create_dir_all(&self.0)?;
        // Written whole beside it and moved over, so no hello reads
        // half a time; a name no machine goes by, so none is held by it.
        let staged = self.0.join(format!(".{machine}.{}", process::id()));
        fs::write(&staged, format!("{until}\n"))
            .and_then(|()| fs::rename(&staged, &file))
            .inspect_err(|_| {
                let _ = fs::remove_file(&staged);
            })?;
        Ok((stood, until))
    }

    /// Holds `machine` off no longer: answers until when it was held,
    /// if it was.
    ///
    /// # Errors
    ///
    /// When the name is none a machine goes by, or its hold can't be
    /// taken away.
    pub fn end(&self, machine: &str, now: Timestamp) -> io::Result<Option<Timestamp>> {
        let file = self.0.join(safe(machine)?);
        let stood = self.until(machine, now);
        match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(stood),
        }
    }
}

/// How often a link that stands looks whether its other end's machine
/// is admitted no longer.
const WITHDRAWN_LOOKED: Duration = Duration::from_secs(2);

/// Why the end `membership` admitted is admitted no longer, once it
/// isn't: looked at every [`WITHDRAWN_LOOKED`], by the link that
/// stands, which then leaves as any link that ends does.
pub(crate) async fn withdrawn(membership: &impl Membership) -> String {
    loop {
        tokio::time::sleep(WITHDRAWN_LOOKED).await;
        if let Some(why) = membership.withdrawn() {
            return why;
        }
    }
}

/// The furthest off a hold set at `now` ends.
fn furthest(now: Timestamp) -> Option<Timestamp> {
    now.checked_add(SignedDuration::from_mins(i64::from(HELD_OFF_MOST)))
        .ok()
}

/// What follows the machine held off in the words it is refused by
/// ([`Holding`]), before the time its hold ends.
const HELD_OFF_UNTIL: &str = " is held off until ";

/// What follows that time, before the machine the hold was said on.
const BY_A_WORD_ON: &str = " by a word said on ";

/// What ends the words a machine held off is refused by, so its
/// refusal is told from any other.
pub const HOLD_OFF: &str = "(mycelium hold-off)";

/// Until when `said`, the words a link was refused by, say the machine
/// `held` is held off by a word said on the machine `by`, as of `now`:
/// the words [`Holding`] refuses by, read on the machine held off. As
/// on the machine that holds ([`HeldOff::until`]), a time that has
/// come, or one further off than a hold can be set, holds nothing, so
/// words kept from an earlier hold, or made up, hold no longer than a
/// word could.
#[must_use]
pub fn held_off_until(said: &str, held: &str, by: &str, now: Timestamp) -> Option<Timestamp> {
    let rest = said.strip_prefix(held)?.strip_prefix(HELD_OFF_UNTIL)?;
    let (until, on) = rest.split_once(BY_A_WORD_ON)?;
    let until: Timestamp = until.parse().ok()?;
    let named = on.strip_suffix(HOLD_OFF)?.trim_end() == by;
    (named && now < until && until <= furthest(now)?).then_some(until)
}

/// A membership that admits what `by` admits but for a machine held
/// off ([`HeldOff`]), which it refuses in words saying until when, and
/// which withdraws the machine it admitted once that is held off.
/// Each is one link's: a clone has heard none yet.
#[derive(Debug)]
pub struct Holding<M> {
    by: M,
    holds: HeldOff,
    /// The link's other end, once `by` admitted it: held off as it
    /// said hello or not.
    other: OnceLock<String>,
}

impl<M> Holding<M> {
    /// What `by` admits, less each machine `holds` holds off.
    pub const fn new(by: M, holds: HeldOff) -> Self {
        Self {
            by,
            holds,
            other: OnceLock::new(),
        }
    }
}

impl<M: Clone> Clone for Holding<M> {
    fn clone(&self) -> Self {
        Self::new(self.by.clone(), self.holds.clone())
    }
}

impl<M: Membership> Holding<M> {
    /// Why `machine` is refused as of now, if it is held off.
    fn held_off(&self, machine: &str) -> Option<String> {
        let until = self.holds.until(machine, Timestamp::now())?;
        Some(format!(
            "{machine}{HELD_OFF_UNTIL}{until}{BY_A_WORD_ON}{} {HOLD_OFF}",
            self.by.hello().machine
        ))
    }
}

impl<M: Membership> Membership for Holding<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        // The first `by` admits is the link's other end, kept though it
        // is held off now, so the link's end can be read as a hold's.
        let _ = self.other.set(other.machine.clone());
        self.held_off(&other.machine).map_or(Ok(()), Err)
    }

    fn proves(&self) -> bool {
        self.by.proves()
    }

    fn pinned(&self) -> Pinned {
        self.by.pinned()
    }

    fn keeps_copies(&self) -> bool {
        self.by.keeps_copies()
    }

    fn keyed_to(&self) -> Option<&str> {
        self.by.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.by.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        (self.other.get())
            .and_then(|other| self.held_off(other))
            .or_else(|| self.by.withdrawn())
    }
}

/// A realm: every machine of the same realm, speaking the same version,
/// is admitted, and a machine never links with itself.
#[derive(Debug, Clone)]
pub struct Realm {
    /// The realm's name.
    pub name: String,
    /// This machine's name.
    pub machine: String,
}

impl Membership for Realm {
    fn hello(&self) -> Hello {
        Hello {
            machine: self.machine.clone(),
            realm: self.name.clone(),
            version: VERSION,
            facts: true,
            starts: true,
            steers: true,
            releases: false,
            updates: true,
            runs: true,
            carries: true,
            shows: true,
            ends: true,
            ends_starts: true,
            ends_orphans: true,
            reopens: true,
            lends: true,
            parks: true,
            plain_runs: true,
            hands: true,
            patches: true,
            takes: true,
            takes_pi: true,
            stood: true,
            stays: true,
            unbegun: true,
            weighs: true,
            stands: true,
            secrets: true,
            stops: true,
            starts_of: true,
            entries: true,
            hyphae: true,
            senses: true,
            views: true,
            ways: true,
            many: true,
            seats: true,
            brakes: true,
            homes: true,
            lists: true,
        }
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        if other.version != VERSION {
            // Said so whoever reads it knows which machine to update, as
            // neither can link to update the other.
            let (older, newer) = if other.version < VERSION {
                (&other.machine, &self.machine)
            } else {
                (&self.machine, &other.machine)
            };
            return Err(format!(
                "{} speaks link version {} and {} {VERSION}, so they link again once {older}'s \
                 mycelium is as new as {newer}'s",
                other.machine, other.version, self.machine
            ));
        }
        if other.realm != self.name {
            return Err(format!(
                "{} is in realm {}, not {}",
                other.machine, other.realm, self.name
            ));
        }
        if other.machine == self.machine {
            return Err(format!(
                "{} is this machine, which never links with itself",
                other.machine
            ));
        }
        Ok(())
    }
}

/// A membership whose far end is proven to be one machine, as the key a
/// link was let in by is that machine's: what `by` admits, and only if it
/// says it is `far`.
#[derive(Debug, Clone)]
pub struct Proven<M> {
    /// What it otherwise admits by.
    pub by: M,
    /// The machine the far end is proven to be.
    pub far: String,
}

impl<M: Membership> Membership for Proven<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)?;
        if other.machine == self.far {
            Ok(())
        } else {
            Err(format!(
                "this link came in by {}'s key, so it can't be {}",
                self.far, other.machine
            ))
        }
    }

    fn proves(&self) -> bool {
        true
    }

    fn pinned(&self) -> Pinned {
        self.by.pinned()
    }

    fn keyed_to(&self) -> Option<&str> {
        Some(&self.far)
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.by.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.by.withdrawn()
    }
}

/// What pinned a key to the name of the machine it proves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pinned {
    /// A hand, as the machine that made this one writes its own key.
    ByAHand,
    /// A way another machine passed on, so that machine's word.
    FromAWay,
}

/// A membership whose far end a key proves ([`Proven`]), where that
/// key was pinned to its machine's name from a way passed on to this
/// one. Whatever lets keys in by the ways a machine keeps lets in the
/// key each way says under the name it says, and a way is the word of
/// whichever machine passed it on: a sibling may be the first to say
/// one under a name no machine holds. Such a key holds its far end to
/// that machine's word and no more, so what is rested on as one
/// machine's own word is asked over none ([`Membership::pinned`]);
/// all else it admits and proves as `by` does.
#[derive(Debug, Clone)]
pub struct FromAWay<M>(pub M);

impl<M: Membership> Membership for FromAWay<M> {
    fn hello(&self) -> Hello {
        self.0.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.0.admit(other)
    }

    fn proves(&self) -> bool {
        self.0.proves()
    }

    fn pinned(&self) -> Pinned {
        Pinned::FromAWay
    }

    fn keyed_to(&self) -> Option<&str> {
        self.0.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.0.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.0.withdrawn()
    }
}

/// Whether `word`, as the line of a file of keys says a way in it,
/// is one a machine may be named by: an ASCII letter, then ASCII
/// letters, digits and `-`. What writes such a line says the name
/// of the machine the way was heard from, or the word `1` where it
/// names none, as each line did before any named one.
#[must_use]
pub fn names_a_passer(word: &str) -> bool {
    let mut letters = word.chars();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
}

/// A membership whose far end's key was pinned from a way passed on
/// ([`FromAWay`]), where what started this end named the machine
/// that passed the way on, as the line of the file of keys that
/// lets a link in says it. The name is the word of whatever wrote
/// that line, read from whom the way was heard, and proves nothing
/// by itself: a reader holds it to the machine it trusts, letter
/// for letter ([`Membership::passed_on_by`]). All else it admits,
/// proves and pins as [`FromAWay`] does.
#[derive(Debug, Clone)]
pub struct PassedOnBy<M> {
    /// What it otherwise admits by.
    pub by: M,
    /// The machine said to have passed the way on.
    pub passer: String,
}

impl<M: Membership> Membership for PassedOnBy<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)
    }

    fn proves(&self) -> bool {
        self.by.proves()
    }

    fn pinned(&self) -> Pinned {
        Pinned::FromAWay
    }

    fn keyed_to(&self) -> Option<&str> {
        self.by.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        Some(&self.passer)
    }

    fn withdrawn(&self) -> Option<String> {
        self.by.withdrawn()
    }
}

/// A membership whose far end a key proves ([`Proven`]), where what
/// started this end said its machine keeps copies of the quests
/// shared with it. No machine says that in its hello or in what it
/// declares: it is the word of whoever started this end as that
/// machine's, in the words it was started with, as the line of the
/// file of keys that lets a link in is. So it holds only of an end
/// started as one machine's, by no way passed on: a way is the word
/// of whichever machine passed it on, and says this of no machine.
/// All else it admits and proves as `by` does.
#[derive(Debug, Clone)]
pub struct KeepsCopies<M>(pub M);

impl<M: Membership> Membership for KeepsCopies<M> {
    fn hello(&self) -> Hello {
        self.0.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.0.admit(other)
    }

    fn proves(&self) -> bool {
        self.0.proves()
    }

    fn pinned(&self) -> Pinned {
        self.0.pinned()
    }

    fn keeps_copies(&self) -> bool {
        self.0.proves() && self.0.pinned() == Pinned::ByAHand
    }

    fn keyed_to(&self) -> Option<&str> {
        self.0.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.0.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.0.withdrawn()
    }
}

/// What `here`'s end of a link says as it opens, where it was
/// started with the word that `other` keeps copies of the quests
/// shared with it ([`KeepsCopies`]), so which link was started so,
/// and whose word that is, is read from the log.
#[must_use]
pub fn said_to_keep_copies(here: &str, other: &str) -> String {
    format!(
        "{other}'s link here was started with the word that {other} keeps copies of the \
         quests shared with it: the word of whoever started this end as {other}'s, as a \
         line of {here}'s file of keys does"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Council 000169, 7 December 2026: nothing held what a way's pin
    // keeps of the membership it marks. It says a way pinned the key
    // and is otherwise that membership: its hello, whom it admits,
    // that a key proved the far end, and whether it is withdrawn.
    #[test]
    fn a_key_a_way_pinned_is_its_membership_in_all_but_what_pinned_it() {
        let proven = Proven {
            by: realm("work", "skiff"),
            far: "kestrel".to_owned(),
        };
        let marked = FromAWay(proven.clone());
        assert_eq!(proven.pinned(), Pinned::ByAHand, "a key is a hand's unsaid");
        assert_eq!(
            marked.pinned(),
            Pinned::FromAWay,
            "and a way's where marked"
        );
        assert_eq!(marked.hello(), proven.hello(), "it says the same hello");
        assert!(marked.proves(), "a key proved its far end all the same");
        for far in ["kestrel", "tern"] {
            let hello = realm("work", far).hello();
            assert_eq!(
                marked.admit(&hello),
                proven.admit(&hello),
                "{far}: it admits whom its membership does"
            );
        }
        assert_eq!(
            marked.withdrawn(),
            proven.withdrawn(),
            "and is withdrawn as it is"
        );
        // Council 000172 (F4, F9): neither of those can be withdrawn,
        // so one that can is asked too.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = Timestamp::now();
        let holds = || HeldOff(dir.path().to_owned());
        let held = || Holding::new(realm("work", "skiff"), holds());
        let (plain, marked) = (held(), FromAWay(held()));
        let kestrel = realm("work", "kestrel").hello();
        assert_eq!(
            (plain.admit(&kestrel), marked.admit(&kestrel)),
            (Ok(()), Ok(())),
            "each admits kestrel while nothing holds it off"
        );
        holds()
            .hold("kestrel", 10, now)
            .expect("kestrel is held off");
        assert!(plain.withdrawn().is_some(), "a hold withdraws its link");
        assert_eq!(
            marked.withdrawn(),
            plain.withdrawn(),
            "and a way's pin over it is withdrawn as it is"
        );
        assert!(
            !FromAWay(realm("work", "skiff")).proves(),
            "it proves nothing its membership doesn't"
        );
    }

    // Council 000169 (F4, F9, F15, F23): the mark lasted in one order
    // of wrapping alone, the one the program happens to build. What
    // proves a far end by its key says what pinned that key as the
    // membership beneath it does, so a way's pin shows through.
    #[test]
    fn a_ways_pin_shows_whichever_way_round_it_is_wrapped() {
        let beneath = Proven {
            by: FromAWay(realm("work", "skiff")),
            far: "kestrel".to_owned(),
        };
        assert_eq!(beneath.pinned(), Pinned::FromAWay, "beneath what proves");
        let above = FromAWay(Proven {
            by: realm("work", "skiff"),
            far: "kestrel".to_owned(),
        });
        assert_eq!(above.pinned(), Pinned::FromAWay, "and above it");
        // Council 000025 (F15), 8 December 2026: and through what
        // holds a machine off, which a link's end reads it through.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = |by| Holding::new(by, HeldOff(dir.path().to_owned()));
        assert_eq!(
            held(FromAWay(realm("work", "skiff"))).pinned(),
            Pinned::FromAWay,
            "and beneath what holds a machine off"
        );
        assert_eq!(
            Holding::new(realm("work", "skiff"), HeldOff(dir.path().to_owned())).pinned(),
            Pinned::ByAHand,
            "which says a hand's, unsaid, where no way's pin is said"
        );
    }

    // Our council 000070 (F3, F5, F14), 10 December 2026: the name
    // a key is pinned to is asked through what wraps the key in a
    // real link, and nothing held that each wrapper hands it on.
    #[test]
    fn the_name_a_key_is_pinned_to_shows_through_whatever_wraps_it() {
        let proven = || Proven {
            by: realm("work", "skiff"),
            far: "tern".to_owned(),
        };
        assert_eq!(proven().keyed_to(), Some("tern"), "a key's own name");
        assert_eq!(
            realm("work", "skiff").keyed_to(),
            None,
            "a realm alone is pinned to none"
        );
        assert_eq!(
            KeepsCopies(proven()).keyed_to(),
            Some("tern"),
            "through the word that its machine keeps copies"
        );
        assert_eq!(
            FromAWay(proven()).keyed_to(),
            Some("tern"),
            "through a way's pin"
        );
        let passed = PassedOnBy {
            by: proven(),
            passer: "osprey".to_owned(),
        };
        assert_eq!(
            passed.keyed_to(),
            Some("tern"),
            "through the name of the machine that passed a way on, which is no name of the key's"
        );
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = Holding::new(KeepsCopies(proven()), HeldOff(dir.path().to_owned()));
        assert_eq!(
            held.keyed_to(),
            Some("tern"),
            "and through what holds a machine off, as a link's end reads it"
        );
        assert_eq!(
            KeepsCopies(realm("work", "skiff")).keyed_to(),
            None,
            "a wrapper adds no name of its own"
        );
    }

    // Our council 000027 (F1, F7, F8, F12, F20), 8 December 2026:
    // nothing held the guard of the word that a machine keeps
    // copies, nor what its wrapper keeps of the membership beneath
    // it: `true` outright passed every test. A room's node reads the
    // word now, for which machine a quest's open view falls to.
    #[test]
    fn only_a_key_a_hand_pinned_that_proves_its_far_end_keeps_copies() {
        let proven = || Proven {
            by: realm("work", "skiff"),
            far: "tern".to_owned(),
        };
        let keeping = KeepsCopies(proven());
        assert!(
            keeping.keeps_copies(),
            "a hand's key, started with the word"
        );
        assert!(!proven().keeps_copies(), "and none that wasn't");
        assert!(
            !KeepsCopies(realm("work", "skiff")).keeps_copies(),
            "none whose far end no key proves"
        );
        assert!(
            !KeepsCopies(FromAWay(proven())).keeps_copies(),
            "none a way pinned"
        );
        let beneath = Proven {
            by: FromAWay(realm("work", "skiff")),
            far: "tern".to_owned(),
        };
        assert!(
            !KeepsCopies(beneath).keeps_copies(),
            "whichever way round the way's pin is wrapped"
        );
        assert!(
            !FromAWay(KeepsCopies(proven())).keeps_copies(),
            "nor one a way's pin is laid over"
        );
        let dir = tempfile::tempdir().expect("a temporary folder");
        let holds = || HeldOff(dir.path().to_owned());
        assert!(
            Holding::new(KeepsCopies(proven()), holds()).keeps_copies(),
            "it shows through what holds a machine off, as a link's end reads it"
        );
        assert!(
            !Holding::new(proven(), holds()).keeps_copies(),
            "which says it of none that didn't"
        );
        // It is the membership beneath it in all else.
        assert_eq!(keeping.hello(), proven().hello(), "the same hello");
        assert!(keeping.proves(), "a key proved its far end all the same");
        assert!(
            !KeepsCopies(realm("work", "skiff")).proves(),
            "and it proves nothing its membership doesn't"
        );
        assert_eq!(keeping.pinned(), Pinned::ByAHand, "a hand's pin");
        assert_eq!(
            KeepsCopies(FromAWay(proven())).pinned(),
            Pinned::FromAWay,
            "and a way's where a way pinned it"
        );
        for far in ["tern", "kestrel"] {
            let hello = realm("work", far).hello();
            assert_eq!(
                keeping.admit(&hello),
                proven().admit(&hello),
                "{far}: it admits whom its membership does"
            );
        }
        assert_eq!(keeping.withdrawn(), proven().withdrawn());
        let held = Holding::new(realm("work", "skiff"), holds());
        holds()
            .hold("tern", 10, Timestamp::now())
            .expect("tern is held off");
        assert_eq!(
            held.admit(&realm("work", "tern").hello()).is_err(),
            Holding::new(KeepsCopies(realm("work", "skiff")), holds())
                .admit(&realm("work", "tern").hello())
                .is_err(),
            "a machine held off is refused under it as without it"
        );
    }

    #[test]
    fn a_proven_end_is_admitted_only_as_the_machine_its_key_is() {
        let proven = Proven {
            by: realm("work", "skiff"),
            far: "kestrel".to_owned(),
        };
        assert_eq!(
            proven.admit(&realm("work", "kestrel").hello()),
            Ok(()),
            "the machine its key is"
        );
        assert_eq!(
            proven.admit(&realm("work", "tern").hello()),
            Err("this link came in by kestrel's key, so it can't be tern".to_owned()),
            "another machine saying it is itself"
        );
        assert!(
            proven.admit(&realm("personal", "kestrel").hello()).is_err(),
            "and what its realm refuses still is"
        );
    }

    #[test]
    fn an_older_hello_takes_no_patches() {
        // Proves a hello from a build before patches, which names none,
        // reads as taking none, so it is sent each presence whole.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("patches"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.patches, "{older:?}");
    }

    #[test]
    fn an_older_hello_takes_no_build() {
        // Proves a hello from a build before takes, which names none,
        // reads as taking none, so it is asked to take no build.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("takes"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.takes, "{older:?}");
    }

    #[test]
    fn an_older_hello_answers_no_senses() {
        // Proves a hello from a build before a room's senses were asked
        // over a link, which names no `senses`, reads as answering
        // none, so none is asked of an end that would skip the ask.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("senses"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.senses, "{older:?}");
    }

    // Our council 000102: an end from before a quest's view can't read
    // one, and ends its link at the answer, so an end says whether it
    // reads them and one that doesn't say reads as reading none.
    #[test]
    fn an_older_hello_reads_no_view() {
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("views"));
        assert_eq!(
            said,
            Some(serde_json::Value::Bool(true)),
            "an end says it reads a view"
        );
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        let read = serde_json::to_value(&older).expect("a hello is written");
        assert_eq!(
            read["views"],
            serde_json::Value::Bool(false),
            "and one that doesn't say reads none: {older:?}"
        );
    }

    #[test]
    fn an_older_hello_answers_no_quest() {
        // Proves a hello from a build before quests were asked over a
        // link, which names no `hyphae`, reads as answering none, so
        // no quest is asked of an end that would skip the ask.
        let mut older =
            serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
        let said = older
            .as_object_mut()
            .and_then(|fields| fields.remove("hyphae"));
        assert_eq!(said, Some(serde_json::Value::Bool(true)));
        let older: Hello = serde_json::from_value(older).expect("an older hello is read");
        assert!(!older.hyphae, "{older:?}");
    }

    fn realm(name: &str, machine: &str) -> Realm {
        Realm {
            name: name.to_owned(),
            machine: machine.to_owned(),
        }
    }

    // The machine held off reads the words it was refused by, so what
    // makes them and what reads them are shown against each other.
    #[test]
    fn the_words_a_hold_refuses_by_say_until_when_to_the_machine_held_off() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let holds = || HeldOff(dir.path().to_owned());
        let now = Timestamp::now();
        holds().hold("skiff", 10, now).expect("skiff is held off");
        let until = holds().until("skiff", now).expect("the hold stands");
        let said = Holding::new(realm("work", "wren"), holds())
            .admit(&realm("work", "skiff").hello())
            .expect_err("skiff is refused while it is held off");
        assert_eq!(
            held_off_until(&said, "skiff", "wren", now),
            Some(until),
            "the words say until when skiff is held off: {said}"
        );
        assert_eq!(
            held_off_until(&said, "tern", "wren", now),
            None,
            "a hold of another machine holds nothing of this one"
        );
        assert_eq!(
            held_off_until(&said, "skiff", "tern", now),
            None,
            "nor does a word said on another machine than the one that refused"
        );
        assert_eq!(
            held_off_until(&said, "skiff", "wren", until),
            None,
            "a time that has come holds nothing"
        );
        let early = now - SignedDuration::from_mins(i64::from(HELD_OFF_MOST) + 1);
        assert_eq!(
            held_off_until(&said, "skiff", "wren", early),
            None,
            "nor does one further off than a hold can be set"
        );
        assert_eq!(
            held_off_until("skiff speaks another version", "skiff", "wren", now),
            None,
            "nor any other refusal"
        );
    }

    #[test]
    fn a_machine_of_the_same_realm_is_admitted() {
        let skiff = realm("work", "skiff");
        assert_eq!(skiff.admit(&realm("work", "kestrel").hello()), Ok(()));
    }

    #[test]
    fn another_version_says_both_and_which_machine_brings_them_level() {
        let skiff = realm("work", "skiff");
        let at = |version| Hello {
            version,
            ..realm("work", "kestrel").hello()
        };
        assert_eq!(
            skiff.admit(&at(VERSION + 1)),
            Err(format!(
                "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once skiff's mycelium is as new as kestrel's",
                VERSION + 1
            )),
            "a newer machine waits on this one"
        );
        assert_eq!(
            skiff.admit(&at(VERSION - 1)),
            Err(format!(
                "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once kestrel's mycelium is as new as skiff's",
                VERSION - 1
            )),
            "an older machine is the one to update"
        );
    }

    #[test]
    fn another_realm_this_machine_and_another_version_are_refused() {
        let skiff = realm("work", "skiff");
        for other in [
            realm("personal", "tern").hello(),
            realm("work", "skiff").hello(),
            Hello {
                version: VERSION + 1,
                ..realm("work", "kestrel").hello()
            },
        ] {
            assert!(skiff.admit(&other).is_err(), "{other:?} should be refused");
        }
    }
}
