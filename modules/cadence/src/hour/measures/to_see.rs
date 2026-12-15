//! Which landings gave Joel something to see, and how many pieces in a
//! row gave him nothing, by the session whose they were. On 6 December he
//! asked for a mix of plumbing and things he can see and work with, so no
//! session lands a third piece in a row that shows him nothing. The hour
//! counts the longest such run, and `cadence landed` lists each for him.
//! A piece is one landing, or several in a row that moved a file in
//! common, as `pieces` says, with what ends a run of them.
//!
//! A landing is read from a note on the mesh that a session answers for.
//! The mesh says one for a session as it merges, `WHO landed REPO#N, …`,
//! signed and sent as that session: it counts where it opens the note,
//! carries the mesh's signature and names its sender, so a quote of one
//! lands nothing. A note a session writes itself lands a change not
//! landed yet, where the note opens with such a line and the change's
//! own line says what it gave him, `WHO landed REPO#N. For the person:
//! …`, as a train's note of its riders does, or a session's that merges
//! where the mesh says nothing; it lands each change it then names so.
//! Any other line is said in passing and lands nothing. It only says
//! whose a landed change was, or what it gave him, and only from a
//! session that landed that change, as one merging for others says
//! `WRITER landed REPO#N` in its landing note. So talk of a landing, a
//! sketch of one, a quote, a recap or a session naming itself counts for
//! nothing. A session set on it can still open a note with a landing
//! that never was, and a note so worded about a change landed before
//! the notes read here lands it again: nothing here looks the change up
//! in its repository.
//!
//! A landing none of whose lines says what it gave him is unsaid, as the
//! mesh's note is for a merge whose merger gave it no such words. It is
//! listed, and neither lengthens a run nor ends one, since it tells
//! nothing of what he can see; whoever landed it can still say. One
//! session merges core for every other, and most of its notes say
//! nothing: on 12 December, read as landings that gave him nothing,
//! they laid 52 in a row to it, of some 75 it merged in the day.
//! Passed over, a session that never says is held to no rule, so the
//! hour counts the day's unsaid landings beside the rule, never judged,
//! and names the sessions with the most, and `cadence landed` lists
//! each session's.
//!
//! Whose a change was that one session merged for another is known only
//! where the merger says. Nothing read here names who opened a pull
//! request: each is opened by Joel's account from a branch named for
//! him, no commit names a session, and the harness keeps who proposed
//! what on the machine it was proposed on. Taking the first session to
//! name a change to its merger's own address, as a writer asks a gate,
//! was tried on two days of the mesh: of 14 landings it moved, 8 went
//! to a steward, a reviewer or a watcher that had written to the
//! change's own writer about it, and writers who name a change
//! `core #N` weren't found at all. So a landing its merger says
//! something of, and names no writer for, still counts as the merger's.
//! Who is asked of a change is read apart ([`writers`]): there a
//! session that merges for others is known by saying so of one change,
//! and another it merged and named no writer of is nobody's.
//!
//! A machine passing on a line said on another opens it with where it
//! was said, in brackets, which is no part of the line (`own_words`): of
//! 118 landing lines on 6 December, 114 opened so.
//!
//! A change is one change by the name its repository is counted under
//! and its number, a short name read as the full one the causes know it
//! by. The mesh names core's `core.nix#N`, and a session's own hand-off
//! of the same merge names it `core#N`: on 12 December eight of a day's
//! changes were each landed twice so, once unsaid by the mesh's note and
//! once said by the session's. A repository with no short name there is
//! only itself.
//!
//! What a landing gave him follows the words `For the person:`, read to
//! their end as `words` says, and the first of its lines to say
//! something settles it. Words that open with none, nothing, no, not,
//! nil, n/a, na or nope, in whatever marks, say it gave him nothing, so
//! a landing with something for him says that first; ones that say he
//! has nothing to try yet, and go on to what an update brings him, gave
//! him that. One read as nothing by how it was worded is said again by
//! whoever landed it, and those words are taken.
//!
//! A session with work named for it leaves the count of landings in a
//! row, and its run is said apart with the work's name, as `named` says.
//! An hour handed no file of named work is one run by hand, which
//! can't tell work named from churn: it says so, and one that sends
//! leaves his rule's line unjudged.
//!
//! Notes are folded in the order they were sent, by the stamp each
//! message's id opens with, whatever order the folder lists them in. They
//! are read a day further back than a landing counts, so a change landed
//! before the day and spoken of within it is known as landed already,
//! and isn't landed again as the day's newest.

