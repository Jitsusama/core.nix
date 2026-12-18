//! Where the sessions of every machine known live: all of what a
//! message is judged by that is the same over every link, kept on
//! the node's one thread and moved from one reading of presence to
//! the next by what changed between the two.
//!
//! Built whole, it reads every presence: its names parsed, folded
//! and counted. A node holding thousands of sessions hears one of
//! them say its presence again many times a second, each a reading
//! of its own, so built anew for each reading a message's judging
//! cost the more for every session held, and that over every link.
//! So what each presence gave is kept beside what is known
//! ([`Share`]), and a reading is walked beside the one before it: a
//! presence whose body is the one read before, marked as it was,
//! costs a compare, and only one that moved, came or went is read.
//! Each name is counted once for every presence that gives it
//! ([`Counted`]), so one presence's share is taken back without
//! asking what the others gave.
//!
//! A link asks it as it judges a message and as it tells of presence,
//! where the stubs it tells are made by how many sessions standing go
//! by each name ([`Known::standing_as`]): whichever asks first of a
//! reading moves what is known to it, and neither builds it whole
//! while what is kept stands.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

use super::{Target, UNREACHED_STILL_COUNTS, group_written};
use crate::forage;
use crate::link::presence::heard::names::{long_gone, names_lapse};
use crate::link::stubs;
use crate::mesh::within;
use crate::store::{Presence, Reading, folders};

/// Names, each counted once for every presence that gives it and
/// held only while one does.
#[derive(Debug, Default, Clone)]
struct Counted(HashMap<Arc<str>, usize>);

impl Counted {
    /// Counts `name` once more where a presence `gives` it, and once
    /// fewer where one gives it no longer.
    fn count(&mut self, name: &Arc<str>, gives: bool) {
        if gives {
            *self.0.entry(Arc::clone(name)).or_default() += 1;
        } else if let Some(times) = self.0.get_mut(name) {
            *times = times.saturating_sub(1);
            if *times == 0 {
                self.0.remove(name);
            }
        }
    }

    /// How many presences give `name`.
    fn given(&self, name: &str) -> usize {
        self.0.get(name).copied().unwrap_or_default()
    }

    /// Whether any presence gives `name`.
    fn holds(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
}

/// The number last given to a count of who goes by what
/// ([`Known::named`]), over every thread, so no two counts that
/// differ bear one number.
static NAMED: AtomicU64 = AtomicU64::new(0);

/// A number no count of who goes by what has borne.
fn named_anew() -> u64 {
    NAMED.fetch_add(1, Ordering::Relaxed) + 1
}

/// The addresses and groups of some machine's sessions, as presences name
/// them: addresses upper case and groups as the mesh reads them
/// ([`group_written`]), as targets are matched.
#[derive(Debug, Default, Clone)]
pub(super) struct Members {
    /// The addresses they list.
    addresses: Counted,
    /// The groups they list.
    groups: Counted,
}

impl Members {
    /// Counts the addresses and groups of `share`, a presence's, among
    /// these where it `gives` them, and out where it does no longer.
    fn count(&mut self, share: &Share, gives: bool) {
        for address in &share.addresses {
            self.addresses.count(address, gives);
        }
        for group in &share.groups {
            self.groups.count(group, gives);
        }
    }

    /// Whether one of these lists `address`, upper case.
    pub(super) fn lists(&self, address: &str) -> bool {
        self.addresses.holds(address)
    }

    /// Whether `target`, a message's, names one of these.
    pub(super) fn named(&self, target: &Target) -> bool {
        match target {
            Target::Address(address) => self.lists(address),
            Target::Group(group) => self.groups.0.keys().any(|member| within(member, group)),
        }
    }

