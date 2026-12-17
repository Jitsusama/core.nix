//! A session regrown: begun again on its own conversation under a new
//! hold, as whoever finds it gone asks its machine's node. A program
//! that stands at a question on a terminal nobody is at says no
//! presence and stands on no list, and without this only root could
//! end its hold and start another in its tree.
//!
//! The node already begins a session again in its folder, its tree
//! and its fence: after a boot, of the line it kept of the hold
//! ([`super::begins_again`]). So a regrow is that begin asked while
//! the boot lasts ([`Shared::regrow`]). Its asker names the session,
//! by its id or its address, and nothing else: where it begins, in
//! which tree and fence and on which model are the line's, and the
//! hold is started by the launcher and with the kit this machine
//! declares today, so a hold born before a switch of the system
//! comes back under today's.
//!
//! A regrow is refused, saying why, where it would begin a session
//! twice or one its own word ended:
//!
//! - no line here names the session and no other machine is known
//!   to keep it, whose node is asked in this one's place
//!   ([`elsewhere`]); or two lines here each keep it;
//! - another regrow of it is under way here ([`under_way`]), so a
//!   second ask ends nothing the first just began;
//! - its cell lives or left, as a boot's return reads that
//!   ([`Shared::lives_or_left`]);
//! - it ended itself: the newest of its lines among the kinds
//!   `end` and `carried-on` in the record its harness keeps of
//!   such ends ([`own_end`]) is an end by `itself`, written since
//!   its hold began. Any command of its account may write that
//!   record, so a line there proves nothing either way;
//! - its hold ended as asked, by anything but a regrow;
//! - a hold of it here is none to end: the one judge of a hold
//!   whose program is not presenting
//!   ([`Shared::not_presenting`]) says a session presents in it,
//!   that it is parked, that its program hasn't run so for the
//!   bound yet, with the instant it is judged at, or that this
//!   node saw no close of the session in it to count from, or
//!   that the node before this one left it and its session may
//!   still be on its way here;
//! - it was regrown [`AN_HOUR_MOST`] times within the hour, so
//!   asks in a loop thrash nothing. One that ended no hold and
//!   began none thrashed nothing and is none of them, so a start
//!   refused the same way each time spends no later ask.
//!
//! Where the judge says a hold of it has run a program that was not
//! presenting for the bound, the regrow ends that hold, its program
//! with it, as an end asked of the node does, and begins the new
//! one. Nothing shorter than the judge's bound ends a hold, so no
//! ask cuts a pi that is still starting.
//!
//! The begin is the boot's ([`Shared::begin`]), unchanged, so the
//! book of starts keeps it as the node's own bringing back of the
//! session. The new hold's line is laid of the old one before the
//! old one is taken away ([`Shared::taken_over`]), so a line names
//! the session at every instant. The regrow answers once the session
//! is present in the new hold, with how long that took from the ask,
//! or says that it began and didn't present within
//! [`PRESENT_WITHIN`], leaving the new hold as it stands.
//!
//! The session is told, as the first words of its next turn, that
//! it was regrown, which hold was ended, when and at whose asking:
//! a steer from the machine whose `act` says `regrown`, laid as
//! its new hold begins, so the harness that starts there finds it,
//! and again once it is present where it presents under another
//! address. What it had under way in the old hold, its senses and
//! its jobs, is its harness's to say and lay again, which reads
//! them from its own log.
//!
//! KNOWN. A line stands while its hold lies: once the hold ends it
//! goes at the next look where the end was asked, and is laid aside
//! two minutes on otherwise, for a day, where a regrow alone finds
//! it ([`super::comes_back`]); the book of starts keeps no tree and
//! no fence. So a session whose hold ended as asked, or longer ago
//! than that day, is regrown by nothing here. A hold a regrow ended
//! is read by that look as one nobody asked the end of
//! ([`ended_hold`]), so where the begin after it is refused the
//! line is laid aside as any is, for the ask after it. What was
//! regrown within the hour, and which holds a regrow ended, are
//! kept in this process alone: a node started again reads such a
//! line as one whose hold was ended as asked.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::json;

