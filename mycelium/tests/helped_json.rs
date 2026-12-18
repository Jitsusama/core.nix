//! What `mycelium --help --format json` and each command's own help
//! print where a program asks: one line of JSON, the terminal kit's
//! `help/1`, as core.nix's docs/commands.md has a help answer. Every
//! command and every group answers a record under its own name, made
//! of what its help says: the line to type, its first line, its
//! example, the words it takes, the commands it lists and its own
//! options. The options every command takes are the root's alone. The
//! words that ask it, `--format json`, `--format jsonl` and `--json`,
//! are read only on a line that asks for help and only before a `--`:
//! any other line ends as it did, and a help asked without them
//! prints as it did.

use std::process::Output;

use no_realm::mycelium;
use serde_json::{Value, json};

mod no_realm;

/// What `made` says of a help flag beside another word of its own.
const MADE_HELPED_BESIDE_A_WORD: &str = "mycelium: a help flag beside another word of made's is \
    no call, so no node is asked: after two dashes a place is a place whatever it is, \
    `mycelium made --by WORDS -- PLACE SAID`\n";

/// `mycelium lend cut --help`, whole, as a person reads it through a
/// pipe.
const LEND_CUT_HELPED: &str = "\
Usage: mycelium lend cut [OPTIONS] [MACHINE]

Cuts a machine off from this machine's lend, at once.

Arguments:
  [MACHINE]
          The machine, by its name on the realm

Example:
  mycelium lend cut agents-1

Options:
      --all
          Every machine this one lends to

  -h, --help
          Print help (see a summary with '-h')

Each lend it asks from now is refused, and each it is being
answered ends within a second; `--all` cuts every machine.
It holds until `lend uncut`.

Run 'mycelium --help' for the options every command takes.
";

/// How `words` ended, and what they printed into pipes.
fn ran(words: &[&str]) -> Output {
    mycelium(words).output().expect("mycelium runs")
}

/// What `words` print into a pipe, the command having ended well with
/// nothing said on stderr.
fn piped(words: &[&str]) -> String {
    let ran = ran(words);
    assert!(ran.status.success(), "{words:?} ends well: {ran:?}");
    assert!(
        ran.stderr.is_empty(),
        "{words:?} says it on stdout: {ran:?}"
    );
    String::from_utf8(ran.stdout).expect("its answer is text")
}

/// What `words` said on stderr, asked wrongly: ended 64 with nothing
/// on stdout.
fn refused(words: &[&str]) -> String {
    let ran = ran(words);
    assert_eq!(ran.status.code(), Some(64), "{words:?} ends 64: {ran:?}");
    assert!(ran.stdout.is_empty(), "{words:?} answers nothing: {ran:?}");
    String::from_utf8(ran.stderr).expect("its refusal is text")
}

#[test]
fn the_words_that_ask_json_are_refused_where_no_help_is_asked() {
    assert_eq!(
        refused(&["vita", "--format", "json"]),
        "✕ unexpected argument '--format' found\n  try  mycelium vita --help\n"
    );
    assert_eq!(
        refused(&["lend", "--json"]),
        "✕ unexpected argument '--json' found\n  try  mycelium lend --help\n"
    );
    assert!(
        refused(&["lend", "serve", "--format=jsonl"]).contains("unexpected argument '--format"),
        "joined to its value too"
    );
}

#[test]
fn a_wrong_line_beside_the_words_that_ask_json_is_refused_as_any_is() {
    let said = refused(&["cellz", "--help", "--format", "json"]);
    assert!(
        said.contains("unrecognized subcommand 'cellz'"),
        "clap's own words: {said}"
    );
}

#[test]
fn words_after_two_dashes_are_a_programs_and_never_ask_a_help_as_json() {
    assert_eq!(
        piped(&["run", "--help", "--", "true", "--format", "json"]),
        piped(&["run", "--help"]),
        "a help asked before them is the help a person reads"
    );
    let its_own = ran(&["run", "--", "true", "--help", "--format", "json"]);
    let plain = ran(&["run", "--", "true"]);
    assert_eq!(
        (its_own.status.code(), &its_own.stdout, &its_own.stderr),
        (plain.status.code(), &plain.stdout, &plain.stderr),
        "a program's own help flag asks mycelium nothing"
    );
    assert!(its_own.stdout.is_empty(), "and no help is printed");
}

