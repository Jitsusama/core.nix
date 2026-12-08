//! A command's help, declared once and set two ways: as text in docker's
//! layout, the line to type first, then what it's for, what's under it,
//! its examples and its options, each under a heading; and as JSON,
//! `help/1`, the same declaration for the `commands-agree` check to read
//! (docs/commands.md, Help at Every Level). The options every command
//! takes are added to each, so none forgets one, and listed apart from
//! its own. A subcommand declared with `subcommand` has a help of its own,
//! which the kit finds and answers (tree.rs).
//!
//! Long because its cases hold whole helps as text, line for line, which
//! is the only way a layout is proven.

use std::time::Duration;

use serde_json::{Value, json};

use crate::failure::Exit;
use crate::ink::Pen;
use crate::layout::{self, GAP, Room};

/// A name and what it's for: an example's command, a subcommand, a flag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub words: String,
}

/// What a command or one of its levels does typed bare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bare {
    /// It does its own work, as a leaf or a collection that lists.
    Acts,
    /// It answers its help and starts nothing: it's a group, and only
    /// what's under it acts (docs/commands.md, Only a Leaf Acts).
    Helps,
}

/// Whether a command answers Tab (`Help::completes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Its shell offers nothing of the command's own.
    Unanswered,
    /// Its `completion` leaf prints the script a shell reads, and the
    /// script asks it what to offer.
    Answered,
    /// It is its own leaf and gains no word: its module writes the
    /// script as it's built, and the script asks it what to offer
    /// (`Help::completes_itself_with`).
    AnsweredBare,
}

/// Whose `-v` is: the kit's, as `--verbose` cut short, or the
/// command's own (`Help::keeps_short`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Short {
    /// The kit takes it with `--verbose`.
    Taken,
    /// The command spells a `-v` of its own, and is left it.
    Kept,
}

/// Which of the words a subcommand hands on still ask for its help.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsksHelp {
    /// `-h` or `--help` wherever it stands before `--` or one of the
    /// subcommand's ends, as among a program's words.
    Anywhere,
    /// `-h` or `--help` as the first of them alone, one further in
    /// being a person's own word (`Help::keeps_words_as_typed`).
    First,
}

/// Who refuses an option a command doesn't take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refuses {
    /// The kit, refusing one that no level of the command declares, and
    /// leaving one another leaf declares to the command, whose reading
    /// may take it at this leaf too.
    Kit,
    /// The kit, holding each leaf to the ones it declares and the levels
    /// above it do, for a command whose help lists every option each
    /// leaf reads (`Help::lists_every_option`).
    KitByLeaf,
    /// The command, reading its options as the program it stands in for
    /// does (`Help::reads_its_options`).
    Itself,
}

/// Where a line stands when Tab wants a name its help can't spell, as
/// the `<name>` after `eero nodes`: what a command that knows its names
/// is asked (`Help::completes_with`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The levels the line walked down to under the command's own, each
    /// by its name, whichever of its spellings was typed.
    pub path: Vec<String>,
    /// The argument the name is for, as its level declares it.
    pub argument: String,
    /// The names that level has taken already, in the order typed.
    pub given: Vec<String>,
    /// How long Tab waits on the answer. One that comes later is never
    /// heard, so a command may stop looking once it has passed.
    pub within: Duration,
}

/// What a command answers Tab where a name goes: each name it knows
/// there and what it is, in the order to offer them. It runs on every
/// Tab, so it reads what's at hand and asks nothing far away.
#[derive(Debug, Clone, Copy)]
pub struct Names(pub fn(&Asked) -> Vec<(String, String)>);

/// Two are the same where they're one function, which is all a help
/// compared with another needs of them.
impl PartialEq for Names {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

impl Eq for Names {}

/// A command's help, as it declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Help {
    pub name: String,
    pub about: String,
    pub examples: Vec<Entry>,
    pub commands: Vec<Entry>,
    pub options: Vec<Entry>,
    /// The forms of its own `--format` takes beside the three.
    pub forms: Vec<String>,
    /// The codes it exits with past 0 and 64, in its own words.
    pub exits: Vec<(Exit, String)>,
    /// The words it takes before any subcommand of its own, as `<name>`,
    /// each optional; one ending `...` takes every word left.
    pub arguments: Vec<Entry>,
    /// The arguments that are words typed as they stand, by name, which
    /// a usage line leaves in small letters (`Help::word`).
    pub stands: Vec<String>,
    /// Its subcommands that have a help of their own, in the order its
    /// help lists them.
    pub subs: Vec<Help>,
    /// The other names it answers to as a subcommand, an old spelling
    /// or the singular of a collection: the first is listed beside its
    /// name, the rest only answered.
    pub aliases: Vec<String>,
    /// Whether its parent's help lists it; one that isn't is kept only so
    /// an old caller's words still work.
    pub listed: bool,
    /// What the code it passes through from its stand-in is, where it
    /// ends with another program's (`Failure::passed`).
    pub passes: Option<String>,
    /// Whether it can end done; one kept only to refuse can't, so its
    /// help lists no 0.
    pub ends_done: bool,
    /// Whether a word left over after it is named in the refusal; one
    /// given words that may be private, as a secret's name or a reason,
    /// refuses without saying it.
    pub says_words: bool,
    /// Who refuses an option it doesn't take: the kit, but for a
    /// stand-in for another's program (`Help::reads_its_options`).
    pub refuses: Refuses,
    /// Where it hands every word after its name on to the program it
    /// runs, the words past which even `--help` is that program's
    /// (`handing.rs`).
    pub hands_on: Option<Vec<String>>,
    /// Which of the words it hands on still ask for its help.
    pub asks_help: AsksHelp,
    /// What it does typed bare: a group answers its help.
    pub bare: Bare,
    /// The heading its parent's help lists it under, in place of Commands
    /// or Groups, where the parent holds too many for one run.
    pub heading: Option<String>,
    /// What follows its name on its usage line, where what the kit works
    /// out from its arguments and subcommands isn't the line to type.
    pub usage: Option<String>,
    /// The command it's a level of, where it's shown as one
    /// (`Walked::shown`): the options every command takes are listed in
    /// that command's own help, and a level's names where they are.
    pub whole: Option<String>,
    /// Whose `-v` is in the command it's a level of, where it's shown
    /// as a level (`Walked::shown`) and can't see the level that spells
    /// one. Open like the rest, so a command can build one level from
    /// another's fields.
    pub short: Short,
    /// Whether it answers Tab.
    pub tab: Tab,
    /// What it answers Tab where a name goes, when it knows its names.
    pub names: Option<Names>,
}

