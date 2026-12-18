//! The folder a sprout asked for no repository begins in, made by the
//! node it lands on.
//!
//! The person, 10 December 2026: "it is possible that I will something
//! need to sprout something with no repo associated with it". Such a
//! sprout names no folder any machine has: it names one of its own, by
//! its id, beside mycelium's state in the home of the account its
//! session runs as ([`crate::sprout::own_folder`]), never within the
//! records this node trusts, and goes where placement chooses. So the
//! node it lands on makes that folder before the start's holder stands
//! in it, and everything after reads a start in a folder that is
//! there.
//!
//! What it makes it builds itself, from the id alone, under that one
//! root: no path a start says is made. Each part of the way below home
//! is made closed to every other account where it isn't there, and
//! entered only where it is a folder, no link, and this account's own,
//! each by the folder before it and never by its path, so nothing on
//! the way can be put in another's place between the look and the
//! make.
//!
//! A machine whose launcher runs a start as another account, as an agents'
//! machine does, has a home this node's account can't write, and its
//! launcher begins each session with no tree in that home whatever folder
//! it names. There this node makes nothing. Where the machine declares the
//! program that makes a sprout's own folder
//! ([`crate::declared::Trees::own`]), the launcher of a start held
//! strict that names one runs it as that account before the command,
//! which begins in the folder made ([`super::cut::within_own`]), and
//! the start's asker is answered that folder. One within the strict
//! fence's launcher, which won't let a command write that home, is
//! begun so too, since it then begins away from home
//! ([`begins_where`]). Where the machine declares none, a start
//! within that launcher is refused, having nowhere but that home to
//! begin, and any other begins in that home, as its sessions with no
//! tree do. Where the program fails, prints no whole path or prints
//! a folder that can't be entered, the start begins in that home
//! too; of a program that so fails only the session's error output
//! says so, the asker having been answered before it ran. Any other
//! machine that can't make the folder refuses the start, saying why:
//! begun in the person's home, a session's fence would open all of
//! it.
//!
//! A start whose zone is the word that asks for no repository, alone
//! and in any case, is begun as one that carries no zone
//! ([`asked_as`]): a node that takes the word for a zone's name hands
//! it to its machine's cut, so the node a start lands on reads it
//! whatever its asker's node made of it. A zone whose path only ends
//! in the word is a zone still.
//!
//! Nothing takes the folder away when its session ends.

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

use super::enters::CANT_BEGIN_IN;
use crate::hold::start::{self, Needs};
use crate::wire::Start;

/// What a machine answers a start whose own folder it can't make,
/// after its name, [`CANT_BEGIN_IN`] and the folder, and before why.
pub(super) const UNMADE: &str = ", which it makes for work with no repository: ";

/// Whether `zone` is the word that asks for no repository
/// ([`crate::sprout::NONE`]) alone, in any case: no zone a tree is cut
/// for. A zone whose path only ends in the word is a zone still; one
/// so named at its checkout's top can't be asked for.
pub(super) fn is_the_word(zone: Option<&Path>) -> bool {
    let word = zone.and_then(Path::to_str);
    word.is_some_and(|word| word.eq_ignore_ascii_case(crate::sprout::NONE))
}

/// `asked` as this node begins it: one whose zone is the word for no
/// repository ([`is_the_word`]) carries no zone, so no tree is cut for
/// it, whatever build its asker's node is; and a `strict` one that
/// names no folder besides names a sprout's own, by an id made here,
/// so it begins as a start asked for no repository does ([`named`]).
/// Handed to a machine's cut as a zone, the word would be looked for
/// as one so named, for minutes, before its asker heard anything. Any
/// other start is as it was asked.
pub(super) fn asked_as(mut asked: Start) -> Start {
    if is_the_word(asked.zone.as_deref()) {
        asked.zone = None;
        if asked.strict && asked.folder.is_none() {
            asked.folder = Some(crate::sprout::own_folder(&crate::sprout::sprout_id()));
        }
    }
    asked
}

