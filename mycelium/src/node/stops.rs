//! An agents' machine's stops folder, kept by its node at the word of the
//! machine that made it: the records of the stops the person said, which
//! each session on the machine reads before it goes on
//! ([`crate::stop_kept`]).
//!
//! The folder is the node's own account's to write and no session's:
//! a session that could write there could lift a stop said of it. But
//! the machine the person works at had no road into it, so a stop
//! said there held no session on an agents' machine. So the node keeps and
//! drops a record itself, for one asker alone: the end of its link with the
//! machine that made it, which the link's key proved and this node believes
//! as it believes a brake asked of it ([`Shared::makers_word`]). Where the
//! person works, the node takes the ask only from the person's own login or
//! an agent shown unfenced ([`Shared::person_or_unfenced`]), and puts it to
//! the link that reaches the machine now: it dials none, holds nothing and
//! asks nothing again, since what asks holds the stop itself.

use std::ffi::CString;
use std::fs;
use std::io::{Read as _, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, Mode, OFlags};
use rustix::io::Errno;
use serde_json::Value;

use super::Shared;
use super::asker::Processes;
use super::braked::ItsMakers;
use super::machines_stopped::said_by::Of;
use super::unfenced_asking::Asks;
use crate::stop_kept::{
    AN_OLDER_END_CANNOT, AN_OLDER_LINK_CARRIES_NO, Act, Answered, Asked, CARRIED_FROM, Ended,
    MAKES_ROOM_AT, MOST_RECORDS, Record, UNREAD_BY_AN_OLDER_NODE, is_an_id,
};
use crate::store::Store;
use crate::take::told;
use crate::wire::{Reply, Response};

/// What a refusal says only the person or an unfenced agent has.
const HAD: &str = "a stop's record kept or dropped on a machine";

/// Held while a record is kept or dropped, so two asks of one id
/// never write the one name a record is staged under.
static WRITING: Mutex<()> = Mutex::new(());

impl<S: Store> Shared<S> {
    /// Keeps or drops a stop's record as `asked` asks, and answers
    /// how that ended; its `from` is the machine a link's end says
    /// asked.
    ///
    /// Asked of another machine, this node takes it only from an
    /// asker it judges the person, and puts it to the link reaching
    /// that machine now. Asked of its own, it acts only where the
    /// asker hands on the word of the machine that made it, as a
    /// brake is taken ([`Self::stays`]). The ask is read before
    /// anything of it is said in the log, which holds its id and how
    /// long its record is, and never the record's words: they are
    /// what the person said.
    pub(super) async fn stop_kept(&self, asked: Asked) -> Reply {
        let Asked { machine, act, from } = asked;
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let who = told::Asker::of((self.client, self.client_user), procs, from.clone());
        let named = told::plain(&machine);
        let answered = |ended| {
            Ok(Response::Stops(Answered {
                machine: machine.clone(),
                ended,
            }))
        };
        if let Some(why) = act.untaken() {
            said!("stop asked of {named} is refused unread: {why}, by {who}");
            // Asked here of another machine, no link was tried.
            return answered(if from.is_none() && machine != self.machine {
                Ended::Unasked { why }
            } else {
                Ended::Refused { why }
            });
        }
        let (word, id) = (act.word(), act.id().to_owned());
        let long = match &act {
            Act::Keep(record) => {
                let bytes = serde_json::to_vec(record).map_or(0, |line| line.len());
                format!(", {bytes} bytes")
            }
            Act::Drop(_) => String::new(),
        };
        said!("stop asked of {named}: to {word} {id}{long}, by {who}");
        let mut took = None;
        let ended = if machine == self.machine {
            let (ended, dropped) = self.stop_here(act, from.as_deref()).await;
            took = dropped;
            ended
        } else if from.is_some() {
            Ended::Refused {
                why: format!(
                    "a link's end asks a stop's record kept or dropped of its own machine \
                     alone, and this names another than {}",
                    self.machine
                ),
            }
        } else {
            self.stop_there(&machine, act).await
        };
        // A drop done here says which it was: one that took a record
        // away let sessions go on, and one that found none did nothing.
        let how = match (ended.why(), took) {
            (Some(why), _) => format!(": {}", told::plain(why)),
            (None, Some(took)) => format!(", {took}"),
            (None, None) => String::new(),
        };
        said!(
            "stop of {named} ended: {id} {}{how}, asked by {who}",
            ended.word()
        );
        answered(ended)
    }

