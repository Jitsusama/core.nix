//! What a quest's record says of the outside changes that are its own
//! and of the sessions that are its: the first by its README's front
//! matter, the second by that and by each machine's own file beside
//! it, since a worker machine writes no session into a README. Only
//! the node's feeding reads it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use super::{front_matter, lines_of, read_at_most};

/// What a quest's record says of the outside changes that are its own:
/// the changes and calendar events it claims, the sessions that are its,
/// and its realm.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Claims {
    /// The changes its `github-pr` aliases name, as `owner/name#N`.
    pub changes: Vec<String>,
    /// The calendar events its `calendar-event` aliases name, by id.
    pub events: Vec<String>,
    /// The sessions its README lists as active, by id: half of who it
    /// lists, which [`Claims::lists`] alone says whole.
    pub(super) sessions: Vec<String>,
    /// What each machine's own file beside the README says of its
    /// sessions of the quest, by the machine's name.
    pub(super) beside: BTreeMap<String, Beside>,
    /// Its realm.
    pub realm: Option<String>,
}

/// What one machine's own file says of its sessions of a quest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Beside {
    /// The sessions it lists as active, by id.
    active: Vec<String>,
    /// The sessions the README lists that it took out, by id.
    gone: Vec<String>,
}

impl Claims {
    /// The sessions the quest lists as active for one that runs on
    /// `machine`, by id: those its README lists, less each that
    /// machine's own file names as gone, and those that file lists.
    /// No other machine's file speaks for a session on `machine`, so
    /// a machine the quest is shared with lists its own and no more.
    #[must_use]
    pub fn lists(&self, machine: &str) -> Vec<String> {
        let Some(own) = self.beside.get(machine) else {
            return self.sessions.clone();
        };
        let kept = (self.sessions.iter()).filter(|id| !own.gone.contains(id));
        kept.chain(&own.active).cloned().collect()
    }
}

/// The most entries of a list read, a guard against a file written
/// wrong.
const MOST_LISTED: usize = 500;

/// How the name of a machine's own file of its sessions begins, under
/// a quest's `attachments`; its machine's name and `.json` end it.
const SESSIONS_FROM: &str = "sessions-from-";

/// The longest such file read, in bytes: some sessions, never a file
/// grown or written wrong.
const LONGEST_BESIDE: u64 = 64 * 1024;

/// The most machines' files read of one quest, the least by name.
const MOST_BESIDE: usize = 64;

/// The entries of the list under the key `key` in front matter `lines`,
/// each as its own keys and values, and a value unquoted as front
/// matter's are. The list's first `- ` sets where its entries start: an
/// entry is a `- ` there, its keys are the lines two further in, as YAML
/// lays a block list's entry, and anything deeper, a session's process
/// or a list of its own, belongs to none of them.
fn listed(lines: &[String], key: &str) -> Vec<HashMap<String, String>> {
    let mut entries: Vec<HashMap<String, String>> = Vec::new();
    let mut within = false;
    let mut dash: Option<usize> = None;
    for line in lines {
        if !line.starts_with([' ', '\t', '-']) {
            within = line
                .split_once(':')
                .is_some_and(|(said, _)| said.trim() == key);
            dash = None;
            continue;
        }
        if !within {
            continue;
        }
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let field = if let Some(field) = trimmed.strip_prefix("- ") {
            if indent != *dash.get_or_insert(indent) {
                continue;
            }
            if entries.len() == MOST_LISTED {
                break;
            }
            entries.push(HashMap::new());
            field
        } else if dash.is_some_and(|dash| indent == dash + 2) {
            trimmed
        } else {
            continue;
        };
        let (Some(entry), Some((name, value))) = (entries.last_mut(), field.split_once(':')) else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        if !value.is_empty() {
            entry.insert(name.trim().to_owned(), value.to_owned());
        }
    }
    entries
}