/// The folder a start `asked` to begin in `folder` names for
/// [`crate::hold::start::begins_strictly`], on `machine`, whose
/// sessions' home is `home`: as asked, but for a `strict` start naming
/// a sprout's own folder ([`crate::sprout::own_id`]). That one is made
/// first ([`made`]), and named as asked; or, where a launcher runs the
/// start as the account `runs_as`, another than this node's, and the
/// folder isn't there, none is named, so it begins in that account's
/// home.
///
/// # Errors
///
/// Where the folder can't be made and the start runs as this node's
/// own account: the machine, the folder, and what stopped it.
pub(super) fn named<'a>(
    folder: Option<&'a Path>,
    strict: bool,
    (home, runs_as): (&Path, Option<u32>),
    machine: &str,
) -> Result<Option<&'a Path>, String> {
    let Some((asked, id)) = folder
        .filter(|_| strict)
        .and_then(|asked| Some((asked, crate::sprout::own_id(asked)?)))
    else {
        return Ok(folder);
    };
    let own = rustix::process::geteuid().as_raw();
    if runs_as.is_some_and(|theirs| theirs != own) {
        return Ok(Some(asked).filter(|asked| home.join(asked).is_dir()));
    }
    made(id, home).map(|()| Some(asked)).map_err(|why| {
        format!(
            "{machine}{CANT_BEGIN_IN}{}{UNMADE}{why}",
            home.join(asked).display()
        )
    })
}

/// Where a start that `needs` so of the folder it begins in begins
/// on `machine`, whose sessions' home is `home`, naming `begins`
/// ([`named`]), as [`start::begins_strictly`] answers it. One that
/// must begin away from home, as within the strict fence's launcher,
/// and `begins` in none this machine has needs nothing where that
/// launcher makes the folder it names before its command (`own`,
/// [`super::cut::within_own`]) and `cuts` it no tree: it begins in
/// the folder made, never at home, though the folder isn't there to
/// name until that launcher runs. Any other needs what it did.
///
/// # Errors
///
/// As [`start::begins_strictly`] refuses a start: one needing its
/// folder that names one `machine` hasn't, and one needing to begin
/// away from home that would begin there.
pub(super) fn begins_where(
    begins: Option<&Path>,
    needs: Needs,
    (own, cuts): (Option<&Path>, bool),
    (home, machine): (&Path, &str),
) -> Result<PathBuf, String> {
    let needs = match needs {
        Needs::AwayFromHome if begins.is_none() && own.is_some() && !cuts => Needs::Nothing,
        needs => needs,
    };
    start::begins_strictly(begins, needs, home, machine)
}

/// Makes the own folder of the sprout `id` under `home` where it isn't
/// there, each part of the way from home down made closed to other
/// accounts and entered only as a folder of this account's own.
///
/// # Errors
///
/// Where home can't be opened, or a part of the way can't be made, is
/// a link or no folder, or is another account's: which, and why.
fn made(id: &str, home: &Path) -> Result<(), String> {
    let own = rustix::process::geteuid().as_raw();
    let said = |error: Errno| io::Error::from(error).to_string();
    let mut at = home.to_owned();
    let entered = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let mut opened = rustix::fs::open(home, entered, Mode::empty())
        .map(fs::File::from)
        .map_err(|error| format!("{} can't be opened: {}", at.display(), said(error)))?;
    let whose = |folder: &fs::File, at: &Path| match folder.metadata() {
        Ok(found) if found.uid() == own => Ok(()),
        Ok(found) => Err(format!(
            "{} is account {}'s, and this node, account {own}, makes its folders only \
             within its own",
            at.display(),
            found.uid()
        )),
        Err(error) => Err(format!("{} can't be looked at: {error}", at.display())),
    };
    whose(&opened, &at)?;
    let way = crate::sprout::own_folder(id);
    for part in &way {
        at.push(part);
        match rustix::fs::mkdirat(&opened, part, Mode::from_raw_mode(0o700)) {
            Ok(()) | Err(Errno::EXIST) => {}
            Err(error) => {
                return Err(format!("{} can't be made: {}", at.display(), said(error)));
            }
        }
        let next = rustix::fs::openat(&opened, part, entered | OFlags::NOFOLLOW, Mode::empty())
            .map(fs::File::from)
            .map_err(|error| match fs::symlink_metadata(&at) {
                Ok(found) if found.file_type().is_symlink() => {
                    format!(
                        "{} is a link, and nothing is made through one",
                        at.display()
                    )
                }
                Ok(found) if !found.is_dir() => format!("{} is no folder", at.display()),
                _ => format!("{} can't be entered: {}", at.display(), said(error)),
            })?;
        whose(&next, &at)?;
        opened = next;
    }
    Ok(())
}
