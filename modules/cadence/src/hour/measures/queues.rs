//! The queues the work waits in, each read from its own record over the
//! last day: how long its waits ran (median, p90 and worst) and how many
//! it let through. Joel asked on 20 November that every queue earn its
//! place, that one still needed regulate itself for the most flow, and
//! that the worst each day get its next change dated. The card shows each
//! queue's p90 wait against a target, with its flow beside it, so a wait
//! that falls only because nothing flows isn't read as better, and the
//! hour asks the owner of the one furthest past for that change
//! (owing.rs).
//!
//! The priority workflow and nix-offload write a wait only once it ends,
//! so a turn or a send still waiting shows only when it ends; the card
//! says their flow as how many ended. The train keeps each rider aboard in
//! a file of its own from when it boarded, so a rider still aboard counts
//! its wait so far, and a stuck train shows at once; a rider that left
//! without landing, refused or stepped off, counts its wait to when it
//! left, so a train shedding riders doesn't read better than it is.
//!
//! A queue is quiet when nothing went through it, and quiet keeps its
//! ask: a turn or a send is written only once it ends, so a queue wedged
//! all day reads as one that held no work. One that let work through
//! without saying how long it waited is unjudged and keeps its ask too.
//! The train's quiet keeps it too: one that can't start turns each change
//! away to merge alone and keeps no record of it, so it reads as idle.
//! Each is judged by its p90 however few its waits: with fewer than
//! seventeen that is the worst or the second worst, so the card says they
//! were few, but a stuck wait on a quiet day was still waited.
//!
//! The sends' record is the one that can go unsent to for good: a machine
//! whose VM runs go to a room sends none from here, and its last waits
//! age out of the day past their target with nothing to bring them back.
//! A day of silence proves nothing, though: a machine idle or asleep over
//! a weekend writes no line, nor does one whose every send is wedged. So
//! only where no build has left the machine, and none asked to and was
//! taken by no builder, for two days longer than an ask is given
//! ([`DUE`]) does the row say none is sent from here and when the last
//! was, and its ask is answered, by then said late. A build no builder
//! took is the queue at its worst, not gone, so it keeps the row quiet
//! as a send does. Until then the row is quiet and keeps its ask, saying
//! what holds it so: when the last build was sent, that one was taken by
//! no builder, that the record names none, or that it ends on a line
//! the hour can't read. A record that ends so never says none is sent:
//! one whose lines had all changed shape read as a record with no send,
//! and answered its ask nine days on (#8250's round, F32, F37). Only a
//! build no builder took is the queue's refusal: one that can't leave
//! this machine was the caller's to send otherwise, and waited on no
//! builder, so it holds nothing (its round, F28, F38, F42). The hour
//! reads a record's end alone, so it keeps
//! when each last was from one run to the next ([`Sent`]): a busy
//! machine's last send leaves the read before it is that old. Where it
//! knows of no build that left, the silence runs from the last turned
//! away, or else from when the hour began reading the record, so a
//! machine whose last send had left the read before the hour kept any
//! answers its ask as late as any other, and no later. The silence is
//! the clock's, so a machine off for as long reads the same, and its
//! next slow send asks again. A time kept from a clock since set back
//! is brought down to the hour that finds it, so the row mends where it
//! had stayed quiet until the clock passed that time. A judged row says
//! how long ago its last VM run ended, so waits about to age out aren't
//! read as the hour's, and says a build no builder took in the day,
//! which holds its ask though the waits said are within their target:
//! that build waited longer than any of them. The sends are judged at
//! the moment their record was read, not the hour's start: gathering
//! takes minutes, and a send that ended in them read as timed after the
//! hour (its round, F29).

use super::{Class, Measure, count, lines, seconds};
use crate::stats::spread;
use serde::{Deserialize, Serialize};

/// Every queue's key starts so, so the hour can file the worst apart.
pub const QUEUE: &str = "queue:";

/// Said after a queue that let nothing through in the day: it says
/// nothing of its wait, and its ask stays open, since a record written as
/// each wait ends can't tell a queue that held no work from a wedged one,
/// nor the train's record an idle train from one that can't start.
pub const QUIET: &str = ": none through in a day";

/// Said after a queue whose record couldn't be read: it says nothing, and
/// its ask stays open, since the hour can't tell.
pub const UNREAD: &str = " (its record unread)";

/// Said of the sends where no build has left this machine for a builder,
/// nor asked to, for [`DUE`] and two days: the queue asks no one, and an
/// ask filed for it is answered. It says builds, since the record read
/// is theirs: a run sent whole is noted in another.
pub const UNSENT: &str = ": no build sent from here in over a week";

