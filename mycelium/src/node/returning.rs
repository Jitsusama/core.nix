//! What a session's row says of its return after a boot.
//!
//! A node begins again the sessions the boot before it ended
//! ([`super::begins_again`]), and told what it keeps of them only to
//! its own account ([`super::kept_told`]). A session the boot ended
//! read `ended` on its row before the node began it, while it was
//! begun, and where it was refused or let go, as one that ended by
//! itself does: on 10 December 2026 the person, at a window on
//! another machine, could not tell which of his sessions were coming
//! back. So the row itself says it ([`Returning`]), and a window or
//! a join reads it where it reads the session.
//!
//! The node keeps a book of it, by session. It is read from the
//! lines the node keeps of its holds, first at the node's first
//! judgement of its sessions, so no row reads as only ended in
//! between; then as each line is asked, refused or let go, after
//! each look that begins sessions, and after each look that keeps
//! the lines. The judgement puts it on the row and makes a row
//! again where it moved, so one that watches the sessions is told
//! each change as that row's. A line let go is taken away, so that
//! word is kept in the book alone: a node started again in the same
//! boot has forgotten it, and the row then says nothing of a
//! return.
//!
//! A row is made of a presence, and a session the boot ended may
//! have left none: where the node keeps the presences itself, as
//! on a room, it takes each away as its session's connection
//! closes. On 11 December 2026 such a session had its line kept
//! and no row to say its return on. So the book keeps beside each
//! word the row its line makes ([`row_of`]), and the judgement
//! sets that row where no presence makes one
//! ([`Book::with_no_session`]): it gives way to the presence's row once
//! the session is back, and goes with its line.
//!
//! It is the session's own machine's word alone: a link carries no
//! word of it, so a row of another machine's session says none.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use super::comes_back::{Again, Kept, Line};
use super::line_kept::keepers_of;
use super::{Shared, kept_told};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold;
use crate::record::{Begins, Cause, Returning, Returns, Session, State};
use crate::store::Store;
use crate::wire::Returned;

/// The most bytes of the why a row says of a return: a sentence a
/// person reads cold, shown as it comes.
pub(super) const WHY_MOST: usize = 160;

/// The most bytes of the node's own sentence a row says beside it,
/// as the log has it, for a hand.
pub(super) const SAID_MOST: usize = 480;

/// Why a row says a session waits whose start was refused for a
/// cause that may pass.
const REFUSED: &str = "its start was refused for now, and it is asked again";

/// Why a row says a session waits that was begun again and never
/// ran: its tree wasn't entered, or its hold ended before it said
/// it was here.
const UNCUT: &str = "it was begun and never said it was here, so it is begun once more";

/// Why a row says a session's return failed, ending by who brings
/// it back, as its `begins` says beside it.
const FAILED: &str = "its start was refused, and it isn't asked again until this machine \
                      restarts: a hand begins it";

/// `text` as one line of at most `most` bytes: each control in it
/// escaped, and cut where a character ends.
///
/// What it gives: a word of a return reaches a terminal as it comes
/// and can move nothing there.
pub(super) fn one_line(text: &str, most: usize) -> String {
    let mut line = String::new();
    for letter in text.chars() {
        let before = line.len();
        if letter.is_control() {
            line.extend(letter.escape_default());
        } else {
            line.push(letter);
        }
        if line.len() > most {
            line.truncate(before);
            break;
        }
    }
    line
}

/// What this node says of the return of each session the boot
/// before this one ended, by session, as this file opens by saying.
#[derive(Debug, Default)]
pub(super) struct Book {
    /// Whether this boot's first look is over, which says that
    /// every row this book has a word for says it.
    pub(super) first_look: super::first_look::Mark,
    /// What each session's row says.
    says: Mutex<HashMap<String, Returning>>,
    /// The row each line an earlier boot left makes of its session,
    /// for where no presence here makes one ([`row_of`]).
    rows: Mutex<HashMap<String, Session>>,
    /// The fence each line an earlier boot left says its session
    /// ran in, strict where it says none, by session: the
    /// strictest of them where more lines than one keep it.
    fences: Mutex<HashMap<String, Kind>>,
    /// The sessions two or more of those lines each keep as theirs
    /// ([`keepers_of`]).
    twice: Mutex<HashSet<String>>,
    /// The folder whose lines were last read into it, where any
    /// were.
    read: Mutex<Option<String>>,
}

