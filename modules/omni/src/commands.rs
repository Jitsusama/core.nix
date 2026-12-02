//! omni's help, built from its table, and what a line the kit reads asks
//! for. The whole lists every part and every noun with the actions it
//! takes, so all omni answers is read in one help; each part lists its
//! nouns, each noun its actions, and each action says the command it
//! runs. A noun also answers alone under the whole, since it's typed
//! alone (docs/commands.md, One Command), and alone says its actions; a
//! part sharing a noun's name
//! lists that noun's actions beside its other nouns.

use std::ffi::OsString;

use terminal_kit::{Context, Exit, Failure, Help, tree};

use crate::resolve::{self, Plan};
use crate::table::{Action, Noun, Part, Table};

/// What omni is, its help's first line.
pub const ABOUT: &str = "every command of ours, by what it acts on";

/// What a line the kit read asks omni to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// Show a person these words.
    Say(String),
    /// Become this command.
    Run(Vec<String>),
}

/// omni's whole help.
pub fn help(table: &Table) -> Help {
    let mut root = Help::new("omni", ABOUT)
        .example("omni", "this help: every part, noun and action")
        .example(
            &format!("omni {STATUS}"),
            &format!("{}, as {} says", table.about, table.system.join(" ")),
        )
        .example("omni cell list", "every cell, as mycelium cells says")
        .example(
            "omni vita show --json",
            "the machine's health, as health --json answers",
        )
        .exit(
            Exit::Unavailable,
            "the command it runs isn't on this machine",
        )
        .passes("the command's own code, since omni becomes it");
    // Every part, then each of its nouns with the actions it takes, so
    // the whole of what omni answers is read in one help. The parts are
    // listed here rather than by their own helps, which still answer.
    root = root
        .command(STATUS, &table.about)
        .subcommand(status_help(table).unlisted());
    for part in &table.parts {
        root = listing(root, part);
        root = root.subcommand(part_help(part).unlisted());
    }
    for part in &table.parts {
        for noun in part.nouns.iter().filter(|noun| noun.name != part.name) {
            root = root.subcommand(noun_help(noun).unlisted());
        }
    }
    root
}

/// omni's help as the kit reads `args` with it: whole, saying no word back
/// where the line holds a flag omni won't pass on, whose value may be
/// joined to it, as `-wREASON` is, or a word that isn't text, past which
/// what the line holds can't be read.
pub fn help_for(table: &Table, args: &[OsString]) -> Help {
    let help = help(table);
    let texts: Option<Vec<String>> = args
        .iter()
        .map(|arg| arg.clone().into_string().ok())
        .collect();
    if texts.is_some_and(|texts| resolve::says_words(&texts)) {
        help
    } else {
        help.words_unsaid()
    }
}

/// `root` listing `part` and its nouns, each noun by what it takes: a part
/// named as one of its nouns is listed by that noun's actions alone.
fn listing(root: Help, part: &Part) -> Help {
    let mut root = match part.noun(&part.name) {
        Some(own) => root.command(&part.name, &takes(own)),
        None => root.command(&part.name, &part.about),
    };
    for noun in part.nouns.iter().filter(|noun| noun.name != part.name) {
        root = root.command(&noun.name, &takes(noun));
    }
    root
}