    /// Keeps or drops a record in this machine's own folder, at the
    /// word of the machine that made it, which `from` names where the
    /// asker says one. Beside how it ended it says, of a drop that
    /// reached the folder, whether a record was taken away
    /// ([`TAKEN_AWAY`]) or none stood ([`NONE_STOOD`]).
    async fn stop_here(&self, act: Act, from: Option<&str>) -> (Ended, Option<&'static str>) {
        let here = &self.machine;
        let what = ItsMakers {
            does: "keeps and drops a stop's record",
            asked_there: match &act {
                Act::Keep(_) => format!("mycelium stops keep {here} RECORD"),
                Act::Drop(_) => format!("mycelium stops drop {here} ID"),
            },
            logged: "stop",
        };
        let maker = match self.makers_word(from, &what).await {
            Ok(maker) => maker.to_owned(),
            Err(why) => return (Ended::NotItsMaker { why }, None),
        };
        let Some(folder) = self.stops.clone() else {
            return (Ended::NoFolder, None);
        };
        // It syncs a file and its folder, which a busy disk holds for
        // seconds, and every other ask of this node would wait on it.
        let here = here.clone();
        let (ended, noted) =
            tokio::task::spawn_blocking(move || acted(&folder, &act, &maker, &here))
                .await
                .unwrap_or_else(|error| {
                    let why = format!(
                        "the keeping or dropping of its record stopped, so it may be kept or \
                         dropped or as it was: {error}"
                    );
                    (Ended::Unknown { why }, Noted::default())
                });
        if let Some(made_room) = noted.made_room {
            said!("{made_room}");
        }
        (ended, noted.dropped)
    }

    /// Asks `machine`, an agents' machine this machine made, to keep or
    /// drop a record, through the link that reaches it now, where the asker
    /// is the person's own login or an agent shown unfenced: one a fenced
    /// agent could have kept or dropped on a machine would hold or free
    /// whichever sessions it chose there. An agent lifts no stop the person
    /// laid, so it drops only a record an agent's word kept and keeps no
    /// copy over one the person's did
    /// ([`super::machines_stopped::said_by`]). An asker or an ask it
    /// doesn't take is answered before the link is tried
    /// ([`Ended::Unasked`]), so what asks never reads that refusal as the
    /// machine in reach.
    async fn stop_there(&self, machine: &str, act: Act) -> Ended {
        let by = match self.person_or_unfenced(HAD).await {
            Ok(by) => by,
            Err(why) => return Ended::Unasked { why },
        };
        let (machines, here) = (&self.machines_stopped, &self.machine);
        let (keeps, id) = (matches!(act, Act::Keep(_)), act.id().to_owned());
        let of = Of::Record(machine, &id);
        let lifts = match (by, keeps) {
            (Asks::Person, _) => None,
            (Asks::Unfenced, true) => machines.agent_keeps_none(here, machine, &id),
            (Asks::Unfenced, false) => machines.agent_drops_none(here, machine, &id),
        };
        if let Some(why) = lifts {
            return Ended::Unasked { why };
        }
        let ended = self.stop_put(machine, act).await;
        // Whose word it was is kept of a keep that was put to the
        // link, and taken away with the record.
        match (keeps, &ended) {
            (true, Ended::Kept | Ended::Unknown { .. }) => {
                self.word_written(of, machines.word_kept(of, by));
            }
            (false, Ended::Dropped) => self.word_written(of, machines.word_undone(of)),
            _ => {}
        }
        ended
    }

    /// Puts `act` to the link that reaches `machine` now and says
    /// how that ended, judging nobody.
    async fn stop_put(&self, machine: &str, act: Act) -> Ended {
        match self.asks.stops(machine, act).await {
            Ok(Ok(Response::Stops(Answered { ended, .. }))) => ended,
            // It says nothing of the record, which may be kept by now.
            Ok(Ok(_)) => Ended::Unknown {
                why: format!(
                    "{machine} answered something other than how a stop's record ended, so \
                     its record may be kept or dropped or as it was"
                ),
            },
            // Each says whose build is from before the ask, first.
            Ok(Err(why)) if why.starts_with(UNREAD_BY_AN_OLDER_NODE) => Ended::TooOld {
                why: format!("{machine}'s node is from before the ask ({why})"),
            },
            Ok(Err(why)) if from_before(machine, &why) => Ended::TooOld { why },
            Ok(Err(why)) => Ended::Refused { why },
            Err(unsent) if unsent.sent => Ended::Unknown {
                why: unsent.of_an_end(),
            },
            Err(unsent) => Ended::Unreached { why: unsent.why },
        }
    }
}

