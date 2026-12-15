//! Messages where another account may write in `messages/`, as every
//! session of a worker machine may.
//!
//! There a file's name and words say nothing of who put it there, so the
//! folder is closed as `presence/` is ([`Folders::closes`]): each message
//! this account puts is written there as before and then as a copy in a
//! folder of its own, `messages-own/` beside the claims, and read back
//! from the copy alone, whatever stands in `messages/` under its name
//! since. A copy keeps its message's name, whichever folder the mesh has
//! moved the file to, and goes when the message is a week old.
//!
//! A file with no copy is judged once, and what is taken is kept as a
//! copy from then on. One of this account's that no other account may
//! write in place is taken where it bears a message's mark ([`marked`]),
//! as an end from before the copies wrote it. What stood in the folder
//! before it was first opened closed is kept a copy of the once, whoever
//! laid it ([`Folders::first_closed`]), and a file found for its group to
//! write later is judged as another account's. Another account's is taken
//! only where it bears that mark, speaks as a session held here and
//! nowhere else ([`Folders::held_here`]) and says no more than a worker's
//! session may ([`Folders::beyond`]): a harness lays such a line for its
//! own session. Any other is left where it lies, unread, and not listed
//! again while this process remembers it. A file is taken only once its
//! copy is kept, so none is judged twice to be read twice while its copy
//! stands: one of the account's own stamped over a week ago has its copy
//! let go within the hour, and is taken again as it is next asked for.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::sync::{Arc, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::Value;

use super::{Facts, Folders, day_of, id_parts, is_record_name, now, safe, sent_at};
use crate::group::Group;
use crate::listed::{LONGEST_GROUP, MOST_GROUPS};
use crate::mesh;
use crate::store::folder::{Folder, Stamp};
use crate::store::tidy::{KEPT, stamped};

mod copies;
mod puts;
pub(super) mod strict;

/// The most messages kept as refused, the last judged: one judged
/// before them is judged again when next asked for. A test's build
/// keeps few, so a test reaches the bound.
const REFUSED_MOST: usize = if cfg!(test) { 64 } else { 16_384 };

/// How far past this node's clock another account's file may be
/// stamped, in milliseconds: the minute a worker's node gives the
/// stamp of a message said through its socket. A copy goes by its
/// message's stamp, so one stamped further ahead would be kept that
/// much longer than its week.
const AHEAD: i64 = 60_000;

/// The most another account's file may hold to be taken, in bytes: a
/// copy is kept of each taken, in this account's own folder, so what a
/// session lays there is bounded as what it says through a socket is.
const LAID_MOST: usize = 256 * 1024;

/// How often a cause of refusals is said again, with how many it
/// refused since: a file refused today is then named today, without a
/// line a file.
const SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// How often the copies a week old are let go where a message is put
/// or taken, apart from the node's own tidy, which only a node that
/// serves workers runs.
const EXPIRES_EVERY: Duration = Duration::from_secs(60 * 60);

/// How often at most those watching are told again of the messages
/// left for the next ask.
const ASKED_EVERY: Duration = Duration::from_secs(60);

/// How the name of a write staged in the folder of copies ends.
const STAGED: &str = ".mycelium.tmp";

/// How long a write left staged among the copies is kept, in
/// milliseconds: a write is staged for an instant, so one an hour old
/// is a writer's that died, and where it is a copy's second name
/// ([`Folder::keep`]) the copy reads as none until it goes.
const STAGED_KEPT: i64 = 60 * 60 * 1000;

/// What a message says that only a node writes: where it was said or
/// heard, which realm it crossed from or is for, and that a link
/// here filed it. Until council 000136 (F2, F20) the last was taken
/// from any account, and a line laid saying it was heard on its own
/// machine and sent by no link.
const NODES_WORDS: [&str; 5] = [
    "worker",
    "heardFrom",
    "fromRealm",
    "forRealm",
    crate::store::FILED,
];

