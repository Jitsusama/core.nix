//! Files the node serves as kinds of the daemon interface, so a reader
//! asks the node for what another program keeps in a file, and hears each
//! change, without the node learning that file's shape. The files stay
//! their own record: the node's configuration names each kind's file or
//! folder, the field holding its records and the field keying each, or a
//! file to hold whole as one record, and the node passes every record's
//! fields on as they are. A file of JSON lines held whole is one record
//! of its lines, as a talk is.
//!
//! The talks in the steer inboxes are the one shape the node knows, as it
//! carries them itself (`steer`): each `<ADDRESS>/replies/<id>.jsonl` is
//! one record of its whole lines, so a reader hears a talk's every stage
//! without listing folders or reading files itself.
//!
//! A source is read whole when a change reaches its folder, as the
//! program keeping it writes it whole and renames it into place, and its
//! records change on the wire only by what differs.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, UNIX_EPOCH};

use notify::Watcher;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::{Semaphore, mpsc, watch};

use crate::daemon;

mod done;

/// How long a source whose folder is there and can't be watched waits
/// before trying again, and one whose folder isn't there where no
/// folder above it can be watched either; and how often one whose
/// folder isn't there looks for it with nothing said by the watch it
/// keeps above ([`made_or_after`]).
const AGAIN_AFTER: Duration = Duration::from_secs(60);

/// How long after a change the node waits for more before reading, so a
/// burst of writes is read once.
const SETTLED_AFTER: Duration = Duration::from_millis(20);

/// The most watches one wait for a folder that isn't there makes anew
/// with no [`AGAIN_AFTER`] of quiet between ([`made_or_after`]): one
/// for each folder made on the way down to it, eight deep, and past
/// that whatever is above reads as another folder at each look, which
/// no watch follows.
const ANEW_MOST: u32 = 8;

/// How many of each inbox's talks are served whatever their state, the
/// newest, as a launcher shows a session's latest talks rather than
/// every one it was ever told; those still open are served beside them
/// ([`OPEN_EACH`]).
pub const TALKS_EACH: usize = 20;

/// How many talks still open ([`still_open`]) are served of each inbox
/// beside its newest [`TALKS_EACH`], the newest first, so the person's
/// acts, which open talks as their words do, push a talk waiting on
/// its answer out of what is served only past this bound and
/// [`JUDGED_EACH`].
pub const OPEN_EACH: usize = 20;

/// How many of an inbox's talks written before its newest are read to
/// tell whether they are still open, so what one read costs is bounded
/// however many talks an inbox holds.
const JUDGED_EACH: usize = 100;

/// Where one kind's records are kept, as the node serves them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The one file holding them, by its full path, or
    pub file: Option<PathBuf>,
    /// a folder of `.json` files, each holding some, by its full path, or
    pub folder: Option<PathBuf>,
    /// the steer inboxes, by their full path, whose talks are each one
    /// record of its lines, and need nothing else said.
    pub talks: Option<PathBuf>,
    /// The field of each file holding its records: an array of objects,
    /// or an object of them by their keys; or
    pub records: Option<String>,
    /// the id of the one record a file is, held whole, as one that says
    /// how something stands rather than listing things.
    pub whole: Option<String>,
    /// The field keying each record in an array. An object's records are
    /// keyed by their own keys.
    pub key: Option<String>,
    /// The field keying a record in an array instead, when its `key` is
    /// missing or empty.
    pub or: Option<String>,
    /// For a folder, the field of each file put in front of its records'
    /// keys, so two files' records never share one.
    pub by: Option<String>,
}

/// The machine a configuration is read on, for what differs from one
/// machine to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Here {
    /// Its name, the id of a file it holds whole, as it says how this
    /// machine stands.
    pub machine: String,
    /// Its login's runtime folder, if it has one, which a path `within` it
    /// starts from.
    pub runtime: Option<PathBuf>,
}

/// One kind's source as the configuration says it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    #[serde(default)]
    file: Option<PathBuf>,
    #[serde(default)]
    folder: Option<PathBuf>,
    #[serde(default)]
    talks: Option<PathBuf>,
    #[serde(default)]
    within: Option<Within>,
    #[serde(default)]
    records: Option<String>,
    #[serde(default)]
    whole: bool,
    #[serde(default)]
    key: Option<String>,
    #[serde(default)]
    or: Option<String>,
    #[serde(default)]
    by: Option<String>,
}

/// A folder of this machine's that a source's path starts from, for a file
/// kept somewhere that differs from one machine to the next.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Within {
    /// The login's runtime folder.
    Runtime,
}

impl Source {
    /// The file or folder it names.
    fn path(&self) -> &Path {
        self.file
            .as_deref()
            .or(self.folder.as_deref())
            .or(self.talks.as_deref())
            .unwrap_or(Path::new(""))
    }

    /// The folder whose changes may change it: the file's own folder, as
    /// a file renamed into place is a new file there, or the folder.
    fn watched(&self) -> &Path {
        match (&self.file, &self.folder, &self.talks) {
            (Some(file), _, _) => file.parent().unwrap_or(Path::new("/")),
            (None, Some(folder), _) => folder,
            (None, None, Some(talks)) => talks,
            (None, None, None) => Path::new(""),
        }
    }

    /// Whether a change to `path` may change its records: its file, for a
    /// folder one of its record files or the folder itself going, and for
    /// the talks a talk's file or a folder made or gone, never a steer.
    fn touched_by(&self, path: &Path) -> bool {
        // A Mac names paths as the system resolves them, which may not be
        // how they were given, so only names are compared.
        let name = path.file_name();
        if self.talks.is_some() {
            return path
                .extension()
                .is_none_or(|extension| extension == "jsonl");
        }
        match &self.file {
            Some(file) => name.is_some() && name == file.file_name(),
            None => is_record_file(path) || (name.is_some() && name == self.watched().file_name()),
        }
    }
}

/// The kinds a configuration file names, as a JSON object of sources by
/// kind, read on the machine `here` is, refusing one named like a kind
/// the node holds itself, in `held`.
///
/// # Errors
///
/// When the file can't be read, isn't sources by kind, or names one
/// whose kind or path can't be served.
pub fn configured(
    file: &Path,
    held: &[&str],
    here: &Here,
) -> Result<BTreeMap<String, Source>, String> {
    let read = fs::read(file).map_err(|error| format!("{}: {error}", file.display()))?;
    let said: BTreeMap<String, Said> = serde_json::from_slice(&read)
        .map_err(|error| format!("{} isn't sources by kind: {error}", file.display()))?;
    said.into_iter()
        .map(|(kind, said)| {
            let source = source_of(&kind, said, held, here)
                .map_err(|why| format!("{} can't serve {kind:?}: {why}", file.display()))?;
            Ok((kind, source))
        })
        .collect()
}

/// The source `said` is for `kind`, its path placed on the machine `here`
/// is, or why it can't be served.
fn source_of(kind: &str, said: Said, held: &[&str], here: &Here) -> Result<Source, &'static str> {
    if kind.is_empty() || kind.contains(':') {
        return Err("a kind is a name with no `:`");
    }
    if held.contains(&kind) {
        return Err("the node holds that kind itself");
    }
    let named = [
        said.file.is_some(),
        said.folder.is_some(),
        said.talks.is_some(),
    ];
    if named.into_iter().filter(|named| *named).count() != 1 {
        return Err("it names a `file`, a `folder` or `talks`, and only one");
    }
    if said.talks.is_some()
        && (said.records.is_some()
            || said.whole
            || said.key.is_some()
            || said.or.is_some()
            || said.by.is_some())
    {
        return Err("a talk is one record of its lines, so talks name nothing else");
    }
    if said.by.is_some() && said.folder.is_none() {
        return Err("only a folder's files have a `by`");
    }
    if said.talks.is_none() && said.records.is_some() == said.whole {
        return Err("it names its `records`, or is held `whole`, and only one");
    }
    if said.whole && (said.folder.is_some() || said.key.is_some() || said.or.is_some()) {
        return Err("a file held whole is one record, so it names no folder, `key` or `or`");
    }
    if said.or.is_some() && said.key.is_none() {
        return Err("an `or` stands in for a `key`, so it needs one");
    }
    let start = match said.within {
        None => None,
        Some(Within::Runtime) => Some(
            here.runtime
                .as_deref()
                .ok_or("this machine has no runtime folder for it to be within")?,
        ),
    };
    let placed = |path: Option<PathBuf>| {
        path.map(|path| match start {
            None if path.is_absolute() => Ok(path),
            None => Err("its path is a full one, unless it is `within` a folder of this machine's"),
            Some(start)
                if path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))) =>
            {
                Ok(start.join(path))
            }
            Some(_) => Err("a path within a folder goes down from it, never up or from the root"),
        })
        .transpose()
    };
    Ok(Source {
        file: placed(said.file)?,
        folder: placed(said.folder)?,
        talks: placed(said.talks)?,
        records: said.records,
        whole: said.whole.then(|| here.machine.clone()),
        key: said.key,
        or: said.or,
        by: said.by,
    })
}

/// What a source held when last read: its records by key, and why any of
/// it couldn't be read.
#[derive(Debug, Clone, Default, PartialEq)]
struct Read {
    records: BTreeMap<String, Value>,
    refused: Option<String>,
    /// Why its source wasn't there as it was read, as [`absent`] says.
    absent: Option<String>,
    /// When the first of its talks served only as still open passes
    /// its day, in milliseconds since the epoch. No file changes then,
    /// so the talks are read again then ([`changed_or_passed`]); it is
    /// taken out before what was read is kept.
    passes: Option<i64>,
}

/// Why `source`'s file or folder isn't there, where it isn't: read, it
/// holds nothing, which is no trouble to show, but it may be misnamed or
/// on a mount not made, so it is no record read whole.
fn absent(source: &Source) -> Option<String> {
    let path = source.file.as_ref().or(source.folder.as_ref())?;
    match path.try_exists() {
        Ok(true) => None,
        Ok(false) => Some(format!("{} isn't there", path.display())),
        Err(error) => Some(format!("{} can't be looked at ({error})", path.display())),
    }
}

/// `read`'s records, where they were read whole: why not, where any of
/// them was refused or its source wasn't there as they were read, though
/// it be there since.
fn whole(read: &Read) -> Result<BTreeMap<String, Value>, String> {
    match (&read.refused, &read.absent) {
        (Some(why), _) | (None, Some(why)) => Err(why.clone()),
        (None, None) => Ok(read.records.clone()),
    }
}

/// Reads `kind`'s records from `source` now, looking whether it is there
/// before the read and again after it, so one gone at either look, or
/// between them, is never read whole as holding nothing. One made after
/// the first look is read whole the next read, as made it changes.
fn read(kind: &str, source: &Source) -> Read {
    let before = absent(source);
    let read = read_there(kind, source);
    Read {
        absent: before
            .or_else(|| read.absent.clone())
            .or_else(|| absent(source)),
        ..read
    }
}

