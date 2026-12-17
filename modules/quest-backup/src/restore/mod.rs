//! A restore: a machine's backup merged into the stores pi reads, never
//! overwriting what's here unless asked.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{Doing, Error, Result};
use crate::memory::{append_facts, copy_database, new_memory, seed_memory};
use crate::places::expanded_document;
use crate::records::{FACTS, QUEST_NAME, RULES, Sources, is_document};
use crate::repository::Repository;

/// What a restore is asked to do.
#[derive(Debug, Clone, Default)]
pub struct Asked {
    /// The quests to restore, or every one when empty.
    pub only: BTreeSet<String>,
    /// Whether a quest that's here is replaced, rather than kept.
    pub replace_local: bool,
    /// Whether to say what it would do, and change nothing.
    pub dry_run: bool,
}

/// What a restore did, or with a dry run would do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Restored {
    pub added: Vec<String>,
    pub replaced: Vec<String>,
    pub kept: Vec<String>,
    pub rules: usize,
    pub facts: usize,
    pub snapshot: Option<PathBuf>,
    pub rule_ids: Vec<String>,
}

/// Merge the backup's tip into the local stores.
///
/// A quest that exists locally is kept, or when replacing moved into the
/// snapshot first; rules join by id; facts are appended after the local
/// ones in the order they were made, leaving out any whose scope and text
/// are here already. A store that isn't here yet, as on a machine being
/// rebuilt or a scratch folder, is made from the backup's. The local rules
/// and memory are copied into the snapshot before anything changes.
///
/// Restoring named quests brings only those quests' facts and no rules: a
/// restore has no way to tell a rule deleted here from one added there, so
/// it brings rules back only when asked to restore everything.
pub fn restore(
    backup: &Repository,
    sources: &Sources,
    snapshot: &Path,
    asked: &Asked,
) -> Result<Restored> {
    let blobs = backup.blobs(backup.head()?.as_deref())?;
    let quests = quests_in(&blobs)?;
    let unknown: Vec<&str> = asked
        .only
        .iter()
        .filter(|quest| !quests.contains_key(*quest))
        .map(String::as_str)
        .collect();
    if !unknown.is_empty() {
        return Err(Error::Refused(format!(
            "the backup holds no {}",
            unknown.join(", ")
        )));
    }

    let chosen: Vec<&String> = if asked.only.is_empty() {
        quests.keys().collect()
    } else {
        asked.only.iter().collect()
    };
    let local: Vec<String> = chosen
        .iter()
        .filter(|quest| sources.quests.join(quest).exists())
        .map(|quest| (*quest).clone())
        .collect();
    let (kept, replaced) = if asked.replace_local {
        (Vec::new(), local.clone())
    } else {
        (local.clone(), Vec::new())
    };
    let added: Vec<String> = chosen
        .iter()
        .filter(|quest| !local.contains(quest))
        .map(|quest| (*quest).clone())
        .collect();
    let rules = match blobs.get(RULES) {
        Some(blob) if asked.only.is_empty() => {
            Some(merged_rules(&sources.rules, &backup.read(blob)?)?)
        }
        _ => None,
    };
    let scopes: Option<BTreeSet<String>> = (!asked.only.is_empty()).then(|| {
        asked
            .only
            .iter()
            .map(|quest| format!("quest:{quest}"))
            .collect()
    });
    let facts = match blobs.get(FACTS) {
        Some(blob) => Some(
            String::from_utf8(backup.read(blob)?)
                .map_err(|_| Error::Unexpected("the backup's memory isn't UTF-8".to_owned()))?,
        ),
        None => None,
    };
    let seeding = facts.is_some() && !sources.memory.is_file();
    let new_facts = match &facts {
        Some(dump) if !dump.is_empty() => new_memory(&sources.memory, dump, scopes.as_ref())?,
        _ => Vec::new(),
    };
    let rule_ids = rules
        .as_ref()
        .map(|(_, ids)| ids.clone())
        .unwrap_or_default();
    let outcome = Restored {
        added,
        replaced,
        kept,
        rules: rule_ids.len(),
        facts: new_facts.len(),
        snapshot: (!asked.dry_run).then(|| snapshot.to_owned()),
        rule_ids,
    };
    if asked.dry_run {
        return Ok(outcome);
    }

    make_snapshot(sources, snapshot)?;
    fs::create_dir_all(&sources.quests).doing(|| format!("making {}", sources.quests.display()))?;
    for quest in outcome.added.iter().chain(&outcome.replaced) {
        write_quest(backup, sources, quest, &quests[quest], snapshot)?;
    }
    if let Some((text, ids)) = &rules
        && !ids.is_empty()
    {
        if let Some(parent) = sources.rules.parent() {
            fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
        }
        write_atomically(&sources.rules, text)?;
    }
    match &facts {
        Some(dump) if seeding => seed_memory(&sources.memory, dump, scopes.as_ref())?,
        _ => append_facts(&sources.memory, &new_facts)?,
    }
    Ok(outcome)
}

