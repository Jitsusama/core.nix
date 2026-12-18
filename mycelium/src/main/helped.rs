//! What `mycelium --help` and each command's own help say, and where
//! a command typed with none of those under it, bare `mycelium` among
//! them, prints that help: on stdout, ending done, since only a leaf
//! acts. Every help is laid in the order core.nix's docs/commands.md
//! gives one at every level: the line to type, one line saying what it
//! is for, what it takes or lists, an example, its options, and a
//! closing line that names the next help to run. The root sets its
//! commands under headings that name what each set holds, rather than
//! in one run in the order they were written, and alone lists the
//! options every command takes. What a command's help says at length
//! stands under its options, every word as it is where the command is
//! declared. At a terminal a help is set to its width, eighty cells at
//! most; into a pipe it keeps to sixty. A help asked as a program
//! reads one is answered with the command's record instead
//! (`helped_json.rs`). The cases are `tests/helped.rs`'s, which run
//! the command at a terminal and through a pipe.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::builder::{Resettable, Styles};
use clap::{CommandFactory as _, FromArgMatches as _, Parser as _};
use terminal_kit::layout::wrapped;
use terminal_kit::{Colour, Environment, Ink, Pen};

use super::{Action, helped_json, tabled};

/// The widest a line of any command's help is drawn, so it reads in a
/// narrow pane.
pub(super) const HELP_WIDTH: usize = 60;

/// Each heading and the commands set under it, both in the order they
/// are drawn: what a person asks most comes first, and what a machine
/// runs for itself last.
const HEADINGS: &[(&str, &[&str])] = &[
    (
        "Sessions",
        &[
            "sessions",
            "shown",
            "stands",
            "holds",
            "starts",
            "sprout",
            "start",
            "fork",
            "regrow",
            "attach",
            "steer",
            "entries",
            "said",
            "orchestrates",
            "swarm",
        ],
    ),
    (
        "Messages",
        &["messages", "send", "unanswered", "web", "flows", "bearing"],
    ),
    (
        "Networks",
        &[
            "networks",
            "cells",
            "forage",
            "receptors",
            "sensed",
            "senseable",
        ],
    ),
    (
        "Hyphae",
        &[
            "hyphae", "share", "unshare", "rename", "carry", "claims", "taken-up",
        ],
    ),
    (
        "Work",
        &[
            "run",
            "ran",
            "act",
            "lend",
            "forge",
            "place",
            "places",
            "placements",
            "balance",
        ],
    ),
    (
        "Machines",
        &[
            "machines", "offers", "rooms", "made", "update", "take", "follow", "stood", "stays",
            "stops", "records",
        ],
    ),
    (
        "Health",
        &[
            "vita", "health", "watch", "timings", "business", "rests", "hold-off",
        ],
    ),
    ("The node", &["node", "link", "ssh"]),
];

/// Where the root's help lists the command `name` among those
/// [`HEADINGS`] names, and past them all where it names it under none.
pub(super) fn listed_at(name: &str) -> usize {
    let mut named = HEADINGS.iter().flat_map(|(_, under)| under.iter());
    named
        .position(|listed| *listed == name)
        .unwrap_or(usize::MAX)
}

/// The heading over each command [`HEADINGS`] names under none, so a
/// command added to the program and not yet to that list is in its help
/// all the same.
const OTHER: &str = "Other";

/// The widest the commands are set at a terminal: the widest a first
/// line may be, beside the longest name, takes one line within it.
const WIDEST: usize = 80;

/// The line help closes on, as docs/commands.md words it.
const CLOSING: &str = "Run 'mycelium COMMAND --help' for more on a command.";

/// The line the help of a command that lists none closes on: where the
/// options every command takes are listed.
const CLOSING_BELOW: &str = "Run 'mycelium --help' for the options every command takes.";

/// The template clap draws a help from where none is set: what the
/// command's help is drawn from on a line that asks for none.
const AS_CLAP_HAS_IT: &str =
    "{before-help}{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}";

