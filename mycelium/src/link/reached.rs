//! What the ways a node keeps say of a machine a line of its SSH file
//! reached. Such a line was its maker's word alone, and its far end is
//! taken as the machine it first says it is. A line written from a way
//! another machine passed on carries the address and the host key of
//! the one machine that way names, so the name its far end says is
//! held to the ways kept: the way kept under that name is at the
//! address dialled, or no way is kept under the name or at the
//! address, and the line is its writer's word as before. A way kept
//! that says otherwise, the name's at another address or the address
//! under another name, leaves the far end proven by nothing, until the
//! ways kept change and say so no longer ([`Unheld`]).

use std::fs;
use std::io;
use std::net::IpAddr;
use std::path::Path;
use std::time::{Duration, SystemTime};

use jiff::Timestamp;

use super::dial::Lined;
use super::discovery::unvouched;
use super::ways::{self, Heard, Unkept};
use super::ways_passed::SETTLES_IN;
use crate::share::exchange::Places;
use crate::store::folders::safe;

/// How long a far end the ways spoke against goes without being
/// judged again where the folder of ways reads unchanged: a way lapses
/// by its time alone, which changes nothing there until its file is
/// removed.
const JUDGED_AGAIN: Duration = Duration::from_secs(60);

/// How many times one link's log is told that what the ways kept say
/// against its far end changed, the last saying that it is said no
/// more: whoever writes the ways chooses how often it changes.
const MOST_TOLD: usize = 4;

/// The machine that said it is `name` over this node's dial of a line
/// of its SSH file, where the ways this process's node keeps spoke
/// against its being the machine that line reaches ([`kept_in`]). No
/// way it says is kept, so nothing it does over the link can mend
/// them: it is judged again as they change.
pub(super) struct Unheld {
    /// The name it said.
    name: String,
    /// The address dialled, where the dial has one.
    reached: Option<String>,
    /// What the ways kept last said against it, as the log was told.
    why: String,
    /// When the folder of ways had last changed, as it was last judged.
    changed: Option<SystemTime>,
    /// Whether that was within [`SETTLES_IN`] of its judging, or
    /// ahead of the clock, so it is judged at the next look whatever
    /// the folder's time says: a file's time is told apart no finer
    /// than the clock that stamps it ticks, so one changed this very
    /// moment may change again within the same tick, as where the
    /// ways are said ([`ways::Passing::say`]).
    unsettled: bool,
    /// How many times the log was told that what they say against it
    /// changed.
    told: usize,
    /// When it was last judged.
    judged: tokio::time::Instant,
}

impl Unheld {
    /// The machine that said it is `name` over this node's dial of
    /// `reached`, where the ways kept speak against it, which the log
    /// is told; none where they leave it taken as the machine that
    /// line reaches. A process told no folder of ways keeps none, and
    /// holds every such machine as before.
    pub(super) async fn found(name: &str, reached: Option<&str>) -> Option<Self> {
        let mut unheld = Self {
            name: name.to_owned(),
            reached: reached.map(str::to_owned),
            why: String::new(),
            changed: None,
            unsettled: false,
            told: 0,
            judged: tokio::time::Instant::now(),
        };
        let Err(otherwise) = unheld.judged(true).await? else {
            return None;
        };
        let at = reached.unwrap_or("no address");
        said!(
            "{name}, which a line of the SSH file reached at {at}, is taken as no sibling \
             proven: {otherwise}"
        );
        unheld.why = otherwise;
        Some(unheld)
    }

    /// Whether the ways kept now leave it the machine it said, read
    /// again only where their folder changed since it was last judged
    /// or had changed that very moment, or [`JUDGED_AGAIN`] went by.
    /// The log is told where they do, and where what they say against
    /// it is no longer what it was last told, [`MOST_TOLD`] times and
    /// then once more, which says so.
    pub(super) async fn holds_now(&mut self) -> bool {
        let due = self.unsettled || self.judged.elapsed() >= JUDGED_AGAIN;
        let judged = self.judged(due).await;
        let at = self.reached.as_deref().unwrap_or("no address");
        match judged {
            Some(Ok(())) => {
                said!(
                    "{}, which a line of the SSH file reached at {at}, is taken as that \
                     machine from now: the ways kept speak against it no longer",
                    self.name
                );
                true
            }
            Some(Err(otherwise)) if otherwise != self.why => {
                if self.told < MOST_TOLD {
                    said!(
                        "{}, which a line of the SSH file reached at {at}, is still taken as \
                         no sibling proven: {otherwise}",
                        self.name
                    );
                } else if self.told == MOST_TOLD {
                    said!(
                        "{}, which a line of the SSH file reached at {at}, is still taken as \
                         no sibling proven: {otherwise}; what speaks against it has changed \
                         more than {MOST_TOLD} times, and is said no more over this link",
                        self.name
                    );
                }
                self.told = self.told.saturating_add(1);
                self.why = otherwise;
                false
            }
            _ => false,
        }
    }

