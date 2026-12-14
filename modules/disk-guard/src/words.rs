//! What the guard sees, in sentences Joel can read at a glance: each
//! disk's room and what the guard is doing about it, the machine's worst,
//! and each thing it cleared. The status file carries them for the desktop,
//! which shows them as they are rather than working them out again.

use crate::band::Band;
use crate::units::shown;
use std::fmt::Write;
use std::path::Path;

/// How soon a disk has to be filling for a healthy one to say when: a disk
/// two days from full is worth knowing about before it's short of room.
const TELL_WITHIN: f64 = 2.0 * 86400.0;

/// One filesystem's room, as a sentence needs it.
#[derive(Clone, Copy, Debug)]
pub struct Room<'a> {
    pub path: &'a Path,
    pub band: Band,
    pub free: u64,
    pub size: u64,
    /// Seconds until it's full at the present fill, if it's filling, or
    /// until it reaches `nix_floor` when that's given. A forecast's moment
    /// passed with the disk still holding room is no forecast, so neither
    /// row says one at or below zero.
    pub full_in: Option<f64>,
    /// The free space Nix keeps here by collecting its own garbage, when
    /// `full_in` counts to it.
    pub nix_floor: Option<u64>,
    /// Whether the last pass in this band or a worse one found nothing
    /// more it may clear, so saying it's clearing would be untrue.
    pub cleared_all: bool,
    /// Whether a writers' hold stands while the disk is still above nearly
    /// full, so no pass runs here until it ends.
    pub waiting: bool,
    /// Whether no step can measure it, so its band and what's free are
    /// as a step last measured them.
    pub unmeasured: bool,
}

/// What one filesystem's room is, and what the guard does about it.
pub fn filesystem(room: &Room, home: Option<&Path>) -> String {
    let name = named(room.path, home);
    let free = shown(room.free);
    if room.unmeasured {
        return unmeasured(&name, room.band, &free);
    }
    let mut said = match (room.band, room.cleared_all) {
        (Band::Healthy, _) => format!("{name} has {free} free."),
        // Clearing all it may stays true under a hold, and says no
        // clearing is to come when the hold ends.
        (Band::Filling, true) => format!(
            "{name} is filling, with {free} free. \
             The guard has cleared all it may; what's left is in use or kept."
        ),
        (Band::Filling, false) if room.waiting => format!(
            "{name} is filling, with {free} free. \
             The guard waits to clear while heavy writing is held off."
        ),
        (Band::NearlyFull, true) => format!(
            "{name} is nearly full, with {free} free. \
             The guard has cleared all it safely can; delete something you don't need."
        ),
        (Band::CriticallyFull, true) => format!(
            "{name} is critically full, with {free} free. Saves may fail; \
             the guard has cleared all it can and may freeze what is filling it."
        ),
        (Band::Filling, false) => format!(
            "{name} is filling, with {free} free. \
             The guard is clearing builds and caches nobody has used lately."
        ),
        (Band::NearlyFull, false) => format!(
            "{name} is nearly full, with {free} free. \
             The guard is clearing everything it safely can."
        ),
        (Band::CriticallyFull, false) => format!(
            "{name} is critically full, with {free} free. Saves may fail; \
             the guard is clearing everything it can and may freeze what is filling it."
        ),
    };
    if let Some(full_in) = room.full_in.filter(|full_in| telling(*full_in)) {
        // Writing to a String can't fail.
        _ = match room.nix_floor {
            Some(floor) => write!(
                said,
                " At this rate it reaches the {} Nix keeps free in {}, \
                 where Nix collects its own garbage as it builds.",
                shown(floor),
                span(full_in)
            ),
            None => write!(said, " At this rate it fills in {}.", span(full_in)),
        };
    }
    said
}

/// What a disk the guard can't measure is said to be: as it was last
/// measured, and nothing of what the guard does there, since a disk
/// it can't measure gets no pass of its own.
fn unmeasured(name: &str, band: Band, free: &str) -> String {
    let was = match band {
        Band::Healthy => "it had",
        Band::Filling => "it was filling, with",
        Band::NearlyFull => "it was nearly full, with",
        Band::CriticallyFull => "it was critically full, with",
    };
    format!("{name} can't be measured; {was} {free} free when last measured.")
}