/// Why a file with no copy is no message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    /// It doesn't read as a record.
    Unread,
    /// It says a session, as a presence or a holding does.
    Session,
    /// It says it is another message than its name does.
    Another,
    /// Another account laid it, from nobody.
    Unsigned,
    /// Another account laid it, from a sender its id doesn't name.
    Misnamed,
    /// Another account laid it, its id stamped as no tidy reads a stamp.
    Unstamped,
    /// Another account laid it, stamped ahead of this node's clock.
    Ahead,
    /// Another account laid it, stamped over a week ago.
    Stale,
    /// Another account laid it, larger than [`LAID_MOST`].
    Large,
    /// Another account laid it, saying what no worker's session may.
    Beyond,
    /// Another account laid it, inviting beyond its session's quest.
    Invites,
    /// Another account laid it, as nobody held here.
    Unheld,
    /// Another account laid it, as a name a session elsewhere has too.
    Taken,
}

/// How many kinds of [`Why`] there are.
const CAUSES: usize = Why::Taken as usize + 1;

impl Why {
    /// The words the log gives for it.
    const fn words(self) -> &'static str {
        match self {
            Self::Unread => "it reads as no message",
            Self::Session => "it says a session, which no message does",
            Self::Another => "it says it is another message than its name does",
            Self::Unsigned => "another account laid it or may write it in place, from nobody",
            Self::Misnamed => {
                "another account laid it or may write it in place, from a sender its id \
                 doesn't name"
            }
            Self::Unstamped => {
                "another account laid it or may write it in place, under an id no tidy \
                 reads the time of, so a copy of it would go by no stamp"
            }
            Self::Ahead => {
                "another account laid it or may write it in place, stamped over a minute \
                 past this node's clock"
            }
            Self::Stale => {
                "another account laid it or may write it in place, stamped over a week \
                 before this node's clock"
            }
            Self::Large => {
                "another account laid it or may write it in place, larger than a laid \
                 message may be"
            }
            Self::Beyond => {
                "another account laid it or may write it in place, and it is of no shape \
                 the mesh knows, steers the machine, goes beyond a worker, withdraws \
                 another's, names more or longer targets than a worker's session may, \
                 carries an omni past a worker's bounds, or says a word only a node \
                 writes"
            }
            Self::Invites => {
                "another account laid it or may write it in place, and it invites to a \
                 group that is not its session's own quest"
            }
            Self::Unheld => {
                "another account laid it or may write it in place, and no session held \
                 here answers to its sender"
            }
            Self::Taken => {
                "another account laid it or may write it in place, and a session held \
                 elsewhere answers to its sender too"
            }
        }
    }
}

/// What stands in a closed folder under a message's name, with no copy.
enum Found {
    /// A file of this account's that bears a message's mark.
    Own(Vec<u8>),
    /// A file this account doesn't vouch for: another's, or its own
    /// without the mark.
    Unvouched(Vec<u8>),
    /// A file that can't be read for what it is: of two names, or one
    /// this account may not open.
    Unread,
    /// A file this account doesn't vouch for that holds more than
    /// [`LAID_MOST`], left unread.
    Large,
    /// Nothing, or a file that couldn't be read this once.
    Absent,
}

impl Found {
    /// What stands as `file` in the closed `folder`.
    fn of(folder: &Folder, file: &str) -> Self {
        // Its account alone mends a file made unreadable, this one's
        // or another's, so it is no file that couldn't be read this
        // once.
        let unread = |error: &io::Error| match error.kind() {
            io::ErrorKind::InvalidData | io::ErrorKind::PermissionDenied => Self::Unread,
            io::ErrorKind::FileTooLarge => Self::Large,
            _ => Self::Absent,
        };
        match folder.read(file) {
            Ok(Some(own)) => Self::Own(own),
            Ok(None) => Self::Absent,
            Err(error) if Folder::laid(&error) => match folder.stands_within(file, LAID_MOST) {
                Ok(Some(bytes)) => Self::Unvouched(bytes),
                Ok(None) => Self::Absent,
                Err(error) => unread(&error),
            },
            Err(error) => unread(&error),
        }
    }
}

/// That a file couldn't be judged this once, which says nothing of it.
struct Unjudged;

/// Whom the sessions this node holds a presence of answer to.
#[derive(Debug, Default)]
struct Answered {
    /// Each name a session held here answers to, lower-cased, with
    /// the group of each quest a presence answering to it names: two
    /// may answer to one name a while, as one started in another's
    /// place does.
    here: BTreeMap<String, BTreeSet<Group>>,
    /// Each name a session held elsewhere answers to, lower-cased.
    elsewhere: BTreeSet<String>,
}

