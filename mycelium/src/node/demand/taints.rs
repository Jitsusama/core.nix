//! The taints file `--vias-taints` names: the machines it keeps work
//! off, read at each ask, and what is held of it between its reads, so a
//! write caught part-way, a slip of its mode or a file taken from a folder
//! others may write sends no work where it said not to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::declared::{Effect, Taint};
use crate::facts;

/// Each machine the taints file names, by the name it says hello with,
/// and the taints the file gives it; under [`EVERY_MACHINE`], those
/// given every machine.
pub type Tainted = BTreeMap<String, Vec<Taint>>;

/// What [`Tainted`] names every machine by: no name, which no line of
/// the file can give a machine.
const EVERY_MACHINE: &str = "";

/// The taint every machine is given while the taints file has never been
/// read, so a node can't tell which machines it keeps work off.
pub const UNREAD: &str = "taints-unread";

/// The file `--vias-taints` names, if any, and what is held of it.
pub(super) struct Taints {
    file: Option<PathBuf>,
    held: Mutex<Held>,
}

/// What is held of the taints file between its reads.
#[derive(Default)]
struct Held {
    /// What the journal was last told of the file not being read, or not
    /// being there, if it was.
    unread: Option<String>,
    /// The taints held now, from the file's reads that could be taken.
    last: Tainted,
    /// Each taint held, by machine and key, that the last read taken
    /// didn't give.
    lacked: BTreeSet<(String, String)>,
    /// Whether a read of the file was ever taken.
    taken: bool,
}

/// The word that, as a line's third, says its taint only prefers not.
const PREFERS_NOT: &str = "prefer_not";

/// The first word of `words` and what follows it, trimmed.
fn parted(words: &str) -> (&str, &str) {
    words
        .split_once(char::is_whitespace)
        .map_or((words, ""), |(first, rest)| (first, rest.trim()))
}

/// What the taints file says, `said`, as each machine it names and its
/// taints: a line `MACHINE KEY WHY` each, WHY optional, which keeps work
/// off MACHINE unless it tolerates KEY. Each refuses outright (`never`)
/// but a line whose third word is [`PREFERS_NOT`], its WHY what follows
/// that word: its taint only prefers not, so MACHINE is refused nothing
/// and is chosen after the others. Either narrows where work goes; the
/// file can't widen it. Blank lines and lines starting `#` are passed
/// over, as is a line naming a machine alone.
#[must_use]
pub fn taints_said(said: &str) -> Tainted {
    let mut tainted = Tainted::new();
    let lines = said.lines().map(str::trim);
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let Some((machine, rest)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let (key, why) = parted(rest.trim_start());
        let (effect, why) = match parted(why) {
            (PREFERS_NOT, why) => (Effect::PreferNot, why),
            _ => (Effect::Never, why),
        };
        let why = if why.is_empty() {
            "the taints file names it"
        } else {
            why
        };
        tainted.entry(machine.to_owned()).or_default().push(Taint {
            key: key.to_owned(),
            effect,
            why: why.to_owned(),
        });
    }
    tainted
}

/// Refuses a taints file gone from a folder others may write, as taking
/// it away lifts its taints: the folder is held to the file's owners,
/// and may be written by others only where it is sticky, so only those
/// owners may take the file from it.
fn kept_folder(file: &Path) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt as _;
    let folder = match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let about = std::fs::metadata(folder).map_err(|error| format!("its folder: {error}"))?;
    if ![0, rustix::process::getuid().as_raw()].contains(&about.uid()) {
        return Err("it is gone from a folder another user owns".to_owned());
    }
    if about.mode() & 0o022 != 0 && about.mode() & 0o1000 == 0 {
        return Err("it is gone from a folder its group or anyone may write".to_owned());
    }
    Ok(())
}

