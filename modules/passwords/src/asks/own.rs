//! The rows a machine hides of its own, beside the fence's list: places
//! only it holds, which a list published for every machine can't name
//! (the passwords module's `alsoHidden`). They reach the daemon in its
//! settings, which the store holds, so no agent writes them, though any
//! reads them there: the settings name the places, never what they hold.
//!
//! A row hides a place by its name, so it holds only where no released
//! command can move the place from under that name. A released command
//! writes its tree, its repository's history and the caches, and a
//! command that renamed a folder above a row there left the next one
//! reading the place whole under its new name (a council, 2026-12-13).
//! So each row is walked one entry at a time, as a program's path is,
//! and an ask is refused unseen where an entry on the way is read from a
//! folder its command would write. That is the whole of what is held: a
//! session that itself writes a folder above a row, with no ask, and
//! then asks from another tree is seen by nothing here, since the
//! daemon knows no tree but the one an ask names (HBZALA and a council,
//! 2026-12-13).

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::words::{SETTING, holds_its_tree, in_its_tree, mishidden, movable, unread};
use super::{Fence, MOST_LINKS, Passwords, caches_of, is_folder, of_the_tree, real, stepped};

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
/// The refusal names the first, and the daemon's start names each in
/// the journal (`says_its_rows`).
pub(super) fn rows(given: &[String]) -> Result<(), String> {
    let wrong = wrong(given);
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(mishidden(&wrong))
    }
}

/// Where an ask's command writes, each folder where it really is.
pub(super) struct Written {
    /// The tree the ask is made from; none as the daemon starts, where
    /// no ask is in hand.
    tree: Option<PathBuf>,
    /// What this ask's command alone writes: its tree and the parts of
    /// its repository's history bound writable.
    asked: Vec<PathBuf>,
    /// What every command writes: the caches.
    always: Vec<PathBuf>,
}

/// The folders bubblewrap's arguments bind writable, each where it
/// really is. One that isn't there is bound nowhere, so is left out.
fn binds(args: &[OsString]) -> Vec<PathBuf> {
    args.windows(3)
        .filter(|told| told[0] == "--bind")
        .filter_map(|told| real(Path::new(&told[2])))
        .collect()
}

/// What a row comes to, walked one entry at a time.
enum Came {
    /// To a place that is there, here where it really is.
    There(PathBuf),
    /// To nothing: an entry on the way isn't there.
    Nowhere,
    /// No further than an entry read from a folder a command writes,
    /// here the written folder it lies in: whoever writes there decides
    /// what the entry is, there now or not.
    Moved(PathBuf),
    /// To no end that can be read, and why.
    Unread(String),
}

/// Walks `place` from the root, following each link as it is met, and
/// stops at the first entry that would be read from a folder in
/// `written`, before reading it: an entry that isn't there is as much
/// the writer's doing as one that is.
fn came(place: &Path, written: &[&PathBuf]) -> Came {
    // The steps still to take, the next one last.
    let mut steps: Vec<OsString> = Vec::new();
    stepped(&mut steps, place);
    let mut at = PathBuf::from("/");
    let mut links = 0;
    while let Some(step) = steps.pop() {
        if step == ".." {
            at.pop();
            continue;
        }
        if let Some(folder) = written.iter().find(|folder| at.starts_with(folder)) {
            return Came::Moved((*folder).clone());
        }
        let next = at.join(&step);
        let meta = match std::fs::symlink_metadata(&next) {
            Ok(meta) => meta,
            // A step through what is no folder leads nowhere, as a step
            // to what isn't there does.
            Err(why) if matches!(why.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                return Came::Nowhere;
            }
            Err(why) => return Came::Unread(why.to_string()),
        };
        if !meta.file_type().is_symlink() {
            at = next;
            continue;
        }
        links += 1;
        if links > MOST_LINKS {
            return Came::Unread(format!("more than {MOST_LINKS} links on the way"));
        }
        match std::fs::read_link(&next) {
            Ok(target) => {
                if target.is_absolute() {
                    at = PathBuf::from("/");
                }
                stepped(&mut steps, &target);
            }
            Err(why) => return Came::Unread(why.to_string()),
        }
    }
    Came::There(at)
}

/// A row and the place it comes to, where it really is, or none where it
/// names nothing that is there.
pub(super) type Place<'a> = (&'a String, Option<PathBuf>);