/// The presences read to vouch for a sender, each by its file's name
/// and stamp, and whom their sessions answer to.
type Held = (Vec<(String, Option<Stamp>)>, Arc<Answered>);

/// What the log was told of one cause of refusals.
#[derive(Debug, Default, Clone)]
struct Told {
    /// When it was last said.
    last: Option<Instant>,
    /// How many files it refused since.
    since: u32,
    /// The last file it refused, and the words for why.
    latest: (String, &'static str),
}

/// Whether what was last said at `last` is due again, `every` having
/// passed or nothing said yet, and takes it as said now where it is.
fn due(last: &mut Option<Instant>, every: Duration) -> bool {
    let due = last.is_none_or(|last| last.elapsed() >= every);
    if due {
        *last = Some(Instant::now());
    }
    due
}

/// What a store keeps of the files in `messages/` it took none of.
#[derive(Debug, Default)]
pub(super) struct Laid {
    /// The messages refused, by their ids: each was judged once.
    refused: BTreeSet<String>,
    /// Those ids in the order they were judged, the first the next to
    /// be forgotten: an order no id's own words choose.
    judged: VecDeque<String>,
    /// What the log was told of each [`Why`], by its number.
    told: [Told; CAUSES],
    /// Whether the log was told that the bound was reached.
    forgot: bool,
    /// Whom the sessions held here answer to, as last read.
    held: Option<Held>,
    /// When the log was last told that a copy couldn't be kept.
    unkept: Option<Instant>,
    /// When the log was last told that what judges a file couldn't be
    /// read.
    unjudged: Option<Instant>,
    /// The messages left for the next ask since those watching were
    /// last told of such, and when they were.
    left: BTreeSet<String>,
    asked: Option<Instant>,
    /// When the log was last told that a file refused is the
    /// account's own.
    loose: Option<Instant>,
    /// Whether copies kept while `messages/` was closed still stand,
    /// where it is the account's alone now; unknown until looked for.
    lingers: Option<bool>,
    /// When the copies a week old were last let go off the node's tidy.
    expired: Option<Instant>,
    /// Whether `messages/` was closed when last opened.
    closed: Option<bool>,
}

/// Whether the file `name`, holding `bytes`, which no copy is kept of,
/// says what a message does: its `id` is the one its name is of, so it
/// stands for no other under a name it was given since, and it says no
/// `session`, as a presence and a holding do and no message put here
/// ever has.
pub(super) fn marked(name: &str, bytes: &[u8]) -> bool {
    let id = name.strip_suffix(".json");
    let said = serde_json::from_slice::<Value>(bytes).ok();
    id.zip(said)
        .is_some_and(|(id, said)| unmarked(id, &said).is_none())
}

/// Why `said`, which the file of the message `id` holds, bears no
/// message's mark; nothing where it does.
fn unmarked(id: &str, said: &Value) -> Option<Why> {
    if !said.is_object() {
        return Some(Why::Unread);
    }
    if said.get("session").is_some() {
        return Some(Why::Session);
    }
    (said.get("id").and_then(Value::as_str) != Some(id)).then_some(Why::Another)
}

/// Whom `said`, a file another account laid as the message `id`,
/// speaks as, at `now`: the sender it says, where it bears a message's
/// mark, its id names that sender and is stamped as a tidy reads a
/// stamp ([`stamped`]), no more than [`AHEAD`] past `now` nor over
/// [`KEPT`] before it: a copy kept of one stamped otherwise would go
/// by no stamp, or as it is kept, its file judged again each hour.
fn speaks_as<'said>(id: &str, said: &'said Value, now: i64) -> Result<&'said str, Why> {
    if let Some(why) = unmarked(id, said) {
        return Err(why);
    }
    let from = (said.get("from").and_then(Value::as_str)).ok_or(Why::Unsigned)?;
    let named = id_parts(id).map(|(_, named, _)| named);
    if !named.is_some_and(|named| named.eq_ignore_ascii_case(from)) {
        return Err(Why::Misnamed);
    }
    match stamped(&format!("{id}.json")) {
        None => Err(Why::Unstamped),
        Some((_, at)) if at > now + AHEAD => Err(Why::Ahead),
        Some((_, at)) if at < now - KEPT => Err(Why::Stale),
        Some(_) => Ok(from),
    }
}

