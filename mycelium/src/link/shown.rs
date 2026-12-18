//! Shown: the sessions a room tells a home node of, living on a room it
//! links itself and that node doesn't. A home node linked every room
//! itself so that the list a person reads held every session, 73 links
//! on one laptop on 8 December 2026; a room that links the room beside
//! it can say who lives there instead.
//!
//! Such a word is kept here and nowhere else: in no store, so nothing
//! that judges reads it, neither what judges a carry arrived or never
//! left, a hold or a session ended, a start or a wake, a place's room,
//! a count, nor a purge. Only the node's answer to a client that asks
//! for these by a word of their own reads this
//! ([`crate::wire::Request::Shown`], [`Shown::beside`]): each client
//! that judges by the node's sessions asks for those, which hold none
//! of these. A machine gone wrong can so add false rows to a list and
//! nothing more, but this: the node counts a machine's rows as it says
//! which links it would let rest ([`Shown::told_by`]), and a machine that
//! tells of one is kept linked, since its rows go with its link. A false
//! row so keeps its teller's own link, which the teller could as well keep
//! by saying it holds a program; and a machine whose link is kept names the
//! machines its own link stands with, as it would kept by anything else.
//!
//! A row is taken only from a link reached as a worker's, of a machine
//! that worker said it links itself, that is neither the worker nor
//! this machine, that this node made or let in and links by no link of
//! its own now ([`Door`]). It says who a session is and nothing else,
//! as a stub does ([`super::stubs`]), with no fence: anything more is
//! refused whole, as is a row that lists more addresses than a
//! presence is judged by; one that lists more than a row keeps is
//! kept by the eight a machine of this build would have said
//! ([`row_says`]). What is kept is built field by field, with the machine
//! that told it as [`TOLD_BY`] and when this node heard it as its `at`,
//! which a stub says none of and a list needs. It stands for no session
//! this node holds: one is refused whose id a record of a session gone
//! says, or whose id or an address it says is a name a presence held here
//! goes by, its id or an address, in either case; and one held is listed no
//! longer where a session comes to be held by either, or its machine by a
//! link of this node's own. A machine's newest word of a session is the one
//! that stands: where that is refused, what it said before goes too.
//!
//! A machine tells such a word only to the end that made it, and only where
//! that end said it takes one ([`super::membership::Hello::lists`],
//! [`stubs::beside`]); and the node says back to a machine which of the
//! machines it links the node's own links reach too, so it is told of no
//! session it hears of itself.
//!
//! It leaves as its teller says it ended, says it links the machine no
//! longer, or ends its link: no end is noted, and its coming takes
//! back none. One teller is kept [`super::stubs::MOST_FROM`] of one
//! machine and [`OF_ONE_MOST`] in all, and all tellers
//! [`super::stubs::TOLD_MOST`], each counted here alone, so none of it
//! takes the place of a session a machine tells of itself.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Map, Value, json};

use super::stubs::{self, RELAYED_FROM};
use crate::record::{Session, State};
use crate::store::{Presence, Store};

/// The field naming the machine that told a row, which only a home
/// node writes, into no file.
pub const TOLD_BY: &str = "toldBy";

/// The most rows kept from one teller, of every machine it tells of.
pub const OF_ONE_MOST: usize = 1024;

/// The most addresses a row says, the most a teller may say of one
/// session, which is as many as a presence is judged by, and the
/// longest an id or an address may be, in bytes.
const ADDRESSES_MOST: usize = 8;
const SAID_MOST: usize = crate::forage::LISTED_MOST;
const NAME_LONGEST: usize = 128;

/// Those of `addresses`, what a room would tell its maker `session`
/// goes by in the order its session lists them, that one row may say
/// ([`ADDRESSES_MOST`]): the first, its own and the newest of the
/// rest, as a presence is judged by more ([`crate::forage::kept_of`]).
/// A maker built before 11 December 2026 refuses a row that says
/// more, so a room cuts its row before it tells, and a room built
/// before then tells all a session is judged by, so a maker cuts
/// what it is told the same way ([`told`]): either end of an older
/// build, a session that has taken a ninth name is told still.
pub(super) fn row_says(session: &str, addresses: &[String]) -> Vec<String> {
    let all: Vec<&str> = addresses.iter().map(String::as_str).collect();
    (crate::forage::kept_of(session, &all, ADDRESSES_MOST).into_iter())
        .map(str::to_owned)
        .collect()
}

