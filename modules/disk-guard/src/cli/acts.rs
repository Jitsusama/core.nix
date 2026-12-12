//! The commands that change what the account's guard does: keeping a
//! folder for a reason and letting it go, clearing one now, thawing what
//! it froze, and asking the machine's guard what files take on the disk.
//! The launcher's disk piece runs the first four through the machine
//! daemon with `--format json`, so each answers its facts as JSON and its
//! sentence as text, and the machine daemon words the sentence itself.

use super::{Env, failed, said_path};
use crate::units::shown as size;
use serde_json::{Value, json};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_kit::{Context, Exit, Failure};

fn now() -> f64 {
    super::wall()
}

/// A path as a shell reads it back to the byte: as the kit's
/// `shell_word` gives one that is UTF-8, and one that isn't in `$'…'`,
/// which bash and zsh read, each byte that isn't plain ASCII as its
/// `\xNN`. Said by its text, a folder named in another encoding read
/// back as the folder beside it, a replacement character for the byte.
/// A UTF-8 name holding a backslash keeps the kit's word, which
/// closes its quotes around each one so fish reads it back as bash
/// does: in `$'…'`, which fish refuses, the line let go of nothing
/// there. A UTF-8 name goes in `$'…'` only when the kit won't draw
/// its word, as for two blanks together, a tab or a line break, so
/// a refused clear on such a folder said nothing to try.
/// A quote and a backslash go as their `\xNN` too: a shell with no
/// `$'…'` reads a `$` and a quoted word, and a quote written `\'`
/// closed that word there, so the rest of the folder's name ran as
/// commands. Written so, pasting the line there names a folder nobody
/// keeps and runs nothing more. A `!` goes the same way, which some
/// shells take for their history inside quotes too, and so does a
/// blank after a blank, which the kit won't draw in a line to type.
pub(crate) fn shell_path(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    if let Some(text) = path.to_str() {
        let word = terminal_kit::failure::shell_word(text);
        if terminal_kit::layout::typed(&word).is_some() {
            return word.into_owned();
        }
    }
    let digit = |nibble: u8| char::from_digit(u32::from(nibble), 16).unwrap_or('0');
    let mut word = String::from("$'");
    let mut after_blank = false;
    for byte in path.as_os_str().as_bytes() {
        let plain = match byte {
            b'\'' | b'\\' | b'!' => false,
            b' ' => !after_blank,
            byte => byte.is_ascii_graphic(),
        };
        if plain {
            word.push(char::from(*byte));
        } else {
            word.extend(['\\', 'x', digit(byte >> 4), digit(byte & 15)]);
        }
        after_blank = *byte == b' ';
    }
    word + "'"
}

/// A folder named that isn't there.
fn not_there(path: &Path, to: &str) -> Failure {
    Failure::new(
        Exit::NotFound,
        format!("{} isn't there to {to}", path.display()),
    )
}

/// Keeps a folder for a reason, and says so in the status file before it
/// ends, so whatever asked sees the holder change as it hears the answer.
pub(super) fn keep(
    env: &Env,
    path: &Path,
    reason: &str,
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let path = fs::canonicalize(path).map_err(|_| not_there(path, "keep"))?;
    fs::create_dir_all(&env.state).map_err(failed)?;
    crate::keeps::keep(&env.state, &path, reason, now()).map_err(|error| {
        Failure::new(Exit::Failed, format!("{} couldn't be kept", path.display()))
            .because(error.to_string())
    })?;
    marked(env, None)?;
    if context.format().is_json() {
        let answer = json!({
            "schema": "disk-guard.keep/1",
            "path": said_path(&path),
            "reason": reason,
        });
        return context.answer_to(out, &answer).map_err(failed);
    }
    writeln!(out, "Kept {}: {reason}.", path.display()).map_err(failed)
}

/// Lets go of a keep, saying whether there was one.
pub(super) fn unkeep(
    env: &Env,
    path: &Path,
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    // A kept folder may have gone since, and its keep with it.
    let path = fs::canonicalize(path)
        .or_else(|_| std::path::absolute(path))
        .map_err(failed)?;
    let was = crate::keeps::unkeep(&env.state, &path).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("{} couldn't be let go", path.display()),
        )
        .because(error.to_string())
    })?;
    marked(env, None)?;
    if context.format().is_json() {
        let answer = json!({
            "schema": "disk-guard.unkeep/1",
            "path": said_path(&path),
            "was_kept": was,
        });
        return context.answer_to(out, &answer).map_err(failed);
    }
    if was {
        writeln!(out, "No longer kept: {}.", path.display()).map_err(failed)
    } else {
        writeln!(out, "{} wasn't kept.", path.display()).map_err(failed)
    }
}