/// Whether `why`, what came back for an ask of `machine`, is what
/// this machine says of a build there from before the ask: this
/// node, of a link here that never said it carries one, or this
/// machine's end of the link, of an end there that never said it
/// keeps a stop. The machine's own node, of a request it doesn't read, says
/// so in its own words ([`UNREAD_BY_AN_OLDER_NODE`]).
fn from_before(machine: &str, why: &str) -> bool {
    why == format!("{machine}'s link here is too old to carry {AN_OLDER_LINK_CARRIES_NO}")
        || why == format!("{machine}'s mycelium is too old to {AN_OLDER_END_CANNOT}")
}

/// What the log is told of an act beside how it ended.
#[derive(Default)]
struct Noted {
    /// The line of a record taken away to make room ([`room_made`]).
    made_room: Option<String>,
    /// Of a drop, whether a record was taken away ([`TAKEN_AWAY`])
    /// or none stood ([`NONE_STOOD`]).
    dropped: Option<&'static str>,
}

/// What the log says of a drop that took a record away: the stop of
/// that id is read by no session there from then on.
const TAKEN_AWAY: &str = "its record taken away";

/// What the log says of a drop that found no record of that id: it
/// changed nothing any session reads.
const NONE_STOOD: &str = "none stood there";

/// Keeps or drops the record `act` names in `folder`, the stops
/// folder of the machine `here`, at the word of `maker`, and says how
/// that ended, and what the log is told beside ([`Noted`]).
fn acted(folder: &Path, act: &Act, maker: &str, here: &str) -> (Ended, Noted) {
    let _writing = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut noted = Noted::default();
    let done = match act {
        Act::Keep(record) => keep(folder, record, maker, here, &mut noted.made_room),
        Act::Drop(id) => drop_kept(folder, id, &mut noted.dropped),
    };
    let ended = done.unwrap_or_else(|why| Ended::Refused { why });
    (ended, noted)
}

/// What a keep whose record is in place says where its folder
/// couldn't be synced after; why follows, after `: `.
pub(super) const KEPT_UNSYNCED: &str = "its record was put in place and its folder couldn't be                                         synced, so it may not stand after a power cut";

/// What a drop whose record is taken away says where its folder
/// couldn't be synced after; why follows, after `: `.
pub(super) const DROPPED_UNSYNCED: &str = "its record was taken away and its folder couldn't                                            be synced, so it may stand again after a power cut";

/// How an act that changed its folder ended: `done` where the folder
/// was `synced` after it. Where it couldn't be, what was asked is
/// done, and read by every session there, and may not stand after a
/// power cut: that is no refusal, which says the record of that id
/// is as it was, so it ends as an ask whose end isn't known
/// ([`Ended::Unknown`]), `unsynced` saying which. What asks then
/// asks again, and the same act done again is synced or says so.
pub(super) fn settled(synced: rustix::io::Result<()>, done: Ended, unsynced: &str) -> Ended {
    match synced {
        Ok(()) => done,
        Err(error) => Ended::Unknown {
            why: format!("{unsynced}: {error}"),
        },
    }
}

/// The folder at `path`, opened so each name asked of it after is
/// asked of this folder, whatever stands at its path by then. Where
/// its path is a link to it, as an agents' machine's image lays one, the
/// link is followed: the folder and all above it are no session's to write.
fn opened(path: &Path) -> Result<OwnedFd, String> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    rustix::fs::open(path, flags, Mode::empty())
        .map_err(|error| format!("its stops folder couldn't be opened: {error}"))
}

/// The records `folder` holds: each name there ending `.json`.
fn named(folder: &OwnedFd) -> Result<Vec<CString>, String> {
    let unread = |error: Errno| format!("its stops folder couldn't be read: {error}");
    let mut names = Vec::new();
    for entry in rustix::fs::Dir::read_from(folder).map_err(unread)? {
        let entry = entry.map_err(unread)?;
        if entry.file_name().to_bytes().ends_with(b".json") {
            names.push(entry.file_name().to_owned());
        }
    }
    Ok(names)
}

/// The record standing under `name` in `folder`, its fields: read as
/// the file it is, never through a link, and no further than a
/// record this node writes is long, which is a record's most as it
/// crosses and the name of the machine that had it kept. None where
/// nothing a record's fields can be read from stands there: no file,
/// one longer, or one that is no JSON object.
fn standing<P: rustix::path::Arg>(
    folder: &OwnedFd,
    name: P,
) -> Option<serde_json::Map<String, Value>> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = fs::File::from(rustix::fs::openat(folder, name, flags, Mode::empty()).ok()?);
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let most = Record::MOST_BYTES + 1024;
    let mut said = Vec::new();
    file.take(u64::try_from(most).unwrap_or(u64::MAX) + 1)
        .read_to_end(&mut said)
        .ok()?;
    if said.len() > most {
        return None;
    }
    match serde_json::from_slice(&said).ok()? {
        Value::Object(fields) => Some(fields),
        _ => None,
    }
}

