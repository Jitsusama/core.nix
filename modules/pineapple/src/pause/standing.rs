//! What keeps a stop on everything holding while it stands, as [`tend`]
//! does at each look: agents' work and timers started since are held
//! again, and agents' starts found open are refused again.
//!
//! [`tend`]: super::tend

use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

mod lists;
mod unread;

pub(super) use lists::{Beside, kept, note_parted, part_shown, unlisted_at_stop};
use lists::{note_shown, shown_again, unkept, unlisted, unnoted};
pub(super) use unread::{unpaused, unread, unread_unkept};

use super::afresh::AFRESH;
use super::system::unanswered;
use super::{
    Plan, RETRY_MS, Runs, Tended, Unheld, couldnt, named, names, place_paused, reach, units,
    write_paused,
};

/// What holding agents' work and timers again, while a stop stands,
/// came to.
pub(super) struct Held {
    /// The work and timers new to the stop, frozen or stopped now, but
    /// for those missed.
    pub paused: Vec<String>,
    /// Those of them the stop couldn't list when it was said, which
    /// ran then or started since.
    pub missed: Vec<String>,
    /// The timers the stop had noted before this look, found running
    /// and stopped. One it noted and couldn't stop is among them at the
    /// look that stops it, so this isn't each timer something started
    /// again.
    pub found: Vec<String>,
    /// Each way it couldn't be held, with what that leaves running and
    /// when it is tried again.
    pub unheld: Vec<Unheld>,
}

