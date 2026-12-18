//! The windows here that joins of sessions on other machines run in,
//! as each join says its own ([`crate::wire::Request::Joined`]): a
//! session elsewhere is listed in the window of the newest join of it
//! that stands, for as long as that join's connection to this node
//! does, and in none otherwise. Only this machine's processes say
//! them, at this node's own socket, and no link carries one, since a
//! window is gone to on its own machine.
//!
//! A join of a conversation a pi host on this machine holds may say
//! its own too. It places nothing, since a session here keeps the
//! window its holder or its own presence says, and it takes no
//! window from a join of a session elsewhere. It is counted
//! ([`Standing::hosted`]): such a conversation runs in no hold of
//! its own, so nothing else on its machine counts the terminals on
//! it. A view of it from another machine joins through its host
//! too, by the command that machine's link key runs here, and says
//! its own as any does ([`crate::viewed`]). A join the node was
//! never told of, or was told of before it began, it can't count,
//! and of a conversation such a one may stand on it never says
//! that none does ([`super::uncounted`]).
//!
//! A join may say it is a view from another machine, and whether
//! that machine said it is the person's ([`Afar`]). Such views are
//! counted apart from this machine's own joins, [`MOST_FROM_ONE`]
//! from one machine and [`MOST`] from all, so no key's views take
//! the place of the joins here. One none said whose may be
//! an agent's, whose view is nobody's: while it stands the node
//! says no count of its conversation ([`Standing::hosted`]).
//!
//! A portal showing a cloud room's cell sent the talk line to nobody
//! on 9 December 2026: the node listed no session of another machine
//! in any window here, so nothing could say which cell it showed.

use std::path::{Path, PathBuf};

pub(super) mod back;

use tokio::io::BufReader;

use super::uncounted::{Hosted, Told, Uncounted};
use super::{Shared, asker, write};
use crate::acts::TELLS;
use crate::record::{Session, Window};
use crate::store::Store;
use crate::wire::{Afar, Joined, Reply, Response};

/// The most joins of this machine's own a node keeps, and the most
/// views from other machines beside them: past either one more of
/// its kind is refused in words.
pub const MOST: usize = 256;

/// The most views a node counts at once that one machine's link key
/// asked: past it one more from that machine is refused in words,
/// so no one key's views take the place of every other's.
pub const MOST_FROM_ONE: usize = 64;

/// The longest any word of a join may be, in bytes, and the window it
/// says as written: a holder's frame, which carries a window joined
/// to it whole, holds no more.
pub const LONGEST: usize = u16::MAX as usize;

/// Which session a join joins on its machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Joins {
    /// One a holder there keeps, by its held id.
    Held(String),
    /// A conversation within a pi host there.
    Hosted {
        /// The host's key.
        host: String,
        /// The conversation's id.
        conversation: String,
    },
}

impl Joins {
    /// The session a join's ask names: a held id alone, or a host and a
    /// conversation together.
    pub fn named(
        held: Option<String>,
        host: Option<String>,
        conversation: Option<String>,
    ) -> Result<Self, String> {
        match (held, host, conversation) {
            (Some(id), None, None) => Ok(Self::Held(id)),
            (None, Some(host), Some(conversation)) => Ok(Self::Hosted { host, conversation }),
            _ => Err("a join names a held id, or a host and a conversation".to_owned()),
        }
    }

    fn is(&self, session: &Session) -> bool {
        match self {
            Self::Held(id) => session.held.as_deref() == Some(id),
            Self::Hosted { host, conversation } => {
                session.host.as_deref() == Some(host)
                    && session.conversation.as_deref() == Some(conversation)
            }
        }
    }
}

/// One join that stands, by the key its connection was given.
#[derive(Debug, Clone)]
struct Join {
    key: u64,
    on: String,
    joins: Joins,
    window: Window,
    /// The number of the process that said it, where one was told.
    teller: Option<i32>,
    /// Where it is from and whose, of a view from another machine.
    afar: Option<Afar>,
}

