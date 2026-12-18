//! The records a run takes from the stores, and those it holds back.
//!
//! A quest's record, as the harness defines it, is the README, its
//! Journey, the ID-named documents in the kind folders, and one
//! attachments/ folder the documents cite. The harness keeps its own
//! bookkeeping for the quest in a harness.log beside them, taken too. Working
//! material lives in the quest's scratch folder, outside the quests folder, so
//! nothing else here is the backup's business.
//!
//! The Journey is in three places, each a document: a file for each day
//! and machine in attachments/journey/, so that two machines never write
//! one file, with the later parts a long day is kept in, the JOURNEY.md
//! beside the README
//! that held it before, and the attachments/journey.md it sat in first. The
//! harness reads the three as one Journey, so the backup takes the three as
//! documents: whatever the secret scan says, and whether or not anything
//! cites them. Taken as attachments, a day's file the scan flagged would be
//! held back, and the quest's history from that day lost with it.
//!
//! A run reads again only the hyphae whose files moved since the last one
//! (unmoved.rs): the stores hold tens of thousands of records, of which an
//! hour moves a few hundred.

mod unmoved;

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

#[cfg(test)]
pub(crate) use unmoved::a_run_begins_later_by;
pub use unmoved::{AsRead, made_for};

use crate::citations::cited_attachments;
use crate::error::{Doing, Error, Result};
use crate::places::{Places, contracted_document};
use crate::text;

pub const DOCUMENT_DIRS: [&str; 4] = ["plans", "research", "briefs", "reports"];
pub const ATTACHMENTS: &str = "attachments";
/// A quest's Journey as it was kept whole, a document beside its README.
pub const JOURNEY: &str = "JOURNEY.md";
/// The folder under the attachments a quest's Journey is written in.
pub const JOURNEY_FOLDER: &str = "journey";
/// The file under the attachments a quest's Journey sat in first.
pub const FORMER_JOURNEY: &str = "journey.md";
/// What the harness notes of a quest by itself, a JSON line an entry: rank
/// moves, aliases and sessions. It's text the person didn't write, so it's
/// scanned for secrets as an attachment is.
pub const HARNESS_LOG: &str = "harness.log";

// The document's and the quest's patterns take a name with a newline at
// its end too, as the harness's own reading of these names does. Each
// takes two prefixes for one thing: the one every record made so far
// carries, and the mycelium's word for it (HYPH for a hypha; RHIZ, HAUS,
// INOC and PRNT for a plan, research, a brief and a report), which the
// harness reads beside it. A record renamed into those words and passed
// over here would be left out of every backup from that day.
pub static DOCUMENT_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(PLAN|RHIZ|RSCH|HAUS|BRIF|INOC|RPRT|PRNT)-\d{8}-[0-9A-Z]{6}\.md\n?$")
        .expect("the document pattern is valid")
});
pub static QUEST_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(QEST|HYPH)-\d{8}-[0-9A-Z]{6}\n?$").expect("the hypha pattern is valid")
});
/// One machine's Journey entries of one day, by its name in the Journey's
/// folder: 2026-12-04-from-laptop.md, or a later part of that day, which
/// the harness begins once an entry would take the file before it past a
/// size: 2026-12-04.2-from-laptop.md, numbered from 2 in digits alone
/// with no zero first. It's the harness's own pattern, its
/// `JOURNEY_DAY_FILE_NAME`, which takes no newline at the name's end; the
/// harness says any other character of a machine's name as a dash and
/// drops the dashes at its start, so this takes every name it writes. The
/// digits are spelled out since `\d` here takes other scripts' digits,
/// which the harness's doesn't. A part taken for an attachment would be
/// held back where the scan flags it, and what it cites left out.
static JOURNEY_DAY_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^[0-9]{4}-[0-9]{2}-[0-9]{2}(\.([2-9]|[1-9][0-9]+))?",
        r"-from-[A-Za-z0-9.][A-Za-z0-9.-]*\.md$",
    ))
    .expect("the Journey day pattern is valid")
});

