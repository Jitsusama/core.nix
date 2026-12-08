//! The terminal kit: the shape every command of ours takes, for Joel in a
//! terminal and for a machine through a pipe, so learning one command
//! teaches them all (docs/commands.md). A command hands `main` its help
//! and its body; the kit takes the shared flags, answers `--help` and
//! `--version` without starting anything, gives the body a `Context`
//! holding the answer's form and a pen for each stream, and ends the
//! process with the exit its body chose: a failure said in its three
//! parts, as text or as JSON, and a panic as a bug, 70. A command whose
//! help declares subcommands of its own has its words walked down them
//! first (tree.rs): each answers its own help, and a word none answers to
//! is refused before the body starts, as is an option the leaf they reach
//! doesn't declare. A level declared a group answers
//! its help when it's typed bare, since only what's under it acts. A
//! command that asks yes or no hands
//! `ask` its body instead, which answers 0 for yes and 1 for no, saying
//! nothing for no, so a no never reads as broken.
//!
//! It depends on `serde_json` and `unicode-width` alone, since a parser crate
//! would be most of a small command's dependencies: the command reads
//! what's left of its arguments its own way. Where a command says a local
//! time, `local` reads it through the C library, the one copy of its
//! `struct tm` every command shares.

mod completing;
pub mod environment;
pub mod failure;
pub mod flags;
mod handing;
pub mod help;
pub mod ink;
pub mod layout;
pub mod local;
pub mod screen;
pub mod time;
pub mod tree;
pub mod wait;

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::sync::Once;

use serde_json::{Value, json};

pub use completing::{tab_asking, tab_line};
pub use environment::Environment;
pub use failure::{Exit, Failure};
pub use flags::{Colour, Format, Shared};
pub use help::{Asked, AsksHelp, Bare, Help, Names, Refuses, Short, Tab};
pub use ink::{Ink, Pen};
pub use layout::{Align, Room, Row};
pub use wait::Wait;

/// What a command's body runs with.
pub struct Context {
    pub environment: Environment,
    pub shared: Shared,
    /// The arguments the shared flags were taken from, for the command
    /// to read its own way.
    pub args: Vec<String>,
    /// The pen for stdout, the answer's.
    pub out: Pen,
    /// The pen for stderr, the conversation's.
    pub err: Pen,
    /// How wide stdout is.
    pub room: Room,
    /// How wide stderr is.
    pub err_room: Room,
}

impl Context {
    /// A context for a command line, in an environment.
    pub fn new(
        environment: Environment,
        args: Vec<String>,
        forms: &[&str],
    ) -> Result<Self, Failure> {
        let taking = flags::Taking {
            forms,
            says: true,
            short: true,
        };
        Self::taking(environment, args, taking)
    }

    /// As `new`, for a command whose line is read as `taking` says: one
    /// whose words may be private, or that spells a `-v` of its own.
    fn taking(
        environment: Environment,
        args: Vec<String>,
        taking: flags::Taking,
    ) -> Result<Self, Failure> {
        let (shared, args) = flags::take_as(args, taking)?;
        let theme = ink::theme(&environment);
        let out = Pen::new(
            Ink::decide(environment.stdout, shared.colour, &environment),
            theme.as_ref(),
        )
        .onto(environment.stdout);
        let err = Pen::new(
            Ink::decide(environment.stderr, shared.colour, &environment),
            theme.as_ref(),
        )
        .onto(environment.stderr);
        Ok(Self {
            room: Room::of_stdout(&environment),
            err_room: Room::of_stderr(&environment),
            environment,
            shared,
            args,
            out,
            err,
        })
    }

    /// The answer's form.
    pub fn format(&self) -> &Format {
        &self.shared.format
    }

    /// Whether a question can be asked: stdin is a terminal.
    pub fn can_ask(&self) -> bool {
        self.environment.stdin
    }

    /// The answer as one JSON object: pretty into a terminal, one line
    /// into a pipe. Under `jsonl` it's the one line before `end`. Each
    /// character the kit keeps from a terminal is written as its JSON
    /// escape (`layout::json_escaped`), into a pipe as into a terminal.
    pub fn answer(&self, value: &Value) -> io::Result<()> {
        self.answer_to(&mut io::stdout().lock(), value)
    }