impl Join {
    /// This join as the file of those told keeps it, where it is of
    /// a conversation hosted on `here`.
    fn told(&self, here: &str) -> Option<Told> {
        let Joins::Hosted { host, conversation } = &self.joins else {
            return None;
        };
        (self.on == here).then(|| Told {
            host: host.clone(),
            conversation: conversation.clone(),
            process: self.teller,
        })
    }
}

/// A conversation hosted on this node's machine whose last join
/// left, and when.
#[derive(Debug, Clone)]
struct Left {
    joins: Joins,
    at: jiff::Timestamp,
}

/// The joins that stand now.
#[derive(Debug, Default)]
pub struct Standing {
    joins: Vec<Join>,
    /// Each conversation hosted on this node's machine whose last
    /// join left since this node began, newest last, [`MOST`] at
    /// most: the oldest goes first, and of one gone nothing is said
    /// ([`Standing::hosted`]). One joined again since keeps its
    /// place, unread while a join of it stands. None is kept of one
    /// a join this node can't count may stand on.
    left: Vec<Left>,
    /// The joins of conversations hosted here that it can't count.
    uncounted: Uncounted,
    next: u64,
    /// How many times the joins have changed, so a judgement of the
    /// sessions knows whether those it kept were placed by these.
    changed: u64,
}

impl Standing {
    /// No join standing, as a node beginning in `boot` holds them,
    /// with what `file` says the nodes before it were told of the
    /// conversations hosted here, each of `hosted` untold where
    /// none kept it ([`Uncounted::began`]).
    #[must_use]
    pub fn began(
        file: PathBuf,
        boot: Option<String>,
        hosted: impl FnOnce() -> Vec<Hosted>,
    ) -> Self {
        Self {
            uncounted: Uncounted::began(file, boot, hosted),
            ..Self::default()
        }
    }

    /// The same, as the node of `realm` begins: by its own file
    /// beside `carries`, in this boot, each conversation the
    /// presences in `store` say a host here holds untold where no
    /// node kept that file.
    #[must_use]
    pub fn beside(carries: &Path, realm: &str, store: &impl Store) -> Self {
        let file = carries.with_file_name(format!("joins-{realm}.json"));
        let hosted = || Hosted::among(&store.presences());
        Self::began(file, crate::store::folders::boot_id(), hosted)
    }

    /// Keeps a join of `joins` on `on` from `window`, said by the
    /// process `teller` and joined `at`, answering its key, or why
    /// it is refused. One of a conversation hosted on `here`, this
    /// node's machine, is written to the file of those told before
    /// this answers, and is no longer owed where it was.
    ///
    /// # Errors
    ///
    /// Where [`MOST`] of this machine's own stand already.
    pub fn join(
        &mut self,
        said: (String, Joins, Window),
        who: (Option<i32>, &str),
        at: jiff::Timestamp,
    ) -> Result<u64, String> {
        let own = self.joins.iter().filter(|join| join.afar.is_none());
        if own.count() >= MOST {
            return Err(format!(
                "this node keeps the windows of {MOST} joins at most, and {MOST} stand"
            ));
        }
        Ok(self.stand(said, None, who, at))
    }

    /// Keeps, as [`Self::join`] keeps a join, a view from another
    /// machine that says of itself what `afar` does, counted apart
    /// from this machine's own joins. A refusal says the machine
    /// back, so what asks holds it to a machine's shape first.
    ///
    /// # Errors
    ///
    /// Where [`MOST_FROM_ONE`] views from its machine stand
    /// already, or [`MOST`] from every machine.
    pub fn view(
        &mut self,
        afar: Afar,
        said: (String, Joins, Window),
        who: (Option<i32>, &str),
        at: jiff::Timestamp,
    ) -> Result<u64, String> {
        let far = || self.joins.iter().filter_map(|join| join.afar.as_ref());
        let from = &afar.machine;
        if far().filter(|view| view.machine == *from).count() >= MOST_FROM_ONE {
            return Err(format!(
                "this node counts {MOST_FROM_ONE} views at most that one machine's link key \
                 asked, and {MOST_FROM_ONE} asked from {from} stand. {ENDS}: {TELLS}"
            ));
        }
        if far().count() >= MOST {
            return Err(format!(
                "this node counts {MOST} views at most that link keys asked, and {MOST} \
                 stand. {ENDS}: {TELLS}"
            ));
        }
        Ok(self.stand(said, Some(afar), who, at))
    }

