//! What `mycelium holder` is told of the words each start of its
//! program runs within, and the words it makes of them; the folder
//! it is told to stand in; and the command it is handed whole.

use std::io::{self, Write as _};
use std::path::Path;

use mycelium::hold::hands;
use mycelium::hold::launcher::Follows;
use mycelium::hold::start::login_shell;

/// The words a held program starts inside: a login shell, for a hold a
/// node starts, or none for a hold from a terminal, which has the
/// person's environment already. A node's names its realm's `kit`. Each
/// runs `within` its fence's launcher first, where it names one, so the
/// login shell's profile runs inside the fence too, as a run's does.
pub(super) fn held_through(
    within: &[String],
    login: bool,
    realm: &str,
    kit: Option<&Path>,
) -> Vec<String> {
    let mut through = within.to_vec();
    if login {
        through.extend(login_shell(realm, kit));
    }
    through
}

/// Stands this holder in `folder`, so its program begins in the folder
/// it enters now rather than finding it again by name, once the kernel
/// says it is the folder as named: a folder judged whole, with no link in
/// it, that a link took the place of since leads elsewhere, and is
/// refused.
pub(super) fn enter_exactly(folder: &Path) -> io::Result<()> {
    std::env::set_current_dir(folder)?;
    let entered = std::env::current_dir()?;
    if entered != folder {
        return Err(io::Error::other(format!(
            "{} isn't where it was judged to be, as it leads to {} now, so nothing starts there",
            folder.display(),
            entered.display()
        )));
    }
    Ok(())
}

/// The command this holder holds: `shown`, the words its arguments
/// show, or, where it is `handed` the whole, what its standard input
/// hands it ([`hands::whole`]). That input is read to its end and
/// then left for nothing, so no program started here reads a pipe.
/// One that isn't the whole of what is shown is said to whoever
/// started this holder, on the line they wait on, and nothing is
/// held.
pub(super) fn held_whole(handed: bool, shown: Vec<String>) -> io::Result<Vec<String>> {
    if !handed {
        return Ok(shown);
    }
    let whole = hands::whole(&shown, io::stdin().lock());
    rustix::stdio::dup2_stdin(std::fs::File::open("/dev/null")?)?;
    if let Err(error) = &whole {
        let _ = writeln!(io::stdout(), "{error}");
    }
    whole
}

/// A fence's launcher, as the words a held program starts within.
#[derive(Debug, Clone)]
pub(super) struct Within(pub(super) Vec<String>);

/// The launcher `said` names, a JSON list of its words, the first a
/// program.
pub(super) fn within(said: &str) -> Result<Within, String> {
    let words: Vec<String> = serde_json::from_str(said)
        .map_err(|error| format!("{said:?} is no JSON list of words: {error}"))?;
    if words.first().is_none_or(String::is_empty) {
        return Err(format!("{said:?} names no launcher"));
    }
    Ok(Within(words))
}

/// Where a launcher is declared, as `said` says it in JSON: what the
/// node that begins a hold within one tells its holder beside the
/// launcher's words, which reads it there again as each start begins.
pub(super) fn follows(said: &str) -> Result<Follows, String> {
    serde_json::from_str(said)
        .map_err(|error| format!("{said:?} doesn't say where a launcher is declared: {error}"))
}
