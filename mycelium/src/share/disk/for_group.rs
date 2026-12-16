//! What a file gives the group of the folder it lands in.
//!
//! The mode another machine says of a file is of its own accounts.
//! On a worker machine the node lays the file and the sessions that
//! write it are another account, of the folder's group: laid at
//! home's mode they read it and can't write it where it stands. So
//! in a folder that gives its group write and passes its group on
//! to what is made in it, a file is laid giving that group what its
//! mode gives its owner.
//!
//! A file crosses again only as it changes, so one an older build
//! laid would stay its owner's alone to write until then. A node
//! gives it the same where it stands as a link first says its
//! quest ([`Quest::give_group`]): a change of mode alone, with no
//! byte written and no time of writing moved, so nothing crosses
//! for it. A folder that is a link, or lies under one, gives
//! nothing: a link may lead anywhere on this machine, and nothing
//! that crosses is read or written through one
//! ([`Quest::unlinked`]). A named folder of the scratch that is a
//! link shares nothing under it with no file to say why, so the
//! log is told of it ([`Walked::links_said`]). A file that
//! lacks it and is left as it was is one those
//! sessions still can't write, so what the walk found is said whole
//! ([`Walked::said`]): how many it gave, how many it left and why.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

use super::Quest;

/// The bits of a folder's mode that say its group writes in it and
/// that what is made in it is that group's too.
const GROUP_WORKS: u32 = 0o2020;

/// The mode a file sent at `mode` is laid at in `folder`
/// ([`laid_in`]), by one stat of the folder a file laid.
pub(super) fn for_its_group(folder: &Path, mode: u32) -> u32 {
    laid_in(stands_at(folder), mode)
}

/// The mode `folder` stands at: no bit of it where it can't be read,
/// so such a folder gives its group nothing.
fn stands_at(folder: &Path) -> u32 {
    fs::metadata(folder).map_or(0, |held| held.permissions().mode())
}

/// The mode `folder` stands at, the folder of a file whose path
/// within its quest holds `names` names, where neither it nor any
/// folder over it up to the quest's own is a link: no bit of it
/// where one is, or where one can't be read by its name, so such
/// a folder gives its group nothing.
fn stands_unlinked(folder: &Path, names: usize) -> u32 {
    let plain = |at: &Path| fs::symlink_metadata(at).is_ok_and(|held| held.is_dir());
    if folder.ancestors().take(names.saturating_sub(1)).all(plain) {
        stands_at(folder)
    } else {
        0
    }
}

/// The most named folders the log is remembered as told are links;
/// past it they are forgotten, and one may be said again.
const LINKS_TOLD_MOST: usize = 1_024;

/// The named folders the log was told are links, each by its quest,
/// while this program runs: a link stays until a hand or a program
/// lays a folder in its place, and every link's first look meets it
/// again.
static LINKS_TOLD: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());

/// The mode a file sent at `mode` is laid at in a folder whose own
/// mode is `folder`: `mode`, with its group given what it gives its
/// owner where the folder is one its group works in.
pub(super) const fn laid_in(folder: u32, mode: u32) -> u32 {
    if worked_in(folder) {
        mode | ((mode & 0o700) >> 3)
    } else {
        mode
    }
}

/// Whether a folder whose mode is `folder` gives its group write
/// and passes its group on ([`GROUP_WORKS`]).
const fn worked_in(folder: u32) -> bool {
    folder & GROUP_WORKS == GROUP_WORKS
}

