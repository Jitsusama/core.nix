//! What the node does of a carry a worker it made told it of, one
//! that worker made to a worker beside it: it gives the worker the
//! session went to a session on the quest, so what is written there
//! comes home.
//!
//! Two workers carry a session between them over their own link,
//! whether this node is up or not, and this node takes nothing a
//! worker says of a quest it never gave it. So a session carried
//! while this node was silent would write where it landed and none
//! of it would reach here. Each worker tells the machine that made
//! it of the carries that left it, and that machine's end of the
//! link keeps them under the worker's name. Each minute this node
//! reads what its workers told and gives by it, as it gives for a
//! carry it asks itself ([`through::session_for_asked`]).
//!
//! A worker's word gives no more than that worker holds: only a
//! quest this machine's own marks say it was given to write or as a
//! session, only to a machine this node holds as a worker too, and
//! never over a person's taking back
//! ([`Places::give_as_carried_beside`]). A worker that is gone
//! before this node hears it tells nothing, so the worker its
//! session went to tells of the carry by the line the one that left
//! swore to, and this node gives by that (`sworn_beside.rs`).
//!
//! A worker whose node is one from before this, or keeps a line
//! of one, tells so too of a hypha a sprout gave the worker beside
//! it on that worker's own word, for a lane it began there
//! (`gave_beside.rs`): a line as a carry's, named by the sprout's
//! id under `sprout` where a carry's names its session. It is given
//! by as a carry is, under the same marks, and the log says a
//! sprout of it where it says a carry of the other.

use std::collections::BTreeSet;

use serde_json::Value;

use super::super::Shared;
use crate::carry::through;
use crate::facts;
use crate::share::exchange::{CarriedBeside, Places};
use crate::share::ledger::is_quest;
use crate::sprout::is_sprout_id;
use crate::store::Store;

/// How this node heard of a carry between two workers it made.
#[derive(Clone, Copy)]
pub(super) enum Heard {
    /// The worker the session left told of it over its own link.
    Told,
    /// The worker the session went to told of the line the one it
    /// left swore to, whose hash held.
    Sworn,
}

impl<S: Store> Shared<S> {
    /// What the node does of carries each minute: it tells its links
    /// of its own ([`Self::tell_carries`]), and gives by those its
    /// workers told ([`Self::give_told_beside`]) and by those they
    /// tell were sworn to them ([`Self::give_sworn_beside`]), off
    /// its one thread
    /// where there is a runtime to run that on, since a gift holds a
    /// quest's ledger and this machine's gifts, which a person's
    /// command may hold for seconds.
    pub(in crate::node) fn carries_each_minute(&self) {
        self.tell_carries();
        if self.shares.is_none() {
            return;
        }
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                let shared = self.clone();
                drop(runtime.spawn_blocking(move || shared.give_beside()));
            }
            Err(_) => self.give_beside(),
        }
    }

    /// Gives by the carries its workers told of and then by those
    /// sworn, in that order, so a carry heard both ways is given by
    /// the telling of the worker that made it.
    fn give_beside(&self) {
        self.give_told_beside();
        self.give_sworn_beside();
    }

    /// Gives, for each carry a worker this node made told it of that
    /// left that worker for another this node made, the worker it
    /// went to a session on its quest
    /// ([`Places::give_as_carried_beside`]). Only a line that names
    /// its teller as where it left, says its session left and
    /// refused nothing, and names a quest by an id is read: a worker
    /// tells of what it carried, and one only ordered may yet be
    /// refused. Both machines are workers by this node's own word
    /// ([`Self::others`]), never by what either declares: the one
    /// that told by its link's way in alone, since a link lets go
    /// of all told under a worker's name as it opens and keeps after
    /// only what a worker tells that a make booked, or that this
    /// node's program dialled at a place that is its name, and the
    /// one it went
    /// to by that or by this node's book naming it one for agents,
    /// which reads as no worker until its link is back. Each
    /// pair is judged once a minute by the marks alone, which costs
    /// a few looks at the disk, and the quest's ledger is held only
    /// for one that would be given. The log says each gift, and once
    /// each thing that withholds one.
    fn give_told_beside(&self) {
        let Some(shares) = self.shares.as_deref() else {
            return;
        };
        let others = self.others();
        let linked = |name: &str| others.iter().any(|one| one.worker && one.name == name);
        let worker = |name: &str| {
            let made = |one: &&facts::Machine| one.worker || one.held_for == facts::HeldFor::Agents;
            others.iter().filter(made).any(|one| one.name == name)
        };
        let mut judged = BTreeSet::new();
        for (teller, told) in self.store.told_carries() {
            if !linked(&teller) {
                continue;
            }
            for carry in &told {
                let Some((to, quest)) = carried_beside(carry, &teller) else {
                    continue;
                };
                if !worker(to) || !judged.insert((teller.clone(), to.to_owned(), quest.to_owned()))
                {
                    continue;
                }
                let told = (teller.as_str(), Heard::Told);
                self.give_one_told(shares, told, (to, quest), sprouted(carry));
            }
        }
    }

    /// Gives `to` a session on `quest` for the carry `teller` told
    /// of, or swore to `to`, as `heard` says, or for the sprout it
    /// told of as `sprout`, where the marks say it may be and the
    /// quest may be given
    /// ([`through::may_be_given::a_session`]), and says what came of
    /// it. What withholds one is looked for first with nothing held,
    /// so a pair that stays withheld costs each minute no ledger and
    /// no walk of a handover, and again by the gift itself, holding
    /// this machine's gifts.
    pub(super) fn give_one_told(
        &self,
        shares: &Places,
        (teller, heard): (&str, Heard),
        (to, quest): (&str, &str),
        sprout: Option<&str>,
    ) {
        let writes = |worker: &str| {
            shares.given_to_write(worker, quest) || shares.given_a_session(worker, quest)
        };
        if writes(to) {
            return;
        }
        let what = if sprout.is_some() { "sprout" } else { "carry" };
        let said = match heard {
            Heard::Told => "told of",
            Heard::Sworn => "swore to",
        };
        let none = format!("{to} is given no session on {quest} for the {what} {teller} {said}");
        // One line held of each pair, whatever it then says, until
        // the session is given.
        let once = |line: String| {
            if self.unreadable.first_of(&none, &line) {
                said!("mycelium: {line}");
            }
        };
        let taken_back = |at: jiff::Timestamp| {
            format!(
                "{none}: a person took {quest} back from {to} here at {at}, which stands \
                 until one gives it again with `mycelium share {quest} --to {to} --wait`"
            )
        };
        let unread = |error: &std::io::Error| {
            format!("{none} yet, and it is judged again in a minute: {error}")
        };
        // One line a worker, however many quests it names that it
        // was never given: their ids are its own to make.
        if !writes(teller) {
            let about = format!("{teller} {said} a {what} of a hypha it isn't given here to write");
            let line = format!("{about}, {quest} to {to}, so its word gives none of it");
            if self.unreadable.first_of(&about, &line) {
                said!("mycelium: {line}");
            }
            return;
        }
        match shares.taken_back(to, quest) {
            Ok(Some(at)) if !shares.given_by_hand_since(to, quest) => return once(taken_back(at)),
            Err(error) => return once(unread(&error)),
            Ok(_) => {}
        }
        let held = match through::may_be_given::a_session(shares, quest) {
            Ok(held) => held,
            Err(why) => {
                let wrote = if sprout.is_some() {
                    "a lane sprouted there"
                } else {
                    "a session carried there"
                };
                return once(format!(
                    "{none}, since {why}; what {wrote} writes of it stays there"
                ));
            }
        };
        let gave = shares.give_as_carried_beside(teller, to, quest);
        drop(held);
        match gave {
            Ok(CarriedBeside::Gave { read }) => {
                self.unreadable.read_again(&none);
                say_gave((teller, heard), (to, quest), sprout, read);
            }
            Ok(CarriedBeside::TakenBack(at)) => once(taken_back(at)),
            Ok(CarriedBeside::Stood | CarriedBeside::NotTheTellers | CarriedBeside::Unnamed) => {}
            Err(error) => once(unread(&error)),
        }
    }
}

