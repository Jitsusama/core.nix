//! A command's tree of subcommands, walked from its words, so `eero devices
//! --help`, `eero devices -h` and `eero help devices` each answer the help
//! of `devices` alone, at any depth, and a word the tree doesn't hold is
//! refused with the nearest it does, and the line put right, before the
//! command starts (docs/commands.md, A Wrong Word). Resources read as paths, as kubectl's
//! do: a level that takes a name takes the word after it as that name
//! before any subcommand, so a node called `devices` is still
//! `eero nodes devices`, and its devices are `eero nodes devices devices`.
//! A word cut short is read as the one listed subcommand it begins, for
//! a person at a terminal alone (docs/commands.md, Short Words).
//!
//! Long because each way a line can be mistyped, at each depth and beside
//! a name, has a case here.

use std::collections::HashSet;

use crate::environment::Environment;
use crate::failure::{Exit, Failure};
use crate::flags;
use crate::help::{Help, Refuses};

/// Whether a word cut short is read as the one listed subcommand it
/// begins, as `ip a` is `ip address`. Only for a person at a terminal:
/// anywhere else it's refused, naming the whole word, so no script or
/// agent comes to depend on a cut that a new command can end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cuts {
    Read,
    Refused,
}

impl Cuts {
    /// Read where stdin is a terminal, since a person typed the line.
    pub(crate) fn typed_in(environment: &Environment) -> Self {
        if environment.stdin {
            Self::Read
        } else {
            Self::Refused
        }
    }
}

/// Where a command's words lead in its tree.
#[derive(Debug)]
pub struct Walked<'a> {
    /// Each help from the command's own down to the deepest the words
    /// name.
    pub chain: Vec<&'a Help>,
    /// The words, each alias put as the name it stands for, so the body
    /// reads one spelling of each.
    pub words: Vec<String>,
    /// Whether each level above the deepest took names before the next,
    /// which an old word typed before them, as `location set`, didn't.
    named: Vec<bool>,
    /// The words that led to the deepest level as a try-line types them
    /// again: the command, each subcommand by its name and each name as
    /// given, or as its argument is called where its level's words are
    /// unsaid. A word straight after an option no level knows isn't
    /// among them, since it's as likely that option's value as a name.
    pub(crate) typed: Vec<String>,
    /// Where the words name a subcommand that hands every word after it
    /// on (`Help::hands_words_on`), which ends the walk there.
    pub(crate) handed: Option<usize>,
    /// Whether a word was left for the deepest level to read: a name, or
    /// one its body reads its own way. A group with none left was typed
    /// bare.
    pub(crate) left: bool,
    /// Whether words follow a `--`, which only a leaf reads.
    pub(crate) past: bool,
    /// How many names the deepest level took, so what its next word may
    /// be is known (`completing.rs`).
    pub(crate) filled: usize,
}

