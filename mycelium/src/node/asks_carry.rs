//! A carry of a room's seat to a room beside that a program on this
//! machine asks of this node, where this machine made both rooms
//! (the owner's order of 9 December 2026): the daemon's `carry` said
//! with `why`, by a process whose control group names an agents'
//! unit. It is asked of the room the seat runs on over this
//! machine's link with it, in one frame that names the unit and its
//! reason and never says the person's mark
//! ([`crate::link::Frame::Carry`], `asked`); that room's node tells
//! its own seat and carries it on ([`super::asked_carry`]). This
//! node carries nothing itself, gives no machine the quest, keeps no
//! line of the carry and asks it once: the room's own kept line is
//! the record, and a program that wants the carry asked again asks
//! again.
//!
//! A carry is asked too of a machine this one didn't make, where
//! that machine's own record names this node as its emptier
//! ([`Shared::empties_its_machine`]): a node on a paid machine
//! empties the machines beside it, which it does by moving their
//! sessions. This node weighs nothing of where such a carry lands;
//! the machine asked takes it only as root's file there names this
//! one, and only to a machine its maker said was given the hypha
//! ([`super::asked_carry`]).

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::asked_carry::reason;
use super::{Shared, asker};
use crate::carry::Standing;
use crate::link::starts::Unsent;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{ByAProgram, Reply, Response};
use serde_json::Value;

mod failed_there;
mod leaves;
mod taken_back;

/// The longest a turn is held for a carry asked between a pair of
/// machines whose session is seen neither where it went nor again
/// where it left, and doesn't say it refused it.
const TURN_HELD: Duration = Duration::from_secs(60 * 60);

/// The most turns a pair of machines holds at once, each a quest's
/// own: one more quest's carry between them is refused until one
/// goes.
const TURNS_A_PAIR: usize = 16;

/// What an answer and the log say of a session a window here is joined to:
/// its asker chooses, since this node refuses nothing for it.
const JOINED: &str = "a window is joined to it";

/// The carries programs here asked between pairs of machines that
/// may be under way yet, a quest's one at a time and a pair's
/// [`TURNS_A_PAIR`] at the most, the oldest first: held in memory,
/// so a node started again holds none.
#[derive(Default)]
pub(super) struct Turns {
    held: Mutex<HashMap<(String, String), Vec<Turn>>>,
}

/// One hypha's turn of a pair: the hypha whose carry holds it, since
/// when as the wall clock said it and as this process counts time,
/// which taking of a turn it is, and what the machine asked that
/// carry answered to carry on, once it answered
/// ([`failed_there::Carried`]).
struct Turn {
    quest: String,
    since: jiff::Timestamp,
    began: tokio::time::Instant,
    taking: u64,
    carried: Option<failed_there::Carried>,
}

impl Turns {
    /// The pair `from` and `to` are, whichever way round a carry goes
    /// between them.
    fn pair(from: &str, to: &str) -> (String, String) {
        let (first, second) = if from <= to { (from, to) } else { (to, from) };
        (first.to_owned(), second.to_owned())
    }

    /// Takes a turn of `pair` for a carry of `quest` asked now,
    /// answering which taking it is. A turn held past [`TURN_HELD`],
    /// as this process counts time, is held no more.
    ///
    /// # Errors
    ///
    /// Where a carry of `quest` holds a turn of the pair already,
    /// saying since when; and where [`TURNS_A_PAIR`] other quests'
    /// do, saying which holds the oldest and since when. Both open
    /// with the quest that holds the turn, so an asker can tell its
    /// own carry under way from a pair that holds its most.
    fn take(&self, pair: &(String, String), quest: &str) -> Result<u64, String> {
        static TAKINGS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let turns = held.entry(pair.clone()).or_default();
        turns.retain(|turn| turn.began.elapsed() < TURN_HELD);
        let holds = |turn: &Turn| {
            format!(
                "{} holds the turn of {} and {} since {}",
                turn.quest.escape_debug(),
                pair.0,
                pair.1,
                turn.since
            )
        };
        if let Some(own) = turns.iter().find(|turn| turn.quest == quest) {
            return Err(format!(
                "{}, an hour at most: ask again once its carry ends or the hour has gone",
                holds(own)
            ));
        }
        if let Some(oldest) = turns.first().filter(|_| turns.len() >= TURNS_A_PAIR) {
            return Err(format!(
                "{}, the oldest of {TURNS_A_PAIR}, a pair's most: ask again once one carry \
                 ends or its hour has gone",
                holds(oldest)
            ));
        }
        let taking = TAKINGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        turns.push(Turn {
            quest: quest.to_owned(),
            since: jiff::Timestamp::now(),
            began: tokio::time::Instant::now(),
            taking,
            carried: None,
        });
        Ok(taking)
    }