const DAY: i64 = 86_400;

/// How long a queue's ask has before it goes late: long enough for the
/// dated change it asks for to land.
pub const DUE: i64 = 7 * DAY;

/// How long the sends go with none sent before their row says so: two
/// days past [`DUE`]. An ask is filed on waits at most a day old, so one
/// still open has been past due for a day or longer before silence
/// answers it, and a day's run, which is what says an ask late, has read
/// it so: a queue that is slow whenever it is used can't keep its ask
/// from being said late by going quiet.
const SILENT: i64 = DUE + 2 * DAY;

/// Said on the sends' row of a build no builder took: on a quiet row it
/// is what holds it so, and on a judged one it holds the ask.
const REFUSED: &str = "one no builder took";

/// Said after [`REFUSED`] on a judged row, whose mark and figure say its
/// waits alone: within their target, they'd read as an ask answered.
const HOLDS: &str = "which keeps its ask open";

/// What nix-offload exits with where a build asked to leave this machine
/// and no builder took it, as where none is lent or none is reached. Its
/// line names no builder, as one built here doesn't, but says the queue
/// was asked for. The same status ends a build this machine couldn't
/// pack to send, which its line doesn't tell apart. Not 64, which says
/// the build can't leave this machine however it is asked: that one
/// waits on its caller, not on a builder.
const NOT_TAKEN: i64 = 75;

/// The net's keeper keeps the sends and the train, whose records
/// nix-offload and merge-net's train write.
const KEEPER: &str = crate::hour::NET_RULES;

/// The harness's owner keeps its priority workflow, whose record gives
/// each World git run and each build its turn, as it said on 1 December,
/// when the net's keeper was asked of a wait it has no hand in.
const WORKFLOW_KEEPER: &str = "85PKB2";

/// The fewest waits whose p90 stands apart from their worst two, by
/// `stats::quantile`'s rank, round(0.9 * (n - 1)): from 7 to 16 it is the
/// second worst. Below it, the card says the waits were few.
const P90_FROM: usize = 17;

/// A queue the card reads: its key after [`QUEUE`], what waits in it as
/// the card says it, and the most its p90 wait may be, in seconds.
pub struct Queue {
    pub key: &'static str,
    name: &'static str,
    pub target: f64,
    /// Who keeps the code its record comes from, and so is asked of it.
    owner: &'static str,
}

/// Every queue the card reads, so its targets can be checked against the
/// definition of good.
#[cfg(test)]
pub const ALL: [&Queue; 4] = [&WALKS, &BUILDS, &SENDS, &TRAINS];

/// A World git run waits for a turn so runs don't collide; a turn longer
/// than a minute is work held for nothing most of the time, since the
/// median run takes seconds.
const WALKS: Queue = Queue {
    key: "world-walks",
    name: "a World git turn",
    target: 60.0,
    owner: WORKFLOW_KEEPER,
};

/// A build waits for the machine's cores and memory; two minutes is the
/// wait docs/delivery.md gives a VM run for a builder.
const BUILDS: Queue = Queue {
    key: "builds",
    name: "a build on this machine",
    target: 120.0,
    owner: WORKFLOW_KEEPER,
};

/// A VM run sent away waits for a lent builder's slot: docs/delivery.md
/// wants it waiting under two minutes for one. Other sends mostly wait
/// for nothing, so they'd hide the VM runs' waits, as the builders
/// measure says.
const SENDS: Queue = Queue {
    key: "sends",
    name: "a VM run's builder",
    target: 120.0,
    owner: KEEPER,
};

/// A train's rider waits from boarding to landed; docs/delivery.md wants a
/// change merged 20 minutes after its last commit, which boarding follows.
const TRAINS: Queue = Queue {
    key: "trains",
    name: "core's merge train, aboard",
    target: 1200.0,
    owner: KEEPER,
};

/// A queue's waits over the day, how many passed through it, whether or
/// not their waits were said, and that flow as the card says it.
struct Passed {
    waits: Vec<f64>,
    through: usize,
    flow: String,
}

