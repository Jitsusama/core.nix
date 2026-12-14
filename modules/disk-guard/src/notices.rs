//! What the user daemon tells its person, from how its status moved over a
//! step: one notice, replaced in place as things change, and withdrawn
//! once no disk is nearly full. A notice says what happened, why it
//! matters, and what to do or that nothing is needed. A filling
//! disk is the launcher's to show and never a notice: the guard passes
//! over it every half hour or so, mostly taking nothing, and a notice each
//! time taught Joel to ignore them. Routine upkeep and a disk easing say
//! nothing either. What stands to be told, once a disk is filling, is kept in
//! the status file as well, for whoever looks after the machine to read
//! without its person being shown it.

use crate::band::Band;
use crate::daemon::{FilesystemStatus, LastPass, Status};
use crate::units::{shown, whole};
use crate::words::{lower, named};
use crate::writers::Frozen;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    Normal,
    Critical,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Notice {
    pub summary: String,
    pub body: String,
    pub urgency: Urgency,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Shows this, in place of whatever was shown.
    Show(Notice),
    /// Takes away whatever was shown.
    Withdraw,
}

/// What to tell, given the status before a step and after it: a writer
/// frozen, else a finished pass on a nearly full disk, else a pass on a
/// filling one that failed where the last didn't, else the worse band
/// a nearly full disk entered, else the notice withdrawn once no disk
/// is nearly full, or once a pass on the disk that failed frees some or
/// finds it no longer filling.
pub fn change(before: &Status, after: &Status) -> Option<Change> {
    // A writer frozen stops somebody's work, so it's told before anything.
    if let Some(frozen) = after
        .frozen
        .iter()
        .find(|frozen| !before.frozen.iter().any(|was| was.unit == frozen.unit))
    {
        return Some(Change::Show(froze(frozen, after)));
    }
    if let Some(last) = &after.last
        && after.last != before.last
        && last.band >= Band::NearlyFull
    {
        return Some(Change::Show(passed(last, after)));
    }
    // Failing is told once a filling disk starts it, not each pass after:
    // it's the guard that's broken, and a notice a pass taught Joel to
    // ignore the rest.
    if let Some(last) = &after.last
        && after.last != before.last
        && last.failing.is_some()
        && before.last.as_ref().is_none_or(|was| was.failing.is_none())
    {
        return Some(Change::Show(passed(last, after)));
    }
    // A notice says how the guard stands now: on 16 November Joel read that
    // clearing was failing eight minutes after two passes had freed 33 GiB.
    // So the first pass on that disk that frees some, or finds it no longer
    // filling, takes it away, whatever passed between; a pass elsewhere, or
    // one that freed nothing, says nothing of it. A frozen writer's notice,
    // or a nearly full disk's, goes back in its place.
    if before.failed.is_some() && after.failed.is_none() {
        let fullest = after
            .filesystems
            .iter()
            .filter(|filesystem| filesystem.band >= Band::NearlyFull)
            .max_by_key(|filesystem| filesystem.band);
        return Some(match (after.frozen.first(), fullest) {
            (Some(frozen), _) => Change::Show(froze(frozen, after)),
            (None, Some(filesystem)) => Change::Show(full(filesystem)),
            (None, None) => Change::Withdraw,
        });
    }
    let was = |filesystem: &FilesystemStatus| {
        before
            .filesystems
            .iter()
            .find(|earlier| earlier.path == filesystem.path)
            .map_or(Band::Healthy, |earlier| earlier.band)
    };
    let entered = after
        .filesystems
        .iter()
        .filter(|filesystem| {
            filesystem.band >= Band::NearlyFull && filesystem.band > was(filesystem)
        })
        .max_by_key(|filesystem| filesystem.band);
    if let Some(filesystem) = entered {
        return Some(Change::Show(full(filesystem)));
    }
    let pressed = |status: &Status| {
        status
            .filesystems
            .iter()
            .any(|filesystem| filesystem.band >= Band::NearlyFull)
    };
    (pressed(before) && !pressed(after)).then_some(Change::Withdraw)
}

/// What stands to be told now, whoever is told it: a writer frozen, else
/// a pass that ended short on a disk still below healthy, in that band or
/// a milder one since, else the worst nearly full disk. Unlike
/// `change`, it speaks once a disk is filling, since a pass on a filling disk that
/// found nothing left is worth knowing to whoever can clear what the
/// guard may not.
pub fn standing(status: &Status) -> Option<Notice> {
    if let Some(frozen) = status.frozen.first() {
        return Some(froze(frozen, status));
    }
    let band = |path: &std::path::Path| {
        status
            .filesystems
            .iter()
            .find(|filesystem| filesystem.path == path)
            .map_or(Band::Healthy, |filesystem| filesystem.band)
    };
    // A pass at work on the same disk may clear what the one before
    // couldn't, so the one before isn't told while it runs.
    if let Some(last) = &status.last
        && status
            .passing
            .as_ref()
            .is_none_or(|passing| passing.path != last.path)
        && last.end != "reached"
        && band(&last.path) != Band::Healthy
        && last.band >= band(&last.path)
    {
        return Some(passed(last, status));
    }
    status
        .filesystems
        .iter()
        .filter(|filesystem| filesystem.band >= Band::NearlyFull)
        .max_by_key(|filesystem| filesystem.band)
        .map(full)
}

/// The notice of a writer frozen, with how to let it go on.
fn froze(frozen: &Frozen, status: &Status) -> Notice {
    let disk = disk(&frozen.path);
    let free = status
        .filesystems
        .iter()
        .find(|filesystem| filesystem.path == frozen.path)
        .map_or_else(|| "little".to_owned(), |filesystem| shown(filesystem.free));
    Notice {
        summary: format!("Froze {}, which was filling {}", frozen.name, lower(&disk)),
        body: format!(
            "{disk} had {free} free and nothing else was safe to clear. {} carries on by \
             itself once there's room, or now if you run disk-guard thaw.",
            frozen.name
        ),
        urgency: Urgency::Critical,
    }
}

