//! The command line, in the terminal kit's shape (docs/commands.md).
//! Everything but `run` and `serve` reads the history the daemon keeps, so
//! it answers while the daemon runs, and while it doesn't. A bare run is
//! the week at a glance, the read asked most.

use crate::config::Config;
use crate::findings::Unmarked;
use crate::go::Unbrought;
use crate::history::History;
use crate::picture::Picture;
use crate::report::{self, Cut, Period, Report};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_kit::{Context, Exit, Failure, Format, Help, flags};

/// What follows the week at a glance, for a person, to say what else to ask.
const MORE: &str = "Ask for more: spend-watch report last week by quest; report today by model; \
                    report waste; report caps; report outliers; report forecast.";

/// The periods a report covers, in its own words.
const PERIODS: [&str; 7] = [
    "today",
    "yesterday",
    "this week",
    "last week",
    "this month",
    "last month",
    "30 days",
];

/// The ways a report is cut.
const CUTS: [&str; 10] = [
    "quest", "model", "agent", "repo", "session", "tool", "day", "source", "budget", "machine",
];

/// Its own flags, beside the kit's.
const OPTIONS: [&str; 3] = ["--config", "--session", "--wait"];

mod failures;
mod help;
use failures::{broke, held, running, stopped, unread, wrote};
pub use help::help;

/// The config the home module renders, found the way the module puts it.
fn default_config(context: &Context) -> PathBuf {
    let base = context
        .environment
        .var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            context
                .environment
                .var("HOME")
                .map(|home| PathBuf::from(home).join(".config"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("spend-watch/config.json")
}

/// What's left of the command line once the kit's flags and its own are
/// taken: the config, a session to name, whether to wait out a whole
/// read, and the words.
struct Asked {
    config: PathBuf,
    session: Option<String>,
    wait: bool,
    words: Vec<String>,
}

fn asked(context: &Context) -> Result<Asked, Failure> {
    let mut config = default_config(context);
    let mut session = None;
    let mut wait = false;
    let mut words = Vec::new();
    let mut args = context.args.iter();
    while let Some(arg) = args.next() {
        let (flag, attached) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_owned())),
            _ => (arg.as_str(), None),
        };
        let mut value = |wants: &str| {
            attached
                .clone()
                .or_else(|| args.next().cloned())
                .ok_or_else(|| {
                    Failure::new(Exit::Usage, format!("{flag} needs a value"))
                        .because(format!("it takes {wants}"))
                })
        };
        match flag {
            "--config" => config = PathBuf::from(value("a file")?),
            "--session" => session = Some(value("a session's id")?),
            "--wait" => wait = true,
            // The kit reads these itself to say a failure in full.
            "--verbose" | "-v" => {}
            _ if flag.starts_with('-') && flag.len() > 1 => {
                return Err(flags::unknown("option", flag, &OPTIONS));
            }
            _ => words.push(arg.clone()),
        }
    }
    Ok(Asked {
        config,
        session,
        wait,
        words,
    })
}

/// The command's body.
pub fn act(context: &Context, help: &Help) -> Result<(), Failure> {
    let Asked {
        config: path,
        session,
        wait,
        words,
    } = asked(context)?;
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    if session.is_some() && words.first() != Some(&"budgets") {
        return Err(Failure::new(Exit::Usage, "--session is for budgets alone")
            .try_this("spend-watch budgets --session <id>"));
    }
    if wait
        && !matches!(
            words.as_slice(),
            [] | ["report", ..] | ["sessions" | "session"]
        )
    {
        return Err(Failure::new(Exit::Usage, "--wait is for reports alone")
            .try_this("spend-watch report today by budget --wait"));
    }
    match words.as_slice() {
        [] => report_command(context, &config(&path)?, &[], wait),
        ["report", rest @ ..] => report_command(context, &config(&path)?, rest, wait),
        ["budgets"] => budgets(context, &config(&path)?, session.as_deref()),
        ["findings"] => findings(context, &config(&path)?),
        // The old order first, which notices written before still say.
        ["findings", "expect", key] | ["findings", key, "expect"] => {
            expect(context, &config(&path)?, key)
        }
        ["findings", key] => finding(context, &config(&path)?, key),
        ["backtest"] => {
            let config = config(&path)?;
            let (history, picture) = picture(context, &config)?;
            let replayed =
                crate::backtest::backtest(&history, &picture, &config).map_err(unread)?;
            give_report(context, "spend-watch.backtest/1", &replayed, false)
        }
        ["tokens", "replay", from, to] => replay(context, &config(&path)?, from, to),
        ["refresh"] => refresh(context, &config(&path)?),
        ["sessions" | "session"] => {
            report_command(context, &config(&path)?, &["by", "session"], wait)
        }
        ["sessions" | "session", id] => session_spend(context, &config(&path)?, id),
        ["sessions" | "session", session, "go"] | ["go", session] => {
            go(context, &config(&path)?, session)
        }
        ["contract", "check", file] => contract(context, file),
        ["check-config", file] => check_config(context, file),
        ["show"] => show(context, &config(&path)?, false),
        ["show", "collection"] => show(context, &config(&path)?, true),
        ["import"] => import(context, &config(&path)?),
        ["run"] => {
            let config = config(&path)?;
            running(&config)?;
            crate::daemon::run(&config).map_err(stopped)
        }
        ["serve"] => crate::daemon::serve(&config(&path)?).map_err(broke),
        [word, ..] if help.command_names().contains(word) => Err(Failure::new(
            Exit::Usage,
            format!("{word} wasn't asked rightly"),
        )
        .try_this(format!("spend-watch {word} --help"))),
        [word, ..] => Err(flags::unknown("command", word, &help.command_names())),
    }
}

