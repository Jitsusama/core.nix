//! How a daemon says one of mycelium's receptors: how an outside source
//! stands, in counts and, for a source mycelium keeps more of, its items,
//! to the realm's mycelium node, which draws it as a cell on the source's
//! outside network (mycelium's PROTOCOL.md, Receptors).
//!
//! Each daemon reading an outside source counts what it already holds and
//! hands the counts here, so the rules of what reaches mycelium are kept
//! once, for all of them:
//!
//! - Only fixed words and integers are this crate's arguments: the source
//!   and the state are words of its own, never text a source gave, and
//!   each count is held to the most mycelium takes, so a count past it is
//!   said as that rather than refused. A source mycelium keeps more of,
//!   as GitHub keeps the changes asking review, adds its own words after
//!   these (`say_with`). They are passed on as built, unchecked here, so
//!   its caller answers for what they hold and its tests prove it.
//! - mycelium is run by the absolute path the service names, its
//!   arguments given one by one and never through a shell, and is given
//!   [`LONGEST_SAY`] to answer, so a hung node stalls no daemon's round
//!   for longer than that and a quarter second for its last words.
//! - What mycelium writes to its error output is read on a thread of its
//!   own, so a full pipe never holds it, and waited for a quarter second
//!   at most once mycelium has exited or been stopped. A source's
//!   failure is logged with mycelium's words once, and again only when
//!   they or its exit change, so a node refusing every round for one
//!   reason doesn't fill the daemon's log with it.
//! - The realm is the service's, in `MYCELIUM_REALM`, of mycelium's own
//!   letters, never anything a source holds. With it or `MYCELIUM` unset,
//!   as on a machine in no realm, nothing is said.
//! - Whose source it is, where that matters, is declared by the machine
//!   (`Declared`) and compared with what the source itself says, so
//!   another account's counts are never said in the realm.
//! - Which owners' changes a receptor may name are declared by the
//!   machine for its realm (`Owners`), and a name is said only in the
//!   letters mycelium takes (`named`), so every receptor naming changes
//!   reads and words them alike.

use std::ffi::OsString;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStderr, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long mycelium is given to answer one receptor before it's stopped
/// and the receptor said as failing to be said. Saying one is a word to
/// the node's socket, answered in milliseconds, so a node that takes this
/// long is hung, and the daemon's own round, which waits on it, goes on.
pub const LONGEST_SAY: Duration = Duration::from_secs(10);

/// How often a running mycelium is looked at to see whether it answered.
const LOOKED_AT: Duration = Duration::from_millis(10);

/// The most of mycelium's error output a refusal keeps to log, enough for
/// any reason it gives; the rest is read and dropped.
const MOST_SAID: usize = 2048;

/// How long mycelium's words are waited for once it has exited or been
/// stopped: long enough for its output's end to be read.
const LAST_WORDS: Duration = Duration::from_millis(250);

/// The sources a receptor reads, as mycelium names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Slack,
    Mail,
    Calendar,
    Calls,
    Reviews,
    GitHub,
    Messages,
}

impl Source {
    /// The source's name, as mycelium takes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Slack => "slack",
            Self::Mail => "mail",
            Self::Calendar => "calendar",
            Self::Calls => "calls",
            Self::Reviews => "reviews",
            Self::GitHub => "github",
            Self::Messages => "messages",
        }
    }
}

/// How a receptor stands, in mycelium's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It read its source, and there's something to count.
    Reading,
    /// It read its source, and there's nothing.
    Quiet,
    /// Its source couldn't be read; the counts are what it last read.
    Failing,
    /// It no longer reads for the realm, its counts none.
    Off,
}

impl State {
    /// The state's word, as mycelium takes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Reading => "reading",
            Self::Quiet => "quiet",
            Self::Failing => "failing",
            Self::Off => "off",
        }
    }
}

/// What one receptor says: its source, how it stands, and its counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Told {
    pub source: Source,
    pub state: State,
    /// What came or comes within the hour.
    pub hour: u64,
    /// What's today's.
    pub today: u64,
    /// Of today's, what waits on Joel.
    pub addressed: u64,
}

impl Told {
    /// What `source` says as it stops reading for the realm: off, its
    /// counts none, so nothing of what it last read is said again.
    pub fn off(source: Source) -> Self {
        Self {
            source,
            state: State::Off,
            hour: 0,
            today: 0,
            addressed: 0,
        }
    }
}

