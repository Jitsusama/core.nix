//! The commands a held session may start again by, and the files that
//! name them beside its hold's record: the one its program names as it
//! parks, the one anyone else names for it, and the one its node
//! resumes it by. Its holder reads each as it starts the program again,
//! and takes each away once its record keeps the one it chose; until
//! then each says what the hold starts with next ([`starts_with`]).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::turn::{is_script, script_words};
use super::{Held, held, wake};

/// The words by which pi takes up the latest session where it runs.
const CONTINUING: [&str; 2] = ["-c", "--continue"];

/// Whether `command` takes up whichever session was latest where it
/// runs, naming none: `-c` or `--continue` among its words, whole or
/// within the script a shell runs, but for the `-c` a shell takes
/// that script by. It errs toward saying so, as of a prompt that is
/// `-c` alone, since it only keeps a hold's count from being read of
/// a session the hold may not have begun.
#[must_use]
pub fn continues(command: &[String]) -> bool {
    let continuing = |word: &str| CONTINUING.contains(&word);
    command.iter().enumerate().any(|(at, word)| {
        if is_script(command, at) {
            script_words(word, &command[at + 1..])
                .iter()
                .any(|word| continuing(word))
        } else {
            continuing(word) && !is_script(command, at + 1)
        }
    })
}

/// The file a program held as `id` in `dir` may write, as it parks, with
/// the command that takes it up again where it left off.
#[must_use]
pub fn again(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.again"))
}

/// The file a join that is the program held as `id` in `dir` keeps
/// the session it last saw in the hold it joins in, by its id, the
/// machine and that hold, or the conversation of a join by host and
/// conversation ([`crate::rejoin`]): the join ends each time
/// the last terminal on the hold goes, and the one started in its
/// place reads it here. Its holder takes it away as it starts and as
/// it ends.
#[must_use]
pub fn seat(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.seat"))
}

/// The file anyone but the program may write with the command the
/// session held as `id` in `dir` starts with when it next starts again.
/// It wins over the one the program names as it parks, since a program
/// names itself: one that runs on an old conversation would otherwise
/// write that conversation over a newer one named for it while it ran.
#[must_use]
pub fn next(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.next"))
}

/// The file the node writes with the command the session held as `id`
/// in `dir` resumes by, where the one it started with can't be run
/// twice: a fork's, whose copy is gone once its session is present. It
/// stands in for the hold's own command and no more, so the command
/// its program names as it parks wins over it, as one named for it
/// does. Named as [`next`] is, a fork's first park threw away whatever
/// its session named, a carry's join among them (7 December 2026).
#[must_use]
pub fn resume(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.resume"))
}

/// Names `command` as what the session held as `id` in `dir` starts with
/// when it starts again having named none itself, with none named for
/// it ([`resume`]), and wakes nothing. The file is written whole, under
/// another name first, so its holder never reads half of it.
///
/// # Errors
///
/// When nothing is held as `id`, `command` names no program, or the file
/// can't be written.
pub fn name_resume(dir: &Path, id: &str, command: &[String]) -> io::Result<()> {
    named_for(dir, id, command)?;
    write_named(
        &dir.join(format!(".{id}.resume")),
        &resume(dir, id),
        command,
    )
}

/// The command the hold `id` in `dir` starts with next, as its
/// holder chooses it once its program has gone: the one named for
/// it from outside ([`next`]), else the one its program named
/// ([`again`]), else the one its node resumes it by ([`resume`]),
/// else the command its record keeps; none where it has no record
/// to read. Each naming is read as its holder reads it
/// ([`standing`]) and left there, its holder's to take away, which
/// it does only once its record keeps the one it chose. So the
/// namings are read here before the record is: whoever asks which
/// session a hold starts again finds it in the one or, that gone,
/// in the other, where the kept command alone is what it last
/// started as.
#[must_use]
pub fn starts_with(dir: &Path, id: &str) -> Option<Vec<String>> {
    [next(dir, id), again(dir, id), resume(dir, id)]
        .iter()
        .find_map(|named| standing(named))
        .or_else(|| super::recorded(&dir.join(format!("{id}.json"))).map(|one| one.command))
}

