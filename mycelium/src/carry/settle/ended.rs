//! A carry whose hypha has ended at both ends of a link: its settling
//! is made at once, and the hypha's scratch stays until it is.
//!
//! The trees a carried session left are let go by its done file, which
//! lies in its hypha's scratch on the machine it left. A hypha that has
//! ended at both ends of a link has that scratch taken away by the
//! link's end there, and one that ends inside the carry's day would
//! take the done file with it: the day's settling would find none, let
//! nothing go, and the trees would stay for good.
//!
//! So the end that would take the scratch asks here first ([`holds`]).
//! The scratch stays while a carry from this machine of that hypha, the
//! newest of its session, its done file in the scratch, has no answer
//! kept for good: through an answer that `pi-carry` kept its trees,
//! which is asked again by the same done file, and no longer than the
//! week settling looks back from the carry's order. A carry with no
//! done file there holds nothing, since nothing could be let go by it.
//!
//! A carry waits its day so that a carry back lands on trees still
//! whole, and nothing is carried back to a hypha that has ended. So the
//! asking lays a mark, a file of the hypha's name under [`MARKS`]
//! beside the node's lines, holding when the hypha was found ended, and
//! the node settles inside its day each arrived carry of that hypha
//! ordered before then ([`Settler::due`]). One ordered after it, of a
//! hypha grown again, keeps its day.
//!
//! The end that asks may be a process apart from the node, as the end
//! of a link another machine dials is, so all of it goes by the files
//! of the node's state folder and no word to the node. Only that end
//! judges that a hypha ended at both ends, and whose end it was: the
//! node reads no hypha's record for this. An end from before the mark
//! lays none and takes the scratch as it did; a node from before it
//! reads none and settles at its day, the scratch held until then.
//!
//! A mark is written where none stands that reads, or where a carry
//! waited on was ordered after the time it holds, and at no other try;
//! whole, in a file aside of that writing's own, and moved into place,
//! with nothing synced, since one lost to a machine stopped part way
//! is laid again by the next try.
//! It is taken away by the try that finds no carry waited on, as when
//! each is answered for good, the week has passed or the handover is
//! gone. No more than [`MARKS_MOST`] stand: past that none is laid, and
//! the carry is settled at its day with the scratch held meanwhile.

use std::collections::{BTreeSet, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use serde_json::{Value, json};

use super::{LOCK_WAITED, LOOKED_FOR, Settler, answered, due, locked, to_look_at};
use crate::carry::kept::{self, Kept, State};
use crate::carry::{shown, through};
use crate::share::exchange::Places;

/// The file of a node's state folder that keeps the carries it
/// ordered.
pub const CARRIES: &str = "carries.jsonl";

/// The file of a node's state folder that keeps what each settling
/// answered.
pub const SETTLES: &str = "settles.jsonl";

/// The folder of a node's state folder that keeps a mark for each
/// ended hypha whose scratch waits on a carry.
pub const MARKS: &str = "settles-ended";

/// How many marks may stand at once: far past the hyphae one machine
/// has a session carried off and ended in a week, and few enough that
/// counting them reads one short folder.
pub const MARKS_MOST: usize = 64;

/// The most of a mark that is read, in bytes: one that names
/// [`NAMED_MOST`] carries is well within it.
const MARK_MOST: u64 = 4096;

/// The most carries a mark names.
const NAMED_MOST: usize = 8;

/// The most lines [`once`] remembers having said.
const SAID_MOST: usize = 256;

/// What this process said once ([`once`]).
static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Says `line` in the log unless this process said it before, since a
/// scratch that stays is asked of each minute and would say the same
/// each time. It forgets all it said once it holds [`SAID_MOST`]
/// lines, so what it keeps has a bound and a line is then said again.
fn once(line: String) {
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    if said.len() >= SAID_MOST {
        said.clear();
    }
    if !said.contains(&line) {
        said!("{line}");
        said.insert(line);
    }
}

/// What a mark holds.
struct Mark {
    /// When the hypha was found ended with a carry waited on.
    at: jiff::Timestamp,
    /// The carries waited on then, each by its id and its session's
    /// address.
    waits: Vec<(String, String)>,
}

/// Where the mark of hypha `quest` lies under the state folder `state`;
/// none for a name that is no one folder's, which would lie elsewhere.
fn mark_of(state: &Path, quest: &str) -> Option<PathBuf> {
    let mut parts = Path::new(quest).components();
    let named = matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    );
    named.then(|| state.join(MARKS).join(format!("{quest}.jsonl")))
}