use super::begins_again::Came;
use super::comes_back::{Kept, Line, hosted};
use super::line_kept::keepers_of;
use super::worker::{NOT_PRESENTING_AFTER, NotPresenting, RETURNS_WITHIN};
use super::{Shared, moved_on, tree_again};
use crate::carry::easing;
use crate::declared::Kind;
use crate::handover;
use crate::hold;
use crate::record::{Session, State};
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::{By, Regrew, Regrow, Response};

mod elsewhere;
mod own_end;
mod under_way;

use own_end::ended_itself;
use under_way::UnderWay;

/// How long a session regrown is waited on to be present before its
/// asker is answered that it began and isn't here yet: past the
/// minute or two a long log takes pi to read, in a tree that stands.
pub(super) const PRESENT_WITHIN: Duration = Duration::from_secs(180);

/// The most times one session is regrown in an hour.
pub(super) const AN_HOUR_MOST: usize = 3;

/// How long a regrow that ended a hold waits for the node to let the
/// presence it kept standing in that hold go, before it asks the
/// start that the presence would refuse.
const LET_GO_WITHIN: Duration = Duration::from_secs(15);

/// An hour, as regrows are counted.
const HOUR: Duration = Duration::from_secs(3600);

/// The most characters a refusal says of a session's name and of a
/// hold's id, each held by its two ends where it is longer
/// ([`two_ends`]): a session's id is 36 and a hold's may be 64, and
/// a refusal is one line under 240.
const SESSION_SAID: usize = 16;
const HOLD_SAID: usize = 12;

/// Whether a regrow this process made ended the hold `id`, kept in
/// the folder `held`. Such an end was asked, of the node by itself,
/// for a session it meant to begin: the look that keeps lines reads
/// it as an end nobody asked, so the line of a session whose begin
/// was then refused is laid aside and never taken for good.
pub(super) fn ended_hold(held: &Path, id: &str) -> bool {
    book(|book| book.ended.contains(&(held.to_owned(), id.to_owned())))
}

/// `name`, or its two ends about `..` where it is longer than `most`
/// characters, `most` characters in all.
fn two_ends(name: &str, most: usize) -> String {
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= most {
        return name.to_owned();
    }
    let kept = most.saturating_sub(2);
    let head = kept.div_ceil(2);
    let first: String = letters[..head].iter().collect();
    let last: String = letters[letters.len() - (kept - head)..].iter().collect();
    format!("{first}..{last}")
}

/// Who asks a regrow, as the node judged them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Asks {
    /// The person's own login.
    Person,
    /// A cell of this machine, in the fence it runs in, by the
    /// address of the session the node proved asks, where it proved
    /// one.
    Cell(Kind, Option<String>),
    /// Another machine's node, over the link between the two
    /// ([`elsewhere`]): who asked it and by which address are that
    /// machine's word alone, and weigh as a cell's at the most.
    Far {
        machine: String,
        by: By,
        asker: Option<String>,
    },
    /// This machine's node itself, of a hold its own judge found not
    /// presenting and saw stand still (the worker's `unsaid/regrows.rs`).
    Node,
}

impl Asks {
    /// Who asked, as the regrown session is told and the log says.
    fn said(&self) -> String {
        match self {
            Self::Person => "the person".to_owned(),
            Self::Cell(_, Some(address)) => format!("the cell {}", address.escape_debug()),
            Self::Cell(_, None) => "a cell this node proved no session of".to_owned(),
            Self::Far { machine, by, asker } => elsewhere::said(machine, *by, asker.as_deref()),
            Self::Node => "this node itself".to_owned(),
        }
    }
}

/// What this process keeps of the regrows it made: when each
/// session was regrown within the hour, and the holds a regrow
/// ended, each by the folder its node keeps holds in.
#[derive(Default)]
struct Book {
    regrown: BTreeMap<(PathBuf, String), Vec<Instant>>,
    ended: BTreeSet<(PathBuf, String)>,
}

static BOOK: Mutex<Option<Book>> = Mutex::new(None);

/// Reads or changes the book of regrows.
fn book<T>(with: impl FnOnce(&mut Book) -> T) -> T {
    let mut kept = BOOK.lock().unwrap_or_else(PoisonError::into_inner);
    with(kept.get_or_insert_with(Book::default))
}