#[test]
fn a_help_asked_with_no_word_for_json_prints_as_a_person_reads_it() {
    assert_eq!(piped(&["lend", "cut", "--help"]), LEND_CUT_HELPED);
    let cells = piped(&["cells", "--help"]);
    assert!(cells.starts_with("Usage: mycelium cells"), "{cells}");
    for form in ["text", "yaml"] {
        assert_eq!(
            piped(&["cells", "--help", "--format", form]),
            cells,
            "nor does --format {form} after it change it"
        );
    }
}

#[test]
fn made_refuses_a_help_flag_beside_a_makers_word_whatever_asks_json() {
    for words in [
        &["made", "--by", "X", "--json", "-h", "stopped"][..],
        &["made", "--by", "X", "--help", "--format", "json"],
        &["made", "--format=json", "--by", "X", "--help"],
    ] {
        assert_eq!(refused(words), MADE_HELPED_BESIDE_A_WORD, "{words:?}");
    }
    let past = [
        "made", "--by", "X", "--", "wren-7", "stopped", "--help", "--format", "json",
    ];
    assert!(
        refused(&past).contains("unexpected argument '--help' found"),
        "and one after the two dashes is no flag at all"
    );
}

/// The record `words` are answered with: one line of JSON that says
/// it is `help/1`, the command having ended well with nothing said on
/// stderr.
fn record(words: &[&str]) -> Value {
    let said = piped(words);
    let line = said
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("{words:?} ends its answer: {said:?}"));
    assert!(!line.contains('\n'), "{words:?} answers one line: {said}");
    let record: Value = serde_json::from_str(line)
        .unwrap_or_else(|error| panic!("{words:?} answers JSON ({error}): {said}"));
    assert_eq!(record["schema"], "help/1", "{words:?}: {said}");
    record
}

/// The record of the command `path` names, asked as omni asks it:
/// the command's words, then `--help --format json`.
fn record_of(path: &[&str]) -> Value {
    record(&[path, &["--help", "--format", "json"]].concat())
}