/// The config, read: missing and unreadable are each their own exit.
fn config(path: &Path) -> Result<Config, Failure> {
    if !path.exists() {
        return Err(
            Failure::new(Exit::NotFound, format!("no config at {}", path.display()))
                .because("the home module puts it there; --config <file> names another"),
        );
    }
    Config::read(path)
        .map_err(|why| Failure::new(Exit::Config, "the config can't be read").because(why))
}

/// The history, to be read. One of an older shape is brought up to date
/// as it opens, which on a large history holds it for minutes. The daemon
/// does that as it starts, so beside it a reader is told to try again
/// rather than wait out the lock and call the history unreadable, or move
/// the history itself from under the daemon; with no daemon, the reader
/// moves it, holding the lock so none starts meanwhile, and says so as a
/// wait, since minutes of silence read as a hang, and a reader stopped
/// partway leaves the history as it was, for the next one to start again.
fn readable(context: &Context, config: &Config) -> Result<History, Failure> {
    let path = config.history();
    let Some(shape) = History::older(&path) else {
        return History::open(&path).map_err(unread);
    };
    let _lock = moving(config, shape)?;
    moved(context, &path, shape)
}

/// The history at `path`, of an older `shape`, opened under the lock and
/// so brought up to date, saying the move as it goes.
fn moved(context: &Context, path: &Path, shape: i64) -> Result<History, Failure> {
    let to = crate::history::SCHEMA;
    // Said on stderr whatever the answer's form but the JSON ones, where
    // stderr carries the error as JSON, which words ahead of it would stop
    // parsing. A wait stderr can't take leaves the move to go on unsaid.
    let wait = (!context.shared.format.is_json())
        .then(|| {
            context.wait(&format!(
                "bringing the history from shape {shape} to {to}, a few minutes on a large one"
            ))
        })
        .and_then(Result::ok);
    let opened = History::open(path).map_err(unread);
    if let Some(wait) = wait {
        // Said as it ends; a stderr gone meanwhile leaves the answer to
        // stand on its own.
        let _ = match &opened {
            Ok(_) => wait.done(&format!("the history is in shape {to}")),
            Err(_) => wait.failed("the history stays as it was"),
        };
    }
    opened
}

/// The lock to move a history of an older shape under.
fn moving(config: &Config, shape: i64) -> Result<std::fs::File, Failure> {
    let to = crate::history::SCHEMA;
    crate::daemon::lock(&config.state).map_err(|why| {
        Failure::new(
            Exit::TryAgain,
            "spend-watch is bringing the history up to date",
        )
        .because(format!(
            "it's moving the history from shape {shape} to {to}, which takes a few \
                 minutes on a large one, so try again then, and {why}"
        ))
        // Whatever holds the lock may not be moving it: an older
        // daemon still running, or one whose step fails and restarts.
        .try_this("systemctl --user status spend-watch")
    })
}

/// Facts as an answer under their schema.
fn answer(context: &Context, schema: &str, facts: impl serde::Serialize) -> Result<(), Failure> {
    let mut value = serde_json::to_value(facts).map_err(|error| {
        Failure::new(Exit::Bug, "the answer couldn't be put as JSON").because(error.to_string())
    })?;
    if let Some(fields) = value.as_object_mut() {
        fields.insert("schema".into(), schema.into());
    }
    wrote(context.answer(&value))
}