/// What the session regrown is told as the first words of its next
/// turn: that its machine's node began it again at `at`, at the
/// asking of `by`, in the hold `began`, and of the hold `ended`
/// where one was, whose program was not presenting; and that what
/// ran in the old hold went with it.
fn told(by: &Asks, at: jiff::Timestamp, began: &str, ended: Option<&str>) -> String {
    let at = at.strftime("%H:%M:%SZ");
    let was = match ended {
        Some(ended) => format!(
            "your hold {ended} ran a program that was not presenting, and was ended with it"
        ),
        None => "no hold here held you any more".to_owned(),
    };
    format!(
        "This machine's node regrew you at {at}, asked by {}: {was}. You now stand in the \
         hold {began}, on the same conversation. What ran in the old hold went with it: \
         the commands it had under way are over, and what you sensed is to be laid again.",
        by.said()
    )
}

/// What refuses a regrow asked from a hold that runs strictly
/// fenced: such a session reads strangers' text, so it ends
/// nobody's hold and begins nobody's session.
pub(super) const STRICT: &str = "a session that runs strictly fenced regrows none: it may \
                                 read text a stranger wrote, so nothing it asks ends a \
                                 hold. Tell the cell that started you which session is \
                                 gone, as a finding";

/// What the node's plain answer says of a fork or a regrow, each
/// answered where a request that waits is.
pub(super) const ANSWERED_BY: &str = "a fork is answered by `fork`, a regrow by `regrow_asked`";

impl<S: Store> Shared<S> {
    /// Answers the regrow `asked` at this node's own socket: judged
    /// as any ask there is, the person's regrows, an agent's too but
    /// one in the strict fence ([`STRICT`]), said to the session it
    /// regrows by the address of the cell this node proves asks,
    /// where it proves one.
    ///
    /// # Errors
    ///
    /// As [`Self::regrow`], and where its asker can't be judged or
    /// runs strictly fenced.
    pub(super) async fn regrow_asked(&self, asked: Regrow) -> Result<Response, String> {
        let (judged, _) = self.judged().await?;
        let by = match judged {
            By::Person => Asks::Person,
            By::Agent(Kind::Strict) => return Err(STRICT.to_owned()),
            By::Agent(fence) => {
                let cell = self.asking_cell(judged).await;
                Asks::Cell(fence, cell.map(|(_, address)| address))
            }
        };
        let regrew = self.regrow(&asked.session, None, by).await?;
        Ok(Response::Regrew(Box::new(regrew)))
    }