/// Each wait in `outcomes`, the harness's priority workflow's records, of
/// the kind `kind` that ended within the day before `now`. Each line is a
/// job that ended, written then, with how long it waited for its turn,
/// given up or given.
fn turns(outcomes: &str, kind: &str, now: i64) -> Passed {
    let ended: Vec<serde_json::Value> = lines(outcomes)
        .filter(|o| o["kind"].as_str() == Some(kind))
        .filter(|o| seconds(&o["ended"]).is_some_and(|at| at > now - DAY && at <= now))
        .collect();
    let waits: Vec<f64> = ended
        .iter()
        .filter_map(|o| {
            o["waitedS"].as_f64().or_else(|| {
                let asked = seconds(&o["asked"])?;
                let given = seconds(&o["started"]).or_else(|| seconds(&o["ended"]))?;
                Some(count(usize::try_from(given - asked).unwrap_or_default()))
            })
        })
        .collect();
    let through = ended.len();
    let flow = format!("{through} ended in a day");
    Passed {
        waits,
        through,
        flow,
    }
}

/// `seconds` as the card says a span: minutes under two hours, hours
/// under two days, then days.
fn span(seconds: i64) -> String {
    if seconds < 2 * 3600 {
        format!("{} min", seconds / 60)
    } else if seconds < 2 * DAY {
        format!("{} h", seconds / 3600)
    } else {
        format!("{} days", seconds / DAY)
    }
}

/// Each VM run's wait in nix-offload's `sends` that ended within the day
/// before `now`, its flow saying how long ago the last of them ended.
fn sends(text: &str, now: i64) -> Passed {
    let ended: Vec<serde_json::Value> = lines(text)
        .filter(|line| line["on"].as_str().is_some_and(|on| on.contains("vm")))
        .filter(|line| {
            line["at"]
                .as_i64()
                .is_some_and(|at| at > now - DAY && at <= now)
        })
        .collect();
    let waits: Vec<f64> = ended
        .iter()
        .filter_map(|line| line["waited"].as_f64())
        .collect();
    let through = ended.len();
    // Each line kept has its time, so only none ended leaves no last, and
    // a flow nothing says.
    let last = ended.iter().filter_map(|line| line["at"].as_i64()).max();
    let flow = format!(
        "{through} ended in a day, the last {} ago",
        span(now - last.unwrap_or(now))
    );
    Passed {
        waits,
        through,
        flow,
    }
}

/// When the sends' queue was last used, as the hour keeps it from one run
/// to the next: when a build last left this machine for a builder, when
/// one last asked to and didn't, and since when the hour has read their
/// record, before which it knows of no use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sent {
    #[serde(default)]
    pub left: Option<i64>,
    #[serde(default)]
    pub away: Option<i64>,
    #[serde(default)]
    pub since: Option<i64>,
}

/// What a read of the sends' record says of their queue's use.
struct Used {
    /// When a build last left, of those timed at or before the hour.
    left: Option<i64>,
    /// When one was last turned away, of those timed so.
    away: Option<i64>,
    /// Whether a use is timed after the hour.
    ahead: bool,
    /// Whether a use has no time the hour can read.
    untimed: bool,
    /// Whether the record ends on a line that isn't nix-offload's.
    strange: bool,
}

/// Whether `line` is one nix-offload notes: it says when, and where the
/// build ran, a builder or none.
fn noted(line: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(line)
        .is_ok_and(|said| said.get("at").is_some() && said.get("on").is_some())
}

/// How nix-offload's `sends` in `text` used their queue up to `now`. A
/// line that names the builder it ran on left for it, a VM run's or not;
/// one that names none and exits [`NOT_TAKEN`] asked to leave and
/// didn't. Any other names none because it was built here, kept as
/// already passed or can't leave, and is no use of the queue. A record
/// whose last line isn't one nix-offload notes is strange: what it says
/// of its use since can't be told.
fn used(text: &str, now: i64) -> Used {
    let last = text.lines().rfind(|line| !line.trim().is_empty());
    let mut read = Used {
        left: None,
        away: None,
        ahead: false,
        untimed: false,
        strange: last.is_some_and(|last| !noted(last)),
    };
    for line in lines(text) {
        let left = line["on"].is_string();
        let away = line["status"].as_i64() == Some(NOT_TAKEN);
        match line["at"].as_i64() {
            _ if !(left || away) => {}
            None => read.untimed = true,
            Some(at) if at > now => read.ahead = true,
            Some(at) if left => read.left = read.left.max(Some(at)),
            Some(at) => read.away = read.away.max(Some(at)),
        }
    }
    read
}

/// The sends' quiet row, saying after [`QUIET`] what `holds` it so.
fn quiet(holds: &str) -> Measure {
    let says = format!("seconds waiting for {}{QUIET}, {holds}", SENDS.name);
    unjudged(&SENDS, says)
}

/// The sends' row where none is sent from here, saying after [`UNSENT`]
/// the `last` the hour knows of their use.
fn gone(last: &str) -> Measure {
    let says = format!("seconds waiting for {}{UNSENT}, {last}", SENDS.name);
    unjudged(&SENDS, says)
}

