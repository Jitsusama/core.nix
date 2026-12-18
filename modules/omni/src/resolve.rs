//! Where a line of omni's goes, read before the kit sees it: to the kit,
//! which answers omni's own help, version and refusals, a part or noun
//! typed bare with its help, and `omni status`, or straight to the
//! command an action or a noun run whole routes to, which
//! omni becomes with every word after the action, its flags included
//! (docs/commands.md, One Command). The kit can't make that split
//! itself, since it reads `--format` after a word that hands words on
//! as the program's, and omni's help must answer `--format json` there.

use terminal_kit::{Colour, Environment, Exit, Failure, Format, Help, Shared, tree};

use crate::table::Table;

/// What omni does with a line.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// The kit reads it: help, the version, a bare part or noun, or a
    /// word no line of the table answers to.
    Kit,
    /// omni becomes `words`; every word after `end`, the action or a
    /// noun run whole, is the command's.
    Run { words: Vec<String>, end: String },
    /// A flag before the action that omni won't pass on, refused with 64.
    Refuse { flag: String, end: String },
}

/// The shared flags that take the word after them as their value.
const VALUED: [&str; 2] = ["--format", "--color"];

/// The flags omni holds back by name before the action, where they'd
/// seem to hold for a command that never hears them. None takes a value.
const HELD_BACK: [&str; 5] = ["-n", "--dry-run", "-y", "--yes", "--no-input"];

/// The route a line names, where it names one whole.
struct Route<'a> {
    /// The command the route runs, as the table spells it.
    runs: &'a [String],
    /// The action, or the noun run whole: every word after it is the
    /// command's.
    end: &'a str,
    /// The flags typed before `end`, each valued one with its value.
    flags: Vec<String>,
    /// The words typed after `end`.
    rest: &'a [String],
}

/// Plans a line: the words after `omni`.
pub fn plan(table: &Table, args: &[String]) -> Plan {
    let Some(Route {
        runs,
        end,
        flags,
        rest,
    }) = route(table, args)
    else {
        return Plan::Kit;
    };
    if asks_omni(&flags, rest) {
        return Plan::Kit;
    }
    let end = end.to_owned();
    match passed_on(&flags) {
        Ok(passed) => {
            // `omni cell list -- --help`, exactly, asks the command for
            // its own help, so that `--` goes. Any other `--` is the
            // command's own, passed on as typed, since a command such as
            // secret-asks reads what follows one as words of its own.
            let rest = match rest {
                [dashes, word] if dashes == "--" && is_help(word) => &rest[1..],
                _ => rest,
            };
            let words = runs.iter().chain(&passed).chain(rest).cloned().collect();
            Plan::Run { words, end }
        }
        Err(flag) => Plan::Refuse { flag, end },
    }
}

/// The command whose own help the help `args` ask for draws from: the
/// route's, where the line asks omni's help of an action or of a noun
/// run whole, as text. None for any other line, which asks no command
/// anything. A record, as `--help --format json` gives, is one of
/// them: a script reads it, so it holds the table's words alone and is
/// the same on every machine, whichever commands that machine has.
pub fn help_asked_of(table: &Table, args: &[String]) -> Option<Vec<String>> {
    // `omni help solum disk show` asks what `omni solum disk show
    // --help` does.
    let (args, worded) = match args.split_first() {
        Some((first, rest)) if first == "help" => (rest, true),
        _ => (args, false),
    };
    let Route {
        runs, flags, rest, ..
    } = route(table, args)?;
    let flagged = || flags.iter().chain(rest).any(|word| is_help(word));
    let names_a_form = |word: &String| word == "--json" || word.starts_with("--format");
    let as_text = !flags.iter().chain(rest).any(names_a_form);
    ((worded || flagged()) && only_shared(rest) && as_text).then(|| runs.to_vec())
}

/// Walks a line down the table to the route it names: None where it
/// stops short of an action or a noun run whole, at a word the table
/// doesn't hold or at `--`.
fn route<'a>(table: &'a Table, args: &'a [String]) -> Option<Route<'a>> {
    let mut at = 0;
    let mut flags = Vec::new();
    let first = next(args, &mut at, &mut flags)?;
    // The noun, and the word after it when that was read to find it, as
    // a part-named noun's action is.
    let (noun, typed, read) = if let Some(part) = table.part(first) {
        let second = next(args, &mut at, &mut flags)?;
        // A noun the part held before is still reached through it.
        let noun = part
            .noun(second)
            .or_else(|| table.held_before(part, second));
        match (noun, part.noun(&part.name)) {
            (Some(noun), _) => (noun, second, None),
            (None, Some(own)) if own.action(second).is_some() => (own, first, Some(second)),
            _ => return None,
        }
    } else {
        (table.noun(first)?, first, None)
    };
    let (runs, end) = if let Some(whole) = &noun.whole {
        (whole.as_slice(), typed)
    } else {
        let word = read.or_else(|| next(args, &mut at, &mut flags))?;
        (noun.action(word)?.runs.as_slice(), word)
    };
    let rest = args.get(at..).unwrap_or_default();
    Some(Route {
        runs,
        end,
        flags,
        rest,
    })
}

