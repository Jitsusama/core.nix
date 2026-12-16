//! The reviver's ask for idle cache alone as it is made of the groups
//! directly under the user's service, each through its own
//! `memory.reclaim` and for no more than it holds above the floors:
//! which group is asked for how much, in what order, and what takes
//! one out of the asking. `src/revive.rs` says why;
//! `src/revive/floors.rs` reads the figures, `src/revive/rows.rs`
//! keeps a group's time alone, `src/revive/once.rs` words what is
//! said of each once, and `src/revive/out.rs` what each ask's line
//! says of a group it left out.

use super::asked::JOBS;
use super::asks::{Clock, Tell};
use super::floors::{self, Unread, WIDEST};
use super::mib;
use super::once::Once;
use super::out::{Left, REFUSED, UNREAD, cut_short, nothing};
use super::rows::{Floor, Row};
use crate::lists::Lists;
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
/// cache at one ask, and four holds all the same. Every group the
/// walk reaches is weighed at each ask, and they are asked the most
/// first, so the ones left unasked hold the least above their
/// floors, and a group that gives less than it was asked for, or
/// none, is followed by the next at that same ask. All are weighed
/// anew at the next ask, which a give-up that stands gets. The
/// kernel answered an ask of 256 MiB in a tenth of a second on 11
/// December and may take a second over a larger, and the plain part
/// of the ask and the next look both wait on every one.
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
    /// Whether any group may be asked, now or once what keeps it
    /// from the asking passes: its time alone, a walk cut short in
    /// it, files that can't be read, a write that failed in a way
    /// that may pass. Where none may, each group there is being
    /// kept from it by what lasts, that is said once, and for as
    /// long as the sorter runs: a group never asked, one that
    /// refused a write for good, and one that counts no floors
    /// taken from.
    pub(super) askable: bool,
    /// What is left of the idle cache the jobs slice's own
    /// `memory.stat` counted as it was weighed, once what it gave as
    /// a group at this ask is taken off, where it gave any: no more
    /// of its cache is asked for by its own count at this ask.
    pub(super) left: Option<u64>,
    /// How long the look at the groups took, from the moment the ask
    /// began to the first write, or to its end where it made none.
    pub(super) looked: Duration,
}

impl Each {
    /// What the groups made of an ask that `asked` these of them,
    /// with the `leads` of what befell it and where it `stopped`
    /// short of the bytes by another thing than the groups' own
    /// figures, of so many groups `askable` and so many of those
    /// with `little` to ask for, what is `left` of the jobs slice's
    /// own count, and how long the groups were `looked` at.
    fn ended(
        asked: Vec<Of>,
        mut leads: Vec<String>,
        stopped: Option<String>,
        (askable, little): (usize, usize),
        (left, looked): (Option<u64>, Duration),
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
            looked,
        }
    }

    /// What an ask made of the groups that looked at none of them,
    /// which its line says with `lead`, having `looked` so long.
    fn unasked(lead: String, looked: Duration) -> Each {
        Each {
            asked: Vec::new(),
            leads: vec![lead],
            askable: true,
            left: None,
            looked,
        }
    }
}

/// The kernel as an ask reaches it: what it is told through, the
/// clock its answer is timed by, and when the ask began by that
/// clock.
pub(super) struct Through<'a> {
    pub(super) tell: &'a mut Tell,
    pub(super) clock: &'a mut Clock,
    pub(super) began: Instant,
}

impl Through<'_> {
    /// How long ago the ask began.
    fn since(&mut self) -> Duration {
        (self.clock)().saturating_duration_since(self.began)
    }
}