/// The notice of a disk nearly or critically full, before its pass ends.
fn full(filesystem: &FilesystemStatus) -> Notice {
    let disk = disk(&filesystem.path);
    let free = shown(filesystem.free);
    if filesystem.band == Band::CriticallyFull {
        Notice {
            summary: format!("{disk} is critically full"),
            body: format!(
                "{free} free, and saves may fail. The guard is clearing what it can, and \
                 freezes whatever is filling the disk if that isn't enough."
            ),
            urgency: Urgency::Critical,
        }
    } else {
        Notice {
            summary: format!("{disk} is nearly full"),
            body: format!(
                "{free} free. The guard is clearing everything it safely can; nothing is \
                 needed from you yet."
            ),
            urgency: Urgency::Normal,
        }
    }
}

/// The notice of `last`, a pass below healthy that finished: what it
/// cleared, and what's left to do, if anything.
fn passed(last: &LastPass, after: &Status) -> Notice {
    let disk = disk(&last.path);
    let free = after
        .filesystems
        .iter()
        .find(|filesystem| filesystem.path == last.path)
        .map_or_else(|| "little".to_owned(), |filesystem| shown(filesystem.free));
    let urgency = if last.band == Band::CriticallyFull {
        Urgency::Critical
    } else {
        Urgency::Normal
    };
    // Plain text: a notification server may show markup as it's written.
    if let Some(failing) = &last.failing {
        let cleared = match (unmeasured(last), last.freed) {
            (Some(took), _) => took,
            (None, 0) => "Nothing cleared".to_owned(),
            (None, freed) => format!("Cleared only {}", shown(freed)),
        };
        let timing = if failing.timed_out {
            ", one running out of time"
        } else {
            ""
        };
        return Notice {
            summary: format!("Clearing {} is failing", lower(&disk)),
            body: format!(
                "{cleared}, with {free} free: {} of the {} things the guard tried failed{timing}. \
                 The last said: {}. disk-guard journal says more.",
                failing.failed, failing.tried, failing.last
            ),
            urgency,
        };
    }
    if last.end == "reached" {
        return Notice {
            summary: format!("Made room on {}", lower(&disk)),
            body: format!(
                "Cleared {} of builds and caches; {free} free now. Nothing is needed from you.",
                shown(last.freed)
            ),
            urgency,
        };
    }
    let cleared = match (unmeasured(last), last.freed) {
        (Some(took), _) => format!("{took}, and only {free} is free"),
        (None, 0) => format!("Nothing cleared, and only {free} is free"),
        (None, freed) => format!("Cleared {}, but only {free} is free", shown(freed)),
    };
    let what = match last.end.as_str() {
        "exhausted" => format!(
            "{cleared} and nothing else is safe to clear. Delete something you don't need; \
             disk-guard plan lists what's left."
        ),
        "stalled" => format!(
            "{cleared}. Deleting stopped freeing space, so the guard waits a little before \
             trying again; nothing is needed from you yet."
        ),
        "waiting" => format!(
            "{cleared}. Nix's store holds more to delete, which the guard takes once Nix's \
             database is free and its last delete has rested; nothing is needed from you yet."
        ),
        // A critically full disk can't wait on a listing for its owner's
        // help, which it was asked for after each such pass before.
        crate::pass::RELISTING if last.band == Band::CriticallyFull => format!(
            "{cleared}. Nix's garbage is to be listed again, which may name more for the \
             guard to take. Delete something you don't need meanwhile; disk-guard plan \
             lists what's left."
        ),
        crate::pass::RELISTING => format!(
            "{cleared}. Nix's garbage is to be listed again, which may name more for the \
             guard to take; nothing is needed from you yet."
        ),
        "unfinished" => format!(
            "{cleared}. The guard ran as long as one pass may and takes up the rest at its \
             next look; nothing is needed from you yet."
        ),
        // Stopped as it is meant to, and due again: once that is over,
        // or at once where the disk has become nearly full since.
        "stopped" if last.gave_way.is_some() => format!(
            "{cleared}. The guard's pass gave way to {}, and takes this disk up again \
             at its next pass; nothing is needed from you yet.",
            last.gave_way.as_deref().unwrap_or_default()
        ),
        failed => format!("{cleared}. The guard {failed}. disk-guard journal says more."),
    };
    // Left short, whoever is filling it is worth knowing.
    let body = match &after.writer {
        Some(writer) => format!(
            "{what} {} (pid {}) is writing most, at {} a second.",
            writer.name,
            writer.pid,
            shown(whole(writer.rate))
        ),
        None => what,
    };
    let still = match last.band {
        Band::CriticallyFull => "still critically full",
        Band::NearlyFull => "still nearly full",
        _ if last.end == "exhausted" => "filling, with nothing left to clear",
        _ => "still filling",
    };
    Notice {
        summary: format!("{disk} is {still}"),
        body,
        urgency,
    }
}

/// A disk as people know it, at the start of a sentence. A notice is the
/// account's, but a disk is named by where it's mounted, never under home.
fn disk(path: &std::path::Path) -> String {
    named(path, None)
}

/// What `last` took in a notice's words where it measured nothing freed
/// and took something all the same: a pass stopped or failed before its
/// measure isn't said to have cleared nothing.
fn unmeasured(last: &LastPass) -> Option<String> {
    (last.freed == 0 && last.unmeasured > 0)
        .then(|| format!("Took {} as listed, unmeasured", shown(last.unmeasured)))
}