    /// Regrows the session `named`, by its id or its address, as
    /// this file opens by saying, for `by`, who asks it. Where
    /// `held` names a hold, as the node's own judge does of the one
    /// it found not presenting, the regrow is refused unless that
    /// hold is still one of the session's here. It answers the
    /// session regrown once it is present, the hold ended for it and
    /// how long it took.
    ///
    /// # Errors
    ///
    /// Why nothing was begun, in words its asker reads; or that the
    /// session was begun and wasn't present in time, naming its new
    /// hold.
    pub(super) async fn regrow(
        &self,
        named: &str,
        held: Option<&str>,
        by: Asks,
    ) -> Result<Regrew, String> {
        let asked = Instant::now();
        if !(1..=Regrow::SESSION_MOST).contains(&named.len()) {
            return Err(format!(
                "a regrow names one session, by its id or its address, in 1 to {} bytes, and \
                 this one is {} bytes long: nothing was looked for",
                Regrow::SESSION_MOST,
                named.len()
            ));
        }
        let boot = crate::store::folders::boot_id()
            .ok_or("this boot's id can't be read, so no line kept here is believed")?;
        let kept = self.kept_holds();
        let Some(line) = self.line_named(&kept, named)? else {
            return self.regrow_there(named, &by).await;
        };
        let session = line.session.escape_debug().to_string();
        let _under_way = UnderWay::of(&self.held, &line.session)?;
        let ends = self.to_end(&line, held)?;
        self.still_wanted(&line, &ends)?;
        self.begins_within(&kept, &line, &by)?;
        self.regrows_counted(&line.session, asked)?;
        let own = kept.own(&line.id);
        let ended = self.ended_for(&session, ends).await?;
        // The look the node makes as what is held changes, made now:
        // the presence it kept standing in the hold just ended goes
        // with it, and waits on no watcher of the folder.
        if ended.is_some() {
            self.lanes.let_go_ended(self);
        }
        self.let_go_here(&line.session).await;
        // A look may have laid the line aside as its hold ended:
        // laid again as it was read, only where it was this node's
        // own.
        let stands = kept
            .lines()
            .is_ok_and(|all| all.iter().any(|one| one.id == line.id));
        if own && !stands {
            self.keep_line(&kept, &line);
        }
        // Boxed, since the start a begin asks is answered as any
        // request is, a regrow among them.
        let here = self.measure();
        let began = match Box::pin(self.begin(&kept, &line, &here)).await {
            Came::Began(began) => began,
            Came::Waits(why) | Came::Ended(why) => {
                if ended.is_none() {
                    self.uncounted(&line.session, asked);
                }
                let ended = ended.map_or_else(String::new, |ended| {
                    format!(", though its hold {ended} was ended for it")
                });
                return Err(format!("{session} isn't regrown{ended}: {why}"));
            }
        };
        // Told as its hold begins, so the harness that starts in it
        // finds the word there.
        let words = told(&by, jiff::Timestamp::now(), &began.held, ended.as_deref());
        self.tell_regrown(&line.address, &words);
        // Only once the new hold's own line is laid: a hold that
        // resumes the session and isn't the one begun is no place
        // to move its line to.
        let sessions = self.lock().state.sessions();
        let laid = self.taken_over(&kept, &boot, &line, false, &sessions);
        if laid.is_ok_and(|held| held.as_deref() == Some(&began.held)) && began.held != line.id {
            self.held_here_before(&kept, &line);
            let _ = kept.take_away(&line.id);
        }
        let is = |one: &Session| {
            one.machine == self.machine
                && easing::id(one) == line.session
                && matches!(one.state, State::Busy | State::Idle)
        };
        let Some(address) = self.present_within(&is, PRESENT_WITHIN).await else {
            said!(
                "{session} was regrown as the hold {} at the asking of {}, and isn't present \
                 {} s on",
                began.held,
                by.said(),
                PRESENT_WITHIN.as_secs()
            );
            return Err(format!(
                "{session} was begun again as the hold {} and hasn't said it is here within \
                 {} s: it is left as it stands, and `mycelium attach {}` shows what its \
                 program shows",
                began.held,
                PRESENT_WITHIN.as_secs(),
                began.held
            ));
        };
        let took_ms = u64::try_from(asked.elapsed().as_millis()).unwrap_or(u64::MAX);
        if !address.eq_ignore_ascii_case(&line.address) {
            self.tell_regrown(&address, &words);
        }
        said!(
            "regrew {session} as the hold {} at the asking of {}, present after {took_ms} ms{}",
            began.held,
            by.said(),
            ended
                .as_deref()
                .map_or_else(String::new, |ended| format!("; its hold {ended} was ended"))
        );
        let mut started = self.entered(*began);
        started.address = Some(address.clone());
        Ok(Regrew {
            session: line.session,
            address,
            started,
            ended,
            took_ms,
        })
    }

    /// The one line kept here whose session `named` names, by its id
    /// or the address it went by, or none where no line here names
    /// it.
    ///
    /// # Errors
    ///
    /// Where the lines can't be listed, the lines of several
    /// sessions name it, or two holds' lines each keep the one
    /// session, which the look that begins sessions after a boot
    /// begins by neither.
    fn line_named(&self, kept: &Kept, named: &str) -> Result<Option<Line>, String> {
        let shown = named.escape_debug();
        let lines = self.lines_for(kept, named).map_err(|error| {
            format!("the lines this node keeps of its holds can't be listed: {error}")
        })?;
        let its = |line: &&Line| line.session == named || line.address.eq_ignore_ascii_case(named);
        let Some(first) = lines.iter().find(its) else {
            return Ok(None);
        };
        if lines
            .iter()
            .filter(its)
            .any(|line| line.session != first.session)
        {
            return Err(format!(
                "several sessions here went by {shown}: name one by its id"
            ));
        }
        let holds = keepers_of(kept, &first.session, &lines);
        match holds.as_slice() {
            [one] => Ok(Some(
                (lines.iter().find(|line| line.id == *one))
                    .unwrap_or(first)
                    .clone(),
            )),
            [] => Ok(Some(first.clone())),
            _ => Err(format!(
                "the lines of the holds {} each keep {shown} as theirs, and nothing here \
                 tells which it stood in, so it is regrown by neither",
                holds.join(" and ")
            )),
        }
    }

