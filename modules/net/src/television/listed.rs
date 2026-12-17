//! The command's list of a TV's apps: `home devices <name> apps`. A TV
//! just woken says nothing of its apps for some seconds after its page
//! says it's on, so the list is asked again while its page says on and
//! what kept it silent may pass, and once only otherwise, so a TV in
//! standby, off or not the TV fails in seconds, said as what its page
//! said. How each app is asked, and what its answer says, is apps.rs's.

use std::net::IpAddr;
use std::thread;
use std::time::{Duration, Instant};

use terminal_kit::{Context, Exit, Failure};

use super::super::power::Stands;
use super::super::{
    allowed_before, away, off_home_now, reached, said, stranger, television, unanswered, word_for,
};
use super::{LISTED, Sweep, agent, answer, asked, found, known, open, order, plain_id, view};
use crate::model::{Device, Network};

/// How long the command asks again a TV that says nothing of any app
/// while its page says it's on: one just woken said nothing of its apps
/// for ten to forty seconds after its page said it was on, then answered
/// each in under a second.
pub(super) const WARMS: Duration = Duration::from_secs(45);

/// How long the command waits between lists of a TV saying nothing yet.
const RELISTED: Duration = Duration::from_millis(500);

/// `home devices <name> apps`: the apps the TV has installed, which is on
/// screen and which are running. `network` is the record the TV was
/// found in, which says whether this machine is home: away, whatever
/// answers at the TV's address is a stranger's, so nothing is asked. A
/// TV silent of its apps is listed again only while its own page says
/// it's on, as one just woken does; one in standby, off or not the TV is
/// listed once, so its failure comes in seconds. A box whose answer isn't
/// a TV's page isn't asked at all, as an act refuses it, and nor is any
/// where this machine couldn't ask the page; one whose page is a TV's but
/// gives another hardware address, as a TV on a cable does, is believed
/// when it lists its apps.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let stands = open::stands(mac, address);
    let warms = listing(device, &stands)?;
    let sweep = listed(context, device, &agent(), address, warms);
    if let Some(why) = sweep.silence(LISTED) {
        return Err(unlisted(device, stands, &why, refused(&sweep)));
    }
    let unsaid = sweep.unsaid().count();
    let mut apps = sweep.apps;
    order(&mut apps);
    said(
        context,
        &answer(device, &apps, unsaid),
        &view(device, &apps, unsaid, &context.out, context.room),
    )
}

/// How long a TV silent of its apps is listed again, by what its own page
/// said, or why it isn't listed at all: only one saying it's on may be
/// one just woken; a box whose answer isn't a TV's page is asked nothing,
/// as an act refuses it; and where this machine couldn't ask the page it
/// can't ask the apps either.
fn listing(device: &Device, stands: &Stands) -> Result<Duration, Failure> {
    match stands {
        Stands::On => Ok(WARMS),
        Stands::Stranger(Some(what)) => Err(stranger(device, Some(what.clone()))),
        Stands::Unsent(why) => Err(unsent(device, why)),
        Stands::Standby | Stands::Silent(_) | Stands::Stranger(None) | Stands::Unpowered => {
            Ok(Duration::ZERO)
        }
    }
}

/// Why a TV's apps weren't asked where this machine couldn't ask its
/// page: `why`, which is this machine's own network, not the TV's.
fn unsent(device: &Device, why: &str) -> Failure {
    let name = &device.name;
    Failure::new(
        Exit::Unavailable,
        format!("this machine couldn't ask {name} for its apps"),
    )
    .because(format!(
        "{why}, which is this machine's own network, not the TV staying quiet"
    ))
    .try_this(format!("home devices {} apps", word_for(device)))
}

/// Why the TV's apps weren't listed, `why` its last list said none, in
/// words that agree with what its own page said when net began: one on
/// is tried again, as a wake would change nothing, unless it `refused`
/// every app it was asked for good, when asking again is answered the
/// same; one that isn't the TV is said so; one whose page is a TV's but
/// gives another hardware address, as one on a cable does, or one in
/// standby or silent, is offered its wake; one whose page gives no power
/// is offered its look. An act whose TV's page said on says its silence
/// so too.
pub(super) fn unlisted(device: &Device, stands: Stands, why: &str, refused: bool) -> Failure {
    let (name, here) = (&device.name, word_for(device));
    match stands {
        Stands::On if refused => Failure::new(Exit::Refused, format!("{name} won't say its apps"))
            .because(format!(
                "{why}, at each app asked; its page said it was on, and asked again it \
                 answers the same"
            )),
        Stands::On => Failure::new(Exit::TryAgain, format!("{name} said none of its apps"))
            .because(format!(
                "{why}; its page said it was on, and one just woken can take a minute to say them"
            ))
            .try_this(format!("home devices {here} apps")),
        Stands::Stranger(None) => Failure::new(Exit::Unavailable, format!("{name} didn't answer"))
            .because(format!(
                "{why}; its page doesn't give the hardware address eero lists it by, as a TV \
                 on a cable doesn't, and a TV in standby answers nothing"
            ))
            .try_this(format!("home devices {here} wake")),
        Stands::Stranger(what) => stranger(device, what),
        Stands::Unsent(unsent_why) => unsent(device, &unsent_why),
        Stands::Unpowered => Failure::new(Exit::Unavailable, format!("{name} doesn't say it's on"))
            .because(format!("{why}; its page gives no power of on or standby"))
            .try_this(format!("home devices {here}")),
        Stands::Standby | Stands::Silent(_) => unanswered(device, why),
    }
}