/// The widest a name's column grows before a long name's words go on the
/// line under it, so one long flag doesn't push every other's words right.
const NAMES: usize = 30;

/// The inset of a section's entries under its heading.
const INSET: usize = 2;

/// How far a flag with no short form sits in from one that has, so the
/// long names line up, as docker's and git's do.
const SHORT: usize = 4;

/// What opens the usage line, and the line's inset where it wraps.
const USAGE: &str = "Usage:  ";

/// The fewest cells an entry's words are set in beside its name; fewer,
/// and they go under it.
const FEWEST_WORDS: usize = 24;

fn entry(name: &str, words: &str) -> Entry {
    Entry {
        name: name.to_owned(),
        words: words.to_owned(),
    }
}

impl Help {
    /// The help of a command by its name, and what it's for in its own
    /// words.
    pub fn new(name: &str, about: &str) -> Self {
        Self {
            name: name.to_owned(),
            about: about.to_owned(),
            examples: Vec::new(),
            commands: Vec::new(),
            options: Vec::new(),
            forms: Vec::new(),
            exits: Vec::new(),
            arguments: Vec::new(),
            stands: Vec::new(),
            subs: Vec::new(),
            aliases: Vec::new(),
            listed: true,
            passes: None,
            ends_done: true,
            says_words: true,
            refuses: Refuses::Kit,
            hands_on: None,
            asks_help: AsksHelp::Anywhere,
            bare: Bare::Acts,
            heading: None,
            usage: None,
            whole: None,
            short: Short::Taken,
            tab: Tab::Unanswered,
            names: None,
        }
    }

    /// The same, answering Tab, for a command whose subcommands are all
    /// declared here: it gains a `completion` leaf, listed where this is
    /// called, that prints the script a shell reads, and the script asks
    /// the command itself what to offer, so Tab and help are one
    /// declaration (docs/commands.md, Tab). Called once or more on the
    /// command's own help, among its subcommands wherever the leaf is to
    /// be listed.
    ///
    /// A declaration it can't hold for is a bug the kit says at every
    /// run read with this help, 70, whatever was built before or after
    /// this (`completing::misdeclared`): a level under the command's
    /// own, a command that hands its words on, takes a name before any
    /// command, lists a command it doesn't declare at a level that
    /// would refuse it, holds none, or declares a `completion` of its
    /// own, which this leaves in place.
    #[must_use]
    pub fn completes(mut self) -> Self {
        if self.tab == Tab::Unanswered {
            self.subs.push(crate::completing::leaf(&self.name));
            self.tab = Tab::Answered;
        }
        self
    }

    /// The same, answering Tab as `completes` has it and, where a name
    /// goes that the help can't spell, as `<name>`, with what `names`
    /// answers of where the line stands (`Asked`): the names the command
    /// knows there, as the nodes a record holds. A word an argument
    /// spells out, as `on|off`, is offered as it stands and nothing is
    /// asked. Tab waits a second for the names and offers none past it,
    /// nor any where `names` panics.
    #[must_use]
    pub fn completes_with(mut self, names: fn(&Asked) -> Vec<(String, String)>) -> Self {
        self.names = Some(Names(names));
        self.completes()
    }

    /// The same, answering Tab, for a command that is its own leaf:
    /// one that holds no command, whose every word is a name or an
    /// option. It gains no `completion` word, which would be read as a
    /// name, so its module writes the script as it's built, from the
    /// one the leaf prints (completion.zsh), and the script asks the
    /// command as any other's does (docs/commands.md, Tab). Its options
    /// are offered from the declaration, and `names` answers where a
    /// name goes, as `completes_with` has it.
    ///
    /// One that holds a command is a bug the kit says at every run,
    /// 70, as is one that hands its words on.
    #[must_use]
    pub fn completes_itself_with(mut self, names: fn(&Asked) -> Vec<(String, String)>) -> Self {
        self.names = Some(Names(names));
        self.tab = Tab::AnsweredBare;
        self
    }