    /// Lets the turn of `pair` go that `taking` still holds.
    fn let_go(&self, pair: &(String, String), taking: u64) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(turns) = held.get_mut(pair) {
            turns.retain(|turn| turn.taking != taking);
            if turns.is_empty() {
                held.remove(pair);
            }
        }
    }
}

/// Whether `one` lives on `machine` as a session of `quest`.
fn lives_on(one: &Session, machine: &str, quest: &str) -> bool {
    one.machine == machine
        && one.quest.as_deref() == Some(quest)
        && matches!(one.state, State::Busy | State::Idle)
}

/// Since when `one` says in its presence that it refused a carry to
/// `to`, as it says it (`carry`, its `since`): nothing where it says
/// no carry, one to another machine, one it didn't refuse, or no
/// time in words, as a harness says one.
fn refused_since<'a>(one: &'a Session, to: &str) -> Option<&'a Value> {
    let said = one.presence.get("carry")?;
    let refused = said["state"] == "refused" && said["to"] == to;
    said.get("since")
        .filter(|since| refused && since.is_string())
}

/// Since when each session of `quest` living on `from`, among
/// `sessions`, says it refused a carry to `to`, by its id: what a
/// pair's turn holds each to as it is taken.
fn refusals(sessions: &[Session], (quest, from, to): (&str, &str, &str)) -> HashMap<String, Value> {
    let living = sessions.iter().filter(|one| lives_on(one, from, quest));
    living
        .filter_map(|one| Some((one.id.clone(), refused_since(one, to)?.clone())))
        .collect()
}

/// The session of `quest` living on `from`, among `sessions`, that
/// says it refused a carry to `to` since another time than `before`
/// holds for it. A session says what it last said of a carry until
/// another is ordered, so a refusal since the same time is an
/// earlier carry's, whatever else of its words moved.
fn refused_anew<'a>(
    sessions: &'a [Session],
    before: &HashMap<String, Value>,
    (quest, from, to): (&str, &str, &str),
) -> Option<&'a Session> {
    let anew = |since: &Value, one: &Session| before.get(&one.id) != Some(since);
    let mut living = sessions.iter().filter(|one| lives_on(one, from, quest));
    living.find(|one| refused_since(one, to).is_some_and(|since| anew(since, one)))
}