    /// Stands the join `said`, a view from another machine where
    /// `afar` says of what, told by `who`, and answers its key.
    fn stand(
        &mut self,
        (on, joins, mut window): (String, Joins, Window),
        afar: Option<Afar>,
        (teller, here): (Option<i32>, &str),
        at: jiff::Timestamp,
    ) -> u64 {
        window.joined_at = Some(at);
        let key = self.next;
        self.next += 1;
        self.changed += 1;
        let join = Join {
            key,
            on,
            joins,
            window,
            teller,
            afar,
        };
        let told = join.told(here);
        self.joins.push(join);
        if let Some(told) = told {
            self.uncounted.told_again(&told);
            self.keep(here);
        }
        key
    }

    /// The conversation a refused join of `joins` on `on` leaves
    /// untold, where it is of one hosted on `here`, this node's
    /// machine, and not every conversation hosted here is untold
    /// already.
    #[must_use]
    pub fn leaves_untold(&self, here: &str, on: &str, joins: &Joins) -> Option<Hosted> {
        let Joins::Hosted { host, conversation } = joins else {
            return None;
        };
        (on == here && !self.uncounted.all()).then(|| Hosted {
            host: host.clone(),
            conversation: conversation.clone(),
        })
    }

    /// Keeps that a join of `refused`, hosted on `here`, was
    /// refused: its view may stand and tells nothing more, so that
    /// conversation is untold from now ([`Uncounted::refused`]),
    /// `held` where a presence here says a host holds it.
    pub fn refused(&mut self, here: &str, refused: Hosted, held: bool) {
        if self.uncounted.refused(refused, held) {
            self.keep(here);
        }
    }

    /// Writes the file of the joins told of conversations hosted on
    /// `here` anew, by those that stand.
    fn keep(&mut self, here: &str) {
        let standing = self.joins.iter().filter_map(|join| join.told(here));
        self.uncounted.keep(standing.collect());
    }

    /// Lets go of what this node can't count of each conversation
    /// that `held`, those the presences on `here` say a host holds,
    /// no longer names: a join ends with its conversation.
    pub fn ended(&mut self, here: &str, held: &[Hosted]) {
        if self.uncounted.ended(held) {
            self.keep(here);
        }
    }

    /// Whether this node can't count some join, so what the
    /// presences here say is worth reading ([`Self::ended`]).
    #[must_use]
    pub fn owes(&self) -> bool {
        self.uncounted.any()
    }

    /// Lets go of the join keyed `key`, whose connection closed
    /// `at`, keeping when it left where it was the last to stand of
    /// a conversation hosted on `here`, this node's machine. A join
    /// of a conversation another machine hosts is counted by
    /// nothing here, and one that goes while others of its
    /// conversation stand is no last join, so neither leaves a
    /// time, nor takes the place of one that did. Nor does the
    /// last this node knows of where one it can't count may stand
    /// on that conversation still.
    pub fn leaves(&mut self, key: u64, here: &str, at: jiff::Timestamp) {
        let Some(place) = self.joins.iter().position(|join| join.key == key) else {
            return;
        };
        let left = self.joins.remove(place);
        self.changed += 1;
        let Some(told) = left.told(here) else {
            return;
        };
        self.keep(here);
        let Join { on, joins, .. } = left;
        let stands = |join: &Join| join.on == on && join.joins == joins;
        let counted = !self.uncounted.of(&told.host, &told.conversation);
        if counted && !self.joins.iter().any(stands) {
            self.left.retain(|left| left.joins != joins);
            if self.left.len() >= MOST {
                self.left.remove(0);
            }
            self.left.push(Left { joins, at });
        }
    }