impl Walked<'_> {
    /// The deepest help, titled with its whole path and the names the way
    /// down needs, as `eero nodes <name> devices`, and taking its parent's
    /// exits where it names none of its own.
    pub fn shown(&self) -> Help {
        let deepest = self.chain.last().copied().cloned();
        let mut shown = deepest.unwrap_or_else(|| Help::new("", ""));
        shown.name = self.titled();
        if let [whole, _, ..] = self.chain.as_slice() {
            shown.whole = Some(whole.name.clone());
            if whole.keeps_short() {
                shown.short = crate::help::Short::Kept;
            }
        }
        if shown.exits.is_empty()
            && let Some(parent) = self.chain.iter().rev().find(|help| !help.exits.is_empty())
        {
            shown.exits.clone_from(&parent.exits);
        }
        shown
    }

    /// The path as a help's title says it: each level above the deepest
    /// with the arguments it takes before the next, since a subcommand
    /// under a name needs one, unless the next was reached before them.
    /// The deepest's own are its help's to list.
    fn titled(&self) -> String {
        self.chain
            .iter()
            .enumerate()
            .flat_map(|(at, help)| {
                let named = self.named.get(at).copied().unwrap_or(false);
                let needs = if named { &help.arguments[..] } else { &[] };
                std::iter::once(help.name.as_str())
                    .chain(needs.iter().map(|argument| argument.name.as_str()))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The path the words name, as `eero nodes devices`: a command, as a
    /// try-line says it.
    pub fn path(&self) -> String {
        self.chain
            .iter()
            .map(|help| help.name.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Whether a flag the words hold takes the word after it as its value:
/// any help in the tree declares it with a value, as `--since WHEN`. The
/// whole tree, not just the way down so far, since a caller may type a
/// subcommand's flag before the subcommand.
pub(crate) fn takes_value(root: &Help, word: &str) -> bool {
    // The shared flags that take one, met where the words are walked
    // before they're taken (`handing.rs`).
    if word == "--format" || word == "--color" {
        return true;
    }
    let mut helps = vec![root];
    let mut at = 0;
    while let Some(help) = helps.get(at) {
        helps.extend(&help.subs);
        at += 1;
    }
    helps.iter().flat_map(|help| &help.options).any(|option| {
        let variants: Vec<&str> = option.name.split(", ").collect();
        let valued = variants.last().is_some_and(|last| last.contains(' '));
        valued
            && variants
                .iter()
                .any(|variant| variant.split(' ').next() == Some(word))
    })
}

/// Whether any level of the tree, or the flags every command shares,
/// takes `word` as a flag.
pub(crate) fn knows_flag(root: &Help, word: &str) -> bool {
    let mut helps = vec![root];
    let mut at = 0;
    while let Some(help) = helps.get(at) {
        helps.extend(&help.subs);
        at += 1;
    }
    helps
        .iter()
        .flat_map(|help| help.every_option())
        .any(|entry| flag_names(&entry.name).any(|name| name == word))
}

/// The options a usage line spells, as the `--raw` of `[--raw] ROW`: its
/// words that open with a dash, the `--` that ends the options aside.
pub(crate) fn spelt_flags(usage: &str) -> impl Iterator<Item = &str> {
    usage
        .split(|letter: char| !(letter.is_alphanumeric() || letter == '-'))
        .filter(|word| word.starts_with('-') && word.chars().any(|letter| letter != '-'))
}

/// The first option among `args`, before any `--`, that the command's
/// help says nothing of, and where it stands: none of `levels` declares
/// it or spells it in a usage line, and no other level of the tree
/// declares it either. One another leaf declares is left to the command,
/// which may read it at this leaf too, as a parser shared by its leaves
/// does: help can't vouch that it's stray, unless the command says its
/// help lists every option each leaf reads (`Help::lists_every_option`),
/// and then it's refused as well. A number below nothing, as
/// `-5`, is a word and no option, and a known option's value is passed
/// over as the walk passes it.
pub(crate) fn untaken<'a>(
    root: &Help,
    levels: &[&Help],
    args: &'a [String],
) -> Option<(usize, &'a str)> {
    let takes = |flag: &str| {
        levels.iter().any(|level| {
            let declared = level.options.iter();
            declared
                .flat_map(|entry| flag_names(&entry.name))
                .any(|name| name == flag)
                || level
                    .usage
                    .as_deref()
                    .is_some_and(|usage| spelt_flags(usage).any(|name| name == flag))
        })
    };
    let by_leaf = root.refuses == Refuses::KitByLeaf;
    let mut value_next = false;
    let words = args.iter().enumerate();
    for (at, word) in words.take_while(|(_, word)| *word != "--") {
        if value_next {
            value_next = false;
            continue;
        }
        if !is_option(word) {
            continue;
        }
        let flag = word.split('=').next().unwrap_or(word);
        if !takes(flag) && (by_leaf || !knows_flag(root, flag)) {
            return Some((at, flag));
        }
        value_next = !word.contains('=') && takes_value(root, word);
    }
    None
}

/// Whether a command with no subcommands reads the words before `at` in
/// a way its help doesn't say: one of them is a word, and no option or
/// option's value, that its help gives no argument for, as the `serve` of
/// a command whose help only shows it in an example. The kit walks no
/// such command's words, so they reach its body as typed, and an option
/// after one is as much the body's to read as the word was.
pub(crate) fn reads_past_its_help(help: &Help, args: &[String], at: usize) -> bool {
    let mut value_next = false;
    let mut filled = 0;
    for word in args.iter().take(at) {
        if value_next {
            value_next = false;
        } else if is_option(word) {
            value_next = !word.contains('=') && takes_value(help, word);
        } else if takes_name(help, filled) {
            filled += 1;
        } else {
            return true;
        }
    }
    false
}

/// Whether a word is typed as an option: it opens with a dash and says
/// more, and isn't a number below nothing, as `-5`.
fn is_option(word: &str) -> bool {
    let number = word
        .get(1..)
        .is_some_and(|rest| rest.parse::<f64>().is_ok());
    word.starts_with('-') && word.len() > 1 && !number
}

/// The flags an option's name gives, as `-h` and `--help` from
/// `-h, --help`, or `--since` from `--since WHEN`.
pub(crate) fn flag_names(name: &str) -> impl Iterator<Item = &str> {
    name.split(", ")
        .filter_map(|variant| variant.split(' ').next())
}

/// Whether a level's only argument is any number of words that may be
/// left out, which its subcommands' names answer before. Taken as names
/// first, those words would leave every subcommand beside them unreached.
pub(crate) fn searches(help: &Help) -> bool {
    matches!(
        help.arguments.as_slice(),
        [only] if only.name.starts_with('[') && only.name.trim_end_matches(']').ends_with("...")
    ) && !help.subs.is_empty()
}

/// Whether a level takes another word as a name, having taken `filled`.
/// A last argument takes any number when its name ends in `...`, inside
/// its optional brackets or outside them (`[why...]` or `[why]...`).
pub(crate) fn takes_name(help: &Help, filled: usize) -> bool {
    filled < help.arguments.len()
        || help
            .arguments
            .last()
            .is_some_and(|last| last.name.trim_end_matches(']').ends_with("..."))
}

/// The way from the root to each listed subcommand that can be typed
/// whole, by each word it answers to: one under a level that takes a
/// name first can't be, since the name isn't known. Nearest the root
/// first, so a word two levels hold is offered where it's shortest.
fn ways(root: &Help) -> Vec<(&str, Vec<&str>)> {
    let mut out = Vec::new();
    let mut levels: Vec<(&Help, Vec<&str>)> = vec![(root, Vec::new())];
    let mut at = 0;
    while let Some((help, way)) = levels.get(at).cloned() {
        at += 1;
        if !help.arguments.is_empty() || help.hands_on.is_some() {
            continue;
        }
        for name in help
            .commands
            .iter()
            .filter_map(|entry| entry.name.split(' ').next())
        {
            out.push((name, [way.as_slice(), &[name]].concat()));
        }
        for sub in help.subs.iter().filter(|sub| sub.listed) {
            let to: Vec<&str> = [way.as_slice(), &[sub.name.as_str()]].concat();
            out.push((sub.name.as_str(), to.clone()));
            out.extend(sub.aliases.iter().map(|alias| (alias.as_str(), to.clone())));
            levels.push((sub, to));
        }
    }
    out
}

/// A word the walk couldn't place, with the line it stood in: the words
/// before it and after; `formed`, the shared flags, which were taken out
/// of the line before it was walked; and `masked`, whether a name typed
/// on the way is said back only by what its argument is called.
struct Stray<'a> {
    root: &'a Help,
    here: &'a Help,
    args: &'a [String],
    at: usize,
    formed: &'a [String],
    masked: bool,
}

impl Stray<'_> {
    fn word(&self) -> &str {
        &self.args[self.at]
    }

    /// Whether more was typed than the command words and names a line
    /// says back: an option before the word, anything after it, a shared
    /// flag, or a name left unsaid, whose place holds what it's called.
    fn says_more(&self) -> bool {
        let before = &self.args[..self.at];
        before
            .iter()
            .any(|arg| arg.starts_with('-') && arg.len() > 1)
            || self.at + 1 < self.args.len()
            || !self.formed.is_empty()
            || self.masked
    }

    /// Whether the line can be said back whole around `meant`, the
    /// level the nearest word names, and run as it reads. Not where that
    /// level or one under it keeps its words unsaid, nor where an option
    /// typed is one such a level takes, since what was typed may be a
    /// reason. Not where it's a group no command follows, which answers
    /// only its help and refuses a machine's form. And not where it, or
    /// a level under it, hands its words on and a shared flag was taken
    /// out: said back after them, the flag would be the program's.
    ///
    /// The word may be one too many rather than one mistyped, so the
    /// words after it are read from here too, and aren't said back where
    /// they lead into a level that keeps its words unsaid, as a secret's
    /// line after a mistyped `status` would.
    ///
    /// `near` is listed with no help of its own where `meant` is none, so
    /// there is no level to judge what follows by. The kit's own `help`
    /// asks about the words after it, so they're judged as the line they
    /// name; any other word reads them its own way, so they're said back
    /// only where no level here keeps its words unsaid.
    fn runs_whole(&self, meant: Option<&Help>, near: &str) -> bool {
        let after = &self.args[self.at + 1..];
        let alone = match meant {
            Some(meant) => {
                let bare = meant.is_group() && !unwalked(self.root, after).0;
                let handed = hands_any_on(meant) && !self.formed.is_empty();
                let unsaid = leads_unsaid(self.here, after);
                !meant.keeps_any_unsaid() && !bare && !handed && !unsaid
            }
            None if near == "help" && std::ptr::eq(self.here, self.root) => {
                self.asked_help_says_all(after)
            }
            None => !self.here.keeps_any_unsaid(),
        };
        alone && !names_unsaid_option(self.root, self.args)
    }

    /// Whether the line `help` asks about, `after`, may be said back: it
    /// walks, no level on its way keeps its words unsaid, nor any under
    /// the one it reaches, and it hands none on past a shared flag. A
    /// line that doesn't walk can't be judged, so it isn't.
    fn asked_help_says_all(&self, after: &[String]) -> bool {
        let Ok(walked) = walk_formed(self.root, after, &[], Cuts::Read) else {
            return false;
        };
        let marked = walked.chain.iter().any(|level| !level.says_words);
        let deepest = walked.chain.last().copied().unwrap_or(self.root);
        let handed = hands_any_on(deepest) && !self.formed.is_empty();
        !marked && !deepest.keeps_any_unsaid() && !handed
    }

    /// The line to try with `meant` in the word's place. A line put right
    /// is run as it reads, so it's whole or it's a help. Where `whole`
    /// allows, everything typed is said back around `meant`: an option
    /// before the word as much as one after, since a line that left one
    /// out would do other than was asked. Where it can't all be said (a
    /// level's words are unsaid, the word was found elsewhere in the
    /// tree, or words past `--` are the command's own to read), the line
    /// is `lead` and `meant`, and it ends `--help` if more was typed.
    fn put_right(&self, lead: &[String], meant: &[&str], whole: bool) -> String {
        let after = &self.args[self.at + 1..];
        let quoted = |word: &String| crate::failure::shell_word(word).into_owned();
        let meant = meant.iter().map(|word| (*word).to_owned());
        let line: Vec<String> = if whole && !after.iter().any(|word| word == "--") {
            [self.root.name.clone()]
                .into_iter()
                .chain(self.args[..self.at].iter().map(quoted))
                .chain(meant)
                .chain(after.iter().map(quoted))
                .chain(self.formed.iter().cloned())
                .collect()
        } else {
            let help = self.says_more().then(|| "--help".to_owned());
            lead.iter().cloned().chain(meant).chain(help).collect()
        };
        line.join(" ")
    }
}

/// Whether any of the words before `--`, read from `from` down, could
/// name a level that keeps its words unsaid. What matters is only where
/// the words could lead, so it errs toward saying less.
fn leads_unsaid(from: &Help, words: &[String]) -> bool {
    let before: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .take_while(|word| *word != "--")
        .collect();
    reaches_unsaid(from, &before, &mut HashSet::new())
}

/// Whether `words`, read from `level`, could reach a level that keeps
/// its words unsaid. A word that names a subcommand, whole, by an alias
/// or cut short to it alone, goes down to it. Any other may be a name or
/// a value, so it's passed over; but it may be a subcommand mistyped,
/// as `secrte` is `secret`, or cut short to several, so the words after
/// it are read from each one it's near or begins too.
///
/// `read` holds each level and count of words left already read. One
/// that reached a marked level ended the reading at once, so one read
/// again can only answer no; without it a line of many such words would
/// be read once for every way through them, which doubles with each. It
/// knows a level by where it is held, so two levels alike but built apart
/// are each read, which costs a read and changes no answer.
fn reaches_unsaid(level: &Help, words: &[&str], read: &mut HashSet<(*const Help, usize)>) -> bool {
    #[cfg(test)]
    READS.with(|reads| reads.set(reads.get() + 1));
    let Some((word, rest)) = words.split_first() else {
        return false;
    };
    if !read.insert((std::ptr::from_ref(level), words.len())) {
        return false;
    }
    let answers = |sub: &&Help| sub.name == *word || sub.aliases.iter().any(|alias| alias == word);
    let begun: Vec<&Help> = level
        .subs
        .iter()
        .filter(|sub| !word.is_empty() && sub.name.starts_with(word))
        .collect();
    let placed = level.subs.iter().find(answers).or(match begun.as_slice() {
        [only] => Some(*only),
        _ => None,
    });
    if let Some(sub) = placed {
        return !sub.says_words || reaches_unsaid(sub, rest, read);
    }
    if reaches_unsaid(level, rest, read) {
        return true;
    }
    let mistyped = |sub: &&Help| {
        flags::near(word, &sub.name) || sub.aliases.iter().any(|alias| flags::near(word, alias))
    };
    let unplaced: Vec<&Help> = begun
        .into_iter()
        .chain(level.subs.iter().filter(mistyped))
        .collect();
    unplaced
        .into_iter()
        .any(|sub| !sub.says_words || reaches_unsaid(sub, rest, read))
}

// How many times this thread has asked `reaches_unsaid`, so a test
// counts a line's reads rather than timing them.
#[cfg(test)]
thread_local! {
    static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether a level, or one under it, hands its words on to a program.
fn hands_any_on(help: &Help) -> bool {
    help.hands_on.is_some() || help.subs.iter().any(hands_any_on)
}

/// Whether the words before `--` hold an option that a level whose words
/// are unsaid takes, wherever in the line it was typed, or, in a tree
/// with such a level, one no level knows, which may be that option
/// mistyped with its reason beside it.
fn names_unsaid_option(root: &Help, args: &[String]) -> bool {
    let mut levels = vec![(root, !root.says_words)];
    let mut flags = Vec::new();
    let mut at = 0;
    while let Some((help, unsaid)) = levels.get(at).copied() {
        at += 1;
        if unsaid {
            flags.extend(help.options.iter().flat_map(|own| flag_names(&own.name)));
        }
        let subs = help.subs.iter();
        levels.extend(subs.map(|sub| (sub, unsaid || !sub.says_words)));
    }
    let marked = root.keeps_any_unsaid();
    args.iter().take_while(|arg| *arg != "--").any(|arg| {
        let name = arg.split('=').next().unwrap_or(arg);
        let option = name.len() > 1 && name.starts_with('-');
        flags.contains(&name) || (marked && option && !knows_flag(root, name))
    })
}

/// The failure for a word no subcommand at its level answers to: the
/// nearest there, or else the nearest anywhere in the tree, and the line
/// to type put right. With none near, the level's commands and its help.
/// `typed` is the words that led there.
fn no_command(stray: &Stray<'_>, typed: &[String]) -> Failure {
    let (root, word) = (stray.root, stray.word());
    let path = typed_path(root, typed);
    let failure = Failure::new(Exit::Usage, format!("no {path} command called {word}"));
    let names = stray.here.command_names();
    if let Some(near) = flags::nearest(word, &names) {
        // What was typed around the word was meant for the level the
        // nearest names, so that level decides whether it's said back.
        let meant = stray.here.subs.iter().find(|sub| sub.name == near);
        let whole = stray.runs_whole(meant, near);
        return failure
            .because(format!("did you mean {near}?"))
            .try_this(stray.put_right(typed, &[near], whole));
    }
    let ways = ways(root);
    let known: Vec<&str> = ways.iter().map(|(name, _)| *name).collect();
    let meant = known
        .iter()
        .find(|name| **name == word)
        .copied()
        .or_else(|| flags::nearest(word, &known));
    if let Some((_, way)) = meant.and_then(|meant| ways.iter().find(|(name, _)| *name == meant)) {
        // What was typed around the word was for the level it was typed
        // at, which isn't the one meant, so none of it is carried over.
        return failure
            .because(format!("did you mean {}?", way.join(" ")))
            .try_this(stray.put_right(std::slice::from_ref(&root.name), way, false));
    }
    failure
        .because(format!("the commands are {}", flags::and(&names)))
        .try_this(format!("{} --help", typed.join(" ")))
}

/// The listed commands of a level that a word begins, in help's order.
/// An empty word begins none.
fn begins<'a>(here: &'a Help, word: &str) -> Vec<&'a str> {
    let mut begun = Vec::new();
    for name in here.command_names() {
        if !word.is_empty() && name.starts_with(word) && !begun.contains(&name) {
            begun.push(name);
        }
    }
    begun
}

/// The failure for a word cut short that isn't read as a command: one
/// that begins several, `begun`, each named, or one that begins a single
/// command where cuts are refused, with the line spelt whole to type.
/// `typed` is the words that led there, and `unsaid` whether a mark
/// keeps the word from being said back.
fn cut_short(stray: &Stray<'_>, begun: &[&str], typed: &[String], unsaid: bool) -> Failure {
    let word = stray.word();
    let [whole] = begun else {
        let both = if begun.len() == 2 { "both " } else { "" };
        let fits = flags::and(begun);
        let what = if unsaid {
            format!("a short word fits {both}{fits}")
        } else {
            format!("{word} is short for {both}{fits}")
        };
        return Failure::new(Exit::Usage, what)
            .because("a short word has to fit one command")
            .try_this(format!("{} --help", typed.join(" ")));
    };
    let what = if unsaid {
        format!("{whole} was cut short")
    } else {
        format!("{word} is short for {whole}")
    };
    let meant = stray.here.subs.iter().find(|sub| sub.name == *whole);
    let spelt = (!unsaid && stray.runs_whole(meant, whole))
        .then(|| spelt_whole(stray))
        .flatten();
    Failure::new(Exit::Usage, what)
        .because("a short word is read only at a terminal, so no script depends on one")
        .try_this(spelt.unwrap_or_else(|| stray.put_right(typed, &[whole], false)))
}

/// The line with every word cut short spelt whole, as it would have run
/// at a terminal, so the line to try is refused for no later cut. None
/// where the line doesn't walk even there, where it ends on a group
/// typed bare, which only answers its help, or where words past `--`
/// are the command's own to read.
fn spelt_whole(stray: &Stray<'_>) -> Option<String> {
    if stray.args.iter().any(|word| word == "--") {
        return None;
    }
    let walked = walk_formed(stray.root, stray.args, stray.formed, Cuts::Read).ok()?;
    if walked.chain.last()?.is_group() && !walked.left {
        return None;
    }
    let quoted = |word: &String| crate::failure::shell_word(word).into_owned();
    let line: Vec<String> = [stray.root.name.clone()]
        .into_iter()
        .chain(walked.words.iter().map(quoted))
        .chain(stray.formed.iter().cloned())
        .collect();
    Some(line.join(" "))
}

/// The command a refusal names: the words that led to the level, as they
/// were typed, or the root's name alone where none were.
fn typed_path(root: &Help, typed: &[String]) -> String {
    if typed.is_empty() {
        root.name.clone()
    } else {
        typed.join(" ")
    }
}

/// The flag no level knows that the word at `at` comes straight after. A
/// word there is most likely that flag's value, so the flag is what was
/// mistyped, and the word is never read as a command cut short.
fn follows_unknown<'a>(root: &Help, args: &'a [String], at: usize) -> Option<&'a String> {
    let before = at.checked_sub(1).and_then(|before| args.get(before));
    before.filter(|flag| {
        flag.len() > 1 && flag.starts_with('-') && !flag.contains('=') && !knows_flag(root, flag)
    })
}

