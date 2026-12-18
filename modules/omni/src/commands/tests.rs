use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;

use serde_json::Value;
use terminal_kit::{Ending, Environment, Exit, run, run_os};

use super::{answer, help_for, help_knowing};
use crate::own::Own;
use crate::testing::{core, words};

/// What the kit answers a line, never starting omni's body, given the
/// help omni gives it for that line. Into a pipe, so help is set at the
/// 80 columns commands-agree reads it at.
fn helped(line: &str) -> Ending {
    let table = core();
    run(
        &help_for(&table, &typed(line)),
        "1.0",
        &Environment::of([false; 3], &[]),
        words(line),
        |_| panic!("{line} started omni's body"),
    )
}

/// A line as the system gives omni its words.
fn typed(line: &str) -> Vec<OsString> {
    words(line).into_iter().map(OsString::from).collect()
}

/// The command omni's body becomes for a line the kit has read.
fn answered(line: &str) -> Result<Vec<String>, (Exit, String)> {
    let table = core();
    let help = help_for(&table, &typed(line));
    let mut seen = None;
    let ending = run(
        &help,
        "1.0",
        &Environment::of([false; 3], &[]),
        words(line),
        |context| {
            seen = Some(answer(&table, context)?);
            Ok(())
        },
    );
    seen.ok_or((ending.exit, ending.stderr))
}

/// The help/1 record a line's help answers.
fn record(line: &str) -> Value {
    let ending = helped(&format!("{line} --help --format json"));
    serde_json::from_str(&ending.stdout)
        .unwrap_or_else(|error| panic!("{line} --help answered no JSON: {error}"))
}

/// The words a help/1 record lists under it, each by its first word.
fn listed(record: &Value) -> Vec<String> {
    record["commands"]
        .as_array()
        .unwrap_or_else(|| panic!("no commands: {record}"))
        .iter()
        .filter_map(|entry| entry["name"].as_str()?.split(' ').next().map(str::to_owned))
        .collect()
}

/// Every group omni has, as the words typed for it: the root, each part,
/// and each noun with actions under its part.
fn groups() -> Vec<String> {
    let mut groups = vec![String::new()];
    for part in &core().parts {
        groups.push(part.name.clone());
        for noun in part.nouns.iter().filter(|noun| noun.whole.is_none()) {
            if noun.name != part.name {
                groups.push(format!("{} {}", part.name, noun.name));
            }
        }
    }
    groups
}

#[test]
fn every_action_answers_help_under_its_path_saying_what_it_runs() {
    let table = core();
    for part in &table.parts {
        for noun in &part.nouns {
            let path = if noun.name == part.name {
                part.name.clone()
            } else {
                format!("{} {}", part.name, noun.name)
            };
            for action in &noun.actions {
                let line = format!("{path} {}", action.name);
                let json = record(&line);
                assert_eq!(json["name"], format!("omni {line}"), "{line}");
                let says = format!("runs {}", action.runs.join(" "));
                assert!(
                    json["examples"]
                        .as_array()
                        .is_some_and(|examples| examples.iter().any(|e| e["words"] == says)),
                    "{line} doesn't say it {says}: {json}"
                );
            }
        }
    }
}

#[test]
fn omnis_help_lists_status_help_the_parts_and_completion_alone() {
    let table = core();
    let root = record("");
    let mut want = vec!["status".to_owned(), "help".to_owned()];
    want.extend(table.parts.iter().map(|part| part.name.clone()));
    // The kit lists the leaf that writes Tab's script last, as it does
    // for every command that completes (terminal-kit, Help::completes).
    want.push("completion".to_owned());
    assert_eq!(listed(&root), want, "{root}");
    assert_eq!(root["group"], true, "{root}");
}

#[test]
fn omnis_help_opens_each_part_with_its_plain_word() {
    // Joel keeps the Latin names ("keep the latin names!", 2026-12-01),
    // so each part's line says in a plain word what it holds.
    let said = helped("--help").stdout;
    for (part, plain) in [
        ("mycelium", "Agents:"),
        ("solum", "Machines:"),
        ("arboretum", "Code:"),
        ("radix", "Home network and accounts:"),
        ("flumen", "Logs:"),
        ("vita", "Health:"),
    ] {
        assert!(
            said.lines()
                .any(|line| line.trim_start().starts_with(part) && line.contains(plain)),
            "{part} isn't listed as {plain}: {said}"
        );
    }
}