    /// The same, as a group: only the commands under it act, so typed
    /// bare it answers its help on stdout, ends done and starts nothing.
    /// Its parent's help lists it under Groups.
    #[must_use]
    pub fn group(mut self) -> Self {
        self.bare = Bare::Helps;
        self
    }

    /// Whether it's a group: typed bare it answers its help.
    #[must_use]
    pub fn is_group(&self) -> bool {
        self.bare == Bare::Helps
    }

    /// The same, listed in its parent's help under a heading of its own,
    /// as `The fleet`, beside every other subcommand given that heading.
    #[must_use]
    pub fn heading(mut self, heading: &str) -> Self {
        self.heading = Some(heading.to_owned());
        self
    }

    /// The same, with the words after its name on its usage line said
    /// outright, as `[OPTIONS] GROUP COMMAND`.
    #[must_use]
    pub fn usage(mut self, words: &str) -> Self {
        self.usage = Some(words.to_owned());
        self
    }

    /// The same, handing every word after its name on to the program it
    /// runs, as a wrapper of nix or cargo does: the kit takes none of the
    /// shared flags there, only `-h` and `--help` before `--` or any of
    /// `ends`, past which the words are all the program's.
    ///
    /// Given to a whole command's root, it hands on every word, its
    /// subcommands' included, so the kit answers no `--version`, reads no
    /// `-v` or `--json`, and answers any `-h` among them with the root's
    /// help. That's for a command whose words its callers already give
    /// exactly, which answers help per subcommand itself before the kit
    /// runs, as nix-offload does, and wants only the kit's ending.
    #[must_use]
    pub fn hands_words_on(mut self, ends: &[&str]) -> Self {
        self.hands_on = Some(ends.iter().map(|&end| end.to_owned()).collect());
        self
    }

    /// The same, the words after its name a person's own, as a reason
    /// is: handed on to its own reading as `hands_words_on` hands a
    /// program's, so each is kept as typed and the kit takes no shared
    /// flag from among them. Only `-h` or `--help` as the first of them
    /// still asks for its help, since one further in may be a word of
    /// the reason, which would otherwise be answered with help and never
    /// kept. Words that open with one go after `--`.
    #[must_use]
    pub fn keeps_words_as_typed(mut self) -> Self {
        self.hands_on = Some(Vec::new());
        self.asks_help = AsksHelp::First;
        self
    }

    /// The same, ending with the code of the program it runs as its
    /// stand-in when that fails, and what that code is, as "N the job's
    /// own code".
    #[must_use]
    pub fn passes(mut self, words: &str) -> Self {
        self.passes = Some(words.to_owned());
        self
    }

    /// The same, taking a word before its subcommands, as `<name>`, and
    /// what it is: the word after a collection is always a name, so a
    /// name never reads as a subcommand.
    #[must_use]
    pub fn argument(mut self, name: &str, words: &str) -> Self {
        self.arguments.push(entry(name, words));
        self
    }

    /// The same, taking a word typed as it stands where a name would go,
    /// as `[changes]` after a repository's name: an argument its usage
    /// line and its help leave in small letters, since capitals there
    /// would say it's his to fill in. A word that takes no brackets, as
    /// `on|off`, is left alone as an `argument` already.
    #[must_use]
    pub fn word(mut self, name: &str, words: &str) -> Self {
        self.stands.push(name.to_owned());
        self.argument(name, words)
    }

    /// An argument's name as a usage line types it.
    fn shown(&self, name: &str) -> String {
        if self.stands.iter().any(|stands| stands == name) {
            name.to_owned()
        } else {
            filled(name)
        }
    }

    /// The same, with a subcommand that has a help of its own, named by
    /// its `Help`'s name.
    #[must_use]
    pub fn subcommand(mut self, help: Help) -> Self {
        self.subs.push(help);
        self
    }

    /// The same, answering to another name as a subcommand too.
    #[must_use]
    pub fn alias(mut self, name: &str) -> Self {
        self.aliases.push(name.to_owned());
        self
    }

    /// The same, left out of its parent's help: it still answers, so an
    /// old caller's words keep working.
    #[must_use]
    pub fn unlisted(mut self) -> Self {
        self.listed = false;
        self
    }

    /// The same, never ending done: every run of it refuses, as an old
    /// name kept only to say where its work went does.
    #[must_use]
    pub fn never_done(mut self) -> Self {
        self.ends_done = false;
        self
    }

    /// The same, never saying back a word given to it or any level under
    /// it: a word of a reason or a secret's name left unquoted is refused
    /// unsaid, where an error would show it to a terminal, a journal or a
    /// model.
    #[must_use]
    pub fn words_unsaid(mut self) -> Self {
        self.says_words = false;
        self
    }

    /// The same, reading its options its own way, as a command that
    /// stands in for another's program has to: what runs it types that
    /// program's line, letters run together as `-pn` among them, and
    /// waits for that program's refusal and its code. The kit refuses no
    /// option of it or of any level under it, and still takes the ones
    /// every command shares.
    #[must_use]
    pub fn reads_its_options(mut self) -> Self {
        self.refuses = Refuses::Itself;
        self
    }