/// The fields a word of who a session is may say.
const SAYS: [&str; 6] = [
    "session",
    "addresses",
    "groups",
    RELAYED_FROM,
    "state",
    "title",
];

/// One session told: the machine it is said to live on, and who it is.
#[derive(Clone)]
struct Row {
    machine: String,
    addresses: Vec<String>,
    body: Arc<Value>,
}

/// What one machine tells: its rows by session, and which of its
/// links tells them, the one begun last.
struct Tells {
    link: u64,
    rows: BTreeMap<String, Row>,
}

/// Every row kept, by teller, and how many links have told.
#[derive(Default)]
struct Table {
    links: u64,
    tellers: BTreeMap<String, Tells>,
}

/// Every row kept, by teller and then by session.
#[derive(Clone, Default)]
pub struct Shown(Arc<Mutex<Table>>);

impl Shown {
    /// What `teller`, a machine a link reaches, tells from now until
    /// what this answers is dropped, as its link ends. What a link of
    /// its machine's begun before told goes now, and that link tells
    /// no more: a machine tells over one link, the last begun.
    #[must_use]
    pub fn teller(&self, teller: &str) -> Teller {
        let mut table = self.told();
        table.links += 1;
        let (link, rows) = (table.links, BTreeMap::new());
        (table.tellers).insert(teller.to_owned(), Tells { link, rows });
        Teller {
            shown: self.clone(),
            name: teller.to_owned(),
            link,
            cut_said: AtomicBool::new(false),
        }
    }

    /// How many sessions `teller` tells of now on a machine that is
    /// none of `linked`, those a link of this node's own reaches: the
    /// rows that hang on its link alone, and go as that link ends. A
    /// row of a machine linked since it was told stays kept, and is
    /// listed no longer ([`Self::beside`]), so it is none of them. A
    /// row [`Self::beside`] leaves out for another reason, as one of
    /// a session this node has come to hold, is counted still, until
    /// its teller says the session again: the count errs toward a
    /// link kept.
    #[must_use]
    pub fn told_by(&self, teller: &str, linked: &BTreeSet<String>) -> usize {
        let told = self.told();
        let rows = told
            .tellers
            .get(teller)
            .into_iter()
            .flat_map(|tells| tells.rows.values());
        rows.filter(|row| !linked.contains(&row.machine)).count()
    }

    /// How many sessions are told of on `machine` now, by any teller:
    /// what a node that let its own link with `machine` rest dials it
    /// again by, and reads nothing else from.
    #[must_use]
    pub fn on(&self, machine: &str) -> usize {
        let told = self.told();
        let rows = told.tellers.values().flat_map(|tells| tells.rows.values());
        rows.filter(|row| row.machine == machine).count()
    }

    /// The rows to list after `held`, the sessions the node on `here`
    /// holds: each a session no row before it named, on a machine that
    /// isn't `here`, that isn't among those `linked` gives nor tells
    /// `held` of a session in reach itself, and whose id and addresses
    /// none of `held` goes by, by its id or an address, in either
    /// case. `linked` is asked only where a row is kept.
    #[must_use]
    pub fn beside(
        &self,
        held: &[Session],
        here: &str,
        linked: impl FnOnce() -> BTreeSet<String>,
    ) -> Vec<Session> {
        let told = self.told();
        if told.tellers.values().all(|tells| tells.rows.is_empty()) {
            return Vec::new();
        }
        let mut linked = linked();
        linked.extend(
            held.iter()
                .filter(|one| tells_itself(one))
                .map(|one| one.machine.clone()),
        );
        // Each name a session held goes by, its id among them, in
        // upper case: names are matched in either case, and a row
        // that says no address is listed by its id.
        let goes_by: HashSet<String> = (held.iter())
            .flat_map(|one| std::iter::once(&one.id[..]).chain(addresses_of(one)))
            .map(str::to_ascii_uppercase)
            .collect();
        let mut named = HashSet::new();
        let mut beside = Vec::new();
        for (session, row) in told.tellers.values().flat_map(|tells| &tells.rows) {
            let stands_for = std::iter::once(session)
                .chain(&row.addresses)
                .any(|one| goes_by.contains(&one.to_ascii_uppercase()));
            if row.machine == here || linked.contains(&row.machine) || stands_for {
                continue;
            }
            if !named.insert(&session[..]) {
                continue;
            }
            let presence = Presence {
                session: session.clone(),
                body: Arc::clone(&row.body),
                elsewhere: Some(row.machine.clone()),
                lives: true,
                unreachable_since: None,
            };
            beside.extend(crate::mesh::session(&presence, here));
        }
        beside
    }

