//! What Tab offers, worked out by the command itself and asked of it by
//! a script that holds no words of its own, as kubectl's and docker's
//! are (docs/commands.md, Tab). `NAME completion zsh` prints the script,
//! or the module's build writes it where NAME is its own leaf and has
//! no such word, and on Tab the script runs `NAME __complete -- WORDS`,
//! the line's words up to the one being typed, and gives zsh each line
//! answered: a word, a tab and what it means. The reasoning is here,
//! where it's tested as any other, and none is in the script.
//!
//! Everything offered is the declaration's own: a subcommand help lists,
//! an option, or a word that an argument or an option's value spells
//! out. Where a name goes that it can't spell, a command that knows its
//! names is asked for them (`Help::completes_with`), and is waited on a
//! second. No word typed is said back and nothing is started. The line is
//! still in the asking process's arguments while it answers, as with
//! kubectl's and docker's, where any local process may read it, so a
//! secret typed on a line Tab completes is that exposed.
//!
//! A command that reads where its line goes before the kit does, as
//! omni does, reads the asking by `tab_line`, and hands a line that is
//! another command's to that command by `tab_asking`, so the names come
//! from the one program that knows them.
//!
//! Long because each kind of line Tab may be asked about, and each way a
//! command may ask to complete and can't, has a case here.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::failure::{Exit, Failure};
use crate::help::{Asked, Entry, Help, Names, Tab};
use crate::layout;
use crate::tree::{self, Cuts, Walked};

/// The word the script asks with, which no help lists.
const ASKS: &str = "__complete";

/// The name of the leaf that prints the script.
const LEAF: &str = "completion";

/// The script, its command's name standing as `NAME`.
const ZSH: &str = include_str!("completion.zsh");

/// How long Tab waits on a command for the names it knows: past it the
/// line is given back with none, since a person is waiting to type.
const PATIENCE: Duration = Duration::from_secs(1);

/// One word Tab offers, and what it means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offer {
    pub word: String,
    pub about: String,
}

fn offer(word: &str, about: &str) -> Offer {
    Offer {
        word: word.to_owned(),
        about: about.to_owned(),
    }
}

/// The leaf a command that completes gains, as its help lists it.
pub(crate) fn leaf(command: &str) -> Help {
    // Its one exit past 0 is its own, so its help doesn't list the
    // command's, which are about what the command does.
    Help::new(LEAF, "Print a shell's completion script")
        .word("zsh", "The shell it's written for, the only one yet")
        .example(
            &format!("{command} {LEAF} zsh"),
            "The script zsh reads to complete it",
        )
        .exit(Exit::Usage, "asked for no shell, or one but zsh")
}

/// What the script is answered, where `args` is its asking: each offer
/// on a line. None where the command doesn't complete or wasn't asked.
pub(crate) fn answered(root: &Help, args: &[String]) -> Option<String> {
    if root.tab == Tab::Unanswered {
        return None;
    }
    let words = asked_about(args)?;
    Some(offers(root, words).iter().fold(String::new(), said))
}

/// The line's words up to the one being typed, where `args` is the
/// script's asking; none where it isn't.
fn asked_about(args: &[String]) -> Option<&[String]> {
    let (asks, words) = args.split_first()?;
    if asks != ASKS {
        return None;
    }
    Some(match words.split_first() {
        Some((dashes, rest)) if dashes == "--" => rest,
        _ => words,
    })
}

/// The line Tab was pressed on, where `args` is the script's asking:
/// its words before the one being typed, and that one. None where
/// `args` isn't the asking, or asks about no word.
pub fn tab_line(args: &[String]) -> Option<(&[String], &str)> {
    let (typed, before) = asked_about(args)?.split_last()?;
    Some((before, typed))
}

/// The script's asking about a line, as `tab_line` reads it back: the
/// words a command is run with to answer Tab where `before` is the
/// line's words before the one being typed, `typed`.
pub fn tab_asking(before: &[String], typed: &str) -> Vec<String> {
    let line = before.iter().map(String::as_str).chain([typed]);
    [ASKS, "--"]
        .into_iter()
        .chain(line)
        .map(str::to_owned)
        .collect()
}

/// An offer added as a line the script reads, or left out where its
/// word couldn't stand on one. A name a command answers may be a
/// stranger's, as a device's is, so neither it nor what it means keeps
/// a character the kit draws nowhere (`layout::seen`): one that turns
/// a run of text around would put a word on the line that reads as
/// another.
fn said(mut lines: String, offer: &Offer) -> String {
    if offer.word.chars().any(char::is_control) {
        return lines;
    }
    let word = layout::seen(&offer.word);
    if word.is_empty() {
        return lines;
    }
    let spaced: String = offer
        .about
        .chars()
        .map(|letter| if letter.is_control() { ' ' } else { letter })
        .collect();
    lines.push_str(&word);
    lines.push('\t');
    lines.push_str(&layout::seen(&spaced));
    lines.push('\n');
    lines
}

/// Why a command that asks to complete can't as it's declared, where
/// its leaf would never print or its words would be read another way: a
/// bug of the command's own, said whatever line is read with this help.
/// Its own tests meet it. Where a build runs none, its module's
/// completion.nix does, where it has one: that runs the leaf to write
/// the script, so the build fails before the command is installed.
/// None where it can, or never asked to.
pub(crate) fn misdeclared(root: &Help) -> Option<Failure> {
    let why = unanswerable(root)?;
    let what = format!("{} can't complete as its help asks", root.name);
    Some(Failure::new(Exit::Bug, what).because(why))
}