/// What the record in `folder` says of the outside changes that are
/// its quest's own: nothing where its README isn't a regular file
/// opening with front matter, whatever lies beside it.
pub(super) fn read(folder: &Path) -> Claims {
    let readme = folder.join("README.md");
    let Some(mut lines) = lines_of(&readme) else {
        return Claims::default();
    };
    if lines.next().as_deref().map(str::trim_end) != Some("---") {
        return Claims::default();
    }
    let front: Vec<String> = lines.take_while(|line| line.trim_end() != "---").collect();
    let aliases = listed(&front, "aliases");
    let of = |kind: &str| -> Vec<String> {
        aliases
            .iter()
            .filter(|alias| alias.get("type").map(String::as_str) == Some(kind))
            .filter_map(|alias| alias.get("value").cloned())
            .collect()
    };
    let changes = of("github-pr");
    let events = of("calendar-event");
    let sessions = listed(&front, "sessions")
        .into_iter()
        .filter(|session| session.get("status").map(String::as_str) == Some("active"))
        .filter_map(|mut session| session.remove("id"))
        .collect();
    let realm = front_matter(
        &mut std::iter::once("---".to_owned())
            .chain(front.iter().cloned())
            .chain(std::iter::once("---".to_owned())),
    )
    .remove("realm");
    Claims {
        changes,
        events,
        sessions,
        beside: read_beside(&folder.join("attachments")),
        realm,
    }
}

/// Whether `name` is one a machine's own file may be named for: the
/// letters, digits, `.` and `-` the harness names one by, no `-` first.
fn is_machine(name: &str) -> bool {
    let plain = |each: char| each.is_ascii_alphanumeric() || each == '.';
    name.starts_with(plain) && name.chars().all(|each| plain(each) || each == '-')
}

/// What each machine's own file in a quest's `attachments` says of its
/// sessions, by the machine's name: none where the folder is a link or
/// isn't there, and none of a file that isn't read ([`beside`]).
fn read_beside(attachments: &Path) -> BTreeMap<String, Beside> {
    let plain = fs::symlink_metadata(attachments).is_ok_and(|meta| meta.file_type().is_dir());
    let Some(entries) = plain.then(|| fs::read_dir(attachments).ok()).flatten() else {
        return BTreeMap::new();
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let machine = name.strip_prefix(SESSIONS_FROM)?.strip_suffix(".json")?;
            is_machine(machine).then(|| (machine.to_owned(), entry.path()))
        })
        .collect();
    files.sort();
    files.truncate(MOST_BESIDE);
    (files.into_iter())
        .filter_map(|(machine, file)| Some((machine, beside(&file)?)))
        .collect()
}

/// What the machine's own file at `file` says of its sessions: none
/// where it is no regular file, read never through a link, holds more
/// than [`LONGEST_BESIDE`], which the log is told, or is no JSON. Of
/// its `sessions` only those whose `status` is `active` are listed.
fn beside(file: &Path) -> Option<Beside> {
    let Some(bytes) = read_at_most(file, LONGEST_BESIDE) else {
        says_too_long(file);
        return None;
    };
    let said: Value = serde_json::from_slice(&bytes).ok()?;
    let ids = |key: &str, id: fn(&Value) -> Option<&str>| -> Vec<String> {
        let each = said[key].as_array().into_iter().flatten();
        each.filter_map(id)
            .take(MOST_LISTED)
            .map(str::to_owned)
            .collect()
    };
    Some(Beside {
        active: ids("sessions", |one| {
            one["id"].as_str().filter(|_| one["status"] == "active")
        }),
        gone: ids("gone", Value::as_str),
    })
}

/// Tells the log that the regular file at `file` is too long to be a
/// machine's list of its sessions, by its name and size and once for
/// the two, so a file left so isn't said at each reading of its quest.
fn says_too_long(file: &Path) {
    /// The most files and sizes kept as said; past them all are let go,
    /// so one may be said again.
    const MOST_SAID: usize = 1024;
    static SAID: Mutex<BTreeSet<(PathBuf, u64)>> = Mutex::new(BTreeSet::new());
    let Ok(meta) = fs::symlink_metadata(file) else {
        return;
    };
    if !meta.file_type().is_file() || meta.len() <= LONGEST_BESIDE {
        return;
    }
    let mut said = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    if said.len() == MOST_SAID {
        said.clear();
    }
    if said.insert((file.to_owned(), meta.len())) {
        said!(
            "mycelium: {} holds {} bytes, past the {LONGEST_BESIDE} a machine's list of its \
             sessions of a hypha is read to, so it lists nobody",
            file.display(),
            meta.len()
        );
    }
}