/// A form of spend-watch's own asked of a command that has none.
fn no_own_form(context: &Context, command: &str) -> Result<(), Failure> {
    match context.format() {
        Format::Own(form) => Err(Failure::new(
            Exit::Usage,
            format!("{command} has no {form} form"),
        )
        .because("only report and backtest are tables")
        .try_this(format!("spend-watch {command} --json"))),
        _ => Ok(()),
    }
}

fn picture(context: &Context, config: &Config) -> Result<(History, Picture), Failure> {
    let history = readable(context, config)?;
    let picture = Picture::read(&history, config, crate::time::now()).map_err(unread)?;
    Ok((history, picture))
}

/// A report in the form asked: laid out for a person, a table of
/// spend-watch's own, or its facts.
fn give_report(
    context: &Context,
    schema: &str,
    report: &Report,
    glance: bool,
) -> Result<(), Failure> {
    match context.format() {
        Format::Json | Format::Jsonl => answer(context, schema, report),
        Format::Own(form) if form == "csv" => {
            wrote(context.say(&report::render(report, report::Format::Csv)))
        }
        Format::Own(_) => wrote(context.say(&report::render(report, report::Format::Markdown))),
        Format::Text => {
            let mut out = report::render_text_in(report, &context.out, context.room);
            if glance {
                out.push('\n');
                for line in terminal_kit::layout::paragraph(MORE, 0, context.room.for_prose()) {
                    let _ = writeln!(out, "{line}");
                }
            }
            wrote(context.say(&out))
        }
    }
}

/// The words of a report: a focus's, or a period cut one way.
enum Words {
    Focus(String),
    Cut(Period, Cut),
}

/// What a report's words ask for: a focus, or `<period> [by <cut>]`, or
/// `by <cut>` for this week.
fn report_words(rest: &[&str]) -> Result<Words, Failure> {
    let joined = rest.join(" ").to_lowercase();
    if FOCUSES.contains(&joined.as_str()) {
        return Ok(Words::Focus(joined));
    }
    let (period_words, cut_words) = match joined.split_once(" by ") {
        Some((period, cut)) => (period.trim().to_owned(), Some(cut.trim().to_owned())),
        None => match joined.strip_prefix("by ") {
            Some(cut) => (String::new(), Some(cut.trim().to_owned())),
            None => (joined.clone(), None),
        },
    };
    let period = if period_words.is_empty() {
        Period::ThisWeek
    } else {
        Period::parse(&period_words).ok_or_else(|| {
            Failure::new(Exit::Usage, format!("no period called {period_words}"))
                .because(format!("the periods are {}", flags::and(&PERIODS)))
                .try_this("spend-watch report last week")
        })?
    };
    let cut = match cut_words {
        Some(words) => Cut::parse(&words).ok_or_else(|| flags::unknown("cut", &words, &CUTS))?,
        None => Cut::Quest,
    };
    Ok(Words::Cut(period, cut))
}

/// The focused reports, by the word that asks for each; nothing asks for
/// the week at a glance.
const FOCUSES: [&str; 6] = ["waste", "caps", "quests", "outliers", "forecast", ""];

/// `report`: the week at a glance, one focus, or a period cut one way.
fn report_command(
    context: &Context,
    config: &Config,
    rest: &[&str],
    wait: bool,
) -> Result<(), Failure> {
    let joined = match report_words(rest)? {
        Words::Cut(period, cut) => return cut_command(context, config, period, cut, wait),
        Words::Focus(_) if wait => {
            return Err(
                Failure::new(Exit::Usage, "--wait is for a period cut one way alone")
                    .try_this("spend-watch report today by budget --wait"),
            );
        }
        Words::Focus(joined) => joined,
    };
    let (history, picture) = picture(context, config)?;
    let focused = match joined.as_str() {
        "waste" => Some(report::waste(&picture)),
        "caps" => Some(report::caps(&picture)),
        "quests" => Some(report::quests(&picture, Period::Days30)),
        "outliers" => Some(report::outliers(
            &picture,
            config.detectors.false_discovery,
            config.detectors.floor,
        )),
        "forecast" => Some(report::forecast(&picture)),
        "" => Some(report::summary(
            &picture,
            &crate::findings::standing(&history).map_err(unread)?,
        )),
        _ => None,
    };
    match focused {
        Some(report) => give_report(context, "spend-watch.report/1", &report, joined.is_empty()),
        None => Err(Failure::new(Exit::Bug, format!("no focus called {joined}"))),
    }
}

/// How long a period cut one way may take to read from the history
/// itself, when the watch can't tell it, before the command gives what
/// the watch last wrote instead. On a busy disk a whole read of a large
/// history ran past 170 seconds on 28 November, and nothing was said.
const READ_WITHIN: Duration = Duration::from_secs(4);