/// When the record of these `fields` says it was sent, where it says
/// so in a whole number.
fn sent(fields: &serde_json::Map<String, Value>) -> Option<u64> {
    fields.get("sent")?.as_u64()
}

/// Refuses `record` where the one standing under `name` in `folder`
/// was sent later than it. An id stands again after it was resumed,
/// in a copy that may be the first one's very words, and an ask that
/// went unanswered may land after one sent since; nothing but when
/// each was sent tells them apart. So a copy never writes over one of
/// its id sent later, and a stop resumed isn't left standing by a
/// keep that landed late, with nothing that asks holding it to drop.
/// A copy that says no time asks no order and is kept, as one a hand
/// keeps, and so is any over a record that says none.
fn overtaken(folder: &OwnedFd, name: &str, record: &Record) -> Result<(), String> {
    let there = standing(folder, name);
    let (Some(ours), Some(theirs)) = (record.sent, there.as_ref().and_then(sent)) else {
        return Ok(());
    };
    if theirs > ours {
        return Err(format!(
            "the record of that id there was sent at {theirs}, later than this one's {ours}, \
             so it stands as it is"
        ));
    }
    Ok(())
}

/// Makes room in `folder`, the stops folder of the machine `here`,
/// for a record of `id` that isn't there, where it holds as many as
/// an agents' machine keeps before it does ([`MAKES_ROOM_AT`]): the record
/// that says it was resumed and was sent longest ago is taken away, one
/// that says no time first, and the line given back says which, for
/// the log. What asks resumes a stop by keeping its record again, so
/// the order it was sent in stays read here; left to pile up, those
/// would fill the folder with records that hold nobody. Where none
/// there says it was resumed, every one stands or can't be read:
/// none is taken away for another, and the new one is kept beside
/// them, since a stop the person said holds whatever the count.
///
/// Every record there is read for it, under the lock a record is
/// written under: one read as resumed may stand again by a keep
/// before it is taken away, and taking it away then would lift a
/// stop the person said. So a keep of a new id past that count
/// holds every other ask of this folder while it reads, and only
/// those: it runs off the node's loop.
///
/// # Errors
///
/// Where none says it was resumed and the folder holds the most an agents'
/// machine keeps ([`MOST_RECORDS`]), the one guard of its disk.
fn room_made(folder: &OwnedFd, id: &str, here: &str) -> Result<Option<String>, String> {
    let names = named(folder)?;
    let held = names.len();
    if held < MAKES_ROOM_AT {
        return Ok(None);
    }
    let resumed = |name: &CString| {
        let fields = standing(folder, name.as_c_str())?;
        let resumed = fields.get("resumed").is_some_and(|said| !said.is_null());
        resumed.then(|| sent(&fields).unwrap_or(0))
    };
    let oldest = names
        .iter()
        .filter_map(|name| Some((resumed(name)?, name)))
        .min();
    let Some((_, name)) = oldest else {
        if held < MOST_RECORDS {
            return Ok(None);
        }
        return Err(format!(
            "its stops folder holds {held} records, none of them resumed, and keeps \
             {MOST_RECORDS} at most: a record dropped there makes room"
        ));
    };
    rustix::fs::unlinkat(folder, name.as_c_str(), AtFlags::empty()).map_err(|error| {
        format!("a resumed record there couldn't be taken away to make room: {error}")
    })?;
    // A name there may be anyone's word: said only where it is an id.
    let went = name.to_str().ok();
    let went = went.and_then(|name| name.strip_suffix(".json"));
    let went = went.filter(|id| is_an_id(id));
    let went = went.unwrap_or("a record whose name is no id");
    Ok(Some(format!(
        "stop asked of {here}: its folder held {held} records, so {went}, the resumed one \
         sent longest ago, was taken away to make room for {id}"
    )))
}

/// The file a record is kept as: its fields and [`CARRIED_FROM`], one
/// line of JSON, ended.
fn written(record: &Record, maker: &str) -> Result<Vec<u8>, String> {
    let unwritten =
        |error: &dyn std::fmt::Display| format!("its record couldn't be written as JSON: {error}");
    let mut fields = match serde_json::to_value(record) {
        Ok(Value::Object(fields)) => fields,
        Ok(_) => return Err(unwritten(&"it is no object")),
        Err(error) => return Err(unwritten(&error)),
    };
    fields.insert(CARRIED_FROM.to_owned(), Value::String(maker.to_owned()));
    let mut line = serde_json::to_vec(&fields).map_err(|error| unwritten(&error))?;
    line.push(b'\n');
    Ok(line)
}