/// Whether `said` names more targets, or a longer one, than a worker's
/// session may through its node's socket, where every one is judged
/// against every member by each link and watch that carries it.
fn outnumbers(said: &Value) -> bool {
    let long = |target: &Value| target.as_str().is_some_and(|one| one.len() > LONGEST_GROUP);
    (said.get("to").and_then(Value::as_array))
        .is_some_and(|to| to.len() > MOST_GROUPS || to.iter().any(long))
}

/// The quest's group a presence that says `body` names as its own, as
/// a worker's socket reads one.
fn quest_of(body: &Value) -> Option<Group> {
    let quest = body.get("quest").and_then(Value::as_str)?;
    let tail = quest.rsplit('-').next()?;
    mesh::group_for(&format!("#quest/{}", tail.to_lowercase()))
}

/// The names a session `session` whose presence says `body` answers
/// to, lower-cased: its id and the addresses its presence is judged
/// by ([`crate::forage::judged_by`]).
fn answers_to(session: &str, body: &Value) -> impl Iterator<Item = String> {
    let listed = body.get("addresses").unwrap_or(&Value::Null);
    let listed = crate::forage::judged_by(session, listed);
    std::iter::once(session.to_owned())
        .chain(listed)
        .map(|name| name.to_ascii_lowercase())
}

impl Folders {
    /// What is kept of the files in `messages/` taken as none.
    fn laid(&self) -> MutexGuard<'_, Laid> {
        // Each change is whole: an id kept, a bit set, a reading put.
        self.laid.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The folder of the day the message `id` says it was sent on, in
    /// `messages`, closed as that is; none where it isn't there.
    fn day_closed(&self, messages: &Folder, id: &str) -> Option<Folder> {
        let day = messages.folder(&day_of(sent_at(id)?)?).ok()?;
        self.closes(day, "messages").ok()
    }

    /// The message `id`, whose file is `file`, in the closed folder
    /// `messages`: what its copy holds, whatever stands under its
    /// name, and with no copy what its file holds where that is taken
    /// ([`Self::judged`]). A file of this account's that bears a
    /// message's mark is the one judged, at the top or in its day's
    /// folder, so none another account lays under its id stands in
    /// its way; with none, the first file there is, the top's before
    /// the day's. One refused before is not read again.
    pub(super) fn taken(&self, messages: &Folder, id: &str, file: &str) -> Option<Value> {
        if let Some(said) = Self::copy_of(messages, id, file).ok()? {
            self.forgets(id);
            return Some(said);
        }
        if self.laid().refused.contains(id) {
            return None;
        }
        let day = self.day_closed(messages, id);
        let folders: Vec<&Folder> = std::iter::once(messages).chain(day.as_ref()).collect();
        let mut found: Vec<Found> = (folders.iter())
            .map(|folder| Found::of(folder, file))
            .collect();
        let own = (found.iter()).position(|found| matches!(found, Found::Own(_)));
        let first = || (found.iter()).position(|found| !matches!(found, Found::Absent));
        let at = own.or_else(first)?;
        self.judged(folders[at], id, file, found.swap_remove(at))
    }

    /// What the copy kept of the message `id`, whose file is `file`,
    /// says; none where none is kept. Every copy is kept of what read
    /// as a message, so one that doesn't was cut short as it was
    /// written: it is let go and said, and is none, for whoever asks,
    /// since left it would hide its message for the week.
    fn copy_of(messages: &Folder, id: &str, file: &str) -> io::Result<Option<Value>> {
        let Some(kept) = messages.kept(file)? else {
            return Ok(None);
        };
        if let Ok(said) = serde_json::from_slice(&kept) {
            return Ok(Some(said));
        }
        messages.unkeep(file)?;
        said!(
            "the copy kept of the message {id} reads as no message, as one cut \
             short as it was written does, so it is let go and what stands under \
             its name is judged afresh"
        );
        Ok(None)
    }