    /// Whether the ways kept leave it the machine it said, or what
    /// they say against that, and none where it wasn't judged: their
    /// folder reads unchanged since it last was and this is not `due`
    /// all the same. Read on a thread of its own, as the ways are
    /// wherever they are read, so a folder on a stalled disk holds up
    /// no other link.
    async fn judged(&mut self, due: bool) -> Option<Result<(), String>> {
        let Some(folder) = ways::KEPT_IN.get() else {
            return Some(Ok(()));
        };
        let (said, at, last) = (self.name.clone(), self.reached.clone(), self.changed);
        let now = ways::now();
        let read = tokio::task::spawn_blocking(move || {
            // Before the ways are read, so a change as they are read
            // is one since.
            let changed = fs::metadata(folder)
                .and_then(|folder| folder.modified())
                .ok();
            let judged = (due || changed != last)
                .then(|| kept_in(folder, &said, at.as_deref(), now).map_or(Ok(()), Err));
            (changed, judged)
        });
        let (changed, judged) = match read.await {
            Ok(read) => read,
            Err(error) => {
                let unread = format!("the ways kept weren't read ({error})");
                (self.changed, Some(Err(unread)))
            }
        };
        if judged.is_some() {
            self.changed = changed;
            // One ahead of the clock is unsettled too, as it is where
            // the ways are said.
            self.unsettled = changed
                .is_some_and(|changed| !(changed.elapsed()).is_ok_and(|since| since >= SETTLES_IN));
            self.judged = tokio::time::Instant::now();
        }
        judged
    }
}

/// The name the file of SSH links written from the ways this node
/// holds gives the machine a line reaches, which that machine said
/// over this node's dial of the line, where no way kept bears it
/// out as the link opens: one none bore out as the line was first
/// dialled ([`Lined::awaiting`]), or one that held then
/// ([`Lined::borne`]) whose way has moved or lapsed since, which
/// held the far end of its old line once nothing spoke against it
/// (our council on the first weighing, 000053: F1, F8, F11). It is
/// weighed as the link opens and as the ways kept change, by
/// the rule it was first weighed by ([`unborne`]): whom the way kept
/// under the name was heard from and, as any far end of such a line
/// is asked at its link's opening, whether the ways kept leave it
/// the address its line reached. A way kept under the name at
/// another address bears nothing out for the machine at this one,
/// whoever it was heard from (our council on the weighing again,
/// 000050: F1, F17, F20). Over one link it is only ever
/// weighed upward: once a way kept bears it out the far end is held
/// to it for as long as the link stands, and nothing weighs it
/// until the next link over the line opens. Why it waits still is
/// told the log as that changes.
pub(super) struct Awaited {
    /// The name.
    name: String,
    /// The address dialled, where the dial has one.
    reached: Option<String>,
    /// Where this machine keeps the record of which machine made it.
    places: Places,
    /// Why no way kept bore it out, as the log was last told.
    why: String,
    /// How many times the log was told why.
    told: usize,
    /// When the folder of ways had last changed, as it was last
    /// weighed.
    changed: Option<SystemTime>,
    /// Whether that was within [`SETTLES_IN`] of its weighing, or
    /// ahead of the clock, so it is weighed at the next look
    /// whatever the folder's time says, as one unheld is judged
    /// ([`Unheld`]).
    unsettled: bool,
    /// When it was last weighed.
    weighed: tokio::time::Instant,
}

