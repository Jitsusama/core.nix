//! Whether the session a start's command opens is told, so its
//! start may keep a looser fence than strict.

use super::{PI, persons_pi, reopens};

/// The flags a told new session may be given, each with its value: they
/// choose its model, and nothing pi loads, reads or opens.
const TOLD_FLAGS: [&str; 3] = ["--model", "--provider", "--thinking"];

/// Whether the session `command` opens is told: it runs the person's pi
/// by its path in [`super::new_pi::PIS_FOLDERS`], reopening a session as
/// [`reopens`] reads it, which is raised to the strictest it ran in, or
/// opening a new one given only first words and [`TOLD_FLAGS`]. First
/// words are plain words to it: none begins, past any space, `@`, which
/// pi reads as a file, `/`, which it may read as a command, or `!`,
/// which it may run, and none is only spaces. Anything else isn't, so
/// its start keeps no looser fence than strict: a bare `pi`, which the
/// login finds on a path a session there may write, a shell, `env` or
/// another program, which may run pi itself, a program named pi
/// elsewhere, which an agent may have written, or pi given any other
/// flag, which may load an extension or open a session of its choosing.
/// It tells only the session pi itself opens: one a session's own
/// commands open runs within that session's fence, as all its commands
/// do.
#[must_use]
pub fn tells_what_it_opens(command: &[String]) -> bool {
    let Some((program, mut words)) = command.split_first() else {
        return false;
    };
    if !persons_pi(program) || program == PI {
        return false;
    }
    if reopens(command).is_some() {
        return true;
    }
    while let Some((word, rest)) = words.split_first() {
        words = if TOLD_FLAGS.contains(&word.as_str()) {
            match rest.split_first() {
                Some((value, after)) if !value.starts_with('-') => after,
                _ => return false,
            }
        } else if word.trim_start().is_empty()
            || word.trim_start().starts_with(['-', '@', '/', '!'])
        {
            return false;
        } else {
            rest
        };
    }
    true
}