use std::collections::BTreeMap;

pub mod known;
pub mod named;
pub mod pieces;
mod words;

use named::Named;
use pieces::{Known, Row, rows};
use words::gave;

use super::causes::repo_named;
use super::{Class, Measure, count, unread};
use crate::hour::owing::address;
use crate::mesh::{Mesh, Message, stamped_at};

/// The measure's key.
pub const KEY: &str = "landings-nothing-to-see";

/// The key of the count of landings that didn't say what they gave him.
pub const UNSAID: &str = "landings-unsaid";

/// What sets a run's length and session apart from its changes, on its
/// line. No session's address holds it.
const ITS_CHANGES: &str = ": ";

/// The most pieces in a row that may give him nothing, by his rule.
pub const IN_A_ROW: usize = 2;

/// How far back a landing counts, in seconds: a day.
pub const SINCE: i64 = 86_400;

/// How far back notes are read for the day's landings, in seconds: a day
/// further than a landing counts. The mesh holds tens of thousands of
/// messages a day and every one is opened, so no further; who wrote a
/// change is asked of older ones, and read further ([`writers_back`]).
const READ: i64 = 2 * SINCE;

/// How far past now, in seconds, a message's stamp may stand and still be
/// read, as a room's clock a little ahead of this machine's.
const AHEAD: i64 = 300;

/// How many changes a run names before counting the rest.
const CHANGES_NAMED: usize = 3;

/// How many sessions the count of landings that didn't say names before
/// summing the rest.
const SESSIONS_NAMED: usize = 3;

/// How a line passed on from another machine opens.
const SAID_ON: &str = "[said on ";

/// How the mesh signs the note it says for a session.
const BY_THE_MESH: &str = "Said by the mesh";

/// One message of the mesh as a landing is read from it: when it was
/// sent, by its id's stamp in milliseconds, who sent it, and its words.
#[derive(Debug, Clone, Copy)]
pub struct Note<'a> {
    pub at: i64,
    pub from: &'a str,
    pub text: &'a str,
}

/// One change landed: when the note that landed it was sent, in
/// milliseconds, whose it was, and what its lines say it gave him to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub at: i64,
    pub by: String,
    pub change: String,
    pub gave: Gave,
}

/// A note's own words, without where another machine says it was said.
#[must_use]
pub fn own_words(note: &str) -> &str {
    note.strip_prefix(SAID_ON)
        .and_then(|rest| rest.split_once("] "))
        .map_or(note, |(_, said)| said)
}

/// Whether `change` is a change as a landing line names it, a repository
/// and a number such as `core.nix#5540`, and nothing a sender could slip
/// onto the card besides.
pub(super) fn a_change(change: &str) -> bool {
    change.split_once('#').is_some_and(|(repo, number)| {
        !repo.is_empty()
            && repo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// What a landing's line says it gave him.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gave {
    /// The line doesn't say.
    Unsaid,
    /// It says it gave him nothing.
    Nothing,
    /// The words it says it gave him.
    Words(String),
}

impl Gave {
    /// Whether the line says what it gave him, nothing or something.
    #[must_use]
    pub fn said(&self) -> bool {
        !matches!(self, Gave::Unsaid)
    }

    /// Hears what a `later` line says. The first to say something
    /// settles it; one that said nothing gives way to words, so a gift
    /// worded from what is gone, read as nothing, can be said again.
    fn hear(&mut self, later: Gave) {
        let gives_way = matches!(
            (&*self, &later),
            (Gave::Unsaid, _) | (Gave::Nothing, Gave::Words(_))
        );
        if gives_way {
            *self = later;
        }
    }

    /// The words, where it gave him something.
    #[must_use]
    pub fn words(&self) -> Option<&str> {
        match self {
            Gave::Words(words) => Some(words),
            Gave::Unsaid | Gave::Nothing => None,
        }
    }
}

/// One landing as a line says it.
struct Said<'a> {
    by: &'a str,
    change: &'a str,
    gave: Gave,
    /// Whether the line opens its note.
    opens: bool,
}

/// Each landing `text` says: wherever an address is followed by `landed`
/// and a change, from that address up to the next such address, so a
/// train's note says each of its riders by their own words.
fn said(text: &str) -> Vec<Said<'_>> {
    let opens: Vec<(usize, &str, &str)> = text
        .match_indices(" landed ")
        .filter_map(|(at, word)| {
            let by = text[..at].rsplit(char::is_whitespace).next()?;
            let change = text[at + word.len()..]
                .split_whitespace()
                .next()?
                .trim_end_matches([',', '.']);
            (address(by) && a_change(change)).then_some((at - by.len(), by, change))
        })
        .collect();
    opens
        .iter()
        .enumerate()
        .map(|(nth, &(from, by, change))| {
            let end = opens.get(nth + 1).map_or(text.len(), |next| next.0);
            Said {
                by,
                change,
                gave: gave(&text[from..end]),
                opens: from == 0,
            }
        })
        .collect()
}