/// The sends' measure from their record `text` and what the last hour
/// `kept` of their use, which it brings up to this read: as [`measure`]
/// has its VM runs where one ended in the day, saying a build turned
/// away in that day; else, where the newest the hour knows of their use
/// is [`SILENT`] or longer before `now`, that none is sent from here
/// and how long ago that was, unjudged; else quiet, saying what holds it
/// so. The newest is the last build sent or one turned away since; with
/// no build known to have left, one turned away, or else when the hour
/// began reading the record. A use timed after the hour, or with no time
/// the hour can read, says something still sends, and holds it quiet, as
/// does a record that ends on a line the hour can't read. A time kept
/// after `now`, as under a clock since set back, holds it quiet this
/// once and is kept as `now`, so the silence runs from here and ends.
fn sent(text: &str, now: i64, kept: &mut Sent) -> Measure {
    let read = used(text, now);
    let kept_ahead = kept.left.max(kept.away) > Some(now);
    let by_now = |at: Option<i64>| at.map(|at| at.min(now));
    kept.left = by_now(kept.left).max(read.left);
    kept.away = by_now(kept.away).max(read.away);
    let since = *kept.since.insert(by_now(kept.since).unwrap_or(now));
    let ago = |at: i64| span(now.saturating_sub(at));
    let through = sends(text, now);
    if through.through > 0 {
        let mut judged = measure(&SENDS, Some(through));
        let in_the_day = now - DAY + 1..=now;
        if let Some(away) = kept.away.filter(|away| in_the_day.contains(away)) {
            judged.says = format!("{}, {REFUSED} {} ago, {HOLDS}", judged.says, ago(away));
        }
        return judged;
    }
    if read.strange {
        return quiet("its record ends on a line the hour can't read");
    }
    if read.untimed {
        return quiet("a send in its record has no time the hour can read");
    }
    if read.ahead {
        return quiet("a send in its record is timed after this hour");
    }
    if kept_ahead {
        return quiet("the hour kept a send timed after this hour");
    }
    let silent = |at: i64| at <= now - SILENT;
    // Only one turned away since the last build left says more than it.
    let turned = kept
        .away
        .filter(|away| kept.left.is_none_or(|left| *away > left));
    match (kept.left, turned) {
        (None, None) if silent(since) => gone(&format!(
            "none in the {} the hour has read its record",
            ago(since)
        )),
        (None, None) => quiet("no build sent in its record"),
        (None, Some(away)) if silent(away) => gone(&format!("{REFUSED} {} ago", ago(away))),
        (None, Some(away)) => quiet(&format!("{REFUSED} {} ago", ago(away))),
        (Some(left), _) if silent(turned.unwrap_or(left)) => {
            gone(&format!("the last {} ago", ago(left)))
        }
        (Some(left), None) => quiet(&format!("the last build sent {} ago", ago(left))),
        (Some(left), Some(away)) => quiet(&format!(
            "the last build sent {} ago, {REFUSED} {} ago",
            ago(left),
            ago(away)
        )),
    }
}

/// Each rider's wait on the train: each still `aboard`, by when it
/// boarded, so far, and each that landed, fell or stepped off within the
/// day before `now`, from when it boarded to then, where the line says so. Its flow
/// is the riders, since a landing can carry several.
fn trains(landed: &str, aboard: &[i64], now: i64) -> Passed {
    let landings: Vec<serde_json::Value> = lines(landed)
        .filter(|line| {
            line["at"]
                .as_i64()
                .is_some_and(|at| at > now - DAY && at <= now)
        })
        .collect();
    let riders = |field: &str| -> usize {
        landings
            .iter()
            .map(|line| line[field].as_array().map_or(0, Vec::len))
            .sum()
    };
    let (landed, left) = (riders("heads"), riders("fell") + riders("off"));
    let mut waits: Vec<f64> = landings
        .iter()
        .flat_map(|line| {
            let at = line["at"].as_i64().unwrap_or_default();
            line["boarded"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_i64)
                .map(move |boarded| at - boarded)
        })
        .chain(aboard.iter().map(|boarded| now - boarded))
        .map(|waited| count(usize::try_from(waited).unwrap_or_default()))
        .collect();
    waits.sort_by(f64::total_cmp);
    let flow = format!(
        "{landed} landed in a day, {left} left unlanded, {} aboard",
        aboard.len()
    );
    Passed {
        waits,
        through: landed + left + aboard.len(),
        flow,
    }
}