#[test]
fn each_part_lists_its_nouns_and_the_actions_of_one_it_shares_a_name_with() {
    for part in &core().parts {
        let mut want: Vec<String> = part
            .noun(&part.name)
            .map(|own| {
                own.actions
                    .iter()
                    .map(|action| action.name.clone())
                    .collect()
            })
            .unwrap_or_default();
        want.extend(
            part.nouns
                .iter()
                .filter(|noun| noun.name != part.name)
                .map(|noun| noun.name.clone()),
        );
        let mut got = listed(&record(&part.name));
        got.sort();
        want.sort();
        assert_eq!(got, want, "{}", part.name);
    }
}

#[test]
fn every_help_that_lists_commands_fits_a_screen() {
    // commands-agree's screen: 24 lines, or 32 at the root, 80 wide.
    for group in groups() {
        let said = helped(&format!("{group} --help")).stdout;
        let lines = said.trim_end().lines().count();
        let most = if group.is_empty() { 32 } else { 24 };
        assert!(
            lines <= most,
            "omni {group} --help is {lines} lines: {said}"
        );
        assert!(
            said.lines().all(|line| line.chars().count() <= 80),
            "omni {group} --help runs past 80 columns: {said}"
        );
    }
}

#[test]
fn every_group_typed_bare_answers_its_help_alone() {
    // Old words and a noun typed without its part are groups too.
    let mut bare = groups();
    bare.extend(["cell", "cells", "sessions", "mycelium cell", "disk"].map(str::to_owned));
    for group in bare {
        let alone = helped(&group);
        let asked = helped(&format!("{group} --help"));
        assert_eq!(alone.exit, Exit::Done, "omni {group}: {}", alone.stderr);
        assert_eq!(alone.stderr, "", "omni {group} said more than its help");
        assert_eq!(alone.stdout, asked.stdout, "omni {group} isn't its --help");
    }
}

#[test]
fn a_group_typed_bare_asked_for_json_is_refused() {
    for group in ["", "solum", "mycelium session", "vita", "cells"] {
        let asked = helped(&format!("{group} --json"));
        assert_eq!(
            asked.exit,
            Exit::Usage,
            "omni {group} --json: {}",
            asked.stdout
        );
        assert_eq!(asked.stdout, "", "omni {group} --json answered something");
    }
}

#[test]
fn help_before_a_line_answers_as_help_after_it() {
    for line in ["solum", "solum disk", "mycelium session list", "status"] {
        assert_eq!(
            helped(&format!("help {line}")).stdout,
            helped(&format!("{line} --help")).stdout,
            "omni help {line}"
        );
    }
}

#[test]
fn a_mistyped_word_at_any_level_is_refused_with_the_line_put_right() {
    for (line, right) in [
        ("statsu", "omni status"),
        ("slum", "omni solum"),
        ("solum dsk", "omni solum disk"),
        ("mycelium session lst", "omni mycelium session list"),
        ("vita memroy", "omni vita memory"),
    ] {
        let refused = helped(line);
        assert_eq!(refused.exit, Exit::Usage, "{line}");
        let tried = |said: &str| said.trim().strip_prefix("try").map(str::trim) == Some(right);
        assert!(
            refused.stderr.lines().any(tried),
            "{line} wasn't put right as {right}: {}",
            refused.stderr
        );
    }
}

#[test]
fn a_noun_or_action_answers_by_the_word_it_went_by() {
    // `cell` was `session`'s word until 2 December 2026, and `call` was
    // vita's `call-load`; neither is listed, both still answer.
    assert_eq!(record("cell list")["name"], "omni cell list");
    assert_eq!(record("vita call")["name"], "omni vita call");
    let mycelium = listed(&record("mycelium"));
    assert!(
        mycelium.contains(&"session".to_owned()) && !mycelium.contains(&"cell".to_owned()),
        "{mycelium:?}"
    );
    let vita = listed(&record("vita"));
    assert!(
        vita.contains(&"call-load".to_owned()) && !vita.contains(&"call".to_owned()),
        "{vita:?}"
    );
}

#[test]
fn a_noun_a_part_held_before_answers_under_it_unlisted() {
    // lan, wifi and key were solum's until 2 December 2026.
    assert_eq!(record("solum lan")["name"], "omni solum lan");
    assert_eq!(record("solum key list")["name"], "omni solum key list");
    let solum = listed(&record("solum"));
    for moved in ["lan", "wifi", "key"] {
        assert!(!solum.contains(&moved.to_owned()), "{moved}: {solum:?}");
        assert!(
            listed(&record("radix")).contains(&moved.to_owned()),
            "{moved}"
        );
    }
}