    /// The same, its help listing every option each of its leaves reads,
    /// said of the command at its root: the kit then holds each leaf to
    /// the options it declares and the levels above it do, and refuses
    /// one that only another leaf declares, so the command's own code
    /// needn't. Said only once each leaf's reading has been checked
    /// against its help, since a leaf refused an option it reads would
    /// never start.
    #[must_use]
    pub fn lists_every_option(mut self) -> Self {
        self.refuses = Refuses::KitByLeaf;
        self
    }

    /// Whether it or any level under it keeps its words unsaid. The shared
    /// flags and a word that isn't text are refused before the line is
    /// walked, when which level it reaches isn't yet known, so one marked
    /// level anywhere keeps them unsaid for the whole command.
    pub(crate) fn keeps_any_unsaid(&self) -> bool {
        !self.says_words || self.subs.iter().any(Help::keeps_any_unsaid)
    }

    /// Whether it or any level under it spells a `-v` of its own, as a
    /// command standing in for another's program has to. The shared
    /// flags are taken before the line is walked, so one level spelling
    /// it keeps it the command's on the whole line, where only
    /// `--verbose` is then the kit's.
    pub(crate) fn keeps_short(&self) -> bool {
        let spells = |own: &Entry| crate::tree::flag_names(&own.name).any(|name| name == "-v");
        self.short == Short::Kept
            || self.options.iter().any(spells)
            || self.subs.iter().any(Self::keeps_short)
    }

    /// Its subcommands as its help lists them: those declared with
    /// `command`, then each listed `subcommand`, its first alias beside
    /// it.
    pub fn every_command(&self) -> Vec<Entry> {
        let subs = self.subs.iter().filter(|sub| sub.listed).map(|sub| {
            let name = match sub.aliases.first() {
                Some(alias) => format!("{} (or {alias})", sub.name),
                None => sub.name.clone(),
            };
            entry(&name, &sub.about)
        });
        self.commands.iter().cloned().chain(subs).collect()
    }

    /// The same, with an example to copy and what it shows.
    #[must_use]
    pub fn example(mut self, command: &str, words: &str) -> Self {
        self.examples.push(entry(command, words));
        self
    }

    /// The same, with a subcommand.
    #[must_use]
    pub fn command(mut self, name: &str, words: &str) -> Self {
        self.commands.push(entry(name, words));
        self
    }

    /// The same, with a flag of its own.
    #[must_use]
    pub fn option(mut self, name: &str, words: &str) -> Self {
        self.options.push(entry(name, words));
        self
    }

    /// The same, with a form of its own `--format` takes.
    #[must_use]
    pub fn form(mut self, name: &str) -> Self {
        self.forms.push(name.to_owned());
        self
    }

    /// The same, with a code it exits with and what that means for it.
    #[must_use]
    pub fn exit(mut self, exit: Exit, words: &str) -> Self {
        self.exits.push((exit, words.to_owned()));
        self
    }

    /// Its subcommands' names, to suggest the nearest of: an entry's
    /// first word, and each listed sub's name.
    pub fn command_names(&self) -> Vec<&str> {
        self.commands
            .iter()
            .filter_map(|entry| entry.name.split_whitespace().next())
            .chain(
                self.subs
                    .iter()
                    .filter(|sub| sub.listed)
                    .map(|sub| sub.name.as_str()),
            )
            .collect()
    }

    /// The options every command takes, in words that say what each does.
    pub fn shared_options(&self) -> Vec<Entry> {
        let forms: Vec<&str> = ["text", "json", "jsonl"]
            .into_iter()
            .chain(self.forms.iter().map(String::as_str))
            .collect();
        let verbose = if self.keeps_short() {
            "--verbose"
        } else {
            "-v, --verbose"
        };
        vec![
            entry("--json", "Print JSON instead of text"),
            entry(
                "--format FORMAT",
                &format!("Print as {} (default text)", crate::flags::or(&forms)),
            ),
            entry(
                "--color WHEN",
                "Colour the output: auto, always or never (default auto)",
            ),
            entry(verbose, "Say more, as a failure's causes"),
            entry("-h, --help", "Show help"),
            entry("--version", "Show the version"),
        ]
    }

    /// Its options and the ones every command takes.
    pub fn every_option(&self) -> Vec<Entry> {
        let mut options = self.options.clone();
        options.extend(self.shared_options());
        options
    }

    /// Its name as a usage line types it: each word, and each name the
    /// way down to it needs in capitals, as `eero nodes NAME devices`.
    fn path(&self) -> String {
        let words: Vec<String> = self.name.split(' ').map(filled).collect();
        words.join(" ")
    }

    /// Whether its help lists anything under it.
    fn has_children(&self) -> bool {
        !self.commands.is_empty() || self.subs.iter().any(|sub| sub.listed)
    }

