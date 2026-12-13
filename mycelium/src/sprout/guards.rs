//! The guard a sprout's command stands behind.

use super::IN_HOME;

/// The shell words that end a session before it starts where it would
/// begin in home, however home is spelled there, keeping it up `linger`
/// seconds to say why; else that run the rest of the command.
pub(super) fn guard(linger: u32) -> String {
    saying(IN_HOME, linger)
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