/// What the line typed asks, as clap reads it. On a line that may ask
/// for help each command's help is laid first ([`every_help_laid`]);
/// any other line is read as the commands are declared, since laying
/// them builds every command, which such a line would pay for and
/// never see. A line that names a group and none of its commands is
/// answered with the group's help, so it is read again with that help
/// laid. A line that may ask for help and asks for JSON is read first
/// with those words set aside and each command's record laid as its
/// help: where that is a help asked, its record is the answer, and
/// any other line is read whole, as it would be without them.
pub(super) fn asked() -> Result<super::Command, clap::Error> {
    use clap::error::ErrorKind::{
        DisplayHelp, DisplayHelpOnMissingArgumentOrSubcommand as HelpForNone,
    };
    if !may_be_asked() {
        match super::Command::try_parse() {
            Err(error) if error.kind() == HelpForNone => {}
            read => return read,
        }
    }
    if let Some(words) = helped_json::less_its_form(std::env::args_os()) {
        let mut records = helped_json::laid(super::Command::command());
        if let Err(record) = records.try_get_matches_from_mut(words)
            && record.kind() == DisplayHelp
        {
            return Err(record);
        }
    }
    let mut command = every_help_laid(super::Command::command());
    let mut asked = command.try_get_matches_from_mut(std::env::args_os())?;
    super::Command::from_arg_matches_mut(&mut asked).map_err(|error| error.format(&mut command))
}

/// `root` with the help of every command under it laid as [`below`]
/// lays one, and its own example set ahead of its options, where its
/// template ([`laid`]) draws what is said before a help. At a terminal
/// each help is set to its width, [`WIDEST`] at most, as the root's
/// list is.
pub(super) fn every_help_laid(root: clap::Command) -> clap::Command {
    let example = root.get_after_help().map(ToString::to_string);
    let mut root = match example {
        Some(example) => root.before_help(example).after_help(Resettable::Reset),
        None => root,
    };
    if tabled::cells().is_some() {
        root = root.max_term_width(WIDEST);
    }
    // Built, each command has its place in the line typed and the
    // options every command takes, which its help then leaves out.
    root.build();
    root.mut_subcommands(below)
}

/// `command`, one below the root, with its help laid as
/// docs/commands.md has a help at every level: the line to type, its
/// first line, what it takes, what it lists, its example, its own
/// options, and a closing line. What its help says at length past the
/// first line, which clap sets ahead of the line to type, stands under
/// its options where `--help` asks for it whole, every word as it is
/// declared. Where it declares options its short help leaves out, that
/// help closes by naming the one that lists them. The options every
/// command takes are left out of it, since the root lists them once
/// and the closing line names where. The commands under it are laid
/// the same.
fn below(command: clap::Command) -> clap::Command {
    // clap's own `help`, which a command that lists commands is given.
    if command.get_name() == "help" {
        return command;
    }
    let styles = Styles::default();
    let header = styles.get_header();
    let mut template = String::from("{usage-heading} {usage}\n\n{about}\n");
    if command.get_positionals().next().is_some() {
        let _ = write!(
            template,
            "\n{header}Arguments:{header:#}\n{{positionals}}\n"
        );
    }
    let lists = command.has_subcommands();
    if lists {
        let _ = write!(template, "\n{header}Commands:{header:#}\n{{subcommands}}\n");
    }
    let _ = write!(
        template,
        "\n{{before-help}}{header}Options:{header:#}\n{{options}}{{after-help}}"
    );
    let closing = if lists {
        let typed = command.get_bin_name().unwrap_or_else(|| command.get_name());
        format!("Run '{typed} COMMAND --help' for more on a command.")
    } else {
        CLOSING_BELOW.to_owned()
    };
    // A short help that leaves options to the one asked at length
    // closes on that one, the next to run.
    let brief = if command
        .get_arguments()
        .any(clap::Arg::is_hide_short_help_set)
    {
        let typed = command.get_bin_name().unwrap_or_else(|| command.get_name());
        format!("Run '{typed} --help' for every option.")
    } else {
        closing.clone()
    };
    // Its first line as `--help` says it, full stop and all, and the
    // rest of what it says at length.
    let at_length = command
        .get_long_about()
        .map(ToString::to_string)
        .and_then(|whole| {
            whole
                .split_once("\n\n")
                .map(|(first, rest)| (first.to_owned(), rest.to_owned()))
        });
    let example = command.get_after_help().map(ToString::to_string);
    let mut command = match example {
        Some(example) => command.before_help(example),
        None => command,
    };
    let whole = match at_length {
        Some((first, rest)) => {
            command = command.long_about(first);
            format!("{rest}\n\n{closing}")
        }
        None => closing,
    };
    command
        .help_template(template)
        .after_help(brief)
        .after_long_help(whole)
        .mut_args(|option| {
            if option.is_global_set() {
                option.hide(true)
            } else {
                option
            }
        })
        .mut_subcommands(below)
}

