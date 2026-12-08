//! What a look tells of agents' work and timers that systemd couldn't
//! list, or show whole, and that a look couldn't note; and what the
//! other stops standing hold beside the one it holds again, by which
//! those words are weighed.

use std::io;

use serde_json::{Value, json};

use super::super::system::unanswered;
use super::super::{Unheld, couldnt, names, units};
use super::{TIMERS_LISTED, WORK, WORK_LISTED, WORK_PARTED, WORK_SHOWN};

/// Under this a stop's record keeps that one show of the running units
/// got no answer: when a stop or a look that hadn't taken the record's
/// word asked it, from which its hour runs, and what it came to. A show
/// systemd refused is kept by none, as asking it again costs no wait.
const PARTED: &str = "parted";

/// How long a look takes a record's word that the one show gets no
/// answer, and asks the parts at once: an hour, in milliseconds.
const SHOW_AGAIN_MS: u64 = 3_600_000;

/// What one show of the running units came to, where the record
/// `paused` says it got no answer within the hour before `at`. None
/// where it says nothing of it, or nothing that reads as that; where
/// the hour is up; and where the clock reads earlier than when it was
/// noted. A clock set back by less than has passed since stretches the
/// hour by as much, and no more.
fn parted(paused: &Value, at: u64) -> Option<String> {
    let kept = &paused[PARTED];
    let since = at.checked_sub(kept["at"].as_u64()?)?;
    let why = kept["why"].as_str().filter(|why| unanswered(why))?;
    (since < SHOW_AGAIN_MS).then(|| why.to_owned())
}

/// Whether `other` is the record of a stop among `standing`, and one
/// not resumed.
fn stands(other: &Value, standing: &[String]) -> bool {
    let id = other["id"].as_str();
    other["undone"].is_null() && id.is_some_and(|id| standing.iter().any(|one| one == id))
}

/// What the look of `records[index]` takes as the one show's word, so
/// that it asks the parts at once and doesn't wait on that show again:
/// what its record keeps at `at`, where the record of every other stop
/// `standing` keeps it too. Where another's doesn't, that one's look
/// asks the one show, so this one's asks it as well, rather than tell
/// from its record what the other's ask may find otherwise.
pub(in crate::pause) fn kept(
    records: &[Value],
    index: usize,
    standing: &[String],
    at: u64,
) -> Option<String> {
    let mut others = records.iter().enumerate();
    let unkept = |(place, other): (usize, &Value)| {
        place != index && stands(other, standing) && parted(other, at).is_none()
    };
    if others.any(unkept) {
        return None;
    }
    parted(&records[index], at)
}

/// Notes in `noted`, a stop's record, how the one show of the running
/// units went at `at`: that it got no answer, where it `failed` for
/// that, whether or not any part was then shown; and nothing of it,
/// forgetting what it kept, where it answered or systemd refused it.
/// Where the look took the record's word, `kept`, the one show wasn't
/// asked, or was asked where no part could stand in for it and got no
/// answer again, and what the record says of it stands. Answers
/// whether that changed the record.
pub(in crate::pause) fn note_parted(
    noted: &mut Value,
    failed: Option<&str>,
    kept: bool,
    at: u64,
) -> bool {
    match failed {
        Some(_) if kept => false,
        Some(why) if unanswered(why) => {
            noted[PARTED] = json!({"at": at, "why": why});
            true
        }
        _ => noted
            .as_object_mut()
            .is_some_and(|record| record.remove(PARTED).is_some()),
    }
}

/// Notes in `noted` how the one show went at a look at `at` that
/// `found` agents' work, or couldn't list it, as [`note_parted`] does.
/// Where it couldn't, only a one show asked at this look that got no
/// answer is noted, though no part was shown either, so the looks of
/// the hour after wait on one part, and not on the one show too. Any
/// other failure leaves what the record keeps as it was: one that
/// didn't ask the one show says nothing of it, and one whose one show
/// was refused leaves a word that says no more than that it got no
/// answer at the time it names. So does a look that took the record's
/// word, `kept`, and had to ask the one show all the same, so few
/// running that a part would be that show, or each part refused:
/// noting it anew would spare no look that wait, and cost a write at
/// each.
pub(super) fn note_shown(
    noted: &mut Value,
    found: &Result<units::Work, units::Unlisted>,
    kept: bool,
    at: u64,
) -> bool {
    match found {
        Ok(work) => {
            let failed = work.parted.as_ref().map(|parted| parted.why.as_str());
            note_parted(noted, failed, kept, at)
        }
        Err(why) => why
            .waited()
            .is_some_and(|why| note_parted(noted, Some(why), kept, at)),
    }
}

