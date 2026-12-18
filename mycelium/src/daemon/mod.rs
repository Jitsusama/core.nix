//! The daemon interface, version 1, which the launcher and pi speak to
//! every daemon on a machine alike: one JSON object a line, several asks
//! at once on one connection, each answered with the `id` it was asked
//! with. A record is keyed `kind:<id>`, says its `kind` and when it was
//! last `heard`, and carries its fields as the node holds them. A watch
//! sends the whole records first, then only what changed, by key, and
//! nothing while nothing changes.
//!
//! A connection that opens with `hello` speaks this; any other speaks the
//! node's own protocol in `wire`, so its clients keep working unchanged.
//!
//! Here is what a daemon holds and does, and the answering of one
//! connection; what is asked is read in `ask`, a record's shape and its
//! changes are `records`, a record's fields are told apart in its bytes
//! in `split`, each kind's records built once for its watches is
//! `built`, what that building takes is counted in `building`, a
//! record kept until what it was made of moves is `made`, a running
//! watch is `watching`, what one has sent and holds back is `sent`,
//! and what of its kind it is sent, cut as a list cuts it, is `cut`.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufRead, AsyncWrite, AsyncWriteExt, Lines};
use tokio::sync::{mpsc, watch};

mod ask;
pub mod building;
mod built;
mod cut;
pub mod fields;
mod made;
mod records;
mod rested;
mod sent;
mod shows;
mod split;
#[cfg(test)]
mod tests;
mod watching;

pub use ask::{Ask, CarryAsk, Refusal, SteerAsk, What, read, refused};
pub use built::{Built, Given};
pub use cut::Cut;
pub use made::Made;
pub use records::{Build, Record, changes, key, record};
pub use sent::held_back_said;
pub use shows::{SHOWS_MOST, Shown, Shows};
use watching::{Watching, keep_watching};

/// How many answers wait for a slow reader before a watch waits too; a
/// waiting watch then sends the latest, never what it missed.
const WAITING_ANSWERS: usize = 16;

/// How many gets and lists are made at once across every connection, so
/// a burst of clients each asking for every session or the realm's ties
/// woven takes turns rather than holding as many answers as it asks.
const MAKING_AT_ONCE: usize = 4;

/// The turns [`MAKING_AT_ONCE`] gives out.
static MAKING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(MAKING_AT_ONCE);

/// How many gets and lists are made ready at once across every
/// connection, each holding a thread while it waits on what its kinds
/// share, so a burst of readers of one slow weaving waits past these
/// holding none, and leaves the node's other blocking work its threads.
/// Waiting costs a thread and nothing more, so more wait than make.
const READYING_AT_ONCE: usize = 16;

/// The turns [`READYING_AT_ONCE`] gives out.
static READYING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(READYING_AT_ONCE);

