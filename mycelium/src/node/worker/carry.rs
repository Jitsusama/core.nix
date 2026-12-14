//! A carry a room's seat asks of itself, on the worker socket, since
//! a room's session has no node socket to ask one through. The node
//! tells the seat to carry its work and end, as it tells a session
//! that asks on its own socket, and carries it on to the room beside:
//! it shares the quest with its handover, and asks the seat's start
//! there, which that room's own end judges for itself by the word of
//! the machine that made it.
//!
//! Only a room's seat asks one, as it asks a run beside
//! ([`super::run`]): a hold the node itself says it started looser
//! than strict, on a machine whose sessions run as an account of
//! their own and that keeps which machine made it. Anywhere else a
//! session has the node's own socket to ask.
//!
//! Who asks is never what the ask says: the kernel names the asking
//! process, the node's own record of the holds names the one it runs
//! below, and the node's own listing names the one session in that
//! hold. The ask carries a quest, a room and a reason. The quest is
//! only checked: the node carries the seat for the quest it holds it
//! in, and refuses one that names another. The room is taken only
//! where the machine that made this one said that room was given
//! that quest ([`Places::sibling_given`]), the word the room asked
//! starts the seat by, so a carry it would refuse is refused here,
//! before the seat is told and ends. The reason is held to what that
//! room takes of one ([`crate::carry::sessions_why_holds`]).
//!
//! Nor is the seat proved by the owner its presence names: a room's
//! node keeps each seat's presence itself and writes its own process
//! as the owner, so no process is proved the session's by it. The
//! node carries the session it took through this socket from a
//! process in the asker's own hold ([`fence_proved`]), in the fence it
//! said it started that hold in, which no session's account writes
//! and which only ever tightens.
//!
//! Each carry told keeps a line, a steer and a blocking thread until
//! it ends, and tells the seat's cell how it ended, so a seat that
//! asks in a loop is held to one at a time for its hold, and one
//! told a minute ([`Going`]).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::net::unix::OwnedWriteHalf;

use super::super::asked_carry::OnWay;
use super::super::weighed::Owing;
use super::super::{Shared, Vouched, easing, write};
use super::{Holdings, Reply, Said, own, reads, sprout};
use crate::carry::ordered;
use crate::declared::Kind;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::By;

/// A seat's carry of itself as the worker socket takes it: the quest
/// it goes for, the room beside this one it goes to and why, nothing
/// else. Any other field refuses the ask, so nothing a session adds
/// names another session, a folder or a fence.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Carrying {
    /// The quest it says it is carried for.
    quest: String,
    /// The room beside this one it goes to.
    to: String,
    /// Why it carries itself.
    why: String,
}

/// How long after a hold's seat was told to carry itself this node
/// tells it no other.
const APART: Duration = Duration::from_secs(60);

/// What this node keeps of the carries one hold's seat asked of
/// itself.
#[derive(Default)]
struct Paced {
    /// Whether it still carries one on.
    going: bool,
    /// When its seat was last told to carry itself, if it was.
    told: Option<Instant>,
}

/// The holds whose seat's own carry this node carries on or told of
/// within [`APART`]: by the folder its node keeps its holds in, and
/// its id there.
type Carried = BTreeMap<(PathBuf, String), Paced>;

static GOING: Mutex<Carried> = Mutex::new(BTreeMap::new());

fn going() -> MutexGuard<'static, Carried> {
    // A panic while holding the lock leaves the set as it was before
    // it, so carrying on with it is sound.
    GOING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A hold's one carry of its own seat, counted until this is dropped.
struct Going((PathBuf, String));

impl Going {
    /// Counts, at `now`, the carry of the seat in `hold`, a hold of
    /// the node keeping its holds in `folder`.
    ///
    /// # Errors
    ///
    /// Where the node still carries on one it asked before, and where
    /// its seat was told to carry itself ([`Self::told`]) less than
    /// [`APART`] before `now`.
    fn only(folder: &Path, hold: &str, now: Instant) -> Result<Self, String> {
        let key = (folder.to_owned(), hold.to_owned());
        let mut all = going();
        let lately = |told: Instant| now.saturating_duration_since(told) < APART;
        // Those that ended and were told long enough ago are let go.
        all.retain(|_, one| one.going || one.told.is_some_and(lately));
        let one = all.entry(key.clone()).or_default();
        if one.going {
            return Err(format!(
                "this node still carries on the carry {hold}'s seat asked of itself before, \
                 so it asks no other until that one ends"
            ));
        }
        if one.told.is_some() {
            return Err(format!(
                "this node told {hold}'s seat to carry itself less than a minute ago, and \
                 tells a hold's seat so once a minute at most, so it asks no other yet"
            ));
        }
        one.going = true;
        Ok(Self(key))
    }