    /// The line to type, in POSIX's notation: its name, `[OPTIONS]` where
    /// it takes any of its own or is the command itself, each argument in
    /// capitals, and `COMMAND` where something is under it, in brackets
    /// unless it's a group, since only a group needs one.
    pub fn usage_line(&self) -> String {
        let name = self.path();
        if let Some(tail) = &self.usage {
            return format!("{name} {tail}");
        }
        let mut words = vec![name];
        if self.whole.is_none() || !self.options.is_empty() {
            words.push("[OPTIONS]".to_owned());
        }
        words.extend(
            self.arguments
                .iter()
                .map(|argument| self.shown(&argument.name)),
        );
        if self.has_children() {
            let command = if self.is_group() {
                "COMMAND"
            } else {
                "[COMMAND]"
            };
            words.push(command.to_owned());
        }
        words.join(" ")
    }

    /// What's under it as its help lists it: the commands, then the
    /// groups, then each heading a subcommand names, in the order met.
    fn sections(&self) -> Vec<(String, Vec<Entry>)> {
        let mut sections = vec![
            ("Commands".to_owned(), self.commands.clone()),
            ("Groups".to_owned(), Vec::new()),
        ];
        for sub in self.subs.iter().filter(|sub| sub.listed) {
            let name = match sub.aliases.first() {
                Some(alias) => format!("{} (or {alias})", sub.name),
                None => sub.name.clone(),
            };
            let heading = match &sub.heading {
                Some(heading) => heading.as_str(),
                None if sub.is_group() => "Groups",
                None => "Commands",
            };
            let listed = entry(&name, &sub.about);
            match sections.iter_mut().find(|(had, _)| had == heading) {
                Some((_, entries)) => entries.push(listed),
                None => sections.push((heading.to_owned(), vec![listed])),
            }
        }
        sections
    }

    /// The last line, naming the next help to run: a command's under it,
    /// or, for a level with nothing under it, the whole command's, where
    /// the options every command takes are listed.
    fn closing(&self) -> Option<String> {
        if self.has_children() {
            let path = self.path();
            return Some(format!(
                "Run '{path} COMMAND --help' for more on a command."
            ));
        }
        self.whole
            .as_ref()
            .map(|whole| format!("Run '{whole} --help' for the options every command takes."))
    }

    /// Every code it exits with: 0 and 64, which every command has, and
    /// its own; 0 only where it can end done.
    pub fn every_exit(&self) -> Vec<(Exit, String)> {
        let mut exits = self.exits.clone();
        let shared: &[Exit] = if self.ends_done {
            &[Exit::Done, Exit::Usage]
        } else {
            exits.retain(|(exit, _)| *exit != Exit::Done);
            &[Exit::Usage]
        };
        for &exit in shared {
            if !exits.iter().any(|(had, _)| *had == exit) {
                exits.push((exit, exit.means().to_owned()));
            }
        }
        exits.sort_by_key(|(exit, _)| exit.code());
        exits
    }

    /// Its first line: `Usage:`, muted, then the line to type, its words
    /// past the room hung under its first.
    fn head(&self, pen: &Pen, measure: usize) -> String {
        let lead = layout::width(USAGE);
        let usage = layout::hung(&self.usage_line(), lead, Room::Cells(measure));
        let usage: Vec<String> = usage
            .split('\n')
            .map(|line| {
                let words = line.trim_start();
                let pad = &line[..line.len() - words.len()];
                format!("{pad}{}", pen.role("text", words))
            })
            .collect();
        format!("{}{}", pen.role("muted", USAGE), usage.join("\n"))
    }

    /// As a person reads it: set at the reading measure, whatever the
    /// room, in the order docker's is. The codes it exits with are a
    /// script's to read, so they're in `json` alone.
    pub fn text(&self, pen: &Pen, room: Room) -> String {
        let measure = room.measure();
        let about: Vec<String> = layout::wrapped(&sentence(&self.about), measure)
            .iter()
            .map(|line| pen.role("text", line))
            .collect();
        let arguments: Vec<Entry> = self
            .arguments
            .iter()
            .map(|argument| entry(&self.shown(&argument.name), &argument.words))
            .collect();
        let mut blocks = vec![vec![self.head(pen, measure)], about];
        blocks.push(section("Arguments", &arguments, &[], measure, pen));
        for (heading, entries) in self.sections() {
            blocks.push(section(&heading, &entries, &[], measure, pen));
        }
        blocks.push(section("Examples", &self.examples, &[], measure, pen));
        // The command's own options and the ones every command takes are
        // one list under two headings, so they share a column.
        let shared = if self.whole.is_none() {
            self.shared_options()
        } else {
            Vec::new()
        };
        blocks.push(section("Options", &self.options, &shared, measure, pen));
        blocks.push(section(
            "Global Options",
            &shared,
            &self.options,
            measure,
            pen,
        ));
        if let Some(closing) = self.closing() {
            let lines = layout::wrapped(&closing, measure);
            blocks.push(lines.iter().map(|line| pen.role("muted", line)).collect());
        }
        layout::joined(blocks)
    }

    /// What a bare command shows where it has no state to: its help,
    /// whole, as a group's bare run answers (docs/commands.md, Only a Leaf
    /// Acts). It was a shorter page of its own before that rule.
    pub fn brief(&self, pen: &Pen, room: Room) -> String {
        self.text(pen, room)
    }