#[test]
fn every_help_of_omnis_says_the_code_it_passes_on_once() {
    // A group runs nothing of its own, so its help passes no code on;
    // each that becomes a command says that command's once. Codes are in
    // help's record, not its text, so the record is what's read.
    for (line, passed) in [
        ("--help", 1),
        ("mycelium session --help", 0),
        ("mycelium session list --help", 1),
        ("radix eero --help", 1),
    ] {
        let ending = helped(&format!("{line} --json"));
        assert_eq!(
            ending.stdout.matches("own code").count(),
            passed,
            "{line} says the code it passes on {passed} times: {}",
            ending.stdout
        );
    }
}

#[test]
fn a_word_cut_short_by_a_script_is_refused_with_the_line_spelt_whole() {
    let ending = helped("mycelium session lis");
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stderr);
    assert!(
        ending.stderr.contains("lis is short for list"),
        "{}",
        ending.stderr
    );
    assert!(
        ending.stderr.contains("try  omni mycelium session list"),
        "{}",
        ending.stderr
    );
}

#[test]
fn omni_says_of_two_short_words_what_the_page_copies() {
    // docs/commands.md, Short Words, copies these two answers, and no
    // test reads it: a word listed under omni that begins with s changes
    // the first, and whoever mends this mends the page's copy with it.
    let ending = helped("s");
    assert_eq!(ending.exit, Exit::Usage);
    assert_eq!(
        ending.stderr,
        "\u{2715} s is short for both status and solum\n  \
         a short word has to fit one command\n  try  omni --help\n"
    );
    let ending = helped("so ma li");
    assert_eq!(ending.exit, Exit::Usage);
    assert_eq!(
        ending.stderr,
        "\u{2715} so is short for solum\n  \
         a short word is read only at a terminal, so no script depends on one\n  \
         try  omni solum machine list\n"
    );
}

#[test]
fn omni_status_runs_system_status_and_passes_on_what_the_kit_took() {
    assert_eq!(answered("status"), Ok(words("system status")));
    assert_eq!(
        answered("status --json"),
        Ok(words("system status --format json"))
    );
    for line in ["-v status", "status --verbose"] {
        assert_eq!(
            answered(line),
            Ok(words("system status --verbose")),
            "{line}: the kit took the flag and omni didn't give it back"
        );
    }
}

#[test]
fn a_noun_run_whole_runs_its_command_alone() {
    assert_eq!(answered("eero"), Ok(words("eero")));
    assert_eq!(answered("radix eero"), Ok(words("eero")));
}

#[test]
fn a_flag_before_a_bare_noun_is_refused_saying_no_value_back() {
    for line in ["-n disk", "-wREASON disk", "--why=REASON disk"] {
        let refused = helped(line);
        assert_eq!(refused.exit, Exit::Usage, "{line}: {}", refused.stdout);
        assert!(
            !refused.stderr.contains("REASON"),
            "{line} said its value back: {}",
            refused.stderr
        );
    }
}

#[test]
fn a_refused_flag_before_a_word_no_route_answers_goes_unsaid() {
    for line in ["secret -wREASON akk", "cell -wREASON lst", "-wREASON cll"] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && ending.stderr.contains("not said here"),
            "{line} said its value back: {}",
            ending.stderr
        );
    }
}