/// What a group made of an ask.
enum Took {
    /// All of it, with what to say of a floor in it taken from as it
    /// gave, where one was.
    All(Option<String>),
    /// Less than was asked, with what to say of that.
    Less(String),
    /// No ask: the group doesn't say its floors taken from by now,
    /// or is gone, or its write failed, with what to say in this
    /// ask's line of all but a group gone, begun «and».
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
    /// Each the walk read no further into than its share of
    /// [`WIDEST`], by what a line calls it, in the order of their
    /// names: asked for none at this ask.
    cut: Vec<String>,
    /// Those passed over unread for having refused a write for good.
    refused: Left,
    /// Those not weighed for files that can't be read.
    unread: Left,
    /// How many of those may be asked once their files read: each
    /// but one that counts no floors taken from.
    later: usize,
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
    /// The lists the kernel ranks pages by, which say what a group
    /// counts of idle cache: the generations until it is told other.
    lists: Lists,
    /// Each group left alone, by name: for `AGAIN` after a short
    /// answer or a floor taken from, doubled by each in a row up to
    /// `ALONE`, as the jobs slice's own cache is. Of the jobs slice
    /// this holds the row a floor in it began, which leaves it
    /// unasked as a group alone.
    rows: BTreeMap<String, Row>,
    /// The jobs slice's row of short answers, for the time the
    /// groups are asked: its cache is asked for two ways through the
    /// one file, as a group here and by its own count after, and a
    /// short answer through either leaves it alone for both.
    lent: Option<Row>,
    /// The groups that refused a write for want of leave or of
    /// words the kernel takes, asked no more while the sorter runs:
    /// such a refusal doesn't pass.
    refused: BTreeSet<String>,
    /// What has been said once of them already.
    pub(super) once: Once,
}

impl Groups {
    /// The groups under `service`, the one named `jobs` among them
    /// the jobs slice, none of them left alone yet, and those named
    /// `never` never asked.
    pub(super) fn new(service: PathBuf, jobs: String, never: &[String]) -> Groups {
        Groups {
            service,
            once: Once::new(&jobs),
            jobs,
            never: never.to_vec(),
            lists: Lists::Generations,
            rows: BTreeMap::new(),
            lent: None,
            refused: BTreeSet::new(),
        }
    }

    /// Never asks the groups named `never`.
    pub(super) fn never(&mut self, never: &[String]) {
        self.never = never.to_vec();
    }

    /// Counts each group's idle cache as a kernel that ranks pages by
    /// `lists` does.
    pub(super) fn counting(&mut self, lists: Lists) {
        self.lists = lists;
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

    /// Leaves the group named `name` alone from `then`, after a
    /// `short` answer or for what its count of floors taken from
    /// said, and says for how many seconds.
    fn leave(&mut self, name: &str, then: Instant, floor: Option<Floor>, short: bool) -> u64 {
        // The jobs slice's short answers keep the row its own count
        // reads, apart from the one a floor in it began.
        let of_jobs = short && self.jobs == name;
        let before = if of_jobs {
            self.lent.as_ref()
        } else {
            self.rows.get(name)
        };
        let row = if short {
            Row {
                floor,
                ..Row::short(then, before)
            }
        } else {
            // A floor taken from doubles the time alone whatever
            // began the row before.
            let alone = Row::after(before);
            Row {
                then,
                alone,
                floor,
                short,
            }
        };
        let alone = row.alone.as_secs();
        if of_jobs {
            self.lent = Some(row);
        } else {
            self.rows.insert(name.to_owned(), row);
        }
        alone
    }

    /// Takes the jobs slice's `row` of short answers for the time
    /// the groups are asked, where it has one. Its cache is asked
    /// for two ways, as a group here and by its own count after,
    /// through the one file, so the two keep one such row: a short
    /// answer through either leaves it alone for both, and doubles
    /// the time the other began.
    pub(super) fn lend(&mut self, row: Option<Row>) {
        self.lent = row;
    }

    /// Hands that row back, as the asks of the groups left it.
    pub(super) fn back(&mut self) -> Option<Row> {
        self.lent.take()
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
            self.once.over(&key, &whose(name), &why, said);
        }
        Over {
            bytes: 0,
            held: format!(
                "and what {} holds above its own floors can't be read",
                whose(first)
            ),
        }
    }

