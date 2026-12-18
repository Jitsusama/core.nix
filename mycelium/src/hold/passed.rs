//! The records [`super::held`] passes over and says so of in the log,
//! once for each record's path while this process runs, since a hold
//! in no list is otherwise told by nothing: one longer than is read
//! of a record, and one an earlier boot left.
//!
//! A machine may keep the holders' folder through a boot, as a Mac
//! does where Linux keeps it in a folder a boot empties. A record
//! whose holder the boot ended then lies there still, with its
//! socket, and wherever that holder's number has since gone to
//! another process of the account it read as a hold that lives. So a
//! holder writes the boot it runs in into its record ([`record`]),
//! and a record naming another boot is passed over ([`boot_left`]):
//! by its word, never by a clock, since a clock set forward after a
//! holder wrote would take a hold that lives out of every list.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::holder::claimed::CLAIMED;
use super::holder::frozen::FREEZE;
use super::{Held, RECORD_MOST};
use crate::store::folders::{boot_began, boot_id};

/// How long before this boot began a record that names no boot may
/// have been written on a Mac and still be read as this boot's. The
/// clock a boot starts by may be set right after a holder has
/// written, which moves when the boot is said to have begun and not
/// the record's time, and a hold that lives must never leave the
/// list.
const CLOCK_SET_BY: Duration = Duration::from_secs(120);

/// The paths one kind of passing over was said of.
type Said = LazyLock<Mutex<HashSet<PathBuf>>>;

/// Whether `path` is said in `said` for the first time.
fn first(said: &Said, path: &Path) -> bool {
    said.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.to_owned())
}

/// Says in the log that the record at `path` is passed over as longer
/// than is read, once for each path while this process runs, since
/// what is held is read again and again: a hold whose holder may well
/// run then stands in no list, which nothing else would say.
pub(super) fn longer(path: &Path) {
    static SAID: Said = LazyLock::new(Mutex::default);
    if first(&SAID, path) {
        crate::lines::say(&format!(
            "the record {} is longer than the {RECORD_MOST} bytes read of one, so its hold \
             is in no list while it is, though its holder may run; this is said once",
            path.display()
        ));
    }
}

/// What a holder writes as its record: what it holds, what its
/// viewers say, the marks it goes by, the claim it answers and the
/// boot it holds it in.
#[derive(Serialize)]
struct Written<'a> {
    #[serde(flatten)]
    held: &'a Held,
    /// The names every terminal joined now said its viewer draws.
    /// Always written, saying none as `[]`: the key itself is how one
    /// joining tells a holder that reads such names from one that
    /// stops reading a terminal that says them.
    viewers_say: &'a [String],
    /// The marks and asks its holder goes by. Always written: the
    /// key itself is how a node tells a holder that starts nothing
    /// under a claim's mark from one that never looks for it, and
    /// one that freezes its program when asked from one that can't.
    honours: &'static [&'static str],
    /// The run whose claim its holder answers, while its program is
    /// parked under that run's mark.
    #[serde(skip_serializing_if = "Option::is_none")]
    claimed: Option<&'a str>,
    /// The program its holder holds frozen where it stands, while
    /// the hold is parked so.
    #[serde(skip_serializing_if = "Option::is_none")]
    frozen_pid: Option<u32>,
    /// This boot's id, where the system names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    boot: Option<String>,
}

/// The record a holder writes of `held`: what [`Held`] says, after
/// it what its viewers say as `viewers_say`, the marks it goes by as
/// `honours`, a freeze among them where it `freezes`, the run whose
/// claim it answers as `claimed`, left out where it answers none,
/// the program it holds frozen as `frozen_pid`, left out where none
/// is, and then the boot the holder runs in as `boot`, left out where
/// the system names none.
pub(super) fn record(
    held: &Held,
    viewers_say: &[String],
    claimed: Option<&str>,
    (freezes, frozen_pid): (bool, Option<u32>),
) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&Written {
        held,
        viewers_say,
        honours: if freezes {
            &[CLAIMED, FREEZE]
        } else {
            &[CLAIMED]
        },
        claimed,
        frozen_pid,
        boot: boot_id(),
    })
}

/// What tells which boot a record's holder wrote it in.
pub(super) struct Stamp {
    /// The boot the record names, where it names one.
    boot: Option<String>,
    /// When its file was last written.
    written: Option<SystemTime>,
}

impl Stamp {
    /// The stamp of the record whose bytes are `record`, read from the
    /// file `looked` says of, so the time is that very file's.
    pub(super) fn of(record: &[u8], looked: &fs::Metadata) -> Self {
        #[derive(Deserialize)]
        struct Named {
            #[serde(default)]
            boot: Option<String>,
        }
        let named = serde_json::from_slice::<Named>(record).ok();
        Self {
            boot: named.and_then(|named| named.boot),
            written: looked.modified().ok(),
        }
    }
}

/// Whether the record at `path`, stamped `stamp`, is one an earlier
/// boot left: that boot ended its holder, whatever runs under that
/// holder's number now. A record naming a boot is judged by that
/// word alone, against this boot's. One naming none, as a holder of
/// an earlier build wrote it, is read as this boot's, but on a Mac,
/// where it is an earlier boot's if it was last written before this
/// boot began by more than [`CLOCK_SET_BY`].
///
/// What it gives: a hold an earlier boot ended is in no list, so
/// nothing takes its session for held; its record and its socket are
/// left where they lie, and the log says so once. Where the system
/// names no boot, no record is passed over for the boot it names.
pub(super) fn boot_left(path: &Path, stamp: &Stamp) -> bool {
    static SAID: Said = LazyLock::new(Mutex::default);
    let why = match (&stamp.boot, boot_id()) {
        (Some(named), Some(this)) if *named != this => "names another boot than this one",
        (None, _) if cfg!(target_os = "macos") && written_before_boot(stamp.written) => {
            "names no boot and was last written before this machine started"
        }
        _ => return false,
    };
    if first(&SAID, path) {
        crate::lines::say(&format!(
            "the record {} {why}, so that boot's end ended its holder and its hold is in \
             no list, though a process runs under its holder's number; it and its socket \
             are left where they lie, and this is said once",
            path.display()
        ));
    }
    true
}

/// How far the system has said what [`boot_left`] judges a record
/// against: whether it has named this boot, and, on a Mac, whether
/// it has said when this boot began. Each is kept once read, so two
/// answers alike here judge every record alike.
pub(super) fn boot_said() -> (bool, bool) {
    let began = cfg!(target_os = "macos") && boot_began().is_some();
    (boot_id().is_some(), began)
}

/// Whether `written` is before this boot began by more than
/// [`CLOCK_SET_BY`]; not where either is unknown.
fn written_before_boot(written: Option<SystemTime>) -> bool {
    let began = boot_began()
        .and_then(|began| u64::try_from(began).ok())
        .and_then(|began| UNIX_EPOCH.checked_add(Duration::from_millis(began)));
    let (Some(began), Some(written)) = (began, written) else {
        return false;
    };
    began
        .duration_since(written)
        .is_ok_and(|before| before > CLOCK_SET_BY)
}