/// The quests a backup holds, each with its files' blobs by quest-relative
/// path.
///
/// A path is a tree's own word, and git lists a tree it was sent whatever
/// its names, so one that climbs out of its quest, or lays a `.git` folder
/// for git to read its settings from, is refused before anything is
/// written, a dry run included: the remote may be open to others' pushes
/// (home.nix), and no backup made here holds either (records). `.git` is
/// refused however its letters are cased, as a Mac's disk reads them
/// alike. A folder laid out as a bare repository, which needs no such
/// name and whose settings git would read if run inside it, is not
/// looked for: nothing here tells one from a quest's own files.
fn quests_in(
    blobs: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, BTreeMap<String, String>>> {
    let mut quests: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (path, blob) in blobs {
        let (top, rest) = path.split_once('/').unwrap_or((path, ""));
        let (quest, within) = rest.split_once('/').unwrap_or((rest, ""));
        if top == "quests" && QUEST_NAME.is_match(quest) && !within.is_empty() {
            let leaves = |part: &str| matches!(part, "" | "." | "..");
            let checkout = |part: &str| part.eq_ignore_ascii_case(".git");
            if within.split('/').any(|part| leaves(part) || checkout(part)) {
                return Err(Error::Refused(format!(
                    "the backup holds {path:?}, which a restore would write outside its quest \
                     or as a checkout git runs. No backup this program made holds one, and \
                     others may be able to push to the remote, so find where this chain came \
                     from before restoring from it"
                )));
            }
            quests
                .entry(quest.to_owned())
                .or_default()
                .insert(within.to_owned(), blob.clone());
        }
    }
    Ok(quests)
}

/// Make the snapshot, holding the local rules and memory as they are.
fn make_snapshot(sources: &Sources, snapshot: &Path) -> Result<()> {
    let parent = snapshot.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
    fs::create_dir(snapshot).doing(|| format!("making {}", snapshot.display()))?;
    if sources.rules.is_file() {
        copy_with_times(&sources.rules, &snapshot.join("rules.json"))?;
    }
    if sources.memory.is_file() {
        copy_database(&sources.memory, &snapshot.join("memory.db"))?;
    }
    Ok(())
}

/// Copy a file with its permissions and the times it was last read and
/// changed. The copy is opened only to read when its times are set, since
/// a file's owner may set them without write access, and a copy of a
/// read-only file is read-only too.
fn copy_with_times(source: &Path, target: &Path) -> Result<()> {
    let copying = || format!("copying {} to {}", source.display(), target.display());
    fs::copy(source, target).doing(copying)?;
    let metadata = fs::metadata(source).doing(copying)?;
    let times = fs::FileTimes::new()
        .set_accessed(metadata.accessed().doing(copying)?)
        .set_modified(metadata.modified().doing(copying)?);
    fs::File::open(target)
        .and_then(|file| file.set_times(times))
        .doing(copying)
}

/// Lay the quest out beside the store, then swap it in, so pi never reads
/// half of one.
fn write_quest(
    backup: &Repository,
    sources: &Sources,
    quest: &str,
    files: &BTreeMap<String, String>,
    snapshot: &Path,
) -> Result<()> {
    let staging = sources.quests.join(format!(".{quest}.restoring"));
    // A staging folder left by a restore that died is only half a quest.
    let _ = fs::remove_dir_all(&staging);
    for (within, blob) in files {
        let mut data = backup.read(blob)?;
        if is_document(within) {
            data = expanded_document(data, &sources.places);
        }
        let target = staging.join(within);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
        }
        fs::write(&target, data).doing(|| format!("writing {}", target.display()))?;
    }
    let live = sources.quests.join(quest);
    if live.exists() {
        let moved = snapshot.join("quests");
        match fs::create_dir(&moved) {
            Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
                return Err(error).doing(|| format!("making {}", moved.display()));
            }
            _ => {}
        }
        fs::rename(&live, moved.join(quest))
            .doing(|| format!("moving {} aside", live.display()))?;
    }
    fs::rename(&staging, &live).doing(|| format!("moving {} into place", live.display()))
}