    /// The answer, as `answer` writes it, written to `out`: for a command
    /// that writes its answer where it's told, as its tests tell it.
    pub fn answer_to(&self, out: &mut dyn Write, value: &Value) -> io::Result<()> {
        debug_assert!(
            value.get("schema").is_some(),
            "every answer names its schema"
        );
        if self.shared.format == Format::Jsonl {
            let mut line = json!({"type": "answer"});
            if let (Some(line), Some(fields)) = (line.as_object_mut(), value.as_object()) {
                line.extend(fields.clone());
            }
            return json_line(out, &line.to_string());
        }
        if self.environment.stdout {
            json_line(out, &format!("{value:#}"))
        } else {
            json_line(out, &value.to_string())
        }
    }

    /// One line of a `jsonl` stream, typed.
    pub fn line(&self, kind: &str, fields: &Value) -> io::Result<()> {
        self.line_to(&mut io::stdout().lock(), kind, fields)
    }

    /// One line of a `jsonl` stream, as `line` writes it, written to `out`.
    pub fn line_to(&self, out: &mut dyn Write, kind: &str, fields: &Value) -> io::Result<()> {
        let mut line = json!({"type": kind});
        if let (Some(line), Some(fields)) = (line.as_object_mut(), fields.as_object()) {
            line.extend(fields.clone());
        }
        json_line(out, &line.to_string())
    }

    /// Text for a person on stdout, as it's laid out.
    pub fn say(&self, text: &str) -> io::Result<()> {
        write!(io::stdout().lock(), "{text}")
    }

    /// A note on stderr: what changed, a warning, never the answer.
    pub fn tell(&self, mark: &str, role: &str, words: &str) -> io::Result<()> {
        writeln!(
            io::stderr().lock(),
            "{}",
            told(&self.err, self.err_room, mark, role, words)
        )
    }

    /// A wait said on stderr.
    pub fn wait(&self, words: &str) -> io::Result<Wait<'_, io::Stderr>> {
        Wait::begin(io::stderr(), &self.err, self.err_room, words)
    }
}

/// A note as `tell` draws it: its mark, where the stream's lines wear
/// one, then the words hung under it, spaced as a failure's words are,
/// so none reads as a try line.
fn told(pen: &Pen, room: Room, mark: &str, role: &str, words: &str) -> String {
    format!(
        "{}{}",
        pen.marked(mark, role),
        pen.role(
            "text",
            &layout::hung(&layout::spaced(words), pen.lead(), room)
        )
    )
}

/// How a command's run ended, and what the kit itself wrote: help, the
/// version, the error, and a stream's `end` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ending {
    pub exit: Exit,
    pub stdout: String,
    pub stderr: String,
    /// The code of the program it ran as its stand-in, where it failed
    /// with one (`Failure::passed`).
    pub passed: Option<u8>,
}

impl Ending {
    /// The number the process ends with.
    pub fn code(&self) -> u8 {
        self.passed.unwrap_or_else(|| self.exit.code())
    }
}

/// Runs a command's body over a command line in an environment, catching
/// what it ends with: what `main` does, apart from the process, so a test
/// reads a command's whole surface.
pub fn run(
    help: &Help,
    version: &str,
    environment: &Environment,
    args: Vec<String>,
    body: impl FnOnce(&Context) -> Result<(), Failure>,
) -> Ending {
    run_question(help, version, environment, args, |context| {
        body(context).map(|()| true)
    })
}

