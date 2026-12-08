//! What a command line asked of `launcher`: its commands, the flags each
//! takes of its own, and the help that says them, so a word added to the
//! command line is added here alone and main.rs only runs what was read.

use terminal_kit::{Exit, Help};

/// What a command line asked for.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// A place or a row, by its steps, as text or JSON, and with every
    /// row's drawer or only its own.
    Show { steps: Vec<String>, drawers: bool },
    /// What a row does, or an act a place offers, by its steps, with the
    /// words it asks for and whether it's done unasked.
    Do {
        steps: Vec<String>,
        words: String,
        yes: bool,
    },
    /// What typing these words at the top finds, the launcher left shut.
    Find { words: String },
    /// The rows a place holds, as zsh's completion offers them.
    Names { steps: Vec<String> },
    /// zsh's completion itself.
    Completion,
    /// `completion` with no shell named.
    NoShell,
    /// Something it doesn't take, said back.
    Unknown(String),
}

/// The flag `show` takes of its own, anywhere among its steps; `--json`
/// is the kit's.
const SHOW_FLAGS: [&str; 1] = ["--drawers"];

/// What `launcher --help` says, and each command's own.
pub fn help() -> Help {
    let step = "a row's name, a hyphen for a space, or its start";
    Help::new("launcher", "the launcher's places, in a terminal")
        .example("launcher", "home, as the launcher opens on it")
        .example(
            "launcher show machine disk",
            "the disk's row and what it holds",
        )
        .example(
            "launcher do programs kitty",
            "what Return does on kitty's row",
        )
        .subcommand(
            Help::new("show", "a place or a row, as the launcher shows it")
                .example(
                    "launcher show machine disk",
                    "the disk's row and what it holds",
                )
                .example("launcher show --drawers", "home, with every row's drawer")
                .example(
                    "launcher show --json network",
                    "what the desktop says, as JSON",
                )
                .argument("<step>...", step)
                .option("--drawers", "every row's drawer, after the rows")
                .exit(Exit::NotFound, "a step named nothing")
                .exit(Exit::Unavailable, "the desktop isn't answering"),
        )
        .subcommand(
            Help::new("do", "what a row does, or an act a place offers")
                .example(
                    "launcher do programs kitty",
                    "what Return does on kitty's row",
                )
                .example(
                    "launcher do machine power reboot --yes",
                    "unasked, with no one to answer",
                )
                .argument("<step>...", step)
                .option("--yes", "does an act that asks first, unasked")
                .exit(Exit::Failed, "the desktop failed at it")
                .exit(Exit::NotFound, "a step named nothing")
                .exit(
                    Exit::Unavailable,
                    "the desktop isn't answering, or the act's daemon had no answer",
                )
                .exit(
                    Exit::Bug,
                    "the desktop asked again once told yes, or answered oddly",
                )
                .exit(
                    Exit::Refused,
                    "answered no, no one to ask, or the desktop refused it",
                ),
        )
        .subcommand(
            Help::new("find", "what typing words in the launcher finds")
                .example(
                    "launcher find reviews",
                    "the rows typing reviews lists, the launcher left shut",
                )
                .argument(
                    "<word>...",
                    "the words to type; one starting with a hyphen goes after --",
                )
                .exit(Exit::NotFound, "the words found nothing")
                .exit(Exit::Unavailable, "the desktop isn't answering")
                .exit(
                    Exit::TryAgain,
                    "the launcher stayed open, or an answer hadn't come",
                )
                .exit(Exit::Bug, "the desktop answered oddly"),
        )
        .subcommand(
            Help::new("completion", "writes a shell's completion")
                .example("launcher completion zsh", "offers each place's rows")
                .argument("<shell>", "zsh, the one it writes")
                .exit(Exit::Done, "it always writes it"),
        )
        .subcommand(
            Help::new("names", "the rows a place holds, for completion")
                .example("launcher names machine", "Machine's rows, one a line")
                .argument("<step>...", step)
                .exit(Exit::NotFound, "a step named nothing")
                .exit(Exit::Unavailable, "the desktop isn't answering")
                .unlisted(),
        )
        .exit(Exit::NotFound, "a step named nothing")
        .exit(Exit::Unavailable, "the desktop isn't answering")
}