    /// Whether this counts the carry of the seat in `hold`, a hold
    /// of the node keeping its holds in `folder`.
    fn counts(&self, folder: &Path, hold: &str) -> bool {
        self.0.0 == folder && self.0.1 == hold
    }

    /// Keeps that the seat in `hold` was told to carry itself at
    /// `now`, whether or not its carry has ended since.
    fn told(folder: &Path, hold: &str, now: Instant) {
        let key = (folder.to_owned(), hold.to_owned());
        going().entry(key).or_default().told = Some(now);
    }
}

impl Drop for Going {
    fn drop(&mut self) {
        let mut all = going();
        // A carry refused before its seat was told paces nothing.
        if let Some(one) = all.get_mut(&self.0) {
            one.going = false;
            if one.told.is_none() {
                all.remove(&self.0);
            }
        }
    }
}

impl Holdings {
    /// Answers on `writing` a connection whose first ask is the carry
    /// `asked` of its own seat, for the process `client`, by the
    /// presences held here ([`answer`]).
    pub(super) async fn carry<S: Store>(
        &self,
        shared: &Shared<S>,
        client: (i32, Option<u64>),
        asked: Carrying,
        mut writing: OwnedWriteHalf,
    ) {
        // A seat that hung up already hears nothing either way.
        let said = answer(shared, (client, self), asked).await;
        let _ = write(&mut writing, &said).await;
    }

    /// The wake of the hold the process that presented `session` ran
    /// in as it last did ([`super::stands`]), by the connection that
    /// holds its presence, living or standing: this node's own record
    /// of where the session came from, made as it took the presence
    /// from a process the kernel named, whatever that presence says,
    /// or as it took up again, by its own mark, a presence it kept
    /// for a hold while that was parked (`stands.rs`). None where no
    /// connection holds it, or that process ran in no hold.
    fn presented_in(&self, session: &str) -> Option<String> {
        let held = self.lock();
        let mut holds = held
            .connections
            .values()
            .filter(|one| (one.holding.as_ref()).is_some_and(|its| its.session == session));
        holds.next()?.wake.clone()
    }

    /// The wake each session held here was presented in, as
    /// [`Self::presented_in`] tells one, read for them all under the
    /// one lock. A session is left out where the process that
    /// presented it ran in no hold, and where two connections that
    /// hold it name different holds, since nothing then says which
    /// hold it is of: a presence is taken through one connection
    /// alone (`Holdings::hold`), so the socket lays no such two.
    pub(super) fn presented(&self) -> BTreeMap<String, String> {
        let held = self.lock();
        let mut told: BTreeMap<String, Option<String>> = BTreeMap::new();
        for one in held.connections.values() {
            let Some(holding) = one.holding.as_ref() else {
                continue;
            };
            told.entry(holding.session.clone())
                .and_modify(|wake| {
                    if *wake != one.wake {
                        *wake = None;
                    }
                })
                .or_insert_with(|| one.wake.clone());
        }
        (told.into_iter())
            .filter_map(|(session, wake)| Some((session, wake?)))
            .collect()
    }
}

/// The fence this node itself said it started `hold` in
/// ([`reads::nodes_word`]), once `session`, the one it lists there,
/// is proved that hold's seat by the node's own record: it took the
/// session's presence through the worker socket from a process that
/// ran in that hold ([`Holdings::presented_in`]). A session that
/// stands here and was never taken so is none of the hold's,
/// whatever hold its presence names. The word is read here once
/// more, after the wait for the carry's turn, and held to what let
/// the ask in ([`sprout::said_looser`]): the node says strict of a
/// hold whose presence says so meanwhile, and the fence read here
/// is the one the seat is carried in.
///
/// # Errors
///
/// Where the folder of holds is named in no UTF-8, so a hold's
/// wake has no name to compare, which it says; where the node took
/// no presence of `session` from a process in `hold`; where it
/// says strict of the hold now, or says no fence of it by now, as
/// a hold that asks no carry is refused; and where that word can't
/// be read now, which the log says why.
fn fence_proved<S>(
    shared: &Shared<S>,
    holdings: &Holdings,
    (hold, session): (&str, &str),
) -> Result<Kind, String> {
    let wake = crate::hold::wake(&shared.held, hold);
    // Each side may be nothing said, and nothing proves nothing.
    let Some(named) = wake.to_str() else {
        return Err(format!(
            "the folder this node keeps its holds in has a name that is no UTF-8, so no \
             seat here can be proved by its hold and {session} isn't carried"
        ));
    };
    if holdings.presented_in(session).as_deref() != Some(named) {
        return Err(format!(
            "who owns {session} can't be proved here, so the fence it runs in can't be told"
        ));
    }
    match reads::nodes_word(shared, hold) {
        Ok(Some(started @ (Kind::None | Kind::Fence))) => Ok(started),
        Ok(Some(Kind::Strict)) => {
            let why = format!("this node says {hold} runs strictly fenced");
            Err(asks_none(hold, &why))
        }
        Ok(None) => {
            let why = format!("this node says no fence of {hold} by now");
            Err(asks_none(hold, &why))
        }
        Err(why) => Err(unread(hold, &why)),
    }
}