impl Book {
    /// What each session's row says now.
    pub(super) fn all(&self) -> HashMap<String, Returning> {
        let says = self.says.lock();
        says.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Has the row of `session` say `returning`; whether that moved
    /// it.
    fn say(&self, session: &str, returning: Returning) -> bool {
        let says = self.says.lock();
        let mut says = says.unwrap_or_else(PoisonError::into_inner);
        let before = says.insert(session.to_owned(), returning);
        before.as_ref() != says.get(session)
    }

    /// Has the rows say what the lines say now, and what they said
    /// of each session let go that they hold no word of, and keeps
    /// the row each line makes, the fence each ran in and the
    /// sessions two keep; whether that moved any.
    fn read(&self, lines: Lines) -> bool {
        let Lines {
            says: mut kept,
            rows,
            fences,
            twice,
        } = lines;
        let ran = self.fences.lock();
        *ran.unwrap_or_else(PoisonError::into_inner) = fences;
        let doubled = self.twice.lock();
        let mut doubled = doubled.unwrap_or_else(PoisonError::into_inner);
        let retold = *doubled != twice;
        *doubled = twice;
        drop(doubled);
        let made = self.rows.lock();
        let mut made = made.unwrap_or_else(PoisonError::into_inner);
        let remade = *made != rows;
        *made = rows;
        drop(made);
        let says = self.says.lock();
        let mut says = says.unwrap_or_else(PoisonError::into_inner);
        for (session, let_go) in says.iter() {
            if let_go.state == Returns::LetGo && !kept.contains_key(session) {
                kept.insert(session.clone(), let_go.clone());
            }
        }
        let moved = *says != kept;
        *says = kept;
        moved || remade || retold
    }

    /// The row of each session a line an earlier boot left is still
    /// kept of and `made` says no presence here made a session
    /// of, saying of its return what `returns` says
    /// ([`on_row`], with `held` the holds that lie on `machine`):
    /// none of a session let go, whose line is gone.
    ///
    /// What it gives: a session the boot ended says it is coming
    /// back where its presence did not outlast the boot, as on
    /// every machine whose node keeps the presences itself.
    pub(super) fn with_no_session(
        &self,
        returns: &HashMap<String, Returning>,
        made: impl Fn(&str) -> bool,
        machine: &str,
        held: &[hold::Held],
    ) -> Vec<Session> {
        let rows = self.rows.lock();
        let rows = rows.unwrap_or_else(PoisonError::into_inner);
        let with_no_session = rows.iter().filter(|(session, _)| !made(session));
        with_no_session
            .filter_map(|(_, row)| {
                let says = on_row(returns, row, machine, held)?;
                (says.state != Returns::LetGo).then(|| Session {
                    returning: Some(Box::new(says)),
                    ..row.clone()
                })
            })
            .collect()
    }

    /// Whether the lines kept in `folder` are yet to be read into
    /// it, which this notes as done: so of the folder a node keeps
    /// them in once, as it starts.
    fn unread(&self, folder: &str) -> bool {
        let read = self.read.lock();
        let mut read = read.unwrap_or_else(PoisonError::into_inner);
        let unread = read.as_deref() != Some(folder);
        *read = Some(folder.to_owned());
        unread
    }

    /// Whether no line an earlier boot left can move a row now:
    /// every word kept is of one let go.
    fn rests(&self) -> bool {
        let says = self.says.lock();
        let says = says.unwrap_or_else(PoisonError::into_inner);
        says.values().all(|one| one.state == Returns::LetGo)
    }
}

/// What the lines an earlier boot left say, by session.
struct Lines {
    /// What each says of its session's return.
    says: HashMap<String, Returning>,
    /// The row each makes of its session.
    rows: HashMap<String, Session>,
    /// The fence each says its session ran in, strict where it
    /// says none, and the strictest where more than one keep it.
    fences: HashMap<String, Kind>,
    /// The sessions two or more of them each keep as theirs
    /// ([`keepers_of`]).
    twice: HashSet<String>,
}

/// The sessions two or more of `ended`, lines an earlier boot left,
/// each keep as theirs ([`keepers_of`]).
pub(super) fn kept_twice(kept: &Kept, ended: &[Line]) -> HashSet<String> {
    let twice = |line: &&Line| keepers_of(kept, &line.session, ended).len() > 1;
    let sessions = ended.iter().filter(twice);
    sessions.map(|line| line.session.clone()).collect()
}

/// Whether this machine's own launcher runs a command in each fence
/// asked of so far, read once for all that one telling says.
pub(super) type Runs = BTreeMap<Kind, bool>;

/// The word a row made of a line says in its presence, where no
/// presence's body lies: the hold whose line made it.
const KEPT: &str = "kept";

/// Whether `session` is a row this node made of a kept line
/// ([`row_of`]) and of no presence: its presence says the hold
/// whose line made it and names no session. No presence makes
/// such a row: one that names the machine reading it is listed
/// with an empty presence, and any other with its body, which
/// names its session whatever else it says.
///
/// What it gives: a reader that knows a record naming its reader
/// by a presence that names no session doesn't take for one a
/// session this node keeps a line to begin again.
pub(in crate::node) fn made_of_a_line(session: &Session) -> bool {
    session.presence.get("session").is_none() && session.presence.get(KEPT).is_some()
}

/// The row made of `line`, one an earlier boot left on `machine`,
/// for its session where no presence here makes one: ended, held by
/// nothing, with the address and the quest the line kept and no
/// title, which a line doesn't keep. Its `at` is when the hold was
/// found ended, or else when it began, since no presence says a
/// later time; its presence says the hold whose line made it
/// ([`KEPT`]) and nothing else, as no file lies behind it.
fn row_of(line: &Line, machine: &str) -> Session {
    Session {
        id: line.session.clone(),
        address: line.address.clone(),
        machine: machine.to_owned(),
        title: None,
        working_on: None,
        groups: Vec::new(),
        state: State::Ended,
        step: None,
        since: None,
        orchestrated_by: None,
        quest: line.quest.clone(),
        wants: None,
        landings: Vec::new(),
        doing: None,
        mission: None,
        events: Vec::new(),
        window: None,
        held: None,
        started_by: None,
        owner: None,
        starter_quest: None,
        made_by: None,
        asked_by: None,
        returning: None,
        rehearsal: false,
        held_before: Vec::new(),
        joined: None,
        unjoined_since: None,
        uses: None,
        attach: None,
        host: None,
        conversation: None,
        twice: Vec::new(),
        at: line.ended.clone().unwrap_or_else(|| line.since.clone()),
        presence: Arc::new(serde_json::json!({ KEPT: line.id })),
    }
}

/// What the row of `session` says of its return by `book`, with
/// `held` the holds that lie on `machine`, this one: of a session
/// of another machine, what its row already says, as a link carried
/// it from that machine's node; nothing of one of this machine the
/// book holds no word of.
/// Each says the hold that resumes it now, where exactly one here
/// names it ([`kept_told::begun_in`]): one its node asked, and one
/// another began while its row still waits or says it failed, so a
/// reader that would begin it joins that hold.
pub(super) fn on_row(
    book: &HashMap<String, Returning>,
    session: &Session,
    machine: &str,
    held: &[hold::Held],
) -> Option<Returning> {
    if session.machine != machine {
        // Its own machine's node's word, as its link carried it.
        return session.returning.as_deref().cloned();
    }
    let id = easing::id(session);
    let mut says = book.get(id)?.clone();
    says.hold = kept_told::begun_in(id, held);
    Some(says)
}

impl<S: Store> Shared<S> {
    /// What the row of the session of `line`, one a boot before
    /// `boot` left, says of its return: asked where this boot's ask
    /// says no why, failed where it says one and counts no wait,
    /// and else waiting, as [`kept_told`] tells a line; each with
    /// why but the asked one. `twice` says another line an earlier
    /// boot left keeps its session too.
    fn returns_of(&self, line: &Line, boot: &str, twice: bool) -> Returning {
        let asked = line.again.as_ref().filter(|again| again.boot == boot);
        let (state, why, said) = match asked {
            Some(Again { why: None, .. }) => (Returns::Asked, None, None),
            Some(Again {
                waits: 0,
                why: Some(why),
                ..
            }) => (Returns::Failed, Some(FAILED), Some(why.clone())),
            Some(Again { why: Some(why), .. }) => {
                let short = if line.uncut.is_some() { UNCUT } else { REFUSED };
                (Returns::Waits, Some(short), Some(why.clone()))
            }
            None => {
                let (short, said) = self.waits_on(line, twice);
                (Returns::Waits, Some(short), Some(said))
            }
        };
        Returning {
            state,
            was: line.id.clone(),
            hold: None,
            why: why.map(|why| one_line(why, WHY_MOST)),
            said: said.map(|said| one_line(&said, SAID_MOST)),
            begins: None,
            cause: None,
            ran: None,
        }
    }

