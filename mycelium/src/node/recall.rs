//! A recall: a search of what sessions wrote, asked of the reader a
//! machine's configuration names.
//!
//! The person's portal finds a word in what a session's person and
//! its model wrote in its log. The node reads no log. It hands the
//! ask to the machine's reader, a program of the harness's that the
//! node's configuration names by its words: the ask goes on its
//! input as one JSON object, and the one line it prints, ended well,
//! answers it. A machine given no reader answers each session it is
//! asked of as unread.
//!
//! An ask is bounded before a reader hears it ([`Ask::read`]), and
//! what a reader says is taken only in an answer's shape
//! ([`Ask::answered`]): the sessions asked of it, each once, their
//! lines one printable line each of the fields the shape names. A
//! session whose answer is out of that shape is unread, as is each
//! session of a reader that could not be run, ended badly, said no
//! answer, or had not both said one and ended in the time its ask
//! waits. An answer says why each session it leaves unread is so,
//! in a line of the node's own and never a reader's.
//!
//! The node keeps nothing of an ask or of its answer. Its log says
//! that a reader answered nothing and how it failed, and never a
//! word asked for, a session named or a line found.
//!
//! The end of a link asks a recall for the machine at its other
//! end ([`Shared::recall_for`]). Only the machine that made this
//! one is answered, as a start it relays is taken as the person's
//! and where the node reads for itself that it made this one,
//! and by this machine's reader alone: what a session wrote goes to
//! no machine beside this one, to no machine this one made, and from the
//! person's own machine to none. A few are read at once and the next is
//! refused, never held to wait.

use std::collections::HashSet;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

use super::Shared;
use super::secret_asks::Group;
use crate::store::Store;
use crate::wire::{RecallFor, Reply, Response};

/// The most sessions one ask names.
pub const SESSIONS_MOST: usize = 64;

/// The most words one session is searched for, those it must hold
/// all of and those it may hold any of together.
pub const WORDS_MOST: usize = 8;

/// The most characters of one word.
pub const WORD_LONGEST: usize = 64;

/// The most lines one ask may ask of a session, and how many it asks
/// where it says none.
pub const LINES_MOST: u64 = 20;

/// The most characters of one line found.
pub const LINE_LONGEST: usize = 400;

/// The longest an ask may wait for a machine's reader, in
/// milliseconds.
pub const WAITS_LONGEST: u64 = 30_000;

/// How long an ask that says no time waits, in milliseconds.
pub const WAITS_UNSAID: u64 = 10_000;

/// The most bytes of a session's id, or of the id of a log's entry.
pub const ID_LONGEST: usize = 96;

/// The most bytes of text one machine's answer holds, every line's
/// together: a session whose lines would pass it is cut there and
/// said to hold more, and each session after it is unread.
pub const TEXT_MOST: usize = 1024 * 1024;

/// How many recalls asked over links a node reads at once: its
/// maker asks one at a time, so more than these are no maker's
/// doing, and each runs a reader over every log it names.
pub(super) const AFAR_AT_ONCE: usize = 4;

/// What the node's plain answer says of a recall asked over a link,
/// which is answered before it.
pub(super) const ANSWERED_BY: &str = "a recall asked over a link is answered by `recall_for`";

/// What a node refuses a recall asked over a link by while it reads
/// [`AFAR_AT_ONCE`] of them: a line of its own, which the node that
/// asked may tell from any other.
pub(super) const AFAR_BUSY: &str = "four recalls asked over links are being read here already";

/// What a node refuses a recall by that a link's end asked it for
/// any machine but the one that made this one, and that any other
/// asker said in a link's words: a line of its own, which the node
/// that asked may tell from any other.
pub(super) const ONLY_ITS_MAKER: &str =
    "only the machine that made this one is answered what its sessions wrote";

/// The most bytes of the one line a reader says. An answer in shape
/// is shorter: 64 sessions of 20 lines of 400 characters, each
/// written as an escape of twelve bytes at the longest.
const SAID_LONGEST: usize = 8 * 1024 * 1024;

/// Whether `text` is one printable line: no control character and no
/// separator of lines or paragraphs.
fn one_line(text: &str) -> bool {
    !text
        .chars()
        .any(|one| one.is_control() || one == '\u{2028}' || one == '\u{2029}')
}

