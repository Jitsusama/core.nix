//! omni's help, built from its table as a tree the kit walks, and what a
//! line the kit reads asks for. The root lists `status`, `help` and the
//! six parts; each part is a group listing its nouns; each noun with
//! actions is a group listing them; and each action, a leaf, says the
//! command it runs. A group typed bare answers its help, so only a leaf
//! acts (Joel, 2026-12-01: "we should always type a leaf command through
//! it to get anything but help"), and a word no level holds is refused
//! by the kit with the nearest one, the line put right.
//!
//! A noun still answers typed alone at the root, and a noun or action by
//! a word it went by before, as `cell` for `session`: each is an unlisted
//! copy of its help, so a line typed before the parts came first keeps
//! working while the help teaches the one way.
//!
//! A leaf's help draws the options of the command it runs, and that
//! command's words, examples and commands where the route is the command
//! whole, once main has asked the command what it says of itself
//! (own.rs). With nothing known of it, the leaf says which command it
//! runs and how to ask that command's own help.

use std::ffi::OsString;

use terminal_kit::{Context, Exit, Failure, Help};

use crate::own::Own;
use crate::resolve;
use crate::table::{Action, Noun, Part, Table};

/// What omni is, its help's first line.
pub const ABOUT: &str = "one command for your agents, machines, code and network";

/// The word that says how the whole system stands, omni's one command of
/// its own.
const STATUS: &str = "status";

/// omni's whole help, the tree the kit walks, each leaf that runs the
/// command `own` is of drawn with what that command says of itself.
fn help(table: &Table, own: Option<&Own>) -> Help {
    let mut root = Help::new("omni", ABOUT)
        .group()
        .command(STATUS, &table.about)
        .command("help", "the help of any command, as omni help solum disk")
        .example(
            &format!("omni {STATUS}"),
            &format!("{}, as {} says", table.about, table.system.join(" ")),
        )
        .example(
            "omni mycelium session list",
            "every session at work, as mycelium cells says",
        )
        .exit(
            Exit::Unavailable,
            "the command it runs isn't on this machine",
        )
        .passes("the command's own code, since omni becomes it")
        .subcommand(status_help(table).unlisted());
    for part in &table.parts {
        root = root.subcommand(part_help(table, part, own));
    }
    for part in &table.parts {
        for noun in part.nouns.iter().filter(|noun| noun.name != part.name) {
            root = with_noun(root, "omni", noun, false, own);
        }
    }
    // Tab is answered from this same help, so what it offers is what
    // help lists (docs/commands.md, Tab).
    root.completes()
}

/// omni's help as the kit reads `args` with it: whole, saying no word back
/// where the line holds a flag omni won't pass on, whose value may be
/// joined to it, as `-wREASON` is, or a word that isn't text, past which
/// what the line holds can't be read.
pub fn help_for(table: &Table, args: &[OsString]) -> Help {
    help_knowing(table, args, None)
}

/// The same, where the command a leaf runs has said `own` of itself:
/// each leaf running that command draws it.
pub fn help_knowing(table: &Table, args: &[OsString], own: Option<&Own>) -> Help {
    let help = help(table, own);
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

/// A part's help: a group listing its nouns and, where it shares a noun's
/// name, as vita does, that noun's actions beside them, typed as
/// `omni vita memory`, and each noun it held before, unlisted.
fn part_help(table: &Table, part: &Part, own: Option<&Own>) -> Help {
    let way = format!("omni {}", part.name);
    let mut help = Help::new(&part.name, &part.about).group();
    if let Some(named) = part.noun(&part.name) {
        for action in &named.actions {
            help = with_action(help, &way, action, own);
        }
        // Reached as `omni vita vita` too, as any noun is through its part.
        help = with_noun(help, &way, named, false, own);
    }
    for noun in part.nouns.iter().filter(|noun| noun.name != part.name) {
        help = with_noun(help, &way, noun, true, own);
    }
    for noun in part.had.iter().filter_map(|name| table.noun(name)) {
        help = with_noun(help, &way, noun, false, own);
    }
    help
}

/// `parent` holding a noun's help, listed where `listed`, and an unlisted
/// copy by each word it went by before.
fn with_noun(parent: Help, way: &str, noun: &Noun, listed: bool, own: Option<&Own>) -> Help {
    let help = noun_help(noun, way, &noun.name, own);
    let mut parent = parent.subcommand(if listed { help } else { help.unlisted() });
    for old in &noun.was {
        parent = parent.subcommand(noun_help(noun, way, old, own).unlisted());
    }
    parent
}

/// `parent` holding an action's help, listed, and an unlisted copy by each
/// word it went by before.
fn with_action(parent: Help, way: &str, action: &Action, own: Option<&Own>) -> Help {
    let mut parent = parent.subcommand(action_help(way, action, &action.name, own));
    for old in &action.was {
        parent = parent.subcommand(action_help(way, action, old, own).unlisted());
    }
    parent
}

/// A noun's help as `word` names it, `way` the words typed before it: a
/// group of its actions, or a leaf where it runs a command whole.
fn noun_help(noun: &Noun, way: &str, word: &str, own: Option<&Own>) -> Help {
    let mut help = Help::new(word, &noun.about);
    if word == noun.name
        && let Some(plural) = &noun.plural
    {
        help = help.alias(plural);
    }
    if noun.unsaid {
        help = help.words_unsaid();
    }
    let typed = format!("{way} {word}");
    if let Some(whole) = &noun.whole {
        let program = &whole[0];
        let leaf = Leaf {
            typed: &typed,
            runs: whole,
            words: &format!("{program}'s own words, its flags included"),
            helps: &format!("{program}'s own help"),
            hands_commands_on: true,
        };
        return leaf
            .drawn(help, own)
            .exit(
                Exit::Unavailable,
                &format!("{program} isn't on this machine"),
            )
            .passes(&format!("{program}'s own code"));
    }
    help = help.group();
    for action in &noun.actions {
        help = with_action(help, &typed, action, own);
    }
    help
}

/// An action's help as `word` names it, `way` the words typed before it.
fn action_help(way: &str, action: &Action, word: &str, own: Option<&Own>) -> Help {
    let program = &action.runs[0];
    let runs = action.runs.join(" ");
    let leaf = Leaf {
        typed: &format!("{way} {word}"),
        runs: &action.runs,
        words: &format!("given to {runs} as typed, flags included"),
        helps: &format!("{runs}'s own help"),
        hands_commands_on: false,
    };
    leaf.drawn(Help::new(word, &action.about), own)
        .exit(
            Exit::Unavailable,
            &format!("{program} isn't on this machine"),
        )
        .passes(&format!("{program}'s own code"))
}

/// A level that becomes a command: an action, or a noun run whole.
struct Leaf<'a> {
    /// The line typed for it, as `omni mycelium session list`.
    typed: &'a str,
    /// The command it becomes.
    runs: &'a [String],
    /// What becomes of the words typed after it, said where nothing more
    /// is known of them.
    words: &'a str,
    /// What `-- --help` after it answers, said there too.
    helps: &'a str,
    /// Whether the commands under its command are its own to list, as a
    /// noun run whole's are, being every word that command takes. An
    /// action is one thing done, with a sibling for each other, so the
    /// commands under a command it runs bare, and the examples that
    /// type them, are left to those.
    hands_commands_on: bool,
}