/// What a daemon holds, by kind, which the interface serves.
pub trait Holds: Send + Sync + 'static {
    /// Each kind it holds, with the fields of its records that are live.
    fn kinds(&self) -> BTreeMap<String, Vec<&'static str>>;
    /// Every record of `kind` it holds now, by key, or none for a kind it
    /// doesn't hold.
    fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>>;
    /// The same, asked as of `moment`: the moment the watch that asks
    /// waited to, or none where no watch waited to one. The watches
    /// woken wait to one moment ([`Built::due`]) and their kinds are
    /// built one after another there, so what it read for one kind
    /// asked as of a moment it may hand the next asked as of the
    /// same, where it has told of no change to that since. It reads
    /// all anew, unless it says.
    fn records_at(
        &self,
        kind: &str,
        _moment: Option<tokio::time::Instant>,
    ) -> Option<BTreeMap<String, Record>> {
        self.records(kind)
    }
    /// What changes each time `kind`'s records may have, or none for a
    /// kind it doesn't hold.
    fn told(&self, kind: &str) -> Option<watch::Receiver<u64>>;
    /// Why no watch is kept of `kind`, for one it answers a get or a
    /// list of and makes anew at each, holding nothing of it between:
    /// what a watch of it is refused with, in the place of a kind it
    /// doesn't hold. None, unless it says.
    fn unwatched(&self, _kind: &str) -> Option<String> {
        None
    }
    /// How it and each of its sources stand, as the interface's `health`
    /// answers beside its `id`.
    fn health(&self) -> Map<String, Value>;
    /// Where the records its watches read are kept once built, so every
    /// watch of a kind shares one build for each change; none builds them
    /// for each watch.
    fn built(&self) -> Option<&Built> {
        None
    }
    /// The fields of `kind`'s records, each an object, whose changes a
    /// watch may ask to say only what moved inside them; none, unless it
    /// says.
    fn deep(&self, _kind: &str) -> Vec<&'static str> {
        Vec::new()
    }
    /// Whether `kind`'s records are listed, and a watch's first answer
    /// sent, newest first rather than by key: by the time each says in
    /// its own `at`, where that is one written as a time, else by when
    /// it was heard; not, unless it says.
    fn newest_first(&self, _kind: &str) -> bool {
        false
    }
    /// Whether `kind`'s records share something they may wait on, such
    /// as the realm's ties woven, which [`Holds::ready`] makes ready
    /// before a get or a list of it takes its turn; not, unless it says.
    fn readies(&self, _kind: &str) -> bool {
        false
    }
    /// Makes ready what `kind`'s records share, for a kind it
    /// [`readies`](Holds::readies), before a get or a list of it takes
    /// one of the [`MAKING_AT_ONCE`] turns: those waiting on it then hold
    /// no turn, which a get or a list of any other kind takes meanwhile.
    fn ready(&self, _kind: &str) {}
    /// Every record of `kind` it holds, as a get or a list reads it in
    /// its turn once [`Holds::ready`] has made ready what they share: of
    /// what was made ready while that stands, so a get or a list makes
    /// nothing anew in its turn where a watch's records would. A watch
    /// reads [`records`](Holds::records), which this is unless it says.
    fn read_records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
        self.records(kind)
    }
    /// The records of `kind` a get of `keys`, each a key of that
    /// kind, reads in its turn once [`Holds::ready`] has made ready
    /// what they share: each it holds under one of them, as
    /// [`read_records`](Holds::read_records) would hold it there,
    /// and whatever others of the kind it read them with, or none
    /// for a kind it doesn't hold. Every record of the kind, unless
    /// it says: a kind of many that makes a record by its key says,
    /// so a get that names a few makes and holds nothing of the
    /// others.
    fn records_of(&self, kind: &str, _keys: &[&str]) -> Option<BTreeMap<String, Record>> {
        self.read_records(kind)
    }
}

/// `records` in the order `kind`'s are listed: by key, or newest first
/// where `holds` says, the same moment's by key.
fn in_order<'a>(
    holds: &impl Holds,
    kind: &str,
    records: impl Iterator<Item = &'a Record>,
) -> Vec<&'a Record> {
    first_listed(holds, kind, records, |record| record, usize::MAX)
}

/// The first `limit` of `records`, all where it says none, in the order
/// `kind`'s are listed. The records are moved out, never copied.
fn listed(
    holds: &impl Holds,
    kind: &str,
    records: BTreeMap<String, Record>,
    limit: Option<usize>,
) -> Vec<Record> {
    let limit = limit.unwrap_or(usize::MAX);
    first_listed(holds, kind, records.into_values(), |record| record, limit)
}

/// The first `limit` of `items`, given in key order, each listed by its
/// `record`, in the order `kind`'s are listed: as given, or newest first
/// where `holds` says, the same moment's as given. Only a kind listed
/// newest first is gathered whole to be sorted.
fn first_listed<T>(
    holds: &impl Holds,
    kind: &str,
    items: impl Iterator<Item = T>,
    record: impl Fn(&T) -> &Record,
    limit: usize,
) -> Vec<T> {
    if !holds.newest_first(kind) {
        return items.take(limit).collect();
    }
    let mut all: Vec<T> = items.collect();
    all.sort_by_cached_key(|item| std::cmp::Reverse(listed_at(record(item))));
    all.truncate(limit);
    all
}