/// Freezes agents' work and stops agents' timers running again since the
/// stop `paused`, which a restart of the user's manager or a switch may
/// have started, and adds them to what it paused; answers those that are
/// new to it, and apart from them each timer it had noted that this
/// look found running and stopped, so that one something keeps
/// starting isn't told as new at every look.
///
/// Every unit of agents' work is frozen again each time, not only those
/// systemd says run: the jobs sorter thaws a scope by writing its cgroup
/// itself, and systemd goes on saying it is frozen.
///
/// What is new is written down before it is paused, so a resume undoes
/// whatever this pauses. Where the record can't be written, the work it
/// already names is frozen again and the timers it names stopped again
/// all the same, and what is new runs on. Where systemd can't list the
/// work or the timers, those the record names are held again too, and
/// any started since run on; but where it gave the list no answer they
/// aren't, since it would answer a hold no sooner, and each wait holds
/// up the look and a resume waiting on the stop's folder. A systemd
/// that named what runs and gave the show of it all no answer did
/// answer, so the work the record names is frozen again; and where it
/// then showed some parts of what runs and not others, the work among
/// those shown is held with what the record names among the rest, and
/// what the record doesn't name among the rest runs on. Each of
/// those, and each timer systemd couldn't stop or unit it couldn't
/// freeze, is answered as what couldn't be held and not as paused, each
/// way of failing as a thing of its own, so that the journal rations
/// them apart and one whose words keep changing never spends another's
/// lines. A record written whose folder couldn't be synced is one
/// written, and nothing is told of it here, since nothing noted here
/// outlasts a power loss: what was frozen runs after one, and a timer
/// running then is noted and stopped as one started since, by any look
/// the loss leaves a record for. Where it leaves none, as under a
/// failure that began before the stop, the look after keeps one
/// afresh for a stop said here that stands still, and says so
/// (src/pause/afresh.rs). Nothing
/// here fails the look, so agents' starts are still looked at after it.
///
/// Work or timers the stop couldn't list whole, which its record says
/// as [`UNLISTED`], ran then or started since, so what a look finds new
/// of them is answered as missed, until a look lists them whole and
/// writes that down; what it finds after did start since.
///
/// Where other stops stand `beside` this one, what a look that can't
/// list them, or is shown only a part, tells as running on is what no
/// standing stop's record names, rather than what this one's doesn't.
pub(super) fn hold(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    beside: Beside,
    (at, kept): (u64, Option<&str>),
    runs: &mut dyn Runs,
) -> Held {
    let froze = names(paused, "froze");
    let stopped = names(paused, "timers");
    let unsure = names(paused, UNLISTED);
    let (mut unheld, mut whole) = (Vec::new(), Vec::new());
    let mut noted = paused.clone();
    let found = units::agents_work(plan, runs, kept);
    let reshown = note_shown(&mut noted, &found, kept.is_some(), at);
    let (mut again, work) = match found {
        Ok(found) => {
            let (again, new, told) = shown_again(found, &froze, beside.stands);
            if told.as_ref().is_none_or(|told| told.what != WORK_SHOWN) {
                whole.push("work");
            }
            unheld.extend(told);
            (again, new)
        }
        Err(why) => {
            let unasked = (!why.answered()).then_some("what the stop froze isn't frozen again");
            let (again, told) = unlisted("work", &froze, &unsure, beside, why.why(), unasked);
            unheld.push(told);
            (again, Vec::new())
        }
    };
    let (mut timers, running) = match units::active_timers(plan, runs) {
        Ok(timers) => {
            whole.push("timers");
            (timers.clone(), timers)
        }
        Err(why) => {
            let unasked = unanswered(&why).then_some("those the stop stopped aren't stopped again");
            let (again, told) = unlisted("timers", &stopped, &unsure, beside, &why, unasked);
            unheld.push(told);
            (again, Vec::new())
        }
    };
    let unnamed = |timer: &&String| !stopped.contains(*timer);
    let new = running.iter().filter(unnamed);
    let mut held: Vec<String> = work.iter().chain(new).cloned().collect();
    let mut found = running.clone();
    found.retain(|timer| stopped.contains(timer));
    let left = unsure
        .iter()
        .filter(|thing| !whole.contains(&thing.as_str()));
    let left: Vec<&String> = left.collect();
    let fresh = !work.is_empty() || timers.iter().any(|timer| unnamed(&timer));
    let of = |one: &String| if work.contains(one) { "work" } else { "timers" };
    let missed = |one: &String| unsure.iter().any(|thing| thing == of(one));
    if fresh || reshown || left.len() < unsure.len() {
        let id = paused["id"].as_str().unwrap_or_default().to_owned();
        if left.is_empty() {
            noted.as_object_mut().map(|record| record.remove(UNLISTED));
        } else {
            noted[UNLISTED] = json!(left);
        }
        noted["froze"] = json!(froze.iter().chain(&work).collect::<Vec<_>>());
        noted["timers"] = json!(
            stopped
                .iter()
                .chain(timers.iter().filter(unnamed))
                .collect::<Vec<_>>()
        );
        match write_paused(state, &id, &noted) {
            Ok(()) => *paused = noted,
            Err(error) => {
                again.retain(|unit| froze.contains(unit));
                timers.retain(|timer| stopped.contains(timer));
                // Where only what the stop couldn't list was to be struck
                // out, nothing runs on for want of the note: the record
                // says it still, and is written at a look that can.
                unheld.extend(fresh.then(|| unnoted(held.iter().any(missed), &error)));
                // The one show is asked at the next look, nothing being
                // kept of it, so the line of the parts says that.
                if reshown {
                    unkept(&mut unheld, &noted, &error);
                }
                held.clear();
            }
        }
    }
    // Written down first, so a resume undoes whatever this pauses. What
    // still runs is looked at again next time.
    if !timers.is_empty()
        && let Some((running, why)) = units::stop(plan, runs, &timers)
    {
        let told = couldnt(&format!("stop agents' timers {}", named(&running)), &why);
        unheld.push(Unheld {
            what: TIMERS.to_owned(),
            why: format!("{told}; they are stopped again at each look"),
        });
        held.retain(|one| !running.contains(one));
        found.retain(|one| !running.contains(one));
    }
    if let Some((unfrozen, why)) = units::settle(plan, runs, "freeze", &again) {
        let told = couldnt(&format!("freeze {}", named(&unfrozen)), &why);
        unheld.push(Unheld {
            what: FROZEN.to_owned(),
            why: format!("{told}; it is frozen again at each look"),
        });
        held.retain(|one| !unfrozen.contains(one));
    }
    let (missed, paused) = held.into_iter().partition(missed);
    Held {
        paused,
        missed,
        found,
        unheld,
    }
}