    fn told(&self) -> std::sync::MutexGuard<'_, Table> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Whether `session` is one its own machine tells this node of, in
/// reach: its machine is then linked by a link of this node's own.
fn tells_itself(session: &Session) -> bool {
    !matches!(session.state, State::Ended | State::Unreachable)
        && session.presence.get(RELAYED_FROM).is_none()
}

/// Each address `session` goes by, as listed and as its presence says.
fn addresses_of(session: &Session) -> impl Iterator<Item = &str> {
    let said = session.presence.get("addresses").and_then(Value::as_array);
    std::iter::once(&session.address[..])
        .chain(said.into_iter().flatten().filter_map(Value::as_str))
}

/// One machine's rows: what its link's end keeps and lets go.
pub struct Teller {
    shown: Shown,
    name: String,
    /// Which of its machine's links this is ([`Shown::teller`]).
    link: u64,
    /// Whether its link's log has said it tells more addresses than
    /// a row keeps ([`Self::first_cut`]).
    cut_said: AtomicBool,
}

impl Teller {
    /// Keeps `told` in place of what this teller said of its session
    /// before, or answers why it is one row too many, in words that
    /// end a log line.
    pub fn keep(&self, told: Told) -> Result<(), String> {
        let mut all = self.shown.told();
        let kept: usize = all.tellers.values().map(|tells| tells.rows.len()).sum();
        let machine = &told.machine;
        let Some(mine) = Self::mine(&mut all, &self.name, self.link) else {
            return Err(format!(
                "as living on {machine}, over a link a later one of its machine's tells in place of"
            ));
        };
        let new = !mine.contains_key(&told.session);
        let of_machine = mine
            .iter()
            .filter(|(session, row)| row.machine == *machine && **session != told.session)
            .count();
        if of_machine >= stubs::MOST_FROM {
            return Err(format!(
                "as living on {machine}, {} of whose sessions are kept from it already",
                stubs::MOST_FROM
            ));
        }
        if new && mine.len() >= OF_ONE_MOST {
            return Err(format!(
                "as living on {machine}, {OF_ONE_MOST} sessions being kept from it already"
            ));
        }
        if new && kept >= stubs::TOLD_MOST {
            return Err(format!(
                "as living on {machine}, {} sessions being kept from every machine already",
                stubs::TOLD_MOST
            ));
        }
        let row = Row {
            machine: told.machine,
            addresses: told.addresses,
            body: Arc::new(told.body),
        };
        mine.insert(told.session, row);
        Ok(())
    }

    /// This teller's rows in `all`, where its link is still the one
    /// that tells for its machine.
    fn mine<'a>(
        all: &'a mut Table,
        name: &str,
        link: u64,
    ) -> Option<&'a mut BTreeMap<String, Row>> {
        let tells = all
            .tellers
            .get_mut(name)
            .filter(|tells| tells.link == link)?;
        Some(&mut tells.rows)
    }

    /// Whether no row of this teller's was said to be cut before, as
    /// it is from now ([`Told::cut`]): a machine that tells more addresses
    /// than a row keeps tells so of each such session at each move of its
    /// state, and the log says it once a link.
    pub fn first_cut(&self) -> bool {
        !self.cut_said.swap(true, Ordering::Relaxed)
    }

    /// Lets go of what this teller said of `session`, if it said any.
    pub fn forget(&self, session: &str) {
        if let Some(mine) = Self::mine(&mut self.shown.told(), &self.name, self.link) {
            mine.remove(session);
        }
    }

    /// Lets go of each row of a machine not among `links`, those this
    /// teller says it links itself now.
    pub fn keep_only(&self, links: &BTreeSet<String>) {
        if let Some(mine) = Self::mine(&mut self.shown.told(), &self.name, self.link) {
            mine.retain(|_, row| links.contains(&row.machine));
        }
    }
}

impl Drop for Teller {
    fn drop(&mut self) {
        let mut all = self.shown.told();
        if Self::mine(&mut all, &self.name, self.link).is_some() {
            all.tellers.remove(&self.name);
        }
    }
}