    /// As the check reads it.
    pub fn json(&self) -> Value {
        let entries = |entries: &[Entry]| -> Value {
            entries
                .iter()
                .map(|entry| json!({"name": entry.name, "words": entry.words}))
                .collect()
        };
        let exits: Value = self
            .every_exit()
            .iter()
            .map(|(exit, words)| json!({"code": exit.code(), "kind": exit.kind(), "words": words}))
            .collect();
        let formats: Vec<String> = ["text", "json", "jsonl"]
            .into_iter()
            .map(str::to_owned)
            .chain(self.forms.iter().cloned())
            .collect();
        let mut value = json!({
            "schema": "help/1",
            "name": self.name,
            "usage": self.usage_line(),
            "group": self.is_group(),
            "about": self.about,
            "examples": entries(&self.examples),
            "arguments": entries(&self.arguments),
            "commands": entries(&self.every_command()),
            "aliases": self.aliases,
            "options": entries(&self.every_option()),
            "formats": formats,
            "exits": exits,
        });
        // Beside the exits, which hold only the table's codes.
        if let Some(words) = &self.passes {
            value["passes"] = json!(words);
        }
        // Said only of a level that hands the words after its name on, to
        // a program or to its own reading of a person's: an option among
        // them isn't the command's, so nothing asks it to refuse one.
        if self.hands_on.is_some() {
            value["hands_on"] = json!(true);
        }
        value
    }
}

/// A word of a usage line as POSIX writes one to fill in: `<name>` as
/// `NAME` and `[words]...` as `[WORDS]...`. A word typed as it stands,
/// as `on|off` or a subcommand's name, is left alone.
fn filled(word: &str) -> String {
    if word.starts_with('<') || word.starts_with('[') {
        word.replace(['<', '>'], "").to_uppercase()
    } else {
        word.to_owned()
    }
}

/// Words opening with a capital, as a sentence does, where they open with
/// a small letter; a flag or a figure opening them is left alone.
fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(letters).collect(),
        _ => words.to_owned(),
    }
}

/// Whether an option's name opens with a short form, as `-h, --help`.
fn has_short(name: &str) -> bool {
    name.starts_with('-') && !name.starts_with("--")
}

/// One section's lines: its heading, muted, then each entry in a column
/// of the section's own, or one it shares with the section `beside` it.
/// Where any flag in either has a short form, those without sit in under
/// it, so every long name starts in one place.
fn section(
    heading: &str,
    entries: &[Entry],
    beside: &[Entry],
    measure: usize,
    pen: &Pen,
) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    let shorts = entries
        .iter()
        .chain(beside)
        .any(|entry| has_short(&entry.name));
    let lead = |entry: &Entry| {
        if shorts && entry.name.starts_with("--") {
            SHORT
        } else {
            0
        }
    };
    let column = entries
        .iter()
        .chain(beside)
        .map(|entry| lead(entry) + layout::width(&entry.name))
        .filter(|width| *width <= NAMES)
        .max()
        .unwrap_or(0)
        + GAP;
    let mut block = vec![pen.role("muted", &format!("{heading}:"))];
    block.extend(entries.iter().flat_map(|entry| {
        let said = Entry {
            name: entry.name.clone(),
            words: sentence(&entry.words),
        };
        entered(&said, lead(entry), column, measure, pen)
    }));
    block
}