/// Runs a question's body as `run` runs a command's: yes ends 0, no ends
/// 1 saying nothing but a stream's `end` line, whose outcome is `no`, and
/// a failure is said as any command's is (docs/commands.md).
pub fn run_question(
    help: &Help,
    version: &str,
    environment: &Environment,
    args: Vec<String>,
    body: impl FnOnce(&Context) -> Result<bool, Failure>,
) -> Ending {
    // A command that asks to complete and can't is a bug of its own,
    // said whatever the line, so no run of its tests misses it, nor the
    // build that writes its completion, where its module has one, which
    // a machine builds before it installs the command, daemon and all.
    if let Some(failure) = completing::misdeclared(help) {
        return unread(environment, &failure);
    }
    // Tab's asking is answered before anything reads the line, since
    // its words are a line half typed, not one to run.
    if let Some(offers) = completing::answered(help, &args) {
        return printed(offers);
    }
    let forms: Vec<&str> = help.forms.iter().map(String::as_str).collect();
    let cuts = tree::Cuts::typed_in(environment);
    let (ours, theirs, helped) = handing::split(help, args, cuts);
    let taking = flags::Taking {
        forms: &forms,
        says: !help.keeps_any_unsaid(),
        short: !help.keeps_short(),
    };
    let mut context = match Context::taking(environment.clone(), ours, taking) {
        Ok(context) => context,
        Err(failure) => return unread(environment, &failure),
    };
    context.args.extend(theirs);
    context.shared.help |= helped;
    // A command that hands every word on reads its subcommands its own
    // way, so its words aren't walked.
    let walked = if help.subs.is_empty() || help.hands_on.is_some() {
        None
    } else {
        asked_for_help(help, &mut context);
        match tree::walk_formed(help, &context.args, &context.shared.typed_again(), cuts) {
            Ok(walked) => Some(walked),
            Err(failure) => return failed(&context, environment, &failure),
        }
    };
    // Help and the version are answered whatever else is on the line.
    if !context.shared.help && !context.shared.version {
        let machine = context.shared.format != Format::Text;
        match bare_group(help, walked.as_ref(), &context.args, machine) {
            Ok(bare) => context.shared.help = bare,
            Err(failure) => return failed(&context, environment, &failure),
        }
    }
    if context.shared.help {
        let shown = walked.as_ref().map(tree::Walked::shown);
        let shown = shown.as_ref().unwrap_or(help);
        let stdout = if context.shared.format.is_json() {
            format!("{}\n", shown.json())
        } else {
            shown.text(&context.out, context.room)
        };
        return printed(stdout);
    }
    if context.shared.version {
        return printed(format!("{} {version}\n", help.name));
    }
    let machine = context.shared.format != Format::Text;
    let script = walked
        .as_ref()
        .and_then(|walked| completing::script(help, walked, machine));
    match script {
        Some(Ok(script)) => return printed(script),
        Some(Err(failure)) => return failed(&context, environment, &failure),
        None => {}
    }
    if let Some(failure) = stray_option(help, walked.as_ref(), &context.args) {
        return failed(&context, environment, &failure);
    }
    if let Some(walked) = walked {
        context.args = walked.words;
    }
    match caught(|| body(&context)) {
        Ok(true) => ended(&context, (Exit::Done, None), "done", String::new()),
        Ok(false) => ended(&context, (Exit::Failed, None), "no", String::new()),
        Err(failure) => failed(&context, environment, &failure),
    }
}