/// What the lines of one landed change say between them.
struct Lines {
    /// When the note that landed it was sent.
    at: i64,
    /// Who merged it, by the mesh's note.
    merged: Option<String>,
    /// Whose a line of a session that landed it says it was.
    whose: Option<String>,
    gave: Gave,
    /// Who landed it: the senders of the notes that did, who alone may
    /// say in passing whose it was and what it gave him.
    landed_by: Vec<String>,
}

impl Lines {
    fn landed(at: i64) -> Self {
        Lines {
            at,
            merged: None,
            whose: None,
            gave: Gave::Unsaid,
            landed_by: Vec::new(),
        }
    }
}

/// A change by the name its repository is counted under, by which
/// `core#7` and `core.nix#7` are one change; as it was said where its
/// repository's name is none a host would take.
fn the_same(change: &str) -> String {
    change
        .split_once('#')
        .and_then(|(repo, number)| Some(format!("{}#{number}", repo_named(repo)?)))
        .unwrap_or_else(|| change.to_owned())
}

/// What the lines of each change landed say between them, by the
/// change, from the mesh's `notes` in whatever order they come. A change
/// landed when the first note to land it was sent.
fn heard<'a>(notes: impl IntoIterator<Item = Note<'a>>) -> BTreeMap<String, Lines> {
    let mut notes: Vec<Note<'a>> = notes.into_iter().collect();
    notes.sort_by(|a, b| (a.at, a.from, a.text).cmp(&(b.at, b.from, b.text)));
    let mut read: BTreeMap<String, Lines> = BTreeMap::new();
    for note in notes {
        let text = own_words(note.text).trim_start();
        let each = said(text);
        let announces = each.first().is_some_and(|one| one.opens);
        // The mesh's note opens with its landing and carries its
        // signature: a session's own words round a quote of one are its
        // own.
        let signed = announces && text.contains(BY_THE_MESH);
        for one in each {
            let change = the_same(one.change);
            let lands = if signed {
                one.opens && one.by == note.from
            } else {
                // A session's own note lands what isn't landed yet, by a
                // line that says what it gave him: a recap says neither.
                announces && !read.contains_key(&change) && one.gave.said()
            };
            let kept = if lands {
                let kept = read.entry(change).or_insert_with(|| Lines::landed(note.at));
                kept.landed_by.push(note.from.to_owned());
                kept
            } else {
                // Said in passing: it lands nothing, and speaks of a
                // landed change only in a session's own words, and only
                // from one that landed it.
                let spoken = read
                    .get_mut(&change)
                    .filter(|kept| !signed && kept.landed_by.iter().any(|by| by == note.from));
                let Some(kept) = spoken else { continue };
                kept
            };
            if signed {
                kept.merged.get_or_insert_with(|| one.by.to_owned());
            } else {
                kept.whose.get_or_insert_with(|| one.by.to_owned());
            }
            kept.gave.hear(one.gave);
        }
    }
    read
}

/// The changes landed at `since_ms` or later, each once, oldest first,
/// from the mesh's `notes` in whatever order they come. A change landed
/// when the first note to land it was sent. It is the session's that the
/// first line heard of it in a session's own words names, else the one
/// the mesh says merged it. It gave him what the first of its lines to
/// say something says, and where none does that is kept as unsaid.
#[must_use]
pub fn landings<'a>(notes: impl IntoIterator<Item = Note<'a>>, since_ms: i64) -> Vec<Landing> {
    let mut landings: Vec<Landing> = heard(notes)
        .into_iter()
        .filter(|(_, lines)| lines.at >= since_ms)
        .filter_map(|(change, lines)| {
            Some(Landing {
                at: lines.at,
                by: lines.whose.or(lines.merged)?,
                change,
                gave: lines.gave,
            })
        })
        .collect();
    landings.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.change.cmp(&b.change)));
    landings
}

