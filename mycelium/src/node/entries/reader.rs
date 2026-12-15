//! The reader's run, for one ask: the program the machine's
//! configuration names is started with the ask on its input, each
//! line it prints is sent on as it comes, a piece at a time, and
//! the answer ends as the reader does or, before it, at a bound of
//! the node's own.
//!
//! An ask that follows is told when nothing was sent for a while
//! ([`Pace`]). An answer the node ends first is cut after the last
//! entry it sent whole, so its asker asks again after that one
//! ([`cut`]); one whose asker let go is ended with nothing said
//! ([`Left`]).

use std::process::Stdio;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::carried::{self, Carried};
use super::last_word::LastWord;
use super::{LINE_LONGEST, LONGEST, QUIET_EVERY, SAID_MOST};
use crate::node::secret_asks::Group;
use crate::node::{entries_shape, recall};
use crate::run::PIECE;
use crate::wire::{Entered, Entries};

/// What a reader's line holds that the node reads: the entry.
#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    entry: Option<Entry>,
}

/// What an entry holds that the node reads: its id.
#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    id: Option<String>,
}

/// The id of the entry `line` carries, where it carries one by an
/// id that can name an entry ([`recall::plain`]).
fn entry_of(line: &[u8]) -> Option<String> {
    let line = serde_json::from_slice::<Line>(line).ok()?;
    line.entry?.id.filter(|id| recall::plain(id))
}

/// How the answer to `asked` that the node ended at `bound`, a
/// bound of its own said whole, ends: cut after `last`, the last
/// entry sent whole. Where none was, an ask that follows nothing
/// failed; one that follows is cut after the entry it named, or
/// naming none where it named none, since a session that wrote
/// nothing is no failure and its asker asks again by this word
/// alone. A line the node was sending then is cut short, which its
/// asker drops. A page before an entry can't be asked on as it was,
/// so its cut ends with the command that reads on
/// ([`entries_shape::on_after`]), asked of this node's `realm`.
fn cut(last: Option<String>, asked: &Entries, bound: &str, realm: &str) -> Entered {
    let named = || asked.after.clone().filter(|_| asked.follow);
    match last.or_else(named) {
        Some(after) if asked.before.is_some() => Entered::Cut {
            why: format!(
                "{bound}: a page before an entry is asked on after none, so read on past \
                 this entry, and past where the page was to end, with `{}`",
                entries_shape::on_after(asked, &after, realm)
            ),
            after: Some(after),
        },
        Some(after) => Entered::Cut {
            after: Some(after),
            why: format!("{bound}: ask again after this entry"),
        },
        None if asked.follow => Entered::Cut {
            after: None,
            why: format!("{bound}: ask again"),
        },
        None => Entered::Failed(format!("{bound}, and the reader had said no entry whole")),
    }
}

/// The bound an ask's time is, said whole.
fn late() -> String {
    format!(
        "an ask for entries is answered for {} seconds at most",
        LONGEST.as_secs()
    )
}

/// Why an answer is left before its reader has ended.
enum Left {
    /// The ask's time is up ([`LONGEST`]).
    Late,
    /// Its asker let go.
    Gone,
    /// The record shows the session on this other machine now: of
    /// a follow that stands ([`Carried`]).
    Carried(String),
}

impl Left {
    /// How the answer to `asked` ends for it, `last` the last entry
    /// sent whole: cut at its time or as its session was carried,
    /// or with nothing where there is nobody to tell. `realm` is
    /// the node's own, which a cut that names a command names.
    fn ended(self, last: Option<String>, asked: &Entries, realm: &str) -> Option<Entered> {
        match self {
            Self::Late => Some(cut(last, asked, &late(), realm)),
            Self::Carried(to) => Some(cut(last, asked, &carried::bound(&to), realm)),
            Self::Gone => None,
        }
    }
}

/// What paces one answer: when its time is up and, of an ask that
/// follows, when the node next says it has sent nothing, and then
/// cuts one that stands whose session was carried.
struct Pace {
    /// Whether the ask follows, and so is said [`Entered::Quiet`].
    follows: bool,
    /// What a follow that stands asks at each beat, which no
    /// clock ends; none of an answer a clock ends.
    stands: Option<Carried>,
    /// When the ask's time is up, where a clock ends its answer.
    by: Instant,
    /// When [`QUIET_EVERY`] has passed since the node last sent
    /// anything, or since the answer began.
    quiet: Instant,
}

impl Pace {
    /// The pace of an answer that begins now, to an ask that
    /// `follows` or doesn't, and `stands` where no clock ends it.
    fn begun(follows: bool, stands: Option<Carried>) -> Self {
        let now = Instant::now();
        Self {
            follows,
            stands,
            by: now + LONGEST,
            quiet: now + QUIET_EVERY,
        }
    }

    /// Sends `entered` to `said`, and counts the quiet from then.
    async fn tell(&mut self, said: &mpsc::Sender<Entered>, entered: Entered) -> Result<(), Left> {
        tokio::select! {
            biased;
            () = tokio::time::sleep_until(self.by), if self.stands.is_none() => {
                return Err(Left::Late);
            }
            sent = said.send(entered) => sent.map_err(|_| Left::Gone)?,
        }
        self.quiet = Instant::now() + QUIET_EVERY;
        Ok(())
    }