/// Asks the account's guard to clear what it would take of a folder now,
/// and says so in the status file before it ends. A kept folder is
/// refused here, though the guard would take nothing kept anyway, since
/// asking to clear what Joel keeps is a slip worth saying.
pub(super) fn clear(
    env: &Env,
    path: &Path,
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let path = fs::canonicalize(path).map_err(|_| not_there(path, "clear"))?;
    let keeps = crate::keeps::load(&env.state).map_err(|error| {
        Failure::new(Exit::Failed, "the keeps can't be read").because(error.to_string())
    })?;
    // The folder kept may hold this one, and it's that keep to let go.
    if let Some((kept, keep)) = crate::keeps::kept_over(&keeps, &path) {
        return Err(
            Failure::new(Exit::Failed, format!("{} stays", path.display()))
                .because(format!("you keep it: {}", keep.reason))
                .try_this(format!("disk-guard keeps {} remove", shell_path(kept))),
        );
    }
    crate::clears::ask(&env.state, &path, now()).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("clearing {} couldn't be asked", path.display()),
        )
        .because(error.to_string())
    })?;
    marked(env, Some(&path))?;
    if context.format().is_json() {
        let answer = json!({"schema": "disk-guard.clear/1", "path": said_path(&path)});
        return context.answer_to(out, &answer).map_err(failed);
    }
    writeln!(
        out,
        "Clearing {}; the guard starts on its next step.",
        path.display()
    )
    .map_err(failed)
}

/// How long a footprint may take the machine's guard to walk.
const FOOTPRINT_TIMEOUT: Duration = Duration::from_mins(5);

/// Asks the machine's guard for a footprint, asking again while it says
/// another of the account's asks came a moment ago, or another footprint
/// is being walked, until the walk's time is up.
fn asked_again(
    socket: &Path,
    request: &crate::socket::Request,
) -> io::Result<crate::socket::Reply> {
    let until = std::time::Instant::now() + FOOTPRINT_TIMEOUT;
    loop {
        match crate::socket::ask(socket, request, FOOTPRINT_TIMEOUT) {
            Err(error) if std::time::Instant::now() < until => {
                let why = error.to_string();
                if why == crate::socket::TOO_SOON {
                    std::thread::sleep(crate::socket::ASK_EVERY);
                } else if why == crate::socket::WALKING {
                    std::thread::sleep(Duration::from_secs(1));
                } else {
                    return Err(error);
                }
            }
            answered => return answered,
        }
    }
}

/// Says what the files under each of `paths` take on the disk, as the
/// machine's guard reads it, beside what they hold once read. Every path
/// is said, and the run fails after if one's footprint couldn't be read.
pub(super) fn footprint(
    env: &Env,
    paths: &[PathBuf],
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    let paths: Vec<PathBuf> = paths
        .iter()
        .map(|path| fs::canonicalize(path).unwrap_or_else(|_| path.clone()))
        .collect();
    let request = crate::socket::Request::Footprint {
        paths: paths.clone(),
    };
    let asked = |error: io::Error| {
        let exit = if matches!(
            error.kind(),
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
        ) {
            Exit::Unavailable
        } else {
            Exit::Failed
        };
        Failure::new(exit, "the machine's guard couldn't be asked")
            .because(error.to_string())
            .try_this("systemctl status disk-guard")
    };
    let found = match asked_again(&env.system_socket, &request).map_err(asked)? {
        crate::socket::Reply::Footprints(found) if found.len() == paths.len() => found,
        other => {
            return Err(
                Failure::new(Exit::Failed, "the machine's guard answered something else")
                    .because(format!("{other:?}")),
            );
        }
    };
    let mut unread = 0;
    let mut said = Vec::new();
    for (path, disk) in paths.iter().zip(found) {
        let files = crate::footprint::files(path);
        if disk.is_none() {
            unread += 1;
        }
        said.push(json!({
            "path": said_path(path),
            "disk_bytes": disk,
            "files_bytes": files,
        }));
        if context.format().is_json() {
            continue;
        }
        let files = size(files);
        if let Some(disk) = disk {
            writeln!(
                out,
                "{}: {} on the disk, for {files} of files.",
                path.display(),
                size(disk)
            )
        } else {
            writeln!(
                out,
                "{}: {files} of files; what they take on the disk can't be read \
                 (not yours, not on Btrfs, or gone).",
                path.display()
            )
        }
        .map_err(failed)?;
    }
    if context.format().is_json() {
        let answer = json!({"schema": "disk-guard.footprint/1", "paths": said});
        context.answer_to(out, &answer).map_err(failed)?;
    }
    if unread > 0 {
        return Err(Failure::new(
            Exit::Failed,
            format!("{unread} of the footprints couldn't be read"),
        ));
    }
    Ok(())
}