impl<S: Store> Shared<S> {
    /// Asks the machine `quest`'s sessions run on to carry its one session
    /// of it to the machine `to`, for the program that asks here with the
    /// reason `why`, and answers what that machine's node answered: its
    /// session told and carried on by that node, or why not.
    ///
    /// The asker is the process at this connection, by the agents'
    /// unit its control group names ([`asker::agents_own`]). One in
    /// no such unit is answered as a carry with no reason is
    /// ([`Self::carry_back`]), which carries for the person's own
    /// login, whose carry needs no reason, and refuses every other.
    /// One in an agents' unit is asked for only between two machines made
    /// for agents, neither of them this machine
    /// ([`Self::between_machines`]), or of a machine that names this
    /// node as its emptier ([`Self::empties_its_machine`]);
    /// anything else is refused as an agent's
    /// carry always was, word for word, and the log says which of those
    /// failed, once for the same words. Its reason is held here to what the
    /// machine holds it to ([`reason`]), so a program hears of its own node
    /// that it said none. What these give: a program's word moves a session
    /// only among machines made for agents, never onto the machine it runs
    /// on, and off that machine only where it is the one unit the machine
    /// declares its sessions leave by, which this node carries
    /// itself ([`Self::leaves_by`], [`Self::carry_off_here`]).
    ///
    /// A quest is carried one session at a time between a pair of
    /// machines, and the pair carries [`TURNS_A_PAIR`] quests' at
    /// once ([`Turns::take`]): the turn is taken before anything is
    /// waited for, and an ask it refuses is said in the log, once for
    /// the same words. It goes at once where nothing may be under
    /// way ([`Self::ask_its_machine`]), and otherwise once this node
    /// sees the session where it went or again where it left, or the
    /// session says it refused the carry
    /// ([`Self::turn_until_seen`]), [`TURN_HELD`] at most. The ask
    /// is made once and never again by this node. A turn whose carry
    /// the machine asked answered to carry on goes as well where, as
    /// the hypha's carry is asked again, that machine says the carry
    /// failed ([`Self::let_go_where_failed`]): the ask is then made
    /// as any is.
    ///
    /// `standing` says how long the order stands through its
    /// session's refusal, handed on as it is said and refused first
    /// where no order stands so long ([`Standing::refused`]); or that
    /// the program takes the order back, which takes no turn and is
    /// asked of the machine at once ([`Self::take_back_asked`]).
    pub(super) async fn carry_for_a_program(
        &self,
        quest: &str,
        to: &str,
        (why, standing): (&str, Standing),
    ) -> Reply {
        let (client, processes) = (self.client, self.processes.clone());
        let told = tokio::task::spawn_blocking(move || {
            asker::agents_own(client, &processes, "carry a hypha")
        })
        .await
        .map_err(|error| format!("who asks couldn't be told: {error}"))?;
        let Some((unit, persons)) = told else {
            if standing.withdrawn {
                return Err(taken_back::in_no_unit(&self.machine));
            }
            return self.carry_back(quest, to).await;
        };
        standing.refused(&self.machine).map_or(Ok(()), Err)?;
        let sessions = self.lock().state.sessions();
        if self.leaves_by(&unit, &sessions, quest, to) {
            return self
                .carry_off_here((&unit, why, standing), (quest, to), &sessions)
                .await;
        }
        let made = self.between_machines(&sessions, quest, to);
        let emptiers = made.is_err();
        let emptied = |unasked| {
            self.empties_its_machine(&sessions, quest, to)
                .ok_or(unasked)
        };
        let from = match made.or_else(emptied) {
            Ok(from) => from,
            Err(unasked) => {
                self.says_once(&format!(
                    "{} asks a carry of {} to {}, which is asked of no room: {unasked}",
                    unit.escape_debug(),
                    quest.escape_debug(),
                    to.escape_debug()
                ));
                return Err(persons);
            }
        };
        if standing.withdrawn {
            return self.take_back_asked(&unit, (quest, &from, to)).await;
        }
        reason(&unit, &self.machine, why)?;
        let pair = Turns::pair(&from, to);
        self.let_go_where_failed(&pair, quest).await;
        let taking = self.turns.take(&pair, quest).inspect_err(|held| {
            self.says_once(&format!(
                "{} asks a carry of {} to {}, which isn't asked of {from}: {held}",
                unit.escape_debug(),
                quest.escape_debug(),
                to.escape_debug()
            ));
        })?;
        let before = refusals(&sessions, (quest, &from, to));
        let session = |one: &&Session| one.machine == from && one.quest.as_deref() == Some(quest);
        let joined = sessions
            .iter()
            .filter(session)
            .any(|one| one.window.is_some());
        let (answered, under_way) = self
            .ask_its_machine(
                (&unit, why, standing),
                (quest, &from, to),
                (joined, emptiers),
            )
            .await;
        if under_way {
            if answered.is_ok() {
                let carried = failed_there::Carried::of(&sessions, (quest, &from, to));
                self.turns.carried_on(&pair, taking, carried);
            }
            self.turn_until_seen(pair, taking, (quest, &from, to), before);
        } else {
            self.turns.let_go(&pair, taking);
        }
        answered
    }

    /// The machine `quest`'s sessions all run on, among `sessions`, where
    /// it and `to` are both machines made for agents
    /// ([`crate::made::Book::agent_machines`]) and neither is this
    /// machine, whatever that file names.
    ///
    /// # Errors
    ///
    /// Which of those doesn't hold, for the log alone: its asker is
    /// answered what an agent's carry always was.
    fn between_machines(
        &self,
        sessions: &[Session],
        quest: &str,
        to: &str,
    ) -> Result<String, String> {
        let from = crate::carry::runs_on(sessions, quest)?;
        let machines = self.book.agent_machines();
        for one in [from.as_str(), to] {
            if one == self.machine || !machines.contains(one) {
                return Err(format!("{} is no room made for agents", one.escape_debug()));
            }
        }
        Ok(from)
    }