/// How long the watch is given to tell a tally over its socket.
const TOLD_WITHIN: Duration = Duration::from_millis(500);

/// A period cut one way: as the watch's last pass summed it, while one
/// answers and its pass is recent; else read from the history, within
/// `READ_WITHIN` unless asked to wait, and once that's past, what the
/// watch last wrote, said as cut off.
fn cut_command(
    context: &Context,
    config: &Config,
    period: Period,
    cut: Cut,
    wait: bool,
) -> Result<(), Failure> {
    let schema = "spend-watch.report/1";
    let id = format!("{}/{}", period.id(), cut.id());
    let now = crate::time::now();
    if let Some(report) = told_report(config, period, cut, now) {
        return give_report(context, schema, &report, false);
    }
    let whole = |context: &Context| {
        let history = readable(context, config)?;
        let picture = Picture::read_spend(&history, config, now).map_err(unread)?;
        let report = report::cut(&picture, period, cut, report::REPORTED);
        give_report(context, schema, &report, false)
    };
    if wait {
        return whole(context);
    }
    // Said on stderr but for the JSON forms, whose stderr carries the
    // error as JSON, as `moved` says its wait.
    let reading = (!context.shared.format.is_json())
        .then(|| context.wait("reading the history"))
        .and_then(Result::ok);
    let (said, heard) = std::sync::mpsc::channel();
    let owned = config.clone();
    // Even learning the history's shape opens it, which a writer holding
    // it keeps waiting ten seconds, so that is timed with the read.
    std::thread::spawn(move || {
        if History::older(&owned.history()).is_some() {
            let _ = said.send(None);
            return;
        }
        let read = History::open(&owned.history())
            .and_then(|history| Picture::read_spend(&history, &owned, now))
            .map(|picture| report::cut(&picture, period, cut, report::REPORTED));
        let _ = said.send(Some(read));
    });
    match heard.recv_timeout(READ_WITHIN) {
        Ok(read) => {
            if let Some(reading) = reading {
                let _ = reading.done(if read.is_some() {
                    "read"
                } else {
                    "of an older shape"
                });
            }
            match read {
                Some(read) => give_report(context, schema, &read.map_err(unread)?, false),
                // A history of an older shape is brought up to date as it's
                // read, which takes minutes and says so as it goes, and is
                // left to finish.
                None => whole(context),
            }
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            if let Some(reading) = reading {
                let _ = reading.failed("cut off");
            }
            cut_off(context, config, &id, period, cut)
        }
        // The read ended without a word, as only a panic ends it, which
        // is a fault of ours and not the history being slow.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            if let Some(reading) = reading {
                let _ = reading.failed("stopped");
            }
            Err(Failure::new(
                Exit::Bug,
                "the read of the history stopped without an answer",
            ))
        }
    }
}

/// The report of `period` cut by `cut` as the watch's last pass summed
/// it, saying which pass, while the watch tells it (`told_tally`).
fn told_report(config: &Config, period: Period, cut: Cut, now: f64) -> Option<Report> {
    let zone = config.zone().ok()?;
    let tally = told_tally(config, &format!("{}/{}", period.id(), cut.id()), now)?;
    // A pass just before midnight, or a week's or a month's turn, summed
    // other days than the period's now, however recent it is.
    if (tally.from, tally.to) != period.days(&zone, now) {
        return None;
    }
    let mut report = tally.report(period, cut, report::REPORTED);
    report.notes.push(format!(
        "As the watch's pass at {} summed it.",
        zone.clock(tally.at, now)
    ));
    Some(report)
}

/// The tally the watch's last pass summed for the report `id`, while the
/// watch answers on its socket and that pass is within `WRITTEN_LASTS`.
fn told_tally(config: &Config, id: &str, now: f64) -> Option<report::Tally> {
    use std::io::{BufRead, Write};
    // With no runtime known, the socket would be a relative path: asked of
    // whatever stands in the folder the command was run from.
    let socket = config.runtime().ok()?.join("socket");
    let mut stream = std::os::unix::net::UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(TOLD_WITHIN)).ok()?;
    stream.set_write_timeout(Some(TOLD_WITHIN)).ok()?;
    let ask = json!({"id": 1, "ask": "tally", "report": id});
    writeln!(stream, "{ask}").ok()?;
    // Said in full, so the watch ends the connection once it's answered.
    stream.shutdown(std::net::Shutdown::Write).ok()?;
    let mut line = String::new();
    std::io::BufReader::new(&stream).read_line(&mut line).ok()?;
    let told: Value = serde_json::from_str(&line).ok()?;
    let tally: report::Tally = serde_json::from_value(told.get("tally")?.clone()).ok()?;
    (0.0..=WRITTEN_LASTS)
        .contains(&(now - tally.at))
        .then_some(tally)
}

