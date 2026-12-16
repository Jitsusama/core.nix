//! A lend answered: taken in a task of its own for the machine that
//! asked, or for a worker beside it, counted in its day, carried as far as
//! it goes, charged as it ended and said in one line of the log.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;
use tokio::sync::mpsc;

use crate::lend::{BACKLOG, Lend, Lent};
use crate::unlike::Kind as Unlike;

use super::allowed::{Asking, allowed};
use super::drain::{CUT, CUT_WHY, InFlight, STOPPING};
use super::refusal::{Refusal, refused};
use super::relay::{answered, asked, connected, reached};
use super::spend::{Meter, usd};
use super::{Budget, CUTS_LOOKED_AT, Ended, Kind, Lender, SENT_WITHIN, Spending, Used};

/// Why `machine` lends `sibling`, a worker beside it, nothing of what
/// `lender` holds, before the lend is weighed at all: it reads a lend
/// file, which names no worker beside it; it holds nothing handed it
/// now, said in `machine`'s own name, since the words it tells its
/// own sessions, "this machine", would read to `sibling`'s agent as
/// its own machine's; or `sibling` is cut off.
fn not_lent_beside(lender: &Lender, machine: &str, sibling: &str) -> Option<Refusal> {
    if !lender.lends_a_hand() {
        let why = format!(
            "{machine} lends {sibling}, a room beside it, only what it was handed, and this \
             is its lend file's"
        );
        return Some(refused(403, why).unlike(Unlike::LendBeside));
    }
    if !lender.lends() {
        let why = format!(
            "{machine} holds nothing handed it to lend now, so it lends {sibling}, a room \
             beside it, nothing"
        );
        return Some(refused(403, why).unlike(Unlike::LendBeside));
    }
    let cut = lender.cut_off_why(sibling);
    cut.map(|why| refused(403, why).unlike(Unlike::LendCutOff))
}

/// Answers `lend`, asked by `machine`, in a task of its own: each piece
/// of its answer comes on the receiver as the relay sends it. Dropping
/// the receiver lets the lend go. The machine is taken to be the one
/// its name says, which only a test may: a link answers by
/// [`answer_named`], saying whether a make booked the name.
#[cfg(test)]
#[must_use]
pub fn answer(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (false, None, true))
}

/// Answers `lend`, asked by `machine`, in a task of its own: each
/// piece of its answer comes on the receiver as the relay sends it,
/// and dropping the receiver lets the lend go. The machine's name is
/// one a make of this machine's `booked`, or one its link only said,
/// be it the first name said over a way that holds its far end to it
/// after. A name only said is lent by no lend that names it whole,
/// and by no prefix in its place: a lend for one machine is that
/// machine's, and its link's word alone doesn't say which machine
/// asks. So a lend that names a machine whole caps only a machine a
/// make booked: a prefix beside it still lends to whatever other
/// name the far end of a way chooses to say.
#[must_use]
pub fn answer_named(
    lender: &Arc<Lender>,
    (machine, booked): (&str, bool),
    lend: Lend,
) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (false, None, booked))
}

/// Answers `lend`, asked by `sibling`, a worker beside `machine`, of what
/// `machine` was handed to lend itself, as [`answer_named`] does: every
/// refusal is said, since `sibling` asks the next worker where this one
/// refuses, and this one borrows it of nobody for it. It is lent as
/// `machine`'s own are, within that hand's limits and through its
/// budget, counted in `machine`'s day and again under `sibling`'s
/// name, and refused where `sibling` is cut off, where this lender
/// reads a file rather than a hand or holds none now, where the
/// budget is a forge's, or where it would take `machine`'s day past
/// one part in [`super::BESIDE_PART`] of what it may make or spend.
#[must_use]
pub fn answer_beside(
    lender: &Arc<Lender>,
    machine: &str,
    sibling: &str,
    lend: Lend,
) -> mpsc::Receiver<Lent> {
    answering(
        lender,
        machine,
        lend,
        (false, Some(sibling.to_owned()), true),
    )
}