/// Whether the TV refused, or answered otherwise than a TV does, every
/// app `sweep` asked it of, each in a way it gives at every ask
/// (`open::said_for_good`): `found` stops asking once each share has
/// failed so, and those it left unasked would be answered the same.
pub(super) fn refused(sweep: &Sweep) -> bool {
    !sweep.unsure.is_empty() && sweep.unsure.iter().all(|(_, why)| open::said_for_good(why))
}

/// The seconds `took`, said as a person would: one second, or so many.
fn seconds(took: Duration) -> String {
    match took.as_secs() {
        1 => "1 second".to_owned(),
        many => format!("{many} seconds"),
    }
}

/// How the wait shown while a TV is listed again ends, by its `sweep`
/// and the time it `took`: done where it said its apps; failed where it
/// refused each it was asked, which no time would change; and otherwise
/// failed in the time it took, which can run past the wait's own by the
/// last ask's, since one begun just before runs on.
fn ended(name: &str, sweep: &Sweep, took: Duration) -> Result<String, String> {
    match sweep.silence(LISTED) {
        None => Ok(format!("{name} said its apps")),
        Some(_) if refused(sweep) => Err(format!("{name} said it's on but won't say its apps")),
        Some(_) => Err(format!(
            "{name} said it's on but said none of its apps in {}",
            seconds(took)
        )),
    }
}

/// When a list begun `now` stops starting asks: `LISTED` on, but not past
/// `by`, the wait's end, unless that comes before `first`, the first
/// list's own `LISTED`, so a TV listed once has that whole.
fn bound(now: Instant, by: Instant, first: Instant) -> Instant {
    (now + LISTED).min(by.max(first))
}

/// The apps of the TV at `address` as `found` hears them, the command's
/// way: listed again for `warms` while it says nothing of any and may
/// yet, a wait shown from the second list on, since the first takes about
/// a second and a TV just woken says its apps only some seconds later.
/// No list starts an ask past `warms` or the first list's `LISTED`,
/// whichever is later; an ask begun just before runs its own time on.
pub fn listed(
    context: &Context,
    device: &Device,
    agent: &ureq::Agent,
    address: IpAddr,
    warms: Duration,
) -> Sweep {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    let began = Instant::now();
    let (by, first) = (began + warms, began + LISTED);
    let mut waiting = None;
    let sweep = heard_by(
        by,
        || {
            let until = bound(Instant::now(), by, first);
            found(&ids, until, |id| asked(agent, address, id))
        },
        || {
            if waiting.is_none() {
                let words = format!(
                    "asking {} for its apps, for about {}",
                    device.name,
                    seconds(warms)
                );
                waiting = context.wait(&words).ok();
            }
            thread::sleep(RELISTED);
        },
    );
    // The wait is shown only where the TV was listed again, which only a
    // TV whose page said it's on is, so its failure says so.
    if let Some(waiting) = waiting {
        let _ = match ended(&device.name, &sweep, began.elapsed()) {
            Ok(words) => waiting.done(&words),
            Err(words) => waiting.failed(&words),
        };
    }
    sweep
}

/// `sweep`'s list, listed again while it may yet say an app, until `by`,
/// `again` called before each list again. A list due once `by` has passed,
/// as one after the last wait is, isn't made: it could ask nothing, and
/// would put "no time" in place of what the TV last said.
fn heard_by(by: Instant, mut sweep: impl FnMut() -> Sweep, mut again: impl FnMut()) -> Sweep {
    loop {
        let heard = sweep();
        if !may_pass(&heard) || Instant::now() >= by {
            return heard;
        }
        again();
        if Instant::now() >= by {
            return heard;
        }
    }
}

/// Whether a list in which the TV said nothing of any app may say one if
/// asked again: an id failed for a reason the TV doesn't give at each ask,
/// as a timeout, a connection not made, a 5xx, a 408, a 425 or a 429,
/// which a TV just woken may give while it's busy (`open::said_for_good`),
/// or ids went unasked with none failing, as a list out of time leaves
/// them. Every id's reason counts, not the first's alone. A list that
/// heard an app, or that the TV hasn't one, is its answer, as is one
/// refused or answered otherwise at every id it asked: `found` stops
/// asking once each share has failed so, and those it left unasked would
/// be answered the same.
fn may_pass(sweep: &Sweep) -> bool {
    sweep.silence(LISTED).is_some()
        && !refused(sweep)
        && (!sweep.unsure.is_empty() || !sweep.unasked.is_empty())
}

#[cfg(test)]
#[path = "listed_tests.rs"]
mod listed_tests;