    /// Whether the session of `line` is still wanted here: its cell
    /// neither lives nor left, it didn't end itself, and its hold
    /// wasn't ended as asked by anything but a regrow. A presence of
    /// it here that stands in one of `ends`, the holds the judge
    /// found not presenting, or in no hold and no host, is the one
    /// its node kept standing while that hold's program started
    /// again, and is no word that it lives.
    ///
    /// # Errors
    ///
    /// Which of those refuses it, in its asker's words.
    fn still_wanted(&self, line: &Line, ends: &[String]) -> Result<(), String> {
        let session = line.session.escape_debug();
        let left_since = self.left_since()?;
        let kept_standing = |one: &Session| {
            let in_none = one.held.is_none() && !hosted(one);
            let in_ended = one.held.as_ref().is_some_and(|held| ends.contains(held));
            !ends.is_empty() && one.machine == self.machine && (in_none || in_ended)
        };
        let mut sessions = self.lock().state.sessions();
        sessions.retain(|one| !kept_standing(one));
        let left = Self::left(line, &left_since);
        if let Some((_, why)) = self.lives_or_left(line, left, None, &sessions) {
            return Err(format!("{session} isn't regrown: {why}"));
        }
        let began = line.since.parse::<jiff::Timestamp>().ok();
        let ended = (self.fallow()).and_then(|folder| ended_itself(&folder, &line.session, began));
        if let Some(at) = ended {
            return Err(format!(
                "{session} isn't regrown: it ended itself at {at}, as the record its harness \
                 keeps of such ends says, and has taken that back in no line since. A \
                 session that quit as it was asked to is begun again by its person alone"
            ));
        }
        let own = ended_hold(&self.held, &line.id);
        let asked = (hold::outcome::kept(&self.held).into_iter())
            .find(|outcome| outcome.id == line.id && outcome.asked);
        match asked.filter(|_| !own) {
            Some(outcome) => Err(format!(
                "{session} isn't regrown: its hold {} was ended as asked at {}, so whoever \
                 ended it meant it gone",
                line.id,
                outcome.at.escape_debug()
            )),
            None => Ok(()),
        }
    }

    /// The holds lying here that are the session's of `line` and
    /// that the judge says have run a program not presenting for
    /// its bound, which a regrow ends: the line's own hold, and any
    /// whose command resumes the session and that hasn't moved on
    /// to another. None where none lies here.
    ///
    /// # Errors
    ///
    /// Where `held` names a hold that is none of them by now; and
    /// where the judge says anything else of one of them, each in
    /// its asker's words.
    fn to_end(&self, line: &Line, held: Option<&str>) -> Result<Vec<String>, String> {
        let session = line.session.escape_debug();
        let sessions = self.lock().state.sessions();
        let its = |one: &hold::Held| {
            one.id == line.id
                || hold::turn::resumes(&one.command, &line.session)
                    && !moved_on(one, &line.session, &sessions, &self.machine)
        };
        let lying: Vec<hold::Held> = hold::held(&self.held).into_iter().filter(its).collect();
        if let Some(held) = held.filter(|held| !lying.iter().any(|one| one.id == *held)) {
            return Err(format!(
                "{session} isn't regrown: the hold {} holds it no longer",
                held.escape_debug()
            ));
        }
        let mut ends = Vec::new();
        for one in &lying {
            let id = &one.id;
            match self.not_presenting(id, &line.session) {
                NotPresenting::For { .. } => ends.push(id.clone()),
                NotPresenting::Unheld => {}
                NotPresenting::Until { at } => return Err(Self::not_yet(line, id, at, false)),
                NotPresenting::Returning { until } => {
                    return Err(Self::not_yet(line, id, until, true));
                }
                NotPresenting::Presents => {
                    return Err(format!(
                        "{session} isn't regrown: a session presents in its hold {id}, so \
                         its program runs. `mycelium sessions` says how it stands"
                    ));
                }
                NotPresenting::Parked => {
                    return Err(format!(
                        "{session} isn't regrown: its hold {id} is parked and its holder \
                         keeps it, so a line sent to {} wakes it",
                        line.address.escape_debug()
                    ));
                }
                NotPresenting::Unseen => {
                    // An end asked of the hold would refuse the regrow
                    // after it, so the way said is the look alone.
                    let (session, id) = Self::said_short(line, id);
                    return Err(format!(
                        "{session} isn't regrown: its hold {id} lives and this node saw no \
                         session leave it, so it can't say how long its program hasn't \
                         presented and ends no hold on a guess. `mycelium attach {id}` shows \
                         what it shows"
                    ));
                }
            }
        }
        Ok(ends)
    }