/// Whether `id` can name a session or a log's entry: letters, digits,
/// `-` and `_`, so it is no path. A reader is handed one on its
/// input alone, never as a word of its command.
pub(super) fn plain(id: &str) -> bool {
    let named = |one: u8| one.is_ascii_alphanumeric() || one == b'-' || one == b'_';
    !id.is_empty() && id.len() <= ID_LONGEST && id.bytes().all(named)
}

/// One session an ask names, and the words it is searched for.
struct Sought {
    /// The session's id.
    id: String,
    /// The words a line found holds every one of.
    all: Vec<String>,
    /// The words a line found holds one of.
    any: Vec<String>,
}

impl Sought {
    /// The `nth` session an ask names, counted from one, as `said`.
    fn read(nth: usize, said: &Value) -> Result<Self, String> {
        let id = (said.get("id").and_then(Value::as_str))
            .filter(|id| plain(id))
            .ok_or_else(|| {
                format!(
                    "a recall's session {nth} goes by no id: one is letters, digits, `-` and \
                     `_`, {ID_LONGEST} at most"
                )
            })?;
        let words = |field: &str| match said.get(field) {
            None => Ok(Vec::new()),
            Some(list) => (list.as_array())
                .and_then(|list| {
                    let words = list.iter().map(|word| word.as_str().map(str::to_owned));
                    words.collect::<Option<Vec<String>>>()
                })
                .ok_or_else(|| format!("a recall's `{field}` for {id} isn't a list of words")),
        };
        let (all, any) = (words("all")?, words("any")?);
        match all.len() + any.len() {
            0 => return Err(format!("a recall names no word to find in {id}")),
            count if count > WORDS_MOST => {
                return Err(format!(
                    "a recall names {count} words to find in {id}, and a session may be asked \
                     {WORDS_MOST}"
                ));
            }
            _ => {}
        }
        for word in all.iter().chain(&any) {
            if word.is_empty() {
                return Err(format!("a recall's word for {id} is empty"));
            }
            if !one_line(word) {
                return Err(format!("a recall's word for {id} isn't one printable line"));
            }
            if word.chars().count() > WORD_LONGEST {
                return Err(format!(
                    "a recall's word for {id} is longer than {WORD_LONGEST} characters"
                ));
            }
        }
        let id = id.to_owned();
        Ok(Self { id, all, any })
    }
}

/// Why an answer leaves a session unread, said beside its id as
/// `unread_why`: one of these fixed lines, 96 characters at most,
/// and never a word a reader or an asker wrote. The first that
/// holds of a session, in this order, is the one said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unread {
    /// The record shows it on another machine, so this machine's
    /// reader was not asked of it.
    Elsewhere,
    /// This machine's configuration names no reader.
    NoReader,
    /// Its reader had not both answered and ended as the ask's wait
    /// ran out, and was ended.
    Late,
    /// Its reader couldn't be started, ended badly or said no
    /// answer; the log says which.
    Failed,
    /// Its reader answered, and nothing of this session.
    LeftOut,
    /// Its reader answered it out of an answer's shape.
    Misshapen,
    /// The answer held a mebibyte of text before it.
    Past,
}

impl Unread {
    /// The line an answer says for it.
    const fn said(self) -> &'static str {
        match self {
            Self::Elsewhere => "not on this machine",
            Self::NoReader => "no reader here",
            Self::Late => "not in time",
            Self::Failed => "its reader answered nothing",
            Self::LeftOut => "left out by its reader",
            Self::Misshapen => "its answer was out of shape",
            Self::Past => "past a mebibyte of text",
        }
    }
}

/// A recall as the node read it, within what one ask may hold.
pub(super) struct Ask {
    /// The sessions it names, each once, in the order asked.
    sessions: Vec<Sought>,
    /// The most lines it asks of each.
    most: u64,
    /// How long it waits for one machine's reader, in milliseconds.
    within: u64,
}

