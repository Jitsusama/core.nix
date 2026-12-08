//! Choose by Ear offered once for a microphone at a spot Joel has never
//! picked for it at, after a call there, as a row in Now he can take or
//! put off. A new microphone, or one at a new spot, cleans as the best
//! guess says (chosen.rs); the offer is how his ear gets a say.
//!
//! It's made only once a call has used the microphone there, a recording
//! of at least [`CALL`], since the shell's level meter and a program
//! testing a device record for a moment. It stands in `offer`, beside the
//! picks, only while nothing records from a microphone and no refusal
//! holds, such as a meeting being near, so it never asks during a call or
//! before one; it's withdrawn while one does and stands again once none
//! do. Taken or put off, its microphone and spot are kept in `offered`
//! and never offered again, and a pick by ear there withdraws it too.
//!
//! Once picked for, a call whose room sat [`FAR`] louder or quieter than
//! the one its pick was made in (room.rs) offers it again: a nudge, once a
//! pick, kept as nudged once taken or put off, and withdrawn by a new pick.
//!
//! `offer` is one JSON object: the microphone's name and node, the spot's
//! name and key, and what's new: the microphone, the spot, or the noise,
//! with `by`, how many dB louder the room was, quieter under nought, and
//! `from`, its pick's floor.
//! `offer-made`, beside it, keeps when each offer was first made, a line
//! for a microphone at a spot: the time in milliseconds since the epoch,
//! what it's for, the spot's key and the node. Withdrawn while something
//! records and stood again after, or made again by the next call there,
//! after calls elsewhere or a restart between, it's the same offer and as
//! old: `offer` is written again after every recording, so its own time
//! never said how long the offer had waited. Its line goes once the
//! service sees the offer waiting settled; the service alone writes it.
//! The trial tells it to the launcher as it comes and goes, with when it
//! was made, and For You shows it as a thing to try for a day from then.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dictation::daemon::Shared;
use dictation::watch::{self, Change};
use serde_json::{Value, json};

use crate::chosen::{Chosen, written};
use crate::refusals::Refusal;
use crate::room::{self, FAR};
use crate::spot::Spot;
use crate::trial::Trial;

/// How long a microphone is recorded from before it counts as a call.
pub const CALL: Duration = Duration::from_mins(1);

/// Choose by Ear, offered for one microphone at one spot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The microphone's node name, which its picks are kept under.
    pub node: String,
    /// The microphone's name, as Sound says it.
    pub microphone: String,
    pub spot: Spot,
    pub why: Why,
}

/// Why Choose by Ear is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The microphone has never been picked for anywhere.
    Microphone,
    /// It's been picked for, but never at this spot.
    Spot,
    /// The call's room was `by` dB louder, or quieter under nought, than
    /// the one its pick here was made in, whose floor was `from` (room.rs).
    Noise { by: i32, from: i32 },
}

impl Why {
    /// What an offer is for, the same while it's the same offer: a nudge by
    /// its pick's floor, however far the call's room sat from it, and a
    /// microphone never picked for there, new or only its spot, as one.
    fn kind(self) -> String {
        match self {
            Self::Noise { from, .. } => format!("noise:{from}"),
            Self::Microphone | Self::Spot => "new".to_owned(),
        }
    }
}

/// The offer waiting to stand, and what keeps it from standing.
pub struct Offers {
    refusals: Vec<Refusal>,
    waiting: Option<Offer>,
    standing: bool,
}

impl Offers {
    /// Offers kept beside `chosen`'s picks, kept from standing while any
    /// of `refusals` holds; one standing as the service starts stays.
    pub fn new(chosen: &Chosen, refusals: Vec<Refusal>) -> Self {
        let file = chosen.beside("offer");
        let waiting = file
            .as_ref()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .and_then(|said| read(&said));
        // One standing from before its making was kept is as old as its file.
        if let (Some(offer), Some(file)) = (&waiting, &file) {
            keep_made(chosen, offer, || written_at(file));
        }
        Self {
            refusals,
            standing: waiting.is_some(),
            waiting,
        }
    }