    /// Who begins again a session whose return stands as `state`
    /// and that ran in `fence`, and why where a hand does: none of
    /// one let go. Its node does, by itself at a look, but for
    /// four: one whose fence this machine's own launcher runs no
    /// command in now, read from what it declares and never from a
    /// refusal's words, and held in `runs` for the rest of one
    /// telling; one refused for good; every one where this node
    /// was started to begin none; and one kept `twice`, by two
    /// lines that each name it, which no look begins while both
    /// stand. One the node asked already is its own, whatever the
    /// machine declares since.
    ///
    /// What it gives: a shell that brings its person's sessions
    /// back begins only what its node won't, so no session is begun
    /// by both, and it begins none outside the fence it ran in.
    pub(super) fn who_begins(
        &self,
        state: Returns,
        (fence, twice): (Kind, bool),
        runs: &mut Runs,
    ) -> (Option<Begins>, Option<Cause>) {
        let mut unrun =
            || fence != Kind::None && !*runs.entry(fence).or_insert_with(|| self.launches(fence));
        let hand = |cause| (Some(Begins::Hand), Some(cause));
        let none = self.after_boot == kept_told::AfterBoot::BeginsNone;
        match state {
            Returns::LetGo => (None, None),
            Returns::Failed | Returns::Waits if unrun() => hand(Cause::Fence),
            Returns::Failed => hand(Cause::Refused),
            Returns::Waits if none => hand(Cause::BeginsNone),
            Returns::Waits if twice => hand(Cause::KeptTwice),
            Returns::Asked | Returns::Waits => (Some(Begins::Node), None),
        }
    }