/// What asking agents' starts refused again, while a stop stands, came
/// to.
#[derive(Default)]
pub(super) struct Asked {
    /// Whether each realm's starts were listed, so a realm that fails
    /// nothing here no longer fails.
    pub listed: bool,
    /// The realms mycelium says are refused now.
    pub refused: Vec<String>,
    /// The realms whose list said their starts stood refused already.
    pub stand: Vec<String>,
    /// The realms listed open, asked refused and not said to stand
    /// so, which the stop keeps as its hold may land yet.
    pub unrefused: Vec<String>,
    /// The realms listed open and left so with no hold of the stop's
    /// that may land: never asked, as the record couldn't keep them,
    /// or asked, refused by their node and listed open after, so
    /// forgotten where the record could be written.
    pub open: Vec<String>,
    /// Each thing that couldn't be done, with what it leaves open.
    pub failed: Vec<Unheld>,
}

/// Refuses agents' starts again in each realm where mycelium lists them
/// open while the stop `paused` stands: a realm whose node refused the
/// hold at the stop, which nothing else asks again, or one let go since.
/// A realm whose list doesn't say is told and left, since asked all the
/// same a hold Joel placed before the stop would become the stop's to
/// let go, and it is listed again in a minute.
///
/// Each realm is written into what the stop paused before it is asked,
/// so a tend cut off part way still has each let go that it may have
/// refused; one whose node then says it refused nothing is taken out
/// again at an ask whose record can be written, whenever it was
/// written, so a stop or a tend cut off leaves a refusing realm kept
/// only until the next such ask that lists it open. A resume that
/// comes first asks that node each minute, which Joel is told.
///
/// The realms are asked a minute after the stop and each minute after,
/// as a resume is tried again, rather than at each look; a stop kept
/// before it noted when, or noted ahead of a clock since stepped back,
/// is asked at once. When is noted before anything is asked. Where
/// that note can't be written and the record names a realm, each realm
/// is listed as ever and nothing is asked of starts it couldn't keep,
/// but the realms it names already are asked refused all the same, as
/// nothing more need be kept for a resume to let them go: each minute
/// too, by `minded`, which holds when in place of the record, or up
/// to two where a clock stepped back catches up a record noted ahead,
/// whose own minute then waits; until a look whose note takes, which
/// asks at once, as it can keep the realms those asks left open.
/// Where that note can't be written and the record names no realm,
/// nothing is listed for or asked, and it is told at each look. Where
/// when is noted and the realms then found open can't be, they are
/// listed already and the record's minute paces the next ask: those
/// of them the record names are asked, and the rest answered as left
/// open. Answers none while the record's minute waits; only that the
/// record couldn't be written while `minded`'s does, or where when
/// can't be noted in a record naming no realm, so a look that lists
/// for another stop doesn't say it can be again; or else the realms
/// mycelium says are refused now and each thing that couldn't be
/// done, a record that couldn't be written among them and one whose
/// folder the ask left unsynced, with what it leaves open and when it
/// is tried again: nothing here fails the look.
pub(super) fn hold_starts(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    at: u64,
    minded: &mut Minded,
    runs: &mut dyn Runs,
) -> Option<Asked> {
    let waits = paused["starts_asked"]
        .as_u64()
        .is_some_and(|asked| waits(asked, at));
    if plan.mycelium.is_none() || waits {
        return None;
    }
    let mut unsynced = None;
    let mut asked = ask_starts(plan, state, paused, (at, minded), runs, &mut unsynced);
    if let Some(error) = unsynced {
        asked.failed.push(Unheld {
            what: SYNC.to_owned(),
            why: format!(
                "couldn't sync the folder a stop's record is kept in: {error}; the record is \
                 in place, but a power loss may leave an earlier one, or none: with none \
                 a look keeps one afresh that names nothing this one did, and either \
                 way the starts of any realm still refused then that what is left doesn't \
                 name would stay refused past a resume; it is synced again each time the \
                 record is written"
            ),
        });
    }
    Some(asked)
}