impl Quest {
    /// Gives its folder's group what its mode gives its owner to
    /// each file of this quest this machine carries that lies in a
    /// folder its group works in and lacks it, and answers what it
    /// found: how many it gave, how many it left and why. One stat
    /// a named folder of its scratch and one a folder met; a folder
    /// below the quest's own is read by its name before that, as is
    /// each folder between it and the quest's own, which a link
    /// among them makes one that gives nothing; and one a file in a
    /// folder its group works in, with one open and one stat more
    /// of a file that lacks it. A file
    /// this account may not open or change, or one with a second
    /// name, is left and counted, and is tried again the next time
    /// a link first says the quest. It holds neither the quest's
    /// lock nor its ledger: it reads and writes no byte of a file.
    /// Where a folder of the quest can't be walked it ends there,
    /// and says so with what it found until then.
    pub(in crate::share) fn give_group(&self) -> Walked {
        let mut stand: BTreeMap<PathBuf, u32> = BTreeMap::new();
        let mut found = Walked {
            links: self.linked_named(),
            ..Walked::default()
        };
        let walked = self.each_file(&mut |shared| {
            let path = self.path_of(&shared)?;
            let Some(folder) = path.parent() else {
                return Ok(());
            };
            let names = Path::new(&shared.path).components().count();
            let known = stand.get(folder).copied();
            let stands = known.unwrap_or_else(|| stands_unlinked(folder, names));
            stand.insert(folder.to_path_buf(), stands);
            if worked_in(stands) {
                found.count(gave(&path, stands));
            }
            Ok(())
        });
        found.cut = walked.err().map(|error| error.to_string());
        found
    }

    /// The folders of its scratch this quest names that are links,
    /// by name: each read by its name once.
    fn linked_named(&self) -> Vec<String> {
        let Some(scratch) = &self.scratch else {
            return Vec::new();
        };
        let linked = |folder: &&String| {
            fs::symlink_metadata(scratch.join(folder)).is_ok_and(|held| held.is_symlink())
        };
        self.folders.iter().filter(linked).cloned().collect()
    }
}

/// What a walk over a quest's files found of those an older build
/// laid ([`Quest::give_group`]).
#[derive(Debug, Default)]
pub(in crate::share) struct Walked {
    /// How many lacked what their folder's group is given and were
    /// given it.
    given: usize,
    /// How many lack it and have a second name.
    named_twice: usize,
    /// Those that lack it and couldn't be opened.
    unopened: Refused,
    /// Those that lack it and whose mode couldn't be changed.
    unchanged: Refused,
    /// Why the walk ended before its last file, where it did.
    cut: Option<String>,
    /// The named folders of the quest's scratch that are links.
    links: Vec<String>,
}

/// The files the system refused a walk, and why it refused the
/// first.
#[derive(Debug, Default)]
struct Refused {
    /// How many.
    files: usize,
    /// The first one's error, in the system's words.
    first: Option<String>,
}

impl Refused {
    /// Counts one more, refused with `error`.
    fn count(&mut self, error: &io::Error) {
        self.files += 1;
        if self.first.is_none() {
            self.first = Some(error.to_string());
        }
    }

    /// What the log is told of them, by what `this_account` could
    /// not do; none where there are none.
    fn said(&self, this_account: &str) -> Option<String> {
        let first = self.first.as_ref()?;
        let files = self.files;
        Some(format!(
            "{files} this account could not {this_account}, the first because: {first}"
        ))
    }
}

impl Walked {
    /// What the log is told of each named folder of quest `id`'s
    /// scratch that is a link, a line a folder, ending on the way
    /// to mend it; none of a folder it was told of while this
    /// program runs ([`LINKS_TOLD`]).
    pub(in crate::share) fn links_said(&self, id: &str) -> Vec<String> {
        let mut told = LINKS_TOLD.lock().unwrap_or_else(PoisonError::into_inner);
        if told.len() >= LINKS_TOLD_MOST {
            told.clear();
        }
        let untold = |dir: &&String| told.insert((id.to_owned(), (*dir).clone()));
        let said = |dir: &String| {
            format!(
                "{id}'s scratch folder {dir} is a link, so nothing under it is shared or \
                 given to its group; lay it as a folder"
            )
        };
        self.links.iter().filter(untold).map(said).collect()
    }

    /// Counts what became of one file.
    fn count(&mut self, gave: Gave) {
        match gave {
            Gave::Given => self.given += 1,
            Gave::Whole => {}
            Gave::NamedTwice => self.named_twice += 1,
            Gave::Unopened(error) => self.unopened.count(&error),
            Gave::Unchanged(error) => self.unchanged.count(&error),
        }
    }