impl Ask {
    /// The recall `said` asks.
    ///
    /// # Errors
    ///
    /// When it names no session, more than [`SESSIONS_MOST`] or one
    /// twice; a session by no plain id, with no word, with more than
    /// [`WORDS_MOST`] or with one that is empty, no printable line
    /// or longer than [`WORD_LONGEST`] characters; or lines or a
    /// time past what one ask may ask, saying which.
    pub(super) fn read(said: &Value) -> Result<Self, String> {
        let named = said.get("sessions").and_then(Value::as_array);
        let named = named.filter(|named| !named.is_empty());
        let named = named.ok_or("a recall names no session")?;
        if named.len() > SESSIONS_MOST {
            return Err(format!(
                "a recall names {} sessions, and one ask may name {SESSIONS_MOST}",
                named.len()
            ));
        }
        let mut sessions: Vec<Sought> = Vec::new();
        for (nth, session) in named.iter().enumerate() {
            let one = Sought::read(nth + 1, session)?;
            if sessions.iter().any(|other| other.id == one.id) {
                return Err(format!("a recall names {} twice", one.id));
            }
            sessions.push(one);
        }
        let number = |field: &str, unsaid: u64, most: u64| match said.get(field) {
            None => Ok(unsaid),
            Some(given) => (given.as_u64())
                .filter(|given| (1..=most).contains(given))
                .ok_or(given),
        };
        let most = number("most", LINES_MOST, LINES_MOST).map_err(|given| {
            format!("a recall asks for {given} lines a session, and may ask for 1 to {LINES_MOST}")
        })?;
        let within = number("within", WAITS_UNSAID, WAITS_LONGEST).map_err(|given| {
            format!("a recall waits {given} milliseconds, and may wait 1 to {WAITS_LONGEST}")
        })?;
        Ok(Self {
            sessions,
            most,
            within,
        })
    }

    /// The ask a reader is handed for the sessions `asked` lets by:
    /// what the node read, never what its asker wrote; none where it
    /// lets none by.
    fn handed(&self, asked: impl Fn(&str) -> bool) -> Option<Value> {
        let sessions: Vec<Value> = (self.sessions.iter())
            .filter(|one| asked(&one.id))
            .map(|one| json!({"id": one.id, "all": one.all, "any": one.any}))
            .collect();
        (!sessions.is_empty()).then(|| {
            json!({"ask": "recall", "sessions": sessions, "most": self.most,
                   "within": self.within})
        })
    }

    /// The answer to this ask, where a reader `said` what it did, or
    /// why it said nothing, of the sessions `asked` lets by: each of
    /// those it answered in shape ([`shaped`]), as it first answered
    /// it, in the order asked, until the text of their lines would
    /// pass [`TEXT_MOST`]; and as unread every other session the ask
    /// names, each with why ([`Unread`]).
    fn answered(
        &self,
        said: Result<&Value, Unread>,
        asked: impl Fn(&str) -> bool,
    ) -> Map<String, Value> {
        let said = said.map(|said| said.get("recalled").and_then(Value::as_array));
        // What the reader said of one session, in shape.
        let of = |id: &str| {
            if !asked(id) {
                return Err(Unread::Elsewhere);
            }
            let named = |one: &&Value| one.get("id").and_then(Value::as_str) == Some(id);
            let entry = said?.and_then(|said| said.iter().find(named));
            let entry = entry.ok_or(Unread::LeftOut)?;
            shaped(entry, self.most).ok_or(Unread::Misshapen)
        };
        let (mut recalled, mut unread) = (Vec::new(), Vec::new());
        let mut why = Map::new();
        let mut left = Some(TEXT_MOST);
        for one in &self.sessions {
            let found = of(&one.id).and_then(|found| Ok((found, left.ok_or(Unread::Past)?)));
            let ((lines, older), room) = match found {
                Ok(found) => found,
                Err(unsaid) => {
                    unread.push(Value::from(one.id.clone()));
                    why.insert(one.id.clone(), Value::from(unsaid.said()));
                    continue;
                }
            };
            let mut kept = Vec::new();
            let mut room = room;
            let whole = lines.len();
            for (line, text) in lines {
                if text > room {
                    break;
                }
                room -= text;
                kept.push(line);
            }
            let cut = kept.len() < whole;
            let older = if cut { json!("more") } else { older };
            left = (!cut).then_some(room);
            recalled.push(json!({"id": one.id, "lines": kept, "older": older}));
        }
        Map::from_iter([
            ("recalled".to_owned(), Value::from(recalled)),
            ("unread".to_owned(), Value::from(unread)),
            ("unread_why".to_owned(), Value::Object(why)),
        ])
    }
}