/// What each of the machine's own rows comes to for an ask whose command
/// writes `written`, or why that ask is refused: a row a command could
/// move from under its name, one that holds the ask's tree, which its
/// emptying would take the tree with, or one that can't be read. Judged
/// before the person is asked and again as the command is made.
fn places<'a>(
    home: &Path,
    rows: &'a [String],
    written: &Written,
) -> Result<Vec<Place<'a>>, String> {
    let named = |row: &String| home.join(row.strip_suffix('/').unwrap_or(row));
    // What no ask mends is said first, whichever row or folder a walk
    // meets first: an ask sent to another tree by a row in its own, or
    // by a tree that holds a cache, was refused there too over a row
    // under the cache (a council, 2026-12-13).
    let always: Vec<&PathBuf> = written.always.iter().collect();
    for row in rows {
        match came(&named(row), &always) {
            Came::Moved(folder) => return Err(movable(row, &folder)),
            Came::Unread(why) => return Err(unread(row, &why)),
            Came::There(_) | Came::Nowhere => {}
        }
    }
    // The caches are walked against once more, so no entry is read from
    // one a row was led into since the walk above; such a row is said
    // as under the cache it is (`always.contains` below).
    let folders: Vec<&PathBuf> = written.always.iter().chain(&written.asked).collect();
    let mut places = Vec::new();
    for row in rows {
        match came(&named(row), &folders) {
            Came::There(over) => {
                let holds = |tree: &PathBuf| is_folder(&over) && tree.starts_with(&over);
                if written.tree.as_ref().is_some_and(holds) {
                    return Err(holds_its_tree(row));
                }
                places.push((row, Some(over)));
            }
            Came::Nowhere => places.push((row, None)),
            Came::Moved(folder) if written.always.contains(&folder) => {
                return Err(movable(row, &folder));
            }
            Came::Moved(folder) => return Err(in_its_tree(row, &folder)),
            Came::Unread(why) => return Err(unread(row, &why)),
        }
    }
    Ok(places)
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
/// there is passed by too, and handed back beside the arguments for the
/// journal to say.
fn hiding(places: Vec<Place<'_>>, mut laid: Laid) -> (Vec<OsString>, Vec<String>) {
    let mut args: Vec<OsString> = Vec::new();
    let mut nowhere = Vec::new();
    for (row, place) in places {
        let Some(over) = place else {
            nowhere.push(row.clone());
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
    (args, nowhere)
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

    /// Where a command asked from `tree` writes, or, with no tree, where
    /// every command does.
    fn ground(&self, tree: Option<&Path>) -> Written {
        Written {
            // A tree that isn't there is bound nowhere, so holds no row.
            tree: tree.and_then(real),
            asked: tree.map_or_else(Vec::new, |tree| binds(&of_the_tree(tree))),
            always: binds(&caches_of(&self.home, self.overlays)),
        }
    }

    /// What each of the machine's own rows comes to for an ask made from
    /// `tree`, or why that ask is refused (`places`). A machine with no
    /// row of its own looks at nothing: judging costs a few reads of the
    /// tree's `.git` and a resolving of each folder bound, as an ask is
    /// first read, at its yes and as its command is made.
    pub(super) fn kept(&self, tree: &Path) -> Result<Vec<Place<'_>>, String> {
        if self.also_hidden.is_empty() {
            return Ok(Vec::new());
        }
        places(&self.home, &self.also_hidden, &self.ground(Some(tree)))
    }

    /// bubblewrap's arguments hiding the machine's own rows (`hiding`),
    /// the journal told of those that name nothing.
    pub(super) fn hides(&self, places: Vec<Place<'_>>, laid: Laid) -> Vec<OsString> {
        let (args, nowhere) = hiding(places, laid);
        self.says_unhidden(nowhere);
        args
    }

    /// Says in the journal which rows name nothing that is there, and so
    /// hide nothing, only as that changes: a row written for this machine
    /// alone was more likely mistyped than meant for a place yet to come,
    /// but a line at every release taught its reader to pass it by.
    fn says_unhidden(&self, nowhere: Vec<String>) {
        let mut said = self
            .unhidden
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if *said == nowhere {
            return;
        }
        if nowhere.is_empty() {
            eprintln!("<6>passwords: each of {SETTING}'s rows names something that is there again");
        } else {
            eprintln!(
                "<4>passwords: of {SETTING}'s rows, these name nothing that is there, so \
                 nothing is kept from a command by them; mend one that was mistyped: {nowhere:?}"
            );
        }
        *said = nowhere;
    }

    /// Says in the journal, once as the daemon starts, what its own rows
    /// come to: each that is no path under home, by the setting's name,
    /// since every ask is refused while one stands; what every ask made
    /// on this machine is refused for and told, where a row lies under a
    /// cache or can't be read; or the rows that name something and are
    /// hidden by, and those that name nothing, so the journal answers
    /// whether a row added is in force yet without one being mistaken
    /// for it.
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
        match places(&self.home, rows, &self.ground(None)) {
            Err(why) => eprintln!(
                "<3>passwords: every ask made on this machine is refused, and told: {why}"
            ),
            Ok(places) => {
                let (there, nowhere): (Vec<_>, Vec<_>) =
                    places.into_iter().partition(|(_, place)| place.is_some());
                let there: Vec<&String> = there.into_iter().map(|(row, _)| row).collect();
                eprintln!(
                    "<6>passwords: beside the fence's list, hiding this machine's own rows, {} \
                     of {}: {there:?}",
                    there.len(),
                    rows.len()
                );
                self.says_unhidden(nowhere.into_iter().map(|(row, _)| row.clone()).collect());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{LAYERED_CACHES, TOOL_CACHES};
    use super::{binds, caches_of, under};

    /// The rows the build's check judges too, which reads the same file
    /// (checks.nix), by their kind: `fine`, `wrong` or `cached`.
    fn judged(kind: &str) -> Vec<String> {
        let rows: serde_json::Value =
            serde_json::from_str(include_str!("../../tests/hidden-rows.json"))
                .expect("the judged rows are no JSON");
        rows[kind]
            .as_array()
            .unwrap_or_else(|| panic!("the judged rows hold no list of {kind} rows"))
            .iter()
            .map(|row| row.as_str().expect("a judged row is no text").to_owned())
            .collect()
    }

    #[test]
    fn a_row_is_a_path_under_home_here_where_the_build_says_it_is() {
        // The build growing looser than the daemon is the drift that
        // costs: the switch passes and every ask is refused.
        for row in judged("fine").iter().chain(&judged("cached")) {
            assert!(under(row), "{row:?}, a path under home, was judged none");
        }
        for row in judged("wrong") {
            assert!(!under(&row), "{row:?}, no path under home, was judged one");
        }
    }

    #[test]
    fn each_cache_a_command_is_bound_to_write_has_a_row_the_build_is_held_to_refuse() {
        // A cache bound writable here and not on the build's list would
        // pass the build and refuse every ask: its row in the file
        // fails the build's check until the build knows the cache too.
        // Read from what is bound, over a home that holds every cache
        // named here, the layered ones too, with layers and without:
        // read from the names, a cache bound by another road than
        // TOOL_CACHES passed (a council, 2026-12-13). A cache bound from
        // a name this home doesn't hold is seen by nothing still.
        let home = std::env::temp_dir().join(format!("passwords-own-bound-{}", std::process::id()));
        // None is there on a first run, which is no fault.
        let _ = std::fs::remove_dir_all(&home);
        let laid = [".cache/nix"]
            .iter()
            .chain(&TOOL_CACHES)
            .chain(&LAYERED_CACHES);
        for cache in laid {
            std::fs::create_dir_all(home.join(cache)).expect("a cache couldn't be laid");
        }
        let home = std::fs::canonicalize(&home).expect("the home laid isn't there");
        let cached = judged("cached");
        for overlays in [true, false] {
            let bound: Vec<String> = binds(&caches_of(&home, overlays))
                .iter()
                .map(|cache| {
                    let named = cache
                        .strip_prefix(&home)
                        .unwrap_or_else(|_| panic!("{cache:?} is bound writable outside the home"));
                    named.to_string_lossy().into_owned()
                })
                .collect();
            for cache in [".cache"].iter().chain(&TOOL_CACHES) {
                assert!(
                    bound.iter().any(|named| named == cache),
                    "the cache {cache:?} isn't bound writable, of {bound:?}"
                );
            }
            for cache in &bound {
                assert!(
                    cached
                        .iter()
                        .any(|row| row.starts_with(&format!("{cache}/"))),
                    "no row the build judges lies under the cache {cache:?}, bound writable"
                );
            }
        }
        std::fs::remove_dir_all(&home).expect("the home laid couldn't be taken away");
    }
}