    /// After `microphone`, by its `node`, was recorded from at `spot` for
    /// `lasted`, its room's floor `floor`: waits to offer Choose by Ear for
    /// it there, if that was a call, it's never been picked for there, and
    /// it's never been offered there. A call whose room sits [`FAR`] from the
    /// one its pick there was made in offers it again, once a pick. The
    /// newest call's waits in place of any before.
    pub fn heard(
        &mut self,
        chosen: &Chosen,
        node: &str,
        microphone: &str,
        spot: &Spot,
        lasted: Duration,
        floor: Option<i32>,
    ) {
        if lasted < CALL {
            return;
        }
        if let Some(floor) = floor
            && let Some((from, false)) = room::picked_in(chosen, node, &spot.key)
            && (floor - from).abs() >= FAR
        {
            let why = Why::Noise {
                by: floor - from,
                from,
            };
            self.wait(chosen, node, microphone, spot, why);
            return;
        }
        if chosen.picked(node, Some(&spot.key)) || offered(chosen, node, &spot.key) {
            return;
        }
        let why = if chosen.picked(node, None) {
            Why::Spot
        } else {
            Why::Microphone
        };
        self.wait(chosen, node, microphone, spot, why);
    }

    /// Waits to offer Choose by Ear for `microphone`, by its `node`, at
    /// `spot`, for `why`, made now unless it was made there for that
    /// before: each call there makes it again, and For You counts its day
    /// from the first.
    fn wait(&mut self, chosen: &Chosen, node: &str, microphone: &str, spot: &Spot, why: Why) {
        let offer = Offer {
            node: node.to_owned(),
            microphone: microphone.to_owned(),
            spot: spot.clone(),
            why,
        };
        keep_made(chosen, &offer, now);
        self.waiting = Some(offer);
    }

    /// While something records: withdraws the offer, to stand again once
    /// nothing does.
    pub fn withheld(&mut self, chosen: &Chosen) {
        if self.standing {
            self.standing = false;
            removed(chosen);
        }
    }

    /// While nothing records: lets the offer stand unless a refusal holds,
    /// and forgets it once it's been taken or picked for.
    pub fn stand(&mut self, chosen: &Chosen) {
        let Some(offer) = &self.waiting else {
            return;
        };
        let settled = match offer.why {
            // A nudge is for the pick it was measured against alone.
            Why::Noise { from, .. } => {
                room::picked_in(chosen, &offer.node, &offer.spot.key) != Some((from, false))
            }
            Why::Microphone | Why::Spot => {
                chosen.picked(&offer.node, Some(&offer.spot.key))
                    || offered(chosen, &offer.node, &offer.spot.key)
            }
        };
        if settled {
            forgotten(chosen, &offer.node, &offer.spot.key);
            self.waiting = None;
            self.withheld(chosen);
            return;
        }
        let standing = !self.refusals.iter().any(Refusal::holds);
        if standing == self.standing {
            return;
        }
        self.standing = standing;
        if !standing {
            removed(chosen);
            return;
        }
        let Some(file) = chosen.beside("offer") else {
            return;
        };
        if let Err(why) = written(&file, &said(offer)) {
            eprintln!("noise-cancelled: Choose by Ear couldn't be offered: {why}");
            self.standing = false;
        }
    }
}

/// Takes the offer standing, as Joel took it or put it off: its
/// microphone and spot are kept as offered, or a nudge as nudged until he
/// picks there again, and it's withdrawn.
pub fn taken(chosen: &Chosen) -> Result<(), String> {
    match standing_offer(chosen) {
        Some(offer) if matches!(offer.why, Why::Noise { .. }) => {
            room::nudged(chosen, &offer.node, &offer.spot.key)?;
            removed(chosen);
            Ok(())
        }
        Some(offer) => settled(chosen, &offer.node, &offer.spot.key),
        None => Ok(()),
    }
}