/// Where receptors are said: mycelium, and the realm.
#[derive(Clone, Debug)]
pub struct Speaker {
    program: PathBuf,
    realm: String,
    within: Duration,
    /// Each source's last refusal, its exit and words, kept until it's
    /// next said, shared by this speaker's clones.
    refused: Arc<Mutex<Vec<(Source, String)>>>,
}

/// Two speakers are alike when they say the same way; what each last
/// logged is no part of that.
impl PartialEq for Speaker {
    fn eq(&self, other: &Self) -> bool {
        self.program == other.program && self.realm == other.realm && self.within == other.within
    }
}

impl Eq for Speaker {}

impl Speaker {
    /// The speaker the service names, if it names one: an absolute
    /// program and a realm of mycelium's letters.
    pub fn named(program: Option<OsString>, realm: Option<OsString>) -> Option<Self> {
        let program = PathBuf::from(program?);
        let realm = realm?.into_string().ok()?;
        let lettered = realm
            .bytes()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-');
        let sound = !realm.is_empty() && lettered && !realm.starts_with('-');
        (program.is_absolute() && sound).then_some(Self {
            program,
            realm,
            within: LONGEST_SAY,
            refused: Arc::default(),
        })
    }

    /// This speaker, giving mycelium `within` to answer rather than
    /// [`LONGEST_SAY`], as a test of a hung one needs.
    #[must_use]
    pub fn within(self, within: Duration) -> Self {
        Self { within, ..self }
    }