    /// What the book says of each session's return now, each
    /// saying who begins it ([`Self::who_begins`]) by what this
    /// machine declares as this is asked: so at each judgement, and
    /// a launcher declared since the last one moves the row. One
    /// that says who begins it says the fence it ran in beside it.
    pub(super) fn returns_now(&self) -> HashMap<String, Returning> {
        let mut says = self.returns.all();
        let fences = self.returns.fences.lock();
        // Let go before what the machine declares is read.
        let fences = fences.unwrap_or_else(PoisonError::into_inner).clone();
        let twice = self.returns.twice.lock();
        let twice = twice.unwrap_or_else(PoisonError::into_inner).clone();
        let mut runs = Runs::new();
        for (session, one) in &mut says {
            let fence = fences.get(session).copied().unwrap_or(Kind::Strict);
            let kept = (fence, twice.contains(session));
            (one.begins, one.cause) = self.who_begins(one.state, kept, &mut runs);
            one.ran = one.begins.map(|_| fence);
        }
        says
    }

    /// What the lines an earlier boot left say of each session's
    /// return now, and the row each makes, by session: none where
    /// this boot's id or the lines can't be read. Of a session more
    /// than one keep, both are the line's whose hold began last,
    /// read as a time, and the later id's where they began at
    /// once; one whose time doesn't read counts as begun first.
    ///
    /// What it gives: the hold a row says its session `was` in is
    /// the same wherever the same lines are read, whatever order
    /// their folder lists them in.
    fn returns_kept(&self) -> Option<Lines> {
        let boot = crate::store::folders::boot_id()?;
        let kept = self.kept_holds();
        let mut left = kept.lines().ok()?;
        left.retain(|line| line.boot != boot);
        // The last of a session's lines makes its row, so the one
        // whose hold began last is read last.
        left.sort_by_cached_key(|line| {
            let began = line.since.parse::<jiff::Timestamp>().ok();
            (began, line.id.clone())
        });
        let twice = kept_twice(&kept, &left);
        let left = || left.iter();
        let of = |line: &Line| self.returns_of(line, &boot, twice.contains(&line.session));
        let says = left().map(|line| (line.session.clone(), of(line)));
        let rows = left().map(|line| (line.session.clone(), row_of(line, &self.machine)));
        // Two lines may keep one session and say two fences, and
        // nothing tells which hold it stood in: the strictest is
        // the one no hand may begin it looser than.
        let mut fences: HashMap<String, Kind> = HashMap::new();
        for line in left() {
            let ran = line.ran.unwrap_or(Kind::Strict);
            let strictest = fences.entry(line.session.clone()).or_insert(ran);
            *strictest = (*strictest).max(ran);
        }
        Some(Lines {
            says: says.collect(),
            rows: rows.collect(),
            fences,
            twice,
        })
    }