/// Reads `kind`'s records from `source` now, as it stands.
fn read_there(kind: &str, source: &Source) -> Read {
    match (&source.file, &source.folder) {
        (Some(file), _) => match read_file(kind, source, file) {
            // Gone as it is read, though both looks see it there.
            Ok(None) => Read {
                absent: Some(format!("{} isn't there", file.display())),
                ..Read::default()
            },
            Ok(Some(records)) => Read {
                records,
                ..Read::default()
            },
            Err(why) => Read {
                refused: Some(why),
                ..Read::default()
            },
        },
        (None, Some(folder)) => read_folder(kind, source, folder),
        (None, None) => source
            .talks
            .as_deref()
            .map_or_else(Read::default, |talks| read_talks(kind, talks)),
    }
}

/// Reads the newest [`TALKS_EACH`] talks of each inbox in `inboxes`,
/// and beside them the newest [`OPEN_EACH`] still open among the
/// [`JUDGED_EACH`] written before those. Each is one record keyed
/// `<ADDRESS>/<id>` of its address, its id and its whole lines, in the
/// order they were written; a line still being written is left for the
/// next read, and one that isn't JSON is passed over. It says when the
/// first of those served only as still open passes its day
/// ([`Read::passes`]).
fn read_talks(kind: &str, inboxes: &Path) -> Read {
    let addresses = match fs::read_dir(inboxes) {
        Ok(addresses) => addresses,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Read::default(),
        Err(error) => {
            return Read {
                refused: Some(format!("{}: {error}", inboxes.display())),
                ..Read::default()
            };
        }
    };
    let mut read = Read::default();
    for address in addresses.filter_map(Result::ok) {
        let Some(address_name) = address.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let Ok(files) = fs::read_dir(address.path().join("replies")) else {
            continue;
        };
        let mut talks: Vec<(i64, String, PathBuf)> = files
            .filter_map(Result::ok)
            .map(|file| file.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "jsonl")
            })
            .filter_map(|path| {
                let id = path.file_stem()?.to_str()?.to_owned();
                Some((written(&path), id, path))
            })
            .collect();
        talks.sort_by(|one, other| other.0.cmp(&one.0).then_with(|| other.1.cmp(&one.1)));
        let older = talks.split_off(talks.len().min(TALKS_EACH));
        let open: Vec<_> = older
            .into_iter()
            .take(JUDGED_EACH)
            .filter(|(heard, _, path)| still_open(path, *heard))
            .take(OPEN_EACH)
            .collect();
        let day = i64::try_from(crate::steer::FOLLOWED_FOR.as_millis()).unwrap_or(i64::MAX);
        let passing = open.iter().map(|(heard, ..)| heard.saturating_add(day));
        read.passes = passing.chain(read.passes).min();
        for (heard, id, path) in talks.into_iter().chain(open) {
            // One removed since it was listed is no longer a talk.
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let talk = format!("{address_name}/{id}");
            let fields = json!({"address": address_name, "id": id, "lines": lines_of(&text)});
            read.records.insert(
                daemon::key(kind, &talk),
                daemon::record(kind, &talk, heard, fields),
            );
        }
    }
    read
}

/// Whether the talk in `path`, last written at `heard`, is still open:
/// no stage has ended it, and it was written within the time a link
/// follows one for ([`crate::steer::FOLLOWED_FOR`]) and not after now,
/// as a link judges one it can read. One that can't be read is as one
/// ended.
fn still_open(path: &Path, heard: i64) -> bool {
    let now = UNIX_EPOCH.elapsed().map_or(0, |now| now.as_millis());
    let age = u128::try_from(heard)
        .ok()
        .and_then(|heard| now.checked_sub(heard));
    age.is_some_and(|age| age < crate::steer::FOLLOWED_FOR.as_millis())
        && fs::read_to_string(path).is_ok_and(|text| !crate::steer::ends(&text))
}

/// Each whole line of JSON in `text`, in the order written: a line still
/// being written is left for the next read, and one that isn't JSON is
/// passed over.
fn lines_of(text: &str) -> Vec<Value> {
    let whole = text.rfind('\n').map_or("", |end| &text[..end]);
    whole
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// Whether `file` is one of JSON lines, by its name, as a talk's is.
fn is_lines_file(file: &Path) -> bool {
    file.extension()
        .is_some_and(|extension| extension == "jsonl")
}

/// When `path` was last written, in milliseconds since the epoch, or 0
/// when that can't be told.
fn written(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or_default()
}

/// Reads every record file in `folder`, keeping those that read and saying
/// why any didn't.
fn read_folder(kind: &str, source: &Source, folder: &Path) -> Read {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        // Gone as it is read, though both looks see it there.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Read {
                absent: Some(format!("{} isn't there", folder.display())),
                ..Read::default()
            };
        }
        Err(error) => {
            return Read {
                refused: Some(format!("{}: {error}", folder.display())),
                ..Read::default()
            };
        }
    };
    let mut read = Read::default();
    let mut refused = Vec::new();
    let mut gone = Vec::new();
    let mut files = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) if is_record_file(&entry.path()) => files.push(entry.path()),
            Ok(_) => {}
            // An entry that can't be listed may be a record's file.
            Err(error) => refused.push(format!("{}: {error}", folder.display())),
        }
    }
    files.sort();
    for file in files {
        match read_file(kind, source, &file) {
            Ok(Some(records)) => read.records.extend(records),
            // Listed, then gone by its read: the rest are shown, but what
            // it held can't be told, so the folder isn't read whole.
            Ok(None) => gone.push(format!("{} isn't there", file.display())),
            Err(why) => refused.push(why),
        }
    }
    if !refused.is_empty() {
        read.refused = Some(refused.join("; "));
    }
    if !gone.is_empty() {
        read.absent = Some(gone.join("; "));
    }
    read
}

/// Whether `path` is a file a folder's records may be in: a `.json` file,
/// and not one hidden, as a file being written before its rename is.
fn is_record_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "json")
        && !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with('.'))
}

/// Reads `file`'s records as `kind`'s, each keyed as `source` says, heard
/// when the file was last written; none where it isn't there.
fn read_file(
    kind: &str,
    source: &Source,
    file: &Path,
) -> Result<Option<BTreeMap<String, Value>>, String> {
    let named = |why: String| format!("{}: {why}", file.display());
    match fs::read(file) {
        Ok(bytes) => held(kind, source, file, &bytes).map(Some),
        // Not written yet, or removed: no trouble, but no record read.
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(named(error.to_string())),
    }
}

/// `bytes`, read from `file`, as `kind`'s records, each keyed as `source`
/// says, heard when the file was last written.
fn held(
    kind: &str,
    source: &Source,
    file: &Path,
    bytes: &[u8],
) -> Result<BTreeMap<String, Value>, String> {
    let named = |why: String| format!("{}: {why}", file.display());
    let heard = written(file);
    // A file of JSON lines, as a program appending what happens keeps
    // one, is held whole as one record of its lines, as a talk is.
    if source.whole.is_some() && is_lines_file(file) {
        let text = String::from_utf8_lossy(bytes);
        let records = source
            .whole
            .iter()
            .map(|id| (id.clone(), json!({"lines": lines_of(&text)})));
        return Ok(serve(kind, heard, records));
    }
    let kept: Value =
        serde_json::from_slice(bytes).map_err(|error| named(format!("not JSON: {error}")))?;
    let front = match &source.by {
        Some(by) => Some(
            kept.get(by)
                .and_then(id_of)
                .ok_or_else(|| named(format!("no `{by}` to key its records by")))?,
        ),
        None => None,
    };
    let keyed = |id: String| match &front {
        Some(front) => format!("{front}:{id}"),
        None => id,
    };
    let Some(field) = &source.records else {
        let records = source.whole.iter().map(|id| (id.clone(), kept.clone()));
        return Ok(serve(kind, heard, records));
    };
    let records = match kept.get(field) {
        Some(Value::Array(records)) => {
            let key = source
                .key
                .as_deref()
                .ok_or_else(|| named(format!("`{field}` is a list, so it needs a `key`")))?;
            // A key, else a full `or`, else the key even empty, so naming
            // an `or` refuses no file that served without one.
            let id_of_record = |record: &Value| {
                let named_by = |field: &str| record.get(field).and_then(id_of);
                let Some(or) = &source.or else {
                    return named_by(key).ok_or_else(|| named(format!("a record has no `{key}`")));
                };
                named_by(key)
                    .filter(|id| !id.is_empty())
                    .or_else(|| named_by(or).filter(|id| !id.is_empty()))
                    .or_else(|| named_by(key))
                    .ok_or_else(|| named(format!("a record has no `{key}` or `{or}`")))
            };
            records
                .iter()
                .map(|record| Ok((keyed(id_of_record(record)?), record.clone())))
                .collect::<Result<Vec<_>, String>>()?
        }
        Some(Value::Object(records)) => records
            .iter()
            .map(|(id, record)| (keyed(id.clone()), record.clone()))
            .collect(),
        _ => return Err(named(format!("no `{field}` of records"))),
    };
    Ok(serve(kind, heard, records))
}

/// `records`, each an id and its fields, as `kind`'s records of the
/// daemon interface, heard at `heard`.
fn serve(
    kind: &str,
    heard: i64,
    records: impl IntoIterator<Item = (String, Value)>,
) -> BTreeMap<String, Value> {
    records
        .into_iter()
        .map(|(id, fields)| {
            let record = daemon::record(kind, &id, heard, fields);
            (daemon::key(kind, &id), record)
        })
        .collect()
}

/// A field's value as an id: a string as it is, a number written out.
fn id_of(value: &Value) -> Option<String> {
    match value {
        Value::String(id) => Some(id.clone()),
        Value::Number(id) => Some(id.to_string()),
        _ => None,
    }
}

/// The kinds the node serves from files, each kept read as its source
/// changes, for as long as this is kept.
#[derive(Debug)]
pub struct Served {
    sources: BTreeMap<String, Source>,
    held: Arc<Mutex<BTreeMap<String, Read>>>,
    told: BTreeMap<String, watch::Sender<u64>>,
    keeping: Vec<tokio::task::JoinHandle<()>>,
    /// What each record shown whose act a program is asked of was last
    /// told, by key.
    checks: Arc<Mutex<HashMap<String, Check>>>,
    /// The kinds whose watchers are to be told again once
    /// [`ASK_AGAIN`] passes, so what they are shown is judged again.
    wakes: Arc<Mutex<HashSet<String>>>,
    /// How many programs may be asked at once.
    probes: Arc<Semaphore>,
    /// How often the act a shown record waits on is asked again.
    ask_again: Duration,
    /// The link naming the system this machine runs.
    system: PathBuf,
}

/// How often the act a shown record waits on is asked again.
const ASK_AGAIN: Duration = Duration::from_secs(30);

/// How many programs are asked whether an act is done at once, so a file
/// of many waits asks no more of a program, or the person's account with
/// it, than a few at a time.
const PROBES_AT_ONCE: usize = 4;

/// The link naming the system a machine runs.
const CURRENT_SYSTEM: &str = "/run/current-system";

/// The act a record waits on, as last asked: when, and whether its probe
/// said it is done.
#[derive(Debug)]
struct Check {
    act: Value,
    asked: Instant,
    done: bool,
}

