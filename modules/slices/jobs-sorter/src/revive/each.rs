//! The reviver's ask for idle cache alone as it is made of the groups
//! directly under the user's service, each through its own
//! `memory.reclaim` and for no more than it holds above the floors:
//! which group is asked for how much, in what order, what takes one
//! out of the asking, and what is said of each once. `src/revive.rs`
//! says why; `src/revive/floors.rs` reads the figures.

use super::asked::JOBS;
use super::asks::{Clock, Tell};
use super::floors::{self, DEEPEST, Unread};
use super::{AGAIN, ALONE, mib};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The most groups asked at one ask. The module declares six slices
/// right under the user's service that may be asked
/// (modules/slices/nixos.nix): the agents' (`agents.slice`), the
/// background's (`background.slice`), the jobs' (`jobs.slice`), the
/// one for work other sessions wait on (`shared.slice`), the
/// account's containers' (`user.slice`) and its machines'
/// (`machine.slice`). The apps' and the session's it declares there
/// too, and the unit names them as never asked. Beside those sit the
/// manager's own `init.scope` and any slice another module or a
/// machine adds, the offloads' and the call probes' among them, each
/// asked like any other. So more groups than this may hold idle
/// cache at one ask, and four holds all the same: the groups are
/// asked most first, so those left unasked hold the least above
/// their floors, and all are weighed anew at the next ask, which a
/// give-up that stands gets. The kernel answered an ask of 256 MiB
/// in a tenth of a second on 11 December and may take a second over
/// a larger, and the plain part of the ask and the next look both
/// wait on every one.
pub(super) const AT_ONCE: usize = 4;

/// One group's ask, as the kernel took it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::revive) struct Of {
    /// The group's name under the user's service, or what every line
    /// calls the jobs slice where it is that.
    pub(in crate::revive) name: String,
    /// The bytes asked of it.
    pub(in crate::revive) bytes: u64,
    /// Whether it gave them all: the kernel doesn't say how much of
    /// an ask it met in part was given.
    pub(in crate::revive) gave: bool,
    /// Whether what it gave reads as from above its floors: the ask
    /// was sized to that, and its count of floors taken from stood
    /// across it. Where the count rose, or couldn't be read, some may
    /// have come from under one, and no line says otherwise.
    pub(in crate::revive) above: bool,
}

/// What the groups made of one ask.
pub(super) struct Each {
    /// Each group the kernel took an ask of, in the order asked.
    pub(super) asked: Vec<Of>,
    /// What befell the asking, each in a line's words, begun «and»:
    /// a group left alone, one that gave less, where the asking
    /// stopped.
    pub(super) leads: Vec<String>,
    /// Whether any group may be asked, now or once its time alone is
    /// out: where none may, that is said once.
    pub(super) askable: bool,
    /// What is left of the idle cache the jobs slice's own
    /// `memory.stat` counted as it was weighed, once what it gave as
    /// a group at this ask is taken off, where it gave any: no more
    /// of its cache is asked for by its own count at this ask.
    pub(super) left: Option<u64>,
}

impl Each {
    /// What the groups made of an ask that `asked` these of them,
    /// with the `leads` of what befell it and where it `stopped`
    /// short of the bytes by another thing than the groups' own
    /// figures, of so many groups `askable` and so many of those
    /// with `little` to ask for, and what is `left` of the jobs
    /// slice's own count.
    fn ended(
        asked: Vec<Of>,
        mut leads: Vec<String>,
        stopped: Option<String>,
        (askable, little): (usize, usize),
        left: Option<u64>,
    ) -> Each {
        match stopped {
            // The floors over the groups left nothing to ask any of
            // them for.
            Some(held) if asked.is_empty() => leads.push(nothing(&held)),
            Some(stopped) => leads.push(stopped),
            None if asked.is_empty() && little > 0 => {
                let each = if leads.is_empty() {
                    "each group's"
                } else {
                    "each other group's"
                };
                leads.push(format!(
                    "and under a mebibyte of {each} cache reads as surely idle above its floors"
                ));
            }
            None => {}
        }
        Each {
            asked,
            leads,
            askable: askable > 0,
            left,
        }
    }
}

/// What an ask's line says where the floors over the groups, in the
/// words `held`, left nothing to ask any group for.
fn nothing(held: &str) -> String {
    format!("{held}, which leaves idle cache to be asked of the jobs slice by its own count")
}