    /// What the message `id` says, where this account vouches for it
    /// without judging a file: by its copy, or by a file of its own
    /// that bears a message's mark, at the top of `messages` or in its
    /// day's folder. For a file that answers it, so judging one file
    /// never judges another. It fails where a copy or a file of this
    /// account's couldn't be read this once, which says nothing of
    /// what the message is.
    fn earlier(&self, messages: &Folder, id: &str) -> io::Result<Option<Value>> {
        let Ok(name) = safe(id) else {
            return Ok(None);
        };
        let file = format!("{name}.json");
        // The copy first, then a file of this account's with none; a
        // file it doesn't vouch for is none.
        if let Some(said) = Self::copy_of(messages, id, &file)? {
            return Ok(Some(said));
        }
        let own = |folder: &Folder| match folder.read(&file) {
            Err(error) if Folder::laid(&error) => Ok(None),
            read => read,
        };
        let said = match own(messages)? {
            None => match self.day_closed(messages, id) {
                Some(day) => own(&day)?,
                None => None,
            },
            said => said,
        };
        Ok(said.and_then(|said| serde_json::from_slice(&said).ok()))
    }

    /// Judges `found`, what stands as the file `file` of the message
    /// `id` in the closed `folder` with no copy kept of it: what it
    /// says where it is taken, of which a copy is kept first, and
    /// nothing where it is refused, which is kept too and said
    /// ([`Self::refuses`]). It is this account's and bears a message's
    /// mark, or another's that does and speaks within a worker's reach
    /// as a session held here ([`Self::refused`]). A file that
    /// couldn't be read, or judged, this once is left for the next
    /// ask, as is one no copy could be kept of: taken with none, it
    /// would be judged again at each read and could say something else
    /// each time. Where a copy was kept of the name meanwhile, as the
    /// node's own word put under it is, that copy is the message.
    fn judged(&self, folder: &Folder, id: &str, file: &str, found: Found) -> Option<Value> {
        let (bytes, own) = match found {
            Found::Own(bytes) => (bytes, true),
            Found::Unvouched(bytes) => (bytes, false),
            Found::Unread => {
                self.refuses(id, Why::Unread);
                return None;
            }
            Found::Large => {
                self.refuses(id, Why::Large);
                return None;
            }
            Found::Absent => return None,
        };
        if !own && bytes.len() > LAID_MOST {
            self.refuses(id, Why::Large);
            return None;
        }
        let Ok(said) = serde_json::from_slice::<Value>(&bytes) else {
            self.refuses(id, Why::Unread);
            return None;
        };
        match (!own).then(|| self.refused(folder, id, &said)) {
            None | Some(Ok(None)) => {}
            Some(Ok(Some(why))) => {
                self.refuses(id, why);
                self.says_loose(folder, id, file);
                return None;
            }
            Some(Err(Unjudged)) => {
                self.leaves(id);
                return None;
            }
        }
        match folder.keep(file, &bytes) {
            Ok(true) => {}
            Ok(false) => return serde_json::from_slice(&folder.kept(file).ok()??).ok(),
            Err(error) => {
                if due(&mut self.laid().unkept, SAID_EVERY) {
                    said!(
                        "couldn't keep a copy of the message {id}, which no copy is kept \
                         of, so it is left unread until one can be, as each like it is, \
                         said at most hourly: {error}"
                    );
                }
                self.leaves(id);
                return None;
            }
        }
        self.hourly();
        Some(said)
    }

    /// Keeps `id` as a message left for the next ask, for those
    /// watching to be told of it again ([`Self::hourly`]): a node
    /// reads a message as its file lands and not again. Past the
    /// bound one is told again only as every message next is.
    fn leaves(&self, id: &str) {
        let mut laid = self.laid();
        if laid.left.len() < REFUSED_MOST {
            laid.left.insert(id.to_owned());
        }
    }