/// One entry's lines: its name, `lead` cells in from the section's inset,
/// then its words in muted at the column, wrapped under themselves; a
/// name past the column puts its words on the line under it. Where the
/// column would leave the words fewer than `FEWEST_WORDS` cells, as in a
/// narrow terminal, every entry's words go under its name, two cells in,
/// rather than down a sliver beside it.
fn entered(entry: &Entry, lead: usize, column: usize, measure: usize, pen: &Pen) -> Vec<String> {
    let inset = " ".repeat(INSET + lead);
    let column = if measure.saturating_sub(INSET + column) < FEWEST_WORDS {
        GAP
    } else {
        column
    };
    let at = INSET + column;
    let words = layout::wrapped(&entry.words, measure.saturating_sub(at).max(1));
    let name_width = lead + layout::width(&entry.name);
    let under = " ".repeat(at);
    let mut lines = Vec::new();
    let mut words = words.iter().filter(|line| !line.is_empty());
    if name_width + GAP <= column {
        let name = pen.role("text", &entry.name);
        let pad = " ".repeat(column - name_width);
        match words.next() {
            Some(first) => lines.push(format!("{inset}{name}{pad}{}", pen.role("muted", first))),
            None => lines.push(format!("{inset}{name}")),
        }
    } else {
        // A name too long for a line of its own wraps at its words, each
        // further line under its first, as an example's command does.
        let room = measure.saturating_sub(INSET + lead).max(1);
        let named = layout::wrapped(&entry.name, room);
        lines.extend(named.iter().enumerate().map(|(at, line)| {
            let hung = if at == 0 { 0 } else { GAP };
            let pad = " ".repeat(INSET + lead + hung);
            format!("{pad}{}", pen.role("text", line))
        }));
    }
    lines.extend(words.map(|line| format!("{under}{}", pen.role("muted", line))));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launcher() -> Help {
        Help::new(
            "launcher",
            "any place, row or drawer the launcher holds, in a terminal",
        )
        .example(
            "launcher show machine disk",
            "the disk's row and what it holds",
        )
        .example("launcher show --drawers", "home, with every row's drawer")
        .command("show", "a place or a row, as the launcher shows it")
        .command("do", "what a row does on Return")
        .option("--yes", "do an act that asks first, unasked")
        .exit(Exit::NotFound, "no such row")
        .exit(Exit::Unavailable, "the desktop isn't answering")
    }

    /// A help's text, from its lines.
    fn lines(lines: &[&str]) -> String {
        format!("{}\n", lines.join("\n"))
    }

    #[test]
    fn help_opens_with_the_line_to_type_and_sets_each_section_in_its_own_column() {
        assert_eq!(
            launcher().text(&Pen::plain(), Room::Cells(100)),
            lines(&[
                "Usage:  launcher [OPTIONS] [COMMAND]",
                "",
                "Any place, row or drawer the launcher holds, in a terminal",
                "",
                "Commands:",
                "  show  A place or a row, as the launcher shows it",
                "  do    What a row does on Return",
                "",
                "Examples:",
                "  launcher show machine disk  The disk's row and what it holds",
                "  launcher show --drawers     Home, with every row's drawer",
                "",
                "Options:",
                "      --yes            Do an act that asks first, unasked",
                "",
                "Global Options:",
                "      --json           Print JSON instead of text",
                "      --format FORMAT  Print as text, json or jsonl (default text)",
                "      --color WHEN     Colour the output: auto, always or never (default auto)",
                "  -v, --verbose        Say more, as a failure's causes",
                "  -h, --help           Show help",
                "      --version        Show the version",
                "",
                "Run 'launcher COMMAND --help' for more on a command.",
            ])
        );
    }

    fn fleet() -> Help {
        Help::new("omni", "one command for everything")
            .subcommand(Help::new("status", "is anything wrong"))
            .subcommand(
                Help::new("solum", "machines: the fleet and this one")
                    .group()
                    .subcommand(
                        Help::new("machine", "the machines your agents run on")
                            .group()
                            .heading("The fleet")
                            .subcommand(
                                Help::new("list", "list the machines that are up")
                                    .option("--all", "stopped machines too"),
                            ),
                    )
                    .subcommand(
                        Help::new("disk", "disk space")
                            .group()
                            .heading("This machine"),
                    )
                    .subcommand(
                        Help::new("file", "files on another machine")
                            .group()
                            .heading("The fleet"),
                    ),
            )
            .group()
    }

    fn shown(help: &Help, line: &str) -> String {
        let words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
        crate::tree::walk(help, &words)
            .expect("the words name a level")
            .shown()
            .text(&Pen::plain(), Room::Cells(80))
    }

    #[test]
    fn a_groups_help_lists_commands_apart_from_groups() {
        let text = fleet().text(&Pen::plain(), Room::Cells(80));
        assert!(
            text.starts_with(&lines(&[
                "Usage:  omni [OPTIONS] COMMAND",
                "",
                "One command for everything",
                "",
                "Commands:",
                "  status  Is anything wrong",
                "",
                "Groups:",
                "  solum  Machines: the fleet and this one",
                "",
                "Global Options:",
            ])),
            "{text}"
        );
    }

    #[test]
    fn a_level_lists_what_is_under_it_by_the_headings_they_name() {
        assert_eq!(
            shown(&fleet(), "solum"),
            lines(&[
                "Usage:  omni solum COMMAND",
                "",
                "Machines: the fleet and this one",
                "",
                "The fleet:",
                "  machine  The machines your agents run on",
                "  file     Files on another machine",
                "",
                "This machine:",
                "  disk  Disk space",
                "",
                "Run 'omni solum COMMAND --help' for more on a command.",
            ]),
            "a level under the command listed the options every command takes, or lost a heading"
        );
    }

    #[test]
    fn a_leafs_help_says_where_the_options_every_command_takes_are() {
        assert_eq!(
            shown(&fleet(), "solum machine list"),
            lines(&[
                "Usage:  omni solum machine list [OPTIONS]",
                "",
                "List the machines that are up",
                "",
                "Options:",
                "  --all  Stopped machines too",
                "",
                "Run 'omni --help' for the options every command takes.",
            ])
        );
    }

    #[test]
    fn a_usage_line_fills_each_name_in_capitals() {
        let help = Help::new("eero", "the home network").subcommand(
            Help::new("nodes", "every node, or one")
                .argument("<name>", "a node's location")
                .subcommand(Help::new("sqm", "calls and games first").argument("on|off", "which"))
                .subcommand(Help::new("run", "runs it").argument("[words]...", "what to run")),
        );
        let usage = |line: &str| {
            let text = shown(&help, line);
            text.lines().next().unwrap_or_default().to_owned()
        };
        assert_eq!(usage("nodes"), "Usage:  eero nodes NAME [COMMAND]");
        assert_eq!(
            usage("nodes Study sqm"),
            "Usage:  eero nodes NAME sqm on|off"
        );
        assert_eq!(
            usage("nodes Study run"),
            "Usage:  eero nodes NAME run [WORDS]..."
        );
        let said = Help::new("omni", "one command").usage("[OPTIONS] GROUP COMMAND");
        assert_eq!(said.usage_line(), "omni [OPTIONS] GROUP COMMAND");
        // A word in brackets that's typed as it stands isn't his to fill
        // in, so capitals would send him looking for what to put there.
        let stands = Help::new("repos", "every repository")
            .argument("[<name>]", "a repository")
            .word("[changes]", "its open changes");
        assert_eq!(stands.usage_line(), "repos [OPTIONS] [NAME] [changes]");
        let text = stands.text(&Pen::plain(), Room::Cells(80));
        assert!(
            text.contains("\n  [changes]") && !text.contains("CHANGES"),
            "a word typed as it stands was listed in capitals:\n{text}"
        );
    }

    #[test]
    fn words_too_long_for_the_measure_wrap_under_themselves() {
        let help = Help::new("x", "y").command(
            "go",
            "one two three four five six seven eight nine ten eleven twelve",
        );
        let text = help.text(&Pen::plain(), Room::Cells(40));
        assert!(
            text.contains("  go  One two three four five six seven\n"),
            "{text}"
        );
        assert!(
            text.contains("\n      eight nine ten eleven twelve\n"),
            "{text}"
        );
    }

    #[test]
    fn a_narrow_terminal_puts_words_under_their_names() {
        let help = Help::new("launcher", "any place, row or drawer the launcher holds")
            .example(
                "launcher show machine disk --drawers",
                "the disk and its drawers",
            )
            .command("go", "one two three four five six");
        let text = help.text(&Pen::plain(), Room::Cells(30));
        assert!(
            text.starts_with("Usage:  launcher [OPTIONS]\n        [COMMAND]\n"),
            "the usage line's words didn't hang under its first: {text}"
        );
        assert!(
            text.contains(
                "\n  launcher show machine\n    disk --drawers\n    The disk and its drawers\n"
            ),
            "{text}"
        );
        assert!(
            text.contains("\n      --json\n    Print JSON instead of text\n"),
            "{text}"
        );
        assert!(text.lines().all(|line| layout::width(line) <= 30), "{text}");
    }

    #[test]
    fn as_json_it_holds_the_shared_flags_and_every_exit() {
        let value = launcher().form("markdown").json();
        assert_eq!(value["schema"], "help/1");
        assert_eq!(
            value["formats"],
            json!(["text", "json", "jsonl", "markdown"])
        );
        let options: Vec<&str> = value["options"]
            .as_array()
            .expect("options are a list")
            .iter()
            .filter_map(|option| option["name"].as_str())
            .collect();
        assert_eq!(
            options,
            [
                "--yes",
                "--json",
                "--format FORMAT",
                "--color WHEN",
                "-v, --verbose",
                "-h, --help",
                "--version"
            ],
            "its own options weren't first, or one every command takes was missing"
        );
        assert_eq!(
            value["options"][2]["words"],
            "Print as text, json, jsonl or markdown (default text)"
        );
        assert_eq!(
            (value["usage"].as_str(), value["group"].as_bool()),
            (Some("launcher [OPTIONS] [COMMAND]"), Some(false)),
            "the line to type, or whether it's a group, wasn't said"
        );
        let codes: Vec<u64> = value["exits"]
            .as_array()
            .expect("exits are a list")
            .iter()
            .filter_map(|exit| exit["code"].as_u64())
            .collect();
        assert_eq!(codes, [0, 64, 66, 69]);
        assert_eq!(value["exits"][2]["kind"], "not-found");
    }

    #[test]
    fn the_codes_are_a_scripts_to_read_a_stand_ins_beside_the_tables() {
        let help = Help::new("wrap", "runs a job").passes("the job's own code");
        let text = help.text(&Pen::plain(), Room::Cells(100));
        assert!(
            !text.contains("64") && !text.contains("own code"),
            "the text a person reads listed its exit codes: {text}"
        );
        let value = help.json();
        assert_eq!(
            (
                value["passes"].as_str(),
                value["exits"].as_array().map(Vec::len)
            ),
            (Some("the job's own code"), Some(2)),
            "the stand-in's code went among the table's: {value}"
        );
    }

    #[test]
    fn as_json_a_level_says_when_the_words_after_it_are_anothers() {
        // The check types each leaf with another's option and asks it to
        // refuse, which a leaf that keeps every word after its name
        // can't: `keeps FOLDER add --band` is a reason.
        let program = Help::new("run", "runs a program").hands_words_on(&[]);
        let reason = Help::new("add", "keeps a folder").keeps_words_as_typed();
        let plain = Help::new("list", "every folder");
        let said: Vec<Value> = [&program, &reason, &plain]
            .iter()
            .map(|help| help.json()["hands_on"].clone())
            .collect();
        assert_eq!(
            said,
            [json!(true), json!(true), Value::Null],
            "help/1 misstated which levels hand their words on"
        );
    }

    #[test]
    fn one_that_never_ends_done_lists_no_0() {
        let help = Help::new("show", "says where showing went")
            .exit(Exit::Usage, "always: passwords get shows it")
            .never_done();

        let codes: Vec<u8> = help
            .every_exit()
            .iter()
            .map(|(exit, _)| exit.code())
            .collect();
        assert_eq!(codes, [64], "{:?}", help.every_exit());
    }
}