/// What a report cut off before the history was read gives: the words the
/// watch last wrote for it, for a person, and a try-again saying so.
fn cut_off(
    context: &Context,
    config: &Config,
    id: &str,
    period: Period,
    cut: Cut,
) -> Result<(), Failure> {
    let asked = format!(
        "spend-watch report {} by {} --wait",
        period.words()[0],
        cut.id()
    );
    let failure = Failure::new(
        Exit::TryAgain,
        format!(
            "the history took longer than {} s to read",
            READ_WITHIN.as_secs()
        ),
    )
    .try_this(asked);
    match given_when_cut_off(&context.format(), config, id) {
        Some((words, at)) => {
            wrote(context.say(&words))?;
            let zone = config.zone().unwrap_or_else(|_| crate::time::Zone::utc());
            Err(failure.because(format!(
                "so this is what the watch last wrote, at {}",
                zone.clock(at, crate::time::now())
            )))
        }
        None if words_given(&context.format()) => {
            Err(failure.because("and the watch has written nothing to give instead"))
        }
        None => {
            Err(failure.because("and what the watch last wrote is given as text or markdown alone"))
        }
    }
}

/// Whether a report cut off gives the watch's words in `format`: the
/// watch writes them as markdown, which a JSON or CSV reader would take
/// for its own shape.
fn words_given(format: &Format) -> bool {
    match format {
        Format::Text => true,
        Format::Own(form) => form != "csv",
        Format::Json | Format::Jsonl => false,
    }
}

/// The words a report cut off gives in `format`, and when the watch
/// wrote them.
fn given_when_cut_off(format: &Format, config: &Config, id: &str) -> Option<(String, f64)> {
    words_given(format)
        .then(|| last_written(config, id))
        .flatten()
}

/// The words the watch last wrote for the report `id`, in
/// `collection.json`, and when it wrote them.
fn last_written(config: &Config, id: &str) -> Option<(String, f64)> {
    let path = config.runtime().ok()?.join("collection.json");
    let at = std::fs::metadata(&path)
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
    let words = written["reports"][id]["markdown"].as_str()?.to_owned();
    Some((words, at))
}

/// How old the daemon's last word on the budgets may be and still be how
/// they stand, while the daemon is still there: as long as it goes on
/// beating without a pass that worked. The word is stamped as a pass
/// starts, so it ages by two passes and the wait between, which a trust of
/// the idle wait alone ran past.
pub(crate) const WRITTEN_LASTS: f64 = crate::daemon::FAILING.as_secs_f64();

/// The budgets as the daemon's last pass wrote them, while that's recent
/// enough to be how they stand. Every pi session asks for them, all at once
/// after an update reloads them, so the daemon's answer spares each a pass
/// of its own over the whole history.
fn written_budgets(config: &Config, now: f64) -> Option<Value> {
    let text = std::fs::read_to_string(config.runtime().ok()?.join("budgets.json")).ok()?;
    let written: Value = serde_json::from_str(&text).ok()?;
    let at = crate::time::parse(written.get("at")?.as_str()?)?;
    let current = written.get("v")?.as_u64()? == u64::from(crate::standing::VERSION);
    // A daemon that stopped leaves its file behind, so the word is taken
    // only while one still listens, which a stopped one's socket refuses.
    let listening = std::os::unix::net::UnixStream::connect(config.socket()).is_ok();
    (current && listening && (0.0..=WRITTEN_LASTS).contains(&(now - at))).then_some(written)
}

/// `budgets`: how each budget stands, as JSON for the harness, or a line
/// each for a person. Without a session, the JSON is the daemon's last
/// pass's while it's recent.
fn budgets(context: &Context, config: &Config, session: Option<&str>) -> Result<(), Failure> {
    no_own_form(context, "budgets")?;
    let schema = "spend-watch.budgets/1";
    if session.is_none()
        && context.format().is_json()
        && let Some(written) = written_budgets(config, crate::time::now())
    {
        return answer(context, schema, written);
    }
    let (_, picture) = picture(context, config)?;
    let standing = crate::standing::standing(&picture, config, session);
    if context.format().is_json() {
        return answer(context, schema, &standing);
    }
    let total = &standing.total.periods["this month"];
    let mut out = format!("{} this month, {}.\n\n", total.shown, standing.total.words);
    // Writing to a String can't fail, so what `writeln!` returns is let go.
    for budget in &standing.budgets {
        let default = if budget.default { ", the default" } else { "" };
        _ = writeln!(out, "  {}{default}: {}", budget.label, budget.standing);
    }
    if let Some(session) = &standing.session {
        _ = writeln!(
            out,
            "\nSession {} draws on {}: {} in all.",
            session.id,
            session.budget.as_deref().unwrap_or("nothing yet"),
            session.spent.shown
        );
    }
    wrote(context.say(&out))
}