    /// The machine `quest`'s sessions all run on, among `sessions`,
    /// where that machine's own record, said now, names this node as
    /// its emptier ([`Self::names_this_node`]) and `to` is another
    /// machine than it and than this one: an emptier moves a
    /// machine's sessions to a machine beside it, and whether `to`
    /// is one they may land on is the asked machine's to say.
    fn empties_its_machine(&self, sessions: &[Session], quest: &str, to: &str) -> Option<String> {
        let from = crate::carry::runs_on(sessions, quest).ok()?;
        let another = from != self.machine && to != self.machine && to != from;
        (another && self.names_this_node(&from)).then_some(from)
    }

    /// Says `line` in the log unless it was said in the same words
    /// since this node last forgot what it said so, which it does
    /// once it holds 256 such lines: an asker that asks the same
    /// thing in a loop is said once.
    fn says_once(&self, line: &str) {
        if self.untold.first(line) {
            said!("{line}");
        }
    }

    /// Asks the machine `from`, once, to carry its session of `quest` to
    /// `to` for the unit `unit` and its reason `why`, and answers what the
    /// program is answered and whether a carry may be under way after it:
    /// the machine's node told its session, or it was asked and gave no
    /// answer. A refusal, an answer of another kind and an ask never sent
    /// leave none under way.
    ///
    /// Nothing is asked where `to` doesn't write the quest home
    /// ([`Self::written_comes_here`]), unless this node asks as the
    /// emptier `from` names (`emptiers`): the hypha is then its
    /// maker's to give, and `from` holds the carry to that maker's
    /// word of it. `to` is dialled again first
    /// where its link was let rest, as any carry that names it does,
    /// since what the machine asks of `to` goes by this machine. The log
    /// says the ask and how it ended, naming the unit: each ending but a
    /// carry and an ask unanswered once for the same words
    /// ([`Self::says_once`]). Nothing is refused for a window joined to the
    /// session, as `joined` says: the log and the answer say so
    /// ([`JOINED`]), and its asker chooses.
    async fn ask_its_machine(
        &self,
        (unit, why, standing): (&str, &str, Standing),
        (quest, from, to): (&str, &str, &str),
        (joined, emptiers): (bool, bool),
    ) -> (Reply, bool) {
        if !emptiers && let Err(ungiven) = self.written_comes_here(quest, to).await {
            return (Err(ungiven), false);
        }
        self.dialled(to, "a carry names it").await;
        let asked = ByAProgram {
            unit: unit.to_owned(),
            why: why.to_owned(),
            standing,
            starter: None,
        };
        let carried = self.asks.carry_asked(from, quest, to, asked).await;
        let asks = format!(
            "{} asks {from} to carry its seat of {} to {}",
            unit.escape_debug(),
            quest.escape_debug(),
            to.escape_debug()
        );
        match carried {
            Ok(Ok(Response::Carried(mut answer))) => {
                let window = if joined {
                    JOINED
                } else {
                    "no window is joined to it"
                };
                said!("{asks}, and {from}'s node carries it on; {window}");
                if joined && let Some(fields) = answer.as_object_mut() {
                    fields.insert("window".to_owned(), JOINED.into());
                }
                (Ok(Response::Carried(answer)), true)
            }
            Ok(Ok(other)) => {
                let odd = format!("{from} answered {other:?}, not that its seat was told");
                self.says_once(&format!("{asks}, and {odd}"));
                (Err(odd), false)
            }
            Ok(Err(refused)) => {
                self.says_once(&format!(
                    "{asks}, which {from} refused: {}",
                    refused.escape_debug()
                ));
                (Err(refused), false)
            }
            Err(Unsent { why, sent: false }) => {
                self.says_once(&format!(
                    "{asks}, which {from} was never asked: {}",
                    why.escape_debug()
                ));
                (Err(why), false)
            }
            Err(Unsent { why, sent: true }) => {
                said!(
                    "{asks}, and {from} gave no answer, so whether its seat was told isn't \
                     known: {}",
                    why.escape_debug()
                );
                let unknown = format!(
                    "{why}; {from} was asked and gave no answer, so its seat may be told and \
                     carried yet, and the turn of {from} and {to} is held until it is seen or \
                     an hour passes"
                );
                (Err(unknown), true)
            }
        }
    }