/// Whether an ask of agents' starts made at `asked` waits its minute
/// yet at `at`: one noted ahead of a clock since stepped back doesn't.
fn waits(asked: u64, at: u64) -> bool {
    asked <= at && at < asked.saturating_add(RETRY_MS)
}

/// When each standing stop's starts were last asked with the ask
/// unnoted, by the stop's id, as the daemon minds it from one look to
/// the next: where a stop's record can't be written, this keeps the
/// ask of the realms it names to each minute, as the record does
/// where it can. A stop's time is forgotten once a note of its takes,
/// as the record then holds when; one a stop left as it ended
/// unwritten stays, and no other stop has its id.
#[derive(Default)]
pub(super) struct Minded(BTreeMap<String, u64>);

/// Asks as [`hold_starts`] says, and leaves in `unsynced` why the last
/// record it put in place was left with its folder unsynced, or none.
fn ask_starts(
    plan: &Plan,
    state: &Path,
    paused: &mut Value,
    (at, minded): (u64, &mut Minded),
    runs: &mut dyn Runs,
    unsynced: &mut Option<io::Error>,
) -> Asked {
    let id = paused["id"].as_str().unwrap_or_default().to_owned();
    let mut asked = Asked::default();
    let kept = names(paused, "starts");
    paused["starts_asked"] = json!(at);
    let mut written = true;
    if let Err(error) = note(state, &id, paused, unsynced) {
        let again = "the note is tried again at each look";
        asked.failed.push(unasked(&error, &kept, again));
        let minute = minded.0.get(&id).is_some_and(|&last| waits(last, at));
        if kept.is_empty() || minute {
            return asked;
        }
        minded.0.insert(id.clone(), at);
        written = false;
    } else {
        minded.0.remove(&id);
    }
    let mut open = list_open(plan, runs, &mut asked);
    if open.is_empty() {
        return asked;
    }
    let with = |kept: &[String], more: &mut dyn Iterator<Item = &String>| {
        let mut all = kept.to_vec();
        for realm in more {
            if !all.contains(realm) {
                all.push(realm.clone());
            }
        }
        json!(all)
    };
    if written {
        paused["starts"] = with(&kept, &mut open.iter().map(|(realm, _)| realm));
        if let Err(error) = note(state, &id, paused, unsynced) {
            let again = "they are listed again in a minute";
            asked.failed.push(unasked(&error, &kept, again));
            written = false;
        }
    }
    if !written {
        // Only a realm the record names already has a resume that lets
        // it go, so only those are asked.
        let (named, unnamed) = open
            .into_iter()
            .partition(|(realm, _)| kept.contains(realm));
        open = named;
        let unnamed: Vec<(String, reach::Listed)> = unnamed;
        asked.open = unnamed.into_iter().map(|(realm, _)| realm).collect();
        if open.is_empty() {
            return asked;
        }
    }
    let mut unrefused = Vec::new();
    let refused = reach::refuse_starts(plan, runs, &open, &mut unrefused);
    let held = |realm: &String| refused.iter().any(|(one, _)| one == realm);
    let left = unrefused.iter().map(|(realm, _)| realm.clone());
    let (unrefused_yet, open_yet): (Vec<String>, Vec<String>) = left.partition(held);
    asked.unrefused = unrefused_yet;
    asked.open.extend(open_yet);
    asked
        .failed
        .extend(unrefused.into_iter().map(|(realm, why)| {
            let told = format!(
                "{why}; agents may start there through the stop, and they are asked again each \
             minute"
            );
            starts_in(&realm, told)
        }));
    asked.refused = refused
        .iter()
        .filter(|(_, stands)| *stands)
        .map(|(realm, _)| realm.clone())
        .collect();
    if !written {
        // Nothing is forgotten where nothing can be written: the realm
        // stays named until an ask whose record can be.
        return asked;
    }
    // A realm whose node said it refused nothing is forgotten again, as
    // at the stop, though the stop or a tend cut off had kept it.
    let still: Vec<String> = kept
        .into_iter()
        .filter(|realm| held(realm) || !open.iter().any(|(one, _)| one == realm))
        .collect();
    paused["starts"] = with(&still, &mut refused.iter().map(|(realm, _)| realm));
    if let Err(error) = note(state, &id, paused, unsynced) {
        asked.failed.push(Unheld {
            what: RECORD.to_owned(),
            why: format!(
                "couldn't note which agents' starts the stop refused, so its resume lets go \
                 each it asked: {error}"
            ),
        });
    }
    asked
}