/// Answers `lend` as [`answer_named`] does, for this machine's own sessions
/// from what its lender handed it; but where another lender may lend what
/// this one refused, a budget it wasn't handed or an upstream it can't
/// reach, the answers end with nothing said, so the lend is borrowed from
/// the machine that handed it instead. Every other refusal, a cut's
/// among them, is said and stands.
#[must_use]
pub fn answer_handed(lender: &Arc<Lender>, machine: &str, lend: Lend) -> mpsc::Receiver<Lent> {
    answering(lender, machine, lend, (true, None, true))
}

/// Answers `lend` as [`answer_named`] says, leaving a refusal another lender may
/// lend past unsaid where `unsaid_elsewhere` says to, as one a worker
/// `beside` its machine borrows where one is named, and of a machine
/// whose name a make `booked` or its link only said.
fn answering(
    lender: &Arc<Lender>,
    machine: &str,
    lend: Lend,
    (unsaid_elsewhere, beside, booked): (bool, Option<String>, bool),
) -> mpsc::Receiver<Lent> {
    let (sending, answers) = mpsc::channel(BACKLOG);
    // Taken as it is asked, before its task first runs, so a stop begun
    // meanwhile waits for it.
    let in_flight = lender.lends.begun();
    let lender = lender.clone();
    let machine = machine.to_owned();
    tokio::spawn(async move {
        carry(
            &lender,
            &machine,
            lend,
            &sending,
            in_flight,
            (unsaid_elsewhere, beside, booked),
        )
        .await;
    });
    answers
}

/// Carries `lend` for `machine`, `in_flight` as the node's stop counts
/// it, or refuses it 503 where none is, the stop having begun; then
/// writes its line, answering the line's outcome and what it used. A
/// refusal another lender may lend past is left unsaid where
/// `unsaid_elsewhere` says to, so the lend is borrowed from there. It
/// is carried as one a worker `beside` borrows where one is named, for
/// a machine whose name a make `booked` or its link only said.
pub(super) async fn carry(
    lender: &Lender,
    machine: &str,
    lend: Lend,
    sending: &mpsc::Sender<Lent>,
    in_flight: Option<InFlight>,
    (unsaid_elsewhere, beside, booked): (bool, Option<String>, bool),
) -> (String, Used) {
    let began = Instant::now();
    let mut used = Used {
        beside,
        ..Used::default()
    };
    let ended = match &in_flight {
        Some(_) => lent(lender, (machine, booked), lend, sending, &mut used).await,
        None => Ended::Refused(refused(503, STOPPING)),
    };
    let (outcome, told) = match ended {
        Ended::Whole => {
            // Said once the link has written it, so a whole answer the
            // stop cut while still queued is in the log as cut rather
            // than sent; its borrower hears its link end partway through.
            let outcome = if delivered(lender, sending).await {
                "sent"
            } else {
                CUT
            };
            say(machine, &used, began.elapsed(), outcome);
            drop(in_flight);
            return (outcome.to_owned(), used);
        }
        Ended::Refused(refusal) => (format!("refused: {}", refusal.why), Some(refusal)),
        Ended::Gone => ("let go: its borrower stopped reading".to_owned(), None),
        Ended::Cut => (CUT.to_owned(), Some(refused(503, CUT_WHY))),
    };
    if let Some(Refusal { status, .. }) = &told {
        used.status.get_or_insert(*status);
    }
    // Said before the refusal is sent, which waits on a borrower that
    // may have stopped taking what it is sent, so a cut lend is in the
    // log however its borrower behaves.
    say(machine, &used, began.elapsed(), &outcome);
    // A refusal left unsaid ends the answers by letting them go, which is
    // all its borrower waits for, so nothing is left to be delivered.
    if told
        .as_ref()
        .is_some_and(|refusal| refusal.elsewhere && unsaid_elsewhere)
    {
        drop(in_flight);
        return (outcome, used);
    }
    if let Some(Refusal {
        status,
        why,
        unlike,
        ..
    }) = told
    {
        // Counted as it is said, and only then: one another lender may
        // lend past was let go above, and is no refusal its borrower
        // met.
        if let (Some(kind), Some(state)) = (unlike, lender.own_folder()) {
            crate::unlike::count_in(state, kind, None);
        }
        // A borrower gone meanwhile has nothing to be told, and one that
        // stopped taking what it is sent holds the stop no longer than
        // its cut.
        tokio::select! {
            biased;
            _ = sending.send(Lent::Refused { status, why }) => {}
            () = lender.lends.cut() => {}
        }
    }
    delivered(lender, sending).await;
    drop(in_flight);
    (outcome, used)
}