impl Served {
    /// Serves each of `sources`, keeping each read as it changes, on the
    /// runtime this runs on.
    #[must_use]
    pub fn start(sources: BTreeMap<String, Source>) -> Self {
        let held: Arc<Mutex<BTreeMap<String, Read>>> = Arc::default();
        let mut told = BTreeMap::new();
        let mut keeping = Vec::new();
        for (kind, source) in &sources {
            let (tell, _) = watch::channel(0);
            keeping.push(tokio::spawn(keep(
                kind.clone(),
                source.clone(),
                Arc::clone(&held),
                tell.clone(),
            )));
            told.insert(kind.clone(), tell);
        }
        Self {
            sources,
            held,
            told,
            keeping,
            checks: Arc::default(),
            wakes: Arc::default(),
            probes: Arc::new(Semaphore::new(PROBES_AT_ONCE)),
            ask_again: ASK_AGAIN,
            system: PathBuf::from(CURRENT_SYSTEM),
        }
    }

    /// Asks each act again every `ask_again` rather than [`ASK_AGAIN`].
    #[cfg(test)]
    fn asking_every(mut self, ask_again: Duration) -> Self {
        self.ask_again = ask_again;
        self
    }

    /// Reads the system this machine runs from the link `system`.
    #[cfg(test)]
    fn running(mut self, system: PathBuf) -> Self {
        self.system = system;
        self
    }

    /// The kinds it serves.
    pub fn kinds(&self) -> impl Iterator<Item = &str> {
        self.sources.keys().map(String::as_str)
    }

    /// Every record of `kind` it holds now, by key, or none for a kind it
    /// doesn't serve: all of them, as the node's own judgements read them.
    #[must_use]
    pub fn records(&self, kind: &str) -> Option<BTreeMap<String, Value>> {
        self.sources.get(kind)?;
        Some(
            self.lock()
                .get(kind)
                .map(|read| read.records.clone())
                .unwrap_or_default(),
        )
    }

    /// Every record of `kind` it holds now, by key, as [`records`] gives
    /// them, but only once its source was read whole: why not, while it
    /// hasn't been read yet, any of it was refused or its source wasn't
    /// there as it was read, and none for a kind it doesn't serve. A
    /// judgement that fails closed reads this. Talks are never read whole:
    /// an inbox that can't be read is passed over, and inboxes come and go
    /// with their sessions.
    ///
    /// [`records`]: Self::records
    #[must_use]
    pub fn records_whole(&self, kind: &str) -> Option<Result<BTreeMap<String, Value>, String>> {
        if self.sources.get(kind)?.talks.is_some() {
            return Some(Err(format!(
                "the {kind} records are talks, never read whole"
            )));
        }
        Some(match self.lock().get(kind) {
            None => Err(format!("the {kind} records have not been read yet")),
            Some(read) => whole(read),
        })
    }

    /// The records of `kind` to show, as the interface serves them: those
    /// it holds but any whose act is done, as nobody need be asked for it
    /// (`done`).
    #[must_use]
    pub fn shown(&self, kind: &str) -> Option<BTreeMap<String, Value>> {
        Some(self.unless_done(kind, self.records(kind)?))
    }

    /// `kind`'s `records` but those whose act is done. A probe told at
    /// once is judged now; one that asks a program is asked off the
    /// caller's way, at most each [`ASK_AGAIN`], and its last word
    /// stands meanwhile, so a record done since is gone once that word
    /// comes. While any act may yet change, the kind's watchers are told
    /// again once [`ASK_AGAIN`] passes, so what they are shown is judged
    /// again with no change to its file. The checks of records gone with
    /// their files are let go.
    fn unless_done(
        &self,
        kind: &str,
        mut records: BTreeMap<String, Value>,
    ) -> BTreeMap<String, Value> {
        let boot = crate::store::folders::boot_id();
        let system = fs::canonicalize(&self.system).ok();
        let machine = done::Machine {
            boot: boot.as_deref(),
            system: system.as_deref(),
            now: jiff::Timestamp::now().as_millisecond(),
        };
        let mut checks = self.checks.lock().unwrap_or_else(PoisonError::into_inner);
        let ours = format!("{kind}:");
        checks.retain(|key, _| !key.starts_with(&ours) || records.contains_key(key));
        let now = Instant::now();
        let mut again = false;
        records.retain(|key, record| {
            let Some(act) = done::act(record) else {
                return true;
            };
            match done::probe(act, &machine) {
                done::Probe::Told {
                    verdict,
                    may_change,
                } => {
                    again |= may_change;
                    verdict != done::Verdict::Done
                }
                done::Probe::Asked(asking) => {
                    let held = checks.get(key).filter(|check| check.act == *act);
                    let finished = held.is_some_and(|check| check.done);
                    let settled = finished && asking.lasting;
                    let due =
                        held.is_none_or(|check| now.duration_since(check.asked) >= self.ask_again);
                    if due && !settled {
                        let check = Check {
                            act: act.clone(),
                            asked: now,
                            done: finished,
                        };
                        checks.insert(key.clone(), check);
                        self.ask(kind, key, act.clone(), asking);
                    }
                    again |= !settled;
                    !finished
                }
            }
        });
        drop(checks);
        if again {
            self.wake(kind);
        }
        records
    }

    /// Asks `asking` whether `act`, which the record `key` of `kind` waits
    /// on, is done, off the caller's way and no more than
    /// [`PROBES_AT_ONCE`] at a time, as a probe may take
    /// [`done::PROBE_WITHIN`]. Once it says otherwise than it last did,
    /// while the record still waits on that act, the kind's watchers are
    /// told, so the record is seen gone or back. Nothing is asked off a
    /// runtime.
    fn ask(&self, kind: &str, key: &str, act: Value, asking: done::Asking) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let checks = Arc::clone(&self.checks);
        let probes = Arc::clone(&self.probes);
        let tell = self.told.get(kind).cloned();
        let key = key.to_owned();
        runtime.spawn(async move {
            let Ok(_turn) = probes.acquire_owned().await else {
                return;
            };
            let done = asking.answer().await == done::Verdict::Done;
            let turned = match checks
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get_mut(&key)
            {
                Some(check) if check.act == act && check.done != done => {
                    check.done = done;
                    true
                }
                _ => false,
            };
            if turned && let Some(tell) = tell {
                tell.send_modify(|told| *told += 1);
            }
        });
    }

    /// Tells `kind`'s watchers again once [`ASK_AGAIN`] passes, unless
    /// they are to be already, so the acts they are shown are judged
    /// again. A watch whose records are the same sends nothing, and one
    /// nobody holds asks nothing more, as only showing asks again.
    fn wake(&self, kind: &str) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let Some(tell) = self.told.get(kind).cloned() else {
            return;
        };
        let mut wakes = self.wakes.lock().unwrap_or_else(PoisonError::into_inner);
        if !wakes.insert(kind.to_owned()) {
            return;
        }
        drop(wakes);
        let wakes = Arc::clone(&self.wakes);
        let after = self.ask_again;
        let kind = kind.to_owned();
        runtime.spawn(async move {
            tokio::time::sleep(after).await;
            wakes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(&kind);
            tell.send_modify(|told| *told += 1);
        });
    }

    /// What changes each time `kind`'s records may have, or none for a
    /// kind it doesn't serve.
    #[must_use]
    pub fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
        self.told.get(kind).map(watch::Sender::subscribe)
    }

    /// How each source stands, as the interface's `health` names a source:
    /// answering, or refused with why.
    #[must_use]
    pub fn health(&self) -> Vec<Value> {
        let held = self.lock();
        self.sources
            .iter()
            .map(|(kind, source)| {
                let file = source.path().display().to_string();
                match held.get(kind).and_then(|read| read.refused.as_ref()) {
                    Some(why) => {
                        json!({"name": kind, "file": file, "state": "refused", "why": why})
                    }
                    None => json!({"name": kind, "file": file, "state": "answering"}),
                }
            })
            .collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Read>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Served {
    fn drop(&mut self) {
        for keeping in &self.keeping {
            keeping.abort();
        }
    }
}

/// Keeps `kind`'s records read from `source` in `held`, telling `tell`
/// each time they change: read once its folder is watched, then again
/// after each change there, and watched again once the folder is made
/// anew, or once one not there is made ([`made_or_after`]), or after
/// [`AGAIN_AFTER`] while it can't be.
async fn keep(
    kind: String,
    source: Source,
    held: Arc<Mutex<BTreeMap<String, Read>>>,
    tell: watch::Sender<u64>,
) {
    let keep = |mut read: Read| {
        let passes = read.passes.take();
        let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
        let read = steady(held.get(&kind), read);
        if held.get(&kind) != Some(&read) {
            if let Some(why) = &read.refused {
                said!("serving {kind}: {why}");
            }
            held.insert(kind.clone(), read);
            tell.send_modify(|changes| *changes += 1);
        }
        passes
    };
    loop {
        let (watcher, mut changed) = match watching(&source) {
            Ok(watching) => watching,
            Err(error) => {
                // A folder not made yet holds nothing, which is no trouble.
                let refused = source
                    .watched()
                    .exists()
                    .then(|| format!("{} can't be watched: {error}", source.watched().display()));
                let _ = keep(Read {
                    refused,
                    absent: absent(&source),
                    ..Read::default()
                });
                made_or_after(source.watched(), AGAIN_AFTER).await;
                continue;
            }
        };
        let mut passes = keep(read(&kind, &source));
        while changed_or_passed(&mut changed, passes, wall).await {
            tokio::time::sleep(SETTLED_AFTER).await;
            while changed.try_recv().is_ok() {}
            passes = keep(read(&kind, &source));
            if !source.watched().is_dir() {
                break;
            }
        }
        drop(watcher);
    }
}

/// The time now, in milliseconds since the epoch.
fn wall() -> u128 {
    UNIX_EPOCH.elapsed().map_or(0, |now| now.as_millis())
}

/// The longest one wait for a talk's day runs before the clock is read
/// again: a timer stands still while the machine sleeps and follows no
/// setting of the clock, so it is trusted no longer than this.
const DAY_LOOKED_AT: Duration = Duration::from_secs(60);

/// Waits for a change to reach `changed`, or for `passes`, the moment a
/// talk served as still open passes its day ([`Read::passes`]) by the
/// clock `now` reads, which no change says. Answers whether to read
/// again: not once nothing watches any more.
async fn changed_or_passed(
    changed: &mut mpsc::UnboundedReceiver<()>,
    passes: Option<i64>,
    now: impl Fn() -> u128,
) -> bool {
    let Some(passes) = passes else {
        return changed.recv().await.is_some();
    };
    let passes = u128::try_from(passes).unwrap_or(0);
    loop {
        let left = u64::try_from(passes.saturating_sub(now())).unwrap_or(u64::MAX);
        // A moment more, so the clock read after it finds the day past.
        let left = Duration::from_millis(left.saturating_add(1)).min(DAY_LOOKED_AT);
        match tokio::time::timeout(left, changed.recv()).await {
            Ok(heard) => return heard.is_some(),
            Err(_) if now() >= passes => return true,
            Err(_) => {}
        }
    }
}

/// A watch of the nearest folder there above one that isn't, kept for
/// as long as that one is awaited.
struct Above {
    /// The folder watched.
    on: PathBuf,
    /// Which folder it was as the watch was made ([`which`]): one taken
    /// away and made again under the same name is another, which this
    /// watch may hear nothing of.
    was: Which,
    /// Told at each change in it.
    told: mpsc::UnboundedReceiver<()>,
    /// The watch, which lasts as long as this is kept.
    _watcher: notify::RecommendedWatcher,
}

impl Above {
    /// A watch of `on`, or none where it can't be watched.
    fn watching(on: &Path) -> Option<Self> {
        let was = which(on)?;
        let (tell, told) = mpsc::unbounded_channel();
        let mut watcher = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
            // Nothing hears this once the watch is let go.
            let _ = tell.send(());
        })
        .ok()?;
        watcher
            .watch(on, notify::RecursiveMode::NonRecursive)
            .ok()?;
        Some(Self {
            on: on.to_owned(),
            was,
            told,
            _watcher: watcher,
        })
    }

    /// Whether this watches `nearest` as it is now.
    fn watches(&self, nearest: Option<&Path>) -> bool {
        nearest == Some(self.on.as_path()) && which(&self.on) == Some(self.was)
    }
}