/// What refuses an option the command's help says nothing of, before the
/// leaf the words reached starts: one that no level of its tree declares
/// and no usage line on the way down spells, so no command refuses such a
/// one in words of its own (docs/commands.md, A Wrong Word). It refuses
/// only what help can vouch is stray, since a command it refused wrongly
/// would never start: one another leaf declares is left to the command,
/// whose own reading may take it here too, until the command says its
/// help lists every option each leaf reads (`Help::lists_every_option`).
/// And nothing is refused where the command reads the words its own way:
/// past a subcommand that hands them on, in a command that hands on every
/// word, at a level that only lists its commands, in a stand-in that
/// reads another program's options, and after a word that a command with
/// no subcommands reads though its help gives no argument for it.
fn stray_option(
    help: &Help,
    walked: Option<&tree::Walked<'_>>,
    args: &[String],
) -> Option<Failure> {
    let lone = [help];
    let (levels, ours, mut typed) = match walked {
        Some(walked) => {
            let ours = walked.handed.and_then(|at| args.get(..=at));
            (
                walked.chain.as_slice(),
                ours.unwrap_or(args),
                walked.typed.clone(),
            )
        }
        None if help.hands_on.is_some() => return None,
        None => (&lone[..], args, vec![help.name.clone()]),
    };
    let deepest = levels.last()?;
    let lists = deepest.subs.is_empty() && !deepest.commands.is_empty();
    if lists || levels.iter().any(|level| level.refuses == Refuses::Itself) {
        return None;
    }
    let (at, flag) = tree::untaken(help, levels, ours)?;
    if walked.is_none() && tree::reads_past_its_help(help, ours, at) {
        return None;
    }
    // The leaf's own come first, then each level's above it, each once
    // though two levels declare it: a level's are the ones it declares,
    // then the ones its usage line spells, since it takes those as well
    // and "its one option" would be untrue with one left out. The shared
    // ones are offered where one is near, and never listed: help does.
    let mut own: Vec<&str> = Vec::new();
    for level in levels.iter().rev() {
        let declared = level.options.iter();
        let declared = declared.flat_map(|entry| tree::flag_names(&entry.name));
        let spelt = level.usage.as_deref().map(tree::spelt_flags);
        for name in declared.chain(spelt.into_iter().flatten()) {
            if !own.contains(&name) {
                own.push(name);
            }
        }
    }
    let shared = help.shared_options();
    let shared = shared
        .iter()
        .flat_map(|entry| tree::flag_names(&entry.name));
    let every: Vec<&str> = own.iter().copied().chain(shared).collect();
    let path: Vec<&str> = levels.iter().map(|level| level.name.as_str()).collect();
    let path = path.join(" ");
    let failure = if levels.iter().any(|level| !level.says_words) {
        flags::unknown_unsaid("option", flag, &every)
    } else if flags::nearest(flag, &every).is_some() {
        flags::no_option(&path, flag, &every)
    } else {
        flags::no_option(&path, flag, &own)
    };
    typed.push("--help".to_owned());
    Some(failure.try_this(typed.join(" ")))
}

/// A run that ends done having printed only what the kit itself answers:
/// help, the version, a completion script or what Tab offers.
fn printed(stdout: String) -> Ending {
    Ending {
        exit: Exit::Done,
        stdout,
        stderr: String::new(),
        passed: None,
    }
}

/// Whether the words stop at a group typed bare, which answers its help
/// rather than starting anything (docs/commands.md, Only a Leaf Acts).
///
/// # Errors
///
/// Asked wrongly, 64, for an option beside a bare group that no level of
/// the command takes: a group reads none of its own, so it's a mistake,
/// and help in its place would hide it. For words past `--` with no leaf
/// named before it, since only a leaf reads them and the group's body
/// would start with them. And for a bare group asked for a `machine`'s
/// form, since a program that reads a record there would otherwise take
/// help, ending 0, for one.
fn bare_group(
    help: &Help,
    walked: Option<&tree::Walked<'_>>,
    args: &[String],
    machine: bool,
) -> Result<bool, Failure> {
    let (group, left, past, path) = if let Some(walked) = walked {
        let deepest = walked.chain.last();
        let group = deepest.is_some_and(|deepest| deepest.is_group());
        (group, walked.left, walked.past, walked.path())
    } else {
        let (left, past) = tree::unwalked(help, args);
        let group = help.is_group() && help.hands_on.is_none();
        (group, left, past, help.name.clone())
    };
    if !group || left {
        return Ok(false);
    }
    let stray = args
        .iter()
        .take_while(|arg| *arg != "--")
        .filter(|arg| arg.starts_with('-') && arg.len() > 1)
        .map(|arg| arg.split('=').next().unwrap_or(arg))
        .find(|flag| !tree::knows_flag(help, flag));
    let refused = |what: String| Failure::new(Exit::Usage, what);
    // The nearest option is the command's own word, so it's offered even
    // where the one typed can't be said.
    let why = |flag: &str| {
        let known = tree::every_flag(help);
        let known: Vec<&str> = known.iter().map(String::as_str).collect();
        flags::nearest(flag, &known).map_or_else(
            || "it only holds commands, and an option goes after the one it's for".to_owned(),
            |near| format!("did you mean {near}?"),
        )
    };
    match stray {
        Some(flag) if help.keeps_any_unsaid() => Err(refused(format!(
            "{path} takes no such option, the one given not said here"
        ))
        .because(why(flag))
        .try_this(format!("{path} --help"))),
        Some(flag) => Err(refused(format!("{path} takes no {flag}"))
            .because(why(flag))
            .try_this(format!("{path} --help"))),
        None if past => Err(refused(format!("{path} reads nothing past --"))
            .because("it only holds commands, and none was named before it")
            .try_this(format!("{path} --help"))),
        None if machine => Err(Failure::new(
            Exit::Usage,
            format!("{path} answers nothing typed bare"),
        )
        .because("it only holds commands, so it has no record to give")
        .try_this(format!("{path} --help"))),
        None => Ok(true),
    }
}