/// Marks the status file's holders with the keeps as they are now and
/// with each clear asked since the guard wrote the file, leaving what
/// the file says of a folder asked before it: the guard marks each
/// status it writes with the asks it knows it made, which the command
/// can't tell from their files (`holders::mark_beside`). A clear's
/// own folder, `asked`, is one asked since whatever the times say:
/// its ask is dated before its file is saved, so a status the guard
/// wrote inside that save is later than the ask and holds no word of
/// it, as one is after a clock set back, and the command ended
/// saying it clears a folder its status said it didn't.
fn marked(env: &Env, asked: Option<&Path>) -> Result<(), Failure> {
    let refused = |error: io::Error| {
        Failure::new(Exit::Failed, "the status couldn't be marked").because(error.to_string())
    };
    let Some(mut status) = crate::state::load::<Value>(&env.status).map_err(refused)? else {
        return Ok(());
    };
    let Ok(mut holders) =
        serde_json::from_value::<Vec<crate::holders::Holder>>(status["holders"].clone())
    else {
        return Ok(());
    };
    let keeps = crate::keeps::load(&env.state).map_err(refused)?;
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let written = status["heartbeat"].as_f64();
    let (mut since, before) = crate::clears::clearing_around(&env.state, written);
    since.extend(asked.map(Path::to_owned));
    crate::holders::mark_beside(&mut holders, &keeps, (&since, &before), home.as_deref());
    status["holders"] =
        serde_json::to_value(holders).map_err(|error| refused(io::Error::other(error)))?;
    crate::state::share(&env.status, &status).map_err(refused)
}

/// What a thaw says of a scope the manager refused to thaw but calls
/// not frozen, before the refusal.
const NOT_FROZEN: &str = "isn't frozen, though its thaw was refused";

/// What a thaw says: each unit thawed, and each the manager refused but
/// calls not frozen with its refusal, or that nothing was frozen.
fn thawed(
    thawed: &[String],
    not_frozen: &[(String, String)],
    context: &Context,
    out: &mut dyn Write,
) -> Result<(), Failure> {
    if context.format().is_json() {
        let not_frozen: Vec<Value> = not_frozen
            .iter()
            .map(|(unit, refusal)| json!({"unit": unit, "refusal": refusal}))
            .collect();
        let answer =
            json!({"schema": "disk-guard.thaw/1", "thawed": thawed, "not_frozen": not_frozen});
        return context.answer_to(out, &answer).map_err(failed);
    }
    if thawed.is_empty() && not_frozen.is_empty() {
        writeln!(out, "Nothing is frozen.").map_err(failed)?;
    }
    said(thawed, not_frozen, out).map_err(failed)
}

/// Says on `out` each unit thawed, then each the manager refused but
/// calls not frozen, with its refusal.
fn said(thawed: &[String], not_frozen: &[(String, String)], out: &mut dyn Write) -> io::Result<()> {
    for unit in thawed {
        writeln!(out, "Thawed {unit}.")?;
    }
    // A refusal is the manager's words, so it's held to one line, as a
    // failure's why is.
    for (unit, refusal) in not_frozen {
        let refusal = terminal_kit::layout::one_line(refusal);
        writeln!(out, "{unit} {NOT_FROZEN}: {refusal}")?;
    }
    Ok(())
}

