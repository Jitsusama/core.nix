//! Whether a start's command opens a new session of pi named bare,
//! whether a program is named pi at all, and whether it is the
//! person's pi.

use std::path::Path;

use super::PI;

/// Where a pi named by its path is the person's own: folders only the
/// system's own build points, so no agent can put a program of its own
/// there named `pi`. The store is not one, since anyone may build into it.
pub(super) const PIS_FOLDERS: [&str; 2] =
    ["/run/current-system/sw/bin/", "/etc/profiles/per-user/"];

/// Whether `program` is named pi, by any path.
pub(super) fn named_pi(program: &str) -> bool {
    Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        == Some(PI)
}

/// Whether `program` is the person's pi: named bare, as the person's
/// login finds it, or by a path in [`PIS_FOLDERS`].
#[must_use]
pub fn persons_pi(program: &str) -> bool {
    let persons = program == PI
        || (PIS_FOLDERS.iter().any(|folder| program.starts_with(folder))
            && !program.contains("/../"));
    named_pi(program) && persons
}

/// Whether `command` opens a new session of pi named bare, as a
/// harness's held spawn or a sprout starts one: after at most `env` and
/// the variables a harness sets for a new session, each judged by its
/// name and value, `pi` alone or `sh -c pi`, or a sprout's own command word for word
/// ([`crate::sprout::is_a_sprouts`]). No word of it reopens a session,
/// so there is no strict run of one it could let looser, and a room keeps
/// the fence such a start declares (KP0L6A, 2 December). Which pi the
/// room's login finds is the room's PATH's to say: the risk that one a
/// session wrote comes first is ISXEG8's R-room-bare-pi-told, closed by
/// a room running its kit's pi by its store path.
#[must_use]
pub fn opens_a_new_pi(command: &[String]) -> bool {
    if crate::sprout::is_a_sprouts(command) {
        return true;
    }
    let run = match command {
        [env, rest @ ..] if env == "env" => {
            let set = rest
                .iter()
                .take_while(|word| set_for_a_new_pi(word))
                .count();
            &rest[set..]
        }
        _ => command,
    };
    match run {
        [program] => program == PI,
        [sh, c, script] => sh == "sh" && c == "-c" && script == PI,
        _ => false,
    }
}

/// Whether `word` sets a variable a harness's held spawn gives a new pi,
/// each named: a fenced sandbox and the mark that keeps it, its first
/// text where that reads as a prompt, the quest it loads and the
/// token naming its first words, each a plain word, and that it draws
/// no screen of its own, which only has it hand its session to its
/// realm's host and tend it from its hold. Anything else, such
/// as `PATH` or `NODE_OPTIONS`, could load code into pi or point it at
/// a session, and no sandbox at all is never told.
fn set_for_a_new_pi(word: &str) -> bool {
    let plain = |value: &str| {
        !value.is_empty()
            && value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    match word.split_once('=') {
        Some(("PI_SANDBOX", value)) => matches!(value, "fence" | "strict"),
        Some(("PI_FENCE_DECLARED", value)) => value == "1",
        Some(("PI_SCREEN", value)) => value == "none",
        Some(("QUEST_WORKFLOW_FIRST_TEXT", value)) => crate::sprout::reads_as_a_prompt(value),
        Some(("QUEST_WORKFLOW_AUTOLOAD_ID" | "QUEST_WORKFLOW_FIRST_WORDS", value)) => plain(value),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::opens_a_new_pi;

    // A pi told to draw no screen of its own is a new pi still: the
    // word reopens nothing and loads no code, and any other value of
    // it is one no harness sets.
    #[test]
    fn a_new_pi_told_to_draw_no_screen_is_a_new_pi_still() {
        let owned =
            |words: &[&str]| -> Vec<String> { words.iter().map(|&word| word.to_owned()).collect() };
        for command in [
            owned(&["env", "PI_SCREEN=none", "pi"]),
            owned(&[
                "env",
                "PI_SANDBOX=fence",
                "PI_SCREEN=none",
                "sh",
                "-c",
                "pi",
            ]),
        ] {
            assert!(opens_a_new_pi(&command), "{command:?}");
        }
        for command in [
            owned(&["env", "PI_SCREEN=", "pi"]),
            owned(&["env", "PI_SCREEN=tui", "pi"]),
            owned(&["env", "PI_SCREEN=none", "pi", "--session", "s-gone"]),
        ] {
            assert!(!opens_a_new_pi(&command), "{command:?}");
        }
    }
}