/// The refusal of a carry of the seat in `hold` where this node's
/// word of the fence it started that hold in can't be read, for
/// `why`, which the log alone says, as it names this node's files.
fn unread(hold: &str, why: &str) -> String {
    said!(
        "the fence this node started {hold} in can't be read as its seat's carry is asked: \
         {why}"
    );
    format!(
        "the fence this node started {hold} in can't be read now, as this node's log says \
         why, so its seat isn't carried"
    )
}

/// The fence this node itself said it started `hold` in
/// ([`reads::nodes_word`]), for a carry of its seat that a program
/// on the machine that made this room asks
/// ([`Shared::carry_asked`]): one looser than strict alone, as a
/// seat that asks its own carry runs in ([`fence_proved`]). What the
/// refusal of a strict hold gives: nothing has shown a seat arrive
/// strict on the room beside, and a room's image starts none so, so
/// no program moves one there on a guess.
///
/// # Errors
///
/// Where it says strict of the hold, or no fence of it by now; and
/// where that word can't be read now, which the log says why.
pub(in crate::node) fn holds_fence<S>(shared: &Shared<S>, hold: &str) -> Result<Kind, String> {
    match reads::nodes_word(shared, hold) {
        Ok(Some(started @ (Kind::None | Kind::Fence))) => Ok(started),
        Ok(Some(Kind::Strict)) => Err(format!(
            "this node says {hold} runs strictly fenced, and a strict hold's seat is carried \
             at no program's asking"
        )),
        Ok(None) => Err(format!(
            "this node says no fence of {hold} by now, so its seat is carried at no \
             program's asking"
        )),
        Err(why) => Err(unread(hold, &why)),
    }
}

/// The refusal of a carry the seat of `hold` asks of itself, where
/// `why` says that hold is none this node says it started looser
/// than strict.
fn asks_none(hold: &str, why: &str) -> String {
    format!(
        "{why}, so {hold}'s seat asks no carry of itself here: only a hold its node says \
         it started looser than strict asks one of the worker socket"
    )
}

/// What a connection whose first ask is the carry `asked` of its own
/// seat is answered, for the process `client`: the seat in the hold
/// that process runs in, while it is still the one that connected
/// ([`own::asker_hold`]), is told to carry its work and end, and the
/// node carries it on to the room it names
/// ([`Shared::carry_its_own`]), asking its start there as an agent in
/// the agent fence, which is as loose as a hold that may ask one was
/// started. The room asked starts it in its own agent fence or
/// stricter whatever this says. The seat's cell is told by a finding
/// how the carry ended, where it failed.
///
/// # Errors
///
/// In one line, with nothing kept, told or asked of any machine:
/// where the reason is blank or more than the room asked takes of one;
/// where the process runs in no hold here; where that hold is none a
/// room's node itself says it started looser than strict
/// ([`sprout::said_looser`]), which is told nothing of the machines
/// here; where this machine keeps none as having made it, so is no
/// room; where the node lists no one session in the hold, or that
/// session doesn't stand here alone by its address; where the node
/// took that session's presence from no process in that hold, or
/// says that hold strict, or can't read its word of it, once the
/// carry's turn has come ([`fence_proved`]); where the quest
/// named isn't the one the node holds it in; where the machine that
/// made this one didn't say the room named was given that quest, or
/// that word can't be read, which the log says why; where the node
/// still carries on a carry that hold asked before, or told its seat
/// of one within the minute ([`Going::only`]); where any carry of
/// that seat from here is on its way still, a program's among
/// them, or the carries kept here can't be read, which the log
/// alone says why of ([`Shared::none_on_way`]); and wherever a
/// session's carry of itself is refused on the node's own socket
/// ([`Shared::carry_from_here`]).
async fn answer<S: Store>(
    shared: &Shared<S>,
    by: ((i32, Option<u64>), &Holdings),
    asked: Carrying,
) -> Reply {
    let mut first = Owing::default();
    // What counts its hold's one carry, from its first judging until
    // this answers, and on until its carry ends where one is made:
    // so across the ask of its room, which no lock is held for. A
    // seat asking again meanwhile is refused here and costs that
    // room no second ask, however many connections it opens.
    let mut counted = None;
    let came = judged(shared, by, &asked, (&mut first, &mut counted)).await;
    if !shared.asks_first(&mut first).await? {
        return came;
    }
    judged(shared, by, &asked, (&mut first, &mut counted)).await
}