/// Which folder one is: its device and number, and when it was made
/// where the system says, since a number freed by a folder taken away
/// may be given to the next one made.
type Which = (u64, u64, Option<std::time::SystemTime>);

/// Which folder `folder` is, where it can be looked at.
fn which(folder: &Path) -> Option<Which> {
    use std::os::unix::fs::MetadataExt as _;
    let about = fs::metadata(folder).ok()?;
    Some((about.dev(), about.ino(), about.created().ok()))
}

/// Waits until `folder`, which couldn't be watched, may be. Where it
/// isn't there it waits until it is, by ONE watch of the nearest folder
/// above it that is there, kept through every change there that didn't
/// make it, and made anew only where a nearer folder has been made or
/// the one watched is no longer the nearest, or the same: a folder made
/// after the node started, as the steer inboxes are at pi's first
/// steer, is watched as soon as it's there, and one no program ever
/// makes costs one watch for as long as its kind is served. Each
/// `after` with nothing said it looks again, by that watch where it
/// still watches: a folder mounted over the one watched, or one left
/// behind as a folder above it was renamed, says nothing to its watch,
/// and is found so within `after`. Until 11 December 2026 each wait
/// made its watch anew, at each change above and each `after` with
/// none, for as long as the node ran. Where it is there and can't be
/// watched, or no folder above it can be, it waits `after`, as nothing
/// says sooner that it may be. So it does once it has made its watch
/// anew [`ANEW_MOST`] times with no `after` of quiet between: what is
/// above then reads as another folder at each look, as one a program
/// swaps for another over and over does, and until 11 December 2026
/// each such look made a watcher and went back with nothing awaited,
/// on the node's one thread.
async fn made_or_after(folder: &Path, after: Duration) {
    if folder.exists() {
        tokio::time::sleep(after).await;
        return;
    }
    let mut above: Option<Above> = None;
    let mut anew = 0;
    loop {
        let nearest = folder.ancestors().skip(1).find(|one| one.is_dir());
        if !above.as_ref().is_some_and(|kept| kept.watches(nearest)) {
            if anew == ANEW_MOST {
                break;
            }
            anew += 1;
            above = nearest.and_then(Above::watching);
            if above.is_some() {
                // Looked at again: a folder made while the watch was
                // being set up said nothing to it. Whatever else the
                // node's thread has to do runs first.
                tokio::task::yield_now().await;
                continue;
            }
        }
        // No folder above can be watched.
        let Some(kept) = above.as_mut() else {
            break;
        };
        if folder.exists() {
            return;
        }
        match tokio::time::timeout(after, kept.told.recv()).await {
            // Nothing said for `after`: looked at again all the same,
            // by the watch kept where it still watches, since a
            // folder mounted over or left behind says nothing to it.
            Err(_) => {
                anew = 0;
                continue;
            }
            // The watch ended by itself, so nothing says what is
            // made.
            Ok(None) => break,
            Ok(Some(())) => {}
        }
        // A burst of changes is looked at once.
        tokio::time::sleep(SETTLED_AFTER).await;
        while kept.told.try_recv().is_ok() {}
    }
    // Nothing says sooner that it may be watched, unless it was made
    // meanwhile.
    if !folder.exists() {
        tokio::time::sleep(after).await;
    }
}

/// `read`, keeping each record `held` had that differs from its new read
/// only in `heard`, so a file written whole changes only the records that
/// changed in it. Each of a file's records is heard when the file was
/// written, and the harness writes all its landings in one: one landing
/// sent all 1,598 again, 152 KB, to every watch, the launcher's shut too
/// (RO9YDD, 2026-11-11).
fn steady(held: Option<&Read>, mut read: Read) -> Read {
    let Some(held) = held else {
        return read;
    };
    for (key, record) in &mut read.records {
        if let Some(kept) = held.records.get(key)
            && alike_but_heard(kept, record)
        {
            record.clone_from(kept);
        }
    }
    read
}

/// Whether two records differ in nothing but when they were heard.
fn alike_but_heard(one: &Value, other: &Value) -> bool {
    match (one.as_object(), other.as_object()) {
        (Some(one), Some(other)) => {
            one.len() == other.len()
                && one
                    .iter()
                    .all(|(field, value)| field == "heard" || other.get(field) == Some(value))
        }
        _ => one == other,
    }
}

/// Watches `source`'s folder, telling what this answers each time a change
/// there may change its records. The watch lasts as long as the watcher
/// answered is kept.
fn watching(
    source: &Source,
) -> io::Result<(notify::RecommendedWatcher, mpsc::UnboundedReceiver<()>)> {
    let (tell, told) = mpsc::unbounded_channel();
    let touched = source.clone();
    let mut watcher = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
        if changes(&touched, &event) {
            // Nothing hears this once the source is no longer served.
            let _ = tell.send(());
        }
    })
    .map_err(io::Error::other)?;
    // The talks are a folder down in each inbox, which a watch of the
    // inboxes alone wouldn't hear.
    let mode = if source.talks.is_some() {
        notify::RecursiveMode::Recursive
    } else {
        notify::RecursiveMode::NonRecursive
    };
    watcher
        .watch(source.watched(), mode)
        .map_err(io::Error::other)?;
    Ok((watcher, told))
}

