//! The sessions a boot ended, begun again by the node that held them.
//!
//! A boot ends every hold on a machine. The node keeps a line of each
//! hold where a boot can't take it ([`super::comes_back`]), and until
//! 10 December 2026 nothing read those lines afterwards: each session
//! stayed ended until a hand began it again. So at each look the node
//! reads the lines of an earlier boot and begins their sessions again
//! ([`Shared::begin_kept_again`]), each held, with no window, as pi's
//! bare resume of it in the folder it ran in and the fence it ran in,
//! on the model it ran on where its line keeps one.
//!
//! A line whose cell lives or left is let go and begins nothing: its
//! session was carried from here since its hold began, stands on
//! another machine or runs here already, a hold here resumes it
//! already, or another session stands by its address
//! ([`Shared::lives_or_left`]). A carry ordered
//! before its hold began is one it came back from, and one ordered
//! since counts however long ago, for as long as the record of
//! carries shows it ([`Shared::left_since`]). Of the rest a look
//! begins at most [`BEGUN_EACH`], one after another, those that ran before those
//! that were parked and the longest held first, and none while the
//! machine is short of memory ([`Shared::short_of_memory`]), which is
//! read before each. A parked one is begun as the others are: the
//! holder that would have woken it went with the boot.
//!
//! Each line is asked once a boot, whatever comes of it: what was
//! asked is kept on the line with the boot it was asked in
//! ([`Again`]), and a start that fails is said in the log with why
//! and asked no more until the machine next boots. The node says
//! nothing to a session it begins.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::comes_back::{Again, Kept, Line};
use super::{
    BroughtBack, Processes, Shared, Vouched, answered, ended, moved_on, shown_since, stands, starts,
};
use crate::carry::{easing, kept};
use crate::declared::Kind;
use crate::hold;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{Answer, By, Request, Response};

/// The most sessions a look begins again. A look comes each minute,
/// so a machine that held eighteen has asked each of them within six
/// minutes of its node's first look, and no session is begun beside
/// more than two others.
const BEGUN_EACH: usize = 3;

/// What the log says where a look begins none for want of memory,
/// once until a look finds enough.
const SHORT: &str = "this machine has under a fifth of its memory free, so no session the boot \
                     before this one ended is begun again at this look: each waits for a look \
                     that finds more free";

/// Why a line that keeps a fence looser than strict begins nothing
/// where another account could have written it.
const OPEN: &str = "its line says it ran looser than strictly fenced, and the line or its \
                    folder could be written by another account than this node's, so it is \
                    believed in nothing";

/// Why a line whose session or model is no plain name begins nothing.
const UNNAMED: &str = "its line names no session by an id's letters alone, so no start of it \
                       would be pi's bare resume";

/// What paces the node's beginning of sessions again: one look at a
/// time, and each line asked once by this run of the node, whether
/// or not what was asked could be kept on it.
#[derive(Debug, Default)]
pub(super) struct Pace {
    /// Whether a look is beginning sessions now.
    looking: AtomicBool,
    /// The holds whose lines this run of the node asked of.
    asked: Mutex<HashSet<String>>,
    /// Whether the log was told the machine is short of memory since
    /// a look last found it wasn't.
    short: AtomicBool,
    /// The sessions the log was told two lines keep.
    twice: Mutex<HashSet<String>>,
}

/// Lets the next look begin sessions once this one is over, however
/// it ends.
struct Looking(Arc<Pace>);

impl Drop for Looking {
    fn drop(&mut self) {
        self.0.looking.store(false, Ordering::Release);
    }
}

impl<S: Store> Shared<S> {
    /// Begins again the sessions the boot before this one ended, as
    /// this file opens by saying, on a task of its own beside the
    /// node's loop; nothing where the look before is still beginning
    /// its own.
    pub(super) fn begin_kept_again(&self) {
        if self.begun_again.looking.swap(true, Ordering::AcqRel) {
            return;
        }
        let looking = Looking(self.begun_again.clone());
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let node = self.clone();
        drop(runtime.spawn(async move {
            let _looking = looking;
            node.begin_again().await;
        }));
    }