/// What refuses a stray word, which no subcommand of its level answers to
/// and no argument takes: `typed` is the command's words as far as it,
/// and `unsaid` whether a mark keeps its words from being said back.
fn left_over(stray: &Stray<'_>, path: &str, mut typed: Vec<String>, unsaid: bool) -> Failure {
    let (root, here, args, at) = (stray.root, stray.here, stray.args, stray.at);
    let word = stray.word();
    let failure = if let Some(flag) = follows_unknown(root, args, at) {
        let known = here.every_option();
        let names: Vec<&str> = known
            .iter()
            .flat_map(|entry| flag_names(&entry.name))
            .collect();
        if unsaid {
            flags::unknown_unsaid("option", flag, &names)
        } else {
            flags::no_option(path, flag, &names)
        }
    } else if here.subs.is_empty() && unsaid {
        Failure::new(Exit::Usage, format!("{path} takes no more words")).because(
            "a word was left over, not said here, since it may be a reason or a secret's name",
        )
    } else if here.subs.is_empty() {
        Failure::new(Exit::Usage, format!("{path} takes no more words"))
            .because(format!("{word} is one too many"))
    } else if unsaid {
        // The nearest command is the kit's own word, so the line is put
        // right as far as it, and what was typed around it stays unsaid.
        let names = here.command_names();
        let failure = flags::unknown_unsaid("command", word, &names);
        if let Some(near) = flags::nearest(word, &names) {
            return failure.try_this(stray.put_right(&typed, &[near], false));
        }
        failure
    } else {
        return no_command(stray, &typed);
    };
    typed.push("--help".to_owned());
    failure.try_this(typed.join(" "))
}