/// The kernel as an ask reaches it: what it is told through, and the
/// clock its answer is timed by.
pub(super) struct Through<'a> {
    pub(super) tell: &'a mut Tell,
    pub(super) clock: &'a mut Clock,
}

/// What a group made of an ask.
enum Took {
    /// All of it, with what to say of a floor in it taken from as it
    /// gave, where one was.
    All(Option<String>),
    /// Less than was asked, with what to say of that.
    Less(String),
    /// No ask: the group doesn't say its floors taken from by now,
    /// or is gone, or its write failed, with what to say of that
    /// failure in this ask's line, begun «and».
    None(Option<String>),
}

/// What the user's service and the groups over it leave to ask the
/// groups under it for.
struct Over {
    /// The least any of them holds above its own floors, in bytes.
    bytes: u64,
    /// What a line says of an ask it held, begun «and».
    held: String,
}

/// A group as one ask weighs it.
struct Group {
    name: String,
    path: PathBuf,
    /// What an ask of it may take, in bytes.
    figure: u64,
    /// What its own `memory.stat` counts as idle, in bytes.
    idle: u64,
}

/// The groups as one ask finds them.
struct Weighed {
    /// Each that may be asked now, the most first.
    groups: Vec<Group>,
    /// What to say of each left alone, begun «and».
    alone: Vec<String>,
}

/// What a group's count of floors taken from said across an ask of
/// it that leaves the group alone.
#[derive(Clone, Copy)]
enum Floor {
    /// It rose: a floor in the group was taken from.
    Taken,
    /// It couldn't be read after the write, the group being there
    /// still, so the one test of the floors inside it didn't pass.
    Unread,
}

/// A group left alone after an ask of it.
pub(super) struct Row {
    /// When the kernel answered.
    pub(super) then: Instant,
    /// How long from then its cache is left alone.
    pub(super) alone: Duration,
    /// What its count of floors taken from said, where it wasn't a
    /// short answer alone that left it so.
    floor: Option<Floor>,
    /// Whether the answer was short. That leaves the jobs slice's
    /// cache alone whichever way it is asked, as a group or by its
    /// own count; a floor in it taken from across an ask it met
    /// leaves it unasked as a group alone.
    pub(super) short: bool,
}

impl Row {
    /// A row begun by a short answer that came at `then`, with
    /// nothing read of a floor, after the row `before` it where the
    /// group was left alone as the ask was made, however long ago
    /// that ran out: each in a row doubles the time alone, from
    /// [`AGAIN`] up to [`ALONE`].
    pub(super) fn short(then: Instant, before: Option<&Row>) -> Row {
        Row {
            then,
            alone: before.map_or(AGAIN, |row| (row.alone * 2).min(ALONE)),
            floor: None,
            short: true,
        }
    }

    /// What a line says at `now` of the cache of the group it calls
    /// `name` being left alone since a short answer, begun «and»,
    /// where it still is.
    pub(super) fn gave_less(&self, name: &str, now: Instant) -> Option<String> {
        let since = now.saturating_duration_since(self.then);
        (since < self.alone).then(|| {
            format!(
                "and {name}'s idle cache gave less {} s ago and is left alone for {} s \
                 from then",
                since.as_secs(),
                self.alone.as_secs()
            )
        })
    }
}

/// The groups directly under the user's service, as they are asked.
pub(super) struct Groups {
    /// The user's service.
    service: PathBuf,
    /// The name of the group under it that is the jobs slice, which
    /// an ask's line calls what every line calls it: the plain part
    /// is asked of the same cgroup, and a line that had two names for
    /// it would read as of two.
    jobs: String,
    /// The groups never asked, by name.
    never: Vec<String>,
    /// Each group left alone, by name: for [`AGAIN`] after a short
    /// answer or a floor taken from, doubled by each in a row up to
    /// [`ALONE`], as the jobs slice's own cache is.
    rows: BTreeMap<String, Row>,
    /// The groups that refused a write for want of leave or of
    /// words the kernel takes, asked no more while the sorter runs:
    /// such a refusal doesn't pass.
    refused: BTreeSet<String>,
    /// What has been said once already, each by what it is of.
    told: BTreeSet<String>,
}

