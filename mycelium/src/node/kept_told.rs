//! What a node tells of the sessions it keeps a line of, and of
//! those it holds and keeps none of
//! ([`crate::wire::Request::HoldsKept`]).
//!
//! The lines a node keeps of its holds ([`super::comes_back`]) say
//! what a boot would bring back, and after one what it ended that is
//! not back yet. Until 10 December 2026 they were read by nothing
//! but the node: on a room their folder is its account's alone, so a
//! hand about to put a boot to the person could not say which
//! sessions would come back by themselves, nor which would not. So
//! the node says each, with how it stands in one of five words a
//! shell acts on ([`KeptHold`]), and asking begins, keeps and takes
//! away nothing.

use std::collections::HashSet;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use super::comes_back::{Again, Line};
use super::{Shared, returning, stands, views};
use crate::carry::easing;
use crate::declared::Kind;
use crate::hold;
use crate::record::{Returns, Session};
use crate::store::Store;
use crate::wire::KeptHold;

/// What the log says once, and a row whose session waits says, of a
/// node started to begin no session again after a boot.
const BEGINS_NONE: &str = "this node was started to begin no session again after a boot \
                           (--boot-begins-none): each one the boot before this one ended is \
                           kept and told, and none is begun until a hand begins it";

/// Whether a node begins again the sessions the boot before it
/// ended: as it does unless it was started to begin none, which a
/// machine is whose shell brings its person's sessions back itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AfterBoot {
    /// It begins each at its first look.
    #[default]
    Begins,
    /// It begins none: each is kept and told, and a hand begins it.
    BeginsNone,
}

impl AfterBoot {
    /// What a node told `none`, that it begins none, does.
    #[must_use]
    pub fn of(none: bool) -> Self {
        if none { Self::BeginsNone } else { Self::Begins }
    }
}

/// The hold among `lying` that `session` was begun again in: said
/// only where exactly one names it, by the very word
/// ([`hold::turn::names`]), and is no view of a host's session.
///
/// What it gives: a hand that joins the hold said joins the program
/// that runs this session, never one another session chose that
/// only names it loosely, and never one of two.
pub(super) fn begun_in(session: &str, lying: &[hold::Held]) -> Option<String> {
    let mut naming =
        (lying.iter()).filter(|one| !views(one) && hold::turn::names(&one.command, session));
    let one = naming.next().filter(|_| naming.next().is_none())?;
    Some(one.id.clone())
}

/// What `line` tells one that asks which holds this node keeps
/// ([`Shared::holds_kept_told`]), in `boot`, with `lying` the holds
/// that lie here: none for a line of this boot whose hold lies here
/// no more, which a look takes away or marks as ended. A line an
/// earlier boot left is told by what it keeps of this boot's ask:
/// begun where that ask says no why; refused for good where it
/// says a why and counts no wait; and waiting where it was not
/// asked in this boot or its refusal may pass; each with the hold
/// that resumes it now, where one does ([`begun_in`]), its node's
/// or one another began. Who begins it is laid on by the one that
/// asks ([`Shared::who_begins`]). One not asked in this boot is
/// told with why, `unasked`, in place of what an earlier boot's ask
/// left on it.
fn told(line: Line, boot: &str, lying: &[hold::Held], unasked: &str) -> Option<KeptHold> {
    let asked = line.again.as_ref().filter(|again| again.boot == boot);
    let again = if asked.is_none() && line.boot != boot {
        Some(serde_json::json!({"why": unasked}))
    } else {
        (line.again.as_ref()).and_then(|again| serde_json::to_value(again).ok())
    };
    let (state, hold, was) = if line.boot == boot {
        if !lying.iter().any(|one| one.id == line.id) {
            return None;
        }
        (KeptHold::STANDS, Some(line.id.clone()), None)
    } else {
        let state = match line.again.as_ref().filter(|again| again.boot == boot) {
            Some(Again { why: None, .. }) => KeptHold::ASKED,
            Some(Again { waits: 0, .. }) => KeptHold::FAILED,
            _ => KeptHold::WAITS,
        };
        let hold = begun_in(&line.session, lying);
        (state, hold, Some(line.id.clone()))
    };
    Some(KeptHold {
        session: line.session,
        address: line.address,
        quest: line.quest,
        hold,
        was,
        folder: line.folder,
        parked: line.parked,
        boot: Some(line.boot),
        again,
        state: state.to_owned(),
        begins: None,
        cause: None,
        ran: None,
    })
}

/// What is told of `hold`, which this node keeps no line of, for the
/// session `session` it holds, standing there as `present` where one
/// stands there.
fn unkept(hold: &hold::Held, session: String, present: Option<&Session>) -> KeptHold {
    KeptHold {
        session,
        address: present.map(|one| one.address.clone()).unwrap_or_default(),
        quest: present.and_then(|one| one.quest.clone()),
        hold: Some(hold.id.clone()),
        was: None,
        folder: hold.folder.clone(),
        parked: hold.parked,
        boot: None,
        again: None,
        state: KeptHold::UNKEPT.to_owned(),
        begins: None,
        cause: None,
        ran: None,
    }
}