/// Walks the words down the tree from `root`, which has subcommands of
/// its own. Flags are passed over, and everything from `--` on is the
/// command's. A word cut short is refused, since the words a command
/// walks for itself have been spelt whole by the kit's own walk.
///
/// # Errors
///
/// Asked wrongly, 64, for a word no subcommand at its level answers to,
/// naming the nearest that does, or for one too many after a level that
/// takes no more, or for a word cut short.
pub fn walk<'a>(root: &'a Help, args: &[String]) -> Result<Walked<'a>, Failure> {
    walk_formed(root, args, &[], Cuts::Refused)
}

/// The words with each cut and alias spelt as the name it stands for, as
/// the kit's walk reads them where `environment` is a person's terminal,
/// for a command that reads where a line goes before the kit does, as omni
/// does, so a cut goes where its whole word would, every word after it in
/// its place. Where no cut is
/// read, or the walk refuses the line, they're as typed, for the kit to
/// refuse as it would any.
pub fn spelt(root: &Help, args: &[String], environment: &Environment) -> Vec<String> {
    if Cuts::typed_in(environment) == Cuts::Refused {
        return args.to_vec();
    }
    walk_formed(root, args, &[], Cuts::Read).map_or_else(|_| args.to_vec(), |walked| walked.words)
}

/// As `walk`, for a line whose flags for the answer's form were taken out
/// before it: `formed` is those, as a line types them, so a line put
/// right says them back. `cuts` is whether a word cut short is read.
pub(crate) fn walk_formed<'a>(
    root: &'a Help,
    args: &[String],
    formed: &[String],
    cuts: Cuts,
) -> Result<Walked<'a>, Failure> {
    let mut walked = Walked {
        chain: vec![root],
        words: args.to_vec(),
        named: Vec::new(),
        typed: Vec::new(),
        handed: None,
        left: false,
        past: false,
        filled: 0,
    };
    let mut filled = 0;
    let mut value_next = false;
    // The words that led here, as a try-line types them again: each
    // subcommand by its name, and each name as given. `masked` is
    // whether one was left unsaid, so the line can't run as it reads.
    let mut typed = vec![root.name.clone()];
    let mut masked = false;
    // Where in `typed` a name stands that may be an unknown option's
    // value instead.
    let mut doubted = Vec::new();
    for (at, word) in args.iter().enumerate() {
        if value_next {
            value_next = false;
            continue;
        }
        if word == "--" {
            walked.past = at + 1 < args.len();
            break;
        }
        if word.starts_with('-') && word.len() > 1 {
            value_next = !word.contains('=') && takes_value(root, word);
            continue;
        }
        let here = walked.chain.last().copied().unwrap_or(root);
        // A mark holds for every level under the one it's on.
        let unsaid = !root.says_words || walked.chain.iter().any(|level| !level.says_words);
        let answers = |sub: &&Help| sub.name == *word || sub.aliases.contains(word);
        // An old word typed where its collection now takes a name, as
        // `findings expect KEY` before `findings KEY expect`, still
        // answers: an unlisted subcommand is the only kind matched
        // before the name, so a name never meets a listed word.
        // Words that may be left out beside subcommands, as health's
        // `[words]...`, are what's looked for only where no subcommand
        // answers, so a listed one is matched first there too.
        let first = if searches(here) {
            here.subs.iter().find(answers)
        } else {
            here.subs.iter().find(|sub| !sub.listed && answers(sub))
        };
        let old = (filled == 0).then_some(first).flatten();
        if old.is_none() && takes_name(here, filled) {
            // A level whose words are unsaid is typed again by what its
            // argument is called, never by what was given for it.
            let name = here.arguments.get(filled).or(here.arguments.last());
            masked |= unsaid && name.is_some();
            if follows_unknown(root, args, at).is_some() {
                doubted.push(typed.len());
            }
            typed.push(match name {
                Some(name) if unsaid => crate::failure::shell_word(&name.name).into_owned(),
                _ => crate::failure::shell_word(word).into_owned(),
            });
            filled += 1;
            walked.left = true;
            continue;
        }
        let stray = Stray {
            root,
            here,
            args,
            at,
            formed,
            masked,
        };
        // A whole word always wins, so a cut is looked for only where
        // none answers, and it's read only as a word help lists, whether
        // help lists the subcommand or a line the level wrote for it. A
        // level that only lists its commands reads them its own way, and
        // a word after a flag no level knows is that flag's to explain.
        let whole = old.or_else(|| here.subs.iter().find(answers));
        let begun = match whole {
            None if !here.subs.is_empty() && follows_unknown(root, args, at).is_none() => {
                begins(here, word)
            }
            _ => Vec::new(),
        };
        let cut = match begun.as_slice() {
            [only] => here.subs.iter().find(|sub| sub.name == *only),
            _ => None,
        };
        if begun.len() > 1 || (cut.is_some() && cuts == Cuts::Refused) {
            return Err(cut_short(&stray, &begun, &typed, unsaid));
        }
        if let Some(sub) = whole.or(cut) {
            walked.words[at].clone_from(&sub.name);
            typed.push(sub.name.clone());
            walked.named.push(filled > 0 || old.is_none());
            walked.chain.push(sub);
            filled = 0;
            walked.left = false;
            if sub.hands_on.is_some() {
                walked.handed = Some(at);
                break;
            }
            continue;
        }
        // A level whose subcommands are only listed, not declared with
        // help of their own, reads the rest its own way.
        if here.subs.is_empty() && !here.commands.is_empty() {
            walked.left = true;
            break;
        }
        return Err(left_over(&stray, &walked.path(), typed, unsaid));
    }
    walked.filled = filled;
    let sure = |(at, word)| (!doubted.contains(&at)).then_some(word);
    walked.typed = typed.into_iter().enumerate().filter_map(sure).collect();
    Ok(walked)
}

/// Whether the words of a command the kit doesn't walk, since its
/// subcommands are only listed, hold one for its body to read, and
/// whether words follow a `--` that no such word stands before. An
/// option's value isn't a word.
pub(crate) fn unwalked(root: &Help, args: &[String]) -> (bool, bool) {
    let mut value_next = false;
    for (at, arg) in args.iter().enumerate() {
        if value_next {
            value_next = false;
        } else if arg == "--" {
            return (false, at + 1 < args.len());
        } else if arg.starts_with('-') && arg.len() > 1 {
            value_next = !arg.contains('=') && takes_value(root, arg);
        } else {
            return (true, false);
        }
    }
    (false, false)
}

