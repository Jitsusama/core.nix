//! The rows a machine hides of its own, beside the fence's list: places
//! only it holds, which a list published for every machine can't name
//! (the passwords module's `alsoHidden`). They reach the daemon in its
//! settings, which the store holds, so no agent writes them, though any
//! reads them there: the settings name the places, never what they hold.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::words::MISHIDDEN;
use super::{Fence, Passwords, is_folder, real};

/// The setting the rows come from, which a journal line names so the
/// person mending one has a word to search for.
const SETTING: &str = "jitsusama.passwords.alsoHidden";

/// Whether a row is a path under home: parts between strokes, none of
/// them empty, `.` or `..`, a last stroke allowed, and no `~` or `$`
/// first, which nothing here reads as home. Judged on the row as it is
/// written, since a path's own reading drops a doubled stroke and a `.`
/// further in, and such a row was more likely mistyped than meant (a
/// council, 2026-12-13). The build judges a row the same way (home.nix's
/// `underHome`).
fn under(row: &str) -> bool {
    let named = row.strip_suffix('/').unwrap_or(row);
    !row.starts_with(['~', '$'])
        && named
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

/// The rows that are no path under home, as written.
fn wrong(given: &[String]) -> Vec<&String> {
    given.iter().filter(|row| !under(row)).collect()
}

/// Why every ask is refused, where one of the machine's own rows is no
/// path under home. Joined to home, such a row hides another place than the
/// one meant, or none, and the command would run with that one whole.
/// The daemon's start names each in the journal (`says_its_rows`).
pub(super) fn rows(given: &[String]) -> Result<(), &'static str> {
    if wrong(given).is_empty() {
        Ok(())
    } else {
        Err(MISHIDDEN)
    }
}

/// What the list's rows laid before the machine's own: the folders made
/// empty whole, ~/.ssh aside, and ~/.ssh with the files bound back in
/// it, each where it really is.
pub(super) struct Laid {
    pub folders: Vec<PathBuf>,
    pub ssh: Option<(PathBuf, Vec<PathBuf>)>,
}

/// bubblewrap's arguments hiding the machine's own rows, laid after all
/// the list's, so nothing the list binds back (a file ~/.ssh keeps, the
/// copy of npm's settings, a file it empties) stands over one. Each is
/// hidden by what is there, a folder made empty and anything else read
/// as empty, whether or not the row ends in `/`: a row written by hand
/// for one machine that named the other kind hid nothing and said so
/// nowhere. A row under a folder already made empty is passed by: the
/// folder hides it, and bubblewrap can't make a place to mount on inside
/// it, which failed every release after the yes. One that names nothing
/// there is said in the journal at each release, since a row written for
/// this machine alone was more likely mistyped than meant for a place
/// yet to come.
pub(super) fn hiding(home: &Path, rows: &[String], mut laid: Laid) -> Vec<OsString> {
    let mut args: Vec<OsString> = Vec::new();
    for row in rows {
        let Some(over) = real(&home.join(row.strip_suffix('/').unwrap_or(row))) else {
            eprintln!(
                "<5>passwords: {SETTING}'s row {row:?} names nothing that is there, so this \
                 command is kept from nothing by it"
            );
            continue;
        };
        let inside = |folder: &PathBuf| over != *folder && over.starts_with(folder);
        let unkept = laid
            .ssh
            .as_ref()
            .is_some_and(|(ssh, kept)| inside(ssh) && !kept.contains(&over));
        if unkept || laid.folders.iter().any(inside) {
            continue;
        }
        if is_folder(&over) {
            args.extend(["--tmpfs".into(), over.clone().into()]);
            args.extend(["--remount-ro".into(), over.clone().into()]);
            laid.folders.push(over);
        } else {
            args.extend(["--ro-bind".into(), "/dev/null".into(), over.into()]);
        }
    }
    args
}

impl Passwords {
    /// What the list's rows lay, for `emptied` and the machine's own rows
    /// to go by: `ssh` is what `ssh_kept` listed.
    pub(super) fn laid(&self, fence: &Fence, ssh: Option<&(PathBuf, Vec<PathBuf>)>) -> Laid {
        let ssh = ssh.and_then(|(ssh, kept)| {
            let kept: Vec<PathBuf> = kept.iter().filter_map(|path| real(path)).collect();
            Some((real(ssh)?, kept))
        });
        let folders = fence
            .home
            .iter()
            .filter_map(|listed| listed.strip_suffix('/'))
            .filter_map(|named| real(&self.home.join(named)))
            .filter(|folder| is_folder(folder))
            .filter(|folder| ssh.as_ref().is_none_or(|(ssh, _)| folder != ssh))
            .collect();
        Laid { folders, ssh }
    }

    /// Says in the journal, once as the daemon starts, what its own rows
    /// come to: each that is no path under home, by the setting's name,
    /// since every ask is refused while one stands and a refusal names
    /// only the journal; or the rows it hides by, so the journal answers
    /// whether a row added is in force yet.
    pub fn says_its_rows(&self) {
        let rows = &self.also_hidden;
        let bad = wrong(rows);
        for row in &bad {
            eprintln!(
                "<3>passwords: {SETTING}'s row {row:?} is no path under home, so every ask \
                 is refused: write a path from home, as .config/tool/ or .config/tool/token"
            );
        }
        if !bad.is_empty() || rows.is_empty() {
            return;
        }
        eprintln!(
            "<6>passwords: beside the fence's list, hiding this machine's own rows, {}: {rows:?}",
            rows.len()
        );
    }
}