/// Thaws whatever the account's guard froze, through the account's own
/// service manager. The guard sees it thawed and never freezes it again.
#[cfg(target_os = "linux")]
pub(super) fn thaw(
    context: &Context,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Failure> {
    thaw_over(crate::dial::session_bus, context, out, err)
}

/// Thaws as `thaw` does, over the session bus `dial` connects to, saying
/// its wait on `err`: a test's way in, as `thaw` dials the account's own.
#[cfg(target_os = "linux")]
pub fn thaw_over(
    dial: impl Fn() -> zbus::Result<zbus::blocking::Connection> + Send + Sync + 'static,
    context: &Context,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), Failure> {
    let unasked = |why: String| {
        Failure::new(Exit::Unavailable, "the service manager couldn't be asked").because(why)
    };
    // Said on stderr, since a slow bus may take seconds to answer, but
    // for JSON: the launcher reads the whole of its stderr as the error.
    let waiting = if context.format().is_json() {
        None
    } else {
        let words = "asking the service manager to thaw";
        terminal_kit::Wait::begin(&mut *err, &context.err, context.err_room, words).ok()
    };
    // Dialled a few patiences at most, so a bus that never answers fails
    // the command rather than holding it.
    let thawing = crate::freezer::thaw_by(dial);
    // The wait's end says what came of it, and the failure after it why.
    // A failure claims nothing of the units the end doesn't know.
    if let Some(waiting) = waiting {
        let _ = match &thawing {
            Ok(thawing) if thawing.unanswered.is_some() => waiting.failed("the thaw failed"),
            Ok(thawing) if thawing.unthawed.is_empty() => waiting.done("asked the service manager"),
            Ok(_) => waiting.failed("not every scope was thawed"),
            Err(_) => waiting.failed("the thaw failed"),
        };
    }
    let thawing = thawing.map_err(unasked)?;
    if let Some(silence) = &thawing.unanswered {
        // What the manager answered before its silence is said with it,
        // as a retry that meets the same silence would never show it, and
        // so are the scopes it left unasked, each of which may be frozen.
        // The silence may be of a moment, so it suggests the thaw again.
        let mut why = vec![silence.clone()];
        why.extend(answered(&thawing));
        if !thawing.unasked.is_empty() {
            let unasked = thawing.unasked.join(", ");
            why.push(format!("not asked {unasked}"));
        }
        let what = "the service manager stopped answering";
        let failure = Failure::new(Exit::Unavailable, what).because(why.join("; "));
        return Err(failure.try_this("disk-guard thaw"));
    }
    if thawing.unthawed.is_empty() {
        return thawed(&thawing.thawed, &thawing.not_frozen, context, out);
    }
    // The manager answered every ask, so what it did is said, but as a
    // courtesy: the failure names it too, and a write's own error, on a
    // full disk or a closed pipe, mustn't take the refusals' place.
    if !context.format().is_json() {
        let _ = said(&thawing.thawed, &thawing.not_frozen, out);
    }
    Err(unthawed(&thawing))
}

/// What the manager answered of a thaw, for a failure's why: each scope
/// it refused and may still have frozen, with its refusal, each it
/// refused but calls not frozen, and those it thawed.
#[cfg(target_os = "linux")]
fn answered(thawing: &crate::freezer::Thawing) -> Vec<String> {
    let refused = thawing.unthawed.iter();
    let refused = refused.map(|(unit, error)| format!("{unit}: {error}"));
    let not_frozen = thawing.not_frozen.iter();
    let not_frozen = not_frozen.map(|(unit, error)| format!("{unit} {NOT_FROZEN}: {error}"));
    let mut why: Vec<String> = refused.chain(not_frozen).collect();
    if !thawing.thawed.is_empty() {
        why.push(format!("thawed {}", thawing.thawed.join(", ")));
    }
    why
}

/// The failure of a thaw the manager answered but refused for a scope
/// it may still have frozen: how many of every scope asked, one refused
/// but not frozen among them, as the why names each, and what it
/// answered. A refusal may be of a moment, as one asked while a freeze
/// is under way, so it suggests the thaw again.
#[cfg(target_os = "linux")]
fn unthawed(thawing: &crate::freezer::Thawing) -> Failure {
    let missed = thawing.unthawed.len();
    let of = missed + thawing.thawed.len() + thawing.not_frozen.len();
    let what = if of == 1 {
        "the scope wasn't thawed".to_owned()
    } else {
        format!("{missed} of {of} scopes not thawed")
    };
    Failure::new(Exit::Failed, what)
        .because(answered(thawing).join("; "))
        .try_this("disk-guard thaw")
}

/// A Mac's guard freezes nothing, so nothing is frozen.
#[cfg(not(target_os = "linux"))]
pub(super) fn thaw(
    context: &Context,
    out: &mut dyn Write,
    _err: &mut dyn Write,
) -> Result<(), Failure> {
    thawed(&[], &[], context, out)
}