    /// Weighs the groups `under` the user's service at `now`, whose
    /// walk may weigh so many groups inside them as are in the `pot`:
    /// which may be asked, the most first, and what to say of those
    /// left alone. Each group's own files are read first, in the
    /// order of their names, and then each is walked inside with
    /// half of what is then left in the pot, what it doesn't spend
    /// staying there for those after it, so no one group spends it
    /// all. Every group is read, whatever those before it hold: a
    /// group that covers the ask may give none of it, and the next
    /// is asked then.
    fn weighed(
        &mut self,
        under: Vec<(String, PathBuf)>,
        mut pot: usize,
        now: Instant,
        said: &mut Vec<String>,
    ) -> Weighed {
        let mut alone = Vec::new();
        let mut read = Vec::new();
        let (mut refused, mut unread) = (Left::default(), Left::default());
        let mut later = 0;
        for (name, path) in under {
            if self.never.contains(&name) {
                continue;
            }
            // Asked for none, which this ask's line says of it as
            // the line said once did: that one is long gone.
            let of_jobs = self.jobs == name;
            if self.refused.contains(&name) {
                refused.add(&name, of_jobs);
                continue;
            }
            // An ask this soon after the group gave less, or a floor
            // in it was taken from, would wait on the kernel for the
            // same answer. Of the jobs slice, its short answers' row
            // first: that leaves its cache alone both ways.
            let short = self.lent.as_ref().filter(|_| of_jobs);
            let alone_still = |row: &&Row| now.saturating_duration_since(row.then) < row.alone;
            let mut rows = short.into_iter().chain(self.rows.get(&name));
            if let Some(row) = rows.find(alone_still) {
                let since = now.saturating_duration_since(row.then).as_secs();
                let left = row.alone.as_secs();
                let kept = self.kept(&name, false);
                let name = self.called(&name);
                // A short answer leaves the jobs slice's cache alone
                // both ways it is asked, which its line says
                // whatever was read of a floor besides.
                let floor = row.floor.filter(|_| !(of_jobs && row.short));
                alone.push(match floor {
                    None => row.gave_less(&name, now).unwrap_or_default(),
                    Some(Floor::Taken) => format!(
                        "and a floor in {name} was taken from {since} s ago and {kept} for \
                         {left} s from then"
                    ),
                    Some(Floor::Unread) => format!(
                        "and whether a floor in {name} was taken from couldn't be read \
                         {since} s ago and {kept} for {left} s from then"
                    ),
                });
                continue;
            }
            // A group that doesn't count how often a floor in it is
            // taken from is asked for none: an ask of it couldn't
            // tell when it took from under one.
            match floors::taken(&path) {
                Ok(_) => {}
                Err(Unread::Gone) => continue,
                Err(Unread::Why(why)) => {
                    self.once.mute(&name, &why, said);
                    unread.add(&name, of_jobs);
                    continue;
                }
            }
            match floors::own(&path, self.lists) {
                Ok(own) => read.push((name, path, own)),
                Err(Unread::Gone) => {}
                Err(Unread::Why(why)) => {
                    self.once.unread(&name, &why, said);
                    unread.add(&name, of_jobs);
                    later += 1;
                }
            }
        }
        let mut groups = Vec::new();
        let mut cut = Vec::new();
        for (name, path, own) in read {
            let share = pot / 2;
            let mut still = share;
            let weighed = floors::weigh(&path, own, 0, &mut still);
            pot -= share - still;
            match weighed {
                Ok(group) if group.past => {
                    self.once.wider(&name, said);
                    cut.push(self.called(&name));
                }
                Ok(group) => {
                    if group.deeper {
                        self.once.deeper(&name, said);
                    }
                    groups.push(Group {
                        name,
                        path,
                        figure: group.figure,
                        idle: group.idle,
                    });
                }
                Err(Unread::Gone) => {}
                Err(Unread::Why(why)) => {
                    self.once.unread(&name, &why, said);
                    unread.add(&name, self.jobs == name);
                    later += 1;
                }
            }
        }
        groups.sort_by(|one, other| {
            let by_name = || one.name.cmp(&other.name);
            other.figure.cmp(&one.figure).then_with(by_name)
        });
        Weighed {
            groups,
            alone,
            cut,
            refused,
            unread,
            later,
        }
    }

