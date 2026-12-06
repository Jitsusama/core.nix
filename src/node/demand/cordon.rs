//! The cordon file `--cordon` names: the one machine a packer would
//! empty, which new work goes to only where no other machine takes it.
//! It is the packer's own file and never the person's taints file
//! (`taints.rs`), which it doesn't read, write or change.
//!
//! Every bound on what the file gives is kept here, whatever wrote it,
//! and the node only holds the file's name and hands this the machines
//! it heard and its own machine's name ([`Cordon::over`]). Its taint
//! only prefers not, so work that only the machine
//! fits still goes there, and none is made in its place. The node's
//! own machine is never given it. A file naming
//! more than one machine gives nothing, as does one naming what could
//! be no machine's name. One that says it was written
//! more than [`STANDS_FOR`] ago, or more than [`AHEAD_BY_MOST`] past
//! now, gives nothing, so a packer that stopped leaves no machine
//! cordoned. One of another `v`, longer than [`MOST_BYTES`], no plain
//! file, another user's, or one its group or anyone may write gives
//! nothing. And a machine that said nothing of itself is passed over,
//! never held out of reach as the taints file holds it. A file
//! refused, gone or unread fails toward work going on as before:
//! nothing is held between reads but what the journal was last told,
//! since a cordon lost for one placement costs one start on a machine
//! that still takes work. Why a file gives nothing is said in this
//! module's own words, with none of the file's, and where the machine
//! it names is given nothing, the journal says that too.
//!
//! Long because its tests, two thirds of it, walk each bound kept on
//! the file and each line said of it, beside the code that keeps them.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use crate::declared::{Effect, Taint};
use crate::facts;
use crate::link::discovery;
use crate::placement::CORDONED;

/// How long ago a cordon file may say it was written and still stand.
pub const STANDS_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// How far past now a cordon file may say it was written and still
/// stand: its writer and the node read one clock, so only a clock set
/// back between the writing and the read puts it ahead, or a node
/// that stalled between taking its moment and reading the file.
pub const AHEAD_BY_MOST: jiff::SignedDuration = jiff::SignedDuration::from_secs(30);

/// The most bytes a machine's name holds in a cordon file.
const MOST_NAME_BYTES: usize = 64;

/// Whether `name` could be a machine's: letters, digits, dashes, dots
/// and underscores, up to [`MOST_NAME_BYTES`] of them. The name is
/// the one word of the file's the journal says, so nothing else a
/// file's writer might put there is ever said. A packer's pass asks
/// it too, so it writes no file this would turn away.
#[must_use]
pub fn names_a_machine(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_NAME_BYTES
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// The most bytes a cordon file holds: one naming a machine is a line.
const MOST_BYTES: u64 = 4096;

/// The version a cordon file says its shape is of, read before the
/// rest so one of another shape is told from one that is broken.
#[derive(Deserialize)]
struct Shape {
    v: u32,
}

/// What a cordon file of `v` 1 says: the moment it was written, and
/// the machines it names. What else it holds is passed over.
#[derive(Deserialize)]
struct Said {
    at: jiff::Timestamp,
    cordoned: Vec<String>,
}

/// The machine the cordon file names now, if it names one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cordoned(Option<String>);

impl Cordoned {
    /// Gives `machine` the cordon's taint beside its own where the file
    /// names it, unless it carries one by that key already, which is
    /// its own word and stands. One that said nothing of itself is
    /// passed over, as a taint rides on what a machine says and a
    /// cordon keeps no machine from work.
    pub fn give(&self, machine: &mut facts::Machine) {
        if self.0.as_deref() != Some(machine.name.as_str()) {
            return;
        }
        let Some(declared) = machine.declared.as_mut() else {
            return;
        };
        if !declared.taints.iter().any(|taint| taint.key == CORDONED) {
            declared.taints.push(Taint {
                key: CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why: "the cordon file names it".to_owned(),
            });
        }
    }
}

/// What `said`, a cordon file's text, names as of `now`.
///
/// # Errors
///
/// Why it names nothing, in words that hold none of the file's, each
/// one of a closed few so a file changing only in what it holds is one
/// reason said once: it doesn't read as a cordon, is of another `v`,
/// says it was written more than [`STANDS_FOR`] before `now` or more
/// than [`AHEAD_BY_MOST`] past it, names more than one machine, or
/// names what could be no machine's name.
fn cordon_said(said: &str, now: jiff::Timestamp) -> Result<Cordoned, String> {
    // Neither what stood there nor where: both are the file's.
    let unread = |_: serde_json::Error| "doesn't read as a cordon".to_owned();
    let shape: Shape = serde_json::from_str(said).map_err(unread)?;
    if shape.v != 1 {
        return Err("is of a `v` this node doesn't read".to_owned());
    }
    let said: Said = serde_json::from_str(said).map_err(unread)?;
    let age = now.duration_since(said.at);
    if age > STANDS_FOR {
        return Err("says it was written more than five minutes ago".to_owned());
    }
    if age < -AHEAD_BY_MOST {
        return Err("says it was written more than 30 seconds past now".to_owned());
    }
    match said.cordoned.as_slice() {
        [] => Ok(Cordoned(None)),
        [one] if names_a_machine(one) => Ok(Cordoned(Some(one.clone()))),
        [_] => Err("names what is no machine's name".to_owned()),
        _ => Err("names more than one machine, where a cordon holds one".to_owned()),
    }
}

/// What the cordon file at `file` names as of `now`, read as the user
/// `me`: refused as the taints file is, where it isn't a plain file, a
/// user other than `me` or root owns it, or its group or anyone may
/// write it, and unread where it holds more than [`MOST_BYTES`].
///
/// # Errors
///
/// Why it names nothing: it isn't there, is refused or can't be read,
/// or says nothing a cordon may ([`cordon_said`]).
fn taken(file: &Path, now: jiff::Timestamp, me: u32) -> Result<Cordoned, String> {
    // A link pointing nowhere is no file gone, so it is read, and
    // refused as one that can't be.
    let gone = matches!(
        std::fs::symlink_metadata(file),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    );
    if gone {
        return Err("isn't there".to_owned());
    }
    let said =
        discovery::read_as(file, MOST_BYTES, me).map_err(|why| format!("can't be read: {why}"))?;
    cordon_said(&said, now)
}

/// Where the machine a cordon file names stands among those the node
/// weighs.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Landing {
    /// Heard saying something of itself, so it is given the taint.
    #[default]
    Lands,
    /// The node's own machine, which it never cordons.
    Own,
    /// No machine heard goes by the name.
    Unheard,
    /// Heard, but it said nothing of itself for a taint to ride on.
    Silent,
}