/// What is held once a read of the taints file gives `said`: each taint
/// it gives, and each `held` it doesn't but the read before did, since
/// one read may catch a write part-way. `lacked` comes in as the taints
/// the read before didn't give, and leaves as those this one didn't and
/// still holds. The hold kept while the file was never read isn't kept,
/// as this read is taken.
fn lifted(held: Tainted, said: Tainted, lacked: &mut BTreeSet<(String, String)>) -> Tainted {
    let lacked_before = std::mem::take(lacked);
    let mut holding = said;
    for (machine, taints) in held {
        if machine == EVERY_MACHINE {
            continue;
        }
        for taint in taints {
            let given = holding
                .get(&machine)
                .is_some_and(|given| given.iter().any(|one| one.key == taint.key));
            let which = (machine.clone(), taint.key.clone());
            if given || lacked_before.contains(&which) {
                continue;
            }
            lacked.insert(which);
            holding.entry(machine.clone()).or_default().push(taint);
        }
    }
    holding
}

/// Gives `machine` each taint `tainted` names it with, beside its own,
/// but for one it already refuses outright by the same key. One that
/// said nothing of itself is held out of reach instead, kept from all
/// work while the file names it: a carry reads an agents' machine that says
/// something as the person's own, so a word given it would widen where
/// sessions go.
pub fn taint(machine: &mut facts::Machine, tainted: &Tainted) {
    let (named, every) = (tainted.get(&machine.name), tainted.get(EVERY_MACHINE));
    if named.is_none() && every.is_none() {
        return;
    }
    let Some(declared) = machine.declared.as_mut() else {
        machine.state = facts::Readiness::Unreachable;
        return;
    };
    for taint in named.into_iter().chain(every).flatten() {
        let refused = |one: &Taint| one.key == taint.key && one.effect == Effect::Never;
        if !declared.taints.iter().any(refused) {
            declared.taints.push(taint.clone());
        }
    }
}