/// `findings`: every standing finding.
fn findings(context: &Context, config: &Config) -> Result<(), Failure> {
    no_own_form(context, "findings")?;
    let history = readable(context, config)?;
    let findings = crate::findings::standing(&history).map_err(unread)?;
    if context.format().is_json() {
        return answer(
            context,
            "spend-watch.findings/1",
            json!({"findings": findings}),
        );
    }
    if findings.is_empty() {
        return wrote(context.say("Nothing found.\n"));
    }
    let said = findings
        .iter()
        .map(|finding| said_finding(finding, context.room))
        .collect::<Vec<_>>()
        .join("\n");
    wrote(context.say(&said))
}

/// `findings <key>`: the standing finding whose key is it, or alone
/// starts so, as `findings` says each.
fn finding(context: &Context, config: &Config, key: &str) -> Result<(), Failure> {
    no_own_form(context, "findings")?;
    let history = readable(context, config)?;
    let standing = crate::findings::standing(&history).map_err(unread)?;
    let exact: Vec<_> = standing
        .iter()
        .filter(|finding| finding.key == key)
        .collect();
    let found = if exact.is_empty() {
        standing
            .iter()
            .filter(|finding| finding.key.starts_with(key))
            .collect()
    } else {
        exact
    };
    let [one] = found.as_slice() else {
        return Err(if found.is_empty() {
            Failure::new(Exit::NotFound, format!("no finding {key}"))
                .because("none standing has that key, or starts so")
                .try_this("spend-watch findings")
        } else {
            Failure::new(Exit::Usage, format!("{} findings start {key}", found.len()))
                .because("a key's start has to name one")
                .try_this("spend-watch findings")
        });
    };
    if context.format().is_json() {
        return answer(context, "spend-watch.finding/1", one);
    }
    wrote(context.say(&said_finding(one, context.room)))
}

/// One finding as a person reads it, in `findings` and `findings <key>`:
/// its title hung after its severity and its detail set two cells in,
/// each wrapped at whole words to the room, since a meter's title and a
/// burn's detail run past a narrow terminal.
fn said_finding(finding: &crate::findings::Finding, room: terminal_kit::layout::Room) -> String {
    let prose = room.for_prose();
    let lead = format!(
        "{}{}: ",
        finding.severity.name(),
        if finding.marked { ", expected" } else { "" },
    );
    let title =
        terminal_kit::layout::hung(&finding.title, terminal_kit::layout::width(&lead), prose);
    let detail = terminal_kit::layout::paragraph(&finding.detail, 2, prose).join("\n");
    format!("{lead}{title}\n{detail}\n  key {}\n", finding.key)
}

/// `sessions <id>`: all one session has spent, and the budget it draws
/// on, as `budgets --session` says it beside the budgets.
fn session_spend(context: &Context, config: &Config, id: &str) -> Result<(), Failure> {
    no_own_form(context, "sessions")?;
    let (_, picture) = picture(context, config)?;
    let standing = crate::standing::standing(&picture, config, Some(id));
    let Some(session) = standing.session.filter(|session| session.budget.is_some()) else {
        return Err(
            Failure::new(Exit::NotFound, format!("no session {id} has spent"))
                .because("a session is named by its whole id")
                .try_this("spend-watch sessions"),
        );
    };
    if context.format().is_json() {
        return answer(context, "spend-watch.session/1", &session);
    }
    wrote(context.say(&format!(
        "Session {} draws on {}: {} in all.\n",
        session.id,
        session.budget.as_deref().unwrap_or("nothing yet"),
        session.spent.shown
    )))
}