/// What the other stops standing hold beside the one a look holds
/// again: whether any stands, and whether the record of any names
/// agents' work, or their timers. Each stop's look holds what its own
/// record names, so what a look that can't list them tells as running
/// on is weighed with these, and isn't said of what another holds.
///
/// A stop resumed and not yet undone isn't among them. What its record
/// names is left held until its undo, which waits while a stop stands,
/// but no look holds it again, and an undo that failed in part may
/// name what it thawed. So it is told with what runs on: a line may
/// say that more runs on than does, and never that less does.
#[derive(Clone, Copy, Default)]
pub(in crate::pause) struct Beside {
    pub stands: bool,
    pub work: bool,
    pub timers: bool,
}

impl Beside {
    /// What the stops `standing` hold beside that of `records[index]`.
    pub(in crate::pause) fn of(records: &[Value], index: usize, standing: &[String]) -> Self {
        let mut beside = Self::default();
        for (at, other) in records.iter().enumerate() {
            if at != index && stands(other, standing) {
                beside.stands = true;
                beside.work |= !names(other, "froze").is_empty();
                beside.timers |= !names(other, "timers").is_empty();
            }
        }
        beside
    }
}

/// What is told where what a look found new to the record couldn't be
/// written down, for `error`: as started since the stop, or where some
/// of it was `missed`, as what the stop may not have listed.
pub(super) fn unnoted(missed: bool, error: &io::Error) -> Unheld {
    let new = if missed {
        "the stop couldn't list, or started since it"
    } else {
        "started since the stop"
    };
    Unheld {
        what: WORK.to_owned(),
        why: format!(
            "couldn't note agents' work or timers {new}, so they run on, as a pause \
             nothing wrote down is one no resume undoes: {error}; the note is tried again \
             at each look"
        ),
    }
}

/// The work to freeze again at a look that listed `found`, those of it
/// new to the record, which names `froze`, and what is told of a show
/// that took parts: where a part went unshown, that; and where every
/// part was shown, what [`parts_taken`] says. It says no
/// more than that of the work, as it is worded before any of it is
/// noted or frozen, which have lines of their own where they fail.
/// Where another stop stands `beside`, a part unshown is told as
/// [`part_shown`] words it of either's record.
pub(super) fn shown_again(
    found: units::Work,
    froze: &[String],
    beside: bool,
) -> (Vec<String>, Vec<String>, Option<Unheld>) {
    let mut again: Vec<String> = found.shown.into_iter().map(|unit| unit.id).collect();
    let new = again.iter().filter(|unit| !froze.contains(unit));
    let new: Vec<String> = new.cloned().collect();
    let told = found.parted.map(|parted| match parted.unshown {
        Some(unshown) => {
            // The record's work among the units not shown still runs,
            // as systemd named it, so it is frozen again unseen.
            let unseen = froze.iter().filter(|unit| unshown.units.contains(unit));
            again.extend(unseen.cloned());
            Unheld {
                what: WORK_SHOWN.to_owned(),
                why: part_shown(&unshown, true, beside),
            }
        }
        None => parts_taken(&parted.why, None),
    });
    (again, new, told)
}

/// What a look tells where every part was shown: that the one show
/// failed for `why` and looks take longer, as a thing of its own,
/// since all the work is listed; and when the one show is asked again.
/// Where it got no answer that is hourly, as the stop's record keeps
/// it, and the line says it of the last hour, so that it is as true of
/// a look that took the record's word as of the one that asked. Where
/// systemd refused it, and where the record went `unkept` for an
/// error, it is at each look.
fn parts_taken(why: &str, unkept: Option<&io::Error>) -> Unheld {
    const ASK: &str = "show the running units in one ask";
    let (failed, when) = match unkept {
        None if unanswered(why) => {
            let failed = couldnt(&format!("{ASK} within the last hour"), why);
            (failed, "hourly".to_owned())
        }
        None => (couldnt(ASK, why), "at each look".to_owned()),
        Some(error) => {
            let when = format!(
                "at each look, as the stop's record couldn't be written to keep that it \
                 got no answer: {error}"
            );
            (couldnt(ASK, why), when)
        }
    };
    Unheld {
        what: WORK_PARTED.to_owned(),
        why: format!(
            "{failed}, so each look shows them in parts and takes longer, though none of \
             agents' work goes unlisted; one ask is tried again {when}"
        ),
    }
}