/// What the mark at `mark` holds: none where no plain file is there,
/// where it can't be read, or where what is read of it, its first
/// [`MARK_MOST`] bytes, says no time.
fn mark_read(mark: &Path) -> Option<Mark> {
    // Only a plain file is opened: a pipe at the name would hold its
    // reader, the node's look among them, until something wrote to it.
    if !fs::symlink_metadata(mark).ok()?.is_file() {
        return None;
    }
    let mut held = Vec::new();
    let file = File::open(mark).ok()?;
    file.take(MARK_MOST).read_to_end(&mut held).ok()?;
    let said: Value = serde_json::from_slice(&held).ok()?;
    let at = said["at"].as_str()?.parse().ok()?;
    let wait = |wait: &Value| {
        let carry = wait["carry"].as_str()?;
        Some((carry.to_owned(), wait["address"].as_str()?.to_owned()))
    };
    let waits = said["waits"].as_array();
    let waits = waits.map(|waits| waits.iter().take(NAMED_MOST).filter_map(wait).collect());
    Some(Mark {
        at,
        waits: waits.unwrap_or_default(),
    })
}

/// How many marks stand in `folder`; none where it can't be listed.
fn standing(folder: &Path) -> usize {
    let marks = fs::read_dir(folder).into_iter().flatten().flatten();
    marks
        .filter(|mark| mark.file_name().to_string_lossy().ends_with(".jsonl"))
        .count()
}

/// How many marks this process has written aside ([`put`]).
static ASIDES: AtomicU64 = AtomicU64::new(0);

/// Puts `whole` in the place of `mark`, its folder made where it isn't
/// yet: written aside, for its own account alone, and moved in, so a
/// reader finds the mark that stood, this one or none, never half.
/// The file aside is named for this process and this writing, so two
/// ends that hold one hypha's scratch at once, in one process or two,
/// write no file between them. Neither the file nor its folder is
/// synced.
fn put(mark: &Path, whole: &[u8]) -> io::Result<()> {
    if let Some(folder) = mark.parent() {
        fs::create_dir_all(folder)?;
    }
    let (process, writing) = (std::process::id(), ASIDES.fetch_add(1, Ordering::Relaxed));
    let aside = mark.with_extension(format!("jsonl.{process}-{writing}.new"));
    let mut made = OpenOptions::new();
    made.write(true).create(true).truncate(true).mode(0o600);
    let written = made
        .open(&aside)
        .and_then(|mut aside| aside.write_all(whole));
    written
        .and_then(|()| fs::rename(&aside, mark))
        .inspect_err(|_| drop(fs::remove_file(&aside)))
}

/// The sessions at `addresses`, as a line of the log names them.
fn named<'a>(addresses: impl IntoIterator<Item = &'a str>) -> String {
    let addresses: Vec<String> = addresses.into_iter().map(shown).collect();
    addresses.join(", ")
}

/// What each settling answered, as the lines at `settles` keep it,
/// read holding the lines' lock, waited on [`LOCK_WAITED`] at most, so
/// a keeping under way is read whole or not at all; nothing, and no
/// lock made, where no line was ever kept.
fn answers(settles: &Path) -> io::Result<HashMap<String, Value>> {
    if !settles.try_exists()? {
        return Ok(HashMap::new());
    }
    let _reading = locked(&settles.with_extension("jsonl.lock"), LOCK_WAITED)?;
    answered::read(settles)
}

/// The carries from `here` of `quest` that wait on a done file in
/// `handover`, whenever they were ordered: each the newest of its
/// session, with no answer kept for good and its session's done file
/// there; and what each settling answered. Why, where the node's lines
/// can't be read.
fn waited(
    places: &Places,
    quest: &str,
    here: &str,
    handover: &Path,
) -> Result<(Vec<Kept>, HashMap<String, Value>), String> {
    let unread = |file: &Path, error: &io::Error| {
        let file = file.display();
        format!("{file} can't be read ({error})")
    };
    let carries = places.state.join(CARRIES);
    let settles = places.state.join(SETTLES);
    let ordered = kept::read(&carries, jiff::Timestamp::MIN);
    let ordered = ordered.map_err(|error| unread(&carries, &error))?;
    let answered = answers(&settles).map_err(|error| unread(&settles, &error))?;
    let mut waited = to_look_at(ordered, &answered, here);
    waited.retain(|carry| {
        carry.said("quest") == quest && through::left_at(handover, carry.said("session")).is_some()
    });
    Ok((waited, answered))
}