/// Whether the line typed may ask for help, by `--help`, `help` or a
/// run of letters that holds `-h`'s, before any `--`. The command's own
/// cases read its help with no line typed, so there it always may.
fn may_be_asked() -> bool {
    cfg!(test)
        || std::env::args_os()
            .skip(1)
            .take_while(|word| word != "--")
            .any(|word| {
                let word = word.to_string_lossy();
                let letters = word.starts_with('-') && !word.starts_with("--");
                word == "help" || word == "--help" || (letters && word.contains('h'))
            })
}

/// The template `mycelium --help` is drawn from: what clap draws of
/// its own, with the commands set under their headings where clap's
/// one list of them would be. It is laid only on a line that may ask
/// for help, since laying it reads every command's declaration a second
/// time, which every other line typed would pay for and never see.
pub(super) fn template() -> String {
    if may_be_asked() {
        headed()
    } else {
        AS_CLAP_HAS_IT.to_owned()
    }
}

/// The template of the root's help, its commands under their headings.
fn headed() -> String {
    let commands = <Action as clap::Subcommand>::augment_subcommands(clap::Command::new("m"));
    let said: Vec<(&str, String)> = commands
        .get_subcommands()
        .filter(|command| !command.is_hide_set())
        .map(|command| {
            let about = command.get_about().map(ToString::to_string);
            (command.get_name(), about.unwrap_or_default())
        })
        .collect();
    // The command's own cases read its help as a pipe does, whatever
    // terminal they are run at.
    let cells = if cfg!(test) {
        HELP_WIDTH
    } else {
        tabled::cells().map_or(HELP_WIDTH, |cells| cells.min(WIDEST))
    };
    laid(&said, cells)
}

/// The template of a help whose commands are `said`, each by its name
/// and its first line, set to `cells`.
fn laid(said: &[(&str, String)], cells: usize) -> String {
    let styles = Styles::default();
    let (header, literal) = (styles.get_header(), styles.get_literal());
    let widest = said.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    let lead = widest + 4;
    let under_none: Vec<&str> = said
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !HEADINGS.iter().any(|(_, under)| under.contains(name)))
        .collect();
    let mut drawn = String::from("{usage-heading} {usage}\n\n{about}\n");
    let headings = HEADINGS.iter().copied().chain([(OTHER, &*under_none)]);
    for (heading, under) in headings {
        let rows: Vec<&(&str, String)> = under
            .iter()
            .filter_map(|name| said.iter().find(|(said, _)| said == name))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let _ = writeln!(drawn, "\n{header}{heading}:{header:#}");
        for (name, about) in rows {
            let about =
                wrapped(about, cells.saturating_sub(lead).max(1)).join(&format!("\n{:lead$}", ""));
            let _ = writeln!(
                drawn,
                "  {literal}{name}{literal:#}{:1$}  {about}",
                "",
                widest - name.len()
            );
        }
    }
    let closing = wrapped(CLOSING, cells.max(1)).join("\n");
    // The example stands ahead of the options where the line typed is
    // read ([`every_help_laid`]), and after them where the command's own
    // cases draw its help as it is declared.
    let _ = write!(
        drawn,
        "\n{{before-help}}{header}Global Options:{header:#}\n{{options}}{{after-help}}\n\n{closing}\n"
    );
    drawn
}

/// What bare `mycelium` says: the help `-h` draws, as core.nix's
/// docs/commands.md has a command with commands under it say typed
/// with none of them.
pub(super) fn bare() -> ExitCode {
    let root = super::Command::command().help_template(headed());
    group(&mut every_help_laid(root), &Environment::here())
}

/// Ends with the help of `group`, a command typed alone, with none of
/// its own and nothing after it. It is what was asked: on stdout, inked
/// where the kit would ink stdout, ending done, since only a leaf acts
/// and a help starts nothing.
pub(super) fn group(group: &mut clap::Command, environment: &Environment) -> ExitCode {
    let said = drawn(group, environment.stdout, environment);
    // Said where nobody reads any more, it was still answered.
    let _ = io::stdout().lock().write_all(said.as_bytes());
    ExitCode::SUCCESS
}

/// The help of `group`, a command typed with none of its own, as it is
/// said where `terminal` says whether one reads it: inked where the kit
/// would ink there. A group whose line went on and still named none
/// asked wrongly, and the command says this where its mistakes go.
pub(super) fn drawn(
    group: &mut clap::Command,
    terminal: bool,
    environment: &Environment,
) -> String {
    let help = group.render_help();
    if Pen::new(Ink::decide(terminal, Colour::Auto, environment), None).inks() {
        help.ansi().to_string()
    } else {
        help.to_string()
    }
}