/// The command the file `named` names, a JSON list of its program
/// and arguments, left where it stands and read as a record is
/// ([`super::recorded`]): without waiting, through no link and only
/// from a plain file of [`super::RECORD_MOST`] bytes at the most,
/// which is past any command a kernel starts. None where it is none
/// of those, is no list of words, or names nothing a program could
/// be started as: no command, and the last one is kept.
pub(super) fn standing(named: &Path) -> Option<Vec<String>> {
    use std::io::Read as _;
    let file = super::open_small(named).ok()?;
    let looked = file.metadata().ok()?;
    if !looked.is_file() || looked.len() > super::RECORD_MOST {
        return None;
    }
    let mut said = Vec::new();
    file.take(super::RECORD_MOST).read_to_end(&mut said).ok()?;
    let command: Vec<String> = serde_json::from_slice(&said).ok()?;
    let runs = command.first().is_some_and(|program| !program.is_empty());
    runs.then_some(command)
}

/// The hold `id` in `dir` that `command` is named for.
///
/// # Errors
///
/// When nothing is held as `id` or `command` names no program.
fn named_for(dir: &Path, id: &str, command: &[String]) -> io::Result<Held> {
    if command.first().is_none_or(String::is_empty) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a command names a program",
        ));
    }
    held(dir)
        .into_iter()
        .find(|one| one.id == id)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("nothing is held as {id}; `mycelium holds` lists what is"),
            )
        })
}

/// Writes `command` at `named`, whole: as `writing` first, beside it.
fn write_named(writing: &Path, named: &Path, command: &[String]) -> io::Result<()> {
    fs::write(
        writing,
        serde_json::to_vec(command).map_err(io::Error::other)?,
    )?;
    fs::rename(writing, named)
}

/// Names `command` as what the session held as `id` in `dir` starts with
/// when it next starts again, and wakes it if it is parked, answering
/// whether it woke it. The file is written whole, under another name
/// first, so its holder never reads half of it.
///
/// # Errors
///
/// When nothing is held as `id`, `command` names no program, or the file
/// can't be written.
pub fn name_next(dir: &Path, id: &str, command: &[String]) -> io::Result<bool> {
    let one = named_for(dir, id, command)?;
    write_named(&dir.join(format!(".{id}.next")), &next(dir, id), command)?;
    if one.parked {
        fs::write(wake(dir, id), b"{\"named\":true}\n")?;
    }
    Ok(one.parked)
}

/// What a held program is told the path of [`again`] in.
pub const AGAIN_SAID: &str = "MYCELIUM_AGAIN";

/// What a held program is told the path of its wake in.
pub const WAKE_SAID: &str = "MYCELIUM_WAKE";

/// Names `command` as what the hold of the program running this starts
/// with next, in the file its holder named it ([`AGAIN_SAID`]), as that
/// program may as it parks: written whole, under another name beside
/// it first, so its holder never reads half of it. `at_once` writes
/// its wake too ([`WAKE_SAID`]), as a program that wakes itself does,
/// so the hold starts the command when its program next exits as
/// parked rather than parking until it is woken; a wake that can't be
/// written takes the naming back, so none stands half made. False
/// where no holder named it a file, as a program in no hold is named
/// none.
///
/// # Errors
///
/// When `command` names no program or a file can't be written.
pub fn name_own(command: &[String], at_once: bool) -> io::Result<bool> {
    let named = |said: &str| std::env::var_os(said).filter(|path| !path.is_empty());
    let Some(naming) = named(AGAIN_SAID).map(PathBuf::from) else {
        return Ok(false);
    };
    if command.first().is_none_or(String::is_empty) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a command names a program",
        ));
    }
    let Some(name) = naming.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{AGAIN_SAID} names no file: {}", naming.display()),
        ));
    };
    let mut writing = std::ffi::OsString::from(".");
    writing.push(name);
    write_named(&naming.with_file_name(writing), &naming, command)?;
    if at_once {
        let woken = named(WAKE_SAID).ok_or_else(|| {
            io::Error::other(format!(
                "no {WAKE_SAID} is named here to start it at once by"
            ))
        });
        woken
            .and_then(|wake| fs::write(wake, b"{\"named\":\"own\"}\n"))
            .inspect_err(|_| {
                let _ = fs::remove_file(&naming);
            })?;
    }
    Ok(true)
}