    /// Reads the lines into the book where none were read yet: at
    /// the node's first judgement of its sessions, so a session a
    /// boot ended says it waits from the node's first answer.
    pub(super) fn returns_first(&self) {
        if !self.returns.unread(&self.kept_holds().name().to_string()) {
            return;
        }
        self.before_read();
        if let Some(kept) = self.returns_kept() {
            self.returns.read(kept);
        }
    }

    /// Reads the lines into the book anew after a look, and has the
    /// sessions judged again where a row moved. `kept` says the
    /// look only kept the lines: nothing is read then while no line
    /// an earlier boot left can move a row.
    pub(super) fn returns_read(&self, kept: bool) {
        if kept && self.returns.rests() {
            return;
        }
        let Some(lines) = self.returns_kept() else {
            return;
        };
        if self.returns.read(lines) {
            self.returns_moved();
        }
    }

    /// Has the row of the session of `line` say what `line`, as
    /// just asked in `boot`, says of its return.
    pub(super) fn returns_asked(&self, line: &Line, boot: &str) {
        let twice = self.returns.twice.lock();
        let twice = (twice.unwrap_or_else(PoisonError::into_inner)).contains(&line.session);
        if self
            .returns
            .say(&line.session, self.returns_of(line, boot, twice))
        {
            self.returns_moved();
        }
    }

    /// Has the row of the session of `line`, which is let go and
    /// its line taken away, say so for as long as this node runs:
    /// `why` for a person, and `said`, the node's own sentence.
    pub(super) fn returns_let_go(&self, line: &Line, why: &str, said: &str) {
        let returning = Returning {
            state: Returns::LetGo,
            was: line.id.clone(),
            hold: None,
            why: Some(one_line(why, WHY_MOST)),
            said: Some(one_line(said, SAID_MOST)),
            begins: None,
            cause: None,
            ran: None,
        };
        if self.returns.say(&line.session, returning) {
            self.returns_moved();
        }
    }

    /// Has the sessions judged again, apart from the node's thread,
    /// so a row whose return moved is made again and one that
    /// watches is told; nothing where no runtime runs, as a later
    /// judgement reads the book all the same.
    fn returns_moved(&self) {
        if tokio::runtime::Handle::try_current().is_ok() {
            drop(self.judge_sessions_apart());
        }
    }

    /// What this node's rows say of the return, of the holds it
    /// stood in before, and of being a rehearsal, of each session of
    /// this machine among
    /// `asked` ([`crate::wire::Request::Returns`]): as the row says
    /// them, but for the node's own sentence, and who begins it,
    /// why and in what fence it ran, which are left here: only one
    /// on this machine acts on those, and no link carries them.
    /// One whose row says none of them, one of another machine and
    /// one this node holds no row of are left out. What it gives:
    /// an end of a link, which reads no row, says each beside the
    /// session's presence or, of a rehearsal, in it.
    ///
    /// # Errors
    ///
    /// When more sessions are asked of than one ask names
    /// ([`Returned::MOST`]), ending by the ask that works, as it is
    /// sent.
    pub(super) fn returns_told(
        &self,
        asked: &[String],
    ) -> Result<BTreeMap<String, Returned>, String> {
        if asked.len() > Returned::MOST {
            return Err(format!(
                "{} sessions were asked of, and one ask names {most} at most: ask again \
                 naming {most} or fewer, and of the rest after, each as `{{\"Returns\": \
                 [\"SESSION\"]}}`",
                asked.len(),
                most = Returned::MOST
            ));
        }
        let asked: HashSet<&str> = asked.iter().map(String::as_str).collect();
        let inner = self.lock();
        let told = (inner.state.each_session())
            .filter(|one| one.machine == self.machine && asked.contains(easing::id(one)))
            .filter_map(|one| {
                let returning = one.returning.as_deref().cloned();
                let told = Returned {
                    held_before: one.held_before.clone(),
                    returning: returning.map(|says| Returning {
                        said: None,
                        begins: None,
                        cause: None,
                        ran: None,
                        ..says
                    }),
                    rehearsal: one.rehearsal,
                    unread: Vec::new(),
                };
                (told != Returned::default()).then(|| (easing::id(one).to_owned(), told))
            });
        Ok(told.collect())
    }
}