// What the quest machinery and Finder leave behind: the quest lock, the
// atomic writer's half-written files (in a .writing folder beside the file,
// or beside the file itself as older code left them) and Finder's notes.
static MACHINERY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(\.quest\.lock|\.DS_Store|\.writing|\..+\.tmp-\d+-.*)\n?$")
        .expect("the machinery pattern is valid")
});

// The attachment limits, the same numbers as core's ATTACHMENT_LIMITS: text
// with no NUL in its first SNIFF_BYTES up to TEXT_LIMIT, a raster image up to
// IMAGE_LIMIT, and never a type that holds raw data.
const MIB: u64 = 1 << 20;
pub const TEXT_LIMIT: u64 = MIB;
pub const IMAGE_LIMIT: u64 = 5 * MIB;
const SNIFF_BYTES: u64 = 8192;
const IMAGE_TYPES: [&str; 9] = [
    "png", "jpg", "jpeg", "gif", "webp", "avif", "heic", "bmp", "ico",
];
/// The types that hold raw data, a blank between each: one string, since a
/// list of them laid one a line repeats core's own line for line.
const RAW_DATA_TYPES: &str = "db sqlite sqlite3 zip tar tgz gz zst xz bz2 7z pack idx jsonl ndjson \
    log trace pcap dump core heapsnapshot cpuprofile slab bin parquet arrow wasm o a so dylib jar \
    class pyc";

pub const RULES: &str = "governance/rules.json";
pub const FACTS: &str = "memory/facts.sql";

/// The stores a backup reads and a restore writes, and how their paths are
/// written.
#[derive(Debug, Clone)]
pub struct Sources {
    pub quests: PathBuf,
    pub rules: PathBuf,
    pub memory: PathBuf,
    /// Record versions read by hand and judged safe.
    pub cleared: Option<PathBuf>,
    pub places: Places,
}

impl Sources {
    /// The stores that aren't where they should be. A backup that skipped
    /// them would go stale without a word, as the Mac's memory did when the
    /// harness moved it.
    pub fn missing(&self) -> Vec<String> {
        let mut gone = Vec::new();
        if !self.quests.is_dir() {
            gone.push(format!("hyphae at {}", self.quests.display()));
        }
        if !self.rules.is_file() {
            gone.push(format!("rules at {}", self.rules.display()));
        }
        if !self.memory.is_file() {
            gone.push(format!("memory at {}", self.memory.display()));
        }
        gone
    }
}

/// A record as a run takes it: a file, stored as it is, bytes made from
/// one, or the blob an earlier run stored for a file that hasn't moved
/// since, which this run never opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    File(PathBuf),
    Bytes(Vec<u8>),
    Stored(String),
}

impl Record {
    /// What the record holds. A record taken as it was stored was never
    /// read, and is only ever one that needs no reading (unmoved.rs), so
    /// asking for it is a fault here rather than a file to open.
    pub fn contents(&self) -> Result<Vec<u8>> {
        match self {
            Record::File(path) => fs::read(path).doing(|| format!("reading {}", path.display())),
            Record::Bytes(bytes) => Ok(bytes.clone()),
            Record::Stored(blob) => Err(Error::Unexpected(format!(
                "a record taken as an earlier run stored it, {blob}, was asked for"
            ))),
        }
    }
}

/// Why a record is held back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Problem {
    InACheckout,
    RawData,
    NotAFile,
    TooLarge,
    Binary,
    Secret,
    /// The secret scan isn't proven to have read it (secrets.rs).
    Unscanned,
}

impl Problem {
    /// Every problem, so one can be read back from its words.
    const ALL: [Problem; 7] = [
        Problem::InACheckout,
        Problem::RawData,
        Problem::NotAFile,
        Problem::TooLarge,
        Problem::Binary,
        Problem::Secret,
        Problem::Unscanned,
    ];