/// `findings <key> expect`: marks the finding whose key is it, or starts
/// so, expected.
fn expect(context: &Context, config: &Config, key: &str) -> Result<(), Failure> {
    no_own_form(context, "findings")?;
    let history = readable(context, config)?;
    let marked =
        crate::findings::mark(&history, key, crate::time::now()).map_err(
            |unmarked| match unmarked {
                Unmarked::Unheld(_) => Failure::new(Exit::NotFound, unmarked.to_string())
                    .try_this("spend-watch findings"),
                Unmarked::Several(..) => Failure::new(Exit::Usage, unmarked.to_string())
                    .because("a key's start has to name one")
                    .try_this("spend-watch findings"),
                Unmarked::Broke(why) => {
                    Failure::new(Exit::Failed, "the mark couldn't be kept").because(why)
                }
            },
        )?;
    // The shell shows it at the next pass; ask for one if the daemon runs.
    let _ = crate::daemon::ask(&config.socket(), "refresh");
    if context.format().is_json() {
        return answer(context, "spend-watch.expected/1", json!({"key": marked}));
    }
    wrote(context.say(&format!("{marked} is expected now.\n")))
}

/// `tokens replay <from> <to>`: when the tokens' warning would have said
/// what, every five minutes between two instants.
fn replay(context: &Context, config: &Config, from: &str, to: &str) -> Result<(), Failure> {
    no_own_form(context, "tokens")?;
    let read = |text: &str| {
        crate::time::parse(text).ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{text} isn't an instant"))
                .because("replay takes two RFC 3339 instants")
                .try_this("spend-watch tokens replay 2026-10-31T00:00:00Z 2026-10-31T12:00:00Z")
        })
    };
    let (from, to) = (read(from)?, read(to)?);
    let zone = config.zone().map_err(|why| {
        Failure::new(Exit::Config, "the config's zone can't be read").because(why)
    })?;
    let history = readable(context, config)?;
    let budgets = crate::budgets::Budgets::of(config);
    let changes = crate::tokens::replay(&history, &budgets, &zone, from, to).map_err(unread)?;
    if context.format().is_json() {
        let changes: Vec<Value> = changes
            .iter()
            .map(|said| {
                json!({
                    "at": crate::time::rfc3339(said.at),
                    "level": said.level,
                    "hint": said.hint,
                    "context": said.context,
                })
            })
            .collect();
        return answer(
            context,
            "spend-watch.tokens-replay/1",
            json!({"changes": changes}),
        );
    }
    let mut out = String::new();
    for said in &changes {
        let clock = zone.clock(said.at, to);
        // Writing to a String can't fail, so what `writeln!` returns is let go.
        _ = match (&said.level, &said.hint, &said.context) {
            (Some(level), Some(hint), Some(context)) => {
                let level = serde_json::to_value(level).unwrap_or_default();
                let level = level.as_str().unwrap_or_default();
                writeln!(out, "{clock} {level} {hint}: {context}")
            }
            _ => writeln!(out, "{clock} nothing to say"),
        };
    }
    wrote(context.say(&out))
}

/// `refresh`: asks the daemon for a pass now, and says what it answered.
fn refresh(context: &Context, config: &Config) -> Result<(), Failure> {
    no_own_form(context, "refresh")?;
    let said = crate::daemon::ask(&config.socket(), "refresh").map_err(|why| {
        Failure::new(Exit::Unavailable, "the daemon didn't answer")
            .because(why)
            .try_this("systemctl --user start spend-watch")
    })?;
    if context.format().is_json() {
        return answer(context, "spend-watch.refresh/1", json!({"answered": said}));
    }
    wrote(context.say(&format!("{said}\n")))
}

/// `sessions <session> go`: brings a session's terminal forward.
fn go(context: &Context, config: &Config, session: &str) -> Result<(), Failure> {
    no_own_form(context, "go")?;
    crate::go::go(&config.registry, session).map_err(|unbrought| match unbrought {
        Unbrought::Gone(why) => {
            Failure::new(Exit::NotFound, format!("no session {session}")).because(why)
        }
        Unbrought::Several(..) => Failure::new(Exit::Usage, unbrought.to_string())
            .because("an id's start has to name one"),
        Unbrought::Broke(why) => Failure::new(
            Exit::Failed,
            format!("session {session} couldn't be brought forward"),
        )
        .because(why),
    })?;
    if context.format().is_json() {
        return answer(context, "spend-watch.go/1", json!({"session": session}));
    }
    Ok(())
}

