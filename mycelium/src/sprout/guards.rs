//! The guard a sprout's command stands behind, and each guard one is
//! known behind.

use super::{IN_HOME, LINGER};

/// What the guard says where it ends a session: that it would begin
/// in home, and both of what that comes of. A guard is told no folder,
/// so it can't tell a folder that isn't there from a launcher that
/// began the session in home whatever folder was asked, and
/// [`IN_HOME`] says the first alone. They hold nothing a shell's
/// double quotes would read.
const IN_HOME_BY_EITHER_CAUSE: &str = "mycelium sprout: this session would begin in that \
     machine's home, where no sprout may begin, so nothing was started. Either the folder asked \
     for isn't on that machine, or what starts sessions there began this one in home and not in \
     that folder. Ask again naming a folder that machine has; where it has this one, no ask \
     mends it: that is for whoever keeps that machine, so tell them.";

/// Whether `asked` is `command`, a sprout's as this build makes it,
/// behind either guard a sprout's command is known behind: the one
/// this build makes, which says [`IN_HOME_BY_EITHER_CAUSE`], or the
/// one an older build makes, which says [`IN_HOME`]. A node knows
/// both, or a sprout asked of a node of another build would be no
/// sprout to it, as this build's is none to a node that knows the
/// older guard alone. Each word for word, and no
/// shape matched: a session that could write a command a node took
/// for a sprout's would open a new pi in a fence it chose.
pub(super) fn known(asked: &[String], command: &[String], linger: u32) -> bool {
    let ([sh, flag, _, rest @ ..], [asked_sh, asked_flag, asked_guard, asked_rest @ ..]) =
        (command, asked)
    else {
        return false;
    };
    (asked_sh, asked_flag, asked_rest) == (sh, flag, rest)
        && [IN_HOME, IN_HOME_BY_EITHER_CAUSE]
            .iter()
            .any(|says| *asked_guard == saying(says, linger))
}

/// The words `command` runs once its guard lets it by, where it is
/// a shell's behind either guard a sprout's command is known behind,
/// under a sprout's own name: the guard runs them as they stand.
/// None of any other command, whose script may read its words as it
/// likes.
pub(crate) fn passes(command: &[String]) -> Option<&[String]> {
    let [sh, flag, guard, name, runs @ ..] = command else {
        return None;
    };
    let known = [IN_HOME, IN_HOME_BY_EITHER_CAUSE]
        .iter()
        .any(|says| *guard == saying(says, LINGER));
    (sh == "sh" && flag == "-c" && name == "sprout" && known).then_some(runs)
}

/// The shell words that end a session before it starts where it would
/// begin in home, however home is spelled there, keeping it up `linger`
/// seconds to say why; else that run the rest of the command.
pub(super) fn guard(linger: u32) -> String {
    saying(IN_HOME_BY_EITHER_CAUSE, linger)
}

/// Those shell words, saying `says` where they end the session. A
/// node knows a sprout's command by them whole, so no letter of them
/// moves without every node that judges one knowing both.
fn saying(says: &str, linger: u32) -> String {
    format!(
        "here=$(pwd -P); home=$(cd \"$HOME\" 2>/dev/null && pwd -P); \
         if [ -n \"$home\" ] && [ \"$here\" = \"$home\" ]; then echo \"{says}\" >&2; \
         sleep {linger}; exit 1; fi; exec \"$@\""
    )
}