/// Every option any level of the tree takes, and the ones every command
/// shares, by each flag it's typed as.
pub(crate) fn every_flag(root: &Help) -> Vec<String> {
    let mut helps = vec![root];
    let mut at = 0;
    while let Some(help) = helps.get(at) {
        helps.extend(&help.subs);
        at += 1;
    }
    let mut names: Vec<String> = helps
        .iter()
        .flat_map(|help| help.every_option())
        .flat_map(|entry| {
            flag_names(&entry.name)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eero() -> Help {
        Help::new("eero", "the home network")
            .subcommand(
                Help::new("nodes", "every node, or one")
                    .alias("node")
                    .argument("<name>", "a node's location")
                    .subcommand(Help::new("devices", "the devices on it"))
                    .subcommand(Help::new("radios", "its radios")),
            )
            .subcommand(
                Help::new("devices", "every device, or one")
                    .alias("device")
                    .argument("<name>", "a device's name")
                    .option("--since WHEN", "only those on since"),
            )
            .subcommand(
                Help::new("internet", "the way out").subcommand(
                    Help::new("sqm", "calls and games first")
                        .argument("on|off", "turn it on or off")
                        .exit(Exit::Refused, "not signed in"),
                ),
            )
            .subcommand(
                Help::new("sqm", "calls and games first")
                    .argument("on|off", "turn it on or off")
                    .unlisted(),
            )
            .exit(Exit::Unavailable, "the daemon isn't running")
    }

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    fn path(line: &str) -> String {
        let help = eero();
        walk(&help, &words(line)).map_or_else(
            |failure| format!("refused: {}", failure.what),
            |walked| walked.path(),
        )
    }

    #[test]
    fn the_words_lead_to_the_deepest_subcommand_they_name() {
        assert_eq!(path(""), "eero");
        assert_eq!(path("devices"), "eero devices");
        assert_eq!(path("devices Pixel"), "eero devices");
        assert_eq!(path("nodes Study devices"), "eero nodes devices");
        assert_eq!(path("internet sqm on"), "eero internet sqm");
    }

    #[test]
    fn the_word_after_a_collection_is_always_a_name() {
        assert_eq!(
            path("nodes devices"),
            "eero nodes",
            "a node called devices was read as the subcommand"
        );
        assert_eq!(path("nodes devices devices"), "eero nodes devices");
    }

    #[test]
    fn a_subcommands_help_is_titled_with_the_names_it_needs() {
        let help = eero();
        let walked = walk(&help, &words("nodes Study devices")).expect("a node's devices");
        assert_eq!(
            walked.shown().name,
            "eero nodes <name> devices",
            "the title left out the name a node's devices need"
        );
        assert_eq!(walked.path(), "eero nodes devices");
        let walked = walk(&help, &words("nodes Study")).expect("a node");
        assert_eq!(
            walked.shown().name,
            "eero nodes",
            "a level's own arguments are its help's, not its title's"
        );
    }

    #[test]
    fn an_alias_is_put_as_the_name_it_stands_for() {
        let help = eero();
        let walked = walk(&help, &words("device Pixel --json")).expect("device is devices");
        assert_eq!(walked.path(), "eero devices");
        assert_eq!(
            walked.words,
            words("devices Pixel --json"),
            "the alias wasn't put as its name"
        );
    }

    #[test]
    fn a_subcommands_flag_typed_before_it_still_takes_its_value() {
        // A caller may put a subcommand's flag first, as it could before
        // the flag was its subcommand's alone.
        assert_eq!(
            path("--since nodes devices Pixel"),
            "eero devices",
            "--since's value was walked, typed before devices"
        );
    }

    #[test]
    fn a_flags_value_is_never_taken_for_a_word() {
        assert_eq!(
            path("devices --since nodes Pixel"),
            "eero devices",
            "--since's value was walked"
        );
        assert_eq!(path("devices --since=nodes"), "eero devices");
    }

    #[test]
    fn a_word_no_subcommand_answers_to_names_the_nearest() {
        let help = eero();
        let failure = walk(&help, &words("devises")).expect_err("devises is no command");
        assert_eq!(failure.exit, Exit::Usage);
        assert_eq!(failure.what, "no eero command called devises");
        assert_eq!(failure.why.as_deref(), Some("did you mean devices?"));
        assert_eq!(failure.then.as_deref(), Some("eero devices"));
        let failure = walk(&help, &words("internet sqn on")).expect_err("sqn is no command");
        assert_eq!(failure.what, "no eero internet command called sqn");
        assert_eq!(
            failure.then.as_deref(),
            Some("eero internet sqm on"),
            "the line wasn't put right whole"
        );
    }

    #[test]
    fn a_word_another_level_holds_is_offered_from_the_top() {
        let help = eero();
        let failure = walk(&help, &words("internet devises")).expect_err("no such command");
        assert_eq!(
            (failure.why.as_deref(), failure.then.as_deref()),
            (Some("did you mean devices?"), Some("eero devices")),
            "the nearest in the whole tree wasn't offered"
        );
        let failure = walk(&help, &words("sqmm")).expect_err("no such command");
        assert_eq!(
            (failure.why.as_deref(), failure.then.as_deref()),
            (
                Some("did you mean internet sqm?"),
                Some("eero internet sqm")
            ),
            "a word a level below holds wasn't offered by its whole way"
        );
        let failure = walk(&help, &words("sqmm on")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("eero internet sqm --help"),
            "a line that left out what followed the word was offered to run"
        );
        let failure = walk(&help, &words("internet radios")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("eero internet --help"),
            "a word under a level that takes a name was offered without the name"
        );
    }

    #[test]
    fn a_group_typed_bare_has_no_word_left() {
        let help = eero();
        let left = |line: &str| walk(&help, &words(line)).map(|walked| walked.left).ok();
        assert_eq!(left("internet"), Some(false));
        assert_eq!(left("internet --verbose"), Some(false));
        assert_eq!(left("devices Pixel"), Some(true), "a name wasn't counted");
        let past = |line: &str| walk(&help, &words(line)).map(|walked| walked.past).ok();
        assert_eq!(
            (left("internet -- sqm"), past("internet -- sqm")),
            (Some(false), Some(true)),
            "words past -- were taken for the group's, or weren't seen"
        );
        assert_eq!(past("internet --"), Some(false), "a closing -- was counted");
    }

    #[test]
    fn a_line_put_right_says_back_every_option_typed() {
        // A line that left one out would run as something other than what
        // was asked, as a stick written with the keys --no-keys held back.
        let help = eero();
        let then = |line: &str, formed: &[&str]| {
            let formed: Vec<String> = formed.iter().map(|flag| (*flag).to_owned()).collect();
            walk_formed(&help, &words(line), &formed, Cuts::Refused)
                .expect_err("a word is mistyped")
                .then
        };
        assert_eq!(
            then("--since today devises Pixel", &[]).as_deref(),
            Some("eero --since today devices Pixel"),
            "an option typed before the word was left out"
        );
        assert_eq!(
            then("internet sqn on", &["--json"]).as_deref(),
            Some("eero internet sqm on --json"),
            "the answer's form was left out"
        );
        assert_eq!(
            then("node Study devises", &[]).as_deref(),
            Some("eero node Study devices"),
            "the words before it weren't said back as typed"
        );
        assert_eq!(
            then("sqmm", &["--json"]).as_deref(),
            Some("eero internet sqm --help"),
            "a word found elsewhere was offered to run without the form asked"
        );
    }

    #[test]
    fn a_help_asked_of_a_mistyped_line_is_never_put_right_into_a_run() {
        // The help flag is taken out before the walk, so a line put right
        // without it would start the command that was only asked about.
        let help = eero();
        let then = |line: &str, formed: &[&str]| {
            let formed: Vec<String> = formed.iter().map(|flag| (*flag).to_owned()).collect();
            walk_formed(&help, &words(line), &formed, Cuts::Refused)
                .expect_err("a word is mistyped")
                .then
        };
        assert_eq!(
            then("internet sqn on", &["--help"]).as_deref(),
            Some("eero internet sqm on --help"),
            "the whole line lost the help it asked for"
        );
        assert_eq!(
            then("devises", &["--version"]).as_deref(),
            Some("eero devices --version"),
            "the whole line lost the version it asked for"
        );
        assert_eq!(
            then("sqmm", &["--help"]).as_deref(),
            Some("eero internet sqm --help"),
            "a word found elsewhere wasn't sent to its help, once"
        );
    }

    #[test]
    fn a_line_put_right_is_never_one_the_command_then_refuses_or_reads_otherwise() {
        let then = |help: &Help, line: &str, formed: &[&str]| {
            let formed: Vec<String> = formed.iter().map(|flag| (*flag).to_owned()).collect();
            let failure = walk_formed(help, &words(line), &formed, Cuts::Refused);
            failure.expect_err("a word is mistyped").then
        };
        // A group typed bare answers only its help, and refuses --json.
        let rows = Help::new("rows", "the rows").group();
        let rows = rows.subcommand(Help::new("list", "every row"));
        let thing = Help::new("thing", "does a thing").subcommand(rows).group();
        for (line, formed, tried) in [
            ("rosw", &["--json"][..], "thing rows --help"),
            ("rosw", &[][..], "thing rows"),
            ("rosw list", &["--json"][..], "thing rows list --json"),
        ] {
            let said = then(&thing, line, formed);
            assert_eq!(said.as_deref(), Some(tried), "{line} {formed:?}");
        }
        // A flag said back after words that are handed on would reach
        // the program they're handed to.
        let there = Help::new("there", "builds elsewhere").hands_words_on(&[]);
        let offload = Help::new("offload", "sends builds elsewhere").subcommand(there);
        for (formed, tried) in [
            (&["--json"][..], "offload there --help"),
            (&[][..], "offload there . a"),
        ] {
            let said = then(&offload, "thre . a", formed);
            assert_eq!(said.as_deref(), Some(tried), "thre . a {formed:?}");
        }
    }

    #[test]
    fn words_past_two_dashes_are_never_said_back() {
        // They're the command's own to read, and may be a reason given to
        // a program it runs, so the kit can't vouch for saying them.
        let help = eero();
        let failure = walk(&help, &words("internet sqn -- --why Hidden")).expect_err("sqn");
        assert_eq!(
            failure.then.as_deref(),
            Some("eero internet sqm --help"),
            "the line put right wasn't the help of what was meant"
        );
        assert!(
            !format!("{failure:?}").contains("Hidden"),
            "a word past -- was said back: {failure:?}"
        );
    }

    #[test]
    fn a_level_whose_words_are_unsaid_never_says_one_back() {
        let help = Help::new("asks", "asks for secrets")
            .subcommand(
                Help::new("ask", "puts one up")
                    .option("--why WORDS", "the reason")
                    .words_unsaid(),
            )
            .subcommand(
                Help::new("show", "shows one")
                    .argument("<item>", "the item")
                    .words_unsaid(),
            )
            .words_unsaid();
        for line in [
            "ask --why To lighthouse",
            "show Hidden lighthouse",
            "ask --why To --lighthouse Hidden",
            "lighthouse",
        ] {
            let failure = walk(&help, &words(line)).expect_err("a word was left over");
            assert_eq!(
                failure.exit,
                Exit::Usage,
                "{line} wasn't refused as asked wrongly"
            );
            let said = format!("{failure:?}");
            assert!(
                !said.contains("lighthouse") && !said.contains("Hidden"),
                "{line}'s refusal said a word it was given: {said}"
            );
        }
        let failure = walk(&help, &words("show Hidden lighthouse")).expect_err("one too many");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks show '<item>' --help"),
            "the try line didn't type the item by what it's called, quoted to run nothing"
        );
        let failure = walk(&help, &words("shwo Hidden")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks show --help"),
            "the try line didn't put the command right and send the rest to its help"
        );
        let failure = walk(&help, &words("shwo")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks show"),
            "with nothing else typed, the try line wasn't the line put right"
        );
        let vaults = Help::new("asks", "asks for secrets").subcommand(
            Help::new("vault", "one vault's")
                .argument("<vault>", "the vault")
                .subcommand(Help::new("show", "shows what it holds"))
                .words_unsaid(),
        );
        let failure = walk(&vaults, &words("vault Hidden shwo")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks vault '<vault>' show --help"),
            "a line holding a name's place was offered to run, not sent to help"
        );
        let failure = walk(&help, &words("lighthouse")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks --help"),
            "with no command near, the try line wasn't the level's help"
        );
    }

    #[test]
    fn a_mark_holds_for_every_level_under_it() {
        let help = Help::new("asks", "asks for secrets").subcommand(
            Help::new("vault", "one vault's")
                .subcommand(
                    Help::new("show", "shows one")
                        .argument("<item>", "the item")
                        .option("--why WORDS", "the reason"),
                )
                .words_unsaid(),
        );
        for line in [
            "vault show Hidden lighthouse",
            "vault show Hidden --why To --lighthouse x",
            "vault lighthouse",
        ] {
            let failure = walk(&help, &words(line)).expect_err("a word was left over");
            let said = format!("{failure:?}");
            assert!(
                !said.contains("lighthouse") && !said.contains("Hidden"),
                "{line}'s refusal below a marked level said a word it was given: {said}"
            );
        }
        let failure = walk(&help, &words("lighthouse")).expect_err("no such command");
        assert!(
            format!("{failure:?}").contains("lighthouse"),
            "the unmarked level above stopped naming what it was given: {failure:?}"
        );
        // An option a marked level takes may hold a reason wherever it
        // was typed, an unmarked command's line included.
        let list = Help::new("list", "every vault");
        let help = help.subcommand(list);
        let failure = walk(&help, &words("--why Hidden lits")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks list --help"),
            "a marked level's option was said back beside an unmarked command"
        );
        // One no level knows may be that option mistyped.
        for line in ["lits --wyh Hidden", "--wyh=Hidden lits", "lits -y Hidden"] {
            let failure = walk(&help, &words(line)).expect_err("no such command");
            let said = format!("{failure:?}");
            assert!(
                failure.then.as_deref() == Some("asks list --help") && !said.contains("Hidden"),
                "{line} had a mistyped option's reason said back: {said}"
            );
        }
        let failure = walk(&help, &words("vualt show Hidden --why To")).expect_err("no such");
        assert_eq!(
            (failure.what.as_str(), failure.then.as_deref()),
            ("no asks command called vualt", Some("asks vault --help")),
            "a word mistyped above a marked level had what followed it said back"
        );
    }

    #[test]
    fn a_word_near_one_listed_without_help_says_back_only_what_may_be_said() {
        // `help` and `status` are listed with no help of their own, so no
        // level says whether what follows them may be said back.
        let help = Help::new("asks", "asks for secrets")
            .command("help", "the help of any command")
            .command("status", "how it stands")
            .subcommand(
                Help::new("vault", "one vault's")
                    .subcommand(Help::new("show", "shows one").argument("<item>", "the item"))
                    .words_unsaid(),
            )
            .subcommand(Help::new("list", "every vault"));
        for line in [
            "hepl vault show Hidden",
            "statsu Hidden",
            "hepl vault shwo Hidden",
            "hel vault show Hidden",
        ] {
            let failure = walk(&help, &words(line)).expect_err("no such command");
            let said = format!("{failure:?}");
            assert!(
                !said.contains("Hidden"),
                "{line}'s refusal said back a word a marked level may hold: {said}"
            );
        }
        // `help` asks about the line after it, so where that line says
        // all it holds, the line put right is whole.
        let failure = walk(&help, &words("hepl list")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks help list"),
            "a help asked of a level that says its words wasn't put right whole"
        );
    }

    #[test]
    fn a_word_near_a_leaf_says_back_no_marked_line_after_it() {
        // `status` is a leaf with help of its own that keeps nothing
        // unsaid, but the word may be one too many, and the words after
        // it name a marked level from where it was typed.
        let help = Help::new("asks", "asks for secrets")
            .command("status", "how it stands")
            .subcommand(Help::new("status", "how it stands").unlisted())
            .subcommand(
                Help::new("vault", "one vault's")
                    .alias("safe")
                    .subcommand(Help::new("show", "shows one").argument("<item>", "the item"))
                    .words_unsaid(),
            )
            .subcommand(Help::new("list", "every vault").argument("[name]", "one vault"))
            .subcommand(Help::new("verify", "checks every vault"));
        // Whole, cut short, by its alias, it or its alias mistyped, or cut
        // short to it and another, since a word placed nowhere may be any level
        // here.
        for line in [
            "statsu vault show Hidden",
            "statsu va show Hidden",
            "statsu safe show Hidden",
            "statsu vualt show Hidden",
            "statsu safr show Hidden",
            "statsu v show Hidden",
        ] {
            let failure = walk(&help, &words(line)).expect_err("no such command");
            let said = format!("{failure:?}");
            assert!(
                !said.contains("Hidden"),
                "{line}'s refusal said back a word a marked level may hold: {said}"
            );
        }
        // A word cut short to several is read from each, not the first
        // declared alone: here the marked level comes after the plain one.
        let plain_first = Help::new("asks", "asks for secrets")
            .command("status", "how it stands")
            .subcommand(Help::new("status", "how it stands").unlisted())
            .subcommand(Help::new("verify", "checks every vault"))
            .subcommand(
                Help::new("vault", "one vault's")
                    .subcommand(Help::new("show", "shows one").argument("<item>", "the item"))
                    .words_unsaid(),
            );
        let failure =
            walk(&plain_first, &words("statsu v show Hidden")).expect_err("no such command");
        let said = format!("{failure:?}");
        assert!(
            !said.contains("Hidden"),
            "a word cut short to a plain level and a marked one after it said back: {said}"
        );
        // Words after it that lead nowhere marked are still said back.
        let failure = walk(&help, &words("statsu list Open")).expect_err("no such command");
        assert_eq!(
            failure.then.as_deref(),
            Some("asks status list Open"),
            "a line that leads nowhere marked wasn't put right whole"
        );
    }

    #[test]
    fn a_long_line_of_mistyped_words_is_read_once_a_level() {
        // Each `ac` is near the one level under where it was typed, and
        // may be passed over too, so reading every way through twenty of
        // them would take about 2^20 reads. Read once for each level and
        // count of words left, it takes at most two reads of each of 21
        // levels by 21 counts, and one to begin. A line that reaches no
        // marked level is read every way, whatever order the ways are
        // tried in, so it's counted as well as one that reaches one.
        for marked in [true, false] {
            let mut level = Help::new("ab", "the deepest");
            if marked {
                level = level.words_unsaid();
            }
            for _ in 1..20 {
                level = Help::new("ab", "one level").subcommand(level);
            }
            let root = Help::new("deep", "levels in levels").subcommand(level);
            let line = vec!["ac"; 20].join(" ");
            READS.with(|reads| reads.set(0));
            let reached = leads_unsaid(&root, &words(&line));
            let reads = READS.with(std::cell::Cell::get);
            assert_eq!(
                reached, marked,
                "twenty mistyped words read the marked level they're near wrong"
            );
            assert!(
                reads <= 2 * 21 * 21 + 1,
                "twenty mistyped words took {reads} reads, marked: {marked}"
            );
        }
    }

    fn fleet() -> Help {
        let machine = Help::new("machine", "the machines agents run on")
            .group()
            .subcommand(Help::new("list", "every machine").option("--all", "stopped ones too"))
            .subcommand(Help::new("show", "one machine").argument("<name>", "its name"));
        let solum = Help::new("solum", "the ground it all runs on")
            .group()
            .subcommand(machine)
            .subcommand(Help::new("disk", "disk space").group());
        Help::new("omni", "one command for everything")
            .group()
            .subcommand(Help::new("status", "is anything wrong"))
            .subcommand(solum)
            .subcommand(Help::new("show", "what one thing is"))
            .subcommand(Help::new("shows", "what is on tonight"))
    }

    /// The words as they're read for a person at a terminal, or what
    /// refused them.
    fn read(help: &Help, line: &str) -> Result<Vec<String>, String> {
        walk_formed(help, &words(line), &[], Cuts::Read)
            .map(|walked| walked.words)
            .map_err(|failure| failure.what)
    }

    #[test]
    fn a_word_cut_short_is_the_one_listed_command_it_begins() {
        let help = fleet();
        assert_eq!(
            read(&help, "so ma li --all"),
            Ok(words("solum machine list --all")),
            "each cut wasn't put as the word it begins"
        );
        let walked = walk_formed(&help, &words("so ma sh"), &[], Cuts::Read).expect("three cuts");
        assert_eq!(walked.path(), "omni solum machine show");
        let help = eero();
        assert_eq!(
            read(&help, "no Study dev"),
            Ok(words("nodes Study devices")),
            "a cut after a name wasn't read, or the name was"
        );
        assert_eq!(
            read(&help, "nodes dev"),
            Ok(words("nodes dev")),
            "a name was read as a cut"
        );
        assert_eq!(
            read(&help, "dev --since nod"),
            Ok(words("devices --since nod")),
            "an option's value was read as a cut"
        );
    }

    #[test]
    fn a_line_is_spelt_whole_only_where_a_person_typed_it() {
        let help = fleet();
        let terminal = Environment::of([true, false, false], &[]);
        let script = Environment::of([false; 3], &[]);
        let spell = |line: &str, environment: &Environment| {
            spelt(&help, &words(line), environment).join(" ")
        };
        assert_eq!(
            spell("so ma li --all --help", &terminal),
            "solum machine list --all --help",
            "a cut wasn't spelt, or a word after it moved"
        );
        assert_eq!(
            spell("so ma li", &script),
            "so ma li",
            "a script's cut was spelt"
        );
        assert_eq!(
            spell("s ma li", &terminal),
            "s ma li",
            "a line the walk refuses was spelt"
        );
    }

    #[test]
    fn a_whole_word_always_wins_over_a_cut() {
        let help = fleet();
        assert_eq!(
            read(&help, "show"),
            Ok(words("show")),
            "show was taken for a cut of shows"
        );
        assert_eq!(read(&help, "shows"), Ok(words("shows")));
    }

    #[test]
    fn a_cut_that_fits_several_is_refused_naming_each() {
        let help = fleet();
        for cuts in [Cuts::Read, Cuts::Refused] {
            let failure = walk_formed(&help, &words("sho --all"), &[], cuts).expect_err("two fit");
            assert_eq!(failure.exit, Exit::Usage);
            assert_eq!(failure.what, "sho is short for both show and shows");
            assert_eq!(
                failure.why.as_deref(),
                Some("a short word has to fit one command")
            );
            assert_eq!(failure.then.as_deref(), Some("omni --help"));
        }
        assert_eq!(
            read(&help, "s"),
            Err("s is short for status, solum, show and shows".to_owned())
        );
        assert_eq!(
            read(&help, "solum machine s"),
            Ok(words("solum machine show")),
            "a word another level holds was counted against the cut"
        );
    }

    #[test]
    fn only_a_word_help_lists_is_cut() {
        assert_eq!(
            read(&eero(), "sq on"),
            Err("no eero command called sq".to_owned()),
            "an unlisted subcommand was reached by a cut"
        );
        assert_eq!(
            read(&eero(), "devic"),
            Ok(words("devices")),
            "a cut that begins a name and its alias wasn't read as the name"
        );
        // A level that only lists its commands reads them its own way,
        // so the kit can't say which one a cut is.
        let old = Help::new("old", "reads its own words")
            .command("go", "does it")
            .command("gone", "what it did");
        let help = Help::new("thing", "does a thing").subcommand(old);
        assert_eq!(read(&help, "old g"), Ok(words("old g")));
        assert_eq!(read(&help, ""), Ok(Vec::new()));
        let empty = vec![String::new()];
        let failure = walk_formed(&help, &empty, &[], Cuts::Read).expect_err("no word");
        assert_eq!(
            failure.what, "no thing command called ",
            "an empty word was read as a cut of the only command"
        );
    }

    #[test]
    fn a_word_help_lists_by_a_line_of_its_own_is_cut_too() {
        // A command that lists its words itself, grouped its own way,
        // keeps their help in subcommands help doesn't list a second time.
        let help = Help::new("omni", "one command for everything")
            .command("solum", "the ground it all runs on")
            .subcommand(Help::new("solum", "the ground it all runs on").unlisted())
            .subcommand(Help::new("soil", "an old word for it").unlisted());
        assert_eq!(
            read(&help, "so"),
            Ok(words("solum")),
            "a word help lists wasn't cut, or one it doesn't list was counted"
        );
        assert_eq!(
            read(&help, "soi"),
            Err("no omni command called soi".to_owned()),
            "an unlisted subcommand was reached by a cut"
        );
    }

    #[test]
    fn a_word_after_a_flag_no_level_knows_is_never_a_cut() {
        // It's most likely the flag's value, so reading it as a command
        // would run a line that wasn't asked for.
        let help = fleet();
        for cuts in [Cuts::Read, Cuts::Refused] {
            for line in ["solum machine --frob li", "solum machine --frob s"] {
                let failure = walk_formed(&help, &words(line), &[], cuts);
                let failure = failure.expect_err("--frob is no option");
                assert_eq!(
                    failure.what, "omni solum machine takes no --frob",
                    "{line}: the word after the flag was read as a cut"
                );
            }
        }
        assert_eq!(
            read(&help, "solum machine --all li"),
            Ok(words("solum machine --all list")),
            "a cut after a flag a level knows wasn't read"
        );
        assert_eq!(
            read(&help, "solum machine --frob=1 li"),
            Ok(words("solum machine --frob=1 list")),
            "a cut after a flag holding its own value wasn't read"
        );
        for verbose in ["-v", "--verbose"] {
            assert_eq!(
                read(&help, &format!("{verbose} so ma li")),
                Ok(words(&format!("{verbose} solum machine list"))),
                "{verbose}, which every command takes, kept the cut after it unread"
            );
        }
    }

    #[test]
    fn a_line_spelt_whole_quotes_a_name_as_the_shell_reads_it() {
        let typed: Vec<String> = ["nodes", "Living Room", "dev"].map(str::to_owned).to_vec();
        let failure = walk(&eero(), &typed).expect_err("a cut off a terminal");
        assert_eq!(
            (failure.what.as_str(), failure.then.as_deref()),
            (
                "dev is short for devices",
                Some("eero nodes 'Living Room' devices")
            ),
            "the name lost its quotes in the line to try"
        );
    }

    #[test]
    fn off_a_terminal_a_cut_is_refused_with_the_line_spelt_whole() {
        let help = fleet();
        let said = |line: &str, formed: &[&str]| {
            let formed: Vec<String> = formed.iter().map(|flag| (*flag).to_owned()).collect();
            let failure = walk_formed(&help, &words(line), &formed, Cuts::Refused);
            let failure = failure.expect_err("a word is cut short");
            assert_eq!(failure.exit, Exit::Usage, "{line}");
            assert_eq!(
                failure.why.as_deref(),
                Some("a short word is read only at a terminal, so no script depends on one"),
                "{line}"
            );
            (failure.what, failure.then.unwrap_or_default())
        };
        for (line, formed, what, tried) in [
            // Every cut is spelt, so the line to try is refused for none.
            (
                "so ma li --all",
                &[][..],
                "so is short for solum",
                "omni solum machine list --all",
            ),
            (
                "so ma li",
                &["--json"][..],
                "so is short for solum",
                "omni solum machine list --json",
            ),
            (
                "solum ma li",
                &[][..],
                "ma is short for machine",
                "omni solum machine list",
            ),
            (
                "st",
                &["--help"][..],
                "st is short for status",
                "omni status --help",
            ),
            // A group typed bare answers only its help.
            ("so", &[][..], "so is short for solum", "omni solum"),
            (
                "so ma",
                &[][..],
                "so is short for solum",
                "omni solum --help",
            ),
            // A line that wouldn't run at a terminal either isn't offered.
            (
                "so ma lst",
                &[][..],
                "so is short for solum",
                "omni solum --help",
            ),
            (
                "so ma s",
                &[][..],
                "so is short for solum",
                "omni solum machine show",
            ),
            (
                "st -- x",
                &[][..],
                "st is short for status",
                "omni status --help",
            ),
        ] {
            assert_eq!(
                said(line, formed),
                (what.to_owned(), tried.to_owned()),
                "{line}"
            );
        }
    }

    #[test]
    fn a_cut_under_a_mark_is_read_and_never_said_back() {
        let help = Help::new("asks", "asks for secrets")
            .subcommand(Help::new("ask", "puts one up").option("--why WORDS", "the reason"))
            .subcommand(Help::new("show", "shows one").argument("<item>", "the item"))
            .subcommand(Help::new("shut", "closes one"))
            .words_unsaid();
        assert_eq!(read(&help, "sho Hidden"), Ok(words("show Hidden")));
        let failure = walk(&help, &words("sho Hidden")).expect_err("a cut off a terminal");
        assert_eq!(
            (failure.what.as_str(), failure.then.as_deref()),
            ("show was cut short", Some("asks show --help")),
            "the cut wasn't named by the word it begins alone"
        );
        assert!(
            !format!("{failure:?}").contains("Hidden"),
            "a word beside the cut was said back: {failure:?}"
        );
        assert_eq!(
            read(&help, "sh Hidden"),
            Err("a short word fits both show and shut".to_owned())
        );
        // An unmarked level above one says the cut, and none of the
        // words typed for the marked level it names.
        let vault = Help::new("vault", "one vault's")
            .subcommand(Help::new("show", "shows one").argument("<item>", "the item"))
            .words_unsaid();
        let help = Help::new("asks", "asks for secrets").subcommand(vault);
        let failure = walk(&help, &words("va show Hidden")).expect_err("a cut off a terminal");
        assert_eq!(
            (failure.what.as_str(), failure.then.as_deref()),
            ("va is short for vault", Some("asks vault --help")),
            "a marked level's words were said back after the cut above it"
        );
    }

    #[test]
    fn the_try_line_keeps_the_names_typed_on_the_way() {
        // Without the name, eero nodes devices --help would ask for a node
        // called devices.
        let help = eero();
        let typed: Vec<String> = ["node", "Main Floor", "devices", "extra"]
            .map(str::to_owned)
            .to_vec();
        let failure = walk(&help, &typed).expect_err("extra is one too many");
        assert_eq!(
            failure.then.as_deref(),
            Some("eero nodes 'Main Floor' devices --help"),
            "the try-line lost the node's name, or didn't quote it"
        );
    }

    #[test]
    fn a_mistyped_flag_before_its_value_is_named_rather_than_the_value() {
        // Without it, the value reads as one word too many, and the flag
        // that was mistyped goes unsaid.
        let help = eero();
        let failure = walk(&help, &words("devices Pixel --sinse today"));
        let failure = failure.expect_err("--sinse is no option");
        assert_eq!(
            failure.what, "eero devices takes no --sinse",
            "the flag went unnamed"
        );
        assert_eq!(
            failure.why.as_deref(),
            Some("did you mean --since?"),
            "no nearest"
        );
        let failure = walk(&help, &words("devices Pixel --version today"));
        let failure = failure.expect_err("--version takes no value");
        assert_eq!(
            failure.what, "eero devices takes no more words",
            "a flag it knows was called unknown"
        );
    }

    #[test]
    fn one_word_too_many_is_refused() {
        assert_eq!(
            path("devices Pixel Study"),
            "refused: eero devices takes no more words"
        );
    }

    #[test]
    fn an_argument_that_may_take_many_takes_them_however_its_bracketed() {
        // hibernate-unlock's rescue is told a word and a name, as
        // `rescue device virtio-pci`, under an argument written `[why...]`.
        for name in ["[why...]", "[why]...", "why..."] {
            let help = Help::new("unlock", "what it does").subcommand(
                Help::new("rescue", "tells of a rollback").argument(name, "why it rolled back"),
            );
            let walked = walk(&help, &words("rescue device virtio-pci"));
            assert_eq!(
                walked
                    .map(|walked| walked.path())
                    .map_err(|failure| failure.what),
                Ok("unlock rescue".to_owned()),
                "{name} took only one word"
            );
        }
    }

    #[test]
    fn words_that_may_be_left_out_beside_subcommands_are_asked_for_by_what_they_say() {
        // health's own views answer to their names; any other words are
        // looked for in the names of the things that day.
        let help = Help::new("health", "what the journals said")
            .argument("[words]...", "what to look for in the things' names")
            .subcommand(Help::new("boot", "each boot's stages"))
            .subcommand(Help::new("memory", "what each copy holds"));
        let path = |line: &str| {
            walk(&help, &words(line)).map_or_else(
                |failure| format!("refused: {}", failure.what),
                |walked| walked.path(),
            )
        };
        assert_eq!(path("boot"), "health boot", "a view was looked for");
        assert_eq!(
            walk(&help, &words("boot"))
                .map(|walked| walked.shown().name)
                .ok(),
            Some("health boot".to_owned()),
            "a view's help was titled as if it came after the words"
        );
        assert_eq!(path("wifid"), "health", "words were refused");
        assert_eq!(path("wifid calls"), "health", "a second word was refused");
        assert_eq!(
            path("boot again"),
            "refused: health boot takes no more words",
            "a view took words it doesn't read"
        );
        let one = Help::new("axes", "each axis")
            .argument("[axis]", "the one to step into")
            .subcommand(Help::new("speed", "how fast"));
        assert_eq!(
            walk(&one, &words("speed")).map(|walked| walked.path()).ok(),
            Some("axes".to_owned()),
            "a single name that may be left out was taken for a subcommand"
        );
    }

    #[test]
    fn an_old_word_before_a_collections_name_still_answers() {
        let help = Help::new("spend", "what it costs").subcommand(
            Help::new("findings", "each finding, or one")
                .argument("<key>", "a finding's key")
                .subcommand(Help::new("expect", "mark it expected"))
                .subcommand(
                    Help::new("expect", "mark one expected")
                        .argument("<key>", "a finding's key")
                        .unlisted(),
                ),
        );
        let path = |line: &str| {
            walk(&help, &words(line)).map_or_else(
                |failure| format!("refused: {}", failure.what),
                |walked| walked.path(),
            )
        };
        assert_eq!(
            path("findings burn:s1 expect"),
            "spend findings expect",
            "the action after its name"
        );
        assert_eq!(
            path("findings expect burn:s1"),
            "spend findings expect",
            "the old word before the name was read as a name"
        );
        assert_eq!(
            path("findings burn:s1"),
            "spend findings",
            "a name alone is still a name"
        );
    }

    /// A daemon started with its names first, as `location SOCKET ROOT`,
    /// keeps its commands as unlisted subcommands, so `location set`
    /// reaches set's help, titled as typed, with no name before it.
    #[test]
    fn an_old_word_before_a_name_is_titled_without_the_name() {
        let help = Help::new("location", "where the laptop is")
            .argument("SOCKET", "where it answers")
            .argument("ROOT", "whose zone it says")
            .subcommand(
                Help::new("set", "pins here")
                    .argument("PIN", "the pin's file")
                    .argument("WORDS...", "the town")
                    .unlisted(),
            );
        let walked = walk(&help, &words("set pin.json Halifax")).expect("set");
        assert_eq!(
            walked.shown().name,
            "location set",
            "set's title asked for the names it was typed before"
        );
        let walked = walk(&help, &words("location.sock /")).expect("the daemon");
        assert_eq!(
            walked.path(),
            "location",
            "the daemon's names read as a command"
        );
    }

    #[test]
    fn an_unlisted_subcommand_answers_but_isnt_offered() {
        assert_eq!(path("sqm on"), "eero sqm");
        let names = eero().command_names().join(" ");
        assert_eq!(
            names, "nodes devices internet",
            "an unlisted one was offered"
        );
    }

    #[test]
    fn a_subcommand_shown_takes_its_parents_exits_where_it_names_none() {
        let help = eero();
        let shown = walk(&help, &words("devices")).expect("devices").shown();
        assert_eq!(shown.name, "eero devices");
        assert_eq!(shown.exits, help.exits, "devices didn't take eero's exits");
        let shown = walk(&help, &words("internet sqm")).expect("sqm").shown();
        assert_eq!(shown.exits, [(Exit::Refused, "not signed in".to_owned())]);
    }

    #[test]
    fn its_parent_lists_a_collection_once_with_its_singular() {
        let listed: Vec<String> = eero()
            .every_command()
            .into_iter()
            .map(|entry| entry.name)
            .collect();
        assert_eq!(
            listed,
            ["nodes (or node)", "devices (or device)", "internet"],
            "the commands weren't listed as their collections"
        );
    }
}