    /// The problem in a run's own words.
    fn words(self) -> &'static str {
        match self {
            Problem::InACheckout => "in a checkout",
            Problem::RawData => "raw data",
            Problem::NotAFile => "not a file",
            Problem::TooLarge => "too large",
            Problem::Binary => "binary",
            Problem::Secret => "secret",
            Problem::Unscanned => "unscanned",
        }
    }

    /// The problem these words say, or None when they say none.
    fn said_as(words: &str) -> Option<Problem> {
        Problem::ALL
            .into_iter()
            .find(|problem| problem.words() == words)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.words())
    }
}

/// What a run takes, by backup path.
///
/// Documents are committed whatever the secret scan says, since losing a
/// plan costs more than a leak the scan may have misread; the audited
/// records, attachments and the lessons, are held back if it flags them
/// or isn't proven to have read them.
/// Held records already break the limits. A document whose frontmatter
/// names paths is taken as bytes, its paths written against the
/// placeholders.
#[derive(Debug, Default)]
pub struct Selection {
    pub documents: BTreeMap<String, Record>,
    pub audited: BTreeMap<String, Record>,
    pub held: BTreeMap<String, Problem>,
    /// Each hypha's files as the run found them, by the hypha's name, for
    /// the next run to know one that hasn't moved by (unmoved.rs), but
    /// for a hypha a file of which changed as the run began.
    pub signatures: BTreeMap<String, String>,
    /// How many hyphae the run found, and how many of them it read again
    /// rather than took as a run before read them.
    pub hyphae: usize,
    pub hyphae_read: usize,
}

/// What a run takes from the stores, holding back what breaks the limits,
/// reading every hypha.
pub fn select_records(sources: &Sources) -> Result<Selection> {
    select_records_since(sources, &AsRead::none(), &|_, _| false)
}

/// What a run takes from the stores, holding back what breaks the limits.
///
/// A hypha whose files are as a run before read them is taken as that run
/// took it, none of its files opened, where `stands` says of each record
/// it took, by backup path and blob, that the blob still serves: the
/// repository holds it for that path, or it is held back whatever it
/// holds.
pub fn select_records_since(
    sources: &Sources,
    before: &AsRead,
    stands: &dyn Fn(&str, &str) -> bool,
) -> Result<Selection> {
    let began = unmoved::now();
    let mut selection = Selection::default();
    selection
        .audited
        .insert(RULES.to_owned(), Record::File(sources.rules.clone()));
    for quest in sorted_entries(&sources.quests)? {
        // A hidden folder is no quest: it's a restore still being laid out.
        let hidden = quest
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."));
        if !quest.is_dir() || quest.is_symlink() || hidden {
            continue;
        }
        selection.hyphae += 1;
        // A hypha whose files can't all be looked at, as a folder this
        // account may not search, is read as every hypha once was, which
        // passes over it or refuses it as it always did: it is only never
        // taken as an earlier run read it.
        let surveyed = unmoved::survey(&quest, began)
            .ok()
            .filter(|surveyed| surveyed.settled);
        let known = quest.file_name().and_then(|name| name.to_str());
        if let Some(name) = known
            && let Some(surveyed) = &surveyed
            && let Some(took) = before.took(name, &surveyed.signature)
            && took.stands(name, stands)
        {
            took.take_into(&mut selection, name);
            selection
                .signatures
                .insert(name.to_owned(), surveyed.signature.clone());
            continue;
        }
        selection.hyphae_read += 1;
        let documents = documents_in(&quest)?;
        if documents.is_empty() {
            continue;
        }
        let Some(name) = quest.file_name().and_then(|name| name.to_str()) else {
            return Err(Error::Unexpected(format!(
                "a hypha's name isn't UTF-8: {}",
                quest.display()
            )));
        };
        let mut texts = Vec::with_capacity(documents.len());
        for (within, path) in documents {
            let data = fs::read(&path).doing(|| format!("reading {}", path.display()))?;
            texts.push(text::with_newlines(&String::from_utf8_lossy(&data)));
            let record = contracted_document(&data, &sources.places)
                .map_or(Record::File(path), Record::Bytes);
            selection
                .documents
                .insert(format!("quests/{name}/{within}"), record);
        }

        let log = quest.join(HARNESS_LOG);
        if log.symlink_metadata().is_ok() {
            let key = format!("quests/{name}/{HARNESS_LOG}");
            if let Some(problem) = text_problem(&log)? {
                selection.held.insert(key, problem);
            } else {
                selection.audited.insert(key, Record::File(log));
            }
        }

        let found = attachments_in(&quest)?;
        let listed: Vec<String> = found.keys().cloned().collect();
        for within in cited_attachments(name, &texts, &listed) {
            let key = format!("quests/{name}/{within}");
            let path = &found[&within];
            if let Some(problem) = attachment_problem(path, &within)? {
                selection.held.insert(key, problem);
            } else {
                selection.audited.insert(key, Record::File(path.clone()));
            }
        }
        // A link where the Journey is kept is said whether or not anything
        // cites it, as the Journey is taken: part of it is missing here.
        for (within, path) in &found {
            if path.is_symlink() && is_a_place_of_the_journey(within) {
                selection
                    .held
                    .entry(format!("quests/{name}/{within}"))
                    .or_insert(Problem::NotAFile);
            }
        }
        if let Some(surveyed) = surveyed {
            selection
                .signatures
                .insert(name.to_owned(), surveyed.signature);
        }
    }
    Ok(selection)
}