/// Takes `help` as the first word, as `eero help devices`, for `--help`
/// on what follows it, unless a subcommand is called help.
fn asked_for_help(help: &Help, context: &mut Context) {
    let first = context.args.iter().position(|arg| !arg.starts_with('-'));
    let own = help.subs.iter().any(|sub| sub.name == "help");
    if let Some(at) = first
        && context.args[at] == "help"
        && !own
    {
        context.args.remove(at);
        context.shared.help = true;
    }
}

/// JSON as serde wrote it, on a line of its own, with each character the
/// kit keeps from a terminal as its escape. A pipe gets the same, since
/// what reads a pipe may show it on a terminal, as an agent's harness
/// does.
fn json_line(out: &mut dyn Write, written: &str) -> io::Result<()> {
    writeln!(out, "{}", layout::json_escaped(written))
}

/// How a run ends that failed: the failure said on stderr in the answer's
/// form, marked for the journal where stderr is the journal's.
fn failed(context: &Context, environment: &Environment, failure: &Failure) -> Ending {
    let verbose = context.shared.verbose;
    // A failure said already was said in words for people; a reader of
    // JSON still gets its object, the only form it reads. Its words can
    // be from outside and stderr a terminal, so what the kit keeps from
    // one is written as its escape.
    let said = if context.shared.format.is_json() {
        let written = failure.json(verbose).to_string();
        format!("{}\n", layout::json_escaped(&written))
    } else if failure.said {
        String::new()
    } else {
        for_the_journal(
            failure.text(&context.err, context.err_room, verbose),
            environment,
        )
    };
    ended(context, (failure.exit, failure.passed), "failed", said)
}

/// How a run ends, with its exit and any stand-in's code, and a stream's
/// `end` line under `jsonl`.
fn ended(
    context: &Context,
    (exit, passed): (Exit, Option<u8>),
    outcome: &str,
    stderr: String,
) -> Ending {
    let ending = Ending {
        exit,
        stdout: String::new(),
        stderr,
        passed,
    };
    let stdout = if context.shared.format == Format::Jsonl {
        format!(
            "{}\n",
            json!({"type": "end", "outcome": outcome, "exit": ending.code()})
        )
    } else {
        String::new()
    };
    Ending { stdout, ..ending }
}

/// A failure's text as the journal reads an error, where stderr is the
/// journal's: each line opens with `<3>`, sd-daemon(3)'s mark for one, so
/// `journalctl -p err` finds a daemon's failures. Elsewhere it's as it was.
fn for_the_journal(said: String, environment: &Environment) -> String {
    if !environment.journal {
        return said;
    }
    said.lines().fold(String::new(), |mut marked, line| {
        let _ = writeln!(marked, "<3>{line}");
        marked
    })
}

/// How a run ends whose line couldn't be read, and so neither could its
/// form: the failure is said as text, marked for the journal where stderr
/// is the journal's.
fn unread(environment: &Environment, failure: &Failure) -> Ending {
    let pen = Pen::new(
        Ink::decide(environment.stderr, Colour::Auto, environment),
        None,
    );
    Ending {
        exit: failure.exit,
        passed: failure.passed,
        stdout: String::new(),
        stderr: for_the_journal(
            failure.text(&pen, Room::of_stderr(environment), false),
            environment,
        ),
    }
}

/// As `run`, over the arguments as the system gives them. An argument
/// that isn't UTF-8 is refused as asked wrongly, where reading it as
/// `String`s would panic before the body could say anything.
pub fn run_os(
    help: &Help,
    version: &str,
    environment: &Environment,
    args: Vec<OsString>,
    body: impl FnOnce(&Context) -> Result<(), Failure>,
) -> Ending {
    match texts(args, !help.keeps_any_unsaid()) {
        Ok(args) => run(help, version, environment, args, body),
        Err(failure) => unread(environment, &failure),
    }
}

