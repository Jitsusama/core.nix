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
