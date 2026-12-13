//! A stop on everything, which puts its record and what it pauses in
//! place ahead of its freeze and syncs both behind it.

use super::*;
use crate::pause::{self, Plan, Runs};

#[test]
fn a_record_placed_to_wait_is_in_place_unsynced_until_its_sync_is_asked() {
    let folder = scratch("waits");
    let path = folder.join("s1.json");
    let (first, second) = (json!({"id": "s1"}), json!({"id": "s1", "more": true}));
    let (placed, warned, at_place) = placing(Some(Refused::Both), || {
        place(&path, &first, Unsynced::Waits).and_then(|()| place(&path, &second, Unsynced::Waits))
    });
    assert!(
        placed.is_ok() && at_place.is_empty() && warned.is_empty() && read(&path) == second,
        "a record placed to wait takes its place, over the one there too, with no sync \
         asked, so none to fail or warn of: {placed:?} {at_place:?} {warned:?}"
    );
    let (failed, warned, _) = placing(Some(Refused::Both), || whys(sync(&path)));
    let refused = ["a record that won't sync", "a folder that won't sync"].map(str::to_owned);
    assert_eq!(
        (failed, warned),
        (refused.map(Some), Vec::new()),
        "its sync, asked after and refused, answers why each of the two failed, and \
         says nothing itself"
    );
    let (failed, warned, at_sync) = placing(None, || whys(sync(&path)));
    assert_eq!(
        (at_sync, warned, failed),
        (
            whole_syncs(&second, "s1.json", "s1.json"),
            Vec::new(),
            [None, None]
        ),
        "and one that isn't refused syncs it whole in its place and then its folder, \
         with nothing left beside it"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// Why each sync [`sync`] answered as failed did, as it says it.
fn whys(failed: [Option<io::Error>; 2]) -> [Option<String>; 2] {
    failed.map(|why| why.map(|why| why.to_string()))
}

#[test]
fn a_sync_asked_of_a_record_that_isnt_there_answers_so_and_syncs_its_folder() {
    let folder = scratch("waits-gone");
    let path = folder.join("s1.json");
    let (failed, warned, synced) = placing(None, || whys(sync(&path)));
    let [record, its_folder] = failed;
    assert!(
        synced == vec![Synced::Folder(Vec::new())]
            && warned.is_empty()
            && record
                .as_ref()
                .is_some_and(|why| why.contains("No such file"))
            && its_folder.is_none(),
        "a record gone by the time its sync is asked is answered as one whose own \
         sync failed, with that it isn't there as why, and its folder is synced all \
         the same: {record:?} {its_folder:?} {warned:?} {synced:?}"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A machine with one of agents' timers and one unit of their work,
/// whose mycelium refuses whatever it is asked. It keeps each thing
/// asked of it with how many syncs had been asked by then. Where it
/// `spoils` a path, it makes a folder there as agents' work is
/// listed, so a record written beside its place there can't be. Its
/// work is shown as running: a stop shows it only as it lists it,
/// ahead of its freeze.
#[derive(Default)]
struct Machine {
    asked: Vec<(&'static str, usize)>,
    spoils: Option<PathBuf>,
}

impl Runs for Machine {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let (what, answer) = match words.as_slice() {
            _ if program == Path::new("mycelium") => ("mycelium", Err("refused here".to_owned())),
            ["--user", "list-units", "--type=timer", ..] => (
                "timers listed",
                Ok("cadence.timer loaded active waiting".to_owned()),
            ),
            ["--user", "list-units", ..] => (
                {
                    if let Some(spoiled) = &self.spoils {
                        fs::create_dir_all(spoiled).expect("a folder in a record's way");
                    }
                    "work listed"
                },
                Ok("work.service loaded active running".to_owned()),
            ),
            ["--user", "show", ..] => (
                "work shown",
                Ok("Id=work.service\nSlice=jobs.slice\nFreezerState=running\n\
                    ActiveState=active\nLoadState=loaded\n"
                    .to_owned()),
            ),
            ["--user", "stop", ..] => ("timers stopped", Ok(String::new())),
            ["--user", "freeze", ..] => ("work frozen", Ok(String::new())),
            _ => ("something else", Ok(String::new())),
        };
        self.asked.push((what, SYNCED.with_borrow(Vec::len)));
        answer
    }
}

fn plan() -> Plan {
    Plan {
        systemctl: PathBuf::from("systemctl"),
        mycelium: Some(PathBuf::from("mycelium")),
        timers: vec!["cadence*.timer".to_owned()],
        machines: vec!["mac".to_owned()],
        realms: Vec::new(),
        keep: Vec::new(),
    }
}

/// What a stop on everything said under `state` did, with `refused`
/// refused its sync: how it answered, each thing it asked of the
/// machine and how many syncs had been asked by then, how many had
/// been as it said what it stopped here and how long the record of
/// what it pauses was then, each warning said, what it synced, and
/// each sync its answer says this machine couldn't make.
struct Stopped {
    ended: Result<usize, String>,
    unsynced: Vec<String>,
    asked: Vec<(&'static str, usize)>,
    told: Option<(usize, u64)>,
    warned: Vec<String>,
    synced: Vec<Synced>,
}

fn stopped(state: &Path, refused: Option<Refused>) -> Stopped {
    stopped_on(Machine::default(), state, refused)
}

/// As [`stopped`], on `machine`.
fn stopped_on(mut machine: Machine, state: &Path, refused: Option<Refused>) -> Stopped {
    let (mut told, mut unsynced) = (None, Vec::new());
    let paused = state.join("paused/stop-all-1.json");
    let (ended, warned, synced) = placing(refused, || {
        let mut here = |_: &[String]| {
            let long = fs::metadata(&paused).map_or(0, |paused| paused.len());
            told = Some((SYNCED.with_borrow(Vec::len), long));
        };
        pause::stop_told(
            &plan(),
            state,
            "stop-all-1",
            "here",
            1,
            &mut machine,
            &mut here,
        )
        .map(|took| {
            let here = took.first().map_or(&[][..], |here| &here.failed[..]);
            let synced = |line: &&String| line.starts_with("couldn't sync");
            unsynced = here.iter().filter(synced).cloned().collect();
            took.len()
        })
        .map_err(|why| why.to_string())
    });
    Stopped {
        ended,
        unsynced,
        asked: machine.asked,
        told,
        warned,
        synced,
    }
}

/// How long the record of the stop `stop-all-1` kept under `state` is.
fn said_long(state: &Path) -> u64 {
    fs::metadata(state.join("stops/stop-all-1.json")).map_or(0, |said| said.len())
}

/// A sync of a folder holding the files `names`.
fn folder(names: &[&str]) -> Synced {
    Synced::Folder(names.iter().map(|&name| name.to_owned()).collect())
}

/// The syncs of what the stop `stop-all-1` pauses where it stands, as
/// long as `long`, and of its folder, which holds the pause's lock too.
fn paused_syncs(long: u64) -> [Synced; 2] {
    let record = Synced::Record("stop-all-1.json".to_owned(), long);
    [record, folder(&[".lock", "stop-all-1.json"])]
}

/// Whether `later` is the syncs of one note after another, and of
/// one at least, each as a note made once the stop is done is
/// synced: what the stop pauses written whole beside its place, and
/// then, once it has taken that, its folder with nothing left beside
/// it.
fn notes_synced(later: &[Synced]) -> bool {
    let its_folder = folder(&[".lock", "stop-all-1.json"]);
    !later.is_empty()
        && later.chunks(2).all(|note| {
            matches!(note, [Synced::Record(name, long), beside]
                if name == "stop-all-1.new" && *long > 0 && *beside == its_folder)
        })
}

#[test]
fn a_stop_on_everything_freezes_and_says_so_before_anything_is_synced() {
    let state = scratch("stop-all-frozen-first");
    let stop = stopped(&state, None);
    let before: Vec<&str> = stop
        .asked
        .iter()
        .filter(|(_, synced)| *synced == 0)
        .map(|(what, _)| *what)
        .collect();
    let after: Vec<&(&str, usize)> = stop
        .asked
        .iter()
        .filter(|(_, synced)| *synced > 0)
        .collect();
    assert!(
        stop.ended.is_ok()
            && before.ends_with(&["timers stopped", "work frozen"])
            && !before.contains(&"mycelium")
            && stop.told.is_some_and(|(synced, _)| synced == 0),
        "agents' timers are stopped and their work frozen, and that is said, with \
         no sync asked yet, so none of it waits on one: {:?} {:?} {:?}",
        stop.ended,
        stop.asked,
        stop.told
    );
    let long = stop.told.map_or(0, |(_, long)| long);
    let [paused, its_folder] = paused_syncs(long);
    let (first, later) = stop.synced.split_at(stop.synced.len().min(4));
    assert_eq!(
        first,
        [
            Synced::Record("stop-all-1.json".to_owned(), said_long(&state)),
            folder(&["stop-all-1.json"]),
            paused,
            its_folder,
        ],
        "then the stop's record is synced in its place, and its folder, and what it \
         pauses as it was when the freeze was said, and its folder"
    );
    assert!(
        after
            .first()
            .is_some_and(|asked| **asked == ("mycelium", 4))
            && after.iter().all(|(what, _)| *what == "mycelium")
            && long > 0,
        "and only then is mycelium asked anything, whose holds outlast a power loss: \
         {:?}",
        stop.asked
    );
    assert!(
        notes_synced(later),
        "while each thing it notes of other machines after that is synced before it \
         takes its place, and its folder once it has, as it was: {later:?}"
    );
    assert_eq!(
        (stop.warned, stop.unsynced),
        (Vec::<String>::new(), Vec::new()),
        "with nothing to warn of, and no sync said as one it couldn't make"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_that_cant_be_synced_holds_all_the_same_and_says_so() {
    let state = scratch("stop-all-unsynced");
    let couldnt =
        |what: &str, why: &str| format!("couldn't sync {what}, so it may not last: {why}");
    let (record, its_folder) = ("a record that won't sync", "a folder that won't sync");
    let stop = stopped(&state, Some(Refused::Folders));
    assert_eq!(
        (stop.ended.as_ref().ok(), stop.unsynced, stop.warned),
        (
            Some(&2),
            vec![
                couldnt("the folder of the stop's record", its_folder),
                couldnt("the folder of what it pauses", its_folder),
            ],
            Vec::new()
        ),
        "a stop whose folders can't be synced is said all the same, here and of the \
         other machine, and its answer says, as steps this machine couldn't take, \
         each sync that failed of the two records it put in place ahead of its \
         freeze, with nothing on the error output; what it notes after is in place \
         with its folder's failure unsaid, as it was: {:?}",
        stop.ended
    );
    assert!(
        stop.asked.contains(&("work frozen", 0)) && stop.asked.contains(&("mycelium", 4)),
        "with agents' work frozen before and mycelium asked after, as where they \
         sync: {:?}",
        stop.asked
    );
    let _ = fs::remove_dir_all(&state);
    let stop = stopped(&state, Some(Refused::Both));
    assert_eq!(
        (stop.ended.as_ref().ok(), stop.unsynced, stop.warned),
        (
            Some(&1),
            vec![
                couldnt("the stop's record", record),
                couldnt("the folder of the stop's record", its_folder),
                couldnt("what it pauses", record),
                couldnt("the folder of what it pauses", its_folder),
            ],
            Vec::new()
        ),
        "and one whose records can't be synced either holds here all the same, each \
         sync asked and each failure in its answer; no other machine is asked, as none \
         ever was where what it asks of them can't be synced as it is noted: {:?}",
        stop.ended
    );
    assert!(
        stop.asked.contains(&("work frozen", 0))
            && stop.told.is_some_and(|(synced, _)| synced == 0)
            && stop.synced.len() >= 4,
        "its work frozen and that said before any sync was asked, and all four asked \
         after: {:?} {:?}",
        stop.asked,
        stop.synced
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_syncs_no_record_of_the_stop_it_found_already_kept() {
    let state = scratch("stop-all-kept-before");
    fs::create_dir_all(state.join("stops")).expect("a stops folder");
    let before = json!({"id": "stop-all-1", "shadow": false, "resumed": null});
    fs::write(state.join("stops/stop-all-1.json"), format!("{before}\n")).expect("a record");
    let stop = stopped(&state, None);
    let long = stop.told.map_or(0, |(_, long)| long);
    let (first, later) = stop.synced.split_at(stop.synced.len().min(2));
    assert_eq!(
        (stop.ended.as_ref().ok(), first),
        (Some(&2), &paused_syncs(long)[..]),
        "a stop whose record was kept before it is left to whoever kept it to sync, \
         as a reader's is, and what this one pauses is synced: {:?}",
        stop.ended
    );
    assert!(
        notes_synced(later) && stop.asked.contains(&("mycelium", 2)),
        "so nothing of the stops folder is synced at all, before mycelium is asked \
         or after, where only what it notes is: {later:?} {:?}",
        stop.asked
    );
    assert_eq!(
        read(&state.join("stops/stop-all-1.json")),
        before,
        "the record there left as it stands"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_that_cant_write_what_it_pauses_syncs_what_it_did_place() {
    let in_the_way = |state: &Path| state.join("paused/stop-all-1.new");
    let said = |state: &Path| {
        let record = Synced::Record("stop-all-1.json".to_owned(), said_long(state));
        vec![record, folder(&["stop-all-1.json"])]
    };
    let state = scratch("stop-all-unwritten");
    fs::create_dir_all(in_the_way(&state)).expect("a folder in the record's way");
    let stop = stopped(&state, None);
    assert!(
        stop.ended
            .as_ref()
            .is_err_and(|why| why.contains("each look tries to write that down"))
            && stop.synced == said(&state)
            && stop.asked.is_empty()
            && stop.told.is_none()
            && stop.warned.is_empty(),
        "a stop that can't write down what it pauses fails with nothing asked or \
         told, and its own record, which stands, is synced before it says so, \
         with no warning where each sync was made: {:?} {:?} {:?}",
        stop.ended,
        stop.synced,
        stop.warned
    );
    let _ = fs::remove_dir_all(&state);
    fs::create_dir_all(in_the_way(&state)).expect("a folder in the record's way");
    let stop = stopped(&state, Some(Refused::Folders));
    assert_eq!(
        (stop.ended.is_err(), stop.warned),
        (
            true,
            vec![
                "stop-all-1: couldn't sync the folder of the stop's record, so it may \
                 not last: a folder that won't sync"
                    .to_owned()
            ]
        ),
        "and where that sync fails it is said on the error output, naming the stop, \
         the answer being why the stop failed"
    );
    let _ = fs::remove_dir_all(&state);

    let state = scratch("stop-all-unwritten-again");
    let machine = Machine {
        spoils: Some(in_the_way(&state)),
        ..Machine::default()
    };
    let stop = stopped_on(machine, &state, None);
    let long = fs::metadata(state.join("paused/stop-all-1.json")).map_or(0, |paused| paused.len());
    let mut synced = said(&state);
    synced.push(Synced::Record("stop-all-1.json".to_owned(), long));
    synced.push(folder(&[".lock", "stop-all-1.json", "stop-all-1.new"]));
    assert!(
        stop.ended
            .as_ref()
            .is_err_and(|why| why.contains("each look freezes agents' work"))
            && stop.synced == synced
            && long > 0
            && stop
                .asked
                .iter()
                .all(|(what, synced)| *what != "work frozen" && *synced == 0)
            && stop.told.is_none()
            && stop.warned.is_empty(),
        "and one that can't write down what it listed fails with nothing frozen or \
         told, its own record synced and what it first wrote of its pause, which a \
         look goes by, before it says so, with no warning where each sync was \
         made: {:?} {:?} {:?} {:?}",
        stop.ended,
        stop.synced,
        stop.asked,
        stop.warned
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_that_cant_write_what_it_listed_warns_of_each_sync_refused() {
    let state = scratch("stop-all-unwritten-refused");
    let machine = Machine {
        spoils: Some(state.join("paused/stop-all-1.new")),
        ..Machine::default()
    };
    let stop = stopped_on(machine, &state, Some(Refused::Both));
    let couldnt = |what: &str, why: &str| {
        format!("stop-all-1: couldn't sync {what}, so it may not last: {why}")
    };
    let (record, its_folder) = ("a record that won't sync", "a folder that won't sync");
    assert_eq!(
        (
            stop.ended
                .map_err(|why| why.contains("each look freezes agents' work")),
            stop.warned,
            stop.told
        ),
        (
            Err(true),
            vec![
                couldnt("the stop's record", record),
                couldnt("the folder of the stop's record", its_folder),
                couldnt("what it pauses", record),
                couldnt("the folder of what it pauses", its_folder),
            ],
            None
        ),
        "a stop that can't write down what it listed, with its own record and what it \
         first wrote of its pause in place, says on the error output each sync of \
         the two that failed, naming the stop, the answer being why the stop failed \
         and that a look goes by what stands"
    );
    let _ = fs::remove_dir_all(&state);
}
