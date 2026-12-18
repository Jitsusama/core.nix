//! A leaf's help once the command it runs has said what it takes: what
//! the page draws of that command, and what it leaves as it was.

use terminal_kit::{Ending, Environment, run};

use super::{helped, typed};
use crate::commands::{help_for, help_knowing};
use crate::own::Own;
use crate::testing::{core, words};

/// What the kit answers a line where the command a leaf runs has said
/// `own` of itself, as main gives it once that command was asked.
fn helped_knowing(line: &str, own: &Own) -> Ending {
    let table = core();
    run(
        &help_knowing(&table, &typed(line), Some(own)),
        "1.0",
        &Environment::of([false; 3], &[]),
        words(line),
        |_| panic!("{line} started omni's body"),
    )
}

fn entries(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(name, words)| ((*name).to_owned(), (*words).to_owned()))
        .collect()
}

/// What `mycelium cells` would say of itself, as a help/1 record reads.
fn cells_own() -> Own {
    Own {
        runs: words("mycelium cells"),
        whole: true,
        name: "mycelium cells".to_owned(),
        options: entries(&[
            ("--all", "Shows every cell, folding no long list"),
            ("-w, --watch", "Redraws it in place until stopped"),
        ]),
        arguments: entries(&[("[words]...", "The cell, such as HARBOR or skiff")]),
        examples: entries(&[
            ("mycelium cells", "every cell"),
            ("mycelium cells HARBOR", "what one cell is"),
            ("watch mycelium cells", "the same, drawn again"),
        ]),
        commands: Vec::new(),
    }
}

#[test]
fn a_leafs_help_draws_the_options_and_words_of_the_command_it_runs() {
    // Joel, 2026-12-01: "useful help is vital." Before, the page named
    // the command and sent him to its own help for every flag.
    let said = helped_knowing("mycelium session list --help", &cells_own()).stdout;
    assert_eq!(
        said,
        "Usage:  omni mycelium session list [OPTIONS] [WORDS]...\n\
         \n\
         Every session, or what one is\n\
         \n\
         Arguments:\n  \
           [WORDS]...  The cell, such as HARBOR or skiff\n\
         \n\
         Examples:\n  \
           omni mycelium session list  Runs mycelium cells\n  \
           omni mycelium session list HARBOR\n                              \
                                       What one cell is\n\
         \n\
         Options:\n      \
               --all    Shows every cell, folding no long list\n  \
           -w, --watch  Redraws it in place until stopped\n\
         \n\
         Run 'omni --help' for the options every command takes.\n"
    );
}

#[test]
fn a_leaf_by_any_word_it_answers_to_draws_its_commands_options() {
    let own = cells_own();
    for (line, typed) in [
        ("help mycelium session list", "omni mycelium session list"),
        ("session list --help", "omni session list"),
        ("cell list --help", "omni cell list"),
        ("mycelium cells list -h", "omni mycelium cells list"),
    ] {
        let said = helped_knowing(line, &own).stdout;
        for drawn in [
            format!("Usage:  {typed} [OPTIONS] [WORDS]...\n"),
            format!("\n  {typed} HARBOR"),
            "\n  -w, --watch  Redraws it in place until stopped\n".to_owned(),
        ] {
            assert!(said.contains(&drawn), "omni {line} lacks {drawn:?}: {said}");
        }
    }
}

#[test]
fn a_leaf_running_another_command_is_drawn_as_it_was() {
    // Only the command asked has said anything, so every other leaf's
    // help is the one drawn with nothing known.
    let own = cells_own();
    for line in [
        "mycelium hypha list --help",
        "mycelium session go --help",
        "radix eero --help",
        "status --help",
        "mycelium session --help",
        "--help",
    ] {
        assert_eq!(
            helped_knowing(line, &own).stdout,
            helped(line).stdout,
            "omni {line}"
        );
    }
}

#[test]
fn a_command_that_takes_no_word_gives_its_leaf_none() {
    let own = Own {
        runs: words("mycelium hyphae list"),
        whole: true,
        name: "mycelium hyphae list".to_owned(),
        options: entries(&[("--all", "List the autolysed and the regressed too")]),
        ..Own::default()
    };
    let said = helped_knowing("mycelium hypha list --help", &own).stdout;
    assert!(
        said.starts_with("Usage:  omni mycelium hypha list [OPTIONS]\n"),
        "{said}"
    );
    assert!(!said.contains("Arguments:"), "{said}");
    assert!(
        !said.contains("-- --help"),
        "a page holding the command's flags still points at its help: {said}"
    );
}