    /// One look's beginning of sessions again. Nothing is read or
    /// asked at a look that can't tell this boot's id, list the
    /// lines, or read which sessions were carried from here.
    async fn begin_again(&self) {
        let Some(boot) = crate::store::folders::boot_id() else {
            return;
        };
        let kept = self.kept_holds();
        let Ok(lines) = kept.lines() else {
            return;
        };
        let asked = |line: &Line| {
            let asked = self.begun_again.asked.lock();
            let asked = asked.unwrap_or_else(PoisonError::into_inner);
            asked.contains(&line.id)
        };
        let ended: Vec<Line> = (lines.into_iter())
            .filter(|line| line.boot != boot)
            .collect();
        let mut due: Vec<Line> = (ended.iter())
            .filter(|line| !asked(line))
            .filter(|line| line.again.as_ref().is_none_or(|again| again.boot != boot))
            .cloned()
            .collect();
        if due.is_empty() {
            return;
        }
        let Ok(left_since) = self.left_since() else {
            return;
        };
        due.sort_by(|one, other| {
            (one.parked, &one.since, &one.id).cmp(&(other.parked, &other.since, &other.id))
        });
        let mut begun = 0;
        for line in due {
            let sessions = self.lock().state.sessions();
            let left = Self::left(&line, &left_since);
            if let Some(why) = self.lives_or_left(&line, left, &sessions) {
                self.let_go(&kept, &line, &why);
                continue;
            }
            if self.kept_twice(&line, &ended) {
                continue;
            }
            if begun == BEGUN_EACH {
                break;
            }
            if self.short_of_memory() {
                if !self.begun_again.short.swap(true, Ordering::AcqRel) {
                    said!("{SHORT}");
                }
                break;
            }
            self.begun_again.short.store(false, Ordering::Release);
            begun += 1;
            let came = self.begin(&kept, &line).await;
            self.keep_asked(&kept, line, &boot, came);
        }
    }

    /// Why the session of `line` is begun nowhere again, where its
    /// cell lives or left: it `left`, carried from here
    /// ([`Self::left`]); or one of `sessions` is it, or stands by its
    /// address, running here or standing on another machine. A
    /// session of this machine counts only where it runs, since a
    /// park of an earlier boot still stands in what its presence
    /// says and nothing holds it. Or a hold here resumes it already,
    /// read by its command as a start relayed here reads the holds
    /// ([`hold::turn::resumes`]): a hand's own start of it since
    /// the boot, whose pi says no presence until it has read its
    /// log. A hold whose pi moved on to another session holds it
    /// no more ([`moved_on`]). The holds are read anew for each
    /// line, since each start before it took a while.
    ///
    /// What it gives: a session a window was opened on after a boot
    /// is begun by nothing beside that window.
    fn lives_or_left(&self, line: &Line, left: bool, sessions: &[Session]) -> Option<String> {
        if left {
            return Some("it was carried from here".to_owned());
        }
        let resumes = |held: &hold::Held| {
            hold::turn::resumes(&held.command, &line.session)
                && !moved_on(held, &line.session, sessions, &self.machine)
        };
        if let Some(held) = hold::held(&self.held).into_iter().find(resumes) {
            return Some(format!(
                "the hold {} here resumes it already",
                held.id.escape_debug()
            ));
        }
        let lives = |one: &&Session| {
            if one.machine == self.machine {
                matches!(one.state, State::Busy | State::Idle)
            } else {
                stands(one)
            }
        };
        let on = |one: &Session| {
            if one.machine == self.machine {
                "here".to_owned()
            } else {
                format!("on {}", one.machine.escape_debug())
            }
        };
        let mut living = sessions.iter().filter(lives);
        if let Some(one) = living.clone().find(|one| easing::id(one) == line.session) {
            return Some(format!("it runs {} already", on(one)));
        }
        living
            .find(|one| one.address.eq_ignore_ascii_case(&line.address))
            .map(|one| {
                format!(
                    "another session, {}, stands by its address {} {}",
                    easing::id(one).escape_debug(),
                    line.address.escape_debug(),
                    on(one)
                )
            })
    }

    /// Whether the session of `line` left this machine by a carry and
    /// didn't come back to the hold the line is of: `since` holds
    /// when its newest carry from here was ordered
    /// ([`Self::left_since`]), and that wasn't before the hold began.
    /// A carry ordered before it is one the session came back from,
    /// since it stood in the hold after. One whose hold's beginning
    /// can't be read is held to have left: a session begun twice is
    /// worse than one a hand must begin.
    fn left(line: &Line, since: &HashMap<String, jiff::Timestamp>) -> bool {
        let Some(carried) = since.get(&line.session) else {
            return false;
        };
        let began = line.since.parse::<jiff::Timestamp>().ok();
        began.is_none_or(|began| *carried >= began)
    }