/// Lists each realm's starts, and answers those listed open; `asked`
/// is left saying they were listed, which stand refused already, and
/// each whose list didn't say.
fn list_open(plan: &Plan, runs: &mut dyn Runs, asked: &mut Asked) -> Vec<(String, reach::Listed)> {
    asked.listed = true;
    let mut open = Vec::new();
    let listed = reach::open_starts(plan, runs);
    // A realm the list leaves out is one it said stands refused.
    let unnamed = |realm: &String| !listed.iter().any(|(one, _)| one == realm);
    let realms = reach::realms(plan).into_iter();
    asked.stand = realms
        .map(Option::unwrap_or_default)
        .filter(unnamed)
        .collect();
    for (realm, listed) in listed {
        match &listed {
            Ok(_) => open.push((realm, listed)),
            Err(why) => asked
                .failed
                .push(starts_in(&realm, reach::unlisted(&realm, why))),
        }
    }
    open
}

/// What a look's asks of agents' starts came to so far, where more
/// than one stop asks in it.
#[derive(Default)]
pub(super) struct Gathered {
    /// The realms an ask of this look refused, or asked refused and
    /// wasn't told stand so: its stop's record keeps each to let go.
    kept: Vec<String>,
    /// The realms an ask of this look left open with no hold of its
    /// stop's that may land.
    open: Vec<String>,
}

impl Gathered {
    /// Adds what one stop's ask of agents' starts came to, `asked`, to
    /// what the look `tended` so far, so that no realm is told as both
    /// refused and open where several stops ask in one look: starts
    /// this ask refused or listed as refused already, after an ask of
    /// them failed, are told as they stand alone, since the failure
    /// told after would leave the journal's last word that they are
    /// open, and starts this ask listed open and left so after they
    /// were refused, as where something let them go in between, are
    /// told as that alone. A list that didn't answer says nothing of
    /// how they stand, so it is told beside what came before.
    ///
    /// Starts this ask lists as refused that an earlier ask of the
    /// look keeps, and that aren't told as refused as it is, are told
    /// as refused again, as a hold refused that a second list shows
    /// landed is (reach.rs): the look saw them open while a stop
    /// stood, which no line would say otherwise, and the stop that
    /// asked keeps them to let go. Starts an earlier ask left open
    /// with no hold that may land, which no ask of the look keeps,
    /// stay told as that though this ask lists them refused, as does
    /// a list of them that didn't answer in between: the look knows of
    /// no stop whose resume lets that hold go, so it doesn't tell it
    /// as one refused, and what was told of them ends at the next look
    /// that lists them refused with nothing they rest on failing.
    pub(super) fn gather(&mut self, tended: &mut Tended, asked: Asked) {
        let open = |realm: &String| {
            let each = [&asked.unrefused, &asked.open, &asked.refused];
            each.iter().any(|some| some.contains(realm))
        };
        tended.refused.retain(|realm| !open(realm));
        let shut = |what: &str| {
            let kept = |realm: &&String| self.kept.contains(realm) || !self.open.contains(realm);
            let stand = asked.stand.iter().filter(kept);
            let mut shut = asked.refused.iter().chain(stand);
            shut.any(|realm| starts_of(realm) == what)
        };
        tended.unheld.retain(|one| !shut(&one.what));
        for realm in asked.stand {
            if self.kept.contains(&realm) && !tended.refused.contains(&realm) {
                tended.refused.push(realm);
            }
        }
        let kept = asked.refused.iter().chain(&asked.unrefused);
        self.kept.extend(kept.cloned());
        self.open.extend(asked.open);
        tended.refused.extend(asked.refused);
        tended.unheld.extend(asked.failed);
        tended.asked_starts |= asked.listed;
    }
}

