//! A carry a worker swears to, so its word of the carry outlives it.
//!
//! A worker that carries a session to the worker beside it tells the
//! machine that made both ([`super::CarriedBeside`]). Where that
//! machine's node is silent through the carry and the worker is gone
//! before it answers again, nobody is left to tell it: the worker
//! the session went to holds the word alone, and its bare claim
//! can't be taken, since any worker could then claim any quest a
//! worker beside it writes.
//!
//! So the machine that made the two gives each worker it made a key,
//! over its own dial of that worker, which only the two hold: its one
//! secret ([`SECRET`]) hashed with the worker's name and the way its
//! make booked it over, so it keeps nothing of a worker beside its
//! book of makes and can judge the word of one long gone, and a
//! machine made again under a name at another place holds another
//! key than the one before it. A worker no make booked, which that
//! machine's own dial reached at a place that is the worker's name,
//! is given a key of its name alone ([`HeldBy::Place`]), derived
//! under other words than any make's: the book keeps no way to read
//! once such a worker is gone, and the key is all that says this
//! machine once held a worker to that name. The
//! worker a session leaves says the worker it goes to the carry's
//! line with its hash under that key ([`swear`]). That worker keeps
//! the line ([`Places::keep_sworn`]) and tells the machine that made
//! it ([`Places::sworn_kept`]), which gives by a line whose hash
//! holds ([`Places::sworn_holds`]) as it gives by a carry the worker
//! left told of itself, by its own marks and no further.
//!
//! A line is read as nobody's word on the worker that keeps it: it
//! lets no arrival, no run and no read there.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::super::{Places, TAKEN_HOME_FOR, is_quest, sibling_name};
use crate::share::ledger::clock;

/// The file, in mycelium's own folder, that holds the one secret of
/// a machine that made workers: 64 hex digits, its account's alone
/// to read.
const SECRET: &str = "sworn-secret";

/// The file, in mycelium's own folder, that holds the key the
/// machine that made this one gave it to swear its carries by: 64
/// hex digits, its account's alone to read.
const KEY: &str = "sworn-by";

/// The folder, in mycelium's own, of the lines workers beside this
/// machine swore to it, a file a worker.
const KEPT: &str = "sworn";

/// The folder, in mycelium's own, of the sworn lines the workers
/// this machine made told it of, a file a worker.
const TOLD: &str = "sworn-told";

/// What the key a worker's key is hashed under is derived for.
const CONTEXT: &str =
    "mycelium 2026-12-17 the key a made worker swears its carries by, of its name and its way";

/// What the key of a worker no make booked is hashed under is
/// derived for, so no make's key of a name is that name's own.
const PLACED_CONTEXT: &str =
    "mycelium 2026-12-18 the key a worker at a place of its name swears its carries by";

/// What held a worker to its name before it said one, which its key
/// is of beside that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeldBy<'a> {
    /// A make of this machine's that booked the name over this way.
    Make(&'a str),
    /// This machine's own dial by a provider's program at a place
    /// that is the name, which no make booked.
    Place,
}

/// How many sworn lines a machine keeps of one worker beside it.
pub const KEPT_OF_ONE: usize = 32;

/// How many sworn lines a machine keeps in all, and how many a
/// worker may tell the machine that made it at once.
pub const KEPT_MOST: usize = 64;

/// What a sworn line says, in the order its hash takes them: the
/// machine the session left, the one it went to, its quest, the
/// session and when the carry was ordered.
const SAID: [&str; 5] = ["from", "to", "quest", "session", "at"];

/// The name a line says its hash under.
const SWORN: &str = "sworn";

/// The most bytes of one word of a line.
const WORD_MOST: usize = 256;

/// How many times this process has laid a file aside to put in
/// place whole, which names each.
static ASIDES: AtomicU64 = AtomicU64::new(0);

/// The key a worker swears its carries by, as a link says it. It is
/// shown by nothing that prints a frame.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SwornBy(String);

impl std::fmt::Debug for SwornBy {
    fn fmt(&self, shown: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        shown.write_str("SwornBy(unshown)")
    }
}

impl SwornBy {
    /// The key's bytes, where it is 64 hex digits.
    fn bytes(&self) -> Option<[u8; 32]> {
        key_read(&self.0)
    }
}

/// The 32 bytes `text` says in 64 hex digits, and none otherwise.
fn key_read(text: &str) -> Option<[u8; 32]> {
    let hash = blake3::Hash::from_hex(text).ok()?;
    (text.len() == 64).then(|| *hash.as_bytes())
}