/// How a refusal of what this node keeps ends where no call of
/// mycelium's mends what is wrong: it says so, and who is told of
/// it ([`crate::acts::TELLS`]), never the person by default.
///
/// What it gives: one refused reads what to do next in the refusal
/// itself, and tries no call that can't work.
fn unmended() -> String {
    format!("no call of mycelium's mends that: {}", crate::acts::TELLS)
}

/// How a refusal for the folder of this node's lines ends: by
/// `what` makes that folder one the node keeps lines in again, that
/// the node judges it at each ask, and then as [`unmended`]. The
/// ask doesn't say who made it, and at a node's own socket that may
/// be the person at a prompt, whom the folder's mending serves.
///
/// What it gives: one refused for the folder reads what mends it,
/// and that asking again after is how to know it is mended.
fn mended_by(what: &str) -> String {
    format!(
        "what mends it is that folder {what}; it is judged anew at each ask, and {}",
        unmended()
    )
}

/// Whether `word`, read from a hold's command, is an id by its
/// shape: letters, digits and `. _ -`, at most as many as an ask
/// names a session by.
///
/// What it gives: a starter's sentence written after `--session`
/// is told to nobody as a session's id.
fn shaped(word: &str) -> bool {
    (1..=crate::wire::Secret::SESSION_MOST).contains(&word.len())
        && (word.bytes()).all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

impl<S: Store> Shared<S> {
    /// Each session this node keeps a line of and how it stands now
    /// ([`KeptHold`]), in the order their holds began, and after
    /// them each session a hold here holds with no line
    /// ([`Self::holds_unkept_told`]). Asking it begins, keeps and
    /// takes away nothing.
    ///
    /// What it gives: a hand, or a shell, reads what a boot would
    /// bring back and what it would not, and what the boot before
    /// this one ended that is not back yet, without reading the
    /// folder, which on an agents' machine is the node's account's alone.
    ///
    /// # Errors
    ///
    /// In words, where this boot's id or the lines can't be read, or
    /// the folder this node was told to keep them in isn't there, so
    /// that no empty answer is read as nothing being kept. Each ends
    /// by what its asker does next: the boot's id is read anew at
    /// each ask, so that one names the ask again; the other two say
    /// what mends them ([`mended_by`]), and all three that no call
    /// of mycelium's does and who is told ([`unmended`]).
    pub(super) fn holds_kept_told(&self) -> Result<Vec<KeptHold>, String> {
        let folder = self.kept_holds();
        let boot = crate::store::folders::boot_id().ok_or_else(|| {
            format!(
                "this boot's id can't be read, so a line kept in this boot can't be told from \
                 one an earlier boot left: it is read anew at each ask, so `mycelium --realm \
                 {} holds kept` asked again may be answered, and where it isn't, {}",
                self.realm,
                unmended()
            )
        })?;
        let unread = |error| {
            format!(
                "the lines kept in {} can't be read: {error}; {}",
                folder.name(),
                mended_by(
                    "held as its node's account's alone, open to no group and no other, and \
                     one it can list"
                )
            )
        };
        if folder.unmade().map_err(unread)? {
            return Err(format!(
                "the folder {} this node was told to keep the lines of its holds in isn't \
                 there, so it keeps none and no session here comes back after a boot; {}",
                folder.name(),
                mended_by(
                    "made again as its node's account's alone, open to no group and no other, \
                     which the node does with the next line it keeps where the folder above \
                     it is there"
                )
            ));
        }
        let (mut lines, _) = folder.read().map_err(unread)?;
        lines.sort_by(|one, other| (&one.since, &one.id).cmp(&(&other.since, &other.id)));
        let lying = hold::held(&self.held);
        let kept: HashSet<String> = (lines.iter())
            .filter(|line| line.boot == boot)
            .map(|line| line.id.clone())
            .collect();
        let ended: Vec<Line> = (lines.iter().filter(|line| line.boot != boot))
            .cloned()
            .collect();
        let twice = returning::kept_twice(&folder, &ended);
        let mut runs = returning::Runs::new();
        let tells = |line: Line| {
            let kept = (
                line.ran.unwrap_or(Kind::Strict),
                twice.contains(&line.session),
            );
            let (_, unasked) = self.waits_on(&line, kept.1);
            let mut told = told(line, &boot, &lying, &unasked)?;
            let state = match told.state.as_str() {
                KeptHold::ASKED => Returns::Asked,
                KeptHold::FAILED => Returns::Failed,
                KeptHold::WAITS => Returns::Waits,
                _ => return Some(told),
            };
            (told.begins, told.cause) = self.who_begins(state, kept, &mut runs);
            told.ran = told.begins.map(|_| kept.0);
            Some(told)
        };
        let mut said: Vec<KeptHold> = lines.into_iter().filter_map(tells).collect();
        let unkept = self.holds_unkept_told(&lying, &kept, &said);
        said.extend(unkept);
        Ok(said)
    }

    /// Whether this node was started to begin no session again
    /// after a boot, which the log says once while it runs.
    ///
    /// What it gives: a machine whose shell brings its person's
    /// sessions back itself can run a build that begins them, with
    /// that begin off, and its log says why none came back.
    pub(super) fn begins_none(&self) -> bool {
        let none = self.after_boot == AfterBoot::BeginsNone;
        if none && self.unreadable.first(BEGINS_NONE) {
            said!("{BEGINS_NONE}");
        }
        none
    }

    /// What `line`, one an earlier boot left that this boot's looks
    /// haven't asked, waits on, in words a person can act on: that
    /// another line keeps its session too, where `twice` says so,
    /// as the lines themselves show it
    /// ([`super::line_kept::keepers_of`]); else the cause the last
    /// look said held it back, read from what the node remembers
    /// of that look ([`super::begins_again::Pace`]); else the
    /// node's next look, which begins every one. First in
    /// a few words read cold, which name nothing, as the session's
    /// row says it ([`super::returning`]); then whole.
    ///
    /// What it gives: a hand reading `holds kept` after a boot reads
    /// why a session isn't back yet, where it read `waits` and no
    /// more.
    pub(super) fn waits_on(&self, line: &Line, twice: bool) -> (&'static str, String) {
        let pace = &self.begun_again;
        let held = pace.held.lock().unwrap_or_else(PoisonError::into_inner);
        let (short, whole) = if self.after_boot == AfterBoot::BeginsNone {
            (
                "its machine's node begins no session after a restart: a hand begins it",
                BEGINS_NONE.to_owned(),
            )
        } else if twice {
            (
                "two kept records name this session, so its node begins neither: a hand \
                 begins it",
                "another line keeps this session as its own, and nothing here tells which \
                 hold it stood in, so no look begins it while both stand: a hand begins it, \
                 and the look that finds its hold lets both lines go"
                    .to_owned(),
            )
        } else if pace.stopped.load(Ordering::Acquire) && line.ran != Some(Kind::None) {
            (
                "agents' starts are stopped on its machine",
                "it ran in a fence, and the person stopped agents starting sessions or \
                 whether they did can't be read: it is begun at the look that finds agents' \
                 starts resumed"
                    .to_owned(),
            )
        } else if pace.short.load(Ordering::Acquire) {
            (
                "its machine is short of memory",
                "this machine has under a fifth of its memory free, or would once the \
                 sessions the last look began took theirs: it is begun at a look that finds \
                 more free"
                    .to_owned(),
            )
        } else if let Some(why) = held.as_ref() {
            (
                "its machine can't run a session right now",
                format!(
                    "this machine would run no session now: {why}; it is begun at the look \
                     that finds it so no longer"
                ),
            )
        } else {
            (
                "its machine's node hasn't begun it yet",
                "this node hasn't asked it yet: a look comes each minute and begins every \
                 session the boot before this one ended, one after another"
                    .to_owned(),
            )
        };
        (short, whole)
    }

    /// What is told of each hold among `lying` that `kept` holds no
    /// line of this boot for and that holds a session `said` tells
    /// nothing of: first each session of this machine that stands
    /// in one, and only then, for a hold none stands in, the one
    /// its command resumes ([`hold::turn::resumed`]) where that is
    /// an id by its shape ([`shaped`]) and nothing told it yet. A
    /// hold that holds no session is told by nothing. A hold begun
    /// within the minute is told so until the next look keeps its
    /// line.
    ///
    /// A command is its starter's own words. Read in the holds'
    /// order, as until a security reader's row of 10 December 2026,
    /// a hold nobody stood in that named a session standing in a
    /// later hold took that session's one telling, with its own id
    /// and folder.
    ///
    /// What it gives: the sessions a boot would NOT bring back are
    /// said by the node, where a hand listed them by reading every
    /// hold against every line, and the hold said for a session that
    /// stands in one is that one, whatever another's command names.
    fn holds_unkept_told(
        &self,
        lying: &[hold::Held],
        kept: &HashSet<String>,
        said: &[KeptHold],
    ) -> Vec<KeptHold> {
        let sessions = self.lock().state.sessions();
        let here = |one: &&Session| one.machine == self.machine && stands(one);
        let mut told: Vec<KeptHold> = Vec::new();
        let mut empty: Vec<&hold::Held> = Vec::new();
        for hold in lying.iter().filter(|hold| !kept.contains(&hold.id)) {
            let in_it = (sessions.iter())
                .filter(here)
                .filter(|one| one.held.as_deref() == Some(hold.id.as_str()));
            let mut found = false;
            for each in in_it {
                found = true;
                let tells = |one: &KeptHold| one.session == easing::id(each);
                if !said.iter().chain(&told).any(tells) {
                    told.push(unkept(hold, easing::id(each).to_owned(), Some(each)));
                }
            }
            if !found {
                empty.push(hold);
            }
        }
        for hold in empty {
            let named = hold::turn::resumed(&hold.command).filter(|id| shaped(id));
            if let Some(session) = named
                && !said.iter().chain(&told).any(|one| one.session == session)
            {
                told.push(unkept(hold, session, None));
            }
        }
        told
    }
}