/// `queue`'s measure saying `says` and judged by nothing.
fn unjudged(queue: &Queue, says: String) -> Measure {
    Measure {
        key: format!("{QUEUE}{}", queue.key),
        class: Class::Queues,
        says,
        now: 0.0,
        target: None,
        owner: queue.owner.to_owned(),
        behind: Vec::new(),
    }
}

/// The measure of `queue` from what its record held over the day: none
/// read says so, unjudged; nothing through says so, unjudged; work through
/// with no wait said says so, unjudged; else its p90 against its target,
/// said to be of few waits below [`P90_FROM`].
fn measure(queue: &Queue, waits: Option<Passed>) -> Measure {
    let Some(Passed {
        waits,
        through,
        flow,
    }) = waits
    else {
        let says = format!("p90 seconds waiting for {}{UNREAD}", queue.name);
        return unjudged(queue, says);
    };
    if through == 0 {
        return unjudged(queue, format!("seconds waiting for {}{QUIET}", queue.name));
    }
    let Some(s) = spread(&waits) else {
        let says = format!("seconds waiting for {}: {flow}, no wait said", queue.name);
        return unjudged(queue, says);
    };
    let judged = |now: f64, says: String| Measure {
        now,
        target: Some(queue.target),
        ..unjudged(queue, says)
    };
    let few = if waits.len() < P90_FROM {
        ", few waits"
    } else {
        ""
    };
    judged(
        s.p90,
        format!(
            "p90 seconds waiting for {} (median {:.0}, worst {:.0}; {flow}{few})",
            queue.name, s.median, s.max
        ),
    )
}

/// What the hour read of each queue's record: the text of each, or none
/// where it couldn't be read, and when each rider aboard the train
/// boarded. The sends' comes with the moment just before it was read,
/// in seconds, which they are judged at.
pub struct Records<'a> {
    pub outcomes: Option<&'a str>,
    pub sends: Option<(&'a str, i64)>,
    pub landed: Option<&'a str>,
    pub aboard: Option<&'a [i64]>,
}

/// Each queue's measure at `now`, the sends' at their own read, from the
/// priority workflow's outcomes, nix-offload's sends and the merge
/// train's landings and riders, and what the last hour `kept` of the
/// sends' use, brought up to this read where their record was read.
#[must_use]
pub fn queues(read: &Records, now: i64, kept: &mut Sent) -> Vec<Measure> {
    let train = read
        .landed
        .zip(read.aboard)
        .map(|(landed, aboard)| trains(landed, aboard, now));
    // REDMUT
    if read.sends.is_none() {
        kept.since = kept.since.or(Some(now));
    }
    vec![
        measure(&WALKS, read.outcomes.map(|o| turns(o, "world-walk", now))),
        measure(&BUILDS, read.outcomes.map(|o| turns(o, "build", now))),
        read.sends.map_or_else(
            || measure(&SENDS, None),
            |(text, read_at)| sent(text, read_at, kept),
        ),
        measure(&TRAINS, train),
    ]
}

/// The queue furthest past its target, which the hour asks for its next
/// change; none when every queue is in.
#[must_use]
pub fn worst(measures: &[Measure]) -> Option<&Measure> {
    measures
        .iter()
        .filter(|m| m.key.starts_with(QUEUE))
        .filter_map(|m| m.past().map(|past| (m, past)))
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(m, _)| m)
}

/// Whether `m` is the sends' row saying none is sent from here, as only
/// [`sent`] says it; no other queue's words answer its ask.
fn unsent(m: &Measure) -> bool {
    m.key.strip_prefix(QUEUE) == Some(SENDS.key) && m.says.contains(UNSENT)
}

/// Whether `m` is the sends' row saying a build no builder took, which
/// on a row judged within its target holds the ask all the same.
fn refused(m: &Measure) -> bool {
    m.key.strip_prefix(QUEUE) == Some(SENDS.key) && m.says.contains(REFUSED)
}

/// Whether the ask filed for the queue keyed `key` is answered: its p90
/// back in with no build of the day turned away, the queue gone from the
/// hour, as its ask invites, or the sends [`UNSENT`], with nothing left
/// to wait in them. One quiet, unread or unjudged keeps it open, since
/// none says the wait came back.
#[must_use]
pub fn answered(key: &str, measures: &[Measure]) -> bool {
    measures
        .iter()
        .find(|m| m.key == key)
        .is_none_or(|m| unsent(m) || (m.target.is_some() && m.past().is_none() && !refused(m)))
}

#[cfg(test)]
mod tests;