    /// When the newest carry of each session carried from here was
    /// ordered, of every carry the record of carries shows, however
    /// long ago. Which sessions are away is elsewhere read of the
    /// last hour alone ([`Self::carried_away`]), to tell a fresh end
    /// from a carry; a kept line outlives that hour, and a machine
    /// down for longer after a carry would begin here a session that
    /// runs where it went. Each carry is judged as that reading
    /// judges one ([`ended::carried`]): one refused, come back from
    /// or failed before any start was asked is none. A carry older
    /// than the record shows is none either.
    ///
    /// # Errors
    ///
    /// Where the carries can't be read, saying so.
    fn left_since(&self) -> Result<HashMap<String, jiff::Timestamp>, String> {
        let carries = kept::read(&self.carries, shown_since())
            .map_err(|error| format!("{}: {error}", self.carries_unread()))?;
        let runs_on = self.runs_on();
        let judge = |carry: &kept::Kept| {
            let mut seen = self.handed(carry);
            seen.runs_on = runs_on.get(carry.said("session")).cloned();
            kept::standing(carry, &seen)
        };
        let mut newest = HashMap::new();
        for carry in &carries {
            // Judged as of its own ordering, so its age rules it out of
            // nothing.
            let ordered = carry.at.as_millisecond();
            if ended::carried(std::slice::from_ref(carry), judge, ordered).is_empty() {
                continue;
            }
            let at = newest
                .entry(carry.said("session").to_owned())
                .or_insert(carry.at);
            *at = (*at).max(carry.at);
        }
        Ok(newest)
    }

    /// Whether another line among `ended`, those an earlier boot
    /// left, keeps the session of `line` as its own. A line's session
    /// is what the session in its hold said of itself, so two holds
    /// saying one id are one session and one that took its name, and
    /// nothing here tells which: neither is begun until one line
    /// stands alone, which the log says once for the session.
    fn kept_twice(&self, line: &Line, ended: &[Line]) -> bool {
        let mut holds: Vec<&str> = (ended.iter())
            .filter(|other| other.session == line.session)
            .map(|other| other.id.as_str())
            .collect();
        holds.sort_unstable();
        if holds.len() < 2 {
            return false;
        }
        let told = self.begun_again.twice.lock();
        let mut told = told.unwrap_or_else(PoisonError::into_inner);
        if told.insert(line.session.clone()) {
            said!(
                "{}, which the boot before this one ended, isn't begun again while the lines \
                 of the holds {} each keep it as theirs: one session stood in one of them, \
                 and nothing here tells which",
                line.session.escape_debug(),
                holds.join(" and ")
            );
        }
        true
    }

    /// The folder the session of `line` is begun in: the folder it
    /// said it ran in, where that is the folder its hold's program
    /// started in or lies within it, and otherwise that folder. What
    /// a session says of its folder is its own word, and a start
    /// here is held to no folder but the one it names, so a session
    /// is begun nowhere its hold didn't already reach.
    fn begun_in(line: &Line) -> PathBuf {
        let within = |cwd: &&PathBuf| {
            cwd.starts_with(&line.folder)
                && !cwd.components().any(|part| part == Component::ParentDir)
        };
        (line.cwd.as_ref().filter(within)).map_or_else(|| line.folder.clone(), Clone::clone)
    }

    /// Whether this machine has under a fifth of its memory free, as
    /// its kernel's `meminfo` says, the share under which the node
    /// judges a machine short of it (`room::felt`). One whose kernel
    /// says neither, as a Mac's, is never judged short, so there the
    /// number a look begins is the only pace.
    fn short_of_memory(&self) -> bool {
        let Processes::Folder(procs) = self.processes.kernel() else {
            return false;
        };
        let Ok(meminfo) = fs::read_to_string(procs.join("meminfo")) else {
            return false;
        };
        let read = |name: &str| {
            meminfo.lines().find_map(|line| {
                let kib = line.strip_prefix(name)?.trim().strip_suffix("kB")?;
                kib.trim().parse::<u64>().ok()
            })
        };
        match (read("MemAvailable:"), read("MemTotal:")) {
            (Some(free), Some(total)) => free.saturating_mul(5) < total,
            _ => false,
        }
    }

