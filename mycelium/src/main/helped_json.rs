//! A command's help as a program reads it: one line of JSON, the
//! terminal kit's `help/1`, as core.nix's docs/commands.md has
//! `--help --format json` answer at every level. A line that asks
//! for help and, before any `--`, says `--format json`, `--format
//! jsonl` or `--json` is answered with the record of the command it
//! names, where the same line without those words is answered with
//! its help as a person reads it. Each record is made from what the
//! command declares to clap and nothing else, so no help is written
//! twice: its name, the line to type, its first line, its example,
//! the words it takes, the commands it lists and its own options.
//! The options every command takes are in the root's record alone,
//! as the root's help alone lists them. The cases are
//! `tests/helped_json.rs`'s, which run the command through a pipe.

use std::ffi::OsStr;

use serde_json::{Value, json};
use terminal_kit::Exit;

use super::helped;

/// What a record says it is, as the kit's own does.
const SCHEMA: &str = "help/1";

/// What opens an example where a command declares one.
const EXAMPLE: &str = "Example:\n";

/// The codes the command itself ends with, whichever of its commands
/// was asked: clap declares none, so a record says these and no code
/// one command alone ends with.
const EXITS: [Exit; 3] = [Exit::Done, Exit::Failed, Exit::Usage];

/// Whether `value` is a form `--format` names that is JSON.
fn is_json(value: &OsStr) -> bool {
    value == "json" || value == "jsonl"
}

/// `words`, a command line, less the words before any `--` that ask
/// for JSON by docs/commands.md's names: `--json`, and `--format`
/// with `json` or `jsonl`, as its next word or after an equals sign.
/// None where the line holds none of them. A word after `--` is the
/// program's or the person's own, and is never set aside.
pub(super) fn less_its_form<Word: AsRef<OsStr>>(
    words: impl IntoIterator<Item = Word>,
) -> Option<Vec<Word>> {
    let mut words = words.into_iter();
    let mut kept = Vec::new();
    let mut asked = false;
    while let Some(word) = words.next() {
        let said = word.as_ref();
        if said == "--" {
            kept.push(word);
            kept.extend(words);
            break;
        }
        let joined = said
            .to_str()
            .and_then(|said| said.strip_prefix("--format="))
            .is_some_and(|value| is_json(OsStr::new(value)));
        if said == "--json" || joined {
            asked = true;
        } else if said == "--format" {
            match words.next() {
                Some(value) if is_json(value.as_ref()) => asked = true,
                Some(value) => kept.extend([word, value]),
                None => kept.push(word),
            }
        } else {
            kept.push(word);
        }
    }
    asked.then_some(kept)
}

/// `root` with the help of every command under it, and its own, set
/// to that command's record, so that clap answers a help asked of
/// any of them with it: on stdout, ending done, as it answers any
/// help.
pub(super) fn laid(mut root: clap::Command) -> clap::Command {
    // Built, each command has its place in the line typed.
    root.build();
    let record = record(&mut root, true);
    root.override_help(record.to_string())
        .mut_subcommands(recorded)
}

/// `command`, one below the root, and each under it, its help set to
/// its record. The options every command takes are left out of it as
/// its help leaves them out, so its line to type is its help's.
fn recorded(command: clap::Command) -> clap::Command {
    // clap's own `help`, which answers with the help of the command
    // named after it.
    if command.get_name() == "help" {
        return command;
    }
    let mut command = command.mut_args(|option| {
        if option.is_global_set() {
            option.hide(true)
        } else {
            option
        }
    });
    let record = record(&mut command, false);
    command
        .override_help(record.to_string())
        .mut_subcommands(recorded)
}

/// A name and what is said of it, as a record lists each thing.
fn entry(name: &str, words: &str) -> Value {
    json!({"name": name, "words": words})
}

/// `said` on one line: each run of spaces and line ends as one space.
fn folded(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What clap holds of a help's words, on one line.
fn words(said: Option<&clap::builder::StyledStr>) -> String {
    said.map(|said| folded(&said.to_string()))
        .unwrap_or_default()
}

/// An option as a help names it, in the kit's notation: its short
/// form, its long one and each value it takes, as `-o, --output
/// FORMAT`, so the flag is the name's first word.
fn named(option: &clap::Arg) -> String {
    let mut name = match (option.get_short(), option.get_long()) {
        (Some(short), Some(long)) => format!("-{short}, --{long}"),
        (Some(short), None) => format!("-{short}"),
        (None, Some(long)) => format!("--{long}"),
        (None, None) => option.get_id().to_string(),
    };
    if option.get_action().takes_values() {
        for value in option.get_value_names().unwrap_or_default() {
            name.push(' ');
            name.push_str(value);
        }
    }
    name
}

/// The record of `command`, built: what its help says, as the kit's
/// `help/1` names each part. The `root` lists the options every
/// command takes, and its commands in the order its help does; a
/// command under it lists its own options alone, those every command
/// takes being hidden in it ([`recorded`]).
fn record(command: &mut clap::Command, root: bool) -> Value {
    let usage = folded(&command.render_usage().to_string());
    let usage = usage.strip_prefix("Usage: ").unwrap_or(&usage);
    let name = command.get_bin_name().unwrap_or_else(|| command.get_name());
    let mut listed: Vec<&clap::Command> = command
        .get_subcommands()
        .filter(|sub| !sub.is_hide_set() && sub.get_name() != "help")
        .collect();
    if root {
        listed.sort_by_key(|sub| helped::listed_at(sub.get_name()));
    }
    let commands: Vec<Value> = listed
        .iter()
        .map(|sub| entry(sub.get_name(), &words(sub.get_about())))
        .collect();
    let example = command.get_after_help().map(ToString::to_string);
    let examples: Vec<Value> = example
        .as_deref()
        .and_then(|example| example.strip_prefix(EXAMPLE))
        .map(|line| entry(&folded(&line.replace("\\\n", " ")), ""))
        .into_iter()
        .collect();
    let said = |each: &clap::Arg| words(each.get_help().or_else(|| each.get_long_help()));
    let arguments: Vec<Value> = command
        .get_positionals()
        .filter(|argument| !argument.is_hide_set())
        .map(|argument| entry(&argument.to_string(), &said(argument)))
        .collect();
    // The flag that asks a help is every command's, so the root's to
    // list, as its version is.
    let asks = |option: &clap::Arg| matches!(option.get_id().as_str(), "help" | "version");
    let options: Vec<Value> = command
        .get_arguments()
        .filter(|option| !option.is_positional() && !option.is_hide_set())
        .filter(|option| !option.is_hide_long_help_set() && (root || !asks(option)))
        .map(|option| entry(&named(option), &said(option)))
        .collect();
    // The forms its answer takes, where it takes `-o`.
    let formats: Vec<String> = command
        .get_arguments()
        .find(|option| option.get_long() == Some("output"))
        .map(|output| {
            let forms = output.get_possible_values();
            forms
                .iter()
                .map(|form| form.get_name().to_owned())
                .collect()
        })
        .unwrap_or_default();
    let exits: Vec<Value> = EXITS
        .iter()
        .map(|exit| json!({"code": exit.code(), "kind": exit.kind(), "words": exit.means()}))
        .collect();
    json!({
        "schema": SCHEMA,
        "name": name,
        "usage": usage,
        "group": !commands.is_empty(),
        "about": words(command.get_about()),
        "examples": examples,
        "arguments": arguments,
        "commands": commands,
        "aliases": command.get_all_aliases().collect::<Vec<_>>(),
        "options": options,
        "formats": formats,
        "exits": exits,
    })
}