/// Who wrote each change landed at `since_ms` or later, by the change,
/// from the mesh's `notes`, for asking a change's writer of it
/// (`written`). It is the session a line names in the own words of a
/// session that landed it; else the one the mesh says merged it, unless
/// that session merges for others, which it is known to by its own
/// word: somewhere in `notes` it says a change it merged was another's.
/// A change such a gate merged and said no writer of has none here,
/// though its landing still counts to the gate ([`landings`]).
#[must_use]
pub fn writers<'a>(
    notes: impl IntoIterator<Item = Note<'a>>,
    since_ms: i64,
) -> BTreeMap<String, String> {
    let heard = heard(notes);
    let gates: Vec<&str> = heard
        .values()
        .filter(|lines| lines.whose.is_some() && lines.whose != lines.merged)
        .filter_map(|lines| lines.merged.as_deref())
        .collect();
    heard
        .iter()
        .filter(|(_, lines)| lines.at >= since_ms)
        .filter_map(|(change, lines)| {
            let its_own = |merger: &&str| !gates.contains(merger);
            let merged = lines.merged.as_deref().filter(its_own);
            Some((
                change.clone(),
                lines.whose.as_deref().or(merged)?.to_owned(),
            ))
        })
        .collect()
}

/// The changes landed in the `SINCE` before `now`, in seconds, from the
/// mesh's messages of then and of the day before, each let go as it's
/// read unless it speaks of a landing.
///
/// # Errors
///
/// When the mesh's messages can't be listed or one can't be read, said
/// why, so a mesh unread is never a day with no landings.
pub fn read(mesh: &Mesh, now: i64) -> Result<Vec<Landing>, String> {
    let sent = sent_back(mesh, now, SINCE)?;
    Ok(landings(as_notes(&sent), (now - SINCE) * 1000))
}

/// Who wrote each change landed in the `back` seconds before `now`
/// ([`writers`]), read as [`read`] reads a day's landings: from the
/// mesh's messages of then and of the day before it, so a longer `back`
/// opens as many more messages. A change behind a median can be older
/// than a day.
///
/// # Errors
///
/// When the mesh's messages can't be listed or one can't be read, said
/// why, so a mesh unread is never a span in which no writer was said.
pub fn writers_back(mesh: &Mesh, now: i64, back: i64) -> Result<BTreeMap<String, String>, String> {
    let sent = sent_back(mesh, now, back)?;
    Ok(writers(as_notes(&sent), (now - back) * 1000))
}

/// The mesh's messages that speak of a landing, sent in the `back`
/// seconds before `now` or the day before those.
fn sent_back(mesh: &Mesh, now: i64, back: i64) -> Result<Vec<Message>, String> {
    let speaks = |m: &Message| m.text.contains(" landed ");
    let from = (now - back - SINCE) * 1000;
    let (sent, _) = mesh.sent_as_named(from, (now + AHEAD) * 1000, speaks)?;
    Ok(sent)
}

/// Each of `sent` as a note, but one whose id doesn't say when it was
/// sent.
fn as_notes(sent: &[Message]) -> impl Iterator<Item = Note<'_>> {
    sent.iter().filter_map(|m| {
        Some(Note {
            at: stamped_at(&m.id)?,
            from: &m.from,
            text: &m.text,
        })
    })
}

/// Some of what one session landed, newest first: its run since the last
/// that gave him something to see, or those that didn't say what they
/// gave him.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub by: String,
    pub changes: Vec<String>,
}

impl Run {
    /// Its first few changes, newest first, the rest counted.
    #[must_use]
    pub fn named(&self) -> String {
        let named: Vec<&str> = self
            .changes
            .iter()
            .take(CHANGES_NAMED)
            .map(String::as_str)
            .collect();
        match self.changes.len().saturating_sub(CHANGES_NAMED) {
            0 => named.join(", "),
            rest => format!("{} and {rest} more", named.join(", ")),
        }
    }

    /// The run's length and whose it is, without its changes.
    fn whose(&self) -> String {
        format!("{} in a row by {}", self.changes.len(), self.by)
    }
}