/// The machine and the quest of `carry`, a line `teller` told of its
/// carries, where it is one this node gives by: it left `teller` for
/// another machine, its session left and refused nothing, and its
/// quest is named by an id. A line the node of `teller` only asked
/// another machine to make names that machine as where it left, and
/// is that machine's to tell.
fn carried_beside<'a>(carry: &'a Value, teller: &str) -> Option<(&'a str, &'a str)> {
    let said = |name: &str| carry.get(name).and_then(Value::as_str);
    let left = carry.get("left") == Some(&Value::Bool(true)) && carry.get("refused").is_none();
    let (to, quest) = (said("to")?, said("quest")?);
    let beside = said("from") == Some(teller) && to != teller;
    (left && beside && is_quest(quest)).then_some((to, quest))
}

/// Says in the log that `to` is given a session on `quest` since
/// `teller` told of a carry there, or swore to one as `heard` says,
/// or told of the sprout `sprout`: whose the session is, a person's
/// where a gift to read stood (`read`), and how it is taken back.
fn say_gave(
    (teller, heard): (&str, Heard),
    (to, quest): (&str, &str),
    sprout: Option<&str>,
    read: bool,
) {
    let persons = "a person's, as its gift to read was";
    let back = format!("`mycelium unshare {quest} --from {to}`");
    let since = match heard {
        Heard::Told => format!("{teller} told this node"),
        Heard::Sworn => format!("{to} told this node that {teller} swore"),
    };
    if let Some(sprout) = sprout {
        let whose = if read { persons } else { "the sprout's own" };
        said!(
            "mycelium: {to} is given a session on {quest}, {whose}, since {since} it \
             sprouted a lane of it there, {sprout}; it stays so until the hypha ends or {back}"
        );
    } else {
        let whose = if read { persons } else { "the carry's own" };
        said!(
            "mycelium: {to} is given a session on {quest}, {whose}, since {since} it \
             carried a session of it there; it stays so until the hypha ends or {back}"
        );
    }
}

/// The id of the sprout whose gift `carry`, a line a worker told of
/// its carries, tells of, where it tells of one: a line that names
/// a sprout by an id of a sprout's shape ([`is_sprout_id`]) and no
/// session. Any other line is read as a carry's, as one a node from
/// before this told is.
fn sprouted(carry: &Value) -> Option<&str> {
    let said = |name: &str| carry.get(name).and_then(Value::as_str);
    let sprout = said("sprout").filter(|id| is_sprout_id(id));
    sprout.filter(|_| carry.get("session").is_none())
}