    /// What an ask's line says of the group named `name`, whose
    /// files can't be read by its own write, begun «and».
    fn unread(&self, name: &str) -> Option<String> {
        let mut left = Left::default();
        left.add(name, self.jobs == name);
        left.leads(UNREAD).pop()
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
            Err(Unread::Gone) => return Took::None(None),
            Err(Unread::Why(why)) => {
                self.once.mute(name, &why, said);
                return Took::None(self.unread(name));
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
                self.once.mute(name, &why, said);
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
                // An ask the group meets ends its row: of the jobs
                // slice, the one a floor in it began. Its row of
                // short answers is ended by whoever asks it by its
                // own count next, which is for all it counts as
                // idle, where this ask may have been for what the
                // floors left, often little and met: at an ask met
                // by that count, or where this one left nothing to
                // ask by it. Ended here whatever follows, each
                // short answer by its own count would be the first
                // of a row, and a give-up that lasts would wait on
                // the kernel for it at every ask.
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
                self.once.refused(name, mib(bytes), &error, said);
                self.refused.insert(name.to_owned());
                failed(&error)
            }
            // Anything else may pass, files open at once or memory
            // for the write among them, so it is this ask's failure
            // alone.
            (Err(error), _) => {
                self.once.failed(name, mib(bytes), &error, said);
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
    /// the answer says so alone; as it does where more folders sit
    /// right under the user's service than the walk may look at.
    /// Adds each line said once to `said`. Or why the groups can't
    /// be listed.
    pub(super) fn ask(
        &mut self,
        bytes: u64,
        now: Instant,
        mut through: Through,
        said: &mut Vec<String>,
    ) -> io::Result<Each> {
        let mut pot = WIDEST;
        let Some(under) = floors::under(&self.service, &mut pot)? else {
            self.once.crowded(said);
            let lead = nothing(&format!(
                "and more folders sit right under the user's service than the {WIDEST} one \
                 ask's look reads"
            ));
            return Ok(Each::unasked(lead, through.since()));
        };
        let over = self.headroom(said);
        if mib(over.bytes) == 0 {
            return Ok(Each::unasked(nothing(&over.held), through.since()));
        }
        let weighed = self.weighed(under, pot, now, said);
        let looked = through.since();
        let (groups, cut) = (weighed.groups, weighed.cut);
        // How many groups may be asked, now or once left alone no
        // more, read to their end or read at all, and how many of
        // those read are left unasked for want of a mebibyte.
        let mut askable = groups.len() + weighed.alone.len() + cut.len() + weighed.later;
        let mut little = groups.len();
        let mut leads = weighed.alone;
        if !cut.is_empty() {
            leads.push(cut_short(&cut));
        }
        // Each group left out unweighed is named too, so the line
        // says how little the others hold of those it read alone.
        leads.extend(weighed.refused.leads(REFUSED));
        leads.extend(weighed.unread.leads(UNREAD));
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
                        self.once.unread(&name, &why, said);
                        leads.extend(self.unread(&name));
                    }
                    little -= 1;
                    continue;
                }
            };
            let most = wanted.min(group.figure).min(spare);
            // Its holding fell to its floor since: the next may have
            // more, the order being that of the walk's figures.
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
                // Only a refusal for good takes the group out of
                // those that may be asked: one gone, unread by now
                // or failed for a while is asked at the next ask.
                Took::None(lead) => {
                    leads.extend(lead);
                    askable -= usize::from(self.refused.contains(&name));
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
        Ok(Each::ended(asked, leads, stopped, counts, (left, looked)))
    }
}