    /// Whether these are of no presence at all.
    fn is_empty(&self) -> bool {
        self.addresses.0.is_empty() && self.groups.0.is_empty()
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

/// What one presence gives to what is known, with what it was read
/// of, so a reading that holds the presence unmoved reads nothing of
/// it and one that doesn't can take back just what it gave.
#[derive(Debug)]
struct Share {
    /// The session it is of.
    session: String,
    /// The machine that sent it, none for this machine's own.
    machine: Option<Arc<str>>,
    /// What it said: the store shares a body with every reading
    /// until its file changes, so the same body says the same names.
    body: Arc<Value>,
    /// Whether its session lived, as the reading marked it.
    lives: bool,
    /// Since when its machine was out of reach, as the reading
    /// marked it.
    out_since: Option<i64>,
    /// The addresses it lists, upper case. An address's case is
    /// folded as ASCII alone, as names are compared everywhere else,
    /// so no spelling folds by Unicode into another session's address.
    addresses: Vec<Arc<str>>,
    /// The groups it lists, as they are matched ([`group_written`]).
    groups: Vec<Arc<str>>,
    /// The addresses its session holds against a worker's word,
    /// upper case: those it is judged by ([`forage::judged_by`]),
    /// where it stands and its machine isn't long gone.
    held: Vec<Arc<str>>,
    /// The names its session goes by, upper case, each once: its
    /// id for as long as the store keeps it standing, and with it
    /// those it holds ([`Known::standing_as`]).
    goes_by: Vec<Arc<str>>,
    /// The machine it holds them on, none for this one: for a stub
    /// another node told of it, the machine that node named
    /// ([`stubs::RELAYED_FROM`]).
    on: Option<Arc<str>>,
    /// Whether its machine was out of reach too long for it to count
    /// anywhere ([`UNREACHED_STILL_COUNTS`]).
    beyond: bool,
    /// When the same presence would first give something else: its
    /// machine has been out of reach too long to count, or its
    /// session holds its names no longer ([`names_lapse`]).
    lapses: i64,
}

impl Share {
    /// What `presence` gives at `now`.
    fn of(presence: &Presence, now: i64) -> Self {
        #[cfg(test)]
        crate::link::built::one("lives read");
        let body = &presence.body;
        let out = presence.unreachable_since;
        let beyond = out.is_some_and(|since| now.saturating_sub(since) >= UNREACHED_STILL_COUNTS);
        let counts_until =
            (out.filter(|_| !beyond)).map(|since| since.saturating_add(UNREACHED_STILL_COUNTS));
        let holds_until = names_lapse(std::slice::from_ref(presence), now);
        let holds = crate::link::stands(presence) && !long_gone(presence, now);
        let listed = body.get("addresses").unwrap_or(&Value::Null);
        let judged = holds.then(|| forage::judged_by(&presence.session, listed));
        let held: Vec<Arc<str>> = (judged.iter().flatten())
            .map(|address| Arc::from(address.to_ascii_uppercase()))
            .collect();
        let mut goes_by: Vec<Arc<str>> = Vec::new();
        if crate::link::kept_standing(presence) {
            let id: Arc<str> = Arc::from(presence.session.to_ascii_uppercase());
            for name in held.iter().chain([&id]) {
                if !goes_by.contains(name) {
                    goes_by.push(Arc::clone(name));
                }
            }
        }
        let told = body.get(stubs::RELAYED_FROM).and_then(Value::as_str);
        let on = (presence.elsewhere.as_deref()).map(|sent| Arc::from(told.unwrap_or(sent)));
        Self {
            session: presence.session.clone(),
            machine: presence.elsewhere.as_deref().map(Arc::from),
            body: Arc::clone(body),
            lives: presence.lives,
            out_since: out,
            addresses: (names(body, "addresses").map(str::to_ascii_uppercase))
                .map(Arc::from)
                .collect(),
            groups: (names(body, "groups").map(group_written))
                .map(Arc::from)
                .collect(),
            held,
            goes_by,
            on: on.filter(|_| holds),
            beyond,
            lapses: (counts_until.into_iter().chain(holds_until))
                .min()
                .unwrap_or(i64::MAX),
        }
    }

    /// Whether this is of the session `presence` is of, sent by the
    /// machine that sent it.
    fn is_of(&self, presence: &Presence) -> bool {
        self.session == presence.session && self.machine.as_deref() == presence.elsewhere.as_deref()
    }

    /// Whether `presence`, of this share's session, says what it
    /// said and is marked as it was, so that it gives what this
    /// holds until this lapses.
    fn unmoved(&self, presence: &Presence) -> bool {
        Arc::ptr_eq(&self.body, &presence.body)
            && self.lives == presence.lives
            && self.out_since == presence.unreachable_since
    }
}

/// Where the sessions of every machine known live, as one reading
/// of presence holds them at one moment. It is worked out once for a
/// reading ([`known`]) and each link judges by it: a node's forty-six
/// links each building it of every presence, at each pass that judged
/// a message, spent 18.4% of its busiest thread so.
#[derive(Debug, Default, Clone)]
pub struct Known {
    /// Those of every presence this machine holds, its own included.
    anywhere: Members,
    /// Those of the presences each other machine sent, by its name.
    sent_by: HashMap<Arc<str>, Members>,
    /// Those of a machine that sent none.
    nobody: Members,
    /// The addresses of this machine's own sessions that live. One
    /// that has ended shows its address nowhere: a cell that ran here
    /// and runs on another machine now left such a row behind.
    here: Counted,
    /// The addresses of the sessions of each other machine out of
    /// reach too long to count above, by its name: a message goes by
    /// none of them, and each is still a session of that machine's
    /// and of no other ([`Self::shown_off`]).
    beyond: HashMap<Arc<str>, Counted>,
    /// The addresses, upper case, that sessions hold against a
    /// worker's word, each counted once for every session that holds
    /// it, on this machine or another ([`Self::held_elsewhere`]).
    held: Counted,
    /// Those of them held on each other machine, by its name.
    held_on: HashMap<Arc<str>, Counted>,
    /// How many sessions standing go by each name, upper case
    /// ([`Self::standing_as`]).
    standing: Counted,
    /// How many of them each other machine sent go by each name,
    /// by the machine's name ([`Self::goes_by_apart_from`]).
    standing_sent: HashMap<Arc<str>, Counted>,
    /// Which count of them this is ([`Self::named`]).
    named: u64,
    /// Whether the reading it is of came up short, so none read
    /// holding an address is not none there
    /// ([`Self::held_elsewhere`]).
    short: bool,
}

impl Known {
    /// Where the sessions of `presences` live at `now`. A presence from
    /// a machine no link has reached for [`UNREACHED_STILL_COUNTS`] counts
    /// nowhere, since it says only where its peer was, so a message for
    /// that peer goes as though no presence named it and a far end that
    /// can carry it on gets it, which a worker can't. One out of reach for
    /// less counts where it was, as its machine is likely only linking
    /// again. With it, what each of them gave, in their order.
    fn whole(presences: &[Presence], now: i64) -> (Self, Vec<Arc<Share>>) {
        #[cfg(test)]
        crate::link::built::one("lives");
        let mut known = Self {
            named: named_anew(),
            ..Self::default()
        };
        let shares: Vec<Arc<Share>> = (presences.iter())
            .map(|presence| Arc::new(Share::of(presence, now)))
            .collect();
        for share in &shares {
            known.count(share, true);
        }
        (known, shares)
    }

    /// Where the sessions of `presences` live at `now`, every one of
    /// them read ([`Self::whole`]): for a case that judges by them
    /// alone, whatever its thread keeps of a reading.
    #[cfg(test)]
    #[must_use]
    pub fn of(presences: &[Presence], now: i64) -> Self {
        Self::whole(presences, now).0
    }

    /// Counts what `share`, a presence's, `gives`, or takes it back
    /// where it gives it no longer: the addresses its session holds,
    /// for the machine it lives on; and its names, for the machine
    /// that sent it and for every machine, or, of a machine out of
    /// reach too long to count, its addresses as that machine's
    /// still.
    fn count(&mut self, share: &Share, gives: bool) {
        for name in &share.goes_by {
            self.standing.count(name, gives);
            if let Some(machine) = &share.machine {
                let sent = self.standing_sent.entry(Arc::clone(machine)).or_default();
                sent.count(name, gives);
            }
        }
        for address in &share.held {
            self.held.count(address, gives);
            if let Some(on) = &share.on {
                let there = self.held_on.entry(Arc::clone(on)).or_default();
                there.count(address, gives);
            }
        }
        if share.beyond {
            if let Some(machine) = &share.machine {
                let shown = self.beyond.entry(Arc::clone(machine)).or_default();
                for address in &share.addresses {
                    shown.count(address, gives);
                }
            }
            return;
        }
        if let Some(machine) = &share.machine {
            let sent = self.sent_by.entry(Arc::clone(machine)).or_default();
            sent.count(share, gives);
        } else if share.lives {
            for address in &share.addresses {
                self.here.count(address, gives);
            }
        }
        self.anywhere.count(share, gives);
    }

    /// Lets go of each machine no presence counts for any more, so
    /// what is kept of machines is bounded by those presences name,
    /// however many come and go while a node runs.
    fn tidy(&mut self) {
        self.sent_by.retain(|_, sent| !sent.is_empty());
        self.beyond.retain(|_, shown| !shown.0.is_empty());
        self.held_on.retain(|_, held| !held.0.is_empty());
        self.standing_sent.retain(|_, sent| !sent.0.is_empty());
    }

    /// Those of every presence this machine holds, its own included.
    pub(super) const fn anywhere(&self) -> &Members {
        &self.anywhere
    }

    /// Those whose presences `there`, a machine, sent.
    pub(super) fn sent(&self, there: &str) -> &Members {
        self.sent_by.get(there).unwrap_or(&self.nobody)
    }

    /// Whether a session going by `address` is shown on a machine
    /// other than `there`: this one, where it lives, or another whose
    /// presences this machine holds, however long that machine has
    /// been out of reach. It is what a lent machine's word of who
    /// started a hold of its own is judged by ([`crate::link`]): `there`
    /// may speak for its own sessions, and for an address shown
    /// nowhere, and for no other machine's. An address is compared as
    /// every address is, upper case by ASCII alone.
    #[must_use]
    pub fn shown_off(&self, address: &str, there: &str) -> bool {
        let address = address.to_ascii_uppercase();
        let off = |machine: &Arc<str>| **machine != *there;
        self.here.holds(&address)
            || (self.sent_by.iter()).any(|(machine, sent)| off(machine) && sent.lists(&address))
            || (self.beyond.iter()).any(|(machine, shown)| off(machine) && shown.holds(&address))
    }

    /// Whether a session living on this machine goes by `address`,
    /// compared as [`Self::shown_off`] compares one.
    #[must_use]
    pub fn shown_here(&self, address: &str) -> bool {
        self.here.holds(&address.to_ascii_uppercase())
    }

    /// How many sessions standing go by `address`, upper case, as
    /// addresses are matched. A session the store keeps standing,
    /// living, parked this boot or woken here, goes by its own id
    /// whatever its word says of an end; one that stands and whose
    /// machine isn't long out of reach goes by each address it is
    /// judged by as well, as a name is held against a worker's word.
    /// A stub is told by the names no other such session goes by, so
    /// a lane kept with a name is told with it.
    pub(in crate::link) fn standing_as(&self, address: &str) -> usize {
        self.standing.given(address)
    }

    /// Whether a session standing that `there` didn't send goes by
    /// `name`, upper case: one of this machine's own, or one another
    /// machine sent. A worker's presence is held against those and
    /// no others ([`crate::link`]'s `taken_names`), and they go by
    /// a name exactly where they hold it against a worker's word,
    /// so where this says no of each name of a presence heard, no
    /// session standing need be asked what it answers to. It counts
    /// what the reading holds, short or whole, as that walk does.
    pub(in crate::link) fn goes_by_apart_from(&self, name: &str, there: &str) -> bool {
        let sent = (self.standing_sent.get(there)).map_or(0, |sent| sent.given(name));
        self.standing.given(name) > sent
    }

    /// Which count of who goes by what this is: the same number for
    /// as long as each name is gone by alone, or by more than one
    /// session, as it was, and another once any name passes between
    /// the two, whether a presence or the clock moved it. A stub is
    /// told by the names its session alone goes by, so while this
    /// stands a session that said nothing new is told by the names
    /// it was.
    pub(in crate::link) const fn named(&self) -> u64 {
        self.named
    }

    /// Whether no more than one session standing goes by `name`.
    fn alone(&self, name: &str) -> bool {
        self.standing.given(name) <= 1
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
    pub(super) fn held_elsewhere(&self, address: &str, there: &str) -> bool {
        let there = (self.held_on.get(there)).map_or(0, |held| held.given(address));
        self.short || self.held.given(address) > there
    }
}

/// What this thread last worked out of a reading, with what it
/// needs to work out the next from it.
#[derive(Debug)]
struct Kept {
    /// The reading it is of.
    id: u64,
    /// Where that reading's sessions live.
    known: Arc<Known>,
    /// What each presence of that reading gave, in its order.
    shares: Vec<Arc<Share>>,
    /// When the last of them was read: a share holds from when it
    /// was read, so all of them hold from then.
    from: i64,
    /// When the first of them lapses, so one built then would
    /// differ. A share taken back since may have been that first, so
    /// this is no later than the first lapse and may be before it:
    /// all is then built anew sooner than it need be, never later.
    until: i64,
    /// Whether this machine's boot, and when it began, had been read
    /// ([`boot_read`]) as these were worked out.
    boot: (bool, bool),
}

/// Whether this machine's boot has been read, and when it began: a
/// session that doesn't live is judged against both
/// ([`crate::link`]), and each is read at some moment after the node
/// starts, so what a presence gave before that moment may not be
/// what it gives after.
fn boot_read() -> (bool, bool) {
    (
        folders::boot_id().is_some(),
        folders::boot_began().is_some(),
    )
}

/// One reading walked beside what was kept of the one before it.
#[derive(Debug)]
struct Walk {
    /// When the reading is asked of.
    now: i64,
    /// What each presence of the reading gives, in its order.
    shares: Vec<Arc<Share>>,
    /// What was kept that no presence of the reading gives.
    gone: Vec<Arc<Share>>,
    /// What the reading gives that nothing kept did.
    come: Vec<Arc<Share>>,
}

impl Walk {
    /// Takes `presence`, the reading's next, beside `kept`, what the
    /// reading before held of its session where it held any: one
    /// unmoved gives what it gave, and any other is read.
    fn meets(&mut self, kept: Option<&Arc<Share>>, presence: &Presence) {
        if let Some(share) = kept {
            if share.unmoved(presence) {
                self.shares.push(Arc::clone(share));
                return;
            }
            self.gone.push(Arc::clone(share));
        }
        let share = Arc::new(Share::of(presence, self.now));
        self.come.push(Arc::clone(&share));
        self.shares.push(share);
    }
}

impl Kept {
    /// What is known of `reading` at `now`, every presence read.
    fn of(reading: &Reading, now: i64) -> Self {
        let (mut known, shares) = Known::whole(&reading.presences, now);
        known.short = !reading.whole;
        let lapses = shares.iter().map(|share| share.lapses).min();
        Self {
            id: reading.id,
            known: Arc::new(known),
            shares,
            from: now,
            until: lapses.unwrap_or(i64::MAX),
            boot: boot_read(),
        }
    }

    /// Whether one built of the same presences at `now` would hold what
    /// this does: no presence it counts has since been out of reach too
    /// long to count, and the clock hasn't gone back past its reading.
    const fn stands_at(&self, now: i64) -> bool {
        self.from <= now && now < self.until
    }

    /// Moves this, which stands at `now`, to `reading`, by what
    /// differs between it and the reading this was of; or says it
    /// can't, moving nothing, where this machine's boot has been
    /// read since ([`boot_read`]).
    ///
    /// A store reads its presences in one order, so the two are
    /// walked side by side: a session come or gone is stepped past
    /// where the one after it is the other reading's next, and from
    /// where the two part further the rest are matched by session
    /// and machine. A link may still judge by what was known of the
    /// reading before ([`super::Lives`]), so what is known is moved
    /// where it stands only while this holds it alone, and as a copy
    /// otherwise.
    fn moved_to(&mut self, reading: &Reading, now: i64) -> bool {
        if self.boot != boot_read() {
            return false;
        }
        #[cfg(test)]
        crate::link::built::one("lives");
        let (was, is) = (&self.shares, &reading.presences);
        let mut walk = Walk {
            now,
            shares: Vec::with_capacity(is.len()),
            gone: Vec::new(),
            come: Vec::new(),
        };
        let (mut stood, mut next) = (0, 0);
        while let (Some(share), Some(presence)) = (was.get(stood), is.get(next)) {
            if share.is_of(presence) {
                walk.meets(Some(share), presence);
                (stood, next) = (stood + 1, next + 1);
            } else if (was.get(stood + 1)).is_some_and(|after| after.is_of(presence)) {
                walk.gone.push(Arc::clone(share));
                stood += 1;
            } else if is.get(next + 1).is_some_and(|after| share.is_of(after)) {
                walk.meets(None, presence);
                next += 1;
            } else {
                break;
            }
        }
        let mut rest: HashMap<(&str, Option<&str>), &Arc<Share>> = HashMap::new();
        for share in was.iter().skip(stood) {
            let named = (share.session.as_str(), share.machine.as_deref());
            if let Some(twice) = rest.insert(named, share) {
                walk.gone.push(Arc::clone(twice));
            }
        }
        for presence in is.iter().skip(next) {
            let named = (presence.session.as_str(), presence.elsewhere.as_deref());
            walk.meets(rest.remove(&named), presence);
        }
        walk.gone.extend(rest.into_values().cloned());
        let Walk {
            shares, gone, come, ..
        } = walk;
        let short = !reading.whole;
        let stands = gone.is_empty() && come.is_empty() && self.known.short == short;
        if !stands {
            let known = Arc::make_mut(&mut self.known);
            let moved = (gone.iter().chain(&come)).flat_map(|share| &share.goes_by);
            let were: Vec<(&Arc<str>, bool)> =
                moved.map(|name| (name, known.alone(name))).collect();
            for share in &gone {
                known.count(share, false);
            }
            for share in &come {
                known.count(share, true);
            }
            let passed = |(name, alone): &(&Arc<str>, bool)| known.alone(name) != *alone;
            if were.iter().any(passed) {
                known.named = named_anew();
            }
            known.tidy();
            known.short = short;
        }
        let lapses = come.iter().map(|share| share.lapses).min();
        self.until = lapses.map_or(self.until, |first| first.min(self.until));
        (self.id, self.shares, self.from) = (reading.id, shares, now);
        true
    }
}

thread_local! {
    /// What this thread last worked out of a reading. A node's links
    /// share one thread, so they share this; a reading's id is never
    /// another's in its process.
    static KEPT: RefCell<Option<Kept>> = const { RefCell::new(None) };
}

/// Where the sessions of `reading` live at `now` ([`Known::whole`]),
/// worked out by the first on this thread to ask it of that reading
/// and shared with each that asks after, until the store reads
/// presence anew or a machine out of reach has been so too long to
/// count. Of a reading that follows another it is worked out from
/// what was known of that one, by what moved between the two
/// ([`Kept::moved_to`]), and built whole only where nothing known
/// stands: on a thread's first, once a presence lapses, and where the
/// clock has gone back. A reading that came up short may have left
/// out the session that holds an address ([`Known::held_elsewhere`]).
#[must_use]
pub fn known(reading: &Reading, now: i64) -> Arc<Known> {
    KEPT.with_borrow_mut(|kept| {
        if let Some(kept) = kept
            && kept.stands_at(now)
            && (kept.id == reading.id || kept.moved_to(reading, now))
        {
            return Arc::clone(&kept.known);
        }
        let made = Kept::of(reading, now);
        let known = Arc::clone(&made.known);
        *kept = Some(made);
        known
    })
}