    /// Refuses where this node shares quests and `to` is given
    /// `quest` neither to write nor as a session here, as its gifts read
    /// now: a session given for a carry under way reads as one a hand gave.
    /// This node gives no machine a quest at a program's asking, and what a
    /// session writes of a quest's record on a machine given it only to
    /// read, or not at all, doesn't come here. What it gives: a program's
    /// carry lands no session on an agents' machine that, as it is asked,
    /// writes nothing of the quest home. A node that shares no quests reads
    /// no gift: the machine asked judges by its maker's word of what was
    /// given.
    async fn written_comes_here(&self, quest: &str, to: &str) -> Result<(), String> {
        let Some(shares) = self.shares.clone() else {
            return Ok(());
        };
        let asked = (quest.to_owned(), to.to_owned());
        let writes = tokio::task::spawn_blocking(move || {
            shares.given_to_write(&asked.1, &asked.0) || shares.given_a_session(&asked.1, &asked.0)
        })
        .await
        .map_err(|error| format!("what {to} is given of {quest} couldn't be read: {error}"))?;
        if writes {
            return Ok(());
        }
        if !crate::share::ledger::is_quest(quest) {
            return Err(format!(
                "{said} is no hypha's id, so no room is given it to write and its carry is \
                 asked of no room. No program's ask carries a seat whose sessions say such \
                 a word as their hypha: {tells}, that a session in reach says {said} as its \
                 hypha",
                said = crate::sprout::said_back(quest),
                tells = crate::acts::TELLS
            ));
        }
        // The call is said only of an agents' machine a quest can be given
        // by name.
        if !crate::share::exchange::may_be_machine(to) {
            return Err(format!(
                "{quest} isn't given to {to} to write on {here}, whole or as a seat, so what \
                 a session wrote of it on {to} wouldn't come here, and its carry is asked of \
                 no room: {tells}, that {to}, a room here, can be given no hypha by its name",
                to = crate::sprout::said_back(to),
                here = self.machine,
                tells = crate::acts::TELLS
            ));
        }
        Err(format!(
            "{quest} isn't given to {to} to write on {}, whole or as a seat, so what a session \
             wrote of it on {to} wouldn't come here, and its carry is asked of no room: a \
             person gives the seat first, with `mycelium share {quest} --to {to} --wait --seat`",
            self.machine
        ))
    }

    /// Lets the turn of `pair` go that `taking` still holds, once
    /// this node sees a session of `quest` living on `to`, or living
    /// on `from` after it saw none of the quest there but ended
    /// ones, or living on `from` and saying it refused a carry to
    /// `to` since another time than `before` holds for it
    /// ([`refused_anew`]), which the log says, or [`TURN_HELD`] has
    /// gone: looked at as each change of the sessions is told, by a
    /// task of its own that ends with the turn. A session whose
    /// machine is out of reach is neither living nor gone, so a link
    /// that drops and comes back lets no turn go.
    fn turn_until_seen(
        &self,
        pair: (String, String),
        taking: u64,
        (quest, from, to): (&str, &str, &str),
        before: HashMap<String, Value>,
    ) {
        let (quest, from, to) = (quest.to_owned(), from.to_owned(), to.to_owned());
        let (mut told, shared) = (self.said.sessions.subscribe(), self.clone());
        tokio::spawn(async move {
            let ends = tokio::time::sleep(TURN_HELD);
            tokio::pin!(ends);
            let mut left = false;
            loop {
                let sessions = shared.lock().state.sessions();
                let its = |one: &Session| {
                    one.machine == from && one.quest.as_deref() == Some(quest.as_str())
                };
                let gone = |one: &Session| !its(one) || matches!(one.state, State::Ended);
                left |= sessions.iter().all(gone);
                let landed = sessions.iter().any(|one| lives_on(one, &to, &quest));
                let back = sessions.iter().any(|one| lives_on(one, &from, &quest));
                let refused = refused_anew(&sessions, &before, (&quest, &from, &to))
                    .map(|one| one.address.clone());
                drop(sessions);
                if let Some(address) = refused {
                    said!(
                        "the turn of {} and {} that {}'s carry held goes: {} says it refused \
                         its carry to {to}",
                        pair.0,
                        pair.1,
                        quest.escape_debug(),
                        address.escape_debug()
                    );
                    break;
                }
                if landed || (left && back) {
                    break;
                }
                tokio::select! {
                    () = &mut ends => break,
                    changed = told.changed() => {
                        if changed.is_err() {
                            break;
                        }
                    }
                }
            }
            shared.turns.let_go(&pair, taking);
        });
    }
}