/// The key of worker `name`, held to that name as `held` says, under
/// a maker's `secret`. One a make booked has its name and the way
/// hashed as a line's words are ([`hashed`]), so no make of the
/// name at another place shares it. One at a place of its name has
/// its name alone, under what the secret derives for such a worker
/// and no make ([`PLACED_CONTEXT`]), so whatever way a make of that
/// name is booked over, the two keys differ.
fn key_of(secret: &[u8; 32], name: &str, held: HeldBy<'_>) -> [u8; 32] {
    let key = match held {
        HeldBy::Make(way) => hashed(&blake3::derive_key(CONTEXT, secret), &[name, way]),
        HeldBy::Place => hashed(&blake3::derive_key(PLACED_CONTEXT, secret), &[name]),
    };
    *key.as_bytes()
}

/// The five words `line` says ([`SAID`]), where it says each as text
/// no longer than a word may be.
fn said(line: &Value) -> Option<[&str; 5]> {
    let mut words = [""; 5];
    for (word, name) in words.iter_mut().zip(SAID) {
        *word = line
            .get(name)?
            .as_str()
            .filter(|word| word.len() <= WORD_MOST)?;
    }
    Some(words)
}

/// Whether `words` are a carry's: two machines that differ, a
/// quest's id, a session's id and a time. So a line bears no word
/// a session wrote.
fn of_a_carry([from, to, quest, session, at]: [&str; 5]) -> bool {
    let named = sibling_name(from) && sibling_name(to) && from != to && is_quest(quest);
    let session = crate::store::folders::safe(session).is_ok();
    named && session && at.parse::<jiff::Timestamp>().is_ok()
}

/// The hash of `words` under `key`: each word's length in eight
/// bytes, least first, and then the word, in their order, which
/// for a line is that of [`SAID`], so no letter moves from one word
/// to the next unseen.
fn hashed(key: &[u8; 32], words: &[&str]) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new_keyed(key);
    for word in words {
        hasher.update(&(word.len() as u64).to_le_bytes());
        hasher.update(word.as_bytes());
    }
    hasher.finalize()
}

/// The line `key` swears of `carry`, one its machine's node told of:
/// its five words ([`SAID`]) and their hash under the key, and
/// nothing else the carry says. None where the carry lacks a word,
/// its words are no carry's or the key is no key.
#[must_use]
pub fn swear(key: &SwornBy, carry: &Value) -> Option<Value> {
    let (words, key) = (said(carry)?, key.bytes()?);
    of_a_carry(words).then(|| line_of(words, &hashed(&key, &words).to_hex()))
}

/// A sworn line of `words` and their hash `sworn`, and nothing else.
fn line_of(words: [&str; 5], sworn: &str) -> Value {
    let mut line: Map<String, Value> = (SAID.into_iter().zip(words))
        .map(|(name, word)| (name.to_owned(), json!(word)))
        .collect();
    line.insert(SWORN.to_owned(), json!(sworn));
    Value::Object(line)
}

/// `line` as a sworn line is kept: its five words and its hash, 64
/// hex digits, where its words are a carry's ([`of_a_carry`]), and
/// nothing else it says. None where it is no such line.
fn shaped(line: &Value) -> Option<Value> {
    let words = said(line)?;
    let sworn = line.get(SWORN)?.as_str()?;
    let hex = sworn.len() == 64 && sworn.bytes().all(|digit| digit.is_ascii_hexdigit());
    (of_a_carry(words) && hex).then(|| line_of(words, sworn))
}

/// The lines a link's frame says, each a word another node said
/// and read as one ([`crate::heard::word`]): none where the frame
/// says no list, so a word in another shape costs the frame
/// nothing and swears to nothing.
///
/// # Errors
///
/// When the frame's reader fails.
pub fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Vec<Value>, D::Error> {
    crate::heard::word(said).map(|said| match said {
        Value::Array(lines) => lines,
        _ => Vec::new(),
    })
}

/// The word `line` says under `name`, or nothing.
fn says<'a>(line: &'a Value, name: &str) -> &'a str {
    line.get(name).and_then(Value::as_str).unwrap_or_default()
}

