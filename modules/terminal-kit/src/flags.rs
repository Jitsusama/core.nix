//! The flags every command shares, taken out of its arguments before it
//! reads the rest its own way: `--format`, `--json`, `--color`, `-v`,
//! `--verbose`, `-h`, `--help` and `--version` (docs/commands.md, The
//! Convention). Nothing after `--` is taken, since that's the command's
//! to pass on whole.

use crate::failure::{Exit, Failure};

/// The form an answer takes on stdout.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Format {
    /// Laid out for a person, in a terminal or a pipe alike.
    #[default]
    Text,
    /// One JSON object, the whole answer.
    Json,
    /// One JSON object a line, ending with an `end` line.
    Jsonl,
    /// A form of the command's own beside the three, such as spend-watch's
    /// `markdown`, by its name.
    Own(String),
}

impl Format {
    /// The name `--format` takes for it.
    pub fn name(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Json => "json",
            Self::Jsonl => "jsonl",
            Self::Own(name) => name,
        }
    }

    /// Whether stdout and errors are JSON under it.
    pub fn is_json(&self) -> bool {
        matches!(self, Self::Json | Self::Jsonl)
    }
}

/// What `--color` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Colour {
    /// As the environment and the stream say.
    #[default]
    Auto,
    /// Ink, even into a pipe.
    Always,
    /// No ink, even into a terminal.
    Never,
}

/// The shared flags as a command line gave them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shared {
    pub format: Format,
    pub colour: Colour,
    /// `-v` or `--verbose` was given: a failure says its causes too, and
    /// a command may say more of its own.
    pub verbose: bool,
    /// `-h` or `--help` was given, which wins over everything else.
    pub help: bool,
    /// `--version` was given.
    pub version: bool,
}

impl Shared {
    /// The shared flags, as a line types them again: they're taken out
    /// before the words are walked, so a line put right has to be given
    /// them back. Without its form it would answer in another, without
    /// `--verbose` it would say less, and without the help or the
    /// version it asked for it would run the command that was only
    /// asked about.
    pub(crate) fn typed_again(&self) -> Vec<String> {
        let form = match &self.format {
            Format::Text => vec![],
            Format::Json => vec!["--json"],
            own => vec!["--format", own.name()],
        };
        let colour = match self.colour {
            Colour::Auto => vec![],
            Colour::Always => vec!["--color", "always"],
            Colour::Never => vec!["--color", "never"],
        };
        let verbose = self.verbose.then_some("--verbose");
        let help = self.help.then_some("--help");
        let version = self.version.then_some("--version");
        form.into_iter()
            .chain(colour)
            .chain(verbose)
            .chain(help)
            .chain(version)
            .map(str::to_owned)
            .collect()
    }
}

/// How a command's line is read for the shared flags.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Taking<'a> {
    /// The forms of its own the command offers beside the three.
    pub forms: &'a [&'a str],
    /// Whether a value `--format` or `--color` can't be is said back: a
    /// command whose words may be private (`Help::words_unsaid`) may
    /// have been given a reason's word there.
    pub says: bool,
    /// Whether `-v` is `--verbose` cut short. It isn't for a command
    /// that spells a `-v` of its own, as one standing in for another's
    /// program has to, which keeps it and is left only the long word.
    pub short: bool,
}

/// The shared flags taken from `args`, and what's left for the command,
/// in its order. `forms` names the forms of its own a command offers
/// beside the three.
pub fn take(args: Vec<String>, forms: &[&str]) -> Result<(Shared, Vec<String>), Failure> {
    let taking = Taking {
        forms,
        says: true,
        short: true,
    };
    take_as(args, taking)
}

/// As `take`, for a command read as `taking` says.
pub(crate) fn take_as(args: Vec<String>, taking: Taking) -> Result<(Shared, Vec<String>), Failure> {
    let Taking { forms, says, short } = taking;
    let mut shared = Shared::default();
    let mut rest = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--" {
            rest.push(arg);
            rest.extend(args);
            break;
        }
        let (flag, attached) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (arg.clone(), None),
        };
        match flag.as_str() {
            "-h" | "--help" => shared.help = true,
            "--version" => shared.version = true,
            "--json" => shared.format = Format::Json,
            "--verbose" => shared.verbose = true,
            "-v" if short => shared.verbose = true,
            "--format" => {
                let value = attached.or_else(|| args.next());
                shared.format = format(value.as_deref(), forms, says)?;
            }
            "--color" => {
                let value = attached.or_else(|| args.next());
                shared.colour = colour(value.as_deref(), says)?;
            }
            _ => rest.push(arg),
        }
    }
    Ok((shared, rest))
}