/// The names of the entries `record` lists under `key`, each entry a
/// name and words, both text.
fn names(record: &Value, key: &str) -> Vec<String> {
    let entries = record[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is a list: {record}"));
    entries
        .iter()
        .map(|entry| {
            assert!(entry["words"].is_string(), "{key} says words: {entry}");
            let name = entry["name"].as_str();
            name.unwrap_or_else(|| panic!("{key} names each: {entry}"))
                .to_owned()
        })
        .collect()
}

/// The line to type that `help`, a help as a person reads it, opens
/// with, on one line.
fn usage_said(help: &str) -> String {
    let lines: Vec<&str> = help.lines().take_while(|line| !line.is_empty()).collect();
    let usage = lines.join(" ");
    let usage = usage.split_whitespace().collect::<Vec<_>>().join(" ");
    usage
        .strip_prefix("Usage: ")
        .unwrap_or_else(|| panic!("a help opens with the line to type: {help}"))
        .to_owned()
}

/// The long flags `help`, a help as a person reads it, lists among
/// its options, clap's own `--help` aside: each on a line that opens
/// with it where an option's name stands.
fn flags_listed(help: &str) -> Vec<String> {
    let options = help.lines().skip_while(|line| !line.ends_with("Options:"));
    options
        .filter_map(|line| {
            let named = line.trim_start();
            let inset = line.len() - named.len();
            let long = named.split(", ").last()?.strip_prefix("--")?;
            (inset == 2 || inset == 6).then(|| long.split(' ').next().unwrap_or(long))
        })
        .filter(|long| *long != "help")
        .map(|long| format!("--{long}"))
        .collect()
}

/// The long flag an option's `name` holds, as `--output` of `-o,
/// --output FORMAT`.
fn flag(name: &str) -> String {
    let long = name.split(' ').find(|word| word.starts_with("--"));
    long.unwrap_or_else(|| panic!("{name:?} has a long flag"))
        .to_owned()
}

#[test]
fn a_commands_help_asked_as_json_is_one_record_of_what_its_help_says() {
    let cells = record_of(&["cells"]);
    assert_eq!(cells["name"], "mycelium cells");
    assert_eq!(cells["usage"], "mycelium cells [OPTIONS] [WORDS]...");
    assert_eq!(cells["group"], false, "it lists no commands");
    assert_eq!(cells["about"], "Lists the cells, or says what one is");
    assert_eq!(
        cells["examples"],
        json!([{"name": "mycelium cells HARBOR", "words": ""}]),
        "its one example, as the line to type"
    );
    assert_eq!(
        cells["arguments"],
        json!([{"name": "[WORDS]...", "words": "The cell, such as `HARBOR` or `skiff`"}]),
        "the words it takes, as its help draws them"
    );
    assert_eq!(cells["commands"], json!([]));
    assert_eq!(cells["aliases"], json!(["cell"]));
    assert_eq!(cells["formats"], json!(["text", "json"]), "what -o takes");
    let exits: Vec<(u64, &str)> = cells["exits"]
        .as_array()
        .expect("its exits")
        .iter()
        .map(|exit| {
            assert!(exit["words"].is_string(), "an exit says what it is: {exit}");
            (
                exit["code"].as_u64().expect("a code"),
                exit["kind"].as_str().expect("a kind"),
            )
        })
        .collect();
    assert_eq!(exits, [(0, "done"), (1, "failed"), (64, "usage")]);
}

#[test]
fn a_record_names_each_option_its_help_lists_in_the_kits_notation() {
    let cells = record_of(&["cells"]);
    let options = names(&cells, "options");
    for named in ["--standing STANDING", "-w, --watch", "-o, --output FORMAT"] {
        assert!(
            options.iter().any(|option| option == named),
            "{named:?} is named so: {options:?}"
        );
    }
    let watch = cells["options"]
        .as_array()
        .expect("its options")
        .iter()
        .find(|option| option["name"] == "-w, --watch")
        .expect("its watch");
    assert_eq!(
        watch["words"], "Redraws it in place every two seconds, until stopped",
        "what its help says of it, on one line"
    );
    for command in ["cells", "sprout", "send", "holds"] {
        let options = names(&record_of(&[command]), "options");
        let flags: Vec<String> = options.iter().map(|option| flag(option)).collect();
        assert_eq!(
            flags,
            flags_listed(&piped(&[command, "--help"])),
            "{command}'s record lists the options its --help lists, in its order, \
             those its -h leaves out among them, and not --help"
        );
    }
}

#[test]
fn the_options_every_command_takes_are_in_the_roots_record_alone() {
    let root = record_of(&[]);
    assert_eq!(
        names(&root, "options"),
        [
            "--realm REALM",
            "--socket SOCKET",
            "-h, --help",
            "-V, --version"
        ],
    );
    for command in [&["cells"][..], &["lend"], &["lend", "serve"]] {
        let options = names(&record_of(command), "options");
        let shared: Vec<&String> = options
            .iter()
            .filter(|option| {
                ["--realm", "--socket", "--help", "--version"]
                    .iter()
                    .any(|shared| option.contains(shared))
            })
            .collect();
        assert!(shared.is_empty(), "{command:?} lists its own: {shared:?}");
    }
}

#[test]
fn the_roots_record_lists_its_commands_in_the_order_its_help_does() {
    let root = record_of(&[]);
    assert_eq!(root["name"], "mycelium");
    assert_eq!(root["usage"], "mycelium [OPTIONS] [COMMAND]");
    assert_eq!(root["group"], true, "bare, it answers its help");
    assert_eq!(root["about"], "A nimble core for agent networks");
    assert_eq!(
        root["examples"],
        json!([{"name": "mycelium networks", "words": ""}])
    );
    let help = piped(&["--help"]);
    let listed: Vec<&str> = help
        .lines()
        .skip_while(|line| !line.starts_with("Usage:"))
        .take_while(|line| !line.ends_with("Options:"))
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' '))
        .filter_map(|line| line.split(' ').next())
        .filter(|name| *name != "mycelium")
        .collect();
    assert!(listed.len() > 60, "the help lists its commands: {help}");
    assert_eq!(names(&root, "commands"), listed);
    assert_eq!(root["commands"][0]["name"], "sessions");
    assert!(
        root["commands"]
            .as_array()
            .expect("its commands")
            .iter()
            .all(|command| command["words"]
                .as_str()
                .is_some_and(|said| !said.is_empty())),
        "each with its first line"
    );
}