/// Reads the arguments after the program's name, the kit's flags taken.
pub fn asked(arguments: &[String]) -> Asked {
    let rest = arguments.get(1..).unwrap_or_default();
    match arguments.first().map(String::as_str) {
        // Bare, it shows what's true now, home, as docs/commands.md says.
        None => Asked::Show {
            steps: Vec::new(),
            drawers: false,
        },
        Some("show") => {
            // After `--`, every argument is a step, so one starting with a
            // hyphen can be named too.
            let ends = rest.iter().position(|one| one == "--");
            let (flagged, named) = match ends {
                Some(at) => (&rest[..at], &rest[at + 1..]),
                None => (rest, &rest[rest.len()..]),
            };
            if let Some(flag) = flagged
                .iter()
                .find(|one| one.starts_with('-') && !SHOW_FLAGS.contains(&one.as_str()))
            {
                return Asked::Unknown(flag.clone());
            }
            Asked::Show {
                steps: flagged
                    .iter()
                    .filter(|one| !SHOW_FLAGS.contains(&one.as_str()))
                    .chain(named)
                    .cloned()
                    .collect(),
                drawers: flagged.iter().any(|one| one == "--drawers"),
            }
        }
        Some("do") => {
            let (before, after) = match rest.iter().position(|one| one == "--") {
                Some(at) => (&rest[..at], &rest[at + 1..]),
                None => (rest, &rest[rest.len()..]),
            };
            if let Some(flag) = before
                .iter()
                .find(|one| one.starts_with('-') && *one != "--yes")
            {
                return Asked::Unknown(flag.clone());
            }
            Asked::Do {
                steps: before
                    .iter()
                    .filter(|one| *one != "--yes")
                    .cloned()
                    .collect(),
                words: after.join(" "),
                yes: before.iter().any(|one| one == "--yes"),
            }
        }
        // Every word after it is typed, a space between. The kit takes
        // its own flags, as --json, wherever they stand before a `--`,
        // and find takes none of its own, so one before a `--` is said
        // back, as show's and do's are, never typed as a word: `find
        // --drawers x` searched for the option's name. A word starting
        // with a hyphen is typed once it follows the first `--`, which is
        // never typed itself.
        Some("find") => {
            let (before, after) = match rest.iter().position(|one| one == "--") {
                Some(at) => (&rest[..at], &rest[at + 1..]),
                None => (rest, &rest[rest.len()..]),
            };
            if let Some(flag) = before.iter().find(|one| one.starts_with('-')) {
                return Asked::Unknown(flag.clone());
            }
            Asked::Find {
                words: before
                    .iter()
                    .chain(after)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" "),
            }
        }
        Some("names") => Asked::Names {
            steps: rest.to_vec(),
        },
        Some("completion") => match rest {
            [shell] if shell == "zsh" => Asked::Completion,
            [shell, ..] => Asked::Unknown(shell.clone()),
            [] => Asked::NoShell,
        },
        Some(other) => Asked::Unknown(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(of: &[&str]) -> Vec<String> {
        of.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn its_help_reads_as_the_commands_page_shows_it() {
        // docs/commands.md's Help section shows this text as what the kit
        // draws, so the page is wrong the day this case is.
        let lines = [
            "Usage:  launcher [OPTIONS] [COMMAND]",
            "",
            "The launcher's places, in a terminal",
            "",
            "Commands:",
            "  show        A place or a row, as the launcher shows it",
            "  do          What a row does, or an act a place offers",
            "  find        What typing words in the launcher finds",
            "  completion  Writes a shell's completion",
            "",
            "Examples:",
            "  launcher                    Home, as the launcher opens on it",
            "  launcher show machine disk  The disk's row and what it holds",
            "  launcher do programs kitty  What Return does on kitty's row",
            "",
            "Global Options:",
            "      --json           Print JSON instead of text",
            "      --format FORMAT  Print as text, json or jsonl (default text)",
            "      --color WHEN     Colour the output: auto, always or never (default auto)",
            "  -v, --verbose        Say more, as a failure's causes",
            "  -h, --help           Show help",
            "      --version        Show the version",
            "",
            "Run 'launcher COMMAND --help' for more on a command.",
        ];
        assert_eq!(
            help().text(&terminal_kit::Pen::plain(), terminal_kit::Room::Cells(80)),
            format!("{}\n", lines.join("\n"))
        );
    }

    #[test]
    fn find_types_every_word_after_it_a_space_between() {
        assert_eq!(
            asked(&words(&["find", "review", "tern"])),
            Asked::Find {
                words: "review tern".to_string()
            }
        );
        assert_eq!(
            asked(&words(&["find", "level", "--", "-5", "--", "dB"])),
            Asked::Find {
                words: "level -5 -- dB".to_string()
            }
        );
        // An option it doesn't take is said back, never typed.
        assert_eq!(
            asked(&words(&["find", "--drawers", "x"])),
            Asked::Unknown("--drawers".to_string())
        );
    }

    #[test]
    fn nothing_asked_shows_home() {
        assert_eq!(
            asked(&[]),
            Asked::Show {
                steps: vec![],
                drawers: false,
            }
        );
    }

    #[test]
    fn show_takes_its_steps_and_flags_anywhere() {
        assert_eq!(
            asked(&words(&["show", "machine", "--drawers", "disk"])),
            Asked::Show {
                steps: words(&["machine", "disk"]),
                drawers: true,
            }
        );
        assert_eq!(
            asked(&words(&["show", "--drawers", "machine"])),
            Asked::Show {
                steps: words(&["machine"]),
                drawers: true,
            }
        );
        assert_eq!(
            asked(&words(&["show"])),
            Asked::Show {
                steps: vec![],
                drawers: false,
            }
        );
    }

    #[test]
    fn after_two_hyphens_every_word_is_a_step() {
        assert_eq!(
            asked(&words(&["show", "--drawers", "--", "-5 dB", "--drawers"])),
            Asked::Show {
                steps: words(&["-5 dB", "--drawers"]),
                drawers: true,
            }
        );
    }

    #[test]
    fn the_shell_is_given_names_and_its_completion() {
        assert_eq!(
            asked(&words(&["names", "machine"])),
            Asked::Names {
                steps: words(&["machine"])
            }
        );
        assert_eq!(asked(&words(&["completion", "zsh"])), Asked::Completion);
        assert_eq!(
            asked(&words(&["completion", "bash"])),
            Asked::Unknown("bash".to_string())
        );
        assert_eq!(asked(&words(&["completion"])), Asked::NoShell);
    }

    #[test]
    fn what_it_doesnt_take_is_said_back() {
        assert_eq!(asked(&words(&["shwo"])), Asked::Unknown("shwo".to_string()));
        assert_eq!(
            asked(&words(&["show", "--jsno"])),
            Asked::Unknown("--jsno".to_string())
        );
    }

    #[test]
    fn do_takes_its_steps_its_yes_and_words_after_the_dashes() {
        assert_eq!(
            asked(&words(&["do", "machine", "--yes", "power", "reboot"])),
            Asked::Do {
                steps: words(&["machine", "power", "reboot"]),
                words: String::new(),
                yes: true,
            }
        );
        assert_eq!(
            asked(&words(&["do", "people", "joel", "--", "on", "--my", "way"])),
            Asked::Do {
                steps: words(&["people", "joel"]),
                words: "on --my way".to_string(),
                yes: false,
            }
        );
        assert_eq!(
            asked(&words(&["do", "machine", "-y"])),
            Asked::Unknown("-y".to_string())
        );
    }
}
