//! The command's list of a TV's apps: `home devices <name> apps`. A TV
//! just woken says nothing of its apps for some seconds after its page
//! says it's on, so the list is asked again while its page says on and
//! what kept it silent may pass, and once only otherwise, so a TV in
//! standby, off or not the TV fails in seconds. How each app is asked,
//! and what its answer says, is apps.rs's.

use std::net::IpAddr;
use std::thread;
use std::time::{Duration, Instant};

use terminal_kit::{Context, Failure};

use super::super::{allowed_before, away, off_home_now, reached, said, television, unanswered};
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
/// listed once, so its failure comes in seconds.
pub fn apps(context: &Context, network: &Network, device: &Device) -> Result<(), Failure> {
    let mac = television(device, allowed_before)?;
    let address = reached(device)?;
    if off_home_now(network) {
        return Err(away(format!("{} can't be asked", device.name)));
    }
    let warms = if open::says_on(mac, address) {
        WARMS
    } else {
        Duration::ZERO
    };
    let sweep = listed(context, device, &agent(), address, warms);
    if let Some(why) = sweep.silence(LISTED) {
        return Err(unanswered(device, &why));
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

/// The apps of the TV at `address` as `found` hears them, the command's
/// way: listed again for `warms` while it says nothing of any and may
/// yet, a wait shown from the second list on, since the first takes about
/// a second and a TV just woken says its apps only some seconds later.
/// No list runs past `warms` or the first list's `LISTED`, whichever is
/// later, so that is the longest it takes.
pub fn listed(
    context: &Context,
    device: &Device,
    agent: &ureq::Agent,
    address: IpAddr,
    warms: Duration,
) -> Sweep {
    let ids: Vec<&str> = known().filter(|id| plain_id(id)).collect();
    let (by, first) = (Instant::now() + warms, Instant::now() + LISTED);
    let mut waiting = None;
    let sweep = heard_by(
        by,
        || {
            let bound = (Instant::now() + LISTED).min(by.max(first));
            found(&ids, bound, |id| asked(agent, address, id))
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
    // TV whose page said it's on is, so its failure says so.
    if let Some(waiting) = waiting {
        let _ = match sweep.silence(LISTED) {
            None => waiting.done(&format!("{} said its apps", device.name)),
            Some(_) => waiting.failed(&format!(
                "{} said it's on but said none of its apps in {} seconds",
                device.name,
                warms.as_secs()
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