impl Awaited {
    /// The name `lined` carries, where the file written from the
    /// ways the node holds gives it and it is the name `said`, the
    /// one the far end said it is, over this node's dial of
    /// `reached`: it is weighed as the link opens
    /// ([`Self::holds_now`]), whether or not it held as its line
    /// was first dialled. None where it is its writer's word, which
    /// holds from the first, where the far end said another, which
    /// no way kept can bear out, or where this machine's node shares
    /// nothing, which keeps no record of which machine made it at
    /// `places`.
    pub(super) fn of(
        lined: Option<&Lined>,
        said: &str,
        reached: Option<&str>,
        places: Option<&Places>,
    ) -> Option<Self> {
        let name = (lined.and_then(Lined::weighed)).filter(|name| *name == said)?;
        Some(Self {
            name: name.to_owned(),
            reached: reached.map(str::to_owned),
            places: places?.clone(),
            why: String::new(),
            told: 0,
            changed: None,
            unsettled: false,
            weighed: tokio::time::Instant::now(),
        })
    }

    /// Whether a way kept now bears the name out for the machine
    /// at the address dialled, read again only where `due`, where
    /// the folder of ways changed since it was last weighed or had
    /// changed that very moment, or where [`JUDGED_AGAIN`] went by:
    /// a way's time, and the record of which machine made this one,
    /// change nothing in that folder. Read on a thread of its own,
    /// as the ways are wherever they are read; one that can't be
    /// read bears nothing out. The log is told why it waits still
    /// where that is no longer what it was last told ([`Self::tell`]).
    pub(super) async fn holds_now(&mut self, due: bool) -> bool {
        let Some(folder) = ways::KEPT_IN.get() else {
            return false;
        };
        let due = due || self.unsettled || self.weighed.elapsed() >= JUDGED_AGAIN;
        let (name, at, places) = (self.name.clone(), self.reached.clone(), self.places.clone());
        let last = self.changed;
        let now = ways::now();
        let read = tokio::task::spawn_blocking(move || {
            // Before the ways are read, so a change as they are read
            // is one since.
            let changed = fs::metadata(folder)
                .and_then(|folder| folder.modified())
                .ok();
            let borne = (due || changed != last)
                .then(|| unborne(&places, &name, at.as_deref(), now).map_or(Ok(()), Err));
            (changed, borne)
        });
        let Ok((changed, Some(borne))) = read.await else {
            return false;
        };
        self.changed = changed;
        self.unsettled = changed
            .is_some_and(|changed| !(changed.elapsed()).is_ok_and(|since| since >= SETTLES_IN));
        self.weighed = tokio::time::Instant::now();
        let Err(why) = borne else {
            return true;
        };
        self.tell(why);
        false
    }

    /// Tells the log `why` the name waits still, where that is no
    /// longer what it was last told, [`MOST_TOLD`] times over one
    /// link and then once more, which says so: a room's log said why
    /// only as the line was first dialled, and kept that reason
    /// however the ways changed after (our council on the weighing
    /// again, 000050: F21, F22).
    fn tell(&mut self, why: String) {
        if why == self.why {
            return;
        }
        let at = self.reached.as_deref().unwrap_or("no address");
        if self.told < MOST_TOLD {
            said!(
                "{}, which a line of the SSH file reached at {at}, is held to no name still, \
                 though the file written from the ways this node holds names it so: {why}",
                self.name
            );
        } else if self.told == MOST_TOLD {
            said!(
                "{}, which a line of the SSH file reached at {at}, is held to no name still, \
                 though the file written from the ways this node holds names it so: {why}; \
                 why it waits has changed more than {MOST_TOLD} times, and is said no more \
                 over this link",
                self.name
            );
        }
        self.told = self.told.saturating_add(1);
        self.why = why;
    }
}

/// Why no way this process keeps bears out `name`, the name a file
/// written from the ways the node holds gives the line that dials
/// `reached`, as of `now`; or none where one does: the way kept
/// under the name is a word that bears it out ([`unvouched`]) and
/// the ways kept leave the machine at that address the name
/// ([`against`]). The way kept under the name is read the once, and
/// both are asked of that one reading: asked of two, a way that
/// lapsed between them bore the name out for want of anything
/// against it, with no way kept under it at all (our council
/// 000051: F2, F12, F16).
pub(super) fn unborne(
    places: &Places,
    name: &str,
    reached: Option<&str>,
    now: Timestamp,
) -> Option<String> {
    let Some(folder) = ways::KEPT_IN.get() else {
        return Some("this node keeps no ways".to_owned());
    };
    if safe(name).is_err() {
        return Some("no way is kept under such a name".to_owned());
    }
    let kept = ways::kept(&folder.join(name), name, now);
    unvouched(places, name, &kept).or_else(|| against(folder, &kept, reached, now))
}