    /// Asks this node for the start that begins the session of `line`
    /// again, and answers the hold it started as, or why nothing
    /// was started. The start is pi's bare resume of the session
    /// ([`Self::reopening`]), in the folder its line says it ran in
    /// ([`Self::begun_in`]) and declaring the fence its line says it ran in, strict where
    /// it says none. It is asked as an agent in that fence whose
    /// starts count toward the session itself, and as the person
    /// where the line says it ran in no fence, since only the
    /// person's start runs in none. A line saying anything looser
    /// than strict is believed only where no other account could
    /// have written it ([`Kept::own`]). The start is booked as the
    /// node's own bringing back of a session nobody is known to have
    /// started ([`BroughtBack`]).
    async fn begin(&self, kept: &Kept, line: &Line) -> Result<String, String> {
        let ran = line.ran.unwrap_or(Kind::Strict);
        if ran != Kind::Strict && !kept.own(&line.id) {
            return Err(OPEN.to_owned());
        }
        let (pairs, _) = line.flags.as_chunks::<2>();
        let model = pairs.iter().find(|pair| pair[0] == "--model");
        let mut start = self.reopening(&line.session, ran, Some(Self::begun_in(line)));
        start.command.extend(model.into_iter().flatten().cloned());
        if starts::reopens(&start.command) != Some(line.session.as_str()) {
            return Err(UNNAMED.to_owned());
        }
        let (by, charged) = match ran {
            Kind::None => (By::Person, None),
            fenced => (By::Agent(fenced), Some(line.session.clone())),
        };
        let mut asking = self.clone();
        asking.client = None;
        asking.client_started = None;
        asking.vouched = Some(Arc::new(Vouched {
            by,
            charged,
            unfenced: None,
            sprouted_from: None,
        }));
        asking.brings_back = Some(Arc::new(BroughtBack {
            command: start.command.clone(),
            session: line.session.clone(),
            starter: None,
        }));
        match answered(&asking, Ok(Request::Start(start))).await {
            Answer::Ok(Response::Started(started)) => Ok(started.held),
            Answer::Ok(other) => Err(format!("its start was answered {other:?}")),
            Answer::Err(why) => Err(why),
            Answer::Refused(refused) => Err(refused.why),
        }
    }

    /// Keeps on `line` that its session was asked to begin again in
    /// `boot`, with why nothing began where `came` says so, and says
    /// in the log what came of it. The line is asked no more by this
    /// run of the node whether or not that could be kept.
    fn keep_asked(&self, kept: &Kept, line: Line, boot: &str, came: Result<String, String>) {
        let asked = self.begun_again.asked.lock();
        let mut asked = asked.unwrap_or_else(PoisonError::into_inner);
        asked.insert(line.id.clone());
        drop(asked);
        let session = line.session.escape_debug().to_string();
        match &came {
            Ok(held) => said!(
                "began {session} again as the hold {held}: the boot before this one ended it \
                 in the hold {}",
                line.id
            ),
            Err(why) => said!(
                "{session}, which the boot before this one ended in the hold {}, isn't begun \
                 again, and isn't asked again before this machine next boots: {why}",
                line.id
            ),
        }
        let again = Again {
            boot: boot.to_owned(),
            at: jiff::Timestamp::now().to_string(),
            why: came.err(),
        };
        let asked = Line {
            again: Some(again),
            ..line
        };
        if let Err(error) = kept.keep(&asked) {
            said!(
                "that {session} was asked to begin again can't be kept on its line, so a node \
                 started again before this machine next boots asks it once more: {error}"
            );
        }
    }

    /// Takes `line` away, the log saying `why` its session is begun
    /// nowhere again; one that can't be taken away is said once.
    fn let_go(&self, kept: &Kept, line: &Line, why: &str) {
        let session = line.session.escape_debug();
        match kept.take_away(&line.id) {
            Ok(()) => said!(
                "{session}, which the boot before this one ended in the hold {}, isn't begun \
                 again and its line is let go: {why}",
                line.id
            ),
            Err(error) => {
                let unkept = format!(
                    "the line of the hold {}, whose session isn't begun again, can't be taken \
                     away: {error}",
                    line.id
                );
                if self.unreadable.first(&unkept) {
                    said!("{unkept}");
                }
            }
        }
    }
}