/// What a link's end knows as a worker tells it of a session living
/// elsewhere: who is at each end, and the machines the worker said it
/// links itself.
#[derive(Clone, Copy)]
pub struct Door<'a> {
    /// This machine.
    pub here: &'a str,
    /// The worker, by the name its link was let in under.
    pub teller: &'a str,
    /// The machines it said it links itself.
    pub links: &'a BTreeSet<String>,
}

/// A word of who a session is, as [`told`] took it: what is kept.
pub struct Told {
    session: String,
    machine: String,
    addresses: Vec<String>,
    /// How many addresses its teller said, those kept among them.
    said: usize,
    body: Value,
}

/// Takes `body`, what the worker at `door` says of `session` as living
/// on another machine, where it says who that session is and nothing
/// else (`bare`: the frame held no lease, holder or starter beside
/// it, no holds stood in before and no return), names a machine the
/// worker said it links, neither end of this
/// link, that is in this node's `book`. Answers why not otherwise, in
/// words that end a log line that began with who told of which
/// session. Of more addresses than a row says, each one an address
/// may be, the row keeps those a machine of this build would have told
/// ([`row_says`], [`Told::cut`]); more than a presence is judged by
/// are refused uncounted past their number, since no node says so
/// many and a frame's size would else be all that bounds the walk.
/// Nothing here reads what the node holds, so a word in the wrong
/// shape costs no reading ([`Told::heard_here`], [`Told::held_as`]).
pub fn told(
    (session, body, bare): (&str, &Value, bool),
    door: Door<'_>,
    book: impl Fn(&str) -> bool,
) -> Result<Told, String> {
    let fields = body.as_object().ok_or("in what is no word of a session")?;
    let machine = fields
        .get(RELAYED_FROM)
        .and_then(Value::as_str)
        .ok_or("as living on no machine it names")?;
    if !bare || fields.keys().any(|field| !SAYS.contains(&&field[..])) {
        return Err(format!(
            "as living on {machine}, saying more than who it is, which only its own machine may"
        ));
    }
    let named = |name: &str| !name.is_empty() && name.len() <= NAME_LONGEST;
    if fields.get("session").and_then(Value::as_str) != Some(session) || !named(session) {
        return Err(format!(
            "as living on {machine}, under an id that isn't the one it says"
        ));
    }
    let listed = |field: &str| fields.get(field).and_then(Value::as_array);
    let said = listed("addresses").map_or(0, Vec::len);
    if said > SAID_MOST {
        return Err(format!(
            "as living on {machine}, by {said} addresses, more than the {SAID_MOST} a session \
             is judged by"
        ));
    }
    let addresses: Option<Vec<String>> = listed("addresses").and_then(|said| {
        (said.iter())
            .map(|one| one.as_str().filter(|one| named(one)).map(str::to_owned))
            .collect()
    });
    let Some(addresses) = addresses else {
        return Err(format!(
            "as living on {machine}, with no list of the addresses it goes by"
        ));
    };
    let addresses = row_says(session, &addresses);
    if listed("groups").is_none_or(|groups| !groups.is_empty()) {
        return Err(format!(
            "as living on {machine}, in a group, which only its own machine may say"
        ));
    }
    if machine == door.here || machine == door.teller {
        return Err(format!("as living on {machine}, an end of this link"));
    }
    if !door.links.contains(machine) {
        return Err(format!(
            "as living on {machine}, which it never said it links itself"
        ));
    }
    if !book(machine) {
        return Err(format!(
            "as living on {machine}, which this node neither made nor let in"
        ));
    }
    let mut kept = Map::new();
    kept.insert("session".to_owned(), json!(session));
    kept.insert("addresses".to_owned(), json!(addresses));
    kept.insert("groups".to_owned(), json!([]));
    kept.insert(RELAYED_FROM.to_owned(), json!(machine));
    kept.insert(TOLD_BY.to_owned(), json!(door.teller));
    // When this node heard it: a stub says no time, and a session
    // that says none is listed by no reader.
    kept.insert("at".to_owned(), json!(jiff::Timestamp::now().to_string()));
    for field in ["state", "title"] {
        if let Some(said) = fields.get(field).and_then(Value::as_str) {
            kept.insert(field.to_owned(), json!(stubs::shown(said)));
        }
    }
    Ok(Told {
        session: session.to_owned(),
        machine: machine.to_owned(),
        addresses,
        said,
        body: Value::Object(kept),
    })
}