/// Settles Choose by Ear for `node` at the spot `key`, as a raw pick
/// there does: kept as offered, so it's never offered there, and any offer
/// standing for it withdrawn.
pub fn settled(chosen: &Chosen, node: &str, key: &str) -> Result<(), String> {
    let Some(kept) = chosen.beside("offered") else {
        return Ok(());
    };
    if !offered(chosen, node, key) {
        let mut lines = std::fs::read_to_string(&kept).unwrap_or_default();
        let _ = writeln!(lines, "{node} {key}");
        written(&kept, &lines)?;
    }
    if standing_offer(chosen).is_some_and(|offer| offer.node == node && offer.spot.key == key) {
        removed(chosen);
    }
    Ok(())
}

/// The offer standing beside `chosen`'s picks, if one does.
fn standing_offer(chosen: &Chosen) -> Option<Offer> {
    let said = std::fs::read_to_string(chosen.beside("offer")?).ok()?;
    read(&said)
}

/// Whether Choose by Ear was offered for `node` at the spot `key`.
fn offered(chosen: &Chosen, node: &str, key: &str) -> bool {
    chosen
        .beside("offered")
        .and_then(|file| std::fs::read_to_string(file).ok())
        .is_some_and(|said| {
            said.lines()
                .any(|line| line.split_once(' ') == Some((node, key)))
        })
}

/// The offer standing beside `chosen`'s picks, as the trial tells it,
/// with `since`, when it was first made, in milliseconds since the epoch,
/// or its file's own time where no making is kept; null while none
/// stands.
pub fn standing(chosen: &Chosen) -> Value {
    let Some(file) = chosen.beside("offer") else {
        return Value::Null;
    };
    let Some(offer) = std::fs::read_to_string(&file)
        .ok()
        .and_then(|said| read(&said))
    else {
        return Value::Null;
    };
    let mut told = told(&offer);
    told["since"] = json!(first_made(chosen, &offer).or_else(|| written_at(&file)));
    told
}

/// What `offer-made` keeps beside `chosen`'s picks: when each offer was
/// first made, a line each.
fn makings(chosen: &Chosen) -> String {
    let Some(file) = chosen.beside("offer-made") else {
        return String::new();
    };
    // It's written with the first offer made, so none read is none made.
    std::fs::read_to_string(file).unwrap_or_default()
}

/// One line of `offer-made`: when an offer was first made, what for, its
/// spot's key and its microphone's node, which is the rest of it, since
/// a node's name may hold a space and none of the others does.
fn making(line: &str) -> Option<(u64, &str, &str, &str)> {
    let mut said = line.splitn(4, ' ');
    let made = said.next()?.parse().ok()?;
    Some((made, said.next()?, said.next()?, said.next()?))
}

/// `kept`'s makings but the one for `node` at the spot `key`.
fn but(kept: &str, node: &str, key: &str) -> String {
    kept.lines()
        .filter(|line| making(line).is_some_and(|(_, _, spot, its)| (its, spot) != (node, key)))
        .fold(String::new(), |lines, line| lines + line + "\n")
}

/// When `offer` was first made, where that's kept.
fn first_made(chosen: &Chosen, offer: &Offer) -> Option<u64> {
    let kind = offer.why.kind();
    makings(chosen)
        .lines()
        .filter_map(making)
        .find(|&(_, its, key, node)| its == kind && node == offer.node && key == offer.spot.key)
        .map(|(made, ..)| made)
}

/// Keeps `offer` as first made `when`, unless when it was is kept
/// already, in place of any other kept for its microphone at its spot: a
/// nudge from a pick made since, say. One whose line wouldn't read back,
/// its key holding a space or either a line's end, is kept nowhere, and
/// is told as old as its file.
fn keep_made(chosen: &Chosen, offer: &Offer, when: impl FnOnce() -> Option<u64>) {
    let unread = offer.spot.key.contains(char::is_whitespace) || offer.node.contains(['\n', '\r']);
    if unread || first_made(chosen, offer).is_some() {
        return;
    }
    let (Some(file), Some(when)) = (chosen.beside("offer-made"), when()) else {
        return;
    };
    let mut lines = but(&makings(chosen), &offer.node, &offer.spot.key);
    let kind = offer.why.kind();
    let _ = writeln!(lines, "{when} {kind} {} {}", offer.spot.key, offer.node);
    if let Err(why) = written(&file, &lines) {
        eprintln!("noise-cancelled: when Choose by Ear was offered wasn't kept: {why}");
    }
}