/// One session's answer as a reader said it in `entry`, where it is
/// in shape: at most `most` lines, each in shape ([`line`]) and with
/// the bytes of its text, and how many older lines hold the words,
/// a count or the word `more`.
fn shaped(entry: &Value, most: u64) -> Option<(Vec<(Value, usize)>, Value)> {
    let lines = entry.get("lines")?.as_array()?;
    if u64::try_from(lines.len()).is_ok_and(|lines| lines > most) {
        return None;
    }
    let counted = |older: &&Value| older.is_u64() || older.as_str() == Some("more");
    let older = entry.get("older").filter(counted)?;
    let lines = lines.iter().map(line).collect::<Option<Vec<_>>>()?;
    Some((lines, older.clone()))
}

/// One line found as a reader `said` it, where it is in shape, with
/// the bytes of its text: the plain id of the log's entry it is in,
/// which line of the entry it is, whether the person or the model
/// wrote it, and its text, one printable line of [`LINE_LONGEST`]
/// characters at most. Only those four fields are kept.
fn line(said: &Value) -> Option<(Value, usize)> {
    let entry = said.get("entry")?.as_str().filter(|entry| plain(entry))?;
    let nth = said.get("nth")?.as_u64()?;
    let who = said.get("who")?.as_str()?;
    let text = said.get("text")?.as_str()?;
    let fits = one_line(text) && text.chars().count() <= LINE_LONGEST;
    (fits && ["person", "model"].contains(&who)).then(|| {
        let line = json!({"entry": entry, "nth": nth, "who": who, "text": text});
        (line, text.len())
    })
}

/// The answer to `ask` of this machine, whose reader is run by
/// `words`, none where its configuration names none: what the reader
/// says of the sessions `asked` lets by, those this machine may hold
/// the log of, and every other as unread. A reader that answers
/// nothing is said in the log, with how it failed and no more.
pub(super) async fn answer(
    words: &[String],
    ask: &Ask,
    asked: impl Fn(&str) -> bool,
) -> Map<String, Value> {
    let said = match (words.split_first(), ask.handed(&asked)) {
        (Some(reader), Some(handed)) => {
            let within = Duration::from_millis(ask.within);
            run(reader, &handed, within).await.map_err(|(unread, why)| {
                said!("a recall's reader answered nothing: {why}");
                unread
            })
        }
        // An ask that lets no session by hands a reader nothing,
        // and each of its sessions is said to be elsewhere before
        // this is read.
        _ => Err(Unread::NoReader),
    };
    ask.answered(said.as_ref().map_err(|unread| *unread), asked)
}

/// The sessions of `sessions`, the record's, that it shows on
/// another machine than `here`: a recall of one is not this
/// machine's reader's to answer. The record keeps one machine for a
/// session, so one two machines say, as around a carry, is where it
/// was last said to be.
pub(super) fn elsewhere<'a>(
    sessions: impl Iterator<Item = &'a crate::record::Session>,
    here: &str,
) -> HashSet<String> {
    sessions
        .filter(|one| one.machine != here)
        .map(|one| one.id.clone())
        .collect()
}