/// [`answer`], judged once from its beginning under the lock carries
/// are made under, and made where nothing is owed the room it goes
/// to: `first` says what is, and what that room said yes to
/// ([`Shared::let_first`]). So the room is asked with no lock held,
/// and the seat's carry is judged again from here with its yes.
/// `counted` is what counts its hold's one carry ([`Going::only`]):
/// taken at its first judging and left there, so its second finds
/// the hold counted still and counts it no second time.
async fn judged<S: Store>(
    shared: &Shared<S>,
    (client, holdings): ((i32, Option<u64>), &Holdings),
    asked: &Carrying,
    (first, counted): (&mut Owing, &mut Option<Arc<Going>>),
) -> Reply {
    let Carrying { quest, to, why } = asked;
    let (quest, to, why) = (quest.clone(), to.clone(), why.clone());
    if why.trim().is_empty() || !crate::carry::sessions_why_holds(&why) {
        return Err(
            "a seat's carry of itself says why in a line of 1024 bytes at most, with no \
             control or format character, so nothing was asked"
                .to_owned(),
        );
    }
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    // Judged before any machine is named, so a hold that asks none is
    // told nothing of the machines here.
    sprout::said_looser(shared, &hold).map_err(|why| asks_none(&hold, &why))?;
    let places = match shared.shares.as_ref() {
        Some(places) if matches!(places.maker(), Ok(Some(_))) => places,
        _ => {
            return Err(format!(
                "{} keeps no machine as having made it, so it is no room and none stands \
                 beside it: {hold}'s seat asks no carry of itself here",
                shared.machine
            ));
        }
    };
    let listed = sprout::listed_in(shared, &hold).map_err(|several| {
        if several {
            format!("more than one session is listed in {hold}, so which is carried can't be told")
        } else {
            format!("no session is listed in {hold}, so no seat is there to carry")
        }
    })?;
    let _carrying = shared.carrying.lock().await;
    let sessions = shared.lock().state.sessions();
    let address = listed.address.to_ascii_uppercase();
    let target = shared.alone_here(&sessions, &address)?;
    if easing::id(target) != listed.id {
        return Err(format!(
            "{address} stands here as another session than the one listed in {hold}, so it \
             isn't carried"
        ));
    }
    let started = fence_proved(shared, holdings, (&hold, &listed.id))?;
    let carried = shared.own_carrys_quest(target, &address)?;
    if carried.1 != quest {
        return Err(format!(
            "{address} asks to be carried for a quest this node doesn't hold it in, so it \
             isn't carried: it is held in {}",
            carried.1
        ));
    }
    given(shared, places, (&to, &quest), &address)?;
    // One a judging before this counted is kept where it is this
    // hold's still; any other is let go and the hold counted anew.
    let earlier = counted.take();
    let going = match earlier.filter(|one| one.counts(&shared.held, &hold)) {
        Some(one) => one,
        None => Arc::new(Going::only(&shared.held, &hold, Instant::now())?),
    };
    *counted = Some(going.clone());
    // At each judging, so a carry of it told while its room was
    // asked, at a program's asking, is seen before it is told again;
    // and past the hold's own count, so a seat that asks again while
    // its own carry goes on is answered as it was, by that count,
    // and has the carries kept read at no pace it chooses.
    shared
        .none_on_way(&listed.id, &address)
        .map_err(|held| match held {
            OnWay::Told(why) => why,
            OnWay::Unread(_) => format!(
                "which carries of {address} are on their way can't be read now, as this \
                 node's log says why, so it isn't carried"
            ),
        })?;
    let said = serde_json::json!({ "act": ordered::ACT, "to": to, "why": why });
    // Asked as the node, vouched for as the session the kernel named,
    // as a sprout and a run beside are.
    let vouched = Vouched {
        by: By::Agent(Kind::Fence),
        charged: Some(listed.id.clone()),
        unfenced: None,
        sprouted_from: None,
    };
    shared
        .carry_its_own(
            (&sessions, target, Some(started)),
            (&address, &said),
            carried,
            (vouched, Some(Box::new(going))),
            first,
        )
        .await?;
    Going::told(&shared.held, &hold, Instant::now());
    said!("{address} in {hold} asks its own carry to {to} for {quest}");
    Ok(Said::Carrying { quest, to })
}