/// When `record` is listed as of, in milliseconds since the epoch: the
/// time its own `at` says, where it is one written as a time, as a
/// landing's is, since a served file's records are all heard as the
/// file is written; else when it was heard.
fn listed_at(record: &Record) -> i64 {
    let at = split::fields(record.as_str())
        .and_then(|fields| fields.into_iter().find(|field| field.name == "at"))
        .and_then(|at| serde_json::from_str::<String>(at.value).ok())
        .and_then(|at| at.parse::<jiff::Timestamp>().ok());
    at.map_or_else(|| record.heard(), jiff::Timestamp::as_millisecond)
}

/// Where a steer was told, as [`Steers::steer`] answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Steered {
    /// The machine whose session has it.
    pub machine: String,
    /// The surface the daemon proved asked it, where it laid one on
    /// the steer's line or its mark.
    pub surface: Option<String>,
}

/// What a daemon does for its clients beyond reading: what the person says
/// put to one of its sessions.
pub trait Steers: Send + Sync + 'static {
    /// Why `said` is no steer for the session going by `address`, by
    /// what it says alone, whoever asks it and wherever that session
    /// runs; nothing where it is one, or where this daemon reads no
    /// steer before it hands it on, as one that says nothing here
    /// does. A steer so named is handed nowhere and answered
    /// `not-a-steer`, since nobody takes it however often it is
    /// asked.
    fn not_a_steer(&self, address: &str, said: &Value) -> Option<String> {
        let _ = (address, said);
        None
    }

    /// Puts `said` into the inbox of the session going by `address`, on
    /// whichever machine runs it, answering which machine that is, or why
    /// it can't be told, as the refusal it is answered with:
    /// [`Refusal::Unreached`] where it was handed nowhere because its
    /// session's machine is out of reach, [`Refusal::Refused`] for
    /// any other. `surface` is which of the person's surfaces its
    /// asker says asks it, as it said it: the daemon refuses one
    /// that names none ([`Refusal::NotAnAsk`]), keeps one only where
    /// it proves it, and the answer names the one it laid.
    fn steer(
        &self,
        address: &str,
        said: &Value,
        surface: Option<&Value>,
    ) -> impl Future<Output = Result<Steered, Refusal>> + Send;

    /// Updates `machine` to its configuration's main, here or through the
    /// link reaching it, answering how its updater said it ended, or why
    /// it couldn't be asked.
    fn update(&self, machine: &str) -> impl Future<Output = Result<Value, String>> + Send;

    /// Carries `quest`'s sessions to the machine `to` as the person asks,
    /// from whichever machine runs them, answering where each went, or
    /// why it wasn't carried: only the person's own login asks it. Said
    /// with `why`, it is a program's ask that the machine the quest's
    /// session runs on carry it to the machine `to`, answered once that
    /// machine's node has told its session, or why it didn't; `standing`
    /// says how long that order stands, or that the program takes it back.
    fn carry(
        &self,
        quest: &str,
        to: &str,
        why: Option<&str>,
        standing: crate::carry::Standing,
    ) -> impl Future<Output = Result<Value, String>> + Send;

    /// Searches what sessions wrote as `asked` says, a `recall` as its
    /// line said it, answering the fields of its answer: what was
    /// `recalled` of each session read and which were `unread`. Only
    /// a machine's node answers one, so a daemon that says nothing
    /// else of it refuses it, as an ask it knows and doesn't do.
    fn recall(
        &self,
        asked: &Value,
    ) -> impl Future<Output = Result<Map<String, Value>, String>> + Send {
        let _ = asked;
        std::future::ready(Err(
            "a recall is asked of a machine's node, and this daemon answers none".to_owned(),
        ))
    }
}

/// The version of the interface this node speaks.
pub const VERSION: u64 = 1;