    /// What `doing` answers, or why the answer was left first: its
    /// time came, which is looked at before anything, or `said`'s
    /// reader let go. While `doing` goes on, an ask that follows is
    /// told [`Entered::Quiet`] each time [`QUIET_EVERY`] has passed
    /// with nothing sent; `doing` is kept as it stands across each,
    /// so a line half read loses nothing. One that stands is left
    /// once it was told so, where the record shows its session on
    /// another machine by then: its reader has no more to say of
    /// it, and the beat said first is what its asker's command
    /// asks again by where the answer passed it no entry.
    async fn wait<T>(
        &mut self,
        doing: impl Future<Output = T>,
        said: &mpsc::Sender<Entered>,
    ) -> Result<T, Left> {
        tokio::pin!(doing);
        loop {
            tokio::select! {
                biased;
                () = tokio::time::sleep_until(self.by), if self.stands.is_none() => {
                    return Err(Left::Late);
                }
                () = said.closed() => return Err(Left::Gone),
                done = &mut doing => return Ok(done),
                () = tokio::time::sleep_until(self.quiet), if self.follows => {}
            }
            self.tell(said, Entered::Quiet).await?;
            if let Some(to) = self.stands.as_ref().and_then(Carried::to) {
                return Err(Left::Carried(to));
            }
        }
    }
}

/// Runs the reader, a program and its words, with `asked` on its
/// input, and sends each line it prints to `said` as it comes, a
/// piece at a time ([`follow`]). Answers how it ended, and the
/// reader's own last words where it ended badly, which the log is
/// never told ([`LastWord::said`]), or nothing once `said`'s
/// reader has let go. The reader's input is held open
/// until then, since its closing is how a reader is told its asker
/// left; it is killed then, by its own id and with its process
/// group, however this ends, and waited for, so it leaves no
/// process behind that its group holds. What it writes on its
/// error stream is read beside its lines ([`LastWord`]).
pub(super) async fn tell(
    (program, rest): (&String, &[String]),
    (asked, realm, stands): (&Entries, &str, Option<Carried>),
    said: &mpsc::Sender<Entered>,
) -> Option<(Entered, String)> {
    let spawned = tokio::process::Command::new(program)
        .args(rest)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(error) => {
            let failed = Entered::Failed(format!("{program} didn't start: {error}"));
            return Some((failed, String::new()));
        }
    };
    let group = Group::of(&child);
    let mut why = LastWord::of(child.stderr.take());
    let (asked, said) = ((asked, realm, stands), (said, &mut why));
    let ended = follow(program, &mut child, asked, said).await;
    let _ = child.start_kill();
    drop(group);
    let _ = child.wait().await;
    Some((ended?, why.said()))
}

/// Hands `child`, the reader `program` started, `asked` on its
/// input, a line, and sends each line it prints to `said`, a piece
/// at a time, until it ends, a bound of the node's is reached or
/// `said`'s reader lets go, which answers nothing. An ask that
/// follows is told besides each time nothing was sent for a while
/// ([`Pace::wait`]), and one that `stands` is ended by no time,
/// and cut once its session was carried. Of a reader that ended
/// badly `why` is heard out first, no longer than
/// [`LastWord::heard`] waits, for the reader's own words.
async fn follow(
    program: &str,
    child: &mut tokio::process::Child,
    (asked, realm, stands): (&Entries, &str, Option<Carried>),
    (said, why): (&mpsc::Sender<Entered>, &mut LastWord),
) -> Option<Entered> {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Some(Entered::Failed(format!("{program} was started unheard")));
    };
    let handed = serde_json::to_string(asked).unwrap_or_default();
    // A reader that ended before it took its ask is judged by what
    // it said and how it ended.
    let _ = input.write_all(format!("{handed}\n").as_bytes()).await;
    let mut pace = Pace::begun(asked.follow, stands);
    let mut output = BufReader::with_capacity(PIECE, output);
    let (mut last, mut bytes) = (None, 0_usize);
    loop {
        let mut line = Vec::new();
        let longest = u64::try_from(LINE_LONGEST).unwrap_or(u64::MAX) + 1;
        let mut within = (&mut output).take(longest);
        let reading = within.read_until(b'\n', &mut line);
        let read = match pace.wait(reading, said).await {
            Ok(read) => read,
            Err(left) => return left.ended(last, asked, realm),
        };
        match read {
            Err(error) => {
                return Some(Entered::Failed(format!(
                    "what {program} said wasn't read: {error}"
                )));
            }
            Ok(0) => break,
            Ok(_) if line.len() > LINE_LONGEST => {
                return Some(Entered::Failed(format!(
                    "{program} said a line past {LINE_LONGEST} bytes"
                )));
            }
            // What it wrote last and ended no line with is none.
            Ok(_) if !line.ends_with(b"\n") => break,
            Ok(_) => {}
        }
        for piece in line.chunks(PIECE) {
            let piece = Entered::Out(STANDARD.encode(piece));
            if let Err(left) = pace.tell(said, piece).await {
                return left.ended(last, asked, realm);
            }
        }
        bytes = bytes.saturating_add(line.len());
        let Some(entry) = entry_of(&line) else {
            continue;
        };
        last = Some(entry);
        if bytes >= SAID_MOST {
            let most = format!("an ask for entries is answered {SAID_MOST} bytes at most");
            return Some(cut(last, asked, &most, realm));
        }
    }
    let ended = match pace.wait(child.wait(), said).await {
        Ok(ended) => ended,
        Err(left) => return left.ended(last, asked, realm),
    };
    Some(match ended {
        Ok(ended) if ended.success() => Entered::Ended,
        Ok(ended) => {
            why.heard().await;
            Entered::Failed(format!("{program} ended as {ended}"))
        }
        Err(error) => Entered::Failed(format!("how {program} ended wasn't read: {error}")),
    })
}