/// What about a declaration leaves Tab unanswered, in the order a
/// command would mend it.
fn unanswerable(root: &Help) -> Option<String> {
    if let Some(level) = asks_below(root) {
        return Some(format!(
            "{level} asks to, and only the command's own help can"
        ));
    }
    if root.tab == Tab::Unanswered {
        return None;
    }
    if root.hands_on.is_some() {
        return Some("it hands every word on, so none is left to complete".to_owned());
    }
    // One that is its own leaf has no word to gain, so nothing below
    // is asked of it: only that it is one.
    if root.tab == Tab::AnsweredBare {
        let holds = "it holds commands, so it isn't its own leaf and takes the completion word";
        return (!root.subs.is_empty()).then(|| holds.to_owned());
    }
    // Words that may be left out are looked for after its commands, so
    // the leaf is reached past them; any other name is taken first.
    if let Some(first) = root.arguments.first()
        && !tree::searches(root)
    {
        let name = &first.name;
        return Some(format!(
            "it takes {name} before any command, so {LEAF} would be read as that"
        ));
    }
    if root.subs.iter().filter(|sub| sub.name == LEAF).count() > 1 {
        return Some(format!(
            "it declares a {LEAF} command of its own, which the kit's would hide"
        ));
    }
    // Once it has the leaf its words are walked, and the walk refuses a
    // word no subcommand answers to, a listed one included. `help` is
    // the kit's own word, before any other.
    if let Some((level, word)) = lists_undeclared(root, &["help"]) {
        let level = if std::ptr::eq(level, root) {
            "it"
        } else {
            level.name.as_str()
        };
        return Some(format!(
            "{level} lists {word} and declares no subcommand for it, so the kit would refuse it"
        ));
    }
    if root.subs.len() == 1 {
        return Some(
            "it holds no command to complete, and one that is its own leaf gains no word"
                .to_owned(),
        );
    }
    None
}

/// The first level the kit walks, from `level` down, that lists a word
/// by a line of its own and declares no subcommand for it, with the
/// word: Tab would offer it there and the walk refuse it. `own` are the
/// words the kit answers itself at that level. A level that declares no
/// subcommand reads the words it lists its own way, and one that hands
/// its words on is another program's to read, so neither is held to it.
/// Nor is the list of a level whose last argument takes every word
/// left, since the walk reads a listed word there as one of those and
/// refuses nothing; the levels under it are still held.
fn lists_undeclared<'a>(level: &'a Help, own: &[&str]) -> Option<(&'a Help, &'a str)> {
    if level.subs.is_empty() || level.hands_on.is_some() {
        return None;
    }
    let declared = |word: &str| {
        let answers =
            |sub: &Help| sub.name == word || sub.aliases.iter().any(|alias| alias == word);
        own.contains(&word) || level.subs.iter().any(answers)
    };
    let takes_every_word = tree::takes_name(level, level.arguments.len());
    level
        .commands
        .iter()
        .filter(|_| !takes_every_word)
        .filter_map(|entry| entry.name.split_whitespace().next())
        .find(|word| !declared(word))
        .map(|word| (level, word))
        .or_else(|| level.subs.iter().find_map(|sub| lists_undeclared(sub, &[])))
}

/// The first level under the command's own that asks to complete, by
/// its name.
fn asks_below(help: &Help) -> Option<&str> {
    help.subs.iter().find_map(|sub| {
        if sub.tab == Tab::Unanswered {
            asks_below(sub)
        } else {
            Some(sub.name.as_str())
        }
    })
}

/// The names the deepest level the words reached took, which the walk
/// counted: the last of the words before `--` that are no option nor
/// its value, and every word past it.
fn names_taken<'a>(root: &Help, walked: &'a Walked<'_>) -> Vec<&'a str> {
    let mut words = walked.words.iter().map(String::as_str);
    let mut names = Vec::new();
    let mut value_next = false;
    for word in words.by_ref().take_while(|word| *word != "--") {
        if value_next {
            value_next = false;
        } else if word.starts_with('-') && word.len() > 1 {
            value_next = !word.contains('=') && tree::takes_value(root, word);
        } else {
            names.push(word);
        }
    }
    let mut names = names.split_off(names.len().saturating_sub(walked.filled));
    names.extend(words);
    names
}

/// The script, where the words walked ask the leaf for it, or why not:
/// `machine` is whether a record was asked for, which a script isn't.
/// None where they ask something else.
pub(crate) fn script(
    root: &Help,
    walked: &Walked<'_>,
    machine: bool,
) -> Option<Result<String, Failure>> {
    let [_, asked] = walked.chain.as_slice() else {
        return None;
    };
    if root.tab != Tab::Answered || asked.name != LEAF {
        return None;
    }
    // The shell is the name the leaf took, wherever else its own word
    // or an option's value stands on the line.
    let shells = names_taken(root, walked);
    let name = &root.name;
    let refused = match shells.as_slice() {
        // A reader of a record that met a script would take it for one,
        // so it's refused, as a group typed bare is (lib.rs).
        ["zsh"] if machine => Failure::new(
            Exit::Usage,
            format!("{name} {LEAF} prints a script and no record"),
        )
        .because("a shell reads it, so it has no form but its own"),
        ["zsh"] => return Some(Ok(ZSH.replace("NAME", name))),
        [] => Failure::new(
            Exit::Usage,
            format!("{name} {LEAF} takes the shell it's for"),
        )
        .because("zsh is the only one written yet"),
        _ => Failure::new(
            Exit::Usage,
            format!("{name} {LEAF} is written for zsh alone"),
        )
        .because("no other shell's script is written yet"),
    };
    Some(Err(refused.try_this(format!("{name} {LEAF} zsh"))))
}

/// What Tab offers for the last of `words`, the one being typed, after
/// the words before it. Nothing where those don't walk, since a line
/// that's wrong has its refusal to say so, and nothing past `--` or a
/// subcommand that hands its words on, which another program reads.
fn offers(root: &Help, words: &[String]) -> Vec<Offer> {
    let (current, before) = match words.split_last() {
        Some((current, before)) => (current.as_str(), before),
        None => ("", words),
    };
    if root.hands_on.is_some() || before.iter().any(|word| word == "--") {
        return Vec::new();
    }
    // `help` before the words asks about them, as the kit reads it, so
    // the words after it complete as they would without it. The kit
    // takes the shared flags out first, so a flag's value isn't a word.
    // A command that holds none isn't walked, so `help` is a word of
    // its own there, as it is for one with a subcommand of that name.
    let mut before = before.to_vec();
    let first = first_word(&before);
    let its_own = root.subs.is_empty() || root.subs.iter().any(|sub| sub.name == "help");
    if let Some(at) = first
        && before[at] == "help"
        && !its_own
    {
        before.remove(at);
    }
    // A person typed the line, wherever the script runs, so a word cut
    // short is read as it would be when the line is entered.
    let Ok(walked) = tree::walk_formed(root, &before, &[], Cuts::Read) else {
        return Vec::new();
    };
    let Some(here) = walked.chain.last().copied() else {
        return Vec::new();
    };
    if walked.handed.is_some() {
        return Vec::new();
    }
    // An option's value is offered only once the line is known to be
    // the kit's to read, and as the level it reached spells it.
    if let Some(flag) = before.last()
        && flag.starts_with('-')
        && !flag.contains('=')
        && tree::takes_value(root, flag)
    {
        return values(root, &walked.chain, flag);
    }
    // One joined to its option, as `--color=always`, is one word to zsh,
    // which matches it whole, so each is offered with its option.
    if let Some((flag, _)) = current.split_once('=')
        && flag.starts_with('-')
        && tree::takes_value(root, flag)
    {
        let joined = |value: Offer| offer(&format!("{flag}={}", value.word), &value.about);
        return values(root, &walked.chain, flag)
            .into_iter()
            .map(joined)
            .collect();
    }
    if current.starts_with('-') {
        return options(root, here);
    }
    words_under(root, here, &walked)
}