    /// How the joins said here of `conversation`, which the pi host
    /// `host` on `here` holds, stand: how many do now, and when the
    /// last left where none does. None where no join of it has said
    /// its own since this node began, or as many as [`MOST`] other
    /// conversations' last joins have left since its own did: a
    /// join from before joins said theirs says none, and a node
    /// can't tell that from no join. None too where none stands
    /// that this node knows of and one it can't count may
    /// ([`Uncounted::of`]): it never says nobody is there of that.
    /// And None while a view of it from another machine stands that
    /// none said whose: counted, an agent's read as somebody there,
    /// and uncounted, the person's read as nobody.
    #[must_use]
    pub fn hosted(
        &self,
        here: &str,
        host: &str,
        conversation: &str,
    ) -> Option<(u32, Option<jiff::Timestamp>)> {
        let is = |on: &str, joins: &Joins| {
            on == here
                && matches!(joins, Joins::Hosted { host: its, conversation: one }
                    if its == host && one == conversation)
        };
        let of = |join: &&Join| is(&join.on, &join.joins);
        let unsaid = |join: &Join| join.afar.as_ref().is_some_and(|afar| !afar.person);
        if self.joins.iter().filter(of).any(unsaid) {
            return None;
        }
        let stand = self.joins.iter().filter(of).count();
        if stand > 0 {
            return Some((u32::try_from(stand).unwrap_or(u32::MAX), None));
        }
        if self.uncounted.of(host, conversation) {
            return None;
        }
        let left = (self.left.iter().rev()).find(|left| is(here, &left.joins));
        left.map(|left| (0, Some(left.at)))
    }

    /// How many times the joins have changed.
    #[must_use]
    pub fn changed(&self) -> u64 {
        self.changed
    }

    /// Puts `session`, of a machine other than `here`, in the window of
    /// the newest join of it that stands and is the newest in its
    /// window, or in none. A session of `here` keeps the window its
    /// holder or its own presence says.
    pub fn place(&self, session: &mut Session, here: &str) {
        if session.machine == here {
            return;
        }
        session.window = (self.joins.iter().rev())
            .filter(|join| join.on == session.machine && join.joins.is(session))
            .find(|join| self.newest_in(join, here))
            .map(|join| join.window.clone());
    }

    /// Whether no later join of a session elsewhere stands in
    /// `join`'s window: one window shows one session, the one joined
    /// there last. A join of a conversation on `here` places
    /// nothing, so takes no window from one that does.
    fn newest_in(&self, join: &Join, here: &str) -> bool {
        let pane = |window: &Window| {
            (window.terminal == join.window.terminal)
                && window.within == join.window.within
                && window.id == join.window.id
        };
        let later = |later: &&Join| later.key > join.key && later.on != here;
        !(self.joins.iter().filter(later)).any(|later| pane(&later.window))
    }
}