impl Groups {
    /// The groups under `service`, the one named `jobs` among them
    /// the jobs slice, none of them left alone yet, and those named
    /// `never` never asked.
    pub(super) fn new(service: PathBuf, jobs: String, never: &[String]) -> Groups {
        Groups {
            service,
            jobs,
            never: never.to_vec(),
            rows: BTreeMap::new(),
            refused: BTreeSet::new(),
            told: BTreeSet::new(),
        }
    }

    /// Never asks the groups named `never`.
    pub(super) fn never(&mut self, never: &[String]) {
        self.never = never.to_vec();
    }

    /// What an ask's line calls the group named `name`.
    fn called(&self, name: &str) -> String {
        if self.jobs == name {
            JOBS.to_owned()
        } else {
            name.to_owned()
        }
    }

    /// What a line says is kept from the asking, for a floor in the
    /// group named `name` taken from or unread, as it happens (`now`)
    /// or at an ask after: the group's idle cache, or, of the jobs
    /// slice, what it holds above its floors alone, since by its own
    /// count it is asked all the same.
    fn kept(&self, name: &str, now: bool) -> &'static str {
        match (self.jobs == name, now) {
            (false, true) => "leaves its idle cache alone",
            (false, false) => "its idle cache is left alone",
            (true, true) => "leaves it asked for none above its floors",
            (true, false) => "it is asked for none above its floors",
        }
    }

    /// Ends every group's row: other trouble begins none in the row
    /// of the last.
    pub(super) fn begin(&mut self) {
        self.rows.clear();
    }

    /// Adds `line` to `said` unless a line of this `kind` was said of
    /// `name` before, while this sorter ran. A line of what may
    /// clear and come back says it is said once: the journal gets no
    /// second line when it does, and none when it ends.
    fn once(&mut self, kind: &str, name: &str, line: String, said: &mut Vec<String>) {
        if self.told.insert(format!("{kind} {name}")) {
            said.push(line);
        }
    }

    /// Says once that the groups can't be listed, and `why`, where
    /// that may pass.
    pub(super) fn unlisted(&mut self, why: &io::Error, said: &mut Vec<String>) {
        self.once(
            "unlisted",
            "",
            format!(
                "The groups under the user's service can't be listed ({why}), so idle cache \
                 is asked of the jobs slice alone while that is so, which is said once."
            ),
            said,
        );
    }

    /// Says once that no group may be asked.
    pub(super) fn none(&mut self, said: &mut Vec<String>) {
        self.once(
            "none",
            "",
            "No group under the user's service may be asked for idle cache above its floors, \
             so it is asked of the jobs slice, by what its own memory.stat counts as idle."
                .to_owned(),
            said,
        );
    }

    /// Leaves the group named `name` alone from `then`, after a
    /// `short` answer or for what its count of floors taken from
    /// said, and says for how many seconds.
    fn leave(&mut self, name: &str, then: Instant, floor: Option<Floor>, short: bool) -> u64 {
        let row = Row {
            floor,
            short,
            ..Row::short(then, self.rows.get(name))
        };
        let alone = row.alone.as_secs();
        self.rows.insert(name.to_owned(), row);
        alone
    }

    /// Takes the jobs slice's `row` for the time the groups are
    /// asked, where it has one. Its cache is asked for two ways, as a
    /// group here and by its own count after, through the one file,
    /// so the two keep one row: a short answer through either leaves
    /// it alone for both, and doubles the time the other began.
    pub(super) fn lend(&mut self, row: Option<Row>) {
        if let Some(row) = row {
            self.rows.insert(self.jobs.clone(), row);
        }
    }

    /// Hands the jobs slice's row back, as the asks of the groups
    /// left it.
    pub(super) fn back(&mut self) -> Option<Row> {
        self.rows.remove(&self.jobs)
    }

    /// The least the user's service and the groups over it hold above
    /// their own floors, as they read now, with the words for an ask
    /// it held: nothing where any of them can't be read, which is
    /// said once of each. What the asks may take without reaching
    /// under a floor that can't be read isn't known, so it holds them
    /// to nothing, as a group's own unread floors do.
    fn headroom(&mut self, said: &mut Vec<String>) -> Over {
        let whose = |name: Option<String>| match name {
            None => "the user's service".to_owned(),
            Some(name) => format!("{name}, over the user's service,"),
        };
        let unread = match floors::headroom(&self.service) {
            Ok(least) => {
                return Over {
                    bytes: least.bytes,
                    held: format!(
                        "and the asking was held to what {} holds above its own floors",
                        whose(least.name)
                    ),
                };
            }
            Err(unread) => unread,
        };
        // The line of an ask names the first of them, the nearest
        // the groups.
        let first = unread.first().and_then(|(name, _)| name.clone());
        for (name, why) in unread {
            let key = name.clone().unwrap_or_default();
            self.once(
                "headroom",
                &key,
                format!(
                    "What {} holds above its own floors can't be read ({why}), so no group \
                     under it is asked for idle cache while that is so, which is said once.",
                    whose(name)
                ),
                said,
            );
        }
        Over {
            bytes: 0,
            held: format!(
                "and what {} holds above its own floors can't be read",
                whose(first)
            ),
        }
    }

    /// Weighs the groups `under` the user's service at `now`: which
    /// may be asked, and what to say of those left alone.
    fn weighed(
        &mut self,
        under: Vec<(String, PathBuf)>,
        now: Instant,
        said: &mut Vec<String>,
    ) -> Weighed {
        let mut groups = Vec::new();
        let mut alone = Vec::new();
        for (name, path) in under {
            if self.never.contains(&name) || self.refused.contains(&name) {
                continue;
            }
            // An ask this soon after the group gave less, or a floor
            // in it was taken from, would wait on the kernel for the
            // same answer.
            if let Some(row) = self.rows.get(&name) {
                let since = now.saturating_duration_since(row.then);
                if since < row.alone {
                    let (since, left) = (since.as_secs(), row.alone.as_secs());
                    let kept = self.kept(&name, false);
                    let of_jobs = self.jobs == name;
                    let name = self.called(&name);
                    // A short answer leaves the jobs slice's cache
                    // alone both ways it is asked, which its line
                    // says whatever was read of a floor besides.
                    let floor = row.floor.filter(|_| !(of_jobs && row.short));
                    alone.push(match floor {
                        None => row.gave_less(&name, now).unwrap_or_default(),
                        Some(Floor::Taken) => format!(
                            "and a floor in {name} was taken from {since} s ago and {kept} \
                             for {left} s from then"
                        ),
                        Some(Floor::Unread) => format!(
                            "and whether a floor in {name} was taken from couldn't be read \
                             {since} s ago and {kept} for {left} s from then"
                        ),
                    });
                    continue;
                }
            }
            // A group that doesn't count how often a floor in it is
            // taken from is asked for none: an ask of it couldn't
            // tell when it took from under one.
            match floors::taken(&path) {
                Ok(_) => {}
                Err(Unread::Gone) => continue,
                Err(Unread::Why(why)) => {
                    self.mute(&name, &why, said);
                    continue;
                }
            }
            match floors::weigh(&path, 0) {
                Ok(group) => {
                    if group.deeper {
                        self.once(
                            "deeper",
                            &name,
                            format!(
                                "The groups inside {name} go more than {DEEPEST} deep, so the \
                                 idle cache of those past that counts as kept by a floor and \
                                 none of it is asked for."
                            ),
                            said,
                        );
                    }
                    groups.push(Group {
                        name,
                        path,
                        figure: group.figure,
                        idle: group.idle,
                    });
                }
                Err(Unread::Gone) => {}
                Err(Unread::Why(why)) => self.unread(&name, &why, said),
            }
        }
        groups.sort_by(|one, other| {
            let by_name = || one.name.cmp(&other.name);
            other.figure.cmp(&one.figure).then_with(by_name)
        });
        Weighed { groups, alone }
    }

    /// Says once that what the group named `name` holds above its
    /// floors can't be read, and `why`.
    fn unread(&mut self, name: &str, why: &str, said: &mut Vec<String>) {
        self.once(
            "unread",
            name,
            format!(
                "The idle cache {name} holds above its floors can't be read ({why}), so none \
                 of it is asked for while that is so, which is said once."
            ),
            said,
        );
    }

    /// Says once that the group named `name` doesn't count its floor
    /// taken from, and `why`.
    fn mute(&mut self, name: &str, why: &str, said: &mut Vec<String>) {
        self.once(
            "mute",
            name,
            format!(
                "{name} doesn't say how often a floor in it is taken from ({why}), so none of \
                 its idle cache is asked for while that is so, which is said once."
            ),
            said,
        );
    }

    /// Asks the group named `name`, at `path`, for `bytes` of idle
    /// cache alone at `now`, with its count of floors taken from read
    /// straight before and straight after, and says what it made of
    /// the ask. Adds a line said once to `said`.
    fn of(
        &mut self,
        (name, path): (&str, &Path),
        bytes: u64,
        now: Instant,
        through: &mut Through,
        said: &mut Vec<String>,
    ) -> Took {
        let before = match floors::taken(path) {
            Ok(before) => before,
            Err(unread) => {
                if let Unread::Why(why) = unread {
                    self.mute(name, &why, said);
                }
                return Took::None(None);
            }
        };
        let began = (through.clock)();
        let told = (through.tell)(
            &path.join("memory.reclaim"),
            &format!("{bytes} swappiness=0"),
        );
        let took = (through.clock)().duration_since(began);
        // The kernel takes a soft floor in a group once nothing
        // unkept is left there, and answers that as an ask met, so
        // its own count is the test of the floors inside. A count
        // that can't be read by now passes no test, so it leaves the
        // group alone as a rise does, but for a group gone since,
        // which keeps no floor.
        let floor = match floors::taken(path) {
            Ok(after) if after > before => Some(Floor::Taken),
            Ok(_) | Err(Unread::Gone) => None,
            Err(Unread::Why(why)) => {
                self.mute(name, &why, said);
                Some(Floor::Unread)
            }
        };
        let called = self.called(name);
        // What this ask's own line says of a write that failed, so it
        // never reads as if the group had held too little to ask
        // for: the line said once is long gone by a later ask.
        let failed = |error: &io::Error| {
            let size = mib(bytes);
            Took::None(Some(format!(
                "and {called} took no ask for {size} MiB of idle cache ({error})"
            )))
        };
        match (told, floor) {
            (Ok(()), Some(floor)) => {
                let alone = self.leave(name, now + took, Some(floor), false);
                let kept = self.kept(name, true);
                let name = called;
                let what = match floor {
                    Floor::Taken => format!("a floor in {name} was taken from as it gave"),
                    Floor::Unread => {
                        format!("whether a floor in {name} was taken from as it gave can't be read")
                    }
                };
                Took::All(Some(format!("and {what}, which {kept} for {alone} s")))
            }
            (Ok(()), None) => {
                // An ask the group meets ends its row.
                self.rows.remove(name);
                Took::All(None)
            }
            // The kernel's answer to an ask it met in part: what could
            // be taken is given, and how much it doesn't say, so it
            // takes nothing off what is still wanted.
            (Err(error), floor) if error.kind() == io::ErrorKind::WouldBlock => {
                // From the answer, not the look that asked, so a slow
                // answer takes nothing off the time it buys.
                self.leave(name, now + took, floor, true);
                Took::Less(format!(
                    "and {called} gave back less than {} MiB of idle cache in {:.1} s{}",
                    mib(bytes),
                    took.as_secs_f64(),
                    match floor {
                        None => "",
                        Some(Floor::Taken) => ", a floor in it taken from",
                        Some(Floor::Unread) => ", whether from under a floor in it unread",
                    }
                ))
            }
            // The group ended between being weighed and being asked,
            // as work does all the time: no ask is counted and
            // nothing said, and a group of its name is looked at
            // again at the next ask.
            (Err(error), _) if floors::gone(&error) => Took::None(None),
            // The kernel took no ask, so none is counted, and the
            // group is asked no more: a group's leave to be written
            // and the kernel's words don't change under a running
            // sorter.
            (Err(error), _) if floors::lasting(&error) => {
                self.once(
                    "refused",
                    name,
                    format!(
                        "{name} took no ask for {} MiB of idle cache ({error}), so it is asked \
                         for none until the sorter starts again.",
                        mib(bytes)
                    ),
                    said,
                );
                self.refused.insert(name.to_owned());
                failed(&error)
            }
            // Anything else may pass, files open at once or memory
            // for the write among them, so it is this ask's failure
            // alone.
            (Err(error), _) => {
                self.once(
                    "failed",
                    name,
                    format!(
                        "{name} took no ask for {} MiB of idle cache ({error}), which is said \
                         once: it is asked again at the next ask.",
                        mib(bytes)
                    ),
                    said,
                );
                failed(&error)
            }
        }
    }

    /// Asks the groups for `bytes` of idle cache alone at `now`,
    /// `through` the kernel: the group with the most above the floors
    /// first, each for no more than its figure, than is still wanted,
    /// than it holds above its own floors as its write is made, or
    /// than the user's service and the groups over it hold above
    /// theirs then; until the bytes are met, no group has a mebibyte
    /// left, or [`AT_ONCE`] have been asked. A group whose answer is
    /// short, or across whose ask a floor in it is taken from, is
    /// left alone as the jobs slice's own cache is, and the next is
    /// asked; one that refuses the write for good is asked no more,
    /// and one whose write fails any other way is asked again at the
    /// next ask. Where the floors over the groups leave under a
    /// mebibyte as the ask begins, they hold every ask of a group to
    /// nothing whatever the groups hold, so none is looked at, and
    /// the answer says so alone. Adds each line said once to `said`.
    /// Or why the groups can't be listed.
    pub(super) fn ask(
        &mut self,
        bytes: u64,
        now: Instant,
        mut through: Through,
        said: &mut Vec<String>,
    ) -> io::Result<Each> {
        let under = floors::under(&self.service)?;
        let over = self.headroom(said);
        if mib(over.bytes) == 0 {
            let leads = vec![nothing(&over.held)];
            return Ok(Each {
                asked: Vec::new(),
                leads,
                askable: true,
                left: None,
            });
        }
        let Weighed { groups, alone } = self.weighed(under, now, said);
        // How many groups may be asked, now or once left alone no
        // more, and how many are left unasked for want of a mebibyte.
        let mut askable = groups.len() + alone.len();
        let mut little = groups.len();
        let mut leads = alone;
        let mut asked: Vec<Of> = Vec::new();
        let mut given = 0u64;
        let mut left = None;
        // Where the asking was held short of the bytes by another
        // thing than the groups' own figures.
        let mut stopped = None;
        for group in groups {
            let Group { name, path, .. } = group;
            let wanted = bytes.saturating_sub(given);
            // The groups are in order of figure, so none after one
            // with under a mebibyte has more.
            if mib(wanted) == 0 || mib(group.figure) == 0 {
                break;
            }
            if asked.len() == AT_ONCE {
                stopped = Some(format!(
                    "and no more than {AT_ONCE} groups are asked at one ask"
                ));
                break;
            }
            // The group's figure is as old as the walk and each write
            // since, and an ask of it doesn't see its own floors, so
            // what it holds above them is read anew straight before
            // its write. What the floors inside it keep stays as it
            // was weighed: the count read around the write is the
            // test of those.
            let spare = match floors::spare(&path) {
                Ok(spare) => spare,
                Err(unread) => {
                    if let Unread::Why(why) = unread {
                        self.unread(&name, &why, said);
                    }
                    askable -= 1;
                    little -= 1;
                    continue;
                }
            };
            let most = wanted.min(group.figure).min(spare);
            // Its holding fell to its floor since: the next may have
            // more, the order being that of the walk.
            if mib(most) == 0 {
                continue;
            }
            // Read anew before each write, so what a group out of the
            // asking would have given is no part of what the next may.
            let over = self.headroom(said);
            let (ask, held) = if over.bytes < most {
                (over.bytes, Some(over.held))
            } else {
                (most, None)
            };
            if mib(ask) == 0 {
                stopped = held;
                break;
            }
            let mut above = true;
            let gave = match self.of((&name, &path), ask, now, &mut through, said) {
                Took::All(lead) => {
                    above = lead.is_none();
                    leads.extend(lead);
                    given = given.saturating_add(ask);
                    if self.jobs == name {
                        left = Some(group.idle.saturating_sub(ask));
                    }
                    true
                }
                Took::Less(lead) => {
                    leads.push(lead);
                    false
                }
                Took::None(lead) => {
                    leads.extend(lead);
                    askable -= 1;
                    little -= 1;
                    continue;
                }
            };
            // Said only of an ask the kernel took: one it took none
            // of was held to nothing.
            if held.is_some() {
                stopped = held;
            }
            asked.push(Of {
                name: self.called(&name),
                bytes: ask,
                gave,
                above,
            });
        }
        let counts = (askable, little);
        Ok(Each::ended(asked, leads, stopped, counts, left))
    }
}