/// `contract check <file>`: every line of a feed's output against the
/// contract, saying which line fails and why.
fn contract(context: &Context, file: &str) -> Result<(), Failure> {
    no_own_form(context, "contract")?;
    let text = std::fs::read_to_string(file).map_err(|error| {
        let exit = if error.kind() == std::io::ErrorKind::NotFound {
            Exit::NotFound
        } else {
            Exit::Failed
        };
        Failure::new(exit, format!("{file} can't be read")).because(error.to_string())
    })?;
    let mut kinds: std::collections::BTreeMap<&'static str, usize> =
        std::collections::BTreeMap::new();
    let mut lines = 0;
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let record = crate::feed::parse(line).map_err(|error| {
            Failure::new(
                Exit::BadInput,
                format!("{file}:{} breaks the contract", number + 1),
            )
            .because(error)
        })?;
        let kind = match record {
            crate::feed::Record::Billed(_) => "billed",
            crate::feed::Record::Settled(_) => "settled",
            crate::feed::Record::Cap(_) => "cap",
            crate::feed::Record::Action(_) => "action",
            crate::feed::Record::Health(_) => "health",
            crate::feed::Record::Read(_) => "read",
            crate::feed::Record::Said(_) => "said",
        };
        *kinds.entry(kind).or_default() += 1;
        lines += 1;
    }
    if context.format().is_json() {
        return answer(
            context,
            "spend-watch.contract/1",
            json!({"file": file, "lines": lines, "kinds": kinds}),
        );
    }
    let counted: Vec<String> = kinds
        .iter()
        .map(|(kind, count)| format!("{count} {kind}"))
        .collect();
    wrote(context.say(&format!(
        "{file}: {lines} lines keep the contract ({}).\n",
        counted.join(", ")
    )))
}

/// `check-config <file>`: whether a config can run, the file asked of
/// being the input rather than spend-watch's own config.
fn check_config(context: &Context, file: &str) -> Result<(), Failure> {
    no_own_form(context, "check-config")?;
    let path = Path::new(file);
    if !path.exists() {
        return Err(Failure::new(Exit::NotFound, format!("no config at {file}")));
    }
    Config::read(path)
        .map_err(|why| Failure::new(Exit::BadInput, format!("{file} can't run")).because(why))?;
    if context.format().is_json() {
        return answer(context, "spend-watch.check-config/1", json!({"file": file}));
    }
    wrote(context.say(&format!("{file} can run.\n")))
}

/// `show` and `show collection`: the status or the collection the daemon
/// would write now, with how long each step took on standard error. Both
/// forms are the file's JSON, since that's what it shows.
fn show(context: &Context, config: &Config, collection: bool) -> Result<(), Failure> {
    no_own_form(context, "show")?;
    let history = readable(context, config)?;
    let now = crate::time::now();
    let began = std::time::Instant::now();
    let picture = Picture::read(&history, config, now).map_err(unread)?;
    let read = began.elapsed();
    let mut raised = crate::detect::all(&picture, &history, config).map_err(unread)?;
    crate::findings::sort(&mut raised);
    let detected = began.elapsed();
    let status = crate::status::status(&picture, &raised);
    let drawn = crate::collection::collection(&picture, &raised, config);
    let written = began.elapsed();
    // Each later reading of the clock is at least the one before it, so
    // the saturation never comes into it.
    eprintln!(
        "read {:.0} ms, detected {:.0} ms, drawn {:.0} ms",
        read.as_secs_f64() * 1000.0,
        detected.saturating_sub(read).as_secs_f64() * 1000.0,
        written.saturating_sub(detected).as_secs_f64() * 1000.0
    );
    let (schema, shown) = if collection {
        ("spend-watch.collection/1", serde_json::to_value(&drawn))
    } else {
        ("spend-watch.status/1", serde_json::to_value(&status))
    };
    let shown = shown.map_err(|error| {
        Failure::new(Exit::Bug, "what's shown couldn't be put as JSON").because(error.to_string())
    })?;
    if context.format().is_json() {
        return answer(context, schema, shown);
    }
    wrote(context.say(&format!("{shown:#}\n")))
}

/// `import`: reads everything new into the history while the daemon isn't
/// running, and says how much it holds.
fn import(context: &Context, config: &Config) -> Result<(), Failure> {
    no_own_form(context, "import")?;
    let _lock = held(config)?;
    let path = config.history();
    let history = match History::older(&path) {
        Some(shape) => moved(context, &path, shape)?,
        None => History::open(&path).map_err(unread)?,
    };
    let began = std::time::Instant::now();
    crate::daemon::harness(&history, config);
    crate::daemon::catch_up(&history, config).map_err(unread)?;
    let turns: i64 = history
        .db
        .query_row("SELECT COUNT(*) FROM turns", [], |row| row.get(0))
        .map_err(|error| unread(error.to_string()))?;
    let seconds = began.elapsed().as_secs_f64();
    if context.format().is_json() {
        return answer(
            context,
            "spend-watch.import/1",
            json!({"turns": turns, "read_seconds": seconds}),
        );
    }
    wrote(context.say(&format!("{turns} turns held, read in {seconds:.1} s.\n")))
}

#[cfg(test)]
mod tests;