/// Whether the machine that made this one said `to` was given `quest`
/// ([`Places::sibling_given`]), the word the room asked starts a
/// seat's own arrival by, read here so `address` isn't told to end
/// for a start that room would refuse.
///
/// # Errors
///
/// Where it didn't, which this machine and the one that made it
/// never are; and where that word can't be read, which only the log
/// says why, as it names this node's files, at a pace no seat
/// chooses ([`Shared::given_unread`]).
fn given<S: Store>(
    shared: &Shared<S>,
    places: &Places,
    (to, quest): (&str, &str),
    address: &str,
) -> Result<(), String> {
    let here = &shared.machine;
    match places.sibling_given(to, quest) {
        Ok(true) => Ok(()),
        Ok(false) => {
            // A finding names the room only where a quest is given by the word.
            let named = crate::share::exchange::sibling_name(to);
            let to = crate::sprout::said_back(to);
            let ends = if named {
                format!(
                    "Where {to} is no room beside {here}, ask the same carry to one that was \
                     given {quest}; where it is one, no ask of a seat's gives it a quest or \
                     brings that word: tell your orchestrator, as a finding, that {here} \
                     holds no word that {to} was given {quest}"
                )
            } else {
                format!(
                    "{to} can be no name a room is given a quest by: ask the same carry to \
                     a room beside {here} that was given {quest}"
                )
            };
            Err(format!(
                "{here} keeps no word of the machine that made it that {to} was given \
                 {quest}, and a seat carries itself only to a room beside {here} that was, so \
                 {address} isn't carried. {ends}"
            ))
        }
        Err(error) => Err(shared.given_unread((address, to), &error)),
    }
}

/// [`fence_proved`], for the tests of a seat's own carry: what the carry's
/// turn judges, asked with no socket and no wait before it.
#[cfg(test)]
pub(in crate::node) fn fence_proved_at_its_turn<S>(
    shared: &Shared<S>,
    holdings: &Holdings,
    session: (&str, &str),
) -> Result<Kind, String> {
    fence_proved(shared, holdings, session)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A seat asking in a loop would have its node keep a line, write a
    // steer and hold a thread for each ask, and tell its cell of each.
    #[test]
    fn a_holds_session_is_carried_one_at_a_time_and_told_once_a_minute() {
        let folder = Path::new("/skiff/paced/held");
        // The holds are one process's, every test's among them, and
        // a look lets go each whose carry ended and whose seat was
        // told a minute or more before it. So this tells 55 s back
        // and looks 5 s on at most: no look here lets go another
        // test's hold told less than 55 s before this began, and no
        // other's look lets go one of these until 5 s after. Until
        // 8 December 2026 this told at the clock's time and looked
        // a minute and an hour on, and where it ran as the carry of
        // another test's seat ended, that seat's next ask was
        // carried on where its test held it refused.
        let back = Duration::from_secs(55);
        let now = (Instant::now().checked_sub(back)).expect("an instant 55 s before the clock's");
        let only = |hold: &str, after: u64| {
            Going::only(folder, hold, now + Duration::from_secs(after)).map_err(|why| {
                let still = why.contains("still carries on the carry");
                assert!(still || why.contains("less than a minute ago"), "{why}");
                still
            })
        };
        let first = only("5e551011", 0).expect("the first is taken");
        assert_eq!(
            only("5e551011", 0).err(),
            Some(true),
            "while it goes on, its hold asks no other"
        );
        let other = only("6f662122", 0).expect("another hold's is its own");
        let elsewhere = Going::only(Path::new("/tern/paced/held"), "5e551011", now)
            .expect("and another node's hold of that name is another");
        // Refused before its seat was told, it paces nothing.
        drop(first);
        let again = only("5e551011", 0).expect("a carry never told paces none");
        Going::told(folder, "5e551011", now);
        assert_eq!(
            only("5e551011", 60).err(),
            Some(true),
            "a minute on too, while it goes on"
        );
        drop(again);
        assert_eq!(
            only("5e551011", 59).err(),
            Some(false),
            "once it ended, its seat is told no other within the minute"
        );
        let later = only("5e551011", 60).expect("and is told the next a minute on");
        // One that ended before it was kept as told is paced all the same.
        drop(other);
        Going::told(folder, "6f662122", now);
        assert_eq!(only("6f662122", 1).err(), Some(false), "told, so paced");
        drop((later, elsewhere));
    }
}
