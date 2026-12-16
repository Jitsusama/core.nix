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
/// a TV's page isn't asked at all, as an act refuses it; one whose page
/// is a TV's but gives another hardware address, as a TV on a cable does,
/// is believed when it lists its apps.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let stands = open::stands(mac, address);
    if let Stands::Stranger(Some(what)) = &stands {
        return Err(stranger(device, Some(what.clone())));
    }
    let sweep = listed(context, device, &agent(), address, warms_for(&stands));
    if let Some(why) = sweep.silence(LISTED) {
        return Err(unlisted(device, stands, &why));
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
/// said: only one saying it's on may be one just woken.
fn warms_for(stands: &Stands) -> Duration {
    if *stands == Stands::On {
        WARMS
    } else {
        Duration::ZERO
    }
}

/// Why the TV's apps weren't listed, `why` its last list said none, in
/// words that agree with what its own page said: one saying it's on is
/// tried again, as a wake would change nothing; one that isn't the TV is
/// said so; one in standby or silent is offered its wake. An act whose
/// TV's page said on says its silence so too.
pub(super) fn unlisted(device: &Device, stands: Stands, why: &str) -> Failure {
    match stands {
        Stands::On => Failure::new(
            Exit::TryAgain,
            format!("{} said none of its apps", device.name),
        )
        .because(format!(
            "{why}; its page says it's on, and one just woken can take a minute to say them"
        ))
        .try_this(format!("home devices {} apps", word_for(device))),
        Stands::Stranger(what) => stranger(device, what),
        Stands::Standby | Stands::Silent(_) | Stands::Unsent(_) | Stands::Unpowered => {
            unanswered(device, why)
        }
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
                    "asking {} for its apps, for up to {} seconds",
                    device.name,
                    warms.as_secs()
                );
                waiting = context.wait(&words).ok();
            }
            thread::sleep(RELISTED);
        },
    );
    // The wait is shown only where the TV was listed again, which only a
    // TV whose page said it's on is, so its failure says so, and the
    // seconds it took, as a list answered for good ends it early.
    if let Some(waiting) = waiting {
        let _ = match sweep.silence(LISTED) {
            None => waiting.done(&format!("{} said its apps", device.name)),
            Some(_) => waiting.failed(&format!(
                "{} said it's on but said none of its apps in {} seconds",
                device.name,
                began.elapsed().as_secs()
            )),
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
    let later = |(_, why): &(String, String)| !open::said_for_good(why);
    sweep.silence(LISTED).is_some()
        && (sweep.unsure.iter().any(later)
            || (sweep.unsure.is_empty() && !sweep.unasked.is_empty()))
}

#[cfg(test)]
#[path = "listed_tests.rs"]
mod listed_tests;