fn format(value: Option<&str>, forms: &[&str], says: bool) -> Result<Format, Failure> {
    match value {
        Some("text") => Ok(Format::Text),
        Some("json") => Ok(Format::Json),
        Some("jsonl") => Ok(Format::Jsonl),
        Some(own) if forms.contains(&own) => Ok(Format::Own(own.to_owned())),
        _ => {
            let names: Vec<&str> = ["text", "json", "jsonl"]
                .into_iter()
                .chain(forms.iter().copied())
                .collect();
            Err(asked_wrongly("--format", value, &names, says))
        }
    }
}

fn colour(value: Option<&str>, says: bool) -> Result<Colour, Failure> {
    match value {
        Some("auto") => Ok(Colour::Auto),
        Some("always") => Ok(Colour::Always),
        Some("never") => Ok(Colour::Never),
        _ => Err(asked_wrongly(
            "--color",
            value,
            &["never", "always", "auto"],
            says,
        )),
    }
}

fn asked_wrongly(flag: &str, value: Option<&str>, names: &[&str], says: bool) -> Failure {
    let what = match value {
        Some(_) if !says => format!("{flag} can't be what was given, not said here"),
        Some(value) => format!("{flag} can't be {value}"),
        None => format!("{flag} needs a value"),
    };
    Failure::new(Exit::Usage, what).because(format!("it takes {}", or(names)))
}

/// Names as a person offers a choice of them: "a, b or c".
pub fn or(names: &[&str]) -> String {
    listed(names, "or")
}

/// Names as a person lists them all: "a, b and c".
pub fn and(names: &[&str]) -> String {
    listed(names, "and")
}

fn listed(names: &[&str], last_by: &str) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, before)) => format!("{} {last_by} {last}", before.join(", ")),
    }
}

/// The one of `known` nearest `word`, where one is near enough to be what
/// was meant: a start of only one, or within a third of its letters by
/// edits, as a mistake is suggested and never run (docs/commands.md,
/// Help).
pub fn nearest<'a>(word: &str, known: &[&'a str]) -> Option<&'a str> {
    let starting: Vec<&&str> = known.iter().filter(|name| name.starts_with(word)).collect();
    if let [only] = starting.as_slice()
        && !word.is_empty()
    {
        return Some(only);
    }
    known
        .iter()
        .copied()
        .filter_map(|name| {
            let apart = edits(word, name);
            close(apart, name).then_some((apart, name))
        })
        .min_by_key(|&(apart, _)| apart)
        .map(|(_, name)| name)
}

/// Whether `word` is `name` mistyped: other than it, by at most a third
/// of its letters in edits, and by fewer than it has letters, its dashes
/// aside. A name of one letter has no mistyping, since another letter is
/// another name: `-a` typed where `-v` is taken wasn't meant as it.
pub fn near(word: &str, name: &str) -> bool {
    close(edits(word, name), name)
}

/// Whether a word `apart` edits from `name` is it mistyped.
fn close(apart: usize, name: &str) -> bool {
    let letters = name.trim_start_matches('-').chars().count();
    apart > 0 && apart < letters && apart <= name.chars().count().div_ceil(3)
}

/// How many letters must change, go or come to make one word the other.
fn edits(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut above: Vec<usize> = (0..=other.len()).collect();
    for (row, letter) in one.chars().enumerate() {
        let mut here = vec![row + 1; other.len() + 1];
        for (column, against) in other.iter().enumerate() {
            let change = above[column] + usize::from(letter != *against);
            here[column + 1] = change.min(above[column + 1] + 1).min(here[column] + 1);
        }
        above = here;
    }
    above[other.len()]
}