    /// Why `said`, a file another account laid as the message `id` in
    /// the closed `folder`, is refused; nothing where it is taken. It
    /// fails where the presences, or a message it answers, couldn't be
    /// read, which says nothing of the file and is said at most hourly.
    fn refused(&self, folder: &Folder, id: &str, said: &Value) -> Result<Option<Why>, Unjudged> {
        let from = match speaks_as(id, said, now()) {
            Ok(from) => from.to_ascii_lowercase(),
            Err(why) => return Ok(Some(why)),
        };
        let unjudged = |error: io::Error| {
            if due(&mut self.laid().unjudged, SAID_EVERY) {
                said!(
                    "couldn't read the presences held here, or a message it answers, \
                     to judge the message {id}, so it and each like it is left for the \
                     next ask, said at most hourly: {error}"
                );
            }
            Unjudged
        };
        if self.beyond(folder, said).map_err(unjudged)? {
            return Ok(Some(Why::Beyond));
        }
        let held = self.held_here().map_err(unjudged)?;
        if held.elsewhere.contains(&from) {
            return Ok(Some(Why::Taken));
        }
        let Some(quests) = held.here.get(&from) else {
            return Ok(Some(Why::Unheld));
        };
        let invited = match said.get("invite") {
            None | Some(Value::Null) => return Ok(None),
            Some(invite) => invite.as_str().and_then(mesh::group_for),
        };
        let own = invited.is_some_and(|invited| quests.contains(&invited));
        Ok((!own).then_some(Why::Invites))
    }

    /// Whether `said`, a file another account laid in the closed
    /// `folder`, says more than a worker's session may: what the home
    /// end of a link refuses a worker's message for, whatever node
    /// passed it on, more or longer targets than its node's socket
    /// takes ([`outnumbers`]), and any word only a node writes. A
    /// message it answers is read only where this account vouches for
    /// it ([`Self::earlier`]), and where that one couldn't be read
    /// this once and nothing else puts the file beyond, it fails:
    /// read as answering nothing, an answer to what was the whole
    /// machine's would be taken and kept.
    fn beyond(&self, folder: &Folder, said: &Value) -> io::Result<bool> {
        let top = self.folder("messages");
        let fault = std::cell::RefCell::new(None);
        let earlier = |id: &str| {
            let read = self.earlier(top.as_ref().unwrap_or(folder), id);
            read.unwrap_or_else(|error| {
                fault.borrow_mut().get_or_insert(error);
                None
            })
        };
        let beyond = mesh::steers(said, earlier).is_some()
            || mesh::goes_beyond_a_worker(said).is_some()
            || mesh::withdraws_anothers(said)
            || mesh::omni(said.get("omni")).is_err()
            || outnumbers(said)
            || NODES_WORDS.iter().any(|word| said.get(word).is_some());
        match fault.into_inner() {
            Some(error) if !beyond => Err(error),
            _ => Ok(beyond),
        }
    }

    /// Keeps the message `id` as refused for `why`, and says it where
    /// that cause wasn't said within [`SAID_EVERY`], with how many it
    /// refused since: the first is named as it is refused, and those
    /// after it within the hour as the next is refused, or as a
    /// message is next listed, put or taken ([`Self::hourly`]). The last
    /// [`REFUSED_MOST`] judged are kept: the order is this node's, so
    /// nothing an id says holds a place among them. The first one
    /// forgotten is said, since from then on what is forgotten is
    /// judged again as it is asked for.
    fn refuses(&self, id: &str, why: Why) {
        let mut laid = self.laid();
        if laid.refused.insert(id.to_owned()) {
            laid.judged.push_back(id.to_owned());
        }
        let mut forgot = false;
        while laid.judged.len() > REFUSED_MOST {
            if let Some(oldest) = laid.judged.pop_front() {
                laid.refused.remove(&oldest);
                forgot |= !std::mem::replace(&mut laid.forgot, true);
            }
        }
        let told = &mut laid.told[why as usize];
        told.since = told.since.saturating_add(1);
        told.latest = (id.to_owned(), why.words());
        let first = told.last.is_none();
        let many = if due(&mut told.last, SAID_EVERY) {
            std::mem::take(&mut told.since)
        } else {
            0
        };
        drop(laid);
        if first {
            said!(
                "left the message {id} unread, as each like it is, counted and said at \
                 most hourly: {}",
                why.words()
            );
        } else if many > 0 {
            said!(
                "left {many} messages unread since this was last said, the latest {id}: {}",
                why.words()
            );
        }
        if forgot {
            said!(
                "over {REFUSED_MOST} messages left unread stand in the messages' folder, \
                 so the first judged are forgotten and judged again at each reading \
                 while they stand: each is a file there with none of its name among \
                 this node's own copies"
            );
        }
    }

    /// Forgets that the message `id` was refused, a copy being kept of
    /// it since: this node's own word, or another of the account's
    /// processes' judgement.
    fn forgets(&self, id: &str) {
        let mut laid = self.laid();
        if laid.refused.remove(id) {
            laid.judged.retain(|judged| judged != id);
        }
    }