impl Told {
    /// How this row keeps fewer addresses than its teller said, where
    /// it does, in words that go on a log line that began with who
    /// told of which session: how many were said and how many are
    /// kept. A room built before 11 December 2026 tells so.
    #[must_use]
    pub fn cut(&self) -> Option<String> {
        let (said, kept, machine) = (self.said, self.addresses.len(), &self.machine);
        (said > kept).then(|| {
            format!(
                "as living on {machine} by {said} addresses, and its row keeps {kept}, the \
                 first, its own and the newest"
            )
        })
    }

    /// Whether a link of this node's own says who lives on its
    /// machine, where `linked` says one reaches it now: the word is
    /// let go then with nothing said, since its machine tells of each
    /// machine it links until it hears which this node reaches.
    #[must_use]
    pub fn heard_here(&self, linked: impl Fn(&str) -> bool) -> bool {
        linked(&self.machine)
    }

    /// Why this node holds the session already, where it does: a
    /// presence among `held` is of its id, or `gone` holds its id, or
    /// a presence held goes by a name it goes by. A session goes by
    /// its id and by each address it says, in either case
    /// ([`crate::record::Session::goes_by`]), and one that says no
    /// address is listed by its id, so each of the two is weighed
    /// against both.
    #[must_use]
    pub fn held_as(&self, held: &[Presence], gone: &HashSet<String>) -> Option<String> {
        let mine = || std::iter::once(&self.session).chain(&self.addresses);
        let goes_by = |presence: &Presence| {
            let said = presence.body.get("addresses").and_then(Value::as_array);
            std::iter::once(&presence.session[..])
                .chain(said.into_iter().flatten().filter_map(Value::as_str))
                .any(|one| mine().any(|mine| mine.eq_ignore_ascii_case(one)))
        };
        let machine = &self.machine;
        if held.iter().any(|presence| presence.session == self.session) {
            Some(format!("as living on {machine}, a session this node holds"))
        } else if gone.contains(&self.session) {
            Some(format!(
                "as living on {machine}, a session this node holds as gone"
            ))
        } else if held.iter().any(goes_by) {
            Some(format!(
                "as living on {machine}, by an address a session this node holds goes by"
            ))
        } else {
            None
        }
    }
}

/// The ids of the sessions a store holds as gone, read again only once
/// presence moved there.
#[derive(Default)]
pub struct Gone {
    read_at: Option<u64>,
    ids: Arc<HashSet<String>>,
}

impl Gone {
    /// Those read when presence had `moved` so far, if any were.
    #[must_use]
    pub fn read_at(&self, moved: u64) -> Option<Arc<HashSet<String>>> {
        (self.read_at == Some(moved)).then(|| Arc::clone(&self.ids))
    }

    /// Reads those `store` holds, to keep as read when presence had
    /// `moved` so far ([`Self::keep`]): away from a link's own
    /// thread, since it reads files.
    #[must_use]
    pub fn read(store: &impl Store) -> HashSet<String> {
        (store.gone_when().into_iter())
            .map(|gone| gone.session)
            .collect()
    }

    /// Keeps `ids` as read when presence had `moved` so far.
    pub fn keep(&mut self, moved: u64, ids: HashSet<String>) -> Arc<HashSet<String>> {
        self.ids = Arc::new(ids);
        self.read_at = Some(moved);
        Arc::clone(&self.ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Written, memory};

    // A link asks which sessions are gone each time presence moved
    // since it last did: by their ids alone, which the store keeps
    // beside what each presence says, so none is read.
    #[test]
    fn the_ids_of_the_sessions_gone_are_read_with_no_presence_read() {
        let store = memory::Memory::default();
        for session in ["s-tern", "s-gull"] {
            let said = json!({"session": session, "addresses": []});
            store
                .put_presence(session, "tern", &said)
                .expect("its link keeps it");
            store
                .remove_presence(session, "tern")
                .expect("its link lets it go");
        }
        let before = Written::reads();
        let ids = Gone::read(&store);
        assert_eq!(Written::reads(), before, "no presence is read for an id");
        assert_eq!(
            ids,
            HashSet::from(["s-tern".to_owned(), "s-gull".to_owned()]),
            "each session let go, by its id"
        );
    }
}