    /// The speaker the service's environment names, in `MYCELIUM` and
    /// `MYCELIUM_REALM`.
    pub fn from_env() -> Option<Self> {
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
        )
    }

    /// What mycelium is given for one receptor, the next said within
    /// `every`: fixed words, the realm the service named, and integers,
    /// each count held to the most mycelium takes.
    pub fn arguments(&self, told: Told, every: Duration, pid: u32) -> Vec<OsString> {
        let most = |count: u64| count.min(u64::from(u32::MAX)).to_string();
        let words = [
            "--realm".to_owned(),
            self.realm.clone(),
            "receptors".to_owned(),
            "say".to_owned(),
            told.source.word().to_owned(),
            "--state".to_owned(),
            told.state.word().to_owned(),
            "--hour".to_owned(),
            most(told.hour),
            "--today".to_owned(),
            most(told.today),
            "--addressed".to_owned(),
            most(told.addressed),
            "--every".to_owned(),
            every.as_secs().max(1).to_string(),
            "--pid".to_owned(),
            pid.to_string(),
        ];
        words.into_iter().map(OsString::from).collect()
    }

    /// Says how each receptor stands, the next said within `every`.
    ///
    /// # Errors
    ///
    /// When mycelium can't be run, or refuses what it's told, for any one
    /// of them; those after it aren't said.
    pub fn say(&self, told: &[Told], every: Duration, pid: u32) -> Result<(), String> {
        for &one in told {
            self.run(one.source, self.arguments(one, every, pid))?;
        }
        Ok(())
    }

    /// What mycelium is given for one receptor, as `arguments`, with `more`
    /// words after its own: those its source alone takes, which its caller
    /// builds.
    pub fn arguments_with(
        &self,
        told: Told,
        every: Duration,
        pid: u32,
        more: Vec<OsString>,
    ) -> Vec<OsString> {
        let mut arguments = self.arguments(told, every, pid);
        arguments.extend(more);
        arguments
    }

    /// Says how one receptor stands, as `say` does, given what
    /// `arguments_with` builds, so what a caller tests is what is said.
    ///
    /// # Errors
    ///
    /// As `say`.
    pub fn say_with(
        &self,
        told: Told,
        every: Duration,
        pid: u32,
        more: Vec<OsString>,
    ) -> Result<(), String> {
        self.run(told.source, self.arguments_with(told, every, pid, more))
    }

    /// Runs mycelium for `source` with `arguments`, as `heard_run` does,
    /// and logs mycelium's words where it gives any, as a warning.
    fn run(&self, source: Source, arguments: Vec<OsString>) -> Result<(), String> {
        self.run_logging(source, arguments, &mut std::io::stderr())
    }

    /// As `run`, logging to `log`, which lets a test read the line. A log
    /// that can't be written to loses the line, where `eprintln` would
    /// panic over it, and the say is said as it went. The daemon calling
    /// still logs its own lines with `eprintln`, the Err given back among
    /// them, so this alone keeps no daemon up once its stderr is gone.
    fn run_logging(
        &self,
        source: Source,
        arguments: Vec<OsString>,
        log: &mut dyn Write,
    ) -> Result<(), String> {
        let (said, words) = self.heard_run(source, arguments);
        if let Some(words) = words {
            let _ = writeln!(log, "{}", self.logged(source, &words));
        }
        said
    }

    /// The line `words` are logged as for `source`: a warning, as the
    /// journal reads `<4>`, naming mycelium's program and the source, so
    /// a refusal is found by either.
    fn logged(&self, source: Source, words: &str) -> String {
        format!(
            "<4>{} said, saying the {} receptor: {words}",
            self.program.display(),
            source.word()
        )
    }

    /// Runs mycelium for `source` with `arguments`, given one by one,
    /// never through a shell, and stops it if it hasn't answered within
    /// the speaker's time: how it answered, and mycelium's words to log.
    /// A refusal is said by mycelium's exit alone, which stays the same
    /// round to round, so a daemon logging each new reason logs a node
    /// refusing every round once. Its words are given by `answered`.
    fn heard_run(
        &self,
        source: Source,
        arguments: Vec<OsString>,
    ) -> (Result<(), String>, Option<String>) {
        let program = self.program.display();
        // Where no thread can read mycelium's words, they go where the
        // daemon's own do, as they did before, rather than to a pipe
        // nothing reads, whose closing would change how mycelium answers.
        let reader = reader();
        let errors = if reader.is_some() {
            Stdio::piped()
        } else {
            Stdio::inherit()
        };
        let spawned = Command::new(&self.program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(errors)
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(why) => return (Err(format!("running {program}: {why}")), None),
        };
        let said = reader.and_then(|(give, said)| {
            let output = child.stderr.take()?;
            give.send(output).ok().map(|()| said)
        });
        let deadline = Instant::now() + self.within;
        let (exit, failed) = match wait_until(&mut child, deadline) {
            Err(why) => return (Err(format!("waiting on {program}: {why}")), None),
            Ok(Some(status)) if status.success() => {
                self.answered(source, None);
                return (Ok(()), None);
            }
            Ok(Some(status)) => (status.to_string(), format!("{program} {status}")),
            Ok(None) => (
                "stopped".to_owned(),
                format!(
                    "{program} didn't answer within {} ms, so it was stopped",
                    self.within.as_millis()
                ),
            ),
        };
        let words = said.map(|said| heard(&said)).unwrap_or_default();
        (Err(failed), self.answered(source, Some((exit, words))))
    }

    /// Notes how mycelium answered for `source`, as none for a success or
    /// a failure's exit and words, and gives the words to log: a
    /// failure's, when they say anything and they or the exit differ from
    /// the source's last failure since it was last said. Words reworded
    /// each round are logged each round, as mycelium wrote them before.
    /// What's kept lasts as long as the speaker, so a daemon run afresh
    /// each round, as repos is, logs each round.
    fn answered(&self, source: Source, failure: Option<(String, String)>) -> Option<String> {
        // A thread that panicked holding it left only words, still sound.
        let mut refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        let last = refused.iter().position(|(said, _)| *said == source);
        let Some((exit, words)) = failure else {
            if let Some(last) = last {
                refused.swap_remove(last);
            }
            return None;
        };
        let now = format!("{exit}: {words}");
        match last {
            Some(last) if refused[last].1 == now => return None,
            Some(last) => refused[last].1 = now,
            None => refused.push((source, now)),
        }
        (!words.is_empty()).then_some(words)
    }

    /// Says each of `sources` off, its counts none.
    ///
    /// # Errors
    ///
    /// As `say`.
    pub fn say_off(&self, sources: &[Source], every: Duration, pid: u32) -> Result<(), String> {
        let off: Vec<Told> = sources.iter().copied().map(Told::off).collect();
        self.say(&off, every, pid)
    }
}

/// Waits on `child` until `deadline`, then stops it: its exit, or none
/// when it was stopped.
fn wait_until(child: &mut Child, deadline: Instant) -> std::io::Result<Option<ExitStatus>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            // Killing one already gone fails, and waiting reaps it either
            // way, so neither failure changes what's said. Only mycelium
            // itself is killed, not a group: its say starts no program of
            // its own, so this stops all of it.
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(LOOKED_AT);
    }
}