/// The shortest time between two sends of one watch, so a record changes
/// on the wire at most once a second, and a reader slower than that is
/// given the latest rather than a backlog. It is also how often a kind is
/// built while it changes, at the most: at a quarter second, on
/// 3 December, building the watched kinds took 41% of the home node's
/// 1.5 cores, with every link's presences changing them steadily. A
/// kind whose builds are costly is built less often, as `rested` says.
pub const BETWEEN_SENDS: std::time::Duration = std::time::Duration::from_secs(1);

/// Answers a client that opened with `hello`, its first ask, and every
/// ask after it on `lines`, writing to `writing`, until it hangs up.
pub async fn speak<H, R, W>(holds: Arc<H>, first: Ask, mut lines: Lines<R>, mut writing: W)
where
    H: Holds + Steers + Shows,
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let (answering, mut answers) = mpsc::channel::<String>(WAITING_ANSWERS);
    let mut watches: HashMap<String, Watching> = HashMap::new();
    // Let go as this ends, however it does, which takes back what
    // the client said its viewers show.
    let mut showing = shows::Showing::of(&holds);
    let mut asked = Some(Ok(first));
    loop {
        let now = match asked.take() {
            Some(Ok(ask)) => match answer(&holds, ask, &answering, &mut watches, &mut showing) {
                Some(Answer::Said(said)) => Some(said),
                // Made off the node's one async thread, but awaited here,
                // so the connection asks one at a time as it always did,
                // each answered in turn before a hang-up is read, and a
                // making that panics hangs up as an inline one did.
                // What its kinds share is made ready before its turn, so
                // those waiting on one weaving hold no turn meanwhile.
                // A making that waits longer for its turn than a weaving
                // stands weaves once more within it, which the next
                // readers then share.
                // Only those with something to make ready wait for that
                // or hold a thread meanwhile, so readers of one slow
                // weaving keep no other kind's read waiting.
                Some(Answer::Made { mut kinds, making }) => {
                    kinds.retain(|kind| holds.readies(kind));
                    if !kinds.is_empty() {
                        let Ok(readying) = READYING.acquire().await else {
                            break;
                        };
                        let readier = Arc::clone(&holds);
                        let ready = move || kinds.iter().for_each(|kind| readier.ready(kind));
                        if tokio::task::spawn_blocking(ready).await.is_err() {
                            break;
                        }
                        drop(readying);
                    }
                    let Ok(_turn) = MAKING.acquire().await else {
                        break;
                    };
                    match tokio::task::spawn_blocking(making).await {
                        Ok(said) => Some(said),
                        Err(_) => break,
                    }
                }
                None => None,
            },
            Some(Err((id, refusal))) => Some(refused(&id, &refusal).to_string()),
            None => None,
        };
        if let Some(now) = now
            && say(&mut writing, now).await.is_err()
        {
            break;
        }
        tokio::select! {
            line = lines.next_line() => match line {
                Ok(Some(line)) => asked = Some(read(&line)),
                _ => break,
            },
            Some(pushed) = answers.recv() => if say(&mut writing, pushed).await.is_err() {
                break;
            },
        }
    }
    for (_, watch) in watches {
        watch.task.abort();
    }
}

/// Writes `answer`, serialized, as a line. Answers come serialized so a
/// watch can write its records whole from the very records it shares,
/// rather than copying each into an answer first (14 November: 90 watches
/// opening at once copied 991 MB of records, and the node grew by gigabytes).
async fn say(writing: &mut (impl AsyncWrite + Unpin), answer: String) -> std::io::Result<()> {
    let mut line = answer.into_bytes();
    line.push(b'\n');
    writing.write_all(&line).await
}

/// Those of `deep` that `kind` offers deep, as its hello says, so a
/// client reads its changes as that told it to; the rest go whole. They
/// come sorted and once each, so the same fields asked in another order
/// keep a watch on rather than starting it over.
fn offered(holds: &impl Holds, kind: &str, deep: Vec<String>) -> Vec<String> {
    let offered = holds.deep(kind);
    let mut deep: Vec<String> = deep
        .into_iter()
        .filter(|field| offered.contains(&field.as_str()))
        .collect();
    deep.sort_unstable();
    deep.dedup();
    deep
}

