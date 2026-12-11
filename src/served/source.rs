//! Where a kind's records lie: the source a node's configuration names
//! for it, placed on the machine that reads it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use super::is_record_file;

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
    pub(super) fn path(&self) -> &Path {
        self.file
            .as_deref()
            .or(self.folder.as_deref())
            .or(self.talks.as_deref())
            .unwrap_or(Path::new(""))
    }

    /// The folder whose changes may change it: the file's own folder, as
    /// a file renamed into place is a new file there, or the folder.
    pub(super) fn watched(&self) -> &Path {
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
    pub(super) fn touched_by(&self, path: &Path) -> bool {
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