#[test]
fn a_route_with_words_of_its_own_keeps_its_line_and_gains_the_flags() {
    // `omni mycelium ask list` runs `launcher show now for-you`: which
    // of `launcher show`'s words are left to type its record can't say.
    let own = Own {
        runs: words("launcher show now for-you"),
        whole: false,
        name: "launcher show".to_owned(),
        options: entries(&[("--drawers", "Each row's drawer under it")]),
        ..Own::default()
    };
    let said = helped_knowing("mycelium ask list --help", &own).stdout;
    let before = helped("mycelium ask list --help").stdout;
    assert!(
        said.starts_with("Usage:  omni mycelium ask list [OPTIONS] [WORDS]...\n"),
        "{said}"
    );
    assert!(
        said.contains("Options:\n  --drawers  Each row's drawer under it\n"),
        "{said}"
    );
    for kept in [
        "Given to launcher show now for-you as typed, flags included",
        "omni mycelium ask list -- --help",
    ] {
        assert!(
            before.contains(kept) && said.contains(kept),
            "{kept}: {said}"
        );
    }
}

#[test]
fn a_noun_that_is_a_whole_command_lists_what_is_under_that_command() {
    let own = Own {
        runs: words("eero"),
        whole: true,
        name: "eero".to_owned(),
        options: Vec::new(),
        arguments: Vec::new(),
        examples: entries(&[("eero devices Pixel", "one device, every figure eero has")]),
        commands: entries(&[
            ("status", "how the network stands"),
            ("devices (or device)", "every device on now, or one"),
        ]),
    };
    let said = helped_knowing("radix eero --help", &own).stdout;
    assert_eq!(
        said,
        "Usage:  omni radix eero [COMMAND]\n\
         \n\
         The home network's routers\n\
         \n\
         Commands:\n  \
           status               How the network stands\n  \
           devices (or device)  Every device on now, or one\n\
         \n\
         Examples:\n  \
           omni radix eero                Runs eero\n  \
           omni radix eero devices Pixel  One device, every figure eero has\n\
         \n\
         Run 'omni radix eero COMMAND --help' for more on a command.\n"
    );
}

#[test]
fn an_action_lists_none_of_the_commands_under_the_command_it_runs() {
    // `omni vita show` runs `health`, bare, and `health memory` is
    // `omni vita memory`: listed under show too, each would be taught
    // two ways. The words and flags are still the action's own.
    let own = Own {
        runs: words("health"),
        whole: true,
        name: "health".to_owned(),
        options: entries(&[("--since WHEN", "How far back to look")]),
        arguments: Vec::new(),
        examples: entries(&[("health memory --top 5", "the five heaviest")]),
        commands: entries(&[("memory", "where the memory went")]),
    };
    let said = helped_knowing("vita show --help", &own).stdout;
    assert_eq!(
        said,
        "Usage:  omni vita show [OPTIONS]\n\
         \n\
         How the machine is\n\
         \n\
         Examples:\n  \
           omni vita show  Runs health\n\
         \n\
         Options:\n  \
           --since WHEN  How far back to look\n\
         \n\
         Run 'omni --help' for the options every command takes.\n"
    );
}

#[test]
fn an_example_a_command_gives_no_words_for_is_drawn_as_its_line_alone() {
    // mycelium declares each example as the line to type and no words
    // for it, so the line stands alone, with no gap trailing it.
    let own = Own {
        examples: entries(&[
            ("mycelium cells", ""),
            ("mycelium cells --standing live", ""),
        ]),
        ..cells_own()
    };
    let said = helped_knowing("mycelium session list --help", &own).stdout;
    assert!(
        said.contains(
            "Examples:\n  \
               omni mycelium session list  Runs mycelium cells\n  \
               omni mycelium session list --standing live\n\n"
        ),
        "{said}"
    );
}

#[test]
fn what_a_command_says_of_itself_never_reaches_omnis_own_record() {
    // A script reads `--help --format json`, and commands-agree does:
    // main asks no command for that form (resolve.rs, help_asked_of),
    // so the record is the table's alone, on every machine.
    let line = "mycelium session list --help --format json";
    assert_eq!(
        help_knowing(&core(), &typed(line), None).json(),
        help_for(&core(), &typed(line)).json()
    );
}