/// What a reader has kept of mycelium's error output as it reads it,
/// and word of the output's end.
struct Said {
    kept: Arc<Mutex<Vec<u8>>>,
    ended: Receiver<()>,
}

/// A thread of its own to read mycelium's error output, given it once
/// mycelium runs, so mycelium never waits on a full pipe: the first
/// [`MOST_SAID`] bytes are kept as they're read, so words written before
/// another program came to hold the output are there however long it
/// does, and the rest is read and dropped. Nothing waits on the thread,
/// so a program holding the output open holds only it, a thread and the
/// pipe for as long as it does. None where no thread can be made, which
/// is known before mycelium runs.
fn reader() -> Option<(Sender<ChildStderr>, Said)> {
    let (give, given) = mpsc::channel::<ChildStderr>();
    let (end, ended) = mpsc::channel();
    let kept = Arc::new(Mutex::new(Vec::new()));
    let keeping = Arc::clone(&kept);
    let reading = std::thread::Builder::new().name("mycelium's words".to_owned());
    let read = reading.spawn(move || {
        // Mycelium never having run, nothing is given and nothing's read.
        let Ok(mut output) = given.recv() else {
            return;
        };
        let mut read = [0; 512];
        loop {
            let length = match output.read(&mut read) {
                Ok(0) => break,
                Ok(length) => length,
                Err(why) if why.kind() == ErrorKind::Interrupted => continue,
                // A failed read ends the output; logging less is all it costs.
                Err(_) => break,
            };
            // A thread that panicked holding it left only bytes, still sound.
            let mut kept = keeping.lock().unwrap_or_else(PoisonError::into_inner);
            let room = MOST_SAID.saturating_sub(kept.len());
            kept.extend_from_slice(&read[..length.min(room)]);
        }
        // The say may have stopped waiting, which changes nothing here.
        let _ = end.send(());
    });
    read.is_ok().then_some((give, Said { kept, ended }))
}

/// What mycelium wrote to its error output, once it has exited or been
/// stopped, its end waited for no longer than [`LAST_WORDS`], as plain
/// words: a program that still holds the output open delays the say no
/// longer, and what was written before then is heard all the same.
fn heard(said: &Said) -> String {
    let _ = said.ended.recv_timeout(LAST_WORDS);
    let kept = said.kept.lock().unwrap_or_else(PoisonError::into_inner);
    plain(&kept)
}