/// Writes `text` to a file made at `path`, its account's alone to
/// read, and through to the disk.
fn written_private(path: &Path, text: &str) -> io::Result<()> {
    let mut made = fs::OpenOptions::new();
    made.write(true).create_new(true).mode(0o600);
    let mut file = made.open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// A name beside `path` no other writer of this process lays a file
/// at, and no reader of the folder takes for a machine's.
fn aside(path: &Path) -> PathBuf {
    let name = path.file_name().map(|name| name.to_string_lossy());
    let n = ASIDES.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(
        ".{}.{}.{n}",
        name.unwrap_or_default(),
        std::process::id()
    ))
}

/// Puts `lines` in place whole as the file `name` of `folder`, and
/// takes the file away where there are none.
fn put(folder: &Path, name: &str, lines: &[Value]) -> io::Result<()> {
    let file = folder.join(name);
    if lines.is_empty() {
        return match fs::remove_file(file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    fs::create_dir_all(folder)?;
    let laid = aside(&file);
    let text = Value::from(lines.to_vec()).to_string();
    let placed = fs::write(&laid, text).and_then(|()| fs::rename(&laid, file));
    if placed.is_err() {
        let _ = fs::remove_file(&laid);
    }
    placed
}

/// The lines the file `name` of `folder` holds, and none where it
/// isn't there.
fn read(folder: &Path, name: &str) -> io::Result<Vec<Value>> {
    let unread = |error| io::Error::new(io::ErrorKind::InvalidData, format!("{name}: {error}"));
    match fs::read(folder.join(name)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(unread),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// The machines `folder` holds a file of, in the order of their
/// names; none where it isn't there, and no file laid aside.
fn machines(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut named = Vec::new();
    for entry in entries {
        if let Ok(name) = entry?.file_name().into_string()
            && sibling_name(&name)
        {
            named.push(name);
        }
    }
    named.sort();
    Ok(named)
}

impl Places {
    /// This machine's one secret, where it keeps one.
    fn sworn_secret(&self) -> io::Result<Option<[u8; 32]>> {
        match fs::read_to_string(self.state.join(SECRET)) {
            Ok(kept) => key_read(kept.trim()).map(Some).ok_or_else(|| {
                let why = format!("{SECRET} holds no 64 hex digits");
                io::Error::new(io::ErrorKind::InvalidData, why)
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The key this machine gives `worker`, one it held to that name
    /// as `held` says, to swear its carries by: its one secret
    /// hashed with the worker's name, and with the way a make of
    /// its booked that name over where one did ([`HeldBy`]).
    /// A machine that keeps no secret makes one first, drawn from
    /// the system and laid whole, so two links that open at once
    /// read the same. One that lost its secret makes another, and
    /// what any worker swore under the old then holds no more.
    ///
    /// # Errors
    ///
    /// When the secret can't be read, drawn or laid.
    pub fn swears_by(&self, worker: &str, held: HeldBy<'_>) -> io::Result<SwornBy> {
        let secret = match self.sworn_secret()? {
            Some(secret) => secret,
            None => self.sworn_secret_made()?,
        };
        let key = blake3::Hash::from_bytes(key_of(&secret, worker, held));
        Ok(SwornBy(key.to_hex().to_string()))
    }

    /// Makes this machine's one secret where none stands, and
    /// answers the one that then does: laid aside and linked into
    /// place, which a secret laid meanwhile refuses, so the first
    /// laid is every reader's.
    fn sworn_secret_made(&self) -> io::Result<[u8; 32]> {
        let mut drawn = [0; 32];
        fs::File::open("/dev/urandom")?.read_exact(&mut drawn)?;
        fs::create_dir_all(&self.state)?;
        let secret = self.state.join(SECRET);
        let laid = aside(&secret);
        let text = format!("{}\n", blake3::Hash::from_bytes(drawn).to_hex());
        let placed = written_private(&laid, &text).and_then(|()| fs::hard_link(&laid, &secret));
        let _ = fs::remove_file(&laid);
        match placed {
            Ok(()) => Ok(drawn),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                self.sworn_secret()?.ok_or(error)
            }
            Err(error) => Err(error),
        }
    }

    /// Keeps `key` as the one this machine swears its carries by,
    /// which the machine that made it said, in place of any kept
    /// before, its account's alone to read.
    ///
    /// # Errors
    ///
    /// When it is no 64 hex digits, or can't be kept.
    pub fn keep_sworn_by(&self, key: &SwornBy) -> io::Result<()> {
        if key.bytes().is_none() {
            let why = "a key to swear carries by is 64 hex digits, and this is none";
            return Err(io::Error::new(io::ErrorKind::InvalidData, why));
        }
        if self.sworn_by().is_some_and(|kept| kept == *key) {
            return Ok(());
        }
        fs::create_dir_all(&self.state)?;
        let file = self.state.join(KEY);
        let laid = aside(&file);
        let placed =
            written_private(&laid, &format!("{}\n", key.0)).and_then(|()| fs::rename(&laid, file));
        if placed.is_err() {
            let _ = fs::remove_file(&laid);
        }
        placed
    }

    /// The key this machine swears its carries by, where the machine
    /// that made it gave it one that reads.
    #[must_use]
    pub fn sworn_by(&self) -> Option<SwornBy> {
        // A key that isn't there or can't be read is no key to swear
        // by: this machine then swears nothing, as one said no key
        // does, and what the machine that made it says as its next
        // link opens is kept in this one's place.
        let kept = fs::read_to_string(self.state.join(KEY)).ok()?;
        let key = SwornBy(kept.trim().to_owned());
        key.bytes().map(|_| key)
    }

    /// Whether `line`, a sworn line a worker this machine made told
    /// it of, bears the hash of its words under the key this machine
    /// gave the worker the line says the session left, one it held
    /// to that name as `held` says: so that worker swore it, or one
    /// that holds its key, and no machine made under its name over
    /// another way, nor one held to it otherwise. The name is the
    /// line's own word, read as it is written: a line that names a
    /// worker this machine said no such key holds under no key any
    /// end was said. Never where this machine keeps no secret.
    ///
    /// # Errors
    ///
    /// When the secret can't be read.
    pub fn sworn_holds(&self, line: &Value, held: HeldBy<'_>) -> io::Result<bool> {
        let (Some(words), Some(secret)) = (said(line), self.sworn_secret()?) else {
            return Ok(false);
        };
        let sworn = blake3::Hash::from_hex(says(line, SWORN)).ok();
        let under = hashed(&key_of(&secret, words[0], held), &words);
        // A hash is compared in time that tells nothing of where two
        // differ.
        Ok(sworn.is_some_and(|sworn| sworn == under))
    }

    /// Keeps `lines`, which `from`, a worker beside this machine,
    /// swore of carries that left it for this machine, `here`: each
    /// in place of the one kept of its quest, beside those kept
    /// before, and none that no longer stands ([`Self::stands_sworn`]).
    ///
    /// # Errors
    ///
    /// Why none is kept, for this machine's log: a line that is none,
    /// or names other machines than the two; more lines than this
    /// machine keeps of one worker or in all; or a file that can't
    /// be read or written. What was kept stays.
    pub fn keep_sworn(&self, from: &str, here: &str, lines: &[Value]) -> Result<(), String> {
        let folder = self.state.join(KEPT);
        let unkept = |error: io::Error| format!("what {from} swore can't be kept: {error}");
        if !sibling_name(from) {
            return Err(format!("{from:?} names no machine beside this one"));
        }
        let mut kept: BTreeMap<String, Value> = BTreeMap::new();
        for entry in self.sworn_standing(&folder, from).map_err(unkept)? {
            kept.insert(says(&entry["line"], "quest").to_owned(), entry);
        }
        for line in lines {
            let fits = |line: &Value| says(line, "from") == from && says(line, "to") == here;
            let Some(line) = shaped(line).filter(fits) else {
                return Err(format!(
                    "{from} swore to a line that is no carry's, or to a carry that didn't \
                     leave it for {here}"
                ));
            };
            let quest = says(&line, "quest").to_owned();
            let same = |entry: &Value| entry["line"] == line;
            if !kept.get(&quest).is_some_and(same) {
                kept.insert(quest, json!({"kept": clock().to_string(), "line": line}));
            }
        }
        let mut others = 0;
        for machine in machines(&folder).map_err(unkept)? {
            if machine != from {
                others += self
                    .sworn_standing(&folder, &machine)
                    .map_err(unkept)?
                    .len();
            }
        }
        if kept.len() > KEPT_OF_ONE || kept.len() + others > KEPT_MOST {
            return Err(format!(
                "{from} swore to more carries than {here} keeps: {KEPT_OF_ONE} of one machine \
                 and {KEPT_MOST} in all"
            ));
        }
        let kept: Vec<Value> = kept.into_values().collect();
        put(&folder, from, &kept).map_err(unkept)
    }

    /// What stands of what `from` swore as `folder` keeps it
    /// ([`Self::stands_sworn`]), each line with when it was kept.
    /// What stands no longer is let go of as it is read, so what a
    /// machine keeps of workers gone doesn't grow.
    fn sworn_standing(&self, folder: &Path, from: &str) -> io::Result<Vec<Value>> {
        let mut kept = read(folder, from)?;
        let before = kept.len();
        kept.retain(|entry| self.stands_sworn(from, entry));
        if kept.len() < before {
            put(folder, from, &kept)?;
        }
        Ok(kept)
    }

    /// Whether `entry`, a line `from` swore as it is kept here,
    /// stands: the quest was never taken back from `from` on this
    /// machine, and either the line was kept within the six hours an
    /// arrival may take to cross, or this machine holds some of the
    /// quest, as the mark of a quest held on a machine's own word
    /// stands.
    fn stands_sworn(&self, from: &str, entry: &Value) -> bool {
        let quest = says(&entry["line"], "quest");
        if !is_quest(quest) || !matches!(self.taken_back(from, quest), Ok(None)) {
            return false;
        }
        let young = says(entry, "kept")
            .parse::<u128>()
            .is_ok_and(|kept| clock().saturating_sub(kept) <= TAKEN_HOME_FOR.as_nanos());
        young || !matches!(self.holds_of_its_own(quest), Ok(None))
    }

    /// The lines workers beside this machine swore to it that stand
    /// ([`Self::stands_sworn`]), in the order of those workers' names
    /// and of their quests: what it tells the machine that made it.
    ///
    /// # Errors
    ///
    /// When what is kept can't be read.
    pub fn sworn_kept(&self) -> io::Result<Vec<Value>> {
        let folder = self.state.join(KEPT);
        let mut lines = Vec::new();
        for from in machines(&folder)? {
            let standing = self.sworn_standing(&folder, &from)?;
            lines.extend(standing.into_iter().map(|mut entry| entry["line"].take()));
        }
        lines.truncate(KEPT_MOST);
        Ok(lines)
    }

    /// Keeps `lines` as the sworn lines `teller`, a worker this
    /// machine made, told it of, in place of what it told before.
    ///
    /// # Errors
    ///
    /// Why none is kept, for this machine's log: a line that is
    /// none, or of a carry that went to another machine than the
    /// teller; more than a worker tells at once; or a file that
    /// can't be written. What was kept stays.
    pub fn keep_sworn_told(&self, teller: &str, lines: &[Value]) -> Result<(), String> {
        if !sibling_name(teller) {
            return Err(format!("{teller:?} names no machine this one made"));
        }
        if lines.len() > KEPT_MOST {
            return Err(format!(
                "{teller} told of {} sworn carries, and a worker tells of {KEPT_MOST} at most",
                lines.len()
            ));
        }
        let here = |line: &Value| shaped(line).filter(|line| says(line, "to") == teller);
        let Some(kept) = lines.iter().map(here).collect::<Option<Vec<Value>>>() else {
            return Err(format!(
                "{teller} told of a sworn line that is no carry's, or of a carry that went to \
                 another machine, where it tells this one, which made it, only of those that \
                 came to it"
            ));
        };
        put(&self.state.join(TOLD), teller, &kept)
            .map_err(|error| format!("what {teller} told of sworn carries can't be kept: {error}"))
    }

    /// Lets go of the sworn lines kept as told by the machine
    /// `teller`; nothing where its name is none a file is kept
    /// under.
    ///
    /// # Errors
    ///
    /// Why they stand still, for this machine's log.
    pub fn let_sworn_told_go(&self, teller: &str) -> Result<(), String> {
        if !sibling_name(teller) {
            return Ok(());
        }
        put(&self.state.join(TOLD), teller, &[]).map_err(|error| {
            format!("what {teller} told of sworn carries over an earlier link stands: {error}")
        })
    }

    /// The sworn lines each worker this machine made told it of, by
    /// the worker that told; a worker whose file doesn't read tells
    /// of none.
    #[must_use]
    pub fn sworn_told(&self) -> BTreeMap<String, Vec<Value>> {
        let folder = self.state.join(TOLD);
        let tellers = machines(&folder).unwrap_or_default();
        (tellers.into_iter())
            .filter_map(|teller| {
                let told = read(&folder, &teller).ok()?;
                Some((teller, told))
            })
            .collect()
    }
}