/// Where the first word that isn't a flag or a shared flag's value is,
/// as the kit finds `help` once the shared flags are out; a command's
/// own option keeps its value among the words, so that's a word.
fn first_word(words: &[String]) -> Option<usize> {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if !word.starts_with('-') {
            return Some(at);
        }
        let valued = word == "--format" || word == "--color";
        at += if valued { 2 } else { 1 };
    }
    None
}

/// The words an option's value spells out, as `auto`, `always` and
/// `never` for `--color WHEN`: those of the two every command shares,
/// and any an option of the command's own names as `fast|slow`, as the
/// level the line reached spells them, `chain` being the way down to
/// it. Two levels may take one option with words of their own, so the
/// deepest on the way that takes it says them. Where none does, the
/// option is typed ahead of the command it's for, which is still to
/// come: the levels under the one reached say them, where each that
/// takes it spells the same, and otherwise none are known.
fn values(root: &Help, chain: &[&Help], flag: &str) -> Vec<Offer> {
    match flag {
        "--format" => {
            return ["text", "json", "jsonl"]
                .into_iter()
                .chain(root.forms.iter().map(String::as_str))
                .map(|form| offer(form, ""))
                .collect();
        }
        "--color" => {
            return ["auto", "always", "never"]
                .into_iter()
                .map(|when| offer(when, ""))
                .collect();
        }
        _ => {}
    }
    let spells = |help: &Help| {
        let named = |option: &&Entry| tree::flag_names(&option.name).any(|name| name == flag);
        help.options.iter().find(named).map(|option| {
            let value = option.name.rsplit(' ').next().unwrap_or_default();
            spelt(value, false, &option.words)
        })
    };
    if let Some(spelt) = chain.iter().rev().find_map(|help| spells(help)) {
        return spelt;
    }
    let mut under: Vec<&Help> = chain.last().map_or_else(Vec::new, |here| vec![*here]);
    let mut at = 0;
    while let Some(help) = under.get(at) {
        under.extend(&help.subs);
        at += 1;
    }
    let mut spelt = under.into_iter().filter_map(spells);
    let first = spelt.next().unwrap_or_default();
    let words = |offers: &[Offer]| -> Vec<String> {
        offers.iter().map(|offer| offer.word.clone()).collect()
    };
    if spelt.all(|other| words(&other) == words(&first)) {
        first
    } else {
        Vec::new()
    }
}

/// The words a placeholder spells out, each with `about`: what a usage
/// line leaves in small letters, a word typed as it stands, as `zsh`,
/// or each of a choice, as `on|off`. `stands` is whether it was declared
/// as such a word, brackets and all (`Help::word`). A name to fill in,
/// as `WHEN`, `[words]...` or `<name>`, spells none.
fn spelt(placeholder: &str, stands: bool, about: &str) -> Vec<Offer> {
    if !stands && (placeholder.starts_with(['<', '[']) || placeholder.ends_with("...")) {
        return Vec::new();
    }
    placeholder
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split('|')
        .filter(|part| part.chars().any(char::is_lowercase))
        .map(|part| offer(part, about))
        .collect()
}

/// The options a level's help lists, its own and then the ones every
/// command shares, each by its long name where it has one.
fn options(root: &Help, here: &Help) -> Vec<Offer> {
    let named = |entry: &Entry| {
        let mut names = tree::flag_names(&entry.name);
        let first = names.next()?;
        let long = names.find(|name| name.starts_with("--"));
        Some(offer(long.unwrap_or(first), &entry.words))
    };
    here.options
        .iter()
        .chain(&root.shared_options())
        .filter_map(named)
        .collect()
}

/// The names a command answers for where the line stands, or none
/// where it takes longer than it was told Tab waits (`Asked::within`),
/// the one wait there is, or panics. It's asked on a thread
/// of its own, left behind where it's slow, which ends with the run. A
/// name may be a stranger's, and one that begins with a dash once it's
/// drawn, as a device called `-v` or `--help`, is left out: put on the
/// line it would be read as an option and never as the name.
fn named(names: Names, stood: Asked) -> Vec<Offer> {
    let within = stood.within;
    let (answer, heard) = mpsc::channel();
    thread::spawn(move || answer.send((names.0)(&stood)));
    let dashed = |word: &str| layout::seen(word).starts_with('-');
    heard
        .recv_timeout(within)
        .unwrap_or_default()
        .iter()
        .filter(|(word, _)| !dashed(word))
        .map(|(word, about)| offer(word, about))
        .collect()
}