/// Runs the reader, a program and its words, with `handed` on its
/// input, and gives the answer it says: the first line it prints,
/// where it then ends well. What it prints past that line is dropped
/// unread, its output open until it ends: closed at the first line,
/// a reader that printed more would end on a broken pipe or not, as
/// the two raced. It is killed, by its own id and with its process
/// group, once it has said its line and ended, its first line has
/// failed or `within` has passed, whichever is first: where it
/// ended saying no line and a process it started holds its output
/// open, its group is killed at `within`. A process it started that
/// left its group is not reached by that.
///
/// # Errors
///
/// When it can't be started, says no line or one past
/// [`SAID_LONGEST`], ends badly, says what is no JSON or no answer's
/// shape, or has not both answered and ended within `within`,
/// saying which and nothing of what it was asked or said: the last
/// as [`Unread::Late`], each other as [`Unread::Failed`].
async fn run(
    (program, rest): (&String, &[String]),
    handed: &Value,
    within: Duration,
) -> Result<Value, (Unread, String)> {
    let failed = |why: String| (Unread::Failed, why);
    let mut child = tokio::process::Command::new(program)
        .args(rest)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| failed(format!("{program} didn't start: {error}")))?;
    let group = Group::of(&child);
    let unopened = |which: &str| failed(format!("its {which} wasn't open"));
    let mut input = child.stdin.take().ok_or_else(|| unopened("input"))?;
    let output = child.stdout.take().ok_or_else(|| unopened("output"))?;
    let mut output = tokio::io::BufReader::new(output);
    let handed = format!("{handed}\n");
    let answered = AtomicBool::new(false);
    let saying = async {
        // Handed while its answer is read and what it prints past
        // its line is dropped, so a reader that says more than a
        // pipe holds before it has read its ask whole is not
        // waited on for that. One that reads none of its ask is
        // judged by what it says and how it ends: once its line
        // failed or it ended, the rest of its ask is handed no
        // more.
        let hand = async {
            let _ = input.write_all(handed.as_bytes()).await;
            drop(input);
        };
        let read = async {
            // Marked as its line comes, whether or not it took its
            // ask whole by then.
            let line = first_line(&mut output).await;
            answered.store(line.is_ok(), Ordering::Relaxed);
            let line = line?;
            let ended = {
                let mut dropped = tokio::io::sink();
                let rest = tokio::io::copy(&mut output, &mut dropped);
                tokio::pin!(rest);
                tokio::select! {
                    ended = child.wait() => ended,
                    _ = &mut rest => child.wait().await,
                }
            };
            let ended =
                ended.map_err(|error| format!("how {program} ended wasn't read: {error}"))?;
            if !ended.success() {
                return Err(format!("{program} ended as {ended}"));
            }
            let said = serde_json::from_str::<Value>(&line)
                .map_err(|_| format!("{program} said a line that is no JSON"))?;
            let shaped = said.get("recalled").is_some_and(Value::is_array);
            shaped
                .then_some(said)
                .ok_or_else(|| format!("{program} said a line in no answer's shape"))
        };
        tokio::pin!(hand, read);
        tokio::select! {
            biased;
            said = &mut read => said,
            () = &mut hand => read.await,
        }
    };
    let said = tokio::time::timeout(within, saying).await;
    let said = said.map_or_else(
        |_| {
            let how = if answered.load(Ordering::Relaxed) {
                "answered and had not ended"
            } else {
                "said nothing"
            };
            let why = format!("{program} {how} within {} milliseconds", within.as_millis());
            Err((Unread::Late, why))
        },
        |said| said.map_err(failed),
    );
    // By its own id too, so one that left its group is ended and the
    // wait below ends. Where it hasn't ended, its leader is unreaped
    // yet and keeps the group's id its own while the rest is killed;
    // where it has, the id was freed a moment ago.
    let _ = child.start_kill();
    drop(group);
    let _ = child.wait().await;
    said
}

/// The first line of `output`, which is left open past it.
async fn first_line(
    output: &mut tokio::io::BufReader<tokio::process::ChildStdout>,
) -> Result<String, String> {
    // Read as bytes and judged for its length first, so a line cut
    // part way into a letter is said as too long and not as no text.
    let mut line = Vec::new();
    let longest = u64::try_from(SAID_LONGEST).unwrap_or(u64::MAX) + 1;
    (output.take(longest))
        .read_until(b'\n', &mut line)
        .await
        .map_err(|error| format!("the reader's answer wasn't read: {error}"))?;
    if line.len() > SAID_LONGEST {
        return Err(format!("the reader's answer ran past {SAID_LONGEST} bytes"));
    }
    let line = String::from_utf8(line).map_err(|_| "the reader's answer is no text")?;
    if line.trim().is_empty() {
        return Err("the reader said nothing".to_owned());
    }
    Ok(line)
}