    /// The session of `line` and the hold `id` as a refusal says
    /// them where it must stay one line: each by its two ends where
    /// it is long ([`two_ends`]).
    fn said_short(line: &Line, id: &str) -> (String, String) {
        let session = line.session.escape_debug().to_string();
        (two_ends(&session, SESSION_SAID), two_ends(id, HOLD_SAID))
    }

    /// Why the session of `line` isn't regrown yet, its hold `id`
    /// running a program in which nothing presents: the judge looks
    /// at it next at `at`, or, where it is `returning`, the node
    /// before this one left it and its session may still find this
    /// node until `at`. Each name is held by its two ends where it
    /// is long and the time said to the second, so the line stays
    /// under 240 characters whatever fills it.
    fn not_yet(line: &Line, id: &str, at: jiff::Timestamp, returning: bool) -> String {
        let ((session, id), at) = (Self::said_short(line, id), at.strftime("%H:%M:%SZ"));
        if returning {
            return format!(
                "{session} isn't regrown yet: this node began after its hold {id} did and \
                 has seen no session in it, and one that lives tries a new node again \
                 within {} s. No regrow ends its hold before {at}; ask again after that",
                RETURNS_WITHIN.as_secs()
            );
        }
        format!(
            "{session} isn't regrown yet: the program in its hold {id} hasn't presented and \
             the node hasn't judged it: it does at {} s where the program stands still, \
             later where it works. It looks next at {at}; ask again after that",
            NOT_PRESENTING_AFTER.as_secs()
        )
    }

    /// Whether the begin of `line` would be refused for what is read
    /// before any hold is ended: the person's stop of agents' starts,
    /// which holds the return of a session that ran in a fence and
    /// any regrow a cell or another machine's node asks, `by` saying
    /// who does, since either would begin a session at a time of
    /// its choosing; and a line whose tree or fence isn't believed.
    ///
    /// # Errors
    ///
    /// Which refuses it, so no hold is ended for a begin that can't
    /// follow.
    fn begins_within(&self, kept: &Kept, line: &Line, by: &Asks) -> Result<(), String> {
        let session = line.session.escape_debug();
        let agents = match (line.ran, by) {
            (Some(Kind::None), Asks::Cell(..)) => Some("a cell asks this regrow"),
            (Some(Kind::None), Asks::Far { .. }) => Some("another machine asks this regrow"),
            (Some(Kind::None), _) => None,
            _ => Some("it ran in a fence"),
        };
        if let Some(why) = agents.filter(|_| self.starts.stopped()) {
            return Err(format!(
                "{session} isn't regrown: {why}, so it is an agent's start, and the person \
                 has stopped agents' starts or whether they did can't be read. It waits \
                 for `mycelium starts resume`, which is the person's"
            ));
        }
        if line.ran.unwrap_or(Kind::Strict) != Kind::Strict && !kept.own(&line.id) {
            return Err(format!(
                "{session} isn't regrown: its line says it ran looser than strictly fenced, \
                 and another account than this node's could have written it"
            ));
        }
        tree_again::place(kept, line, self.starts_apart)
            .map(drop)
            .map_err(|why| format!("{session} isn't regrown: {why}"))
    }

    /// Waits, no longer than [`LET_GO_WITHIN`], until no record of
    /// `session` here says it lives: the start that begins it again
    /// is refused while one does, and the node lets a presence it
    /// kept standing go as it finds that presence's hold ended.
    async fn let_go_here(&self, session: &str) {
        let stands = || {
            (self.lock().state.sessions().iter()).any(|one| {
                one.machine == self.machine
                    && easing::id(one) == session
                    && one.state != State::Ended
            })
        };
        let until = tokio::time::Instant::now() + LET_GO_WITHIN;
        let (watching, mut events) = self.watch(None, 0);
        while stands() {
            if !matches!(
                tokio::time::timeout_at(until, events.recv()).await,
                Ok(Some(_))
            ) {
                break;
            }
        }
        self.unwatch(watching);
    }