/// Each session's run of one or more landings, the longest first, from
/// `landings` in the order they landed, whatever repository each landed
/// in, as the line of named work counts them: by the landing, where his
/// rule counts by the piece ([`pieces::rows`]). A landing no line says
/// anything of is passed over, neither a part of a run nor the end of
/// one, so a session whose newest landing to say gave him something has
/// no run.
#[must_use]
pub fn runs(landings: &[Landing]) -> Vec<Run> {
    let mut streams: BTreeMap<&str, Vec<&Landing>> = BTreeMap::new();
    for landing in landings {
        streams
            .entry(landing.by.as_str())
            .or_default()
            .push(landing);
    }
    let mut runs: Vec<Run> = streams
        .into_iter()
        .map(|(by, landed)| Run {
            by: by.to_owned(),
            changes: landed
                .iter()
                .rev()
                .filter(|landing| landing.gave.said())
                .take_while(|landing| landing.gave.words().is_none())
                .map(|landing| landing.change.clone())
                .collect(),
        })
        .filter(|run| !run.changes.is_empty())
        .collect();
    // Sorting is stable, so runs of one length stay by session.
    runs.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    runs
}

/// Each session's landings that didn't say what they gave him, newest
/// first, the session with the most first. His rule passes each over, so
/// these are what it can't see.
#[must_use]
pub fn unsaid_by(landings: &[Landing]) -> Vec<Run> {
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for landing in landings.iter().rev().filter(|one| !one.gave.said()) {
        by.entry(landing.by.as_str())
            .or_default()
            .push(landing.change.clone());
    }
    let mut unsaid: Vec<Run> = by
        .into_iter()
        .map(|(by, changes)| Run {
            by: by.to_owned(),
            changes,
        })
        .collect();
    // Sorting is stable, so sessions with as many stay by session.
    unsaid.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    unsaid
}

/// The runs past his rule behind the measure `m`, where it is this one:
/// each as its length and its session, `3 pieces in a row by WHO`,
/// without its pieces, the longest first, for the lines of the card that
/// name the drag. A measure holds what is behind it only as the lines
/// the card shows, so each is read back from its run's line, as
/// [`Row::line`] wrote it.
#[must_use]
pub fn runs_past(m: &Measure) -> Vec<String> {
    if m.key != KEY {
        return Vec::new();
    }
    m.behind
        .iter()
        .map(|run| {
            run.split_once(ITS_CHANGES)
                .map_or(run.as_str(), |(whose, _)| whose)
        })
        .map(str::to_owned)
        .collect()
}

/// The longest run of pieces that gave him nothing, held to his rule,
/// with each run past it named as it stands at `now`, in seconds: its
/// pieces by what is `known` of the landings' merges, each with how
/// many landings it holds and when it began.
#[must_use]
pub fn in_a_row(landings: &[Landing], known: &Known, now: i64, owner: &str) -> Measure {
    let rows = rows(landings, known);
    let longest = rows.first().map_or(0, |row| row.pieces.len());
    Measure {
        key: KEY.to_owned(),
        class: Class::Ship,
        says: "pieces in a row that gave Joel nothing to see, the most by one session in \
               the last day"
            .to_owned(),
        now: count(longest),
        target: Some(count(IN_A_ROW)),
        owner: owner.to_owned(),
        behind: rows
            .iter()
            .filter(|row| row.pieces.len() > IN_A_ROW)
            .map(|row: &Row| row.line(now))
            .collect(),
    }
}

/// How many of the day's landings didn't say what they gave him, never
/// judged. His rule passes these over, so a session none of whose
/// landings say is in no run: this is where the hour shows it. Behind
/// the count are the sessions that landed the most, each with its own,
/// and the rest summed in one line, all of which the card shows;
/// `cadence landed` lists every one. A landing is its merger's here as
/// in a run, so a change merged for its writer counts to the merger.
#[must_use]
pub fn didnt_say(landings: &[Landing], owner: &str) -> Measure {
    let unsaid = unsaid_by(landings);
    let landed = |runs: &[Run]| runs.iter().map(|run| run.changes.len()).sum::<usize>();
    let (named, rest) = unsaid.split_at(unsaid.len().min(SESSIONS_NAMED));
    let mut behind: Vec<String> = named
        .iter()
        .map(|run| format!("{} by {}", run.changes.len(), run.by))
        .collect();
    match rest.len() {
        0 => {}
        1 => behind.push(format!("{} by 1 other", landed(rest))),
        others => behind.push(format!("{} by {others} others", landed(rest))),
    }
    Measure {
        now: count(landed(&unsaid)),
        behind,
        ..Measure::unjudged(
            UNSAID,
            Class::Ship,
            "landings in the last day that didn't say what they gave Joel, left out of the \
             count of landings in a row"
                .to_owned(),
            owner,
        )
    }
}