/// What the ways kept in `folder` as of `now` say against the machine
/// dialled at `reached` being `name`, as it said, if any does: the way
/// kept under that name is at another address or can't be read, or one
/// kept under another name is at that address. An address is held by
/// its numbers alone, so one that is a host's name is at no way's.
fn kept_in(folder: &Path, name: &str, reached: Option<&str>, now: Timestamp) -> Option<String> {
    if safe(name).is_err() {
        return Some("it is no name a way is kept under".to_owned());
    }
    let kept = ways::kept(&folder.join(name), name, now);
    against(folder, &kept, reached, now)
}

/// What [`kept_in`] says, of `kept`, the way kept under the name
/// as it was read.
fn against(
    folder: &Path,
    kept: &Result<Option<Heard>, Unkept>,
    reached: Option<&str>,
    now: Timestamp,
) -> Option<String> {
    let reached = reached.and_then(|address| address.parse::<IpAddr>().ok());
    match kept {
        Ok(Some(heard)) => {
            let kept = address(heard);
            return (kept != reached).then(|| {
                let kept = kept.map_or_else(|| "no address".to_owned(), |kept| kept.to_string());
                format!("the way kept for it is at {kept}")
            });
        }
        // None kept, a file of no bytes, which is none, one a day
        // unsaid, which lapses, or bytes that are no way a day
        // after they were written, which lapse as it does.
        Ok(None) | Err(Unkept::None | Unkept::Empty | Unkept::Lapsed(_)) => {}
        Err(Unkept::NoWay(why) | Unkept::Refused(why)) => {
            return Some(format!("the way kept for it can't be taken: {why}"));
        }
    }
    let reached = reached?;
    let listed = match fs::read_dir(folder) {
        Ok(listed) => listed.collect::<io::Result<Vec<_>>>(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => Err(error),
    };
    let listed = match listed {
        Ok(listed) => listed,
        Err(error) => return Some(format!("the ways kept can't be listed: {error}")),
    };
    let mut names: Vec<String> = listed
        .into_iter()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|kept| safe(kept).is_ok())
        .collect();
    names.sort_unstable();
    names.into_iter().find_map(|other| {
        // One that can't be taken is at no address this can go by,
        // and what keeps the ways says it in the log.
        let heard = ways::kept(&folder.join(&other), &other, now).ok()??;
        (address(&heard) == Some(reached))
            .then(|| format!("the way kept at {reached} is {other}'s"))
    })
}

/// The address the way `heard` is dialled at: its line's second word.
fn address(heard: &Heard) -> Option<IpAddr> {
    let line = heard.way.to_string();
    line.split(' ').nth(1)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Puts `bytes` in `folder` as the file kept under `name`, the
    /// account's alone to write.
    fn lies(folder: &Path, name: &str, bytes: &[u8]) {
        use std::os::unix::fs::PermissionsExt as _;
        let file = folder.join(name);
        fs::write(&file, bytes).expect("the file is written");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("the file's mode");
    }

    // Our council 000035 on #2298 (F4, F12): nothing held the
    // dial's side of «a file of no bytes is none kept».
    #[test]
    fn a_file_of_no_bytes_speaks_against_no_dial_of_its_name() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        lies(dir.path(), "osprey", b"");
        assert_eq!(
            kept_in(dir.path(), "osprey", Some("192.0.2.7"), ways::now()),
            None,
            "it is none kept"
        );
    }

    // The same council (F1, F6): bytes that are no way spoke
    // against a dial of their name until a read took the file away,
    // which a link's no longer does.
    #[test]
    fn bytes_that_are_no_way_speak_against_no_dial_a_day_after_they_were_written() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let now = ways::now();
        let later = now + jiff::SignedDuration::from_hours(25);
        lies(dir.path(), "osprey", b"no way\n");
        let within = kept_in(dir.path(), "osprey", Some("192.0.2.7"), now);
        assert!(
            within.is_some_and(|why| why.starts_with("the way kept for it can't be taken: ")),
            "within its day it speaks against the dial"
        );
        assert_eq!(
            kept_in(dir.path(), "osprey", Some("192.0.2.7"), later),
            None,
            "and a day on it is none kept"
        );
    }
}