/// A quest's documents, by quest-relative path: its README, its Journey and
/// the ID-named files in its kind folders, each a file and no symlink.
fn documents_in(quest: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut documents = vec![
        ("README.md".to_owned(), quest.join("README.md")),
        (JOURNEY.to_owned(), quest.join(JOURNEY)),
    ];
    documents.extend(journey_under_attachments(quest)?);
    for folder in DOCUMENT_DIRS {
        let directory = quest.join(folder);
        if !directory.is_dir() || directory.is_symlink() {
            continue;
        }
        for path in sorted_entries(&directory)? {
            if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && DOCUMENT_NAME.is_match(name)
            {
                documents.push((format!("{folder}/{name}"), path.clone()));
            }
        }
    }
    documents.retain(|(_, path)| path.is_file() && !path.is_symlink());
    Ok(documents)
}

/// The Journey's files under a quest's attachments, by quest-relative path:
/// the file it sat in first and each machine's file of a day. None where
/// the attachments or the Journey's folder is a symlink, since what it
/// leads to is no part of this quest. Each is found by its name as the
/// folder lists it, since a disk that folds case, as a Mac's does, answers
/// for `Journey.md` when asked for `journey.md`, and the attachments list
/// it under the name it has.
fn journey_under_attachments(quest: &Path) -> Result<Vec<(String, PathBuf)>> {
    let attachments = quest.join(ATTACHMENTS);
    let mut journey = Vec::new();
    if !attachments.is_dir() || attachments.is_symlink() {
        return Ok(journey);
    }
    for path in sorted_entries(&attachments)? {
        match path.file_name().and_then(|name| name.to_str()) {
            Some(FORMER_JOURNEY) => {
                journey.push((format!("{ATTACHMENTS}/{FORMER_JOURNEY}"), path));
            }
            Some(JOURNEY_FOLDER) if path.is_dir() && !path.is_symlink() => {
                for day in sorted_entries(&path)? {
                    if let Some(name) = day.file_name().and_then(|name| name.to_str())
                        && JOURNEY_DAY_NAME.is_match(name)
                    {
                        journey.push((format!("{ATTACHMENTS}/{JOURNEY_FOLDER}/{name}"), day));
                    }
                }
            }
            _ => {}
        }
    }
    Ok(journey)
}

/// The entries of a folder, in order by name.
fn sorted_entries(directory: &Path) -> Result<Vec<PathBuf>> {
    let reading = || format!("reading {}", directory.display());
    let mut entries = fs::read_dir(directory)
        .doing(reading)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .doing(reading)?;
    entries.sort();
    Ok(entries)
}