impl<S: Store> Shared<S> {
    /// Answers the recall `asked` holds, which the end of a link
    /// says the machine it names asked, over a link its key proved
    /// and as the machine kept as having made this one where it
    /// says each: what this machine's reader says of the sessions
    /// named, as the person's own recall here is answered
    /// ([`answer`]), a session the record shows on another machine
    /// unread. It asks no machine on.
    ///
    /// What a session wrote is the person's, so it is answered only
    /// where a start said so would be taken as the person's by the
    /// word of this machine's maker: this machine keeps which
    /// machine made it ([`Shared::keeps_a_maker`]) and the asker may
    /// say that machine asks ([`Shared::is_its_makers`]). A machine
    /// that keeps none, as the person's own, answers no machine: an agents'
    /// machine it made reads nothing of its sessions by this ask.
    ///
    /// Where a person works that asker is believed whichever machine
    /// it names, and a declaration that can't be read is taken as a
    /// worker's. So the node reads for itself, whoever works here,
    /// that the machine named made this one
    /// ([`Shared::unread_as_its_maker`]): its record names it, was
    /// laid as this machine was made, and what it declares was read
    /// as a worker's. One it doesn't read so is refused as every
    /// other asker is, and the log says what the node read, the
    /// name its record holds among it. The log says once while the
    /// node runs that the machine named was answered, once that an
    /// asker was refused, and once for each thing read that a
    /// machine named wasn't read as its maker.
    ///
    /// An asker read as its maker's is then held to the process
    /// that connected, as the person's own recall is
    /// ([`Shared::held_to_its_asker`]).
    ///
    /// # Errors
    ///
    /// [`ONLY_ITS_MAKER`] from any other asker, before the ask is
    /// read; what [`Shared::held_to_its_asker`] refuses its
    /// maker's asker with, before the ask is read too; why the ask
    /// is past what one may hold ([`Ask::read`]); [`AFAR_BUSY`]
    /// while [`AFAR_AT_ONCE`] are being read; or that who asks
    /// couldn't be told.
    pub(super) async fn recall_for(&self, asked: &RecallFor) -> Reply {
        let (from, made) = (asked.from.as_str(), asked.proven && asked.made);
        self.makers_alone("recall", (from, made)).await?;
        let ask = Ask::read(&asked.asked)?;
        let Ok(_reading) = self.recalls_afar.try_acquire() else {
            return Err(AFAR_BUSY.to_owned());
        };
        self.makers_answered("recall", from);
        let elsewhere = elsewhere(self.lock().state.each_session(), &self.machine);
        let found = answer(&self.recalls, &ask, |id| !elsewhere.contains(id)).await;
        Ok(Response::Recalled(found))
    }

    /// Whether what a link's end says `from` asked of what this
    /// machine's sessions wrote, `made` where it says over a link
    /// its key proved that `from` made this machine, is its maker's
    /// to be answered, as [`Self::recall_for`] says it is judged,
    /// and the process at the connection still the one that
    /// connected ([`Shared::held_to_its_asker`]): the judging goes
    /// by a process's number, which is taken again once it ends.
    /// `word` names the ask in the lines the log says of it.
    ///
    /// # Errors
    ///
    /// [`ONLY_ITS_MAKER`] from any other asker, the log saying once
    /// that one was refused, and once for each thing read that a
    /// machine named wasn't read as its maker; what
    /// [`Shared::held_to_its_asker`] refuses with, of an asker read
    /// as its maker's; or that who asks couldn't be told.
    pub(super) async fn makers_alone(
        &self,
        word: &str,
        (from, made): (&str, bool),
    ) -> Result<(), String> {
        let ((by, claims, _), _) = self.judged_noting().await?;
        let its_makers = self.keeps_a_maker() && self.is_its_makers((made, from), by, &claims);
        // Refused as no maker's: an asker not judged its maker's,
        // and one the kernel names no process of, which has none to
        // be held to.
        let Some(asker) = self.client.filter(|_| its_makers) else {
            let refused = format!(
                "{word}: refused an asker that said a link's words what this machine's \
                 sessions wrote: {ONLY_ITS_MAKER}; said once"
            );
            if self.untold.first(&refused) {
                said!("{refused}");
            }
            return Err(ONLY_ITS_MAKER.to_owned());
        };
        if let Some(why) = self.unread_as_its_maker(from) {
            // Quoted, since its asker names it.
            let unread = format!(
                "{word}: {from:?} isn't read as the machine that made this one, so it is \
                 answered nothing of what this machine's sessions wrote: {why}; said once"
            );
            if self.untold.first(&unread) {
                said!("{unread}");
            }
            return Err(ONLY_ITS_MAKER.to_owned());
        }
        self.held_to_its_asker(asker).await
    }

    /// Has the log say, once while the node runs, that `from`, the
    /// machine that made this one, was answered what its sessions
    /// wrote by the ask `word` names.
    pub(super) fn makers_answered(&self, word: &str, from: &str) {
        // Quoted, since its asker names it.
        let answered = format!(
            "{word}: {from:?}, the machine that made this one, is answered what this \
             machine's sessions wrote, as it asks over its link; said once"
        );
        if self.untold.first(&answered) {
            said!("{answered}");
        }
    }
}