/// `kept` as one line of words for a log, any bytes that aren't UTF-8
/// replaced, each run of white space, or of Hangul's fillers that draw
/// as a blank, one space, and every other control character, mark that
/// reorders text, interlinear annotation mark and code point Unicode
/// says to ignore dropped, so nothing mycelium writes can move a
/// terminal reading the log, disguise what it says, or start a line the
/// journal reads as a priority.
fn plain(kept: &[u8]) -> String {
    let blank = |letter: char| matches!(letter, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}');
    // With `blank`, Unicode's Default_Ignorable_Code_Point set, which
    // holds the marks that reorder text and every one a terminal may draw
    // as nothing; the fillers stay in `blank` alone, since dropping them
    // would join the words beside them. The interlinear annotation marks
    // are added, as a terminal shows them as nothing or a stray box.
    let hidden = |letter: char| {
        matches!(
            letter,
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{17b4}' | '\u{17b5}'
        ) || matches!(letter, '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}')
            || matches!(letter, '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
            || matches!(letter, '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{fff0}'..='\u{fffb}')
            || matches!(letter, '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}')
            || matches!(letter, '\u{e0000}'..='\u{e0fff}')
    };
    let words: String = String::from_utf8_lossy(kept)
        .chars()
        .map(|letter| if blank(letter) { ' ' } else { letter })
        .filter(|&letter| (!letter.is_control() || letter.is_whitespace()) && !hidden(letter))
        .collect();
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The longest login GitHub gives.
const LONGEST_LOGIN: usize = 39;

/// The longest owner or repository name mycelium takes.
pub const LONGEST_NAME: usize = 100;

/// The owners whose changes are a realm's, as the machine declares them,
/// so a receptor naming changes names only the realm's own and mycelium
/// can refuse any other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owners(Vec<String>);

impl Owners {
    /// The owners `declared` lists for `realm`, as `realm=owner,owner`
    /// separated by `;`, less any it lists for another realm too, so an
    /// owner both claim is named in neither. It's one word, since systemd
    /// splits an unquoted `Environment=` at whitespace, so a value holding
    /// any is part of one, a realm's owners perhaps lost, and holds nobody.
    pub fn of(declared: &str, realm: &str) -> Self {
        if declared.contains(char::is_whitespace) {
            return Self(Vec::new());
        }
        let listed: Vec<(&str, Vec<&str>)> = declared
            .split(';')
            .filter_map(|one| one.split_once('='))
            .map(|(realm, owners)| (realm, owners.split(',').filter(|o| !o.is_empty()).collect()))
            .collect();
        let elsewhere = |owner: &str| {
            listed.iter().any(|(other, owners)| {
                *other != realm && owners.iter().any(|o| o.eq_ignore_ascii_case(owner))
            })
        };
        Self(
            listed
                .iter()
                .filter(|(one, _)| *one == realm)
                .flat_map(|(_, owners)| owners.iter().copied())
                .filter(|owner| !elsewhere(owner))
                .map(str::to_owned)
                .collect(),
        )
    }

    /// Whether none is declared, which a receptor reads as undeclared,
    /// since with none it could name nothing.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether `owner` is one of these, ASCII case aside, as GitHub
    /// matches one.
    pub fn hold(&self, owner: &str) -> bool {
        self.0.iter().any(|one| one.eq_ignore_ascii_case(owner))
    }

    /// The words naming `items`, each `owner/name#N` or, from GitHub's
    /// receptor, `owner/name#N@login`, after a receptor's
    /// counts: the declared owners mycelium takes, and those the given
    /// items spell, each once as `--owner` in byte order, then each item
    /// as `--item` in the order given. The
    /// owners are named even with no item, so mycelium clears what it
    /// kept. A declared owner mycelium wouldn't take would make it refuse
    /// the counts too, so it's left out rather than said. The items are
    /// passed on as given, so the caller keeps only the realm's own and
    /// names mycelium takes, as `hold` and `named` tell.
    pub fn naming(&self, items: &[String]) -> Vec<OsString> {
        let mut owners: Vec<&str> = self
            .0
            .iter()
            .map(String::as_str)
            .filter(|owner| named(owner))
            .collect();
        owners.extend(
            items
                .iter()
                .filter_map(|item| item.split_once('/'))
                .map(|(owner, _)| owner),
        );
        owners.sort_unstable();
        owners.dedup();
        let owners = owners.into_iter().flat_map(|owner| ["--owner", owner]);
        let items = items.iter().flat_map(|item| ["--item", item.as_str()]);
        owners.chain(items).map(OsString::from).collect()
    }
}

/// Whether `word` is an owner or a repository name as mycelium takes one:
/// its letters, at most [`LONGEST_NAME`] of them and not dots alone. One
/// opening with a dash is refused too, since mycelium would read it as a
/// flag of its own and refuse the counts with it.
pub fn named(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= LONGEST_NAME
        && !word.starts_with('-')
        && word.bytes().any(|letter| letter != b'.')
        && word
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || b"-_.".contains(&letter))
}

/// Whose a source is, as the machine declares it for its realm: compared
/// with whom the source says it is, so a receptor says only the declared
/// one's counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared(String);

impl Declared {
    /// A declared mail address, if it is one: something before and after
    /// an `@`, and no space.
    pub fn address(declared: Option<OsString>) -> Option<Self> {
        let declared = declared?.into_string().ok()?;
        let sound = declared
            .split_once('@')
            .is_some_and(|(name, place)| !name.is_empty() && !place.is_empty())
            && !declared.contains(char::is_whitespace);
        sound.then_some(Self(declared))
    }

    /// A declared GitHub login, if it is one: GitHub's letters, digits and
    /// single hyphens, neither first nor last, at most 39 of them.
    pub fn login(declared: Option<OsString>) -> Option<Self> {
        let declared = declared?.into_string().ok()?;
        let lettered = declared
            .bytes()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == b'-');
        let sound = lettered
            && (1..=LONGEST_LOGIN).contains(&declared.len())
            && !declared.starts_with('-')
            && !declared.ends_with('-')
            && !declared.contains("--");
        sound.then_some(Self(declared))
    }

    /// Whether `said`, as the source gives it, is the one declared: the
    /// same, letter for letter, but for ASCII case, as mail and GitHub
    /// both take it.
    pub fn is(&self, said: &str) -> bool {
        said.eq_ignore_ascii_case(&self.0)
    }
}

#[cfg(test)]
mod tests;