    /// Whom the sessions this node holds a presence of answer to, each
    /// by an address its presence lists or by its id, however cased.
    /// A presence counts only where it is this node's word alone: the
    /// copy kept of one in a folder other accounts may write in, which
    /// the node lets go of once it judges its session ended. One in a
    /// folder of the account's alone may be a session's own writing,
    /// so there none vouches. A session is held here where its
    /// presence names no machine, as the node writes one for a session
    /// that says its presence through its socket; one a link carried
    /// in names the machine it runs on, and a name such a session
    /// answers to is no session's here to speak as, as the home end of
    /// a link takes it. What was read stands while no presence has
    /// changed, so a flood of laid files costs each a listing and no
    /// read. It fails where the presences can't be listed, or a copy
    /// listed can't be read: passed over, a session held here would
    /// have each of its files refused for good, and one held elsewhere
    /// would not stand in a name's way.
    fn held_here(&self) -> io::Result<Arc<Answered>> {
        let presence = self.folder("presence")?;
        if !presence.closed() {
            return Ok(Arc::default());
        }
        let mut names = presence.copies()?;
        names.retain(|name| is_record_name(name));
        names.sort_unstable();
        let stamped = |name: String| {
            let stamp = presence.stamp(&name).ok().flatten();
            (name, stamp)
        };
        let read: Vec<(String, Option<Stamp>)> = names.into_iter().map(stamped).collect();
        let known = (self.laid().held.as_ref())
            .filter(|(before, _)| *before == read)
            .map(|(_, held)| Arc::clone(held));
        if let Some(held) = known {
            return Ok(held);
        }
        let mut held = Answered::default();
        for (name, _) in &read {
            let said = presence.kept(name)?;
            let Some(body) = said.and_then(|said| serde_json::from_slice::<Value>(&said).ok())
            else {
                continue;
            };
            let Ok(facts) = Facts::deserialize(&body) else {
                continue;
            };
            let names = answers_to(&facts.session, &body);
            if facts.machine.is_some() {
                held.elsewhere.extend(names);
            } else {
                let quest = quest_of(&body);
                for name in names {
                    held.here.entry(name).or_default().extend(quest.clone());
                }
            }
        }
        let held = Arc::new(held);
        self.laid().held = Some((read, Arc::clone(&held)));
        Ok(held)
    }

    /// `ids`, the listing of the closed folder `messages`, less each
    /// message refused: one left unread is not listed again, so
    /// nothing asks for it. One a copy is kept of since is listed, and
    /// no longer refused. What is owed hourly is done as it is asked
    /// ([`Self::hourly`]), a listing being what a node asks most.
    pub(super) fn unrefused(
        &self,
        messages: &Folder,
        mut ids: BTreeSet<String>,
    ) -> BTreeSet<String> {
        self.hourly();
        let refused: Vec<String> = {
            let laid = self.laid();
            if laid.refused.is_empty() {
                return ids;
            }
            let listed = ids.iter().filter(|id| laid.refused.contains(*id));
            listed.cloned().collect()
        };
        if refused.is_empty() {
            return ids;
        }
        let copies: BTreeSet<String> = (messages.copies().unwrap_or_default())
            .into_iter()
            .collect();
        for id in refused {
            if copies.contains(&format!("{id}.json")) {
                self.forgets(&id);
            } else {
                ids.remove(&id);
            }
        }
        ids
    }

    /// Judges `bytes` as a file another account laid as the message
    /// `id` with no copy kept of it, whatever was kept since it was
    /// found: for a test of another process keeping a copy first.
    #[cfg(test)]
    pub(in crate::store) fn judged_late(&self, id: &str, bytes: &[u8]) -> Option<Value> {
        let messages = self.folder("messages").ok()?;
        let found = Found::Unvouched(bytes.to_vec());
        self.judged(&messages, id, &format!("{id}.json"), found)
    }

    /// Whether `said`, laid by another account as the message `id`,
    /// is stamped to be taken at `now`, for a test of each bound to
    /// the millisecond.
    #[cfg(test)]
    pub(in crate::store) fn timely(id: &str, said: &Value, now: i64) -> bool {
        speaks_as(id, said, now).is_ok()
    }
}