/// Words anew the line of parts among `unheld`, where `noted`, which
/// keeps that the one show got no answer, couldn't be written for
/// `error`: the next look finds nothing kept, and asks the one show.
pub(super) fn unkept(unheld: &mut [Unheld], noted: &Value, error: &io::Error) {
    let Some(why) = noted[PARTED]["why"].as_str() else {
        return;
    };
    for told in unheld.iter_mut().filter(|told| told.what == WORK_PARTED) {
        *told = parts_taken(why, Some(error));
    }
}

/// What is told where systemd showed some of the running units and
/// not `left`. At a stop, how many of those running, since it is told
/// once, and that agents' work among them isn't frozen until a look
/// lists it; at a look, `looking`, that it runs on, but for what the
/// stop's record names, which is frozen again shown or not, and no
/// count, which would change from look to look and spend a line each.
/// Where another stop stands `beside` the look's, its record's work is
/// frozen again by its own look, so the words are of either's record.
pub(in crate::pause) fn part_shown(left: &units::Unshown, looking: bool, beside: bool) -> String {
    if looking {
        let whose = if beside { "a standing" } else { "the" };
        format!(
            "{}, so agents' work among those not shown runs on, but for what {whose} \
             stop's record names; it is listed again at each look",
            couldnt("show every running unit", &left.why)
        )
    } else {
        let some = format!(
            "show {} of {} running units",
            left.units.len(),
            left.running
        );
        let told = couldnt(&some, &left.why);
        format!("{told}, so agents' work among them isn't frozen until a look lists it")
    }
}

/// What a stop that couldn't list `things`, agents' work or their
/// timers, and `why`, tells of it: that none of them is held, its
/// record naming none, until a look lists them.
pub(in crate::pause) fn unlisted_at_stop(things: &str, why: &str) -> String {
    let (held, them) = if things == "work" {
        ("frozen", "it")
    } else {
        ("stopped", "them")
    };
    let told = couldnt(&format!("list agents' {things}"), why);
    format!("{told}, so none is {held} until a look lists {them}")
}

/// What a look holds again of `things`, agents' work or their timers,
/// that systemd couldn't list and `why`, and how that is told: those
/// the record `named`, any started since running on; or none of them,
/// told as `unasked`, where it gave the list no answer.
/// Where the record names none, as that of a stop that couldn't list
/// them either, nothing of theirs is held at all, and that is told in
/// place of either: whatever there is of them runs on. Where it names
/// some and says among `unsure` that the stop couldn't list them whole,
/// those it couldn't run on with any started since, and are told so.
///
/// Where another stop stands `beside` this one, its look holds those
/// its own record names, so what runs on is told as what no standing
/// stop's record names, and as whatever there is only where the record
/// of none names any. Only a record that names some says what isn't
/// held again while systemd doesn't answer, as one naming none would
/// say it of nothing, and read as saying it of another's.
pub(super) fn unlisted(
    things: &str,
    named: &[String],
    unsure: &[String],
    beside: Beside,
    why: &str,
    unasked: Option<&str>,
) -> (Vec<String>, Unheld) {
    let work = things == "work";
    let (what, others) = if work {
        (WORK_LISTED, beside.work)
    } else {
        (TIMERS_LISTED, beside.timers)
    };
    let new = if beside.stands {
        "that no standing stop's record names"
    } else if unsure.iter().any(|thing| thing == things) {
        "the stop couldn't list, or started since it,"
    } else {
        "started since the stop"
    };
    let (again, so) = match unasked {
        _ if named.is_empty() && !others => {
            let (run, held) = if work {
                ("runs", "freeze")
            } else {
                ("run", "stop")
            };
            let so = format!(
                "so agents' {things}, if any, {run} on, the stop's record naming none to \
                 {held} again"
            );
            (Vec::new(), so)
        }
        Some(unasked) if !named.is_empty() => {
            let so = format!("so any {new} runs on, and {unasked} while systemd doesn't answer");
            (Vec::new(), so)
        }
        _ => (named.to_vec(), format!("so any {new} runs on")),
    };
    let told = couldnt(&format!("list agents' {things}"), why);
    let are = if work { "it is" } else { "they are" };
    let why = format!("{told}, {so}; {are} listed again at each look");
    let what = what.to_owned();
    (again, Unheld { what, why })
}