/// Plans a line as typed where `environment` says, with `help` omni's
/// own: at a terminal each word cut short is spelt whole first, as the
/// kit reads it, so `omni cell lis --json` runs just what `omni cell list
/// --json` does, the words after the action the command's as typed. With
/// the plan come the words spelt, which the kit reads to carry it out, so
/// the `end` a run hands on at is one the kit meets: given the line as
/// typed, `omni cell lis -h` would be answered with omni's help.
pub fn plan_typed(
    table: &Table,
    help: &Help,
    args: &[String],
    environment: &Environment,
) -> (Plan, Vec<String>) {
    let spelt = spelt(help, args, environment);
    (plan(table, &spelt), spelt)
}

/// What omni becomes to answer Tab, where `args` is the kit's script
/// asking about a line past a route to a command that answers that
/// asking itself (`Table::completes`): the command, asked about the
/// words the line would run it with. The names after `omni session
/// go` are the portal's to know, so the portal is asked for them. None
/// for any other line, which omni's own help answers.
pub fn tab_handed_on(table: &Table, help: &Help, args: &[String]) -> Option<Vec<String>> {
    let (before, typed) = terminal_kit::tab_line(args)?;
    // Past `--` no command of the kit's offers a word, and a line that
    // ends `-- --help` is planned without its dashes, which one going on
    // past them keeps. So such a line stays omni's, which offers nothing
    // there either.
    if before.iter().any(|word| word == "--") {
        return None;
    }
    // A person typed the line, wherever the script runs, so a word cut
    // short goes where it would once the line is entered.
    let typing = Environment::of([true; 3], &[]);
    let Plan::Run { words, .. } = plan(table, &spelt(help, before, &typing)) else {
        return None;
    };
    let (program, rest) = words.split_first()?;
    let asking = terminal_kit::tab_asking(rest, typed);
    table
        .completes
        .contains(program)
        .then(|| std::iter::once(program.clone()).chain(asking).collect())
}

/// The line with each word cut short spelt whole, as the kit's walk
/// reads it at a terminal. The kit takes a word straight after a flag
/// its help doesn't list for that flag's value, never for a cut, and
/// omni's help lists none of the flags it holds back, which take no
/// value. So each of those before `--` is set aside while the rest is
/// spelt, and put back where it stood: `omni -n so ma li` is then
/// refused in omni's own words, as `omni -n solum machine list` is,
/// rather than the kit's, which would say omni takes no `-n` at all.
/// A flag is one of those by the name its refusal would say, so `-vn`,
/// refused as the `-n` it holds, is set aside as `-n` is.
fn spelt(help: &Help, args: &[String], environment: &Environment) -> Vec<String> {
    let dashes = args.iter().position(|word| word == "--");
    let aside = |at: usize| {
        let word = &args[at];
        dashes.is_none_or(|dashes| at < dashes)
            && is_flag(word)
            && HELD_BACK.contains(&flag_name(word).as_str())
    };
    let kept: Vec<String> = (0..args.len())
        .filter(|at| !aside(*at))
        .map(|at| args[at].clone())
        .collect();
    let mut kept = tree::spelt(help, &kept, environment).into_iter();
    (0..args.len())
        .map(|at| {
            let typed = &args[at];
            if aside(at) {
                typed.clone()
            } else {
                kept.next().unwrap_or_else(|| typed.clone())
            }
        })
        .collect()
}

/// The next word that isn't a flag, from `at`, gathering the flags
/// passed over with any value each takes; None at the end, or at `--`,
/// past which the kit reads the line.
fn next<'a>(args: &'a [String], at: &mut usize, flags: &mut Vec<String>) -> Option<&'a str> {
    while let Some(arg) = args.get(*at) {
        *at += 1;
        if arg == "--" {
            return None;
        }
        if is_flag(arg) {
            flags.push(arg.clone());
            if VALUED.contains(&arg.as_str())
                && let Some(value) = args.get(*at)
            {
                flags.push(value.clone());
                *at += 1;
            }
            continue;
        }
        return Some(arg);
    }
    None
}