/// The failure for a word a command doesn't know, naming the nearest it
/// does where one is near.
pub fn unknown(what: &str, word: &str, known: &[&str]) -> Failure {
    let failure = Failure::new(Exit::Usage, format!("no {what} called {word}"));
    match nearest(word, known) {
        Some(near) => failure.because(format!("did you mean {near}?")),
        None => failure.because(format!("the {what}s are {}", and(known))),
    }
}

/// The failure for an option a command doesn't take, named by the command
/// as it was typed, with the nearest option it does take where one is
/// near, and else the ones it takes, so the refusal has its why either
/// way (docs/commands.md, A Wrong Word).
pub fn no_option(command: &str, option: &str, known: &[&str]) -> Failure {
    let failure = Failure::new(Exit::Usage, format!("{command} takes no {option}"));
    match (nearest(option, known), known) {
        (Some(near), _) => failure.because(format!("did you mean {near}?")),
        (None, []) => failure.because("it takes no options of its own"),
        (None, [only]) => failure.because(format!("its one option is {only}")),
        (None, _) => failure.because(format!("its options are {}", and(known))),
    }
}

/// As `unknown`, never saying the word, for a level whose words may be
/// private (`Help::words_unsaid`): the nearest known one is still offered,
/// since it says only what the command knows.
pub fn unknown_unsaid(what: &str, word: &str, known: &[&str]) -> Failure {
    let failure = Failure::new(
        Exit::Usage,
        format!("no such {what}, the word given not said here"),
    );
    match nearest(word, known) {
        Some(near) => failure.because(format!("did you mean {near}?")),
        None => failure.because(format!("the {what}s are {}", and(known))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    fn taken(line: &str) -> (Shared, Vec<String>) {
        take(args(line), &["markdown"]).expect("the line is taken")
    }

    #[test]
    fn the_shared_flags_come_out_and_the_rest_keeps_its_order() {
        let (shared, rest) = taken("show --json machine --color never disk -v");
        assert_eq!(shared.format, Format::Json);
        assert_eq!(shared.colour, Colour::Never);
        assert!(shared.verbose, "-v wasn't taken as --verbose");
        assert_eq!(rest, args("show machine disk"));
    }

    #[test]
    fn verbose_is_taken_by_either_name_and_never_past_a_double_dash() {
        assert!(taken("show --verbose").0.verbose, "--verbose wasn't taken");
        assert!(!taken("show").0.verbose, "a line without it was verbose");
        let (shared, rest) = taken("run -- -v --verbose");
        assert!(!shared.verbose, "a -v past -- is the command's to pass on");
        assert_eq!(rest, args("run -- -v --verbose"));
    }

    #[test]
    fn a_command_that_spells_its_own_v_keeps_it() {
        let taking = Taking {
            forms: &[],
            says: true,
            short: false,
        };
        let (shared, rest) = take_as(args("-v"), taking).expect("the line is taken");
        assert!(
            !shared.verbose,
            "the command's own -v was read as --verbose"
        );
        assert_eq!(rest, args("-v"));
        let (shared, rest) = take_as(args("-v --verbose"), taking).expect("the line is taken");
        assert!(shared.verbose, "--verbose stopped being the kit's");
        assert_eq!(rest, args("-v"));
    }

    #[test]
    fn a_value_comes_attached_or_after() {
        assert_eq!(taken("--format=jsonl").0.format, Format::Jsonl);
        assert_eq!(taken("--format jsonl").0.format, Format::Jsonl);
        assert_eq!(taken("--color=always").0.colour, Colour::Always);
    }

    #[test]
    fn a_form_of_the_commands_own_is_taken_by_its_name() {
        assert_eq!(
            taken("--format markdown").0.format,
            Format::Own("markdown".into())
        );
    }

    #[test]
    fn the_form_asked_is_typed_again_as_a_line_would() {
        let again = |line: &str| taken(line).0.typed_again().join(" ");
        assert_eq!(again("show"), "");
        assert_eq!(again("show --format text --color auto"), "");
        assert_eq!(again("--format=json show"), "--json");
        assert_eq!(
            again("--color=never show --format markdown"),
            "--format markdown --color never"
        );
        assert_eq!(
            again("--format jsonl --color always"),
            "--format jsonl --color always"
        );
        assert_eq!(
            again("-h show --json"),
            "--json --help",
            "a help asked was left out, so the line would run what was asked about"
        );
        assert_eq!(again("show --version"), "--version");
        assert_eq!(
            again("-v show --json"),
            "--json --verbose",
            "a line put right would say less than the one typed"
        );
    }

    #[test]
    fn nothing_after_a_double_dash_is_taken() {
        let (shared, rest) = taken("run -- --help --json");
        assert!(!shared.help, "--help after -- is the command's");
        assert_eq!(shared.format, Format::Text);
        assert_eq!(rest, args("run -- --help --json"));
    }

    #[test]
    fn help_is_seen_wherever_it_is() {
        assert!(taken("show machine -h").0.help, "-h at the end is help");
        assert!(taken("--help show").0.help, "--help first is help");
        assert!(taken("--version").0.version, "--version is the version");
    }

    #[test]
    fn a_value_it_cant_take_is_asked_wrongly_and_says_what_it_takes() {
        let failure = take(args("--format yaml"), &[]).expect_err("yaml isn't a form");
        assert_eq!(failure.exit, Exit::Usage);
        assert_eq!(failure.what, "--format can't be yaml");
        assert_eq!(failure.why.as_deref(), Some("it takes text, json or jsonl"));
        let failure = take(args("--color"), &[]).expect_err("--color needs a value");
        assert_eq!(failure.what, "--color needs a value");
    }

    #[test]
    fn a_mistake_names_the_nearest_word() {
        let known = ["show", "do", "completion"];
        assert_eq!(nearest("shwo", &known), Some("show"));
        assert_eq!(nearest("comp", &known), Some("completion"));
        assert_eq!(nearest("zebra", &known), None);
        // One letter for another is another option, never a slip of it.
        let options = ["-v", "-h", "--all"];
        assert_eq!(
            nearest("-a", &options),
            None,
            "a short option was offered for another letter"
        );
        assert_eq!(
            nearest("--al", &options),
            Some("--all"),
            "a long option one letter short wasn't offered"
        );
        let failure = unknown("subcommand", "shwo", &known);
        assert_eq!(failure.what, "no subcommand called shwo");
        assert_eq!(failure.why.as_deref(), Some("did you mean show?"));
        assert_eq!(
            unknown("subcommand", "zebra", &known).why.as_deref(),
            Some("the subcommands are show, do and completion")
        );
    }

    #[test]
    fn a_command_whose_words_are_unsaid_never_says_a_shared_flag_or_a_byte_back() {
        use crate::{Environment, Help, run, run_os};
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;
        let help = || Help::new("thing", "does a thing").command("go", "does it");
        let unsaid = help().words_unsaid();
        // Marking only a subcommand keeps these unsaid too, since they're
        // refused before the line reaches it.
        let below = Help::new("thing", "does a thing")
            .subcommand(Help::new("go", "does it").words_unsaid());
        let environment = Environment::of([false; 3], &[]);
        for help in [&unsaid, &below] {
            for line in ["go --format lighthouse", "go --color=lighthouse"] {
                let ending = run(help, "1.0", &environment, args(line), |_| Ok(()));
                assert_eq!(ending.exit, Exit::Usage, "{line} wasn't refused");
                assert!(
                    !ending.stderr.contains("lighthouse"),
                    "{line}'s refusal said its value: {}",
                    ending.stderr
                );
            }
            let bytes = vec![
                OsString::from("go"),
                OsString::from_vec(b"light\xffhouse".to_vec()),
            ];
            let ending = run_os(help, "1.0", &environment, bytes, |_| Ok(()));
            assert_eq!(
                ending.exit,
                Exit::Usage,
                "a byte that isn't text wasn't refused"
            );
            assert!(
                !ending.stderr.contains("light"),
                "the refusal said the argument: {}",
                ending.stderr
            );
        }
        let said = run(
            &help(),
            "1.0",
            &environment,
            args("go --format lighthouse"),
            |_| Ok(()),
        );
        assert!(
            said.stderr.contains("lighthouse"),
            "an unmarked command stopped saying a bad form: {}",
            said.stderr
        );
    }
}