/// What the journal was last told of the cordon file.
#[derive(Default, PartialEq, Eq)]
struct Told {
    /// Why its last read gave nothing, where one did.
    unread: Option<String>,
    /// The machine its last read named, where it named one.
    named: Option<String>,
    /// Where that machine last stood among those weighed: as given the
    /// taint, till a weighing finds otherwise.
    landing: Landing,
}

impl Told {
    /// Says in the node's journal what a read of `file` found, where
    /// `before` was what it was last told: why it cordons none, the
    /// machine it names, or that it names none now. A file read from
    /// the first that names none is nothing to say, so this is called
    /// only where the two differ.
    fn say(&self, file: &Path, before: &Self) {
        let file = file.display();
        let again = if before.unread.is_some() {
            "is read again and "
        } else {
            ""
        };
        match (&self.unread, &self.named) {
            (Some(why), _) => said!("the cordon file {file} {why}, so it cordons no machine"),
            (None, Some(named)) => said!(
                "the cordon file {file} {again}names {named}, to be given new work only \
                 where no other machine takes it"
            ),
            (None, None) if before.unread.is_some() => {
                said!("the cordon file {file} is read again and names no machine");
            }
            (None, None) => {
                said!("the cordon file {file} names no machine now, so none is cordoned");
            }
        }
    }
}

/// The file `--cordon` names, if any, and what the journal was last
/// told of it.
pub(super) struct Cordon {
    file: Option<PathBuf>,
    told: Mutex<Told>,
}

