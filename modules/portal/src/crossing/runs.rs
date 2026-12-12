//! One run of the node's own command, and what it came to: what
//! it printed where it ended well, and otherwise why not, in words
//! the line under the bar can show.

use std::process::{Command, Output};
use std::time::Duration;

use terminal_kit::layout::one_line;

use super::{AGAIN, UNMENDED};
use crate::shell::{self, Unanswered};

/// The node's own command, as Joel's machines have it on their path.
const MYCELIUM: &str = "mycelium";

/// The most read of what one run says: a name, or a sum.
pub(super) const SAYS: usize = 64 * 1024;

/// Why a run gave nothing.
#[derive(Debug, PartialEq, Eq)]
pub enum Unrun {
    /// It hadn't ended in the time it had.
    Late,
    /// It gave no word of its own to pass on, and why in this
    /// program's, ended as a why is: the node's command couldn't be
    /// run here, or its run ended badly and said nothing.
    Here(String),
    /// It ended badly, and what it said of why, on one line:
    /// another's words, the node's or the far shell's.
    Said(String),
}

/// What runs the node's command with the words after its name,
/// given so long, and gives what it printed.
pub type Runs = Box<dyn Fn(&[String], Duration) -> Result<String, Unrun> + Send + Sync>;

/// Runs the node's own command.
///
/// # Errors
///
/// Why it printed nothing to read: it couldn't be run, hadn't ended
/// `within` its time, or ended badly.
pub fn ran(words: &[String], within: Duration) -> Result<String, Unrun> {
    let mut node = Command::new(MYCELIUM);
    node.args(words);
    said(shell::bounded(node, within, SAYS))
}

/// What a run printed where it ended well, and why not otherwise:
/// the first line it said of why, as the line may show it.
pub(super) fn said(ended: Result<Output, Unanswered>) -> Result<String, Unrun> {
    let ended = match ended {
        Ok(ended) => ended,
        Err(Unanswered::Late) => return Err(Unrun::Late),
        Err(Unanswered::Unrun(why)) => {
            let why = format!("{MYCELIUM} couldn't be run: {why}; {UNMENDED}");
            return Err(Unrun::Here(why));
        }
    };
    if ended.status.success() {
        return Ok(String::from_utf8_lossy(&ended.stdout).into_owned());
    }
    let erred = String::from_utf8_lossy(&ended.stderr);
    let lines = erred.lines().map(|line| one_line(line).trim().to_owned());
    let why = lines.into_iter().find(|line| !line.is_empty());
    // A run that said nothing may have ended for a reason that is
    // gone by the next, so the key is named rather than given up on.
    Err(why.map_or_else(
        || {
            let code = ended.status.code();
            Unrun::Here(code.map_or_else(
                || format!("its run was ended by a signal; {AGAIN}"),
                |code| format!("its run ended with {code} and said nothing of why; {AGAIN}"),
            ))
        },
        Unrun::Said,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOON: Duration = Duration::from_secs(60);

    #[test]
    fn a_run_that_ends_badly_says_its_first_line_of_why_on_one_line() {
        let run = |script: &str, within: Duration| {
            let mut shell = Command::new("sh");
            shell.args(["-c", script]);
            said(shell::bounded(shell, within, SAYS))
        };
        assert_eq!(run("echo one; echo two", SOON), Ok("one\ntwo\n".to_owned()));
        let why = run(
            "echo; printf 'no \\033[31mroom\\tleft\\nmore\\n' >&2; exit 3",
            SOON,
        );
        assert_eq!(why, Err(Unrun::Said("no [31mroom left".to_owned())));
        // One that said nothing is worded here, and names the key.
        let silent = "its run ended with 3 and said nothing of why; Ctrl+V sends it again";
        assert_eq!(run("exit 3", SOON), Err(Unrun::Here(silent.to_owned())));
        let signalled = "its run was ended by a signal; Ctrl+V sends it again";
        assert_eq!(
            run("kill -9 $$", SOON),
            Err(Unrun::Here(signalled.to_owned()))
        );
        let late = run("sleep 30", Duration::from_millis(100));
        assert_eq!(late, Err(Unrun::Late));
        let mut none = Command::new("/nowhere/mycelium");
        none.arg("run");
        let unrun = said(shell::bounded(none, SOON, SAYS)).expect_err("it ran");
        assert!(
            matches!(&unrun, Unrun::Here(why) if why.starts_with("mycelium couldn't be run: ")
                && why.ends_with("; nothing you do here mends it")),
            "{unrun:?}"
        );
    }
}