/// The arguments as text, or the failure of one that isn't, saying it
/// only where `says` is set.
fn texts(args: Vec<OsString>, says: bool) -> Result<Vec<String>, Failure> {
    args.into_iter()
        .map(OsString::into_string)
        .collect::<Result<_, _>>()
        .map_err(|word| {
            let failure = Failure::new(Exit::Usage, "an argument isn't UTF-8 text");
            if says {
                failure.because(format!("{} can't be read as text", word.to_string_lossy()))
            } else {
                failure.because("it isn't said here, since it may be private")
            }
        })
}

thread_local! {
    /// Whether this thread is in a body `caught` runs, and what its panic
    /// said once it has.
    static CATCHING: Cell<bool> = const { Cell::new(false) };
    static SAID: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The body's outcome, a panic in it a bug whose words are the panic's.
/// The panic hook is the whole process's, so it's set once and keeps the
/// words only of a thread in a body, handing every other panic to the
/// hook it found: swapped in and out around each body, two at once on
/// two threads would put back each other's.
fn caught<T>(body: impl FnOnce() -> Result<T, Failure>) -> Result<T, Failure> {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = panic::take_hook();
        // The panic is said as a failure, so the default hook's lines,
        // which would break stderr's JSON, are kept back.
        panic::set_hook(Box::new(move |info| {
            if !CATCHING.get() {
                return before(info);
            }
            let words = info
                .payload()
                .downcast_ref::<&str>()
                .map(|words| (*words).to_owned())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_default();
            let place = info
                .location()
                .map(|place| format!(" at {}:{}", place.file(), place.line()))
                .unwrap_or_default();
            SAID.set(Some(format!("{words}{place}")));
        }));
    });
    SAID.set(None);
    CATCHING.set(true);
    let outcome = panic::catch_unwind(AssertUnwindSafe(body));
    CATCHING.set(false);
    outcome.unwrap_or_else(|_| {
        let why = SAID.take().unwrap_or_default();
        Err(Failure::new(Exit::Bug, "it broke where it shouldn't have").because(why))
    })
}

/// A command's whole run: the shared flags taken from this process's
/// arguments, help and version answered, its body run, and how it ended
/// written out and exited with.
pub fn main(
    help: &Help,
    version: &str,
    body: impl FnOnce(&Context) -> Result<(), Failure>,
) -> ExitCode {
    main_on(help, version, std::env::args_os().skip(1).collect(), body)
}

/// As `main`, over `args` rather than this process's own, for a command
/// that has already read where its line goes and put it as the kit is to
/// read it, as omni does with a word cut short, spelt whole.
pub fn main_on(
    help: &Help,
    version: &str,
    args: Vec<OsString>,
    body: impl FnOnce(&Context) -> Result<(), Failure>,
) -> ExitCode {
    ends(&run_os(help, version, &Environment::here(), args, body))
}

/// A question's whole run, as `main` is a command's: yes exits 0 and no
/// exits 1, saying nothing, as `test` and `grep -q` do.
pub fn ask(
    help: &Help,
    version: &str,
    body: impl FnOnce(&Context) -> Result<bool, Failure>,
) -> ExitCode {
    let environment = Environment::here();
    let ending = match texts(
        std::env::args_os().skip(1).collect(),
        !help.keeps_any_unsaid(),
    ) {
        Ok(args) => run_question(help, version, &environment, args, body),
        Err(failure) => unread(&environment, &failure),
    };
    ends(&ending)
}

/// How a run ended, written out and exited with.
fn ends(ending: &Ending) -> ExitCode {
    // Nothing is left to say if a stream has closed, as it has when a
    // pipe's reader stops early.
    let _ = io::stdout().lock().write_all(ending.stdout.as_bytes());
    let _ = io::stderr().lock().write_all(ending.stderr.as_bytes());
    ExitCode::from(ending.code())
}

#[cfg(test)]
mod tests;