/// Whether the link wrote the last piece of a lend's answer to the other
/// end, which it shows by letting the answer go, before the node's stop
/// cut what is left. The stop counts a lend in flight until then, so it
/// never ends with a whole answer, already charged, still queued for a
/// link it then closes.
async fn delivered(lender: &Lender, sending: &mpsc::Sender<Lent>) -> bool {
    tokio::select! {
        biased;
        () = sending.closed() => true,
        () = lender.lends.cut() => false,
    }
}

/// How long `long` is, as a line of the log says it: its whole hours
/// and minutes, or under a minute its seconds.
pub(super) fn spelt(long: Duration) -> String {
    let seconds = long.as_secs();
    match (seconds / 3600, seconds % 3600 / 60) {
        (0, 0) => format!("{seconds}s"),
        (0, minutes) => format!("{minutes}m"),
        (hours, minutes) => format!("{hours}h{minutes:02}m"),
    }
}

/// Writes one line of what a lend was, as the node's own output, so the
/// lending machine keeps every use: never its prompt, answer, headers or
/// key.
fn say(machine: &str, used: &Used, took: Duration, outcome: &str) {
    let lender = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let line = json!({
        "time": format!("{:.3}", jiff::Timestamp::now()),
        "lender": lender,
        // A worker beside is named as the borrower it is, and the machine
        // whose hand it borrowed of beside it.
        "vm": used.beside.as_deref().unwrap_or(machine),
        "hand_of": used.beside.as_ref().map(|_| machine),
        "service": match used.service {
            Kind::Models => "models",
            Kind::Forge => "forge",
        },
        "budget": used.budget,
        "model": used.model,
        "upstream": used.upstream,
        "request_bytes": used.request_bytes,
        "response_bytes": used.response_bytes,
        "status": used.status,
        "asked": used.asked,
        "charged_usd": used.charged.map(usd),
        "spent_usd_today": used.spent_today.map(usd),
        "duration_ms": u64::try_from(took.as_millis()).unwrap_or(u64::MAX),
        "outcome": outcome,
    });
    crate::lines::say_json("mycelium-lend: ", &line);
}