/// A refused flag's name, without a value given with it: `--why` of
/// `--why=WORDS`, and `-w` of `-wWORDS`, since a short flag takes its
/// value joined. Short flags may be run together too, so the `-v` and
/// `-h` omni reads are read past: `-vn` is refused as the `-n` it holds
/// rather than as a `-v` omni takes, and `-vh`, holding only those and so
/// no value, is said whole.
fn flag_name(flag: &str) -> String {
    if let Some(long) = flag.strip_prefix("--") {
        return long
            .split_once('=')
            .map_or(flag, |(name, _)| &flag[..2 + name.len()])
            .to_owned();
    }
    let letters = flag.strip_prefix('-').unwrap_or(flag);
    match letters.chars().find(|letter| !matches!(letter, 'v' | 'h')) {
        Some(letter) => format!("-{letter}"),
        None => flag.to_owned(),
    }
}

/// Whether the kit may say back the words of a line it reads: not when the
/// line holds a flag omni won't pass on, whose value may be joined to it
/// (`-wREASON`), since the kit's refusal of a mistyped word says the line
/// back put right, each flag in it whole.
pub fn says_words(args: &[String]) -> bool {
    args.iter()
        .take_while(|word| *word != "--")
        .filter(|word| is_flag(word) && !is_help(word) && *word != "--version")
        .all(|flag| passed_on(std::slice::from_ref(flag)).is_ok())
}

/// Whether a word is a flag, as `-n` or `--json`; `-` alone is a word,
/// standing for standard input.
pub fn is_flag(word: &str) -> bool {
    word.starts_with('-') && word.len() > 1
}

/// Whether a line with a route still asks omni rather than the command:
/// help or the version before the action, or help after it among only
/// the shared flags, as `omni cell list --help --format json` does.
fn asks_omni(flags: &[String], rest: &[String]) -> bool {
    if flags
        .iter()
        .any(|flag| is_help(flag) || flag == "--version")
    {
        return true;
    }
    rest.iter().any(|word| is_help(word)) && only_shared(rest)
}

/// Whether a word asks for help, as every command of ours reads it.
fn is_help(word: &str) -> bool {
    word == "-h" || word == "--help"
}

/// Whether words are the shared flags alone, each valued one with its value.
fn only_shared(words: &[String]) -> bool {
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let flag = word.split_once('=').map_or(word.as_str(), |(flag, _)| flag);
        match flag {
            "-h" | "--help" | "--json" => {}
            "--format" | "--color" => {
                if !word.contains('=') && words.next().is_none() {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

/// The flags given before the action that omni passes on to the command,
/// as typed: the answer's form, its colour and `-v`, which every command
/// of ours reads. Any other is the flag refused, `-n`, `-y` and
/// `--no-input` above all, since there they'd seem to hold for a command
/// that never hears them.
pub fn passed_on(flags: &[String]) -> Result<Vec<String>, String> {
    let mut passed = Vec::new();
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        let name = flag.split_once('=').map_or(flag.as_str(), |(name, _)| name);
        match name {
            "--json" | "-v" | "--verbose" => passed.push(flag.clone()),
            "--format" | "--color" => {
                passed.push(flag.clone());
                if !flag.contains('=')
                    && let Some(value) = flags.next()
                {
                    passed.push(value.clone());
                }
            }
            // Only the flag's name is said back, never a value given with
            // it, which may be words such as a reason meant for no screen.
            _ => return Err(flag_name(flag)),
        }
    }
    Ok(passed)
}

/// The shared flags the kit took from a line, as the command is given
/// them again: only those set away from what every command starts with.
pub fn shared_passed_on(shared: &Shared) -> Vec<String> {
    let mut passed = Vec::new();
    let form = match &shared.format {
        Format::Text => None,
        Format::Json => Some("json"),
        Format::Jsonl => Some("jsonl"),
        Format::Own(form) => Some(form.as_str()),
    };
    if let Some(form) = form {
        passed.extend(["--format".to_owned(), form.to_owned()]);
    }
    let colour = match shared.colour {
        Colour::Auto => None,
        Colour::Always => Some("always"),
        Colour::Never => Some("never"),
    };
    if let Some(colour) = colour {
        passed.extend(["--color".to_owned(), colour.to_owned()]);
    }
    if shared.verbose {
        passed.push("--verbose".to_owned());
    }
    passed
}

/// The refusal of a flag before the action omni won't pass on.
pub fn refusal(flag: &str) -> Failure {
    let failure = if HELD_BACK.contains(&flag) {
        Failure::new(
            Exit::Usage,
            format!("omni won't take {flag} before the action"),
        )
        .because(
            "there it would seem to hold for the command, which would never hear it, \
             so nothing ran",
        )
    } else {
        Failure::new(
            Exit::Usage,
            format!("omni doesn't take {flag} before the action"),
        )
        .because("before it, omni reads only --format, --color, --json and -v")
    };
    failure.try_this(format!(
        "put {flag} after the action, where it's the command's"
    ))
}

#[cfg(test)]
mod tests;