/// Whether `m` is the count of landings that didn't say, or the run on
/// named work, gone unread, which the card says in words alone: never
/// judged, a count read ends in "unjudged" too, and a nought beside it
/// would read as none passed over, or no run.
/// So is his rule's line in an hour that sends and read no named work:
/// its count was read and mixes sessions named and not, so a figure
/// beside "unread" would read as a session to steer.
#[must_use]
pub fn unread_alone(m: &Measure) -> bool {
    let never_judged = [UNSAID, named::KEY].contains(&m.key.as_str());
    (never_judged && m.says.contains(" (unread: ")) || (m.key == KEY && named::unread(&m.says))
}

/// Whether `m` is his rule's line in an hour that sends and was handed
/// no named work, by the reason the hour wrote at its end: made by a
/// hand's hour alone, whose fall the red lines' measure leaves unjudged
/// and doesn't keep (`falling::judged`).
#[must_use]
pub fn untold(m: &Measure) -> bool {
    m.key == KEY && named::ends_unread(&m.says, named::UNTOLD)
}

/// The three measures as the hour reads them from the mesh at `now`: his
/// rule, the landings it passed over, and the run of a session on work
/// named for it in the file `lookup` tells of by the name the hour's
/// unit sets, which is the hour's environment; `sends` says whether
/// this hour files what it finds. Each is unjudged and says why where
/// the mesh couldn't be read, so an hour that read nothing closes no
/// ask as back in.
///
/// The timer's hour is always told of a file, empty where nothing is
/// named. An hour told of none is one run by hand, and one whose file
/// is no path or doesn't read can't tell work named from churn either:
/// it names no work and says so, here and on the line of named work.
/// One that `sends` leaves his rule's line unjudged too: it would ask
/// the orchestrator to steer a session the timer's hour passes over,
/// and the next timed hour would close that ask as back in.
///
/// With them comes the line saying whether the file was read, in an
/// hour told of one ([`named::file_read`]).
///
/// `known` reads what the machine knows of the landings his rule
/// counts, for their pieces ([`known::read`]).
#[must_use]
pub fn measures(
    mesh: &Mesh,
    now: i64,
    owner: &str,
    sends: bool,
    lookup: impl Fn(&str) -> Option<String>,
    known: &dyn Fn(&[Landing]) -> Known,
) -> ([Measure; 3], Option<Measure>) {
    let handed = lookup(named::FILE).map(|path| Named::read(&path));
    let file = handed.as_ref().map(|read| named::file_read(read.is_err()));
    let (why, more) = match handed {
        Some(Ok(named)) => return (measured(mesh, now, owner, &named, known), file),
        Some(Err(unread)) => (named::UNREAD, unread),
        None => (
            named::UNTOLD,
            format!("the timer's hour is told of their file in {}", named::FILE),
        ),
    };
    let judged = if sends {
        "leaves the pieces in a row unjudged"
    } else {
        "counts every session's pieces in a row"
    };
    eprintln!("cadence: {why}, so it names none and {judged}: {more}");
    let [ruled, passed, on_named] = measured(mesh, now, owner, &Named::default(), known);
    let ruled = if sends { unnamed(ruled, why) } else { ruled };
    ([ruled, passed, unnamed(on_named, why)], file)
}

/// `m`, unjudged and saying `why` the hour read no named work, unless
/// it already says why it is unread.
fn unnamed(m: Measure, why: &str) -> Measure {
    if m.says.contains(" (unread: ") {
        m
    } else {
        unread(m, why)
    }
}

/// The three measures with the work `named`: a session it names leaves
/// his rule's count, whose run is said apart, and its landings that
/// didn't say are still counted with the others'. A mesh unread says
/// nothing of any session named, since none in a row would be a claim.
/// A named session's run is counted by its landings still, whatever
/// pieces they make: its line is never judged, and says the work.
fn measured(
    mesh: &Mesh,
    now: i64,
    owner: &str,
    named: &Named,
    known: &dyn Fn(&[Landing]) -> Known,
) -> [Measure; 3] {
    match read(mesh, now) {
        Ok(landed) => {
            let (on_named, rest) = named.split(&landed);
            [
                in_a_row(&rest, &known(&rest), now, owner),
                didnt_say(&landed, owner),
                named::in_a_row(&on_named, owner, named),
            ]
        }
        Err(why) => [
            unread(in_a_row(&[], &Known::default(), now, owner), &why),
            unread(didnt_say(&[], owner), &why),
            unread(named::in_a_row(&[], owner, &Named::default()), &why),
        ],
    }
}

#[cfg(test)]
pub(crate) mod tests;
