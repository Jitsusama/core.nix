//! What holds a machine's disks, by part, as its disk guard last
//! counted them.
//!
//! A node walks no disk. A machine's disk guard counts what each
//! class of files it was declared holds, by night, and keeps the
//! counts in one file any account reads; a class may declare the
//! part it is of, one word, as `trees` or `store`. A measure reads
//! that file and sums each part's classes, so the record moves only
//! when the guard's counts do. A machine whose guard keeps no such
//! file, or declares no class a part, says nothing.

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The most bytes read of the file a guard keeps its counts in, past
/// any a machine of a few hundred classes and their folders fills. A
/// file that goes on past it says no count.
const KEPT_MOST: u64 = 4 << 20;

/// The most parts a record holds, `rest` among them. A machine that
/// declares more says the largest of them and the others in `rest`.
pub const PARTS_MOST: usize = 16;

/// The most letters a part is named in.
const NAME_MOST: usize = 32;

/// The part that is the node's own: what the counted classes that
/// name no part hold.
const REST: &str = "rest";

/// What holds a machine's disks, as its guard last counted them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Said")]
pub struct DiskUses {
    /// When the oldest count read ended, an RFC 3339 time.
    pub at: String,
    /// False where a count was cut at its bound, so a part's bytes
    /// are at least that many.
    pub whole: bool,
    /// Each part by name, `rest` last.
    pub parts: Vec<Part>,
}

/// One part of what a machine's disks hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// Its name: the word its classes declare, or `rest`.
    pub name: String,
    /// The bytes only its classes hold.
    pub bytes: u64,
}

/// What a record says under `disk_uses`, before it is held to the
/// shape a node says one in.
#[derive(Deserialize)]
struct Said {
    at: String,
    whole: bool,
    parts: Vec<Part>,
}

impl TryFrom<Said> for DiskUses {
    type Error = &'static str;

    /// What was said, where it holds a part and no more than
    /// [`PARTS_MOST`], each under a name a part may have.
    fn try_from(said: Said) -> Result<Self, Self::Error> {
        let Said { at, whole, parts } = said;
        if parts.is_empty() || parts.len() > PARTS_MOST {
            return Err("parts past counting, or none");
        }
        if !parts.iter().all(|part| named(&part.name)) {
            return Err("a part under no name a part has");
        }
        Ok(Self { at, whole, parts })
    }
}

/// Whether `name` is one a part may have: a word of 1 to
/// [`NAME_MOST`] lowercase letters.
fn named(name: &str) -> bool {
    (1..=NAME_MOST).contains(&name.len()) && name.bytes().all(|letter| letter.is_ascii_lowercase())
}

/// One disk as a guard counted it, as far as this reads it.
#[derive(Deserialize)]
struct Counted {
    /// When the count ended, in seconds since the epoch.
    at: f64,
    #[serde(default)]
    classes: Vec<Class>,
    /// The bytes more than one class names, counted once.
    #[serde(default)]
    between: u64,
    /// Said only as false, of a count cut at its bound.
    #[serde(default)]
    whole: Option<bool>,
}

/// One class of what a disk stores, as far as this reads it.
#[derive(Deserialize)]
struct Class {
    /// The bytes only this class holds.
    own: u64,
    /// The part it declares it is of, where it declares one.
    #[serde(default)]
    part: Option<String>,
}

impl DiskUses {
    /// What the counts a guard keeps in the file `kept` say, or none
    /// where `kept` names no file, the file isn't there, goes on
    /// past [`KEPT_MOST`] or is in no shape read here, counts no
    /// disk, or declares no class a part.
    pub(super) fn read(kept: Option<&Path>) -> Option<Self> {
        Self::of(&Self::kept::<Counted>(kept?)?)
    }

    /// Each disk's count in the file `kept`, where a guard keeps
    /// them, as far as `Disk` reads one: for this reading and for
    /// one of a session's own trees ([`crate::hold::uses::trees`]),
    /// which reads other words of the same file. None where the
    /// file isn't there, goes on past [`KEPT_MOST`] or is in no
    /// shape `Disk` reads.
    pub(crate) fn kept<Disk: serde::de::DeserializeOwned>(kept: &Path) -> Option<Vec<Disk>> {
        let read = || serde_json::from_slice(&bytes(kept)?).ok();
        // A guard renames its counts into place whole, so a file
        // that doesn't parse is read once more rather than taken
        // for none.
        read().or_else(read)
    }

    /// The second a count ended, as an RFC 3339 time, of the seconds
    /// since the epoch its guard says; none where they are no time.
    pub(crate) fn ended(seconds: f64) -> Option<String> {
        let since = jiff::SignedDuration::try_from_secs_f64(seconds).ok()?;
        let at = jiff::Timestamp::from_second(since.as_secs()).ok()?;
        Some(at.to_string())
    }

    /// What `counted`, a guard's counts of each disk, say by part.
    ///
    /// A part is the bytes only its classes hold, summed over every
    /// disk counted. A class that declares no part, or one under no
    /// name a part has, is of `rest`, as are the bytes more than one
    /// class names, counted once, and the parts past the
    /// [`PARTS_MOST`] largest. What a class holds that something
    /// outside it holds too is in no part, and nothing no class
    /// counted is.
    fn of(counted: &[Counted]) -> Option<Self> {
        let oldest = counted.iter().map(|disk| disk.at).reduce(f64::min)?;
        let mut parts: BTreeMap<&str, u64> = BTreeMap::new();
        let mut rest = 0_u64;
        for disk in counted {
            rest = rest.saturating_add(disk.between);
            for class in &disk.classes {
                let part = class.part.as_deref().filter(|name| named(name));
                let sum = part.map_or(&mut rest, |name| parts.entry(name).or_default());
                *sum = sum.saturating_add(class.own);
            }
        }
        if let Some(declared) = parts.remove(REST) {
            rest = rest.saturating_add(declared);
        }
        let mut parts: Vec<(&str, u64)> = parts.into_iter().collect();
        if parts.is_empty() {
            return None;
        }
        // The largest first, by name where two hold as much, so
        // which are said is the same at each reading.
        parts.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(other.0)));
        for (_, bytes) in parts.drain((PARTS_MOST - 1).min(parts.len())..) {
            rest = rest.saturating_add(bytes);
        }
        parts.sort_unstable();
        parts.push((REST, rest));
        let part = |(name, bytes): (&str, u64)| Part {
            name: name.to_owned(),
            bytes,
        };
        Some(Self {
            at: Self::ended(oldest)?,
            whole: counted.iter().all(|disk| disk.whole != Some(false)),
            parts: parts.into_iter().map(part).collect(),
        })
    }
}

/// What the plain file at `path` holds; none where it is no such
/// file or goes on past [`KEPT_MOST`].
fn bytes(path: &Path) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut held = Vec::new();
    let read = file.take(KEPT_MOST + 1).read_to_end(&mut held).ok()?;
    u64::try_from(read)
        .is_ok_and(|read| read <= KEPT_MOST)
        .then_some(held)
}

/// What another node said of what holds a machine's disks, or none
/// where the word is in no shape known here, holds no part or more
/// than [`PARTS_MOST`], or names a part as no part is named: so a
/// newer node's word costs its record only this, never the whole
/// machine. A word that can't be read at all is none said too, where
/// [`crate::heard::word`] reads it apart.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<DiskUses>, D::Error> {
    let said = crate::heard::misread::word("disk_uses", said)?;
    Ok(crate::heard::misread::mapped("disk_uses", said))
}