/// What a failure to write the stop's record is told as being of.
const RECORD: &str = "record";
/// What a record an ask of agents' starts left in place, with its
/// folder unsynced, is told as being of. It is told only at such an
/// ask, and its end is said as a record's is, at one that fails neither.
/// Each stop's ask tells its own: where several stand, one's sync isn't
/// weighed against another's in the same look, nor against the sync of
/// a look's note of work, though all are of the one folder.
const SYNC: &str = "record's sync";

/// Writes `paused` as the record of the stop `id`, as an ask of agents'
/// starts does, and where it is in place leaves in `unsynced` why its
/// folder couldn't be synced, or none where it was: every write syncs
/// the one folder, so a sync that succeeds keeps each record before it
/// too, and only what the ask's last record in place left is told. The
/// record is in place, so the ask goes on as with one written; only a
/// power loss could bring back an earlier one, the last whose folder
/// was synced, or none where none was, as under a failure that began
/// before the stop. With none, the look after keeps one afresh that
/// names no realm (src/pause/afresh.rs), and asks each again; either
/// way a resume would leave refused the starts of any realm still
/// refused then that what is left doesn't name, since a look writes
/// down only a realm it finds open. It is told whichever write was
/// left unsynced, though where only the ask's third was, which only
/// takes realms out of what its second wrote, none is left unnamed. A
/// write that fails leaves `unsynced` as it was, as it leaves the
/// record.
fn note(
    state: &Path,
    id: &str,
    paused: &Value,
    unsynced: &mut Option<io::Error>,
) -> io::Result<()> {
    *unsynced = place_paused(state, id, paused, File::sync_all)?;
    Ok(())
}

/// What a stop is told as being of where the machine couldn't read its
/// own record at a look, which then took it neither for standing nor
/// for resumed. Each such stop tells its own under this.
const UNREAD: &str = "stop's record";

/// What the records of what a stop paused that gave none at a look,
/// or their folder that didn't list whole, are told as being of, in
/// one line for them all: with one unread the look takes its stop
/// for none, so holds nothing again for it and undoes nothing of it.
const UNPAUSED: &str = "pause's record";

/// Whether what was told of `what` is kept once none of the last
/// look's stops stands, where the rest is told afresh: so of a stop's
/// own record unread, and of what a stop paused unread, whose stop no
/// look counts among those standing. The look that reads it may find its stop
/// resumed, and so none standing, and the end is still to be said
/// there; and a record that reads by turns, of a stop resumed whose
/// undo isn't done, has no stop standing at each look that reads it,
/// so its lines of the last hour must still count, or it would be
/// told at every other look. So too of what couldn't be kept afresh,
/// whose stop is held by no look and so counted by none.
pub(super) fn outlasts_its_stop(what: &str) -> bool {
    what == UNREAD || what == UNPAUSED || what == AFRESH
}

/// What agents' work and timers started since the stop are told as being
/// of where they couldn't be written down.
pub(super) const WORK: &str = "work";
/// What agents' work, and then their timers, are told as being of where
/// systemd couldn't list them.
const WORK_LISTED: &str = "work's list";
const TIMERS_LISTED: &str = "timers' list";
/// What agents' work is told as being of where systemd showed some of
/// the running units and not the rest: a thing of its own, so its words
/// never spend the lines of work that couldn't be listed at all; and
/// where it showed them all, but only in parts.
const WORK_SHOWN: &str = "work's show";
const WORK_PARTED: &str = "work's parts";
/// Where a stop's record names which of agents' work and timers the
/// stop couldn't list whole, until a look has: absent where it listed
/// both.
pub(super) const UNLISTED: &str = "unlisted";

/// What agents' timers are told as being of where systemd couldn't stop
/// them, and their work where it couldn't freeze it.
pub(super) const TIMERS: &str = "timers";
const FROZEN: &str = "work's freeze";