/// Keeps `record` in the folder at `path` as the file its id names,
/// saying in it that `maker` had it kept: written whole under a name
/// no session reads, synced, renamed into place, and the folder
/// synced, so a session reads the record whole or not at all and one
/// answered as kept stands after a power cut. A record of its id
/// there already is replaced, a link there too, never followed,
/// unless it was sent later than this one ([`overtaken`]). Where a
/// record was taken away to make room for it, `made_room` is given
/// the line for the log, however the keep ends after. Every
/// account may read the file, whatever the node's own mask: a session
/// runs as another account than the node. The folder's sync, which
/// would empty a file another writer renamed into it unsynced
/// ([`crate::lasting`]), harms none here: the folder is the node's
/// account's alone to write, each record is synced before its rename,
/// and a drop, which leaves no file to sync, is kept by nothing else.
///
/// # Errors
///
/// Why it isn't kept: the record of its id there was sent later, the
/// folder holds its most with none resumed to make room
/// ([`room_made`]), or it can't be opened, read or written.
fn keep(
    path: &Path,
    record: &Record,
    maker: &str,
    here: &str,
    made_room: &mut Option<String>,
) -> Result<Ended, String> {
    let folder = opened(path)?;
    let name = format!("{}.json", record.id);
    if rustix::fs::statat(&folder, name.as_str(), AtFlags::SYMLINK_NOFOLLOW).is_ok() {
        overtaken(&folder, &name, record)?;
    } else {
        *made_room = room_made(&folder, &record.id, here)?;
    }
    let line = written(record, maker)?;
    let staged = format!(".{}.new", record.id);
    // One left by a node that went as it wrote is this node's own.
    match rustix::fs::unlinkat(&folder, staged.as_str(), AtFlags::empty()) {
        Ok(()) | Err(Errno::NOENT) => {}
        Err(error) => {
            return Err(format!(
                "a record left half written there couldn't be taken away: {error}"
            ));
        }
    }
    let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let made = rustix::fs::openat(&folder, staged.as_str(), flags, Mode::from_raw_mode(0o644))
        .map_err(|error| format!("its record couldn't be written: {error}"))?;
    let mut made = fs::File::from(made);
    let placed = made
        .write_all(&line)
        .and_then(|()| made.set_permissions(fs::Permissions::from_mode(0o644)))
        .and_then(|()| made.sync_all())
        .map_err(|error| error.to_string())
        .and_then(|()| {
            rustix::fs::renameat(&folder, staged.as_str(), &folder, name.as_str())
                .map_err(|error| error.to_string())
        });
    if let Err(error) = placed {
        let _ = rustix::fs::unlinkat(&folder, staged.as_str(), AtFlags::empty());
        return Err(format!("its record couldn't be written: {error}"));
    }
    let synced = rustix::fs::fsync(&folder);
    Ok(settled(synced, Ended::Kept, KEPT_UNSYNCED))
}

/// Drops the record `id` names from the folder at `path`, and syncs
/// the folder. One that isn't there is dropped already, and `took`
/// is told which it was, for the log: the answer says `dropped` of
/// both, and only one of them let a session go on. It is the
/// name that is taken away, whoever laid what is under it: a record
/// a command run on the machine as the person's wrote, on an agents'
/// machine whose node came to keep the folder since, is ended by this road
/// as one it kept is, where a road that took away only its own would leave
/// that stop standing for good. It takes nothing a keep doesn't: a
/// keep writes over the record of an id whoever laid it, resumed or
/// not, unless that one was sent later. A link there is taken away
/// itself, never what it names.
///
/// # Errors
///
/// Why it isn't dropped: the folder can't be opened or written, or
/// what stands under that name is no file, as a folder is.
fn drop_kept(path: &Path, id: &str, took: &mut Option<&'static str>) -> Result<Ended, String> {
    let folder = opened(path)?;
    let name = format!("{id}.json");
    match rustix::fs::unlinkat(&folder, name.as_str(), AtFlags::empty()) {
        Ok(()) => *took = Some(TAKEN_AWAY),
        Err(Errno::NOENT) => *took = Some(NONE_STOOD),
        Err(error) => {
            return Err(format!(
                "the record of that id there couldn't be taken away: {error}"
            ));
        }
    }
    let synced = rustix::fs::fsync(&folder);
    Ok(settled(synced, Ended::Dropped, DROPPED_UNSYNCED))
}
