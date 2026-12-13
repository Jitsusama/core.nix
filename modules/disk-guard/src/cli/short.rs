//! What an account says of a night's balance that left a disk short of
//! room in no chunk (../../../disko/chunks-given-back.sh). Btrfs gives
//! metadata room only from what is in no chunk, so a disk short of it
//! fails writes as full while `df` shows room free. The balance keeps
//! its word in a file while a night ended so, and removes it when one
//! ends with room enough. The machine's config names the file and the
//! disk it is of, and the account of that disk says the word, in its
//! answer and in its words. The guard does nothing for it.

use super::Env;
use crate::config::{ChunksShort, Config};
use crate::units::shown as size;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

/// The word as the night keeps it: the second it ended, 0 where it
/// couldn't read the clock, the bytes in no chunk as it last read
/// them, and the bytes under which a disk is short.
#[derive(Deserialize)]
struct Kept {
    ended: u64,
    free: u64,
    floor: u64,
}

/// The night's word as it is now, and the disk it is of.
pub(super) struct Short {
    /// The disk, as `pool::pool` tells one, or why it can't be told.
    disk: Result<u64, String>,
    /// The word, where a night kept one, or why it can't be read.
    word: Result<Option<Kept>, String>,
}

/// The file and the disk the machine's config names, where it names
/// them.
pub(super) fn declared(env: &Env) -> Option<ChunksShort> {
    // A machine with no config names no word, and what a config that
    // won't read holds a disk to is said where the budgets read it
    // (`budgets_unread`): a night's word is then not looked for.
    let text = std::fs::read_to_string(&env.system_config).ok()?;
    Config::parse(&text).ok()?.account.chunks_short
}

impl Short {
    /// The word the machine under `env` names, as its file says it now.
    pub(super) fn of(env: &Env) -> Option<Short> {
        let named = declared(env)?;
        let unread = |why: &dyn std::fmt::Display| format!("{}: {why}", named.file.display());
        let word = match std::fs::read(&named.file) {
            Ok(kept) => serde_json::from_slice(&kept)
                .map(Some)
                .map_err(|why| unread(&why)),
            // The night removes its word as it ends with room enough,
            // and keeps none before its first: no file is no word.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(unread(&error)),
        };
        let disk = crate::pool::pool(&named.of).map_err(|why| {
            let of = named.of.display();
            format!("{of}: the disk the night's word is of can't be told: {why}")
        });
        Some(Short { disk, word })
    }

    /// The word, or why it can't be read, where it is of the disk
    /// `path` is on and says anything.
    fn said_of(&self, path: &Path) -> Option<Result<&Kept, &str>> {
        // A path whose disk can't be told is on none the word is of.
        let asked = crate::pool::pool(path).ok()?;
        match (&self.word, &self.disk) {
            (Ok(None), _) => None,
            (_, Ok(disk)) if *disk != asked => None,
            // A word of a disk that can't be told may be of this one:
            // said beside none, it would read as room enough.
            (Err(why), _) | (Ok(Some(_)), Err(why)) => Some(Err(why)),
            (Ok(Some(kept)), Ok(_)) => Some(Ok(kept)),
        }
    }
}

/// What the account of the disk `path` is on answers as `chunks_short`:
/// nothing where no word is of that disk, or the night's three figures,
/// or why the word couldn't be read where one is there that won't.
pub(super) fn json(short: Option<&Short>, path: &Path) -> Value {
    match short.and_then(|short| short.said_of(path)) {
        None => Value::Null,
        Some(Ok(kept)) => json!({
            "ended_at": (kept.ended != 0).then_some(kept.ended),
            "unallocated_bytes": kept.free,
            "floor_bytes": kept.floor,
            "unread": null,
        }),
        Some(Err(why)) => json!({
            "ended_at": null, "unallocated_bytes": null, "floor_bytes": null, "unread": why,
        }),
    }
}

/// What the account of the disk `path` is on says in words, where a
/// word is of that disk.
pub(super) fn words(short: Option<&Short>, path: &Path) -> Option<String> {
    let kept = match short?.said_of(path)? {
        Ok(kept) => kept,
        Err(why) => {
            return Some(format!(
                "Whether the night's balance left this disk short of room in no chunk isn't \
                 known: its word couldn't be read ({why})."
            ));
        }
    };
    // A second past what a clock can say names no time.
    let at = i64::try_from(kept.ended).ok().filter(|at| *at != 0);
    let when = at.map_or_else(String::new, |at| {
        format!(", at {},", terminal_kit::time::rfc3339(at))
    });
    Some(format!(
        "The night's balance last ended{when} with {} of this disk in no chunk, under the \
         {} below which it is short: metadata then finds no room to grow, and writes fail as \
         full while room shows free. That is the night's reading, not the disk's now, and \
         it stands until a night ends with that much or more.",
        size(kept.free),
        size(kept.floor),
    ))
}