/// Carries `lend` for `machine`, as far as it goes, sending its answer
/// on `sending`; for the worker beside `machine` that `used` names, where
/// it names one, of what `machine` was handed alone. Its name is
/// one a make `booked` or only said ([`allowed`]).
pub(super) async fn lent(
    lender: &Lender,
    (machine, booked): (&str, bool),
    lend: Lend,
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
) -> Ended {
    let beside = used.beside.clone();
    if let Some(sibling) = &beside
        && let Some(refusal) = not_lent_beside(lender, machine, sibling)
    {
        return Ended::Refused(refusal);
    }
    let (asking, budget, limits) = match allowed(lender, (machine, booked), &lend, used) {
        Ok(allowed) => allowed,
        Err(refusal) => return Ended::Refused(refusal),
    };
    if let Some(sibling) = &beside
        && budget.kind == Kind::Forge
    {
        // A forge's key pushes as the machine: only its model calls are
        // lent a worker beside it.
        let named = used.budget.clone().unwrap_or_default();
        let why = format!(
            "{machine} lends {sibling}, a room beside it, its model calls alone, and {named} \
             is a forge's budget"
        );
        return Ended::Refused(refused(403, why).unlike(Unlike::LendBeside));
    }
    let counted = match &beside {
        None => lender.count(machine, limits),
        Some(sibling) => lender.count_beside(machine, sibling, limits),
    };
    let day = match counted {
        Ok(day) => day,
        Err(refusal) => return Ended::Refused(refusal),
    };
    let past = lender.lent_past(Instant::now());
    let reserved = limits.spending.map_or(0, |spending| spending.reserved);
    let (ended, asked_whole) = carried(
        lender,
        machine,
        (&asking, &budget),
        sending,
        used,
        (&day, reserved),
    )
    .await;
    if let Some(at) = past
        && !asked_whole
    {
        lender.given_back_past(at);
    }
    // One given back before it was asked whole was given back its
    // reservation too.
    if let Some(spending) = limits.spending
        && asked_whole
    {
        let charged = charged(&ended, used, spending);
        used.charged = Some(charged);
        if let Some(at) = past {
            lender.charged_past(at, charged);
        }
        used.spent_today = lender.settle(machine, &day, spending.reserved, charged);
        if let Some(sibling) = &beside {
            lender.settle(sibling, &day, spending.reserved, charged);
        }
    }
    ended
}

/// What a model request that `spending` limits is charged, as it `ended`:
/// what its answer said it used, once whole and done; nothing where the
/// upstream refused it whole, saying it used nothing; for an answer not
/// whole whose upstream stated its tokens asked, as a stream's
/// `message_start` does, those at their own prices and the most it may
/// be answered with, since it may have been made whole upstream but
/// never runs past its most; for a streamed one whose upstream never
/// answered, as one its borrower let go or the node's stop cut while it
/// waited, its asking alone ([`Price::unanswered`]); and otherwise all it
/// reserved, as an answer cut short before it stated them or whole but
/// never saying what it used. An answer that says it was made at a
/// service tier the lend holds no price for cost more than its tokens
/// at the lend's prices, by how much the lend can't tell: it is charged
/// all it reserved however it ended, or what it says it used at those
/// prices where that is more.
///
/// An unanswered call charged all it reserved was charged every byte
/// as a token at the dearest rate and its `max_tokens` besides: on 29
/// November, 15,455 calls let go so came to $81,554 of a day's $106,832
/// tallied, against $14,363 for 64,720 answered, and nodes met a cap
/// they hadn't spent.
///
/// [`Price::unanswered`]: super::Price::unanswered
fn charged(ended: &Ended, used: &Used, spending: Spending) -> u64 {
    let said = used.meter.as_ref().and_then(Meter::usage);
    if used.meter.as_ref().is_some_and(Meter::unpriced) {
        let said = said.map_or(0, |usage| spending.price.charged(usage, spending.asked));
        return spending.reserved.max(said);
    }
    let Ended::Whole = ended else {
        return match used.meter.as_ref().and_then(Meter::asked) {
            Some(asked) => spending.price.cut_short(asked, spending.answered),
            None if spending.streamed && used.status.is_none() => {
                spending.price.unanswered(spending.asked)
            }
            None => spending.reserved,
        };
    };
    let refused_whole = used.status.is_some_and(|status| status >= 400);
    match said {
        Some(usage) => spending.price.charged(usage, spending.asked),
        None if refused_whole => 0,
        None => spending.reserved,
    }
}