/// Every entry under the quest's attachments/, by quest-relative path, but
/// for the Journey's files, which are taken as documents and would be taken
/// twice. Symlinks and git folders are listed, not entered, so the limits
/// can name them: a symlink named as a Journey file is listed too, since no
/// document is taken through one. A name that isn't UTF-8 is left out, since
/// no document's text can name it.
fn attachments_in(quest: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut found = BTreeMap::new();
    let top = quest.join(ATTACHMENTS);
    if !top.is_dir() || top.is_symlink() {
        return Ok(found);
    }
    let mut stack = vec![(ATTACHMENTS.to_owned(), top)];
    while let Some((within, directory)) = stack.pop() {
        for path in sorted_entries(&directory)? {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if MACHINERY.is_match(name) {
                continue;
            }
            let rel = format!("{within}/{name}");
            if path.is_dir() && !path.is_symlink() && !name.eq_ignore_ascii_case(".git") {
                stack.push((rel, path));
            } else if !(is_document(&rel) && path.is_file() && !path.is_symlink()) {
                found.insert(rel, path);
            }
        }
    }
    Ok(found)
}

/// Why an attachment breaks the limits, or None when it keeps them.
fn attachment_problem(path: &Path, rel: &str) -> Result<Option<Problem>> {
    // However its letters are cased, as a Mac's disk reads them alike and
    // a restore refuses a backup that holds one (restore).
    if rel.split('/').any(|part| part.eq_ignore_ascii_case(".git")) {
        return Ok(Some(Problem::InACheckout));
    }
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let kind = name
        .rfind('.')
        .filter(|dot| *dot > 0)
        .map(|dot| name[dot + 1..].to_lowercase());
    let kind = kind.as_deref();
    if kind.is_some_and(|kind| RAW_DATA_TYPES.split(' ').any(|raw| raw == kind)) {
        return Ok(Some(Problem::RawData));
    }
    if kind.is_some_and(|kind| IMAGE_TYPES.contains(&kind)) {
        if path.is_symlink() || !path.is_file() {
            return Ok(Some(Problem::NotAFile));
        }
        let size = fs::metadata(path)
            .doing(|| format!("reading {}", path.display()))?
            .len();
        return Ok((size > IMAGE_LIMIT).then_some(Problem::TooLarge));
    }
    text_problem(path)
}

/// Why a file kept as text breaks the limits, or None when it keeps them.
fn text_problem(path: &Path) -> Result<Option<Problem>> {
    if path.is_symlink() || !path.is_file() {
        return Ok(Some(Problem::NotAFile));
    }
    let size = fs::metadata(path)
        .doing(|| format!("reading {}", path.display()))?
        .len();
    let mut start = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(SNIFF_BYTES).read_to_end(&mut start))
        .doing(|| format!("reading {}", path.display()))?;
    if start.contains(&0) {
        return Ok(Some(Problem::Binary));
    }
    Ok((size > TEXT_LIMIT).then_some(Problem::TooLarge))
}

/// Whether a path inside a quest is one of its documents, not an
/// attachment. The harness writes a document's frontmatter, so its paths
/// are rewritten.
pub fn is_document(within: &str) -> bool {
    let (folder, name) = within.split_once('/').unwrap_or((within, ""));
    within == "README.md"
        || within == JOURNEY
        || (DOCUMENT_DIRS.contains(&folder) && DOCUMENT_NAME.is_match(name))
        || (folder == ATTACHMENTS && is_journey_under_attachments(name))
}

/// Whether a path beneath a quest's attachments/ is one of the Journey's
/// files: the one it sat in first, or a machine's file of a day, directly
/// in the Journey's folder.
fn is_journey_under_attachments(below: &str) -> bool {
    below == FORMER_JOURNEY
        || below.split_once('/').is_some_and(|(folder, name)| {
            folder == JOURNEY_FOLDER && JOURNEY_DAY_NAME.is_match(name)
        })
}

/// Whether a path inside a quest is where the Journey is kept under its
/// attachments: one of its files there, or its folder.
fn is_a_place_of_the_journey(within: &str) -> bool {
    within.strip_prefix(ATTACHMENTS).is_some_and(|below| {
        below
            .strip_prefix('/')
            .is_some_and(|below| below == JOURNEY_FOLDER || is_journey_under_attachments(below))
    })
}

#[cfg(test)]
mod tests;