    /// Counts a regrow of `session` set out on at `now`, where fewer
    /// than [`AN_HOUR_MOST`] were counted of it within the hour:
    /// each that came as far as ending a hold or asking a start,
    /// since each may have ended a hold, but for one that ended
    /// none and began none ([`Self::uncounted`]), which is taken
    /// out by the same instant.
    ///
    /// # Errors
    ///
    /// Where that many were, saying when the next may be asked.
    fn regrows_counted(&self, session: &str, now: Instant) -> Result<(), String> {
        let key = (self.held.clone(), session.to_owned());
        let oldest = book(|book| {
            let within = book.regrown.entry(key).or_default();
            within.retain(|at| now.duration_since(*at) < HOUR);
            if within.len() < AN_HOUR_MOST {
                within.push(now);
                return None;
            }
            within.first().copied()
        });
        let Some(oldest) = oldest else {
            return Ok(());
        };
        let waits = HOUR.saturating_sub(now.duration_since(oldest));
        let waits = i64::try_from(waits.as_secs())
            .unwrap_or(i64::MAX)
            .saturating_add(1);
        let after = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(waits);
        Err(format!(
            "{} isn't regrown: this node set out to regrow it {AN_HOUR_MOST} times within \
             the hour, and a session that keeps going is looked at before it is begun once \
             more. The next may be asked after {}",
            session.escape_debug(),
            after.strftime("%H:%M:%SZ")
        ))
    }

    /// Takes the regrow of `session` counted at `at` out of the
    /// hour's count ([`Self::regrows_counted`]): it ended no hold
    /// and its start began none, so it thrashed nothing, and a
    /// regrow refused so each time it is asked, as one whose folder
    /// is closed to this node, is still asked once that is mended.
    fn uncounted(&self, session: &str, at: Instant) {
        let key = (self.held.clone(), session.to_owned());
        book(|book| {
            let within = book.regrown.entry(key).or_default();
            if let Some(counted) = within.iter().position(|one| *one == at) {
                within.remove(counted);
            }
        });
    }

    /// Ends each of the holds `ends` for the regrow of `session`, as
    /// an end asked of the node ends one, and answers the last
    /// ended, which the regrown session is told of. One already
    /// gone is no fault.
    ///
    /// # Errors
    ///
    /// Where a hold couldn't be ended, so nothing is begun beside
    /// the program it may still run.
    async fn ended_for(&self, session: &str, ends: Vec<String>) -> Result<Option<String>, String> {
        let mut last = None;
        for id in ends {
            book(|book| book.ended.insert((self.held.clone(), id.clone())));
            let (folder, held) = (self.held.clone(), id.clone());
            let ended = tokio::task::spawn_blocking(move || {
                hold::end::end(&folder, &held, hold::end::GRACE)
            })
            .await;
            match ended {
                Ok(Ok(_)) => {}
                Ok(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
                Ok(Err(error)) => {
                    return Err(format!(
                        "{session} isn't regrown: its hold {id}, whose program was not \
                         presenting, couldn't be ended: {error}"
                    ));
                }
                Err(error) => {
                    return Err(format!(
                        "{session} isn't regrown: the end of its hold {id} stopped: {error}"
                    ));
                }
            }
            said!(
                "the hold {id} of {session}, whose program was not presenting, was ended for \
                 its regrow"
            );
            last = Some(id);
        }
        Ok(last)
    }

    /// Tells the session regrown, by `address`, `words` as a steer
    /// from the machine, which starts its next turn and says by its
    /// `act` what it tells of. A line that kept no address tells
    /// nobody, and the log says one that couldn't be told.
    fn tell_regrown(&self, address: &str, words: &str) {
        if address.is_empty() {
            return;
        }
        let said = json!({
            "text": words,
            "at": jiff::Timestamp::now().to_string(),
            "from": handover::FROM,
        });
        let told = Steer::new(address, &said).and_then(|mut steer| {
            // The act is this node's alone to lay: no asker's steer may
            // name it, so it is no act a steer is made with.
            steer.body.insert("act".to_owned(), json!("regrown"));
            steer
                .deliver(&self.steers)
                .map_err(|error| error.to_string())
        });
        if let Err(error) = told {
            said!(
                "{} can't be told that it was regrown: {error}",
                address.escape_debug()
            );
        }
    }
}