/// The words that may come next at the level the walk reached: what its
/// next argument spells out, where it takes one, or the names the
/// command knows for it, and the commands its help lists, where the
/// walk would read the word as one.
fn words_under(root: &Help, here: &Help, walked: &Walked<'_>) -> Vec<Offer> {
    let filled = walked.filled;
    let names = tree::takes_name(here, filled);
    let mut offered = Vec::new();
    if names && let Some(argument) = here.arguments.get(filled).or(here.arguments.last()) {
        let stands = here.stands.contains(&argument.name);
        offered.extend(spelt(&argument.name, stands, &argument.words));
        if offered.is_empty()
            && let Some(knows) = root.names
        {
            let level = |help: &&Help| help.name.clone();
            let stood = Asked {
                path: walked.chain.iter().skip(1).map(level).collect(),
                argument: argument.name.clone(),
                given: names_taken(root, walked)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
                within: PATIENCE,
            };
            offered.extend(named(knows, stood));
        }
    }
    let first = filled == 0 && !walked.left;
    // A level that only lists its commands reads its words its own way
    // past the first, and one that takes a name takes it before any
    // command, unless the name is words to search by.
    let under = if here.subs.is_empty() {
        first
    } else {
        !names || (first && tree::searches(here))
    };
    if under {
        let listed = here.commands.iter().filter_map(|entry| {
            let word = entry.name.split_whitespace().next()?;
            Some(offer(word, &entry.words))
        });
        offered.extend(listed);
        let subs = here.subs.iter().filter(|sub| sub.listed);
        offered.extend(subs.map(|sub| offer(&sub.name, &sub.about)));
    }
    offered
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn thing() -> Help {
        Help::new("thing", "A thing")
            .group()
            .subcommand(
                Help::new("rows", "The rows it keeps")
                    .group()
                    .subcommand(
                        Help::new("list", "List every row")
                            .option("--all", "List the hidden too")
                            .option("-n, --lines N", "List at most N")
                            .option("--order name|age", "Sort by name or by age"),
                    )
                    .subcommand(Help::new("show", "Show one row").argument("NAME", "The row"))
                    .subcommand(Help::new("shown", "An old word").unlisted()),
            )
            .subcommand(
                Help::new("nodes", "The nodes")
                    .argument("[NAME]", "The node")
                    .option("--order speed|place", "Sort by speed or by place")
                    .subcommand(Help::new("devices", "The devices on it")),
            )
            .subcommand(
                Help::new("light", "Turn the light")
                    .argument("on|off", "Which way")
                    .option("--tone warm|cool", "Its tone"),
            )
            .subcommand(Help::new("note", "Note why").argument("[why...]", "The reason"))
            .subcommand(
                Help::new("repo", "A repository")
                    .argument("NAME", "Which one")
                    .word("[changes]", "Its open changes"),
            )
            .subcommand(Help::new("secret", "Keep a secret").words_unsaid())
            .subcommand(Help::new("run", "Run a program").hands_words_on(&[]))
            .completes()
    }

    fn typed(line: &str) -> Vec<String> {
        line.split(' ').map(str::to_owned).collect()
    }

    fn words(line: &str) -> Vec<String> {
        let offered = offers(&thing(), &typed(line));
        offered.into_iter().map(|offer| offer.word).collect()
    }

    #[test]
    fn tab_offers_the_commands_help_lists_in_its_order() {
        assert_eq!(
            words(""),
            [
                "rows",
                "nodes",
                "light",
                "note",
                "repo",
                "secret",
                "run",
                "completion"
            ]
        );
        assert_eq!(words("rows "), ["list", "show"]);
        // The word being typed is zsh's to match, so it narrows nothing.
        assert_eq!(words("rows sh"), ["list", "show"]);
        // `help` before the words asks about them.
        assert_eq!(words("help rows "), ["list", "show"]);
        let offered = offers(&thing(), &typed("rows "));
        assert_eq!(offered[0], offer("list", "List every row"));
    }

    #[test]
    fn tab_reads_a_word_cut_short_before_it() {
        assert_eq!(words("ro "), ["list", "show"]);
        // One that fits two commands leads nowhere, so nothing follows.
        assert_eq!(words("r "), [""; 0]);
    }

    #[test]
    fn tab_offers_no_command_where_a_name_goes() {
        assert_eq!(words("rows show "), [""; 0]);
        assert_eq!(words("nodes "), [""; 0]);
        assert_eq!(words("nodes Study "), ["devices"]);
    }

    #[test]
    fn tab_offers_the_words_an_argument_spells_out() {
        assert_eq!(words("light "), ["on", "off"]);
        assert_eq!(words("completion "), ["zsh"]);
        assert_eq!(words("light on "), [""; 0]);
        assert_eq!(words("repo core "), ["changes"]);
        // A name to fill in is spelt in small letters by some, and is
        // still no word to offer.
        assert_eq!(words("note "), [""; 0]);
    }

    /// Where the line stood, said back as the one name known.
    fn asked_back(asked: &Asked) -> Vec<(String, String)> {
        let stood = [
            asked.path.join(" "),
            asked.argument.clone(),
            asked.given.join(" "),
        ];
        vec![(stood.join("/"), "where it stood".to_owned())]
    }

    #[test]
    fn tab_asks_the_command_for_a_name_its_help_can_t_spell() {
        let help = thing().completes_with(asked_back);
        let named = |line: &str| -> Vec<String> {
            let offered = offers(&help, &typed(line));
            offered.into_iter().map(|offer| offer.word).collect()
        };
        // The level the line reached, the argument a name goes in and
        // the names that level has, each as declared and typed.
        assert_eq!(named("nodes "), ["nodes/[NAME]/"]);
        assert_eq!(named("rows show "), ["rows show/NAME/"]);
        assert_eq!(named("note "), ["note/[why...]/"]);
        assert_eq!(named("note it broke "), ["note/[why...]/it broke"]);
        // A cut word is asked about as the name it stands for, and an
        // option and its value are no name.
        assert_eq!(named("ro sho "), ["rows show/NAME/"]);
        assert_eq!(
            named("--color never nodes --order place "),
            ["nodes/[NAME]/"]
        );
        let offered = offers(&help, &typed("nodes "));
        assert_eq!(offered[0].about, "where it stood");
        // Asked only where a name goes and the help spells none: not
        // for a command, a word that stands, an option or its value.
        assert_eq!(named(""), words(""));
        assert_eq!(named("nodes Study "), ["devices"]);
        assert_eq!(named("light "), ["on", "off"]);
        assert_eq!(named("repo core "), ["changes"]);
        assert_eq!(named("nodes -"), words("nodes -"));
        assert_eq!(named("nodes --order "), ["speed", "place"]);
        assert_eq!(named("rows show one "), [""; 0]);
        // One that only completes is asked nothing.
        assert_eq!(words("nodes "), [""; 0]);
    }

    #[test]
    fn a_name_answered_is_held_to_one_line_as_any_word_offered() {
        fn odd(_: &Asked) -> Vec<(String, String)> {
            vec![
                ("Study".to_owned(), "the\tnode\nupstairs".to_owned()),
                ("Hall\nrm".to_owned(), "two lines".to_owned()),
                (String::new(), "no word".to_owned()),
                ("Front Door".to_owned(), String::new()),
            ]
        }
        let help = thing().completes_with(odd);
        let ending = ran_as(&help, "__complete -- nodes ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(ending.stdout, "Study\tthe node upstairs\nFront Door\t\n");
    }

    #[test]
    fn a_name_answered_keeps_no_character_the_kit_draws_nowhere() {
        // A device is named by whoever joins the network, and a name
        // that turns its letters around, or hides some, would put a
        // word on the line that isn't the one read.
        fn strange(_: &Asked) -> Vec<(String, String)> {
            vec![
                (
                    "Den\u{202e}nip".to_owned(),
                    "a node\u{200b}\u{2066} upstairs".to_owned(),
                ),
                ("\u{202e}\u{200f}".to_owned(), "nothing drawn".to_owned()),
                ("Caf\u{e9} \u{1f1e8}\u{1f1e6}".to_owned(), String::new()),
                // Tags that spell a word nothing draws, and a flag's own,
                // in a name and in what it means.
                (
                    "Hall\u{e0072}\u{e006d}".to_owned(),
                    "by \u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}\u{e0072}"
                        .to_owned(),
                ),
                (
                    "Den\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}\u{e0072}"
                        .to_owned(),
                    String::new(),
                ),
            ]
        }
        let help = thing().completes_with(strange);
        let ending = ran_as(&help, "__complete -- nodes ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(
            ending.stdout,
            "Dennip\ta node upstairs\nCaf\u{e9} \u{1f1e8}\u{1f1e6}\t\n\
             Hall\tby \u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}\n\
             Den\u{1f3f4}\u{e0067}\u{e0062}\u{e0073}\u{e0063}\u{e0074}\u{e007f}\t\n"
        );
    }

    #[test]
    fn a_name_answered_that_would_be_read_as_an_option_is_never_offered() {
        // A name put on the line is read as any word there is, so one
        // that begins with a dash, or does once what's never drawn is
        // out of it, would be an option: the kit's own, or one refused.
        fn dashed(_: &Asked) -> Vec<(String, String)> {
            let names = [
                "-v",
                "--help",
                "\u{200b}--json",
                "\u{e0072}--yes",
                "-",
                "Front-Door",
            ];
            let device = |name: &str| (name.to_owned(), "a device".to_owned());
            names.into_iter().map(device).collect()
        }
        let help = thing().completes_with(dashed);
        let ending = ran_as(&help, "__complete -- nodes ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(
            ending.stdout, "Front-Door\ta device\n",
            "a name that reads as an option was offered"
        );
    }

    #[test]
    fn tab_waits_on_a_slow_command_but_never_long() {
        // Through the walk Tab takes, not the asking alone: a command
        // a third of a second in answering is heard, and one that never
        // answers gives the line back within what a person waits.
        fn slow(asked: &Asked) -> Vec<(String, String)> {
            std::thread::sleep(Duration::from_millis(300));
            asked_back(asked)
        }
        /// How many times the walk asked the command that never answers.
        static ASKED: AtomicUsize = AtomicUsize::new(0);
        fn never(_: &Asked) -> Vec<(String, String)> {
            ASKED.fetch_add(1, Ordering::SeqCst);
            loop {
                std::thread::park();
            }
        }
        /// How long the command was told Tab waits, as the one name.
        fn told(asked: &Asked) -> Vec<(String, String)> {
            let within = format!("{:?}", asked.within);
            vec![(within, "how long Tab waits".to_owned())]
        }
        let tabbed = |names: fn(&Asked) -> Vec<(String, String)>| {
            let began = std::time::Instant::now();
            let offered = offers(&thing().completes_with(names), &typed("nodes "));
            (offered, began.elapsed())
        };
        let (offered, _) = tabbed(slow);
        assert_eq!(
            offered,
            [offer("nodes/[NAME]/", "where it stood")],
            "a command a third of a second in answering wasn't heard"
        );
        // The walk tells the command the second the convention gives
        // it, and what it tells is the one wait there is: the asking
        // waits on nothing else, which the test under this one holds
        // it to. So a walk that waited longer, by whatever route, tells
        // something else here, with no clock to give a busy builder
        // room on.
        let (offered, _) = tabbed(told);
        assert_eq!(
            offered,
            [offer("1s", "how long Tab waits")],
            "Tab waits a second on a command, as docs/commands.md says"
        );
        let (offered, took) = tabbed(never);
        assert_eq!(offered, [], "a command that never answered was heard");
        assert!(
            took >= PATIENCE,
            "Tab gave the line back in {took:?}, before the {PATIENCE:?} it waits"
        );
        // And it asks once: a walk that asked again would wait the
        // second over again, which no clock here could tell from a busy
        // builder.
        assert_eq!(
            ASKED.load(Ordering::SeqCst),
            1,
            "the walk asked a command that never answers more than once, waiting each time"
        );
    }

    #[test]
    fn tab_offers_no_name_from_a_command_that_keeps_it_waiting_or_fails() {
        fn never(_: &Asked) -> Vec<(String, String)> {
            loop {
                std::thread::park();
            }
        }
        fn fails(_: &Asked) -> Vec<(String, String)> {
            panic!("the record was unreadable")
        }
        let stood = |within: Duration| Asked {
            path: vec!["nodes".to_owned()],
            argument: "[NAME]".to_owned(),
            given: Vec::new(),
            within,
        };
        // The asking waits what the command was told and on nothing
        // else: told a twentieth of a second, it gives the line back
        // before the second the walk tells, which the walk is never
        // back under, so no wait fixed anywhere passes both.
        let soon = Duration::from_millis(50);
        let began = std::time::Instant::now();
        let offered = named(Names(never), stood(soon));
        let took = began.elapsed();
        assert_eq!(offered, [], "a command that never answered was heard");
        assert!(
            took >= soon && took < PATIENCE,
            "an asking told to wait {soon:?} kept the line {took:?}"
        );
        assert_eq!(
            named(Names(fails), stood(PATIENCE)),
            [],
            "a command that panicked was heard"
        );
        assert_eq!(
            named(Names(asked_back), stood(PATIENCE)),
            [offer("nodes/[NAME]/", "where it stood")],
            "a command that answered at once wasn't heard"
        );
    }

    #[test]
    fn tab_offers_a_level_s_options_and_the_shared_ones() {
        assert_eq!(
            words("rows list -"),
            [
                "--all",
                "--lines",
                "--order",
                "--json",
                "--format",
                "--color",
                "--verbose",
                "--help",
                "--version"
            ]
        );
        assert_eq!(
            words("rows -"),
            [
                "--json",
                "--format",
                "--color",
                "--verbose",
                "--help",
                "--version"
            ]
        );
    }

    #[test]
    fn tab_offers_the_words_an_option_s_value_spells_out() {
        assert_eq!(words("rows list --format "), ["text", "json", "jsonl"]);
        assert_eq!(words("--color "), ["auto", "always", "never"]);
        assert_eq!(words("rows list --order "), ["name", "age"]);
        // A value that's a name to fill in is never a command.
        assert_eq!(words("rows list --lines "), [""; 0]);
    }

    #[test]
    fn tab_offers_an_option_s_values_as_the_level_the_line_reached_spells_them() {
        // Two levels take --order, each with words of its own.
        assert_eq!(words("rows list --order "), ["name", "age"]);
        assert_eq!(words("nodes --order "), ["speed", "place"]);
        assert_eq!(words("nodes Study --order "), ["speed", "place"]);
        // An option typed past the level that takes it is still that
        // level's, the nearest on the way up.
        assert_eq!(words("nodes Study devices --order "), ["speed", "place"]);
        // Before the command it's for, an option is offered its words
        // only where every level still to come spells them the same.
        assert_eq!(words("--tone "), ["warm", "cool"]);
        assert_eq!(words("--order "), [""; 0]);
        // A level that neither takes the option nor leads to one that
        // does has no words for it.
        assert_eq!(words("rows --tone "), [""; 0]);
        assert_eq!(words("nodes Study devices --tone "), [""; 0]);
    }

    #[test]
    fn tab_offers_a_value_joined_to_its_option_whole() {
        // zsh matches the whole word being typed, so each is offered
        // with the option it's joined to.
        assert_eq!(
            words("--color=al"),
            ["--color=auto", "--color=always", "--color=never"]
        );
        assert_eq!(
            words("rows list --format="),
            ["--format=text", "--format=json", "--format=jsonl"]
        );
        assert_eq!(words("nodes --order="), ["--order=speed", "--order=place"]);
        // A value that's a name to fill in spells none, and the options
        // aren't offered in its place.
        assert_eq!(words("rows list --lines="), [""; 0]);
    }

    #[test]
    fn tab_offers_nothing_where_the_line_isn_t_the_kit_s_to_read() {
        for line in [
            "rows list -- ",
            "run ",
            "run -",
            "rosw ",
            "rows list more ",
            // An option's value is the kit's to offer only on a line
            // that is: not after a command that hands its words on, nor
            // after a wrong word.
            "run --color ",
            "run --color=",
            "rosw --format ",
            "rosw --format=",
        ] {
            assert_eq!(words(line), [""; 0], "{line:?} was offered words");
        }
    }

    #[test]
    fn tab_says_back_no_word_that_was_typed() {
        // Each line walks and is offered words, so what's offered was
        // worked out, and the typed word is before the cursor or under it.
        for line in [
            "repo hunter2 ",
            "nodes hunter2 ",
            "rows list --order hunter2",
            "--color hunter2",
            "--color=hunter2",
            "rows list --order=hunter2",
        ] {
            let asked = typed(&format!("__complete -- {line}"));
            let answer = answered(&thing(), &asked).unwrap_or_default();
            assert!(!answer.is_empty(), "{line:?} was offered nothing");
            assert!(
                !answer.contains("hunter2"),
                "{line:?}: a typed word came back: {answer}"
            );
        }
    }

    #[test]
    fn help_after_a_shared_flag_and_its_value_completes_as_the_kit_reads_it() {
        for line in [
            "help rows ",
            "--color always help rows ",
            "--format json help rows ",
        ] {
            assert_eq!(words(line), ["list", "show"], "{line:?}");
        }
    }

    #[test]
    fn the_leaf_lists_its_own_exits_not_the_commands() {
        let help = thing().exit(Exit::Failed, "the rows weren't read");
        let walked = tree::walk(&help, &typed("completion")).expect("it walks");
        let shown = walked.shown();
        assert!(
            !shown.exits.iter().any(|(exit, _)| *exit == Exit::Failed),
            "the leaf took the command's exits: {:?}",
            shown.exits
        );
    }

    #[test]
    fn only_a_shared_flags_value_is_passed_over_looking_for_help() {
        // The kit takes --format and --color out with their values; an
        // option of the command's own keeps its value among the words.
        assert_eq!(first_word(&typed("--color always help")), Some(2));
        assert_eq!(first_word(&typed("--order name help")), Some(1));
    }

    #[test]
    fn the_script_is_answered_a_word_a_tab_and_its_meaning_a_line() {
        let answer = answered(&thing(), &typed("__complete -- rows "));
        assert_eq!(
            answer.as_deref(),
            Some("list\tList every row\nshow\tShow one row\n")
        );
        // A command that doesn't complete reads the word as any other.
        let plain = Help::new("thing", "A thing").subcommand(Help::new("rows", "The rows"));
        assert_eq!(answered(&plain, &typed("__complete -- ")), None);
        assert_eq!(answered(&thing(), &typed("rows list")), None);
    }

    #[test]
    fn an_offer_that_can_t_stand_on_a_line_is_left_out() {
        let lines = [
            offer("a\tb", "Split"),
            offer("", "Empty"),
            offer("ok", "Two\nlines"),
        ];
        assert_eq!(lines.iter().fold(String::new(), said), "ok\tTwo lines\n");
    }

    #[test]
    fn the_script_names_its_command_and_asks_it_on_each_tab() {
        // That it runs no word as code is a real zsh's to show
        // (tests/relays-tab.zsh).
        let help = thing();
        let walked = tree::walk(&help, &typed("completion zsh")).expect("it walks");
        let written = script(&help, &walked, false).expect("the leaf was asked");
        let written = written.expect("zsh is written for");
        assert!(written.starts_with("#compdef thing\n"), "{written}");
        assert!(written.contains("thing __complete -- "), "{written}");
        assert!(!written.contains("NAME"), "a NAME was left in: {written}");
    }

    #[test]
    fn a_shell_but_zsh_is_refused_naming_the_line_that_works() {
        let help = thing();
        for (line, what) in [
            (
                "completion bash",
                "thing completion is written for zsh alone",
            ),
            ("completion", "thing completion takes the shell it's for"),
            // A shell spelt as the leaf is, is still a shell given.
            (
                "completion completion",
                "thing completion is written for zsh alone",
            ),
            (
                "completion zsh -- bash",
                "thing completion is written for zsh alone",
            ),
        ] {
            let walked = tree::walk(&help, &typed(line)).expect("it walks");
            let refused = script(&help, &walked, false).expect("the leaf was asked");
            let failure = refused.expect_err("only zsh is written for");
            assert_eq!(failure.exit, Exit::Usage, "{line}");
            assert_eq!(failure.what, what, "{line}");
            assert_eq!(failure.then.as_deref(), Some("thing completion zsh"));
        }
        // An option's value is no shell, and a shell past `--` is one.
        for line in ["--tone warm completion zsh", "completion -- zsh"] {
            let walked = tree::walk(&help, &typed(line)).expect("it walks");
            let written = script(&help, &walked, false).expect("the leaf was asked");
            assert!(written.is_ok(), "{line} was refused: {written:?}");
        }
        let walked = tree::walk(&help, &typed("rows list")).expect("it walks");
        assert_eq!(
            script(&help, &walked, false),
            None,
            "a line that doesn't reach the leaf was answered as asking for its script"
        );
    }

    /// A whole run of the command off a terminal, as the script's is.
    fn ran(line: &str) -> crate::Ending {
        ran_as(&thing(), line)
    }

    /// The same, of a command declared as `help`.
    fn ran_as(help: &Help, line: &str) -> crate::Ending {
        let environment = crate::Environment::of([false; 3], &[]);
        crate::run(help, "1.0", &environment, typed(line), |_| {
            panic!("{line} started the command")
        })
    }

    #[test]
    fn the_script_is_refused_a_program_that_asks_for_a_record() {
        for line in ["completion zsh --json", "completion zsh --format jsonl"] {
            let ending = ran(line);
            assert_eq!(ending.exit, Exit::Usage, "{line}: {}", ending.stdout);
            assert!(
                !ending.stdout.contains("#compdef"),
                "{line} answered a record's reader with a script"
            );
            assert!(
                ending
                    .stderr
                    .contains("thing completion prints a script and no record"),
                "{line}: {}",
                ending.stderr
            );
        }
        // Which shell it's for is said first, since no form mends that.
        let ending = ran("completion bash --json");
        assert!(
            ending.stderr.contains("is written for zsh alone"),
            "{}",
            ending.stderr
        );
    }

    #[test]
    fn a_command_that_can_t_complete_as_it_asks_says_so_at_every_run() {
        let leaf = || Help::new("go", "Go");
        let plain = || Help::new("thing", "A thing");
        for (help, why) in [
            (
                plain().subcommand(leaf()).hands_words_on(&[]).completes(),
                "it hands every word on, so none is left to complete",
            ),
            (
                plain()
                    .argument("NAME", "Which")
                    .subcommand(leaf())
                    .completes(),
                "it takes NAME before any command, so completion would be read as that",
            ),
            (
                plain().command("go", "Go").completes(),
                "it lists go and declares no subcommand for it, so the kit would refuse it",
            ),
            // The same a level down, where the walk refuses it as well.
            (
                plain()
                    .subcommand(
                        Help::new("rows", "Rows")
                            .group()
                            .command("go", "Go")
                            .subcommand(Help::new("list", "List")),
                    )
                    .completes(),
                "rows lists go and declares no subcommand for it, so the kit would refuse it",
            ),
            (
                plain().completes(),
                "it holds no command to complete, and one that is its own leaf gains no word",
            ),
            (
                plain()
                    .subcommand(Help::new("completion", "Its own"))
                    .completes(),
                "it declares a completion command of its own, which the kit's would hide",
            ),
            (
                plain()
                    .completes()
                    .subcommand(Help::new("completion", "Its own")),
                "it declares a completion command of its own, which the kit's would hide",
            ),
            (
                plain().subcommand(Help::new("rows", "Rows").subcommand(leaf()).completes()),
                "rows asks to, and only the command's own help can",
            ),
        ] {
            for line in ["go", "completion zsh", "__complete -- ", "--help"] {
                let ending = ran_as(&help, line);
                assert_eq!(ending.exit, Exit::Bug, "{why}: {line} ended otherwise");
                assert_eq!(
                    ending.stderr,
                    format!("\u{2715} thing can't complete as its help asks\n  {why}\n"),
                    "{line}"
                );
                assert_eq!(ending.stdout, "", "{why}: {line} answered all the same");
            }
        }
    }

    #[test]
    fn a_level_that_reads_its_listed_words_itself_still_completes() {
        // A level that declares no subcommand reads the words it lists
        // its own way, and one handed on is another program's to read,
        // so neither's list is held to what the kit would walk.
        let only_lists = Help::new("rows", "Rows").command("go", "Go");
        let handed = Help::new("other", "Another program's")
            .command("go", "Go")
            .subcommand(Help::new("list", "List"))
            .hands_words_on(&[]);
        let help = Help::new("thing", "A thing")
            .subcommand(only_lists)
            .subcommand(handed)
            .completes();
        let ending = ran_as(&help, "__complete -- rows ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(ending.stdout, "go\tGo\n");
    }

    #[test]
    fn a_level_that_takes_a_listed_word_as_a_name_still_completes() {
        // Where a level's last argument takes every word left, the walk
        // reads a word it lists as one of those and refuses nothing, so
        // its list isn't held to its subcommands either.
        // Words that may be left out are looked for after a subcommand,
        // so `list` is reached there; words that must be given take
        // `list` too, as one of them. Neither refuses `all`.
        for (takes, reached) in [
            ("[words]...", "thing find list"),
            ("<words>...", "thing find"),
        ] {
            let finds = Help::new("find", "Find")
                .argument(takes, "What to look for")
                .command("all", "Everything")
                .subcommand(Help::new("list", "List"));
            let help = Help::new("thing", "A thing").subcommand(finds).completes();
            let ending = ran_as(&help, "__complete -- find ");
            assert_eq!(ending.exit, Exit::Done, "{takes}: {}", ending.stderr);
            for line in ["find all", "find all list"] {
                let walked = tree::walk(&help, &typed(line));
                assert!(walked.is_ok(), "{takes}: {line} was refused");
            }
            let walked = tree::walk(&help, &typed("find list")).expect("find list is walked");
            assert_eq!(
                walked.shown().name,
                reached,
                "{takes}: find list was read another way"
            );
        }
        // The levels under one that takes every word are still held:
        // the walk reaches rows, and refuses the word it lists.
        let rows = Help::new("rows", "Rows")
            .command("go", "Go")
            .subcommand(Help::new("list", "List"));
        let finds = Help::new("find", "Find")
            .argument("[words]...", "What to look for")
            .command("all", "Everything")
            .subcommand(rows);
        let help = Help::new("thing", "A thing").subcommand(finds).completes();
        assert!(
            tree::walk(&help, &typed("find rows go")).is_err(),
            "the walk took the word rows lists"
        );
        let ending = ran_as(&help, "__complete -- find ");
        assert_eq!(ending.exit, Exit::Bug, "{}", ending.stdout);
        assert!(
            ending.stderr.contains("rows lists go and declares no"),
            "{}",
            ending.stderr
        );
        // One that takes a name and then a command still refuses the
        // word after the name, where Tab would offer it.
        let rows = Help::new("rows", "Rows")
            .argument("<name>", "Which")
            .command("go", "Go")
            .subcommand(Help::new("list", "List"));
        let help = Help::new("thing", "A thing").subcommand(rows).completes();
        let ending = ran_as(&help, "__complete -- rows one ");
        assert_eq!(ending.exit, Exit::Bug, "{}", ending.stdout);
        assert!(
            ending.stderr.contains("rows lists go and declares no"),
            "{}",
            ending.stderr
        );
    }

    /// A command that is its own leaf: it takes names, and an option
    /// of its own with a value.
    fn lone() -> Help {
        Help::new("thing", "Opens one thing")
            .argument("[<name>...]", "Which, by its name")
            .option("--hold", "Keep it open")
            .option("--realm REALM", "The realm asked")
            .completes_itself_with(asked_back)
    }

    #[test]
    fn a_command_that_is_its_own_leaf_answers_tab_and_gains_no_word() {
        let help = lone();
        assert_eq!(help.subs, [], "it gained a word that a name would hide");
        let named = |line: &str| -> Vec<String> {
            let offered = offers(&help, &typed(line));
            offered.into_iter().map(|offer| offer.word).collect()
        };
        assert_eq!(named(""), ["/[<name>...]/"]);
        assert_eq!(named("gate "), ["/[<name>...]/gate"]);
        assert_eq!(named("--hold --realm home gate "), ["/[<name>...]/gate"]);
        // Its run reads `help` as a name, so Tab does.
        assert_eq!(named("help "), ["/[<name>...]/help"]);
        assert_eq!(named("--realm "), [""; 0]);
        assert_eq!(named("-")[..2], ["--hold", "--realm"]);
        // The script's asking is answered by a run, which starts nothing.
        let ending = ran_as(&help, "__complete -- ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(ending.stdout, "/[<name>...]/\twhere it stood\n");
    }

    #[test]
    fn an_asking_written_for_a_line_reads_back_as_that_line() {
        let before = typed("--realm home gate");
        let asking = tab_asking(&before, "ro");
        assert_eq!(asking, typed("__complete -- --realm home gate ro"));
        assert_eq!(tab_line(&asking), Some((&before[..], "ro")));
        // The script's asking is answered as the script itself asks.
        let named = offers(&lone(), asked_about(&asking).expect("it's the asking"));
        assert_eq!(named[0].word, "/[<name>...]/gate");
        // A line with nothing typed asks about one empty word; anything
        // but the asking, and an asking about no word, is no line.
        assert_eq!(tab_line(&tab_asking(&[], "")), Some((&[][..], "")));
        for line in ["gate ro", "__complete", "__complete --"] {
            assert_eq!(tab_line(&typed(line)), None, "{line}");
        }
    }

    #[test]
    fn a_command_that_is_no_leaf_can_t_complete_as_one() {
        let leaf = || Help::new("go", "Go");
        let plain = || Help::new("thing", "A thing");
        for (help, why) in [
            (
                plain().subcommand(leaf()).completes_itself_with(asked_back),
                "it holds commands, so it isn't its own leaf and takes the completion word",
            ),
            (
                plain()
                    .hands_words_on(&[])
                    .completes_itself_with(asked_back),
                "it hands every word on, so none is left to complete",
            ),
            (
                plain().subcommand(leaf().completes_itself_with(asked_back)),
                "go asks to, and only the command's own help can",
            ),
        ] {
            for line in ["go", "__complete -- ", "--help"] {
                let ending = ran_as(&help, line);
                assert_eq!(ending.exit, Exit::Bug, "{why}: {line} ended otherwise");
                assert_eq!(
                    ending.stderr,
                    format!("\u{2715} thing can't complete as its help asks\n  {why}\n"),
                    "{line}"
                );
            }
        }
    }

    #[test]
    fn a_command_asked_twice_to_complete_gains_one_leaf() {
        let twice = thing().completes();
        assert_eq!(twice, thing());
        // Words that may be left out are looked for after its commands,
        // so the leaf is still reached past them.
        let searches = Help::new("thing", "A thing")
            .argument("[words...]", "What to look for")
            .subcommand(Help::new("go", "Go"))
            .completes();
        let ending = ran_as(&searches, "completion zsh");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(ending.stdout.lines().next(), Some("#compdef thing"));
    }

    #[test]
    fn a_run_answers_tab_and_starts_nothing() {
        let ending = ran("__complete -- rows ");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert_eq!(ending.stdout, "list\tList every row\nshow\tShow one row\n");
        // The script runs the command off a terminal, where a run refuses
        // a cut, and the line it asks about was still typed by a person.
        let ending = ran("__complete -- ro ");
        assert_eq!(ending.stdout, "list\tList every row\nshow\tShow one row\n");
        // A line that leads nowhere is answered nothing, and no refusal.
        let ending = ran("__complete -- rosw ");
        assert_eq!(
            (ending.exit, ending.stdout.as_str(), ending.stderr.as_str()),
            (Exit::Done, "", "")
        );
    }

    #[test]
    fn a_run_prints_the_script_or_says_which_shell_it_s_written_for() {
        let ending = ran("completion zsh");
        assert_eq!(ending.exit, Exit::Done, "{}", ending.stderr);
        assert!(
            ending.stdout.starts_with("#compdef thing\n"),
            "{}",
            ending.stdout
        );
        let ending = ran("completion");
        assert_eq!(ending.exit, Exit::Usage);
        assert_eq!(
            ending.stderr,
            "\u{2715} thing completion takes the shell it's for\n  \
             zsh is the only one written yet\n  try  thing completion zsh\n"
        );
        assert_eq!(ending.stdout, "", "a refusal printed a script");
        // Help is asked of the leaf as of any other, and lists it.
        let ending = ran("completion --help");
        assert!(
            ending.stdout.contains("thing completion zsh"),
            "the leaf's help didn't say the line to type: {}",
            ending.stdout
        );
        let ending = ran("--help");
        assert!(
            ending
                .stdout
                .contains("completion  Print a shell's completion script"),
            "the command's help didn't list the leaf: {}",
            ending.stdout
        );
    }
}