#[test]
fn every_command_and_group_answers_a_record_under_its_own_name() {
    let mut levels = vec![(Vec::<String>::new(), record_of(&[]))];
    let mut answered = 0;
    while let Some((path, level)) = levels.pop() {
        let typed = ["mycelium".to_owned()]
            .into_iter()
            .chain(path.iter().cloned())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(level["name"], *typed, "a record is its own command's");
        answered += 1;
        let commands = names(&level, "commands");
        assert_eq!(
            level["group"],
            !commands.is_empty(),
            "{typed} is a group where it lists commands"
        );
        assert!(
            !commands.iter().any(|command| command == "help"),
            "{typed} lists its own commands, not clap's help: {commands:?}"
        );
        if commands.is_empty() {
            let examples = names(&level, "examples");
            assert_eq!(examples.len(), 1, "{typed}, a leaf, says its example");
            assert!(
                path.iter().all(|word| examples[0].contains(word.as_str())),
                "{typed}'s example types it: {examples:?}"
            );
        }
        assert!(
            level["exits"]
                .as_array()
                .is_some_and(|exits| !exits.is_empty()),
            "{typed} says its exits"
        );
        let words: Vec<&str> = path.iter().map(String::as_str).collect();
        let by_help = [&["help"], &words[..]].concat();
        assert_eq!(
            record(&[&by_help[..], &["--format", "json"]].concat()),
            level,
            "`mycelium help` before {typed}'s words answers the same"
        );
        assert_eq!(
            level["usage"],
            *usage_said(&piped(&by_help)),
            "{typed}'s line to type is the one its help opens with"
        );
        // A level that takes a word before its commands reads the
        // next word as that one, so those under it are asked by
        // `help` and their words.
        let takes_a_word = !names(&level, "arguments").is_empty();
        for command in commands {
            let below: Vec<String> = path.iter().cloned().chain([command]).collect();
            let words: Vec<&str> = below.iter().map(String::as_str).collect();
            let record = if takes_a_word {
                record(&[&["help"], &words[..], &["--format", "json"]].concat())
            } else {
                record_of(&words)
            };
            levels.push((below, record));
        }
    }
    assert!(answered > 80, "every level was asked: {answered}");
}

#[test]
fn a_command_under_a_level_that_takes_a_word_answers_typed_after_one() {
    let say = record(&["web", "HARBOR", "say", "--help", "--format", "json"]);
    assert_eq!(say["name"], "mycelium web say");
    let web = record_of(&["web"]);
    assert_eq!(web["group"], true);
    assert_eq!(names(&web, "arguments"), ["<QUEST>"]);
    assert_eq!(names(&web, "commands"), ["say", "tie", "settle", "fold"]);
}

#[test]
fn each_way_of_asking_a_help_as_json_answers_the_one_record() {
    let asked = record_of(&["cells"]);
    for words in [
        &["cells", "--help", "--format=json"][..],
        &["cells", "--help", "--format", "jsonl"],
        &["cells", "--help", "--format=jsonl"],
        &["cells", "--help", "--json"],
        &["cells", "-h", "--format", "json"],
        &["cells", "--format", "json", "--help"],
        &["--format", "json", "cells", "--help"],
        &["--json", "cells", "-h"],
        &["cell", "--json", "--help"],
        &["help", "cells", "--json"],
    ] {
        assert_eq!(record(words), asked, "{words:?}");
    }
}

#[test]
fn a_help_asked_as_json_past_a_routes_own_flags_is_the_commands_record() {
    let send = record(&[
        "send",
        "--intent",
        "fyi",
        "--proposes",
        "--help",
        "--format",
        "json",
    ]);
    assert_eq!(send["name"], "mycelium send");
    assert_eq!(send, record_of(&["send"]));
}

#[test]
fn a_usage_and_an_example_said_over_two_lines_are_each_one_line_of_a_record() {
    let send = record_of(&["send"]);
    assert_eq!(
        send["usage"],
        "mycelium send [OPTIONS] --text <TEXT> <--from <FROM>|--program <LABEL>> <GROUPS>..."
    );
    assert_eq!(
        send["examples"][0]["name"],
        "echo merged | mycelium send --from HARBOR --text - peer.kelp01"
    );
}

#[test]
fn made_asked_its_help_as_json_and_nothing_else_answers_its_record() {
    for words in [
        &["made", "--help", "--format", "json"][..],
        &["made", "--json", "--help"],
        &["made", "-h", "--format=jsonl"],
    ] {
        assert_eq!(record(words)["name"], "mycelium made", "{words:?}");
    }
}