impl Leaf<'_> {
    /// `help` with the leaf's words, examples and options. Where `own` is
    /// what its command says of itself, the options are that command's,
    /// and where the route is that command whole, so are the words it
    /// takes, its examples, typed omni's way, and, for a noun run whole,
    /// the commands under it. Else the words are said to be the
    /// command's, and the last example asks the command's own help, where
    /// every flag it takes is.
    fn drawn(&self, mut help: Help, own: Option<&Own>) -> Help {
        let runs = self.runs.join(" ");
        let own = own.filter(|own| own.runs == self.runs);
        let whole = own.filter(|own| own.whole);
        let first = (self.typed, format!("runs {runs}"));
        let Some(whole) = whole else {
            help = help
                .argument("[words]...", self.words)
                .example(first.0, &first.1)
                .example(&format!("{} -- --help", self.typed), self.helps);
            return with_options(help, own);
        };
        for (name, words) in &whole.arguments {
            help = help.argument(name, words);
        }
        help = help.example(first.0, &first.1);
        if self.hands_commands_on {
            for (name, words) in &whole.commands {
                help = help.command(name, words);
            }
        } else if !whole.commands.is_empty() {
            return with_options(help, own);
        }
        // The command's own line, bare, is the one just given; any other
        // is typed here with omni's words in place of the command's.
        let typed_here = |line: &str| {
            let rest = line.strip_prefix(whole.name.as_str())?;
            rest.starts_with(' ')
                .then(|| format!("{}{rest}", self.typed))
        };
        for (line, words) in &whole.examples {
            if let Some(line) = typed_here(line) {
                help = help.example(&line, words);
            }
        }
        with_options(help, own)
    }
}

/// `help` with each flag the command says is its own.
fn with_options(mut help: Help, own: Option<&Own>) -> Help {
    for (name, words) in own.into_iter().flat_map(|own| &own.options) {
        help = help.option(name, words);
    }
    help
}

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

/// The command a line the kit has read becomes: `omni status` runs
/// system's, and a noun run whole runs. A group never reaches here, since
/// the kit answers one typed bare with its help, and a line naming an
/// action never does either, since resolve.rs sends it on, by a word cut
/// short at a terminal too, which it spells whole first.
pub fn answer(table: &Table, context: &Context) -> Result<Vec<String>, Failure> {
    let (flags, words): (Vec<String>, Vec<String>) = context
        .args
        .iter()
        .cloned()
        .partition(|word| resolve::is_flag(word));
    let mut passed = resolve::shared_passed_on(&context.shared);
    passed.extend(resolve::passed_on(&flags).map_err(|flag| resolve::refusal(&flag))?);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let runs = match words.as_slice() {
        [status] if *status == STATUS => Some(table.system.as_slice()),
        [noun] => table.noun(noun).and_then(|noun| noun.whole.as_deref()),
        [part, noun] => table
            .part(part)
            .and_then(|part| part.noun(noun).or_else(|| table.held_before(part, noun)))
            .and_then(|noun| noun.whole.as_deref()),
        _ => None,
    };
    let Some(runs) = runs else {
        return Err(
            Failure::new(Exit::Bug, "omni reached a line it has no route for")
                .because(format!("the kit passed it {}", words.join(" "))),
        );
    };
    Ok(runs.iter().chain(&passed).cloned().collect())
}

#[cfg(test)]
mod tests;