#[test]
fn words_past_two_dashes_after_a_mistyped_word_go_unsaid() {
    // They're for the command omni would have run, a reason among them,
    // so the refusal says none of them back.
    for line in [
        "secret akk -- --item REF --why REASON",
        "cll -- --why REASON",
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && !ending.stderr.contains("REF"),
            "{line} said back what followed --: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_line_meant_for_a_secret_says_none_of_its_words_back() {
    // secret-asks keeps its own words unsaid, since they name a 1Password
    // item and why it's wanted, so omni's refusal of a line meant for it
    // says none back either, whichever of its words is mistyped.
    for line in [
        "mycelium secret akk REF REASON",
        "secret akk REF REASON",
        "mycelium secre ask REF REASON",
        "mycelum secret ask REF REASON",
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && !ending.stderr.contains("REF"),
            "{line} said its words back: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_mistyped_word_near_help_ahead_of_a_secret_says_none_of_its_words_back() {
    // `help` is a word the root lists with no help of its own, so the kit
    // has no level to ask whether what follows may be said back. What
    // follows here is a secret's, so none of it may be.
    for line in [
        "hepl mycelium secret ask REF REASON",
        "hepl secret ask REF REASON",
        "hlep mycelium secret ask REF REASON",
        "hel mycelium secret ask REF REASON",
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && !ending.stderr.contains("REF"),
            "{line} said its words back: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_mistyped_word_near_a_leaf_ahead_of_a_secret_says_none_of_its_words_back() {
    // status and completion are leaves that keep nothing unsaid, but the
    // words after a mistyped one name a secret's line from the root, so
    // none of them may be said back, whole or cut short.
    for line in [
        "statsu mycelium secret ask REF REASON",
        "statsu secret ask REF REASON",
        "stat mycelium secret ask REF REASON",
        "completoin mycelium secret ask REF REASON",
        "statsu mycelium secrte ask REF REASON",
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        assert!(
            !ending.stderr.contains("REASON") && !ending.stderr.contains("REF"),
            "{line} said its words back: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_mistyped_word_ahead_of_plain_words_is_put_right_whole() {
    // Nothing here may be a secret's, so the line put right keeps every
    // word typed.
    for (line, put) in [
        ("hepl solum disk", "omni help solum disk"),
        ("solmu disk", "omni solum disk"),
        ("mycelium sesion list", "omni mycelium session list"),
    ] {
        let ending = helped(line);
        assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stderr);
        let tried = |said: &str| said.trim().strip_prefix("try").map(str::trim) == Some(put);
        assert!(
            ending.stderr.lines().any(tried),
            "{line}: {}",
            ending.stderr
        );
    }
}

#[test]
fn a_misspelt_part_holding_a_secret_is_put_right_to_its_help() {
    // What follows a misspelt mycelium may be a secret's, so the kit says
    // none of it back and the line put right is mycelium's own help.
    let ending = helped("mycelum session list");
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stderr);
    let tried =
        |said: &str| said.trim().strip_prefix("try").map(str::trim) == Some("omni mycelium --help");
    assert!(
        ending.stderr.contains("did you mean mycelium?") && ending.stderr.lines().any(tried),
        "{}",
        ending.stderr
    );
}

#[test]
fn a_line_holding_a_word_that_isnt_text_says_none_back() {
    // No flag here is refused, so only the word that isn't text keeps the
    // line unsaid.
    let table = core();
    let line = vec![
        OsString::from("cell"),
        OsString::from("end"),
        OsString::from_vec(b"--why=caf\xe9".to_vec()),
    ];
    let ending = run_os(
        &help_for(&table, &line),
        "1.0",
        &Environment::of([false; 3], &[]),
        line.clone(),
        |_| panic!("a word that isn't text started omni's body"),
    );
    assert_eq!(ending.exit, Exit::Usage, "{}", ending.stderr);
    assert!(
        !ending.stderr.contains("caf") && !ending.stderr.contains("why="),
        "a line with a word that isn't text said its words: {}",
        ending.stderr
    );
}

#[test]
fn a_line_with_only_flags_omni_takes_still_says_the_word_it_refuses() {
    let ending = helped("--json session lst");
    assert!(
        ending.stderr.contains("lst"),
        "the mistyped word went unsaid: {}",
        ending.stderr
    );
}

#[test]
fn tab_after_a_word_begun_offers_what_help_lists_there() {
    for (line, offered) in [
        ("__complete -- my", "mycelium\t"),
        ("__complete -- mycelium se", "session\t"),
    ] {
        let ending = helped(line);
        assert!(
            ending.stdout.lines().any(|said| said.starts_with(offered)),
            "{line} didn't offer {offered:?}: {:?}",
            ending.stdout
        );
    }
}

/// The words Tab offers after `typed`, with nothing of the next begun,
/// leaving out the flags, which Tab offers only once a dash is typed.
fn tabbed(typed: &str) -> Vec<String> {
    let table = core();
    let mut line = words(&format!("__complete -- {typed}"));
    line.push(String::new());
    let asked: Vec<OsString> = line.iter().map(OsString::from).collect();
    let ending = run(
        &help_for(&table, &asked),
        "1.0",
        &Environment::of([false; 3], &[]),
        line,
        |_| panic!("Tab after {typed:?} started omni's body"),
    );
    assert_eq!(
        ending.exit,
        Exit::Done,
        "Tab after {typed:?}: {}",
        ending.stderr
    );
    ending
        .stdout
        .lines()
        .filter_map(|said| said.split('\t').next())
        .filter(|word| !word.starts_with('-'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn tab_at_every_group_offers_exactly_what_its_help_lists() {
    // Tab is answered from help, so a word help lists that Tab leaves out,
    // or one Tab offers that help doesn't list, is drift between them.
    for group in groups() {
        let mut offered = tabbed(&group);
        let mut lists = listed(&record(&group));
        offered.sort();
        lists.sort();
        assert_eq!(offered, lists, "Tab after {group:?} differs from its help");
    }
}

#[test]
fn omni_writes_a_zsh_completion_that_asks_omni() {
    let ending = helped("completion zsh");
    assert!(
        ending.stdout.starts_with("#compdef omni\n"),
        "no zsh completion for omni: {:?}",
        ending.stdout
    );
}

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