/// Carries `asking` through `budget` for `machine`, counted on `day` with
/// what it `reserved`, as far as it goes, sending its answer on
/// `sending`: how it ended, and whether it was asked whole, never where
/// it was given back.
async fn carried(
    lender: &Lender,
    machine: &str,
    (asking, budget): (&Asking, &Budget),
    sending: &mpsc::Sender<Lent>,
    used: &mut Used,
    (day, reserved): (&str, u64),
) -> (Ended, bool) {
    let beside = used.beside.clone();
    let give_back = |ended: Ended| {
        lender.uncount(machine, day, reserved);
        if let Some(sibling) = &beside {
            lender.uncount(sibling, day, reserved);
        }
        (ended, false)
    };
    // Given back where its key can't be had or its relay can't be
    // reached or asked, so a lender's own outage spends nobody's day,
    // and where it was cut off or let go meanwhile: each before the whole
    // ask went upstream. Never after, since an answer that fails may
    // still have been made. The node's stop cuts it here too, so a key
    // slow to be had never holds the stop past its bound.
    let reaching = tokio::select! {
        reaching = reached(lender, budget) => reaching,
        () = lender.lends.cut() => return give_back(Ended::Cut),
    };
    let (stream, key) = match reaching {
        Ok(reached) => reached,
        Err(refusal) => return give_back(Ended::Refused(refusal)),
    };
    let lent_to = [Some(machine), beside.as_deref()];
    let cut_off = lent_to
        .into_iter()
        .flatten()
        .find_map(|one| lender.cut_off_why(one));
    if let Some(why) = cut_off {
        return give_back(Ended::Refused(refused(403, why).unlike(Unlike::LendCutOff)));
    }
    if sending.is_closed() {
        return give_back(Ended::Gone);
    }
    if lender.lends.is_cut() {
        return give_back(Ended::Cut);
    }
    // Named on the line only as it is sent, so a line refused before
    // then, by its count, a cut or anything else, names no upstream it
    // never asked.
    used.upstream = Some(budget.host.clone());
    // Watched while it is sent too, so a relay that stops taking it
    // can't hold the lend past a cut or its borrower letting go.
    let sent = tokio::select! {
        sent = tokio::time::timeout(
            SENT_WITHIN,
            asked(stream, key.as_deref(), asking, budget, machine),
        ) => sent,
        ended = watched(lender, lent_to, sending) => return give_back(ended),
    };
    let reading = match sent {
        Ok(Ok(reading)) => reading,
        Ok(Err(refusal)) => return give_back(Ended::Refused(refusal)),
        Err(_) => {
            return give_back(Ended::Refused(refused(
                504,
                format!(
                    "the model relay didn't take the request within {} minutes",
                    SENT_WITHIN.as_secs() / 60
                ),
            )));
        }
    };
    used.asked = 1;
    // Asked again with the same key on a fresh connection, and with the
    // same bound on taking the request whole. None where the relay can't
    // be reached or asked again, so the first answer is handed on.
    let again = async || {
        let stream = connected(lender, budget).await.ok()?;
        let sent = asked(stream, key.as_deref(), asking, budget, machine);
        tokio::time::timeout(SENT_WITHIN, sent).await.ok()?.ok()
    };
    let ended = tokio::select! {
        ended = answered(reading, again, sending, used) => ended,
        ended = watched(lender, lent_to, sending) => ended,
    };
    (ended, true)
}

/// How a lend being answered ends without its answer: its borrower
/// stopped reading, the node's stop cut it, one of `lent_to`, the
/// machine it is lent as and the worker beside it that borrows it where
/// one does, was cut off meanwhile, or the lend handed this machine was
/// taken back or ran out, which a lend finds within [`CUTS_LOOKED_AT`].
/// Never, while none is so; a lend handed again while one is answered
/// leaves it be.
async fn watched(
    lender: &Lender,
    lent_to: [Option<&str>; 2],
    sending: &mpsc::Sender<Lent>,
) -> Ended {
    loop {
        tokio::select! {
            () = sending.closed() => return Ended::Gone,
            () = lender.lends.cut() => return Ended::Cut,
            () = tokio::time::sleep(CUTS_LOOKED_AT) => {
                let cut_off = lent_to.into_iter().flatten().find_map(|one| lender.cut_off_why(one));
                if let Some(why) = cut_off {
                    return Ended::Refused(refused(403, why).unlike(Unlike::LendCutOff));
                }
                if !lender.lends() {
                    return Ended::Refused(refused(
                        503,
                        "the lend handed this machine was taken back or ran out, so its \
                         answer ends",
                    ));
                }
            }
        }
    }
}