/// A list's answer, its fields in the order a `Value` gives its keys.
#[derive(Serialize)]
struct Listed<'a, R> {
    id: &'a Value,
    records: Vec<R>,
    took: Value,
}

/// The records of `kind` a list asks for, at most `limit` of them and only
/// their `fields` if it names them, answered under `id` as begun at
/// `begun`, serialized. The records are written from the bytes they are
/// held as: whole, or cut down to their `fields`, splitting only the
/// objects a field's path runs through. A kind not held is refused.
fn list_answer(
    holds: &impl Holds,
    id: &Value,
    (kind, limit, fields): (String, Option<usize>, Option<&[String]>),
    begun: std::time::Instant,
) -> String {
    let Some(records) = holds.read_records(&kind) else {
        let mut refusal = refused(id, &Refusal::UnknownKind(kind));
        if let Some(fields) = refusal.as_object_mut() {
            fields.insert("took".to_owned(), took(begun));
        }
        return refusal.to_string();
    };
    let records = listed(holds, &kind, records, limit);
    let said = match fields {
        Some(paths) => serde_json::to_string(&Listed {
            id,
            records: records
                .iter()
                .map(|record| fields::projected(record.as_str(), paths))
                .collect(),
            took: took(begun),
        }),
        None => serde_json::to_string(&Listed {
            id,
            records,
            took: took(begun),
        }),
    };
    // Records always serialize, being serialized already.
    said.unwrap_or_default()
}

/// What a connection answers an ask with in its turn.
enum Answer {
    /// The answer, serialized.
    Said(String),
    /// What makes the answer, serialized, from records that may take
    /// every session, team and machine, or the realm's ties woven, to
    /// make, so it is made off the node's one async thread once each of
    /// the `kinds` it reads is ready.
    Made {
        kinds: Vec<String>,
        making: Box<dyn FnOnce() -> String + Send>,
    },
}

/// What a watch of `kind` is refused with where `holds` tells of no
/// change to it: its own words where it answers the kind only when
/// asked, and else that it holds no such kind.
fn unwatched(holds: &impl Holds, kind: String) -> Refusal {
    let why = holds.unwatched(&kind);
    why.map_or(Refusal::UnknownKind(kind), Refusal::Refused)
}