/// Whether a forecast this many seconds off is worth a sentence.
fn telling(full_in: f64) -> bool {
    full_in > 0.0 && full_in < TELL_WITHIN
}

/// The one sentence the machine's row shows: its worst disk's, or when
/// every disk has room and none is filling fast, how much the system disk
/// has, or without it the tightest watched: a small build disk with room
/// leading would read as a machine nearly full. A disk that fills is told
/// before one that only reaches Nix's floor, where Nix collects, however
/// soon that is.
pub fn machine(rooms: &[Room], home: Option<&Path>) -> String {
    let Some(worst) = rooms.iter().max_by_key(|room| room.band) else {
        return "Not watching any disk yet.".to_owned();
    };
    if worst.band != Band::Healthy {
        return filesystem(worst, home);
    }
    // Before any disk's room: one that can't be measured is a fault,
    // and the room said of another would read as all being well.
    if let Some(blind) = rooms.iter().find(|room| room.unmeasured) {
        return filesystem(blind, home);
    }
    let filling = rooms
        .iter()
        .filter_map(|room| room.full_in.map(|full_in| (room, full_in)))
        .filter(|(_, full_in)| telling(*full_in))
        .min_by(|(one, one_in), (other, other_in)| {
            one.nix_floor
                .is_some()
                .cmp(&other.nix_floor.is_some())
                .then(one_in.total_cmp(other_in))
        });
    if let Some((room, _)) = filling {
        return filesystem(room, home);
    }
    let tightest = rooms
        .iter()
        .find(|room| room.path == Path::new("/"))
        .or_else(|| rooms.iter().min_by_key(|room| room.free))
        .unwrap_or(worst);
    format!(
        "Plenty of room: {} free on {}.",
        shown(tightest.free),
        lower(&named(tightest.path, home))
    )
}

/// What one thing the guard cleared was, where it was and how big its
/// files were as read, which on a compressed disk can be several times
/// what clearing them freed, so it's said as theirs: a pass's total says
/// what the disk got back.
pub fn cleared(kind: &str, path: &Path, bytes: u64, home: Option<&Path>) -> String {
    let place = tilde(path, home);
    let size = shown(bytes);
    match label(kind) {
        Some(what) => format!("Cleared {what}, {place} ({size} of files)."),
        None => format!("Cleared {place} ({size} of files)."),
    }
}

/// What a kind of candidate is called in a sentence.
fn label(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "target" => "a Rust build",
        "replaced" => "an older Rust build",
        "variant" => "a build variant",
        "install" => "an install",
        "scratch" => "scratch space",
        "snapshot" => "a snapshot",
        "git-temporary" => "what an unfinished git fetch left",
        "workspace" => "a workspace",
        "temp" => "a temporary file",
        "trash" => "something from the trash",
        "cache" => "a cache",
        "coredump" => "a crash dump",
        "nix-build" => "a leftover Nix build",
        "garbage" => "unused Nix store paths",
        "generations" => "old system generations",
        "producer" => "a tool's own leftovers",
        "log" => "a log",
        "podman" => "container images",
        _ => return None,
    })
}

/// A filesystem as people know it, at the start of a sentence.
pub fn named(path: &Path, home: Option<&Path>) -> String {
    if path == Path::new("/") {
        "The disk".to_owned()
    } else if path == Path::new("/nix/store") || path == Path::new("/nix") {
        "The Nix store".to_owned()
    } else if home.is_some_and(|home| path == home) {
        "Your home folder".to_owned()
    } else {
        tilde(path, home)
    }
}

/// A name from `named` for the middle of a sentence.
pub fn lower(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => match name.strip_prefix("Your ") {
            Some(rest) => format!("your {rest}"),
            None => name.to_owned(),
        },
    }
}

/// A path, with the home folder written `~`.
pub fn tilde(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// A length of time as people read one, in its largest two units as
/// every command says one (docs/commands.md, Figures and Words): `15 h
/// 2 m` rather than `15.0 h`, to the nearest second. One that never ends,
/// as a producer whose folder changed is offered idle, says `forever`.
pub fn span(seconds: f64) -> String {
    if seconds.is_infinite() {
        return "forever".to_owned();
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a span is never negative, and a finite one is far short of a u64 of seconds"
    )]
    let whole = seconds.max(0.0).round() as u64;
    terminal_kit::time::span(whole)
}