impl Taints {
    /// What is held of `file`, before any read of it.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self {
            file,
            held: Mutex::default(),
        }
    }

    /// Why no machine may be made now, where the file has never been read
    /// ([`Taints::read`]).
    pub(super) fn makes_nothing(&self) -> Option<String> {
        let tainted = self.read();
        let held = tainted.get(EVERY_MACHINE)?;
        let unread = held.iter().find(|taint| taint.key == UNREAD)?;
        Some(format!("no machine is made while {}", unread.why))
    }

    /// What the file says now ([`taints_said`]), read at each ask, as the
    /// agents' machines are; nothing where none is given, and a file not
    /// there says nothing, since taking it away is how its taints are
    /// lifted, but only from a folder others can't take it from
    /// (`kept_folder`). What a read adds holds at once, but a taint lifts
    /// only once two reads running don't give it, whatever else changed, as
    /// the links file's lines go, since a read may catch a write part-way
    /// (`lifted`). One that can't be read, or is refused as the links file
    /// is, keeps what was held, so a slip of its mode sends no work where
    /// it said not to; before any read could be taken, it keeps work off
    /// every other machine, a hold the first read taken ends. Each change
    /// in that, and a file not there, is said in the node's journal once.
    /// A file only narrows where work goes, but one others may write could
    /// keep work off every machine, so it is held to the same owners.
    pub(super) fn read(&self) -> Tainted {
        let Some(file) = &self.file else {
            return Tainted::new();
        };
        // Read under the lock, so reads are taken in the order they're
        // made: one made before a write, taken after a read of it, could
        // lift a taint that write had just given.
        let mut held = self.lock();
        // A link pointing nowhere is no file taken away, so it is read,
        // and refused as one that can't be.
        let missing = matches!(
            std::fs::symlink_metadata(file),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound
        );
        let read = if missing {
            kept_folder(file).map(|()| String::new())
        } else {
            crate::link::discovery::read(file)
        };
        let missing = missing && read.is_ok();
        let unread = match &read {
            Err(why) if held.taken => {
                Some(format!("can't be read, so what it said last stands: {why}"))
            }
            Err(why) => Some(format!(
                "can't be read, so no work goes to another machine, and none is made, \
                 till it can: {why}"
            )),
            Ok(_) if missing => Some(
                "isn't there, so what it gave lifts once a second read finds it gone".to_owned(),
            ),
            Ok(_) => None,
        };
        if held.unread != unread {
            match &unread {
                Some(why) => said!("the taints file {} {why}", file.display()),
                None => said!("the taints file {} is read", file.display()),
            }
            held.unread = unread;
        }
        match read {
            Ok(said) => {
                let last = std::mem::take(&mut held.last);
                let mut lacked = std::mem::take(&mut held.lacked);
                held.last = lifted(last, taints_said(&said), &mut lacked);
                held.lacked = lacked;
                held.taken = true;
            }
            Err(why) if !held.taken => {
                let unread = Taint {
                    key: UNREAD.to_owned(),
                    effect: Effect::Never,
                    why: format!("the taints file can't be read: {why}"),
                };
                held.last = Tainted::from([(EVERY_MACHINE.to_owned(), vec![unread])]);
            }
            Err(_) => {}
        }
        held.last.clone()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        // A panic while holding the lock leaves what was held as it was
        // before the read that panicked, so carrying on with it is sound.
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::super::marked::said_nothing;
    use super::super::{Demand, Given};
    use super::*;
    use crate::declared::Declared;

    fn heard(name: &str) -> facts::Machine {
        facts::measure(name, &facts::Sources::nowhere())
    }

    /// `name`, heard saying something of itself, if only that it
    /// declares nothing in particular.
    fn declaring(name: &str) -> facts::Machine {
        facts::Machine {
            declared: Some(said_nothing()),
            ..heard(name)
        }
    }

    /// The taints `name` carries, each as its key, effect and why,
    /// once it is given what a taints file saying `said` gives it.
    fn given(said: &str, name: &str) -> Vec<(String, Effect, String)> {
        let mut machine = declaring(name);
        taint(&mut machine, &taints_said(said));
        (machine.declared.into_iter())
            .flat_map(|declared| declared.taints)
            .map(|taint| (taint.key, taint.effect, taint.why))
            .collect()
    }

    /// The why of a line that gives none.
    const NAMED: &str = "the taints file names it";

    #[test]
    fn a_line_that_says_prefer_not_anywhere_but_third_refuses_as_before() {
        let said = "wren unshown not prefer_not yet\nwren prefer_not\nwren proof never again\n";
        let never = |key: &str, why: &str| (key.to_owned(), Effect::Never, why.to_owned());
        assert_eq!(
            given(said, "wren"),
            [
                never("unshown", "not prefer_not yet"),
                never("prefer_not", NAMED),
                never("proof", "never again"),
            ],
            "each refuses, its why whole: the word later in a why is the why's, as a \
             line's second it is a key, and a why may open with any other word"
        );
    }

    #[test]
    fn a_line_whose_third_word_is_prefer_not_orders_and_refuses_nothing() {
        assert_eq!(
            given(
                "wren cordoned prefer_not  it holds many sessions \n",
                "wren"
            ),
            [(
                "cordoned".to_owned(),
                Effect::PreferNot,
                "it holds many sessions".to_owned()
            )],
            "the machine named would only rather not have the work, for the why that \
             follows the word, so no work is refused it"
        );
    }

    #[test]
    fn a_line_that_prefers_not_and_gives_no_why_says_the_file_names_it() {
        assert_eq!(
            given("wren cordoned prefer_not\n", "wren"),
            [("cordoned".to_owned(), Effect::PreferNot, NAMED.to_owned())],
            "the word is the line's effect and never its why, so the why is the one a \
             line with none is given"
        );
    }

    #[test]
    fn the_taints_file_keeps_work_off_each_machine_it_names() {
        let tainted = taints_said(
            "# shown list\n\nwren unshown not yet on the shown list\n\
             osprey  unshown\nosprey proof\nkestrel\n",
        );
        let mut wren = declaring("wren");
        taint(&mut wren, &tainted);
        let mut skiff = heard("skiff");
        taint(&mut skiff, &tainted);
        let mut osprey = declaring("osprey");
        taint(&mut osprey, &tainted);
        taint(&mut osprey, &tainted);

        let taints = |machine: &facts::Machine| {
            machine
                .declared
                .as_ref()
                .map(|declared| declared.taints.clone())
        };
        assert_eq!(
            taints(&wren),
            Some(vec![Taint {
                key: "unshown".to_owned(),
                effect: Effect::Never,
                why: "not yet on the shown list".to_owned(),
            }]),
            "a machine named refuses work that doesn't tolerate the key, for the reason given"
        );
        assert_eq!(taints(&skiff), None, "one not named is left as it said");
        let keys: Vec<_> = taints(&osprey)
            .unwrap_or_default()
            .into_iter()
            .map(|taint| (taint.key, taint.effect, taint.why))
            .collect();
        let named = |key: &str| {
            (
                key.to_owned(),
                Effect::Never,
                "the taints file names it".to_owned(),
            )
        };
        assert_eq!(
            keys,
            [named("unshown"), named("proof")],
            "each line its own taint, given once however often it is marked"
        );
        assert!(
            !tainted.contains_key("kestrel"),
            "a machine named alone gives nothing"
        );
    }

    #[test]
    fn a_taint_the_machine_only_prefers_not_is_narrowed_to_never() {
        let tainted = taints_said("wren unshown\n");
        let mut wren = heard("wren");
        wren.declared = Some(Declared {
            taints: vec![Taint {
                key: "unshown".to_owned(),
                effect: Effect::PreferNot,
                why: "its own".to_owned(),
            }],
            ..said_nothing()
        });
        taint(&mut wren, &tainted);

        let effects: Vec<_> = wren
            .declared
            .iter()
            .flat_map(|declared| declared.taints.iter().map(|taint| taint.effect))
            .collect();
        assert_eq!(effects, [Effect::PreferNot, Effect::Never]);
    }

    // A taint rides on what a machine says of itself, and a carry reads an
    // agents' machine that says something as the person's own, so giving
    // one that said nothing a word to carry it widened where sessions went.
    #[test]
    fn a_machine_that_said_nothing_and_is_tainted_is_kept_from_all_work() {
        let tainted = taints_said("wren unshown\n");
        let mut wren = heard("wren");
        wren.state = facts::Readiness::Ready;
        taint(&mut wren, &tainted);

        assert!(wren.declared.is_none(), "it is given no word it didn't say");
        assert_eq!(
            wren.state,
            facts::Readiness::Unreachable,
            "so it takes no work at all while the file names it"
        );
    }

    #[test]
    fn a_node_reads_its_taints_file_at_each_ask_and_refuses_one_others_may_write() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        assert!(
            demand.tainted().is_empty(),
            "a file not there gives nothing"
        );

        std::fs::write(&file, "wren unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "what it says once written"
        );

        // Refused, as anyone may write it, and emptied meanwhile: what
        // it said last stands, so a slip of its mode or a write under way
        // sends no work to the machines it keeps work off.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).expect("set");
        std::fs::write(&file, "").expect("emptied");
        for _ in 0..2 {
            assert_eq!(
                demand.tainted().keys().collect::<Vec<_>>(),
                ["wren"],
                "a file anyone may write is refused, keeping what is held, read as often"
            );
        }
        // Read again, it says nothing, which may be a write caught
        // part-way: what it lacks holds until a second read lacks it too.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "lacking it at one read, what it lifts waits"
        );
        assert!(
            demand.tainted().is_empty(),
            "lacking it two reads running, it says nothing"
        );
        std::fs::write(&file, "wren unshown\n").expect("written");
        assert!(!demand.tainted().is_empty(), "what it adds holds at once");
        std::fs::remove_file(&file).expect("removed");
        assert!(
            !demand.tainted().is_empty(),
            "taken away, it lifts nothing at the read that finds it gone"
        );
        assert!(
            demand.tainted().is_empty(),
            "a file taken away gives nothing, as one never there doesn't"
        );
        assert!(
            Demand::of(Given::default(), "work").tainted().is_empty(),
            "and a node given none has none"
        );
    }

    // What a refused file said last is nothing at a node's first read, so
    // a slip of its mode as the node starts sent work everywhere it said
    // not to.
    #[test]
    fn a_taints_file_refused_at_its_first_read_keeps_work_off_every_machine() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "wren unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let refused = |demand: &Demand| {
            let mut osprey = heard("osprey");
            osprey.declared = Some(said_nothing());
            taint(&mut osprey, &demand.tainted());
            osprey
                .declared
                .iter()
                .flat_map(|declared| declared.taints.iter())
                .any(|taint| taint.effect == Effect::Never)
        };

        assert!(
            refused(&demand),
            "no machine takes work while it can't be read"
        );
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        assert!(
            !refused(&demand),
            "read at last, only what it names is held, as it said nothing to lift"
        );
        assert_eq!(
            demand.tainted().keys().collect::<Vec<_>>(),
            ["wren"],
            "and what it names is"
        );
    }

    // A taints file a tool writes afresh at each read, as with a header
    // saying when, was never read the same twice, so no taint ever lifted.
    #[test]
    fn a_taint_lifts_once_two_reads_running_lack_it_whatever_else_changed() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "# at 1\nwren unshown\nskiff unshown\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let held = || demand.tainted().into_keys().collect::<Vec<_>>();
        assert_eq!(held(), ["skiff", "wren"]);

        std::fs::write(&file, "# at 2\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff", "wren"],
            "lacking it at one read only, it may be a write caught part-way"
        );
        std::fs::write(&file, "# at 3\nwren unshown\nskiff unshown\n").expect("written");
        assert_eq!(held(), ["skiff", "wren"]);
        std::fs::write(&file, "# at 4\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff", "wren"],
            "given again between, it starts over"
        );
        std::fs::write(&file, "# at 5\nskiff unshown\n").expect("written");
        assert_eq!(
            held(),
            ["skiff"],
            "lacking it two reads running, it lifts, though the rest changed"
        );
    }

    // A machine kept by two taints, read as the file was cut between
    // them, lost the second at once had a taint been judged by machine.
    #[test]
    fn a_taint_lifts_by_its_machine_and_key() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("vias-taints");
        std::fs::write(&file, "osprey unshown\nosprey proof\n").expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let demand = Demand::of(
            Given {
                taints: Some(file.clone()),
                ..Given::default()
            },
            "work",
        );
        let keys = || {
            let mut keys: Vec<String> = demand
                .tainted()
                .remove("osprey")
                .unwrap_or_default()
                .into_iter()
                .map(|taint| taint.key)
                .collect();
            keys.sort();
            keys
        };
        assert_eq!(keys(), ["proof", "unshown"]);

        std::fs::write(&file, "osprey proof\n").expect("written");
        assert_eq!(keys(), ["proof", "unshown"], "one read lacks unshown");
        std::fs::write(&file, "osprey unshown\n").expect("written");
        assert_eq!(
            keys(),
            ["proof", "unshown"],
            "the next lacks proof, not unshown, so neither has lacked two"
        );
        assert_eq!(
            keys(),
            ["unshown"],
            "proof lacking two reads running lifts, and unshown stays"
        );
    }

    // Taking the file away lifts its taints, so a folder others may
    // write let them lift every one, and a link left pointing nowhere
    // lifted them though nobody took the file away.
    #[test]
    fn a_taints_file_gone_lifts_only_from_a_folder_kept_and_by_no_dangling_link() {
        use std::os::unix::fs::PermissionsExt as _;
        let tainted_by = |file: &Path| {
            std::fs::write(file, "wren unshown\n").expect("written");
            std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).expect("set");
            let demand = Demand::of(
                Given {
                    taints: Some(file.to_owned()),
                    ..Given::default()
                },
                "work",
            );
            assert!(!demand.tainted().is_empty(), "read, it holds wren");
            demand
        };

        let shared = tempfile::tempdir().expect("a temporary folder");
        let file = shared.path().join("vias-taints");
        let demand = tainted_by(&file);
        std::fs::set_permissions(shared.path(), std::fs::Permissions::from_mode(0o777))
            .expect("set");
        std::fs::remove_file(&file).expect("removed");
        for _ in 0..3 {
            assert_eq!(
                demand.tainted().into_keys().collect::<Vec<_>>(),
                ["wren"],
                "gone from a folder anyone may write, it lifts nothing"
            );
        }

        let kept = tempfile::tempdir().expect("a temporary folder");
        let held = kept.path().join("held");
        let file = kept.path().join("vias-taints");
        std::os::unix::fs::symlink(&held, &file).expect("linked");
        // Written through the link, which makes what it points at.
        let demand = tainted_by(&file);
        std::fs::remove_file(&held).expect("removed");
        for _ in 0..3 {
            assert_eq!(
                demand.tainted().into_keys().collect::<Vec<_>>(),
                ["wren"],
                "a link pointing nowhere is no file taken away"
            );
        }
    }
}