/// Whether `event` may change `source`'s records: one of its files
/// written, renamed or removed, or events missed. Reading one changes
/// nothing, and answering the node's own reads would have it read again
/// without end: the watch asks for none (`watching`), and this keeps out
/// any a backend says anyway.
fn changes(source: &Source, event: &notify::Result<notify::Event>) -> bool {
    let Ok(event) = event else {
        return true;
    };
    if event.need_rescan() {
        return true;
    }
    let only_looked = matches!(
        event.kind,
        notify::EventKind::Access(_)
            | notify::EventKind::Modify(notify::event::ModifyKind::Metadata(_))
    );
    !only_looked && event.paths.iter().any(|path| source.touched_by(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a test waits for the node to hear a change.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Writes `value` to `file` whole, as a program keeping a served file
    /// does: beside it, then renamed into place.
    fn write(file: &Path, value: &Value) {
        let beside = file.with_file_name(format!(
            ".{}.new",
            file.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
        ));
        fs::write(&beside, value.to_string()).expect("written beside");
        fs::rename(&beside, file).expect("renamed into place");
    }

    /// Writes `value` to `file` whole, as `write` does, saying it was
    /// written at `at`.
    fn write_at(file: &Path, value: &Value, at: std::time::SystemTime) {
        let beside = file.with_file_name(".at.new");
        fs::write(&beside, value.to_string()).expect("written beside");
        fs::File::options()
            .write(true)
            .open(&beside)
            .and_then(|written| written.set_modified(at))
            .expect("its time set");
        fs::rename(&beside, file).expect("renamed into place");
    }

    fn quests(file: &Path) -> Source {
        Source {
            file: Some(file.to_owned()),
            folder: None,
            talks: None,
            records: Some("quests".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: None,
        }
    }

    /// The fields of `records` other than the interface's own `heard`,
    /// which is when the file was written.
    fn unheard(records: &BTreeMap<String, Value>) -> BTreeMap<String, Value> {
        records
            .iter()
            .map(|(key, record)| {
                let mut record = record.clone();
                record.as_object_mut().map(|fields| fields.remove("heard"));
                (key.clone(), record)
            })
            .collect()
    }

    #[test]
    fn a_file_is_served_as_records_keyed_by_a_field_by_their_own_keys_or_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("quests.json");
        write(
            &file,
            &json!({"quests": [{"id": "QEST-A", "title": "a"}, {"id": 7, "title": "b"}]}),
        );
        let quest = read("quest", &quests(&file));
        assert_eq!(quest.refused, None, "it reads");
        assert_eq!(
            unheard(&quest.records),
            BTreeMap::from([
                (
                    "quest:7".to_owned(),
                    json!({"key": "quest:7", "kind": "quest", "id": 7, "title": "b"})
                ),
                (
                    "quest:QEST-A".to_owned(),
                    json!({"key": "quest:QEST-A", "kind": "quest", "id": "QEST-A", "title": "a"})
                ),
            ]),
            "each record keyed by its `id`, its fields as they are"
        );

        let verdicts = dir.path().join("verdicts.json");
        write(&verdicts, &json!({"items": {"QEST-A:1": {"said": "yes"}}}));
        let source = Source {
            file: Some(verdicts),
            records: Some("items".to_owned()),
            key: None,
            ..quests(&file)
        };
        assert_eq!(
            unheard(&read("verdict", &source).records),
            BTreeMap::from([(
                "verdict:QEST-A:1".to_owned(),
                json!({"key": "verdict:QEST-A:1", "kind": "verdict", "said": "yes"})
            )]),
            "an object's records are keyed by their own keys"
        );

        let queue = dir.path().join("queue.json");
        write(&queue, &json!({"heartbeat": 7, "jobs": []}));
        let source = Source {
            file: Some(queue),
            records: None,
            whole: Some("skiff".to_owned()),
            key: None,
            ..quests(&file)
        };
        assert_eq!(
            unheard(&read("queue", &source).records),
            BTreeMap::from([(
                "queue:skiff".to_owned(),
                json!({"key": "queue:skiff", "kind": "queue", "heartbeat": 7, "jobs": []})
            )]),
            "a file held whole is one record of all its fields"
        );
    }

    #[test]
    fn a_file_of_json_lines_held_whole_is_one_record_of_its_lines_in_order() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let answers = dir.path().join("answers.jsonl");
        fs::write(
            &answers,
            "{\"msg\":\"b2\",\"event\":\"routed\"}\nnot JSON\n\
             {\"msg\":\"a1\",\"event\":\"answered\"}\n{\"msg\":",
        )
        .expect("the answers are written");
        let source = Source {
            file: Some(answers),
            records: None,
            whole: Some("skiff".to_owned()),
            key: None,
            ..quests(dir.path())
        };
        let read = read("void-answers", &source);
        assert_eq!(read.refused, None, "it reads");
        assert_eq!(
            unheard(&read.records),
            BTreeMap::from([(
                "void-answers:skiff".to_owned(),
                json!({"key": "void-answers:skiff", "kind": "void-answers", "lines": [
                    {"msg": "b2", "event": "routed"}, {"msg": "a1", "event": "answered"}
                ]})
            )]),
            "its whole lines in the order written, one not JSON passed over, one being \
             written left for later"
        );
    }

    #[test]
    fn a_folders_files_are_served_each_keyed_by_its_field_and_one_that_wont_read_is_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let waiting = Source {
            file: None,
            folder: Some(dir.path().to_owned()),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: Some("quest".to_owned()),
        };
        write(
            &dir.path().join("A.json"),
            &json!({"quest": "QEST-A", "items": [{"id": "login"}]}),
        );
        write(
            &dir.path().join("B.json"),
            &json!({"quest": "QEST-B", "items": [{"id": "login"}]}),
        );
        fs::write(dir.path().join("C.json"), "{half").expect("written");
        let held = read("waiting", &waiting);
        assert_eq!(
            held.records.keys().collect::<Vec<_>>(),
            ["waiting:QEST-A:login", "waiting:QEST-B:login"],
            "two files' records never share a key"
        );
        assert!(
            held.refused
                .as_ref()
                .is_some_and(|why| why.contains("C.json") && why.contains("not JSON")),
            "the file that won't read is named: {:?}",
            held.refused
        );
    }

    #[test]
    fn a_record_with_no_key_is_keyed_by_its_or() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let keyed_or = Source {
            file: None,
            folder: Some(dir.path().to_owned()),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: Some("title".to_owned()),
            by: Some("quest".to_owned()),
        };
        write(
            &dir.path().join("KESTRL.json"),
            &json!({"quest": "QEST-KESTRL", "items": [
                {"id": "fly", "title": "Say whether it hovers"},
                {"title": "Pick a hedge", "said": "first"},
                {"id": "", "title": "Pick a post"},
                {"title": "Pick a hedge", "said": "again"},
                {"id": "", "title": ""},
            ]}),
        );
        let held = read("waiting", &keyed_or);
        assert_eq!(held.refused, None, "it reads");
        assert_eq!(
            held.records.keys().collect::<Vec<_>>(),
            [
                "waiting:QEST-KESTRL:",
                "waiting:QEST-KESTRL:Pick a hedge",
                "waiting:QEST-KESTRL:Pick a post",
                "waiting:QEST-KESTRL:fly",
            ],
            "one with no `id`, or an empty one, is keyed by its `title`, \
             and one with both empty by its empty `id`, as with no `or`"
        );
        assert_eq!(
            held.records["waiting:QEST-KESTRL:Pick a hedge"]["said"], "again",
            "of two keyed alike, the last is kept, as without an `or`"
        );

        write(
            &dir.path().join("OSPREY.json"),
            &json!({"quest": "QEST-OSPREY", "items": [{"title": "", "said": "nothing"}]}),
        );
        let held = read("waiting", &keyed_or);
        assert!(
            held.refused.as_ref().is_some_and(
                |why| why.contains("OSPREY.json") && why.contains("no `id` or `title`")
            ),
            "one with neither is said: {:?}",
            held.refused
        );
        assert_eq!(held.records.len(), 4, "and the other file still served");

        let keyed = Source {
            or: None,
            ..keyed_or
        };
        assert!(
            read("waiting", &keyed)
                .refused
                .is_some_and(|why| why.contains("KESTRL.json") && why.contains("no `id`")),
            "with no `or`, one with no `id` is said, as before"
        );
    }

    #[tokio::test]
    async fn a_record_whose_act_is_done_is_shown_no_more() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let waiting = Source {
            file: None,
            folder: Some(dir.path().to_owned()),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: Some("quest".to_owned()),
        };
        let now = jiff::Timestamp::now().to_string();
        let posted =
            |done: bool| json!({"probe": "message-posted", "verdict": {"done": done, "at": now}});
        write(
            &dir.path().join("A.json"),
            &json!({"quest": "QEST-A", "items": [
                {"id": "post", "doneWhen": posted(true)},
                {"id": "later", "doneWhen": posted(false)},
                {"id": "login"},
            ]}),
        );
        let served = Served::start(BTreeMap::from([("waiting".to_owned(), waiting)]));
        let mut told = served.told("waiting").expect("waiting is served");
        until(
            &served,
            &mut told,
            "waiting",
            |records| {
                records.keys().collect::<Vec<_>>()
                    == ["waiting:QEST-A:later", "waiting:QEST-A:login"]
            },
            "the ask whose post is done goes, and those not done or naming no act stay",
        )
        .await;
        assert_eq!(
            served.records("waiting").map(|records| records.len()),
            Some(3),
            "the node's own judgements still read every record"
        );
    }

    #[tokio::test]
    async fn an_act_done_since_it_was_shown_is_seen_gone_with_its_file_as_it_was() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let root = fs::canonicalize(dir.path()).expect("the folder is there");
        let (wanted, before) = (root.join("wanted"), root.join("before"));
        fs::create_dir(&wanted).expect("the system wanted");
        fs::create_dir(&before).expect("the system before");
        let system = root.join("current-system");
        std::os::unix::fs::symlink(&before, &system).expect("the machine runs one");
        let waits = root.join("waits");
        fs::create_dir(&waits).expect("a folder of waits");
        let waiting = Source {
            file: None,
            folder: Some(waits.clone()),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: Some("quest".to_owned()),
        };
        write(
            &waits.join("A.json"),
            &json!({"quest": "QEST-A", "items": [
                {"id": "switch", "doneWhen": {"probe": "switch-done", "wanted": wanted}},
            ]}),
        );
        let served = Served::start(BTreeMap::from([("waiting".to_owned(), waiting)]))
            .asking_every(Duration::from_millis(50))
            .running(system.clone());
        let mut told = served.told("waiting").expect("waiting is served");
        until(
            &served,
            &mut told,
            "waiting",
            |records| records.contains_key("waiting:QEST-A:switch"),
            "the switch not made yet is asked for",
        )
        .await;
        told.borrow_and_update();
        let switched = root.join("switched");
        std::os::unix::fs::symlink(&wanted, &switched).expect("the switch is made");
        fs::rename(&switched, &system).expect("the machine runs what was wanted");
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its watchers are told again with its file as it was")
            .expect("still served");
        assert_eq!(
            served.shown("waiting"),
            Some(BTreeMap::new()),
            "and see the ask gone"
        );
    }

    /// The talks of the steer inboxes in `inboxes`.
    fn talks(inboxes: &Path) -> Source {
        Source {
            file: None,
            folder: None,
            talks: Some(inboxes.to_owned()),
            records: None,
            whole: None,
            key: None,
            or: None,
            by: None,
        }
    }

    /// Writes a talk's file in `inboxes`, as its session appends to it.
    fn talk(inboxes: &Path, address: &str, id: &str, lines: &str) {
        let replies = inboxes.join(address).join("replies");
        fs::create_dir_all(&replies).expect("its replies folder");
        fs::write(replies.join(format!("{id}.jsonl")), lines).expect("written");
    }

    #[test]
    fn each_inboxs_newest_talks_are_served_each_a_record_of_its_whole_lines() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        talk(
            dir.path(),
            "HERE12",
            "talk-1",
            "{\"stage\":\"delivered\"}\nnot a line of JSON\n{\"stage\":\"replied\",\"text\":\"hi\"}\n{\"stage\"",
        );
        fs::write(dir.path().join("HERE12/1-a.json"), "{}").expect("a steer");
        for at in 0..=TALKS_EACH {
            let ended = "{\"stage\":\"replied\"}\n";
            talk(dir.path(), "BUSY34", &format!("talk-{at:02}"), ended);
        }
        let held = read("talk", &talks(dir.path()));
        assert_eq!(held.refused, None, "it reads");
        assert_eq!(
            unheard(&held.records).get("talk:HERE12/talk-1"),
            Some(&json!({
                "key": "talk:HERE12/talk-1", "kind": "talk", "address": "HERE12",
                "id": "talk-1",
                "lines": [{"stage": "delivered"}, {"stage": "replied", "text": "hi"}],
            })),
            "a talk is its whole lines of JSON, one being written left for later"
        );
        let busy: Vec<_> = held
            .records
            .keys()
            .filter(|key| key.starts_with("talk:BUSY34/"))
            .collect();
        assert_eq!(
            busy.len(),
            TALKS_EACH,
            "an inbox's newest talks alone: {busy:?}"
        );
        assert!(
            !held.records.contains_key("talk:BUSY34/talk-00"),
            "the oldest goes: {busy:?}"
        );
        assert_eq!(
            held.records.len(),
            TALKS_EACH + 1,
            "a steer is no talk: {:?}",
            held.records.keys()
        );
        assert_eq!(
            read("talk", &talks(&dir.path().join("gone"))),
            Read::default(),
            "no inboxes yet hold no talks"
        );
    }

    /// Writes a talk's file as [`talk`] does, last written `minutes` ago.
    fn talk_aged(inboxes: &Path, address: &str, id: &str, lines: &str, minutes: u64) {
        talk(inboxes, address, id, lines);
        let path = inboxes.join(format!("{address}/replies/{id}.jsonl"));
        let then = std::time::SystemTime::now() - Duration::from_secs(60 * minutes);
        fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(then))
            .expect("its time is set");
    }

    // #721's fix-after (259FDF08 c2af68a8): the person's acts open talks
    // too, and twenty ended since pushed a talk still waiting on its
    // answer out of what is served.
    #[test]
    fn a_talk_still_open_is_served_beside_an_inboxs_newest() {
        const OPEN: &str = "{\"stage\":\"delivered\"}\n";
        const ENDED: &str = "{\"stage\":\"delivered\"}\n{\"stage\":\"failed\"}\n";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let written = |address: &str, id: &str, lines: &str, minutes: u64| {
            talk_aged(dir.path(), address, id, lines, minutes);
        };
        let count = |count: usize| u64::try_from(count).expect("a count");
        let (each, open, judged) = (count(TALKS_EACH), count(OPEN_EACH), count(JUDGED_EACH));
        // One open an hour, one left open longer than a link follows it,
        // and one more ended since than an inbox's newest hold.
        written("BUSY34", "open", OPEN, 60);
        let left = crate::steer::FOLLOWED_FOR.as_secs() / 60 + 60;
        written("BUSY34", "left", OPEN, left);
        for at in 0..=each {
            written("BUSY34", &format!("ended-{at:02}"), ENDED, 1 + at);
        }
        // Alone in its inbox, one left open is among its newest.
        written("HERE12", "left", OPEN, left);
        // More open than are served beside the newest, all written before.
        for at in 0..each {
            written("MANY78", &format!("ended-{at:02}"), ENDED, 1 + at);
        }
        for at in 0..=open {
            written("MANY78", &format!("open-{at:02}"), OPEN, 60 + at);
        }
        // One answered since more stood open than are served beside.
        written("FULL90", "answered", ENDED, 1);
        for at in 0..=open {
            written("FULL90", &format!("open-{at:02}"), OPEN, 10 + at);
        }
        // One open the last that is read to tell, and one before it.
        for at in 0..each + judged - 1 {
            written("LATE56", &format!("ended-{at:03}"), ENDED, 1 + at);
        }
        written("LATE56", "edge", OPEN, 500);
        written("LATE56", "open", OPEN, 600);
        let held = read("talk", &talks(dir.path()));
        let served = |address: &str| -> Vec<String> {
            let of = format!("talk:{address}/");
            let ids = held.records.keys().filter_map(|key| key.strip_prefix(&of));
            ids.map(str::to_owned).collect()
        };
        let ended = |from: u64, to: u64| (from..to).map(|at| format!("ended-{at:02}"));
        let busy: Vec<_> = ended(0, each).chain(["open".to_owned()]).collect();
        assert_eq!(
            served("BUSY34"),
            busy,
            "its newest, and beside them the one still open, not the one left"
        );
        assert_eq!(
            served("HERE12"),
            ["left"],
            "the newest are served as they are"
        );
        let many: Vec<_> = ended(0, each)
            .chain((0..open).map(|at| format!("open-{at:02}")))
            .collect();
        assert_eq!(served("MANY78"), many, "the newest of those open, so many");
        let full: Vec<_> = ["answered".to_owned()]
            .into_iter()
            .chain((0..=open).map(|at| format!("open-{at:02}")))
            .collect();
        assert_eq!(served("FULL90"), full, "one answered is served still");
        let late: Vec<_> = ["edge".to_owned()]
            .into_iter()
            .chain((0..each).map(|at| format!("ended-{at:03}")))
            .collect();
        assert_eq!(
            served("LATE56"),
            late,
            "the last read to tell is served, one further back is not"
        );
    }

    // #882's leftover (259FDF08 0d5e3eba): nothing read an inbox's
    // talks again when one passed its day, so a talk served as still
    // open stayed served until some file moved.
    #[tokio::test]
    async fn a_talk_served_as_open_is_served_no_more_once_its_day_is_past() {
        const OPEN: &str = "{\"stage\":\"delivered\"}\n";
        const ENDED: &str = "{\"stage\":\"delivered\"}\n{\"stage\":\"failed\"}\n";
        let dir = tempfile::tempdir().expect("a temporary folder");
        // More ended since than an inbox's newest hold, and before them
        // one open, written all but a moment of a day ago.
        for at in 0..=u64::try_from(TALKS_EACH).expect("a count") {
            talk_aged(
                dir.path(),
                "BUSY34",
                &format!("ended-{at:02}"),
                ENDED,
                1 + at,
            );
        }
        talk(dir.path(), "BUSY34", "open", OPEN);
        let day = crate::steer::FOLLOWED_FOR;
        let then = std::time::SystemTime::now() - day + Duration::from_millis(500);
        fs::File::options()
            .write(true)
            .open(dir.path().join("BUSY34/replies/open.jsonl"))
            .and_then(|file| file.set_modified(then))
            .expect("its time is set");
        let served = Served::start(BTreeMap::from([("talk".to_owned(), talks(dir.path()))]));
        let mut told = served.told("talk").expect("talk is served");
        // No file moves from here on: only its day passing says it. A
        // first read later than that moment never serves it, which
        // proves nothing and fails nothing; which moment is waited for,
        // and how, the two tests after this one hold without a clock.
        until(
            &served,
            &mut told,
            "talk",
            |records| records.len() == TALKS_EACH && !records.contains_key("talk:BUSY34/open"),
            "one past its day is served no more, its inbox's newest still",
        )
        .await;
    }

    #[test]
    fn the_talks_say_when_the_first_served_as_open_passes_its_day() {
        const OPEN: &str = "{\"stage\":\"delivered\"}\n";
        const ENDED: &str = "{\"stage\":\"delivered\"}\n{\"stage\":\"failed\"}\n";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ended = |address: &str| {
            for at in 0..u64::try_from(TALKS_EACH).expect("a count") {
                talk_aged(
                    dir.path(),
                    address,
                    &format!("ended-{at:02}"),
                    ENDED,
                    1 + at,
                );
            }
        };
        // The first to pass is the one written first, neither the first
        // inbox's nor the last's by name or its reverse, nor the first
        // or last of its own inbox: an inbox with none open stands among
        // them too.
        ended("BUSY34");
        talk_aged(dir.path(), "BUSY34", "open", OPEN, 300);
        ended("CALM56");
        ended("MORE78");
        talk_aged(dir.path(), "MORE78", "later", OPEN, 60);
        talk_aged(dir.path(), "MORE78", "first", OPEN, 600);
        talk_aged(dir.path(), "MORE78", "between", OPEN, 200);
        ended("ZEST90");
        talk_aged(dir.path(), "ZEST90", "open", OPEN, 100);
        // One open among an inbox's newest is served whatever its day.
        talk_aged(dir.path(), "HERE12", "open", OPEN, 900);
        let first = dir.path().join("MORE78/replies/first.jsonl");
        let day = i64::try_from(crate::steer::FOLLOWED_FOR.as_millis()).expect("a day");
        assert_eq!(
            read("talk", &talks(dir.path())).passes,
            Some(written(&first) + day),
            "the day of the one written first among those served as open"
        );
        let newest = tempfile::tempdir().expect("a temporary folder");
        talk_aged(newest.path(), "HERE12", "open", OPEN, 900);
        let left = crate::steer::FOLLOWED_FOR.as_secs() / 60 + 60;
        talk_aged(newest.path(), "HERE12", "left", OPEN, left);
        assert_eq!(
            read("talk", &talks(newest.path())).passes,
            None,
            "an inbox's newest are served whatever their day, so none is waited for"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_talks_are_read_again_as_a_day_passes_or_something_changes() {
        // The clock the days are told by, kept in step with the timer
        // but for what `ahead` adds, as a machine that slept reads.
        let began = tokio::time::Instant::now();
        let ahead = std::cell::Cell::new(0_u128);
        let wall = || 1_000_000 + began.elapsed().as_millis() + ahead.get();
        let hours = |hours: u64| Duration::from_secs(60 * 60 * hours);
        let passes = |after: Duration| {
            let at = wall() + after.as_millis();
            Some(i64::try_from(at).expect("a time"))
        };
        let (tell, mut changed) = mpsc::unbounded_channel();
        let long = hours(48);
        let waited = tokio::time::timeout(long, changed_or_passed(&mut changed, None, wall));
        assert!(
            waited.await.is_err(),
            "with no day to pass, only a change is waited for"
        );
        let from = tokio::time::Instant::now();
        let day = passes(hours(1));
        let waited = tokio::time::timeout(long, changed_or_passed(&mut changed, day, wall));
        assert_eq!(waited.await, Ok(true), "a day passing reads them again");
        let took = from.elapsed();
        assert!(
            took >= hours(1) && took < hours(1) + Duration::from_secs(60),
            "and no sooner than it passes: {took:?}"
        );
        // The machine sleeps through its day once the wait has begun:
        // the timer stood still, so the clock is read again within a
        // minute of the timer's own, not hours on.
        let from = tokio::time::Instant::now();
        let day = passes(hours(3));
        let slept = async {
            tokio::time::sleep(Duration::from_secs(10)).await;
            ahead.set(hours(5).as_millis());
        };
        let waited = tokio::time::timeout(long, changed_or_passed(&mut changed, day, wall));
        let (waited, ()) = tokio::join!(waited, slept);
        assert_eq!(waited, Ok(true), "a day slept through reads them again");
        let took = from.elapsed();
        assert!(
            took > Duration::from_secs(10) && took <= Duration::from_secs(61),
            "within a minute of the timer's own: {took:?}"
        );
        let day = passes(hours(1));
        tell.send(()).expect("it is heard");
        let waited = tokio::time::timeout(long, changed_or_passed(&mut changed, day, wall));
        assert_eq!(waited.await, Ok(true), "a change reads them again at once");
        assert_eq!(from.elapsed(), took, "waiting on no day");
        drop(tell);
        let waited = tokio::time::timeout(long, changed_or_passed(&mut changed, day, wall));
        assert_eq!(
            waited.await,
            Ok(false),
            "and nothing is read once none watch"
        );
    }

    #[tokio::test]
    async fn a_talk_is_heard_as_its_session_writes_it_in_an_inbox_made_since() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let served = Served::start(BTreeMap::from([("talk".to_owned(), talks(dir.path()))]));
        let mut told = served.told("talk").expect("talk is served");
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its first look is kept")
            .expect("still served");
        let stages = |records: &BTreeMap<String, Value>| {
            records
                .get("talk:NEW567/talk-9")
                .map(|record| record["lines"].as_array().map_or(0, Vec::len))
        };
        talk(
            dir.path(),
            "NEW567",
            "talk-9",
            "{\"stage\":\"delivered\"}\n",
        );
        until(
            &served,
            &mut told,
            "talk",
            |r| stages(r) == Some(1),
            "a talk in an inbox made since is heard",
        )
        .await;
        talk(
            dir.path(),
            "NEW567",
            "talk-9",
            "{\"stage\":\"delivered\"}\n{\"stage\":\"reading\"}\n",
        );
        until(
            &served,
            &mut told,
            "talk",
            |r| stages(r) == Some(2),
            "each line it writes is heard",
        )
        .await;
    }

    // A node started before pi wrote its first steer served no talks for
    // up to a minute after, longer than the shell waited (Y2YBTS,
    // 2026-11-13).
    #[tokio::test]
    async fn a_talk_is_heard_once_its_inboxes_are_made_after_the_node_started() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let inboxes = dir.path().join("pi/steer");
        let served = Served::start(BTreeMap::from([("talk".to_owned(), talks(&inboxes))]));
        let mut told = served.told("talk").expect("talk is served");
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its first look is kept")
            .expect("still served");
        talk(&inboxes, "VOID", "talk-1", "{\"stage\":\"replied\"}\n");
        until(
            &served,
            &mut told,
            "talk",
            |records| records.contains_key("talk:VOID/talk-1"),
            "a talk in inboxes made since the node started is heard",
        )
        .await;
    }

    #[test]
    fn a_configuration_serves_talks_that_name_nothing_else() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let config = dir.path().join("serves.json");
        let here = Here {
            machine: "skiff".to_owned(),
            runtime: None,
        };
        let configure = |sources: Value| {
            fs::write(&config, sources.to_string()).expect("written");
            configured(&config, &["session"], &here)
        };
        assert!(
            configure(json!({"talk": {"folder": "/a", "talks": "/b", "records": "r"}}))
                .expect_err("refused")
                .contains("only one"),
            "a folder or talks"
        );
        assert!(
            configure(json!({"talk": {"talks": "/a", "key": "id"}}))
                .expect_err("refused")
                .contains("nothing else"),
            "talks name nothing else"
        );
        assert_eq!(
            configure(json!({"talk": {"talks": "/steer"}})),
            Ok(BTreeMap::from([(
                "talk".to_owned(),
                talks(Path::new("/steer"))
            )])),
            "the talks of the inboxes named are served"
        );
    }

    #[test]
    fn a_configuration_serves_only_what_it_can() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let config = dir.path().join("serves.json");
        let here = Here {
            machine: "skiff".to_owned(),
            runtime: Some(PathBuf::from("/run/user/1000")),
        };
        let refuses_on = |sources: Value, here: &Here| {
            fs::write(&config, sources.to_string()).expect("written");
            configured(&config, &["session", "machine"], here).expect_err("refused")
        };
        let refuses = |sources: Value| refuses_on(sources, &here);
        assert!(
            refuses(json!({"session": {"file": "/a.json", "records": "r"}}))
                .contains("holds that kind itself"),
            "a kind the node holds is its own"
        );
        assert!(
            refuses(json!({"quest": {"file": "a.json", "records": "r"}})).contains("full one"),
            "a path is a full one"
        );
        assert!(
            refuses(json!({"quest": {"file": "/a", "folder": "/b", "records": "r"}}))
                .contains("only one"),
            "a file or a folder"
        );
        for (sources, why) in [
            (json!({"file": "/a"}), "neither records nor whole"),
            (json!({"file": "/a", "records": "r", "whole": true}), "both"),
        ] {
            assert!(
                refuses(json!({"queue": sources})).contains("and only one"),
                "its records or whole: {why}"
            );
        }
        for sources in [
            json!({"folder": "/a", "whole": true}),
            json!({"file": "/a", "whole": true, "key": "id"}),
        ] {
            assert!(
                refuses(json!({"queue": sources.clone()})).contains("one record"),
                "a file held whole is one record: {sources}"
            );
        }
        for (file, why) in [
            ("/jobs/queue.json", "a full path"),
            ("../jobs/queue.json", "a path going up"),
        ] {
            assert!(
                refuses(json!({"queue": {"file": file, "within": "runtime", "whole": true}}))
                    .contains("goes down from it"),
                "a path within a folder stays in it: {why}"
            );
        }
        assert!(
            refuses(json!({"queue": {"file": "q.json", "within": "home", "whole": true}}))
                .contains("isn't sources by kind"),
            "only the runtime folder is a folder a path is within"
        );
        assert!(
            refuses_on(
                json!({"queue": {"file": "q.json", "within": "runtime", "whole": true}}),
                &Here {
                    runtime: None,
                    ..here.clone()
                }
            )
            .contains("no runtime folder"),
            "a machine with no runtime folder has nothing to be within"
        );
        fs::write(
            &config,
            json!({
                "quest": {"file": "/q.json", "records": "quests", "key": "id"},
                "queue": {"file": "jobs/queue.json", "within": "runtime", "whole": true},
            })
            .to_string(),
        )
        .expect("written");
        assert_eq!(
            configured(&config, &["session"], &here),
            Ok(BTreeMap::from([
                ("quest".to_owned(), quests(Path::new("/q.json"))),
                (
                    "queue".to_owned(),
                    Source {
                        file: Some(PathBuf::from("/run/user/1000/jobs/queue.json")),
                        records: None,
                        whole: Some("skiff".to_owned()),
                        key: None,
                        ..quests(Path::new("/q.json"))
                    }
                ),
            ])),
            "what it can serve is served, a path within the runtime folder placed in it \
             and a file held whole named for the machine"
        );
    }

    #[test]
    fn a_configured_or_stands_in_beside_a_key_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let config = dir.path().join("serves.json");
        let here = Here {
            machine: "skiff".to_owned(),
            runtime: None,
        };
        let refuses = |sources: Value| {
            fs::write(&config, sources.to_string()).expect("written");
            configured(&config, &["session"], &here).expect_err("refused")
        };
        assert!(
            refuses(json!({"waiting": {"file": "/a", "records": "r", "or": "title"}}))
                .contains("stands in for a `key`"),
            "an `or` needs a `key`"
        );
        assert!(
            refuses(json!({"waiting": {"file": "/a", "whole": true, "or": "title"}}))
                .contains("names no folder, `key` or `or`"),
            "a file held whole names no `or`, and isn't told to add a `key`"
        );
        assert!(
            refuses(json!({"talk": {"talks": "/s", "or": "title"}})).contains("nothing else"),
            "talks have no `or`"
        );
        fs::write(
            &config,
            json!({"wait": {"file": "/w.json", "records": "items", "key": "id", "or": "title"}})
                .to_string(),
        )
        .expect("written");
        assert_eq!(
            configured(&config, &["session"], &here),
            Ok(BTreeMap::from([(
                "wait".to_owned(),
                Source {
                    records: Some("items".to_owned()),
                    or: Some("title".to_owned()),
                    ..quests(Path::new("/w.json"))
                }
            )])),
            "an `or` beside a `key` is served"
        );
    }

    /// Waits until `served` holds `kind`'s records as `wanted` says, telling
    /// `told` each time they may have changed.
    async fn until(
        served: &Served,
        told: &mut watch::Receiver<u64>,
        kind: &str,
        wanted: impl Fn(&BTreeMap<String, Value>) -> bool,
        what: &str,
    ) {
        tokio::time::timeout(PATIENCE, async {
            while !wanted(&served.shown(kind).unwrap_or_default()) {
                told.changed().await.expect("still served");
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{what}: {:?}", served.shown(kind)));
    }

    #[tokio::test]
    async fn records_read_whole_are_told_apart_from_none_read_and_a_file_refused() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("quests.json");
        fs::write(&file, "not json").expect("written");
        let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
        let mut told = served.told("quest").expect("quest is served");
        tokio::time::timeout(PATIENCE, async {
            while served.lock().get("quest").is_none() {
                told.changed().await.expect("still served");
            }
        })
        .await
        .expect("it is read");
        assert!(
            matches!(served.records_whole("quest"), Some(Err(why)) if why.contains("quests.json")),
            "a file refused is no record read whole: {:?}",
            served.records_whole("quest")
        );

        write(&file, &json!({"quests": [{"id": "A", "title": "one"}]}));
        until(
            &served,
            &mut told,
            "quest",
            |r| r.contains_key("quest:A"),
            "read again",
        )
        .await;
        assert_eq!(
            served
                .records_whole("quest")
                .and_then(Result::ok)
                .map(|records| records.into_keys().collect::<Vec<_>>()),
            Some(vec!["quest:A".to_owned()]),
            "a file read is its records"
        );
        assert_eq!(served.records_whole("machine"), None, "a kind not served");

        served.lock().remove("quest");
        assert!(
            matches!(served.records_whole("quest"), Some(Err(why)) if why.contains("not been read")),
            "a kind served but not read yet is none read whole: {:?}",
            served.records_whole("quest")
        );
    }

    #[tokio::test]
    async fn a_served_file_that_isnt_there_is_no_record_read_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("nowhere.json");
        let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
        let mut told = served.told("quest").expect("quest is served");
        tokio::time::timeout(PATIENCE, async {
            while served.lock().get("quest").is_none() {
                told.changed().await.expect("still served");
            }
        })
        .await
        .expect("it is read");
        assert_eq!(
            served.shown("quest"),
            Some(BTreeMap::new()),
            "shown as none"
        );
        assert!(
            matches!(served.records_whole("quest"), Some(Err(why))
                if why.contains("nowhere.json") && why.contains("isn't there")),
            "but a file that isn't there may be one misnamed: {:?}",
            served.records_whole("quest")
        );
    }

    #[tokio::test]
    async fn talks_are_never_vouched_for_as_read_whole() {
        // Their inboxes come and go with their sessions, and one that
        // can't be read is passed over, so none can say it read them all.
        let dir = tempfile::tempdir().expect("a temporary folder");
        talk(dir.path(), "5HJZ8Z", "t1", "{}\n");
        let served = Served::start(BTreeMap::from([("talk".to_owned(), talks(dir.path()))]));
        let mut told = served.told("talk").expect("talk is served");
        tokio::time::timeout(PATIENCE, async {
            while served.lock().get("talk").is_none() {
                told.changed().await.expect("still served");
            }
        })
        .await
        .expect("it is read");
        assert!(
            matches!(served.records_whole("talk"), Some(Err(why)) if why.contains("talks")),
            "{:?}",
            served.records_whole("talk")
        );
    }

    #[test]
    fn a_file_gone_as_it_is_read_is_no_record_read_whole() {
        // Both looks may see it there while the read finds it gone, as a
        // writer that removes and rewrites it leaves it: the read itself
        // says so.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("gone.json");
        let held = read_there("quest", &quests(&file));
        assert!(
            matches!(whole(&held), Err(why) if why.contains("gone.json")),
            "{held:?}"
        );
    }

    #[test]
    fn a_folder_gone_or_a_file_of_it_gone_as_it_is_read_is_no_record_read_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let waiting = |folder: PathBuf| Source {
            file: None,
            folder: Some(folder),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: Some("quest".to_owned()),
        };
        let gone = dir.path().join("gone");
        assert!(
            matches!(whole(&read_there("waiting", &waiting(gone.clone()))),
                Err(why) if why.contains("gone")),
            "a folder gone as it is read"
        );

        // A file listed but gone by its read, as a link to nothing stands.
        let there = dir.path().join("there");
        fs::create_dir(&there).expect("made");
        write(
            &there.join("A.json"),
            &json!({"quest": "QEST-A", "items": [{"id": "login"}]}),
        );
        std::os::unix::fs::symlink(dir.path().join("nowhere"), there.join("B.json"))
            .expect("linked");
        let held = read("waiting", &waiting(there));
        assert!(
            matches!(whole(&held), Err(why) if why.contains("B.json")),
            "{held:?}"
        );
        assert_eq!(held.records.len(), 1, "what was there is still shown");
    }

    #[test]
    fn a_file_made_after_it_was_read_leaves_that_read_no_record_read_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("late.json");
        let source = quests(&file);
        let held = read("quest", &source);
        write(&file, &json!({"quests": [{"id": "A", "title": "one"}]}));
        assert!(
            matches!(whole(&held), Err(why) if why.contains("isn't there")),
            "what was read while it wasn't there is none of it, though it is there now: {:?}",
            whole(&held)
        );
        assert_eq!(
            whole(&read("quest", &source)).map(|records| records.len()),
            Ok(1),
            "read again once there, it is read whole"
        );
    }

    #[tokio::test]
    async fn a_served_file_is_read_again_as_it_changes_and_its_records_go_with_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("quests.json");
        write(&file, &json!({"quests": [{"id": "A", "title": "one"}]}));
        let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
        let mut told = served.told("quest").expect("quest is served");
        let title = |records: &BTreeMap<String, Value>| {
            records.get("quest:A").map(|record| record["title"].clone())
        };
        until(
            &served,
            &mut told,
            "quest",
            |r| title(r) == Some(json!("one")),
            "it is read",
        )
        .await;

        write(&file, &json!({"quests": [{"id": "A", "title": "two"}]}));
        until(
            &served,
            &mut told,
            "quest",
            |r| title(r) == Some(json!("two")),
            "read again",
        )
        .await;

        fs::remove_file(&file).expect("removed");
        until(
            &served,
            &mut told,
            "quest",
            BTreeMap::is_empty,
            "its records go",
        )
        .await;
        assert_eq!(
            served.health()[0]["state"],
            "answering",
            "a file gone holds nothing, which is no trouble: {:?}",
            served.health()
        );
    }

    #[tokio::test]
    async fn a_file_written_whole_changes_only_the_records_that_changed_in_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("quests.json");
        let first = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let then = first + Duration::from_secs(60);
        let titled =
            |b: &str| json!({"quests": [{"id": "A", "title": "a"}, {"id": "B", "title": b}]});
        write_at(&file, &titled("one"), first);
        let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
        let mut told = served.told("quest").expect("quest is served");
        let title = |records: &BTreeMap<String, Value>| {
            records.get("quest:B").map(|record| record["title"].clone())
        };
        until(
            &served,
            &mut told,
            "quest",
            |r| title(r) == Some(json!("one")),
            "it is read",
        )
        .await;
        let before = served.records("quest").unwrap_or_default();

        write_at(&file, &titled("two"), then);
        until(
            &served,
            &mut told,
            "quest",
            |r| title(r) == Some(json!("two")),
            "read again",
        )
        .await;
        let after = served.records("quest").unwrap_or_default();
        let heard = |records: &BTreeMap<String, Value>, key: &str| records[key]["heard"].clone();
        assert_eq!(
            heard(&after, "quest:B"),
            json!(1_800_000_060_000_i64),
            "the one that changed is heard as the file was written: {after:?}"
        );
        assert_eq!(
            after["quest:A"], before["quest:A"],
            "the one that didn't is as it was, heard when it was"
        );

        // Written again the same, it reads as what was held, so nothing
        // is told.
        write_at(&file, &titled("two"), then + Duration::from_secs(60));
        let held = Read {
            records: after.clone(),
            ..Read::default()
        };
        let again = read("quest", &quests(&file));
        assert_ne!(again, held, "read alone, each record is heard anew");
        assert_eq!(
            steady(Some(&held), again),
            held,
            "a file written the same holds what it held"
        );
    }

    #[tokio::test]
    async fn a_source_not_made_yet_holds_nothing_and_is_no_trouble() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("quests.json");
        let unwritten = read("quest", &quests(&file));
        assert_eq!(
            (unwritten.records.len(), unwritten.refused),
            (0, None),
            "a file not written yet"
        );
        assert!(unwritten.absent.is_some(), "and says it isn't there");
        let waiting = Source {
            file: None,
            folder: Some(dir.path().join("mission/waiting")),
            talks: None,
            records: Some("items".to_owned()),
            whole: None,
            key: Some("id".to_owned()),
            or: None,
            by: Some("quest".to_owned()),
        };
        let unmade = read("waiting", &waiting);
        assert_eq!(
            (unmade.records.len(), unmade.refused),
            (0, None),
            "a folder not made yet"
        );
        assert!(unmade.absent.is_some(), "and says it isn't there");

        let served = Served::start(BTreeMap::from([("waiting".to_owned(), waiting)]));
        let mut told = served.told("waiting").expect("waiting is served");
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its first look is kept")
            .expect("still served");
        assert_eq!(
            served.health()[0]["state"],
            "answering",
            "a folder it can't watch, as it isn't there, is no trouble: {:?}",
            served.health()
        );
    }

    /// Waits until this thread has asked for `most` watchers more than
    /// the `before` it had, as [`crate::watching::made`] counts them.
    async fn watched_since(before: usize, most: usize) {
        tokio::time::timeout(PATIENCE, async {
            while crate::watching::made() - before < most {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the watches are asked for");
    }

    // The folder watched may be left behind with nothing said of it,
    // as where a folder above it is renamed away and made again under
    // its name, or another is mounted over it: the watch on the one
    // left behind hears nothing of the new one. With nothing said for
    // `after` the wait looks again, finds another folder nearest and
    // watches that one. Until 11 December 2026 the wait ended at its
    // `after` and its caller began it again, a watch anew each time.
    #[tokio::test]
    async fn a_folder_watched_and_left_behind_unsaid_is_found_so_at_the_next_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let top = dir.path().join("top");
        fs::create_dir_all(top.join("state")).expect("the folders above are made");
        let folder = top.join("state/void");
        let before = crate::watching::made();
        let waited = tokio::spawn({
            let folder = folder.clone();
            async move { made_or_after(&folder, Duration::from_millis(200)).await }
        });
        watched_since(before, 1).await;

        // Nothing is said to a watch of `top/state` as `top` is renamed.
        fs::rename(&top, dir.path().join("left-behind")).expect("renamed away");
        fs::create_dir_all(top.join("state")).expect("the folders above are made anew");
        // The look, having heard nothing, watches the folder now there.
        watched_since(before, 2).await;

        fs::create_dir(&folder).expect("the folder is made under the new one");
        tokio::time::timeout(PATIENCE, waited)
            .await
            .expect("the wait ends once the folder is there")
            .expect("the wait ran");
    }

    // The folder watched for a served folder to be made in may itself
    // be replaced by another of its name while that one is awaited.
    // The watch is then made anew, on the folder now there, and the
    // served folder made in that one ends the wait. Until 11 December
    // 2026 the wait ended at the change and its caller began it again.
    #[tokio::test]
    async fn a_folder_watched_and_replaced_by_another_of_its_name_is_watched_anew() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let above = dir.path().join("state");
        fs::create_dir(&above).expect("the folder above is made");
        let folder = above.join("void");
        let before = crate::watching::made();
        let waited = tokio::spawn({
            let folder = folder.clone();
            // Longer than the case waits, so it looks only at what it hears.
            async move { made_or_after(&folder, PATIENCE * 6).await }
        });
        watched_since(before, 1).await;

        // Another folder takes its name, both there at once, so they
        // are two folders whatever numbers the system gives them.
        let other = dir.path().join("other");
        fs::create_dir(&other).expect("another folder is made");
        fs::rename(&other, &above).expect("it takes the name of the one watched");
        watched_since(before, 2).await;

        fs::create_dir(&folder).expect("the folder is made in the new one");
        tokio::time::timeout(PATIENCE, waited)
            .await
            .expect("the wait ends, the folder made in the new one heard")
            .expect("the wait ran");
        assert_eq!(
            crate::watching::made() - before,
            2,
            "one watch of the folder first there, one of the folder that took its name"
        );
    }

    // With nothing said by its watch the wait looks again each
    // `after`, and asks for no watch anew to look by. Until 11 December
    // 2026 the wait ended at each `after` and its caller began it
    // again: a watch anew each minute for as long as the node ran.
    #[tokio::test]
    async fn a_folder_not_there_with_nothing_said_is_looked_for_by_the_watch_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("void");
        let before = crate::watching::made();
        let mut waited = tokio::spawn({
            let folder = folder.clone();
            async move { made_or_after(&folder, Duration::from_millis(100)).await }
        });
        watched_since(before, 1).await;

        // Three looks pass with nothing said and nothing made.
        let ended = tokio::time::timeout(Duration::from_millis(350), &mut waited).await;
        assert!(
            ended.is_err(),
            "the wait goes on while the folder isn't there"
        );
        assert_eq!(
            crate::watching::made() - before,
            1,
            "each look is by the watch kept"
        );

        fs::create_dir(&folder).expect("the folder is made");
        tokio::time::timeout(PATIENCE, waited)
            .await
            .expect("the wait ends once the folder is there")
            .expect("the wait ran");
        assert_eq!(
            crate::watching::made() - before,
            1,
            "one watch for the whole wait"
        );
    }

    /// How long a watch made anew at a change is given to be asked
    /// for: a node that keeps its watch asks for none, however long.
    const ANEW_WITHIN: Duration = Duration::from_millis(250);

    // A served file whose folder isn't there is awaited by one watch
    // of the nearest folder above that is, kept however often that
    // folder changes. Until 11 December 2026 each change there, and
    // each minute with none, made a watch anew for as long as the
    // node ran: on a Mac a new stream of file events each time, for
    // a folder no program had made.
    #[tokio::test]
    async fn a_folder_not_there_is_awaited_by_one_watch_kept_on_the_folder_above() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("state/quests.json");
        let before = crate::watching::made();
        let served = Served::start(BTreeMap::from([("quest".to_owned(), quests(&file))]));
        let mut told = served.told("quest").expect("quest is served");
        tokio::time::timeout(PATIENCE, told.changed())
            .await
            .expect("its first look is kept")
            .expect("still served");
        // One asked for the folder not there, one for the folder above.
        watched_since(before, 2).await;

        // Three changes in the folder above, none of them the folder.
        for round in 0..3 {
            let made = crate::watching::made();
            fs::write(dir.path().join(format!("other-{round}")), "").expect("a file beside");
            let anew = async {
                while crate::watching::made() == made {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            };
            let _ = tokio::time::timeout(ANEW_WITHIN, anew).await;
        }
        fs::create_dir(dir.path().join("state")).expect("the folder is made");
        write(&file, &json!({"quests": [{"id": "QEST-A", "title": "a"}]}));
        until(
            &served,
            &mut told,
            "quest",
            |records| !records.is_empty(),
            "a file in a folder made since is served",
        )
        .await;

        assert_eq!(
            crate::watching::made() - before,
            3,
            "one watch asked for the folder not there, one kept on the folder above \
             through its three changes, and one of the folder once made"
        );
    }

    // A folder that is there and couldn't be watched is tried again
    // after the time given and no sooner, and by no watch of anything:
    // this is all that stands between a folder that can't be watched,
    // as where the system has no watch left to give, and a caller
    // asking again with nothing awaited.
    #[tokio::test]
    async fn a_folder_that_is_there_is_waited_on_for_its_time_by_no_watch() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let before = crate::watching::made();
        let after = Duration::from_millis(100);
        let began = Instant::now();
        made_or_after(dir.path(), after).await;
        assert!(
            began.elapsed() >= after,
            "the wait is its whole time: {:?}",
            began.elapsed()
        );
        assert_eq!(
            crate::watching::made(),
            before,
            "and no watch is asked for meanwhile"
        );
    }

    // Our round on the watch kept (council 000056, F37 and F43): a
    // look that found another folder nearest made its watch anew and
    // went back to look again with nothing awaited and no count. So
    // where the folder above read as another at each look, as one a
    // program swaps for another over and over does, the wait made a
    // watcher at each, on the node's one thread, for as long as the
    // swapping went on.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_folder_above_swapped_over_and_over_is_watched_anew_only_so_often() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};

        use rustix::fs::{CWD, RenameFlags, renameat_with};

        // The most watches one wait makes with no quiet between.
        const MOST: usize = 8;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (one, other) = (dir.path().join("one"), dir.path().join("other"));
        fs::create_dir(&one).expect("a folder");
        fs::create_dir(&other).expect("another");
        let awaited = one.join("state/inbox");
        let stop = Arc::new(AtomicBool::new(false));
        let swapping = {
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                // The two trade names in one step, so a folder named
                // `one` is there throughout and is another each time;
                // a file made in it says so to whatever watches it.
                while !stop.load(Ordering::Relaxed) {
                    renameat_with(CWD, &one, CWD, &other, RenameFlags::EXCHANGE)
                        .expect("the two trade names");
                    fs::write(one.join("said"), "").expect("a file in it");
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        };
        let before = crate::watching::made();
        let swapped_for = Duration::from_millis(1500);
        let waited = tokio::time::timeout(swapped_for, made_or_after(&awaited, AGAIN_AFTER)).await;
        stop.store(true, Ordering::Relaxed);
        swapping.join().expect("the swapping ends");
        assert!(
            waited.is_err(),
            "the folder was never made, so the wait goes on"
        );
        let made = crate::watching::made() - before;
        assert!(
            made <= MOST,
            "{made} watches asked for in a second and a half of swapping, where {MOST} is \
             the most one wait makes with no quiet between"
        );
    }
}