impl Cordon {
    /// What is held of `file`, before any read of it.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self {
            file,
            told: Mutex::default(),
        }
    }

    /// The machine the file names as of `now` ([`taken`]), read at each
    /// ask as this process's user; none where no file is given. One
    /// refused, gone, unread or naming nothing by its bounds cordons no
    /// machine, and nothing a read before gave is held. Each change in
    /// why it gives nothing, and in the machine it names, is said in
    /// the node's journal once.
    pub(super) fn read(&self, now: jiff::Timestamp) -> Cordoned {
        self.read_as(now, rustix::process::getuid().as_raw())
    }

    /// As [`Self::read`], read as the user `me`.
    fn read_as(&self, now: jiff::Timestamp, me: u32) -> Cordoned {
        let Some(file) = &self.file else {
            return Cordoned::default();
        };
        // Read under the lock, so what the journal is told follows the
        // reads in the order they were made. A panic while holding it
        // leaves what was last told, so carrying on with it is sound.
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let (cordoned, unread) = match taken(file, now, me) {
            Ok(cordoned) => (cordoned, None),
            Err(why) => (Cordoned::default(), Some(why)),
        };
        // Where the machine stood is kept while the file names the same
        // one, so a read changes nothing a weighing said.
        let landing = if told.named == cordoned.0 {
            told.landing
        } else {
            Landing::Lands
        };
        let found = Told {
            unread,
            named: cordoned.0.clone(),
            landing,
        };
        if *told != found {
            found.say(file, &told);
            *told = found;
        }
        cordoned
    }

    /// Gives the machine the file names as of `now` ([`Self::read`]) the
    /// cordon's taint among `machines`, those the node weighs, where
    /// `own` is the node's own machine's name. That one is never given
    /// it, in `machines` or not: a start asked of a cordoned machine's
    /// own node is that node's to place, and still lands there. Where
    /// the machine named is given nothing, as the node's own, as one no
    /// machine heard goes by, or as one that said nothing of itself,
    /// the journal says so once, and once more if it is cordoned after
    /// all, so a line naming a machine never stands for a cordon that
    /// didn't take.
    pub(super) fn over(&self, now: jiff::Timestamp, own: &str, machines: &mut [facts::Machine]) {
        let cordoned = self.read(now);
        let Some(named) = cordoned.0.as_deref() else {
            return;
        };
        let landing = if named == own {
            Landing::Own
        } else {
            let mut landing = Landing::Unheard;
            for one in machines.iter_mut().filter(|one| one.name == named) {
                if one.declared.is_some() {
                    cordoned.give(one);
                    landing = Landing::Lands;
                } else if landing == Landing::Unheard {
                    landing = Landing::Silent;
                }
            }
            landing
        };
        self.landed(named, landing);
    }

    /// Says in the node's journal where the machine `named` stands now,
    /// if that changed since it was last said and the file still names
    /// it.
    fn landed(&self, named: &str, landing: Landing) {
        let Some(file) = &self.file else {
            return;
        };
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        if told.named.as_deref() != Some(named) || told.landing == landing {
            return;
        }
        told.landing = landing;
        let file = file.display();
        match landing {
            Landing::Lands => said!("the cordon file {file} names {named}, which is cordoned now"),
            Landing::Own => said!(
                "the cordon file {file} names {named}, this node's own machine, which it \
                 never cordons, so work asked here still lands here"
            ),
            Landing::Unheard => said!(
                "the cordon file {file} names {named}, and no machine heard here goes by \
                 that name, so none is cordoned"
            ),
            Landing::Silent => said!(
                "the cordon file {file} names {named}, which has said nothing of itself \
                 here, so it isn't cordoned"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

    use serde_json::json;

    use super::super::{Demand, Given, said_nothing, taint, taints_said};
    use super::*;
    use crate::declared::{Effect, Taint};
    use crate::placement::CORDONED;

    /// The moment the tests take as now, so none hangs on the clock.
    fn pinned_now() -> jiff::Timestamp {
        jiff::Timestamp::from_second(1_800_000_000).expect("a time")
    }

    fn heard(name: &str) -> facts::Machine {
        facts::Machine {
            state: facts::Readiness::Ready,
            ..facts::measure(name, &facts::Sources::nowhere())
        }
    }

    /// `name`, heard saying something of itself, if only that it
    /// declares nothing in particular.
    fn declaring(name: &str) -> facts::Machine {
        facts::Machine {
            declared: Some(said_nothing()),
            ..heard(name)
        }
    }

    /// Writes `said` to `file` whole, with no write bit but its
    /// owner's.
    fn holding(file: &Path, said: &str) {
        std::fs::write(file, said).expect("written");
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).expect("set");
    }

    /// Writes `file` whole as a packer does, saying it was written `at`
    /// and naming `machines`, with no write bit but its owner's.
    fn written(file: &Path, at: jiff::Timestamp, machines: &[&str]) {
        let said = json!({"v": 1, "at": at.to_string(), "cordoned": machines});
        holding(file, &said.to_string());
    }

    /// The taints `machine` carries by the cordon's key.
    fn cordons(machine: &facts::Machine) -> Vec<Taint> {
        let taints = machine.declared.iter().flat_map(|said| said.taints.iter());
        taints
            .filter(|taint| taint.key == CORDONED)
            .cloned()
            .collect()
    }

    /// Whether `cordon`, read at `now`, gives a machine named `name`
    /// that says something of itself its taint.
    fn cordoned(cordon: &Cordon, now: jiff::Timestamp, name: &str) -> bool {
        let mut machine = declaring(name);
        cordon.read(now).give(&mut machine);
        !cordons(&machine).is_empty()
    }

    /// Each line said on this thread of a cordon file.
    fn said_of_it() -> Vec<String> {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains("the cordon file"))
            .collect()
    }

    /// How many lines said on this thread of a cordon file hold `words`.
    fn said_times(words: &str) -> usize {
        let said = said_of_it();
        said.iter().filter(|line| line.contains(words)).count()
    }

    // The file is read here as a packer's pass makes and keeps it
    // (`balance::Cordon::of` and `lifting`, kept by `keep`), nothing
    // of it written by hand: the machine it names is cordoned for as
    // long as the node lets a cordon stand, and the file a pass keeps
    // as that cordon lifts is read as naming none. What a pass decides
    // to name is the packer's own tests'. The moment is one off every
    // whole second, minute and hour, as a pass's own is, so a file
    // that said its time any coarser would lapse before the last
    // moment read here.
    #[test]
    fn the_file_a_packers_pass_keeps_cordons_the_machine_it_names() {
        use crate::balance::Cordon as Packers;
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("cordon.json");
        let now = pinned_now() + jiff::SignedDuration::new(1_043, 456_789_012);
        let cordon = Cordon::at(Some(file.clone()));
        Packers::of("skiff", now).keep(&file).expect("kept");
        assert!(
            cordoned(&cordon, now, "skiff"),
            "the machine a packer's file names isn't cordoned: {:?}",
            said_of_it()
        );
        assert!(
            !cordoned(&cordon, now, "tern"),
            "a machine it doesn't name is"
        );
        // The longest name a pass keeps a file for is one read here.
        let longest = "s".repeat(MOST_NAME_BYTES);
        Packers::of(&longest, now).keep(&file).expect("kept");
        assert!(
            cordoned(&cordon, now, &longest),
            "the longest name a packer's file may say isn't cordoned: {:?}",
            said_of_it()
        );
        Packers::of("skiff", now).keep(&file).expect("kept");
        let last = now + STANDS_FOR;
        assert!(
            cordoned(&cordon, last, "skiff"),
            "a packer's file doesn't stand as long as a cordon may: {:?}",
            said_of_it()
        );
        Packers::lifting(Some("skiff"), last)
            .keep(&file)
            .expect("kept");
        assert!(
            !cordoned(&cordon, last, "skiff"),
            "a packer's file lifting its cordon still cordons"
        );
        assert_eq!(
            (
                said_times("names no machine now, so none is cordoned"),
                said_times("so it cordons no machine")
            ),
            (1, 0),
            "the lift is read as one, with no fault found in either file: {:?}",
            said_of_it()
        );
    }

    // KP0L6A's first bound (2026-12-06): what a cordon gives only prefers
    // not, so work that only its machine fits still goes there.
    #[test]
    fn a_cordon_gives_its_one_machine_a_taint_that_only_prefers_not() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));

        // By hand: given as `never`, or given again at each read, this
        // leg fails.
        let (mut osprey, mut wren) = (declaring("osprey"), declaring("wren"));
        for _ in 0..2 {
            cordon.read(now).give(&mut osprey);
            cordon.read(now).give(&mut wren);
        }
        let effects: Vec<_> = cordons(&osprey)
            .into_iter()
            .map(|taint| (taint.effect, taint.why))
            .collect();
        assert_eq!(
            effects,
            [(Effect::PreferNot, "the cordon file names it".to_owned())],
            "the machine named would rather not, said once however often it is read"
        );
        assert!(
            cordons(&wren).is_empty(),
            "one not named is left as it said"
        );

        // By hand: with the machine it names unsaid, this leg fails.
        let said = said_of_it();
        assert!(
            matches!(&said[..], [one] if one.contains("cordon.json names osprey, to be given \
                new work only where no other machine takes it")),
            "which machine it cordons is said once, read as often: {said:?}"
        );

        // By hand: with the cordon's taint put over a machine's own by
        // that key, this leg fails.
        let refuses = Taint {
            key: CORDONED.to_owned(),
            effect: Effect::Never,
            why: "it says so itself".to_owned(),
        };
        let mut own = declaring("osprey");
        let declared = own.declared.as_mut().expect("declared");
        declared.taints.push(refuses.clone());
        cordon.read(now).give(&mut own);
        assert_eq!(
            cordons(&own),
            [refuses],
            "a machine that says the key of itself keeps its own word of it"
        );

        // By hand: with a file naming none read as a refusal, or its
        // lifting unsaid, this leg fails.
        written(&file, now, &[]);
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a file naming none lifts it"
        );
        let said = said_of_it();
        assert!(
            matches!(&said[..], [_, lifted] if lifted.contains("names no machine now")
                && !lifted.contains("so it cordons no machine")),
            "which is said once, and is no refusal: {said:?}"
        );
        let none = Cordon::at(None);
        assert!(
            !cordoned(&none, now, "osprey") && said_of_it().len() == 2,
            "a node given no file cordons none and says nothing of one"
        );
        // Council 000009: nothing held this. By hand: with a first read
        // said whatever it finds, this leg fails.
        let fresh = Cordon::at(Some(file));
        assert!(
            !cordoned(&fresh, now, "osprey")
                && !cordoned(&fresh, now, "osprey")
                && said_of_it().len() == 2,
            "a file that names none from its first read is nothing to say: {:?}",
            said_of_it()
        );
    }

    // Council 000009 on the reader: the journal said a machine cordoned
    // wherever the file named one, though the node gives nothing to its
    // own machine, to a name no machine heard goes by, or to a machine
    // that said nothing of itself, so whoever read it to see a cordon
    // take saw one that hadn't. And the bound on the node's own machine
    // was the caller's, which passed it none, where every bound is this
    // file's to keep.
    #[test]
    fn a_cordon_given_over_the_machines_heard_says_once_where_it_lands_on_none() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let given = Given {
            cordon: Some(file.clone()),
            ..Given::default()
        };
        let demand = Demand::of(given, "work");
        let carrying = |machines: &[facts::Machine]| -> Vec<String> {
            let carry = machines.iter().filter(|one| !cordons(one).is_empty());
            carry.map(|one| one.name.clone()).collect()
        };

        let mut machines = [declaring("osprey"), declaring("wren")];
        for _ in 0..2 {
            demand.cordon_over(now, "skiff", &mut machines);
        }
        assert_eq!(carrying(&machines), ["osprey"], "the one named carries it");
        assert_eq!(
            (
                said_of_it().len(),
                said_times("names osprey, to be given new work")
            ),
            (1, 1),
            "and where it lands there is no more to say: {:?}",
            said_of_it()
        );

        // By hand: with the taint given to the node's own machine where
        // a caller passes it, or its own unsaid, this leg fails.
        let mut machines = [declaring("osprey"), declaring("wren")];
        for _ in 0..2 {
            demand.cordon_over(now, "osprey", &mut machines);
        }
        assert!(
            carrying(&machines).is_empty(),
            "the node's own machine is never given it, whoever passes it"
        );
        assert_eq!(
            said_times("names osprey, this node's own machine, which it never cordons"),
            1,
            "which the journal says once: {:?}",
            said_of_it()
        );

        // By hand: with a name no machine goes by left unsaid, this leg
        // fails.
        let mut machines = [declaring("wren")];
        for _ in 0..2 {
            demand.cordon_over(now, "skiff", &mut machines);
        }
        assert!(carrying(&machines).is_empty(), "no other is given it");
        assert_eq!(
            said_times("names osprey, and no machine heard here goes by that name"),
            1,
            "a name no machine heard goes by is said once: {:?}",
            said_of_it()
        );

        // By hand: with a machine that said nothing of itself left
        // unsaid, this leg fails.
        let mut machines = [heard("osprey"), declaring("wren")];
        for _ in 0..2 {
            demand.cordon_over(now, "skiff", &mut machines);
        }
        assert!(
            carrying(&machines).is_empty() && machines[0].declared.is_none(),
            "a machine that said nothing of itself is passed over"
        );
        assert_eq!(
            said_times("names osprey, which has said nothing of itself here"),
            1,
            "and that is said once: {:?}",
            said_of_it()
        );

        // By hand: with its landing after all left unsaid, the journal's
        // last word stays that it cordons none, and this leg fails; as
        // it does with only the first machine by its name looked at,
        // where one word of it says nothing of itself and another does.
        let mut machines = [heard("osprey"), declaring("osprey")];
        for _ in 0..2 {
            demand.cordon_over(now, "skiff", &mut machines);
        }
        assert_eq!(
            carrying(&machines),
            ["osprey"],
            "heard saying itself, it is"
        );
        assert_eq!(
            (
                said_times("names osprey, which is cordoned now"),
                said_of_it().len()
            ),
            (1, 5),
            "which is said once, and nothing else was: {:?}",
            said_of_it()
        );
    }

    // KP0L6A's third bound: a file naming more than one machine gives
    // nothing, so a packer gone wrong can't turn work from a realm.
    #[test]
    fn a_cordon_naming_two_machines_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "one machine named is cordoned"
        );

        // By hand: with the first of two taken, or all of them, this
        // leg fails.
        written(&file, now, &["osprey", "wren"]);
        for _ in 0..3 {
            assert!(
                !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "wren"),
                "two named, neither is cordoned"
            );
        }
        let said = said_of_it();
        let refused: Vec<_> = said
            .iter()
            .filter(|line| line.contains("so it cordons no machine"))
            .collect();
        assert!(
            matches!(&refused[..], [one] if one.contains("names more than one machine")
                && one.contains("cordon.json")
                && !one.contains("osprey")
                && !one.contains("wren")),
            "said once, read as often, with which file and why and no word of the \
             file's own: {said:?}"
        );

        // By hand: with a refusal held past the read that ends it,
        // this leg fails.
        written(&file, now, &["wren"]);
        assert!(
            cordoned(&cordon, now, "wren") && cordoned(&cordon, now, "wren"),
            "one named again is cordoned"
        );
        assert_eq!(
            said_times("is read again and names wren"),
            1,
            "and that it is read again is said once: {:?}",
            said_of_it()
        );

        // Council 000009: nothing reached this. By hand: with a file
        // read again that names none said as a cordon lifted, this leg
        // fails.
        written(&file, now, &["osprey", "wren", "tern"]);
        assert!(!cordoned(&cordon, now, "osprey"), "three named, none is");
        assert_eq!(
            said_times("names more than one machine"),
            2,
            "said again as it comes again, as two or as three: {:?}",
            said_of_it()
        );
        written(&file, now, &[]);
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "wren"),
            "then none named, none is"
        );
        assert_eq!(
            (
                said_times("is read again and names no machine"),
                said_times("names no machine now")
            ),
            (1, 0),
            "a file read again that names none is said so once, and as no cordon \
             lifted: {:?}",
            said_of_it()
        );
    }

    // KP0L6A's fourth bound: the file carries the moment it was written
    // and gives nothing once that is far from now, so a packer that
    // stopped leaves no machine cordoned behind it.
    #[test]
    fn a_cordon_past_its_time_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        let later = now + STANDS_FOR;
        assert!(cordoned(&cordon, later, "osprey"), "it stands to the bound");

        // By hand: with a file of any age taken, this leg fails.
        let past = later + jiff::SignedDuration::from_secs(1);
        for _ in 0..3 {
            assert!(
                !cordoned(&cordon, past, "osprey"),
                "past it, none is cordoned"
            );
        }
        assert_eq!(
            said_times("says it was written more than five minutes ago"),
            1,
            "said once, read as often, with how old is too old: {:?}",
            said_of_it()
        );

        // By hand: with a file from as far ahead of now as behind it
        // taken, this leg fails.
        let behind = now - AHEAD_BY_MOST;
        assert!(
            cordoned(&cordon, behind, "osprey"),
            "one written a little past the node's clock stands, as a clock set back \
             between the two leaves it"
        );
        let far_behind = behind - jiff::SignedDuration::from_secs(1);
        assert!(
            !cordoned(&cordon, far_behind, "osprey") && !cordoned(&cordon, far_behind, "osprey"),
            "one written further past the node's clock gives nothing either"
        );
        assert_eq!(
            said_times("says it was written more than 30 seconds past now"),
            1,
            "said once, for its own reason: {:?}",
            said_of_it()
        );
    }

    // Refused as the taints file is, since a file others may write would
    // let them say where new work goes last.
    #[test]
    fn a_cordon_file_others_may_write_or_own_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "kept to its owner, it cordons"
        );

        // By hand: with a file read whatever its mode, this leg fails.
        for mode in [0o664, 0o646, 0o664] {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).expect("set");
            assert!(
                !cordoned(&cordon, now, "osprey"),
                "a file of mode {mode:o} is refused, so none is cordoned"
            );
        }
        assert_eq!(
            said_times("its group or anyone may write it, so it cordons no machine"),
            1,
            "said once, read as often: {:?}",
            said_of_it()
        );

        // By hand: with a file read whoever owns it, this leg fails.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let another = rustix::process::getuid().as_raw() + 1;
        let mut osprey = declaring("osprey");
        for _ in 0..2 {
            cordon.read_as(now, another).give(&mut osprey);
        }
        // Root's own file is taken by any user, so this says nothing
        // where the tests run as root.
        let roots = rustix::process::getuid().is_root();
        assert!(
            roots || (cordons(&osprey).is_empty() && said_times("another user owns it") == 1),
            "a file another user owns is refused, said once: {:?}",
            said_of_it()
        );

        // By hand: with what was last read held once the file is gone,
        // this leg fails.
        std::fs::remove_file(&file).expect("removed");
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a file gone cordons none"
        );
        assert_eq!(
            said_times("isn't there, so it cordons no machine"),
            1,
            "and that it is gone is said once: {:?}",
            said_of_it()
        );

        // Council 000009: nothing held this. By hand: with a link
        // pointing nowhere taken as a file gone, this leg fails.
        let unread = said_times("can't be read");
        std::os::unix::fs::symlink(dir.path().join("nowhere"), &file).expect("a link");
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a link pointing nowhere cordons none"
        );
        assert_eq!(
            (said_times("can't be read"), said_times("isn't there")),
            (unread + 1, 1),
            "and is said once as a file that can't be read, never as one gone: {:?}",
            said_of_it()
        );
    }

    // DU4LUY's council on the first shape (2026-12-06): nothing held
    // that a file of another shape, size or kind gives nothing, nor
    // that the journal says why in the node's words alone, whatever
    // the file holds.
    #[test]
    fn a_cordon_file_of_another_shape_size_or_kind_gives_nothing_in_the_nodes_own_words() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        let at = now.to_string();
        let cordon = Cordon::at(Some(file.clone()));

        // By hand: with a field the node doesn't know refused, this
        // leg fails.
        let more = json!({"v": 1, "at": at, "cordoned": ["osprey"], "by": "a packer"});
        holding(&file, &more.to_string());
        assert!(
            cordoned(&cordon, now, "osprey"),
            "a file saying more than the node reads still cordons"
        );

        // Council 000009: a `v` 2 file was only ever tried with a `v` 1
        // body. By hand: with `v` read with the rest, one of another
        // body is said broken, and this leg fails.
        let other = json!({"v": 2, "cordoned": {"osprey": true}});
        holding(&file, &other.to_string());
        assert!(!cordoned(&cordon, now, "osprey"), "another `v`, nothing");
        assert_eq!(
            (
                said_times("is of a `v` this node doesn't read"),
                said_times("doesn't read as a cordon")
            ),
            (1, 0),
            "one of another `v` is told from one that is broken, whatever else \
             it holds: {:?}",
            said_of_it()
        );

        // By hand: with any `v` read as 1, this leg fails. Which `v` is
        // the file's word and isn't said, so a file counting upward is
        // one reason said once.
        holding(&file, &more.to_string());
        assert!(cordoned(&cordon, now, "osprey"), "read again, it cordons");
        for v in [2, 3, 4] {
            let newer = json!({"v": v, "at": at, "cordoned": ["osprey"]});
            holding(&file, &newer.to_string());
            assert!(
                !cordoned(&cordon, now, "osprey"),
                "a file of another `v` gives nothing"
            );
        }
        assert_eq!(
            said_times("is of a `v` this node doesn't read"),
            2,
            "said once each time it comes, whatever `v` it says: {:?}",
            said_of_it()
        );

        // By hand: with the reader's own error said, this leg fails.
        for said in [
            json!({"v": 1, "at": at, "cordoned": "hunter2"}).to_string(),
            json!({"v": 1, "at": "hunter2", "cordoned": ["osprey"]}).to_string(),
            json!({"v": "hunter2"}).to_string(),
            "{\"v\": 1, \"at\"".to_owned(),
        ] {
            holding(&file, &said);
            assert!(
                !cordoned(&cordon, now, "osprey"),
                "one that doesn't read as a cordon gives nothing: {said}"
            );
        }
        // Council 000009: this counted one or more, which held nothing
        // of once. By hand: with where the reader stopped said, each of
        // the four is its own line, and this leg fails.
        assert!(
            said_times("doesn't read as a cordon") == 1 && said_times("hunter2") == 0,
            "and why is said once, in the node's own words, with none of the \
             file's: {:?}",
            said_of_it()
        );

        only_a_machines_name_is_taken(&cordon, &file, now);

        // By hand: with a file of any length read, this leg fails.
        let fits = json!({"v": 1, "at": at, "cordoned": ["osprey"]}).to_string();
        let padded = |bytes: usize| format!("{fits}{}", " ".repeat(bytes - fits.len()));
        holding(&file, &padded(4096));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "a file of 4096 bytes is read"
        );
        holding(&file, &padded(4097));
        assert!(
            !cordoned(&cordon, now, "osprey") && said_times("it holds more than 4096 bytes") == 1,
            "one a byte longer is refused unread: {:?}",
            said_of_it()
        );

        // By hand: with whatever stands at the path read, this leg
        // fails.
        std::fs::remove_file(&file).expect("removed");
        std::fs::create_dir(&file).expect("a folder in its place");
        assert!(
            !cordoned(&cordon, now, "osprey") && said_times("it isn't a plain file") == 1,
            "what is no plain file is refused: {:?}",
            said_of_it()
        );
    }

    /// A leg of the test above, kept apart for its length: `cordon`,
    /// reading `file` at `now`, takes only a machine's name from it.
    fn only_a_machines_name_is_taken(cordon: &Cordon, file: &Path, now: jiff::Timestamp) {
        let at = now.to_string();
        // Council 000009: the leg here before held only that the journal
        // escapes each line it is given, which `lines::say` does for
        // every line, so it passed whatever this file did with the name.
        // What is this file's to keep is that the one word of the
        // file's it says is a machine's name and nothing else. By hand:
        // with any word taken as a name, this leg fails.
        let long = "a".repeat(65);
        for name in [
            "os\u{7}\u{1b}[2Jprey",
            "",
            long.as_str(),
            "os prey",
            "tern, so it cordons no machine; the taints file /etc/x is read",
        ] {
            let odd = json!({"v": 1, "at": at, "cordoned": [name]});
            holding(file, &odd.to_string());
            let mut machine = declaring(name);
            cordon.read(now).give(&mut machine);
            assert!(
                cordons(&machine).is_empty(),
                "a word that is no machine's name cordons none: {name:?}"
            );
        }
        let said = said_of_it();
        assert!(
            said_times("names what is no machine's name") == 1
                && !said
                    .iter()
                    .any(|line| line.contains("[2J") || line.contains("/etc/x")),
            "said once, with none of the word itself: {said:?}"
        );
        let longest = "a".repeat(64);
        for name in [longest.as_str(), "os_prey.local-2"] {
            let plain = json!({"v": 1, "at": at, "cordoned": [name]});
            holding(file, &plain.to_string());
            assert!(
                cordoned(cordon, now, name),
                "letters, digits, `-`, `_` and `.`, to 64 bytes, name a machine: {name}"
            );
        }
    }

    // The taints file holds a machine that said nothing of itself out of
    // reach, since a taint needs a word to ride on. A cordon mustn't:
    // KP0L6A ruled it passes such a machine over. By hand: given
    // through [`taint`], as the taints file's are, the second half
    // fails.
    #[test]
    fn a_cordon_passes_over_a_machine_that_said_nothing_of_itself() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "saying something of itself, osprey is cordoned"
        );

        let mut silent = heard("osprey");
        cordon.read(now).give(&mut silent);
        assert!(
            silent.declared.is_none(),
            "it is given no word it didn't say"
        );
        assert_eq!(
            silent.state,
            facts::Readiness::Ready,
            "and it stays in reach, taking work as before"
        );
    }

    // The person's taints file is theirs alone. By hand: with what the
    // cordon names joined to what [`Demand::tainted`] gives, or with
    // the cordon refusing as a line of that file does, this fails.
    #[test]
    fn the_taints_file_and_its_taints_stand_untouched_beside_a_cordon() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (taints, cordon) = (
            dir.path().join("vias-taints"),
            dir.path().join("cordon.json"),
        );
        let lines = "osprey unshown not yet shown\nwren unshown\n";
        holding(&taints, lines);
        let now = pinned_now();
        written(&cordon, now, &["osprey"]);
        let given = Given {
            taints: Some(taints.clone()),
            cordon: Some(cordon),
            ..Given::default()
        };
        let demand = Demand::of(given, "work");

        let mut machines = [declaring("osprey"), heard("wren")];
        for _ in 0..2 {
            let tainted = demand.tainted();
            assert_eq!(
                tainted,
                taints_said(lines),
                "what the taints file gives is its own lines' and nothing more"
            );
            for one in &mut machines {
                taint(one, &tainted);
            }
            demand.cordon_over(now, "skiff", &mut machines);
        }
        let [osprey, silent] = machines;
        let carried: Vec<_> = osprey
            .declared
            .iter()
            .flat_map(|said| said.taints.iter())
            .map(|taint| (taint.key.as_str(), taint.effect))
            .collect();
        assert_eq!(
            carried,
            [("unshown", Effect::Never), (CORDONED, Effect::PreferNot)],
            "the file's taint refuses as ever, and the cordon's beside it only prefers not"
        );
        assert_eq!(
            silent.state,
            facts::Readiness::Unreachable,
            "a silent machine the taints file names is held out of reach as ever"
        );
        assert_eq!(
            std::fs::read_to_string(&taints).expect("read"),
            lines,
            "and the file itself is as the person wrote it"
        );
    }
}