/// Whether hypha `quest`'s scratch on machine `here` stays at `now`,
/// asked by the end of a link that found the hypha ended at both ends
/// and would take the scratch away: it stays while a carry from `here`
/// waits on a done file in it ([`waited`]), ordered within the week
/// settling looks back, and where whether one does can't be read, which
/// the log says once.
///
/// It writes: where the scratch stays it lays the hypha's mark, or lays
/// it again for a carry ordered after the time it holds, saying so in
/// the log; and where the scratch waits on nothing it takes the mark
/// away, saying which carry it named never settled. Where the hypha's
/// handover on `here` isn't there it reads none of the node's lines.
#[must_use]
pub fn holds(places: &Places, quest: &str, here: &str, now: jiff::Timestamp) -> bool {
    let Some(mark) = mark_of(&places.state, quest) else {
        return false;
    };
    let handover = through::handover(&places.scratch, quest, here);
    if !handover.is_dir() {
        if fs::remove_file(&mark).is_ok() {
            said!(
                "{quest}'s handover on {here} is gone, so the mark that its scratch there \
                 waits on a carry is taken away: a carry not settled by now keeps its trees"
            );
        }
        return false;
    }
    let (waited, answered) = match waited(places, quest, here, &handover) {
        Ok(read) => read,
        Err(why) => {
            once(format!(
                "{quest} has ended, but its scratch on {here} stays: whether a carry from \
                 {here} waits on a done file in it can't be told, since {why}. It is asked \
                 again each minute, and goes once that reads"
            ));
            return true;
        }
    };
    let since = now.checked_sub(LOOKED_FOR).unwrap_or(now);
    let within: Vec<&Kept> = waited.iter().filter(|carry| carry.at >= since).collect();
    if within.is_empty() {
        let_go(&mark, quest, here, &answered);
        return false;
    }
    lay(&mark, quest, here, &within, now);
    true
}

/// Takes the mark at `mark` away, of a hypha `quest` whose scratch on
/// `here` waits on no carry longer, and says in the log each carry it
/// named that `answered` holds no answer for good of: its week has
/// passed, and with the scratch goes all its trees could be let go by.
fn let_go(mark: &Path, quest: &str, here: &str, answered: &HashMap<String, Value>) {
    let stood = mark_read(mark);
    match fs::remove_file(mark) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(error) => {
            let mark = mark.display();
            return once(format!(
                "{quest}'s scratch on {here} waits on no carry longer, but its mark {mark} \
                 can't be taken away: {error}"
            ));
        }
    }
    let waits = stood.map(|mark| mark.waits).unwrap_or_default();
    let unsettled = waits
        .iter()
        .filter(|(carry, _)| answered.get(carry).is_none_or(|said| said["again"] == true));
    let unsettled = named(unsettled.map(|(_, address)| address.as_str()));
    if !unsettled.is_empty() {
        said!(
            "{quest}'s scratch on {here} waited a week from the order of each carry it held \
             a done file of, and waits no longer: the carry of {unsettled} never settled, \
             so the trees it left on {here} stay for good"
        );
    }
}

/// Lays the mark at `mark` saying hypha `quest`, ended, has its scratch
/// on `here` held at `now` for the carries `within`: where none stands
/// that reads, or one of them was ordered after the time it holds, and
/// only while fewer than [`MARKS_MOST`] stand. The log says each mark
/// laid, and once where none can be.
fn lay(mark: &Path, quest: &str, here: &str, within: &[&Kept], now: jiff::Timestamp) {
    let stood = mark_read(mark);
    if stood.is_some_and(|stood| !within.iter().any(|carry| carry.at > stood.at)) {
        return;
    }
    let of = named(within.iter().map(|carry| carry.said("address")));
    let stays = format!(
        "{quest} has ended here and at the other end of a link, but its scratch on {here} \
         stays: it holds the done file by which the trees the carry of {of} left on {here} \
         are let go"
    );
    let folder = mark.parent().unwrap_or(mark);
    if !mark.exists() && standing(folder) >= MARKS_MOST {
        let folder = folder.display();
        return once(format!(
            "{stays}. {MARKS_MOST} marks stand in {folder}, so none is laid: the carry is \
             settled at its day, and the scratch goes at the first try after"
        ));
    }
    let waits: Vec<Value> = (within.iter().take(NAMED_MOST))
        .map(|carry| json!({"carry": carry.id, "address": carry.said("address")}))
        .collect();
    let line = json!({"at": now.to_string(), "waits": waits});
    match put(mark, format!("{line}\n").as_bytes()) {
        Ok(()) => said!(
            "{stays}. {here}'s node settles that carry now, and the scratch goes at the \
             first try after its answer is kept for good, or a week after it was ordered"
        ),
        Err(error) => {
            let mark = mark.display();
            once(format!(
                "{stays}. Its mark {mark} can't be laid ({error}), so the carry is settled \
                 at its day, and the scratch goes at the first try after"
            ));
        }
    }
}

impl Settler {
    /// Whether `carry`, standing as `state`, is settled now on machine
    /// `here`: as its day says ([`due`]), or inside its day where it is
    /// from here, arrived, and its hypha's mark says the hypha was found
    /// ended at both ends of a link after the carry was ordered. A mark
    /// that isn't there, or that says no time, hurries nothing.
    #[must_use]
    pub fn due(&self, carry: &Kept, state: &State, here: &str, now: jiff::Timestamp) -> bool {
        let ended_since = || {
            let state = self.settles.kept.parent()?;
            let mark = mark_read(&mark_of(state, carry.said("quest"))?)?;
            Some(carry.at < mark.at)
        };
        due(carry, state, here, now)
            || (carry.said("from") == here
                && *state == State::Arrived
                && ended_since() == Some(true))
    }
}
