//! What `mycelium --help` and bare `mycelium` say. The help sets the
//! command's commands under headings that name what each set holds, as
//! core.nix's docs/commands.md has a level with many commands do,
//! rather than in one run in the order they were written. Each line
//! under a heading is the command's own first line, as it stands where
//! the command is declared. At a terminal the lines are set to its
//! width, eighty cells at most, so each command takes one; into a pipe
//! they keep to the sixty every other help does. The cases are
//! `tests/helped.rs`'s, which run the command at a terminal and through
//! a pipe.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::builder::Styles;
use terminal_kit::layout::wrapped;

use super::{Action, HELP_WIDTH, tabled};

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
        &["messages", "send", "unanswered", "web", "flows"],
    ),
    (
        "Networks",
        &["networks", "cells", "forage", "receptors", "sensed"],
    ),
    ("Quests", &["hyphae", "share", "unshare", "carry", "claims"]),
    (
        "Work",
        &[
            "run",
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

/// The heading over each command [`HEADINGS`] names under none, so a
/// command added to the program and not yet to that list is in its help
/// all the same.
const OTHER: &str = "Other";

/// The widest the commands are set at a terminal: the widest a first
/// line may be, beside the longest name, takes one line within it.
const WIDEST: usize = 80;

/// The line help closes on, as docs/commands.md words it.
const CLOSING: &str = "Run 'mycelium COMMAND --help' for more on a command.";

/// The template clap draws a help from where none is set: what the
/// command's help is drawn from on a line that asks for none.
const AS_CLAP_HAS_IT: &str =
    "{before-help}{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}{after-help}";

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
    if !may_be_asked() {
        return AS_CLAP_HAS_IT.to_owned();
    }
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
    let mut drawn = String::from("{before-help}{about-with-newline}\n{usage-heading} {usage}\n");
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
    let _ = write!(
        drawn,
        "\n{header}Options:{header:#}\n{{options}}{{after-help}}\n\n{closing}\n"
    );
    drawn
}

/// What bare `mycelium` says, as core.nix's docs/commands.md has a bare
/// command say where it has no state of its own to show: what it is for,
/// an example and where its help is. It changes nothing, so it ends done.
pub(super) fn bare() -> ExitCode {
    let said = "mycelium: a nimble core for agent networks\n\n\
                Example:\n  mycelium networks\n\n\
                Every command: mycelium --help\n";
    // Said where nobody reads any more, it has still been answered.
    let _ = io::stdout().lock().write_all(said.as_bytes());
    ExitCode::SUCCESS
}