/// Forgets when Choose by Ear was first offered for `node` at the spot
/// `key`, once the service sees it settled there, so one offered there
/// after is new: a nudge from a later pick made in a room as quiet, say.
fn forgotten(chosen: &Chosen, node: &str, key: &str) {
    let Some(file) = chosen.beside("offer-made") else {
        return;
    };
    let kept = makings(chosen);
    let rest = but(&kept, node, key);
    if rest.len() < kept.len()
        && let Err(why) = written(&file, &rest)
    {
        eprintln!("noise-cancelled: a settled offer's making wasn't forgotten: {why}");
    }
}

/// When `file` was last written, in milliseconds since the epoch.
fn written_at(file: &Path) -> Option<u64> {
    let at = std::fs::metadata(file)
        .and_then(|about| about.modified())
        .ok()?;
    at.duration_since(UNIX_EPOCH).ok().map(millis)
}

/// Now, in milliseconds since the epoch.
fn now() -> Option<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(millis)
}

/// `since` the epoch, in milliseconds.
fn millis(since: Duration) -> u64 {
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

/// Hears `file` come and go, from the kernel's inotify on its folder, so
/// nothing looks while nothing changes, calling `moved` each time.
pub fn watched(file: &Path, moved: impl Fn() + Send + 'static) -> Result<(), String> {
    let folder = file
        .parent()
        .ok_or_else(|| format!("{} has no folder", file.display()))?;
    let (changes, heard) = mpsc::channel();
    watch::watch(folder, changes)?;
    let file = file.to_owned();
    std::thread::spawn(move || {
        for change in heard {
            let (Change::Came(path) | Change::Went(path)) = change;
            if path == file {
                moved();
            }
        }
    });
    Ok(())
}

/// Tells the trial each time its offer comes or goes, so the launcher hears it as it does.
/// An offer that can't be heard is said once, and Choose by Ear carries on without it.
pub fn told_to(trial: &Arc<Shared<Trial>>, offer: Option<&Path>) {
    let Some(offer) = offer else { return };
    let me = Arc::downgrade(trial);
    let moved = move || {
        if let Some(trial) = me.upgrade() {
            trial.lock().offer_moved();
        }
    };
    if let Err(why) = watched(offer, moved) {
        eprintln!("noise-cancelled: an offer of Choose by Ear won't be heard: {why}");
    }
}

/// The offer as `offer` holds it, one line.
fn said(offer: &Offer) -> String {
    let mut said = told(offer).to_string();
    said.push('\n');
    said
}

/// The offer's fields, as `offer` holds them.
fn told(offer: &Offer) -> Value {
    let mut told = json!({
        "microphone": offer.microphone,
        "node": offer.node,
        "spot": offer.spot.name,
        "key": offer.spot.key,
    });
    told["new"] = match offer.why {
        Why::Microphone => json!("microphone"),
        Why::Spot => json!("spot"),
        Why::Noise { by, from } => {
            told["by"] = json!(by);
            told["from"] = json!(from);
            json!("noise")
        }
    };
    told
}

/// An offer from what `offer` holds, or none when it doesn't read.
fn read(said: &str) -> Option<Offer> {
    let said: Value = serde_json::from_str(said).ok()?;
    let text = |name: &str| said[name].as_str().map(str::to_owned);
    Some(Offer {
        node: text("node")?,
        microphone: text("microphone")?,
        spot: Spot {
            key: text("key")?,
            name: text("spot")?,
        },
        why: match said["new"].as_str() {
            Some("microphone") => Why::Microphone,
            Some("noise") => {
                let decibels = |name: &str| said[name].as_i64().and_then(|n| i32::try_from(n).ok());
                Why::Noise {
                    by: decibels("by")?,
                    from: decibels("from")?,
                }
            }
            _ => Why::Spot,
        },
    })
}

/// Withdraws the offer standing, if one does.
fn removed(chosen: &Chosen) {
    if let Some(file) = chosen.beside("offer") {
        let _ = std::fs::remove_file(file);
    }
}

#[cfg(test)]
#[path = "offer_tests.rs"]
mod tests;