    /// What the log is told of quest `id`: on how many files its
    /// folder's group was given what the owner has, how many that
    /// lack it were left as they were and why, and that the walk
    /// ended early where it did. None where no file was given, none
    /// was left and the walk reached its end: a walk that found
    /// nothing to do has nothing a reader acts on.
    pub(in crate::share) fn said(&self, id: &str) -> Option<String> {
        let left = self.named_twice + self.unopened.files + self.unchanged.files;
        if self.given == 0 && left == 0 && self.cut.is_none() {
            return None;
        }
        let twice = self.named_twice;
        let named = (twice > 0).then(|| format!("{twice} with a second name"));
        let why = [
            named,
            self.unopened.said("open"),
            self.unchanged.said("change"),
        ];
        let why: Vec<String> = why.into_iter().flatten().collect();
        let left = if left > 0 {
            format!(
                ", and {left} that lack it are left as they were: {}; each is tried again \
                 the next time a link first says the quest",
                why.join("; ")
            )
        } else {
            String::new()
        };
        let cut = self.cut.as_ref().map_or_else(String::new, |error| {
            format!("; the walk of its files ended early, so more may lack it: {error}")
        });
        let given = self.given;
        Some(format!(
            "{id}: the folder's group is now given what the owner has on {given} of the \
             files laid here earlier{left}{cut}"
        ))
    }
}

/// What became of one file a walk judged.
enum Gave {
    /// It lacked what its folder's group is given and was given it.
    Given,
    /// It lacks nothing, is no plain file or is there no longer.
    Whole,
    /// It lacks it and has a second name: a mode changed by one
    /// name is changed under every other, wherever those are.
    NamedTwice,
    /// It lacks it and couldn't be opened.
    Unopened(io::Error),
    /// It lacks it and its mode couldn't be changed.
    Unchanged(io::Error),
}

/// Every bit of a file's mode a change of it sets: who may read,
/// write and run it, and the three bits above those.
const SET_WHOLE: u32 = 0o7777;

/// The mode a plain file `held` so would stand at, given what it
/// lacks in a folder whose mode is `folder`: its own, every bit of
/// it, with its group's gained, so the change takes no bit away.
/// None where it lacks nothing or is no plain file.
fn lacked(held: &fs::Metadata, folder: u32) -> Option<u32> {
    let mode = held.permissions().mode() & SET_WHOLE;
    let wanted = laid_in(folder, mode);
    (held.is_file() && wanted != mode).then_some(wanted)
}

/// Gives the file at `path`, in a folder whose mode is `folder`,
/// what its group is given there where it lacks it, and answers
/// what became of it. It is judged first by its name, never
/// through a link, so a file that lacks nothing is not opened;
/// then opened, never through a link, and what was opened is what
/// is judged again and changed, so a link put in a file's place
/// meanwhile gives nothing to what it points at.
fn gave(path: &Path, folder: u32) -> Gave {
    match fs::symlink_metadata(path) {
        Ok(held) if lacked(&held, folder).is_some() => {}
        Ok(_) => return Gave::Whole,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Gave::Whole,
        Err(error) => return Gave::Unopened(error),
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(opened) => fs::File::from(opened),
        // Gone, or a link put in its place, since it was judged.
        Err(error) if [Errno::NOENT, Errno::LOOP].contains(&error) => return Gave::Whole,
        Err(error) => return Gave::Unopened(error.into()),
    };
    let held = match file.metadata() {
        Ok(held) => held,
        Err(error) => return Gave::Unopened(error),
    };
    let Some(wanted) = lacked(&held, folder) else {
        return Gave::Whole;
    };
    if held.nlink() != 1 {
        return Gave::NamedTwice;
    }
    match file.set_permissions(fs::Permissions::from_mode(wanted)) {
        Ok(()) => Gave::Given,
        Err(error) => Gave::Unchanged(error),
    }
}

#[cfg(test)]
mod tests {
    mod judged;
    mod linked;
    mod unlinked;
}