/// Keeps the window a join here says it runs in, of the session it joins
/// on another machine or through a pi host here, until the join hangs up,
/// judging the sessions again as it comes and as it goes. Only a process judged
/// the person's own here says one: a link key's command is, whoever ran it on the far machine.
/// One of a conversation hosted here is kept by the process that says it
/// before it is answered ([`Standing::join`]), and one refused leaves its
/// conversation untold ([`Standing::refused`]), unless what asked is told
/// an agent's: an agent's view is nobody's. One that says it is a view
/// from another machine is kept apart ([`Standing::view`]).
pub(super) async fn be_joined<S: Store>(
    shared: &Shared<S>,
    word: Joined,
    lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let (on, window, afar) = (word.on, word.window, word.afar);
    let joins = Joins::named(word.held, word.host, word.conversation);
    let (client, processes) = (shared.client, shared.processes.clone());
    let asked = tokio::task::spawn_blocking(move || {
        asker::persons_own_or_agents(client, &processes, "say which window a join is in")
    });
    let own = match asked.await {
        Ok(judged) => judged,
        Err(error) => Err((format!("who asks couldn't be told: {error}"), false)),
    };
    let said = (shared.client, shared.machine.as_str());
    let key = match joins {
        // Who asks is answered before what a join's words lack, and
        // words that name no one conversation leave none to keep.
        Err(words) => Err(own.err().map_or(words, |(refused, _)| refused)),
        Ok(joins) => {
            let taken = own
                .and_then(|()| bounded(&on, &joins, &window).map_err(|long| (long, false)))
                .and_then(|()| shaped(afar.as_ref()).map_err(|unshaped| (unshaped, false)))
                .and_then(|()| {
                    let join = (on.clone(), joins.clone(), window);
                    let (mut node, now) = (shared.lock(), jiff::Timestamp::now());
                    let joined = match afar {
                        Some(afar) => node.joins.view(afar, join, said, now),
                        None => node.joins.join(join, said, now),
                    };
                    joined.map_err(|full| (full, false))
                });
            taken.map_err(|(refused, agents)| {
                if !agents {
                    shared.refused_join(&on, &joins);
                }
                refused
            })
        }
    };
    let key = match key {
        Ok(key) => key,
        Err(refused) => {
            // A join that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(refused)).await;
            return;
        }
    };
    shared.judge_sessions_apart();
    if write(&mut writing, &Reply::Ok(Response::Joined))
        .await
        .is_ok()
    {
        // A join says nothing more; its hanging up is its end. What it
        // says anyway is read as bytes and dropped, as a present
        // process's is.
        let _ = tokio::io::copy(&mut lines.into_inner(), &mut tokio::io::sink()).await;
    }
    (shared.lock().joins).leaves(key, &shared.machine, jiff::Timestamp::now());
    shared.judge_sessions_apart();
}

impl<S: Store> Shared<S> {
    /// Keeps that this node refused a join of `joins` on `on`
    /// ([`Standing::refused`]). What the presences say is read with
    /// the node's lock let go: a reading a moment old only keeps a
    /// conversation that ended until the next look.
    fn refused_join(&self, on: &str, joins: &Joins) {
        let here = self.machine.as_str();
        let untold = (self.lock().joins).leaves_untold(here, on, joins);
        if let Some(refused) = untold {
            let held = Hosted::among(&self.store.presences()).contains(&refused);
            (self.lock().joins).refused(here, refused, held);
        }
    }
}

/// What a view refused past a bound is told of when one more is
/// counted: a view ends as the command that asked it does.
const ENDS: &str =
    "One more is counted once one of those ends; no call of mycelium's ends one sooner";

/// Why a view from another machine is refused for the machine it
/// says it is from, if that is shaped as no machine's name: a
/// refusal past a machine's views says the name back.
fn shaped(afar: Option<&Afar>) -> Result<(), String> {
    match afar {
        Some(afar) if !crate::ssh::shaped_as_a_machine(&afar.machine) => Err(format!(
            "the machine a join says its view is from is shaped as no machine's name, so the \
             view isn't counted. No call of a session's says one: {TELLS}"
        )),
        _ => Ok(()),
    }
}

/// Why a join's words are refused, if one is past [`LONGEST`] bytes.
///
/// # Errors
///
/// Naming the word that is.
pub fn bounded(on: &str, joins: &Joins, window: &Window) -> Result<(), String> {
    let written = serde_json::to_vec(window).map_or(usize::MAX, |written| written.len());
    let named = match joins {
        Joins::Held(id) => vec![("machine", on.len()), ("hold", id.len())],
        Joins::Hosted { host, conversation } => vec![
            ("machine", on.len()),
            ("host", host.len()),
            ("conversation", conversation.len()),
        ],
    };
    let too_long =
        (named.into_iter().chain([("window", written)])).find(|(_, length)| *length > LONGEST);
    match too_long {
        Some((word, _)) => Err(format!(
            "the {word} a join names is too long: {LONGEST} bytes at most"
        )),
        None => Ok(()),
    }
}