/// The backup's other rules after the local ones, and the ids they bring.
fn merged_rules(local: &Path, theirs: &[u8]) -> Result<(Vec<u8>, Vec<String>)> {
    let mut rules = if local.is_file() {
        let written = fs::read_to_string(local).doing(|| format!("reading {}", local.display()))?;
        rule_list(&written, &local.display().to_string())?
    } else {
        Vec::new()
    };
    let theirs = std::str::from_utf8(theirs)
        .map_err(|_| Error::Unexpected("the backup's rules aren't UTF-8".to_owned()))?;
    let theirs = rule_list(theirs, "the backup's rules")?;
    let known: Vec<Option<Value>> = rules.iter().map(rule_id).collect();
    let new: Vec<Value> = theirs
        .into_iter()
        .filter(|rule| !known.contains(&rule_id(rule)))
        .collect();
    let ids = new
        .iter()
        .map(|rule| written_id(rule_id(rule).as_ref()))
        .collect();
    rules.extend(new);
    let mut text =
        serde_json::to_string_pretty(&Value::Array(rules)).map_err(|source| Error::Json {
            reading: "the merged rules".to_owned(),
            source,
        })?;
    text.push('\n');
    Ok((text.into_bytes(), ids))
}

/// A rules store's rules, each an object.
fn rule_list(written: &str, reading: &str) -> Result<Vec<Value>> {
    let parsed: Value = serde_json::from_str(written).map_err(|source| Error::Json {
        reading: reading.to_owned(),
        source,
    })?;
    match parsed {
        Value::Array(rules) if rules.iter().all(Value::is_object) => Ok(rules),
        _ => Err(Error::Unexpected(format!(
            "{reading} isn't a list of rules"
        ))),
    }
}

/// A rule's id, or None when it has none.
fn rule_id(rule: &Value) -> Option<Value> {
    rule.get("id").cloned()
}

/// A rule's id as it's named: a string as itself, and no id as None.
fn written_id(id: Option<&Value>) -> String {
    match id {
        None | Some(Value::Null) => "None".to_owned(),
        Some(Value::String(id)) => id.clone(),
        Some(Value::Bool(true)) => "True".to_owned(),
        Some(Value::Bool(false)) => "False".to_owned(),
        Some(other) => other.to_string(),
    }
}

/// Replace a file's contents in one move, so nothing reads it half written.
fn write_atomically(path: &Path, data: &[u8]) -> Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let scratch = path.with_file_name(format!(".{name}.restoring"));
    fs::write(&scratch, data).doing(|| format!("writing {}", scratch.display()))?;
    fs::rename(&scratch, path).doing(|| format!("moving {} into place", path.display()))
}

/// What a restore did, or with a dry run would do, in one line.
pub fn describe_restore(restored: &Restored, dry_run: bool) -> String {
    let verb = if dry_run { "would restore" } else { "restored" };
    let mut parts = vec![format!("{verb} {} new quests", restored.added.len())];
    if !restored.replaced.is_empty() {
        parts.push(format!("replaced {}", restored.replaced.join(", ")));
    }
    if !restored.kept.is_empty() {
        parts.push(format!("kept the local {}", restored.kept.join(", ")));
    }
    let mut rules = format!("{} rules", restored.rules);
    if !restored.rule_ids.is_empty() {
        rules = format!("{rules} ({})", restored.rule_ids.join(", "));
    }
    parts.push(format!("{rules} and {} facts", restored.facts));
    if let Some(snapshot) = &restored.snapshot {
        parts.push(format!(
            "the stores as they were are in {}",
            snapshot.display()
        ));
    }
    parts.join("; ")
}

#[cfg(test)]
mod tests;