/// Whether `what` couldn't be held is of agents' work or timers, or
/// is a stop's own record or what a stop paused here left unread, or
/// kept by none, which unlike the rest are looked at in every look.
pub(super) fn each_look(what: &str) -> bool {
    [
        WORK,
        WORK_LISTED,
        WORK_SHOWN,
        WORK_PARTED,
        TIMERS_LISTED,
        TIMERS,
        FROZEN,
        UNREAD,
        UNPAUSED,
        AFRESH,
    ]
    .contains(&what)
}

/// Each thing whose failing at a look leaves that look saying nothing
/// of `what` that couldn't be held: work that couldn't be listed leaves
/// none to freeze, what couldn't be written down is left running, and
/// where starts' asking couldn't be noted only those the record names
/// are asked, the rest left open with no failure of their own to say
/// so: such a look is taken as saying nothing of any realm's starts,
/// so one it found refused has its end said only once the record is
/// written, and nothing of the record's sync either, told only at an
/// ask that puts a record in place. Work
/// shown only in part leaves it unknown whether all of it is noted and
/// frozen; and work that couldn't be listed, or was shown only in
/// part, says nothing of whether systemd would show it all, in parts
/// or in one ask. Work listed again rests on neither: a look that
/// shows a part says the list's failing ended, in words of
/// [`held_again`] that say a part still goes unshown, so that the
/// list failing after is told again and the last word isn't of a
/// part held. A stop's own record unread rests on nothing, as what
/// a stop paused unread does; what rests on the first is every other
/// thing but the second, which [`unlooked`] says once. What couldn't
/// be kept afresh rests on the second: beside a record unread, which
/// may be the stop's, none is kept.
fn rests_on(what: &str) -> &'static [&'static str] {
    match what {
        WORK => &[WORK_LISTED, WORK_SHOWN, TIMERS_LISTED],
        TIMERS => &[TIMERS_LISTED, WORK],
        FROZEN => &[WORK_LISTED, WORK_SHOWN, WORK],
        WORK_SHOWN => &[WORK_LISTED],
        WORK_PARTED => &[WORK_LISTED, WORK_SHOWN],
        RECORD | WORK_LISTED | TIMERS_LISTED | UNREAD | UNPAUSED => &[],
        AFRESH => &[UNPAUSED],
        _ => &[RECORD],
    }
}

/// Whether a look looked at none of `what` that couldn't be held,
/// `fails` saying of each thing whether that look couldn't hold it:
/// so where something `what` [`rests_on`] fails, and where a stop's
/// own record went unread. A look that couldn't read one held nothing
/// for that stop, so it says nothing of what any stop couldn't hold,
/// one that stands beside it and was held among them, whose ends wait
/// until each record reads. That is said here once, for whatever
/// `what` is, so a thing told of later rests on the record too with
/// nothing added for it; of the record itself it says only that a
/// look where it went unread says no end of it. What a stop paused
/// unread is the one thing it leaves out: every look reads those
/// records, whatever of the stops it couldn't, so its end is said
/// where it is so.
pub(super) fn unlooked(what: &str, fails: impl Fn(&str) -> bool) -> bool {
    (what != UNPAUSED && fails(UNREAD)) || rests_on(what).iter().any(|on| fails(on))
}

/// Whether the end of `what` waits for a look whose read of the stops
/// left none told unread still: so of a stop's own record unread,
/// whose stop a look that only didn't come to it says nothing of, and
/// of what couldn't be kept afresh, since one told unread whose pause
/// is then taken away may stand with nothing kept, no line saying so.
pub(super) fn ends_with_the_stops_read(what: &str) -> bool {
    what == UNREAD || what == AFRESH
}