/// The answer to `ask`, said now or made in its turn, or none for a
/// watch, which answers through `answering` for as long as it lasts, a
/// steer, which answers through it once its session's machine has it
/// unless what it says is no steer, or an unwatch, which answers not
/// at all. What the client says its viewers show is held by
/// `showing`, its connection's.
fn answer<H: Holds + Steers + Shows>(
    holds: &Arc<H>,
    ask: Ask,
    answering: &mpsc::Sender<String>,
    watches: &mut HashMap<String, Watching>,
    showing: &mut shows::Showing<H>,
) -> Option<Answer> {
    let begun = std::time::Instant::now();
    let Ask { id, what } = ask;
    let answered = match what {
        What::Hello => Ok(hello(holds.as_ref(), &id)),
        What::Health => {
            let mut health = holds.health();
            health.insert("id".to_owned(), id.clone());
            Ok(Value::Object(health))
        }
        what @ (What::Get(_) | What::List { .. }) => {
            let kinds = read_kinds(&what);
            let holds = Arc::clone(holds);
            return Some(Answer::Made {
                kinds,
                making: Box::new(move || read_answer(holds.as_ref(), &id, what, begun)),
            });
        }
        What::Watch {
            kind,
            keys,
            when,
            deep,
            cut,
        } => {
            let deep = offered(holds.as_ref(), &kind, deep);
            // Asked again for the same records, as a launcher opening asks
            // for every change where shut it asked for fewer, it sends what
            // it held back at once rather than everything whole.
            if let Some(running) = watches.get(&id.to_string())
                && running.kind == kind
                && running.keys == keys
                && running.deep == deep
                && running.cut == cut
                && !running.task.is_finished()
            {
                running.when.send_replace(when);
                return None;
            }
            match holds.told(&kind) {
                Some(told) => {
                    // The watch it replaces stops first, so nothing it
                    // was about to send follows the new one's records.
                    if let Some(earlier) = watches.remove(&id.to_string()) {
                        earlier.task.abort();
                    }
                    let (sends, sent) = watch::channel(when);
                    let task = tokio::spawn(keep_watching(
                        Arc::clone(holds),
                        id.clone(),
                        (kind.clone(), keys.clone(), deep.clone(), cut.clone()),
                        told,
                        sent,
                        answering.clone(),
                    ));
                    let running = Watching {
                        kind,
                        keys,
                        deep,
                        cut,
                        when: sends,
                        task,
                    };
                    watches.insert(id.to_string(), running);
                    return None;
                }
                None => Err(unwatched(holds.as_ref(), kind)),
            }
        }
        What::Unwatch => {
            if let Some(watch) = watches.remove(&id.to_string()) {
                watch.task.abort();
            }
            return None;
        }
        What::Steer(asked) => {
            // Read before it is handed on, so a steer nobody takes is
            // told apart from one that may be told once asked again.
            if let Some(why) = holds.not_a_steer(&asked.address, &asked.said) {
                Err(Refusal::NotASteer(why))
            } else {
                // A session on another machine is told over the link, which
                // may take a while, so the connection's other asks go on.
                later_saying(answering, id, begun, steered(Arc::clone(holds), asked));
                return None;
            }
        }
        What::Update { machine } => {
            // An update takes minutes, so the connection's other asks go on.
            let holds = Arc::clone(holds);
            later(answering, id, begun, async move {
                Ok(("updated", holds.update(&machine).await?))
            });
            return None;
        }
        What::Carry(carry) => {
            // A carry waits for its sessions to end, which takes minutes.
            later(answering, id, begun, carried(Arc::clone(holds), carry));
            return None;
        }
        What::Recall(asked) => {
            // A reader may take as long as its ask waits.
            later_saying(answering, id, begun, recalled(Arc::clone(holds), asked));
            return None;
        }
        What::Shows(shown) => showing.says(&id, shown),
    };
    let mut answer = answered.unwrap_or_else(|refusal| refused(&id, &refusal));
    if let Some(fields) = answer.as_object_mut() {
        fields.insert("took".to_owned(), took(begun));
    }
    Some(Answer::Said(answer.to_string()))
}