/// What a noun takes after it, as its listing says: its actions, or its
/// program's own words where it runs one whole.
fn takes(noun: &Noun) -> String {
    match &noun.whole {
        Some(whole) => format!("runs {}, given its own words", whole[0]),
        None => noun
            .actions
            .iter()
            .map(|action| action.name.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn part_help(part: &Part) -> Help {
    let mut help = Help::new(&part.name, &part.about);
    let own = part.noun(&part.name);
    help = match own {
        Some(own) => help.example(&format!("omni {}", part.name), &bare(own)),
        None => help.example(
            &format!("omni {}", part.name),
            "its nouns, and what each is",
        ),
    };
    if let Some(own) = own {
        for action in &own.actions {
            help = help.subcommand(action_help(&part.name, action));
        }
        // Reached as `omni vita vita` too, as any noun is through its part.
        help = help.subcommand(noun_help(own).unlisted());
    }
    for noun in part.nouns.iter().filter(|noun| noun.name != part.name) {
        help = help.subcommand(noun_help(noun));
    }
    help
}

fn noun_help(noun: &Noun) -> Help {
    let mut help = Help::new(&noun.name, &noun.about);
    if let Some(plural) = &noun.plural {
        help = help.alias(plural);
    }
    help = help.example(&format!("omni {}", noun.name), &bare(noun));
    if let Some(whole) = &noun.whole {
        let program = &whole[0];
        return help
            .argument(
                "[words]...",
                &format!("{program}'s own words, its flags included"),
            )
            .example(&format!("omni {} --help", noun.name), "this help")
            .example(
                &format!("omni {} -- --help", noun.name),
                &format!("{program}'s own help"),
            )
            .exit(
                Exit::Unavailable,
                &format!("{program} isn't on this machine"),
            )
            .passes(&format!("{program}'s own code"));
    }
    for action in &noun.actions {
        help = help.subcommand(action_help(&noun.name, action));
    }
    help
}

fn action_help(noun: &str, action: &Action) -> Help {
    let program = &action.runs[0];
    let runs = action.runs.join(" ");
    Help::new(&action.name, &action.about)
        .argument(
            "[words]...",
            &format!("given to {runs} as typed, flags included"),
        )
        .example(
            &format!("omni {noun} {}", action.name),
            &format!("runs {runs}"),
        )
        .example(
            &format!("omni {noun} {} -- --help", action.name),
            &format!("{runs}'s own help"),
        )
        .exit(
            Exit::Unavailable,
            &format!("{program} isn't on this machine"),
        )
        .passes(&format!("{program}'s own code"))
}

/// The word that says how the whole system stands, omni's one action of
/// its own.
const STATUS: &str = "status";

fn status_help(table: &Table) -> Help {
    let runs = table.system.join(" ");
    Help::new(STATUS, &table.about)
        .example(&format!("omni {STATUS}"), &format!("runs {runs}"))
        .example(
            &format!("omni {STATUS} --json"),
            &format!("runs {runs} --format json"),
        )
        .exit(
            Exit::Unavailable,
            &format!("{} isn't on this machine", table.system[0]),
        )
        .passes(&format!("{}'s own code", table.system[0]))
}

/// What a noun typed alone does, as its help's example says it.
fn bare(noun: &Noun) -> String {
    match bare_runs(noun) {
        Some(runs) => format!("runs {}", runs.join(" ")),
        None => "its actions, and what each runs".to_owned(),
    }
}

/// What a noun typed alone runs: only a whole command, whose own words
/// follow it. A noun with actions says them, since a bare command or group
/// only says what it takes and a word names what it does (Joel,
/// 2026-12-01: "we should always type a leaf command through it to get
/// anything but help").
fn bare_runs(noun: &Noun) -> Option<&[String]> {
    noun.whole.as_deref()
}

/// What a line the kit has read asks for: bare `omni`, a part or a noun
/// alone says its help, `omni status` runs system's, and a noun run whole
/// runs. A line naming an action as typed never reaches here, since
/// resolve.rs sends it on; one naming it by a word cut short does, spelt
/// whole by the kit, and goes where resolve.rs would have sent it.
pub fn answer(table: &Table, help: &Help, context: &Context) -> Result<Answer, Failure> {
    // The kit reads a cut only at a terminal, so `omni cell lis` there is
    // `omni cell list` by now, with the shared flags it took out given
    // back first, where resolve.rs passes them on as it would any.
    let mut read = resolve::shared_passed_on(&context.shared);
    read.extend(context.args.iter().cloned());
    match resolve::plan(table, &read) {
        Plan::Run { words, .. } => return Ok(Answer::Run(words)),
        Plan::Refuse { flag, .. } => return Err(resolve::refusal(&flag)),
        Plan::Kit => {}
    }
    let (flags, words): (Vec<String>, Vec<String>) = context
        .args
        .iter()
        .cloned()
        .partition(|word| resolve::is_flag(word));
    let mut passed = resolve::shared_passed_on(&context.shared);
    passed.extend(resolve::passed_on(&flags).map_err(|flag| resolve::refusal(&flag))?);
    let run = |runs: &[String]| Answer::Run(runs.iter().chain(&passed).cloned().collect());
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let noun = match words.as_slice() {
        [] => return said(help, context, format!("omni {STATUS} --json")),
        [status] if *status == STATUS => return Ok(run(&table.system)),
        [one] => match table.part(one) {
            Some(part) => part.noun(&part.name),
            None => table.noun(one),
        },
        [part, noun] => table.part(part).and_then(|part| part.noun(noun)),
        _ => None,
    };
    let line = words.join(" ");
    let Some(noun) = noun else {
        return if words.len() == 1 {
            said(help, context, format!("omni {line} --help"))
        } else {
            Err(
                Failure::new(Exit::Bug, "omni reached a line it has no route for")
                    .because(format!("the kit passed it {}", words.join(" "))),
            )
        };
    };
    if let Some(runs) = bare_runs(noun) {
        return Ok(run(runs));
    }
    let answers = noun.action("list").or_else(|| noun.action("show"));
    let hint = answers.map_or_else(
        || format!("omni {line} --help"),
        |action| format!("omni {line} {} --json", action.name),
    );
    said(help, context, hint)
}

/// The help the words name, or, where the reader asked for JSON, a refusal
/// naming `hint`, the line that answers it: a reader that asked for a
/// record bare, as one did before bare lines said help, is told where the
/// record is, never handed help to parse as JSON.
fn said(help: &Help, context: &Context, hint: String) -> Result<Answer, Failure> {
    if context.format().is_json() {
        return Err(
            Failure::new(Exit::Usage, "omni says a record only under an action").try_this(hint),
        );
    }
    Ok(Answer::Say(listed(help, context)?))
}

/// The whole help of what the words name, as a part typed alone shows it:
/// the brief help shows only the examples, and a part alone is typed to
/// see its nouns, as a noun with nothing to run alone is to see its
/// actions.
fn listed(help: &Help, context: &Context) -> Result<String, Failure> {
    let shown = tree::walk(help, &context.args)?.shown();
    let mut text = shown.text(&context.out, context.room);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

#[cfg(test)]
mod tests;