/// What is said once a look that looked at `what` that couldn't be
/// held finds it held, in words that hold however that came about and
/// claim no more than the look showed: a unit that wouldn't freeze may
/// have ended, starts that couldn't be refused may have been refused by
/// another, and a record written at this look is not each write that
/// failed made again. Work listed again at a look that showed only a
/// part, which `fails` says of each thing that look couldn't hold, is
/// said to be but for that part, whose own line may be held back and
/// would leave this the last word; the part comes first, so that
/// words put after are read of the list. None for a
/// thing this doesn't know, which is
/// neither of those nor a realm's starts as [`starts_of`] names them,
/// so its end goes unsaid rather than said in words about another.
pub(super) fn held_again(what: &str, fails: impl Fn(&str) -> bool) -> Option<String> {
    let held = match what {
        WORK => "none of agents' work or timers started since the stop is left unnoted",
        WORK_LISTED if told_beside(what, fails).is_some() => {
            "but for any among the running units systemd still doesn't show, agents' \
             work is listed again"
        }
        WORK_LISTED => "agents' work is listed again",
        WORK_SHOWN => "systemd shows every running unit again",
        WORK_PARTED => "systemd shows the running units in one ask again",
        TIMERS_LISTED => "agents' timers are listed again",
        TIMERS => "none of agents' timers is left running",
        FROZEN => "none of agents' work systemd lists as running is left unfrozen",
        RECORD => "what a stop notes of agents' starts can be written again",
        SYNC => "the folder a stop's record is kept in is synced again",
        UNREAD => "no stop's own record is left unread",
        UNPAUSED => "no record of what a stop paused here is left unread",
        AFRESH => "no stop said here stands with nothing kept of what it pauses",
        starts if starts == "starts" || starts.starts_with("starts in ") => {
            return Some(format!("agents' {starts} stand refused"));
        }
        _ => return None,
    };
    Some(held.to_owned())
}

/// The other thing the end of `what` tells of as failing still, where
/// [`held_again`] words it so at a look `fails` says of: a part of the
/// running units not shown, beside work listed again. That counts as
/// the other told, so its own end is said though its line was held
/// back.
pub(super) fn told_beside(what: &str, fails: impl Fn(&str) -> bool) -> Option<&'static str> {
    (what == WORK_LISTED && fails(WORK_SHOWN)).then_some(WORK_SHOWN)
}

/// What the starts of `realm`, mycelium's own as the empty name, are
/// told as being of where they couldn't be refused again.
pub(super) fn starts_of(realm: &str) -> String {
    if realm.is_empty() {
        "starts".to_owned()
    } else {
        format!("starts in {realm}")
    }
}

/// `why` the starts of `realm`, mycelium's own as the empty name,
/// couldn't be refused again, as what couldn't be held.
fn starts_in(realm: &str, why: String) -> Unheld {
    Unheld {
        what: starts_of(realm),
        why,
    }
}

/// What Joel is told when the stop's record can't be written before
/// agents' starts are asked refused again, so they aren't, but for
/// those of the realms it names already, `kept`, with when it is tried
/// `again`.
fn unasked(error: &io::Error, kept: &[String], again: &str) -> Unheld {
    let (asked, open) = if kept.is_empty() {
        ("they aren't asked", "they stand")
    } else {
        (
            "only those the stop's record names already are asked",
            "others stand",
        )
    };
    Unheld {
        what: RECORD.to_owned(),
        why: format!(
            "couldn't note that agents' starts are asked refused again, so {asked}: \
             {error}; where {open} open agents may start through the stop, and {again}"
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io;

    use serde_json::json;

    use super::place_paused;

    #[test]
    fn a_record_whose_folders_sync_fails_is_in_place_and_why_is_answered() {
        let name = format!("pineapple-pause-placed-{}", std::process::id());
        let state = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&state);
        let paused = json!({"id": "stop-all-1", "starts": ["late"]});
        let fails = |_: &File| Err(io::Error::other("the disk said no"));
        let unsynced = place_paused(&state, "stop-all-1", &paused, fails);
        let kept = fs::read_to_string(state.join("paused/stop-all-1.json"));
        assert!(
            matches!(&unsynced, Ok(Some(why)) if why.to_string() == "the disk said no")
                && kept.as_ref().is_ok_and(|kept| kept.contains("late")),
            "a folder that opens and whose sync then fails answers why, as one that \
             can't be opened does, with the record in place: {unsynced:?} {kept:?}"
        );
        let synced = place_paused(&state, "stop-all-1", &paused, File::sync_all);
        assert!(
            matches!(synced, Ok(None)),
            "and one that syncs answers none: {synced:?}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