/// The kinds a get or a list, `what`, reads: a list's own, or each a
/// get's keys begin with, once each.
fn read_kinds(what: &What) -> Vec<String> {
    let mut kinds: Vec<String> = match what {
        What::Get(keys) => keys
            .iter()
            .filter_map(|key| key.split_once(':'))
            .map(|(kind, _)| kind.to_owned())
            .collect(),
        What::List { kind, .. } => vec![kind.clone()],
        _ => Vec::new(),
    };
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

/// The answer to a get or a list, `what`, under `id`, serialized.
fn read_answer(holds: &impl Holds, id: &Value, what: What, begun: std::time::Instant) -> String {
    match what {
        What::Get(keys) => {
            json!({"id": id, "records": got(holds, &keys), "took": took(begun)}).to_string()
        }
        What::List {
            kind,
            limit,
            fields,
        } => list_answer(holds, id, (kind, limit, fields.as_deref()), begun),
        _ => refused(id, &Refusal::Refused("neither a get nor a list".to_owned())).to_string(),
    }
}

/// Answers `id` through `answering` once `answered` ends, under the field
/// it names or as refused in the words it gives, so an ask that waits
/// on another machine or a program holds up none of the connection's
/// others.
fn later(
    answering: &mpsc::Sender<String>,
    id: Value,
    begun: std::time::Instant,
    answered: impl Future<Output = Result<(&'static str, Value), String>> + Send + 'static,
) {
    later_saying(answering, id, begun, async move {
        let (field, said) = answered.await.map_err(Refusal::Refused)?;
        Ok(Map::from_iter([(field.to_owned(), said)]))
    });
}

/// What `holds` answers the steer `asked`, once its session's
/// machine has it: that machine, and the surface `holds` proved and
/// laid where it laid one, under the field that says so, or the
/// refusal it names. It owns both until it has.
async fn steered<H: Steers>(holds: Arc<H>, asked: SteerAsk) -> Result<Map<String, Value>, Refusal> {
    let SteerAsk {
        address,
        said,
        surface,
    } = asked;
    let told = holds.steer(&address, &said, surface.as_ref()).await?;
    let mut steered = json!({"machine": told.machine});
    if let Some(surface) = told.surface {
        steered["surface"] = surface.into();
    }
    Ok(Map::from_iter([("steered".to_owned(), steered)]))
}

/// What `holds` answers the carry `asked`, under the field that says
/// so, or why it wasn't carried, owning both until it has.
async fn carried<H: Steers>(
    holds: Arc<H>,
    asked: CarryAsk,
) -> Result<(&'static str, Value), String> {
    let (quest, to, why) = (&asked.quest, &asked.to, asked.why.as_deref());
    Ok((
        "carried",
        holds.carry(quest, to, why, asked.standing).await?,
    ))
}

/// What `holds` answers a recall of `asked`, owning both until it has.
async fn recalled<H: Steers>(holds: Arc<H>, asked: Value) -> Result<Map<String, Value>, Refusal> {
    holds.recall(&asked).await.map_err(Refusal::Refused)
}

/// Answers `id` through `answering` once `answered` ends, with the
/// fields it gives or as the refusal it names, as [`later`] does
/// under one field. The answer's own `id` and `took` are laid over
/// any field named so.
fn later_saying(
    answering: &mpsc::Sender<String>,
    id: Value,
    begun: std::time::Instant,
    answered: impl Future<Output = Result<Map<String, Value>, Refusal>> + Send + 'static,
) {
    let answering = answering.clone();
    tokio::spawn(async move {
        let mut answer = match answered.await {
            Ok(mut fields) => {
                fields.insert("id".to_owned(), id);
                Value::Object(fields)
            }
            Err(refusal) => refused(&id, &refusal),
        };
        if let Some(fields) = answer.as_object_mut() {
            fields.insert("took".to_owned(), took(begun));
        }
        let _ = answering.send(answer.to_string()).await;
    });
}

/// The answer to `hello`: this node's version, and the kinds it holds with
/// each kind's live fields.
fn hello(holds: &impl Holds, id: &Value) -> Value {
    let kinds: Map<String, Value> = holds
        .kinds()
        .into_iter()
        .map(|(kind, live)| {
            let deep = holds.deep(&kind);
            let said = if deep.is_empty() {
                json!({"live": live})
            } else {
                json!({"live": live, "deep": deep})
            };
            (kind, said)
        })
        .collect();
    json!({"id": id, "version": VERSION, "domain": "node", "state": "answering", "kinds": kinds})
}

/// The records of `keys` held, in the order asked.
fn got(holds: &impl Holds, keys: &[String]) -> Vec<Value> {
    let mut by_kind: BTreeMap<&str, BTreeMap<String, Record>> = BTreeMap::new();
    keys.iter()
        .filter_map(|key| {
            let (kind, _) = key.split_once(':')?;
            if !by_kind.contains_key(kind) {
                by_kind.insert(kind, got_of(holds, kind, keys)?);
            }
            by_kind.get(kind)?.get(key).map(Record::value)
        })
        .collect()
}

/// The records of `kind` a get of `keys` reads, asked for by those
/// of `keys` that are the kind's own.
fn got_of(holds: &impl Holds, kind: &str, keys: &[String]) -> Option<BTreeMap<String, Record>> {
    let of_kind = |key: &&str| key.split_once(':').is_some_and(|(of, _)| of == kind);
    let named: Vec<&str> = keys.iter().map(String::as_str).filter(of_kind).collect();
    holds.records_of(kind, &named)
}

/// How long since `begun`, in milliseconds, as an answer's `took`.
fn took(begun: std::time::Instant) -> Value {
    Value::from(begun.elapsed().as_secs_f64() * 1000.0)
}
