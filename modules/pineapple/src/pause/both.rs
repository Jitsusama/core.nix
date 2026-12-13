//! The two records a stop on everything pressed here is kept by, read
//! as one: the stop's own, under `stops/`, and what its press paused,
//! under the pause's folder, each by the stop's file name. The
//! press's later road asks by them (src/pause/later.rs), and the
//! carrier reads by them whom that road is to ask
//! (src/pause/carry/every.rs), so each takes a record's state the same
//! way: a stop to ask of, one ended beside a pause that names it,
//! which the undo by that pause answers for and nothing more is
//! noted of, or records that leave it unsure a resume undoes a
//! machine asked under them ([`Unsure`]).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::carry::stands;
use super::{PAUSED, file_of};

/// Why it isn't sure that a resume undoes a machine asked under a
/// stop's two records: they don't say whether the stop was resumed,
/// or hold no pause that names the machine for a resume of the stop
/// to undo by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unsure {
    /// The record at `path` is there and can't be read, and `why`:
    /// it isn't to be opened, is no JSON, or is JSON that is no
    /// object, as the carrier's list of stops reads one
    /// (src/pause/carry/kept.rs). The stop's own is said where
    /// neither can be read, and after a pause that isn't there or
    /// names the stop no longer: that loss is the half no mending
    /// of the stop's record lifts, and the line says one reason, so
    /// a stop's record unread beside such a pause is said by
    /// nothing here. Beside a pause undone it isn't said at all
    /// ([`NoStop::Ended`]).
    Unread {
        /// Where the record is kept.
        path: PathBuf,
        /// Why it couldn't be read, in the machine's words or the
        /// reader's.
        why: String,
    },
    /// What the press paused, kept at this path, isn't there,
    /// whatever the stop's own record reads as. As a look begins
    /// that is a stop pressed on another machine, or one whose press
    /// kept none and that no look has kept afresh yet
    /// (src/pause/afresh.rs), so nothing here asks by it. Once a machine was
    /// named in it as asked, no resume has that machine to undo: a
    /// resume marks the stop's record first and undoes by the pause
    /// after (`settle`), so a stop that reads as resumed doesn't say
    /// its pause was read before it went.
    Gone(PathBuf),
    /// What the press paused, kept at this path, gives no id, which
    /// no resume reads (`read_paused`), or another than its file is
    /// named by, which a resume reads as that other stop's: either
    /// way no resume of this stop finds a machine by it, whatever
    /// the stop's own record reads as, and what is noted of it is
    /// written by that id.
    Nameless(PathBuf),
}

/// Why there is no stop to ask of under a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoStop {
    /// The pause reads and names this stop, and it is undone,
    /// whatever the stop's own reads as, or the stop's own isn't
    /// there, is resumed or gives another id than the pause's, which
    /// is none of this stop as a resume reads it
    /// (src/pause/undoing.rs). What follows is the undo's by that
    /// pause: it asks each machine named in it a resume once the
    /// stop is resumed, and where the stop's own record isn't there
    /// or is another's it asks none and tells so at each try
    /// (`NO_RECORD`), so nothing more is noted here. A pause is
    /// marked undone only by an undo that left no step failed, each
    /// machine named in it as asked having taken its resume, so one
    /// undone since a machine was named so had that machine to undo.
    Ended,
    /// The records leave that unsure.
    Unsure(Unsure),
}

/// A stop to ask of, as its two records read.
#[derive(Debug)]
pub(super) struct Stop {
    /// The id its resume is sent by, which is the pause's.
    pub(super) id: String,
    /// The stop's own record, giving that id.
    pub(super) said: Value,
    /// What its press paused.
    pub(super) paused: Value,
}

/// The stop kept under `name` beneath `state` and what its press
/// paused, where the stop stands, is this machine's own press and has
/// no pause undone. A stop's record that gives no id is given the
/// pause's, as a resume gives it, so a machine asked is sent the stop
/// by the id its resume is sent by.
///
/// # Errors
///
/// Why there is none to ask of ([`NoStop`]).
pub(super) fn read(state: &Path, name: &str) -> Result<Stop, NoStop> {
    let at = |folder: &str| state.join(folder).join(format!("{name}.json"));
    let (stop, pause) = (at("stops"), at(PAUSED));
    let unsure = |why: Unsure| Err(NoStop::Unsure(why));
    let said = kept(&stop);
    // The pause ahead of what the stop reads as: a stop that reads
    // as resumed, isn't there or can't be read says nothing of a
    // machine named in a pause no resume of it can read.
    let paused = match kept(&pause) {
        Ok(Some(paused)) => paused,
        Ok(None) => return unsure(Unsure::Gone(pause)),
        Err(why) => {
            let (path, why) = match said {
                Err(why) => (stop, why),
                Ok(_) => (pause, why),
            };
            return unsure(Unsure::Unread { path, why });
        }
    };
    let Some(id) = paused["id"].as_str().filter(|id| file_of(id) == name) else {
        return unsure(Unsure::Nameless(pause));
    };
    // An undone pause ahead of the stop's own unread: its undo had
    // each machine named in it, whatever the stop reads as since.
    if !paused["undone"].is_null() {
        return Err(NoStop::Ended);
    }
    let said = match said {
        Ok(said) => said,
        Err(why) => return unsure(Unsure::Unread { path: stop, why }),
    };
    let Some(mut said) = said.filter(stands) else {
        return Err(NoStop::Ended);
    };
    match said["id"].as_str() {
        Some(own) if own != id => return Err(NoStop::Ended),
        Some(_) => {}
        None => said["id"] = json!(id),
    }
    let id = id.to_owned();
    Ok(Stop { id, said, paused })
}

/// The stop kept under `name` beneath `state` and what its press
/// paused, where there is one to ask of ([`read`]); none otherwise,
/// whatever the reason. The carrier reads whom the road is to ask by
/// this (src/pause/carry/every.rs), so it counts and tells of none
/// the road would ask nothing.
pub(super) fn standing(state: &Path, name: &str) -> Option<Stop> {
    read(state, name).ok()
}

/// The record kept at `path`; none where nothing is there, the
/// machine itself saying so.
///
/// # Errors
///
/// Why what is there can't be read as a record: it isn't to be
/// opened, in the machine's words, is no JSON, in the reader's, or
/// is JSON that is no object.
fn kept(path: &Path) -> Result<Option<Value>, String> {
    // One not there holds no record, and its caller says what that
    // comes to; any other failure is said as one that can't be read.
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(record) if record.is_object() => Ok(Some(record)),
            Ok(_) => Err("it is JSON and no record".to_owned()),
            Err(why) => Err(format!("it holds no record: {why}")),
        },
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(why.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::{NoStop, Unsure, read, standing};
    use crate::pause::PAUSED;

    /// Why a record that is torn can't be read, in the reader's words.
    fn torn_why() -> String {
        let why = serde_json::from_str::<Value>("{").expect_err("no JSON");
        format!("it holds no record: {why}")
    }

    /// Why one that is JSON and no object can't.
    const NO_RECORD: &str = "it is JSON and no record";

    /// A state folder of this test's own, named after `test`, holding
    /// a pause's folder and one of stops and nothing a run cut short
    /// left.
    fn state_of(test: &str) -> PathBuf {
        let state = std::env::temp_dir().join(format!("pineapple-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(state.join(PAUSED)).expect("a pause's folder");
        fs::create_dir_all(state.join("stops")).expect("a folder of stops");
        state
    }

    /// Keeps `record` in `folder` beneath `state` under the name
    /// `n-1`, as its text where it is a string, and nothing there
    /// where it is null.
    fn keep(state: &Path, folder: &str, record: &Value) {
        let path = state.join(folder).join("n-1.json");
        if record.is_null() {
            let _ = fs::remove_file(path);
            return;
        }
        let text = record
            .as_str()
            .map_or_else(|| record.to_string(), str::to_owned);
        fs::write(path, text).expect("a record");
    }

    /// What is read of the stop kept under `n-1` beneath `state`,
    /// without the records.
    fn found(state: &Path) -> Result<(), NoStop> {
        read(state, "n-1").map(|_| ())
    }

    /// That the record at `path` couldn't be read, and `why`.
    fn unread(path: &Path, why: &str) -> Result<(), NoStop> {
        Err(NoStop::Unsure(Unsure::Unread {
            path: path.to_owned(),
            why: why.to_owned(),
        }))
    }

    #[test]
    fn a_stop_is_one_to_ask_of_where_it_stands_as_its_pauses_own_with_no_pause_undone() {
        let state = state_of("both-standing");
        let whole = json!({"id": "n-1", "at": 1, "machines": []});
        let resumed = json!({"id": "n-1", "at": 1, "resumed": {"at": 2, "by": "joel"}});
        let rows = [
            (
                "its own",
                json!({"id": "n-1", "at": 1}),
                whole.clone(),
                Ok(()),
            ),
            ("no id", json!({"at": 1}), whole.clone(), Ok(())),
            (
                "another's",
                json!({"id": "n-2", "at": 1}),
                whole.clone(),
                Err(NoStop::Ended),
            ),
            ("resumed", resumed, whole.clone(), Err(NoStop::Ended)),
            ("not there", Value::Null, whole, Err(NoStop::Ended)),
            (
                "flattened",
                json!({"id": "n-1", "at": 1}),
                json!({"id": "n:1", "at": 1, "machines": []}),
                Err(NoStop::Ended),
            ),
            (
                "undone",
                json!({"id": "n-1", "at": 1}),
                json!({"id": "n-1", "at": 1, "undone": 3}),
                Err(NoStop::Ended),
            ),
            (
                "undone, a torn stop",
                json!("{"),
                json!({"id": "n-1", "at": 1, "undone": 3}),
                Err(NoStop::Ended),
            ),
        ];

        for (case, said, paused, wanted) in rows {
            keep(&state, "stops", &said);
            keep(&state, PAUSED, &paused);
            assert_eq!(
                found(&state),
                wanted,
                "{case}: the stop's own record, and one that gives no id, is the stop \
                 to ask of; another stop's under its name is none of it, as a resume \
                 reads it, nor is one resumed, one that isn't there, one whose id is \
                 the pause's only as a file's name flattens it, or one whose pause \
                 is undone, though the stop's own record can't be read by then: each \
                 is ended beside a pause that names it, which the undo by that pause \
                 answers for"
            );
        }
        keep(&state, "stops", &json!({"at": 1}));
        keep(
            &state,
            PAUSED,
            &json!({"id": "n:1", "at": 1, "machines": []}),
        );
        assert_eq!(
            standing(&state, "n-1").map(|stop| (stop.id, stop.said["id"].clone())),
            Some(("n:1".to_owned(), json!("n:1"))),
            "one that gives no id is given the pause's, as a resume gives it, and \
             not the name its file flattens that to, so a machine is sent the \
             stop by the id its resume is sent by"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_pause_no_resume_of_the_stop_reads_is_said_by_its_path_whatever_the_stop_reads_as() {
        let state = state_of("both-nameless");
        let pause = state.join(PAUSED).join("n-1.json");
        let stands = json!({"id": "n-1", "at": 1});
        let resumed = json!({"id": "n-1", "at": 1, "resumed": {"at": 2, "by": "joel"}});
        let torn = json!("{");
        let nameless = || Err(NoStop::Unsure(Unsure::Nameless(pause.clone())));
        let gone = || Err(NoStop::Unsure(Unsure::Gone(pause.clone())));
        let rows = [
            (
                "no id",
                stands.clone(),
                json!({"at": 1, "machines": []}),
                nameless(),
            ),
            (
                "another's id",
                stands.clone(),
                json!({"id": "n-2", "at": 1, "machines": []}),
                nameless(),
            ),
            ("empty", stands.clone(), json!({}), nameless()),
            (
                "another's id, the stop's too",
                json!({"id": "n-2", "at": 1}),
                json!({"id": "n-2", "at": 1, "machines": []}),
                nameless(),
            ),
            ("empty, resumed", resumed.clone(), json!({}), nameless()),
            ("empty, no stop", Value::Null, json!({}), nameless()),
            ("empty, a torn stop", torn.clone(), json!({}), nameless()),
            (
                "another's id, undone",
                torn.clone(),
                json!({"id": "n-2", "at": 1, "undone": 3}),
                nameless(),
            ),
            ("gone", stands, Value::Null, gone()),
            ("gone, resumed", resumed, Value::Null, gone()),
            ("gone, no stop", Value::Null, Value::Null, gone()),
            ("gone, a torn stop", torn, Value::Null, gone()),
        ];

        for (case, said, paused, wanted) in rows {
            keep(&state, "stops", &said);
            keep(&state, PAUSED, &paused);
            assert_eq!(
                found(&state),
                wanted,
                "{case}: a pause that gives no id, or another than its file is named \
                 by, undone or not, and one that isn't there, is one no resume of the \
                 stop finds a \
                 machine by, so nothing is asked under it and it is said by its \
                 path, though the stop's own record reads as resumed, isn't there \
                 or can't be read: a resume marks the stop first and undoes by the \
                 pause after, and the pause's loss is the half no mending of the \
                 stop's record lifts"
            );
        }
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_record_there_that_reads_as_none_is_unread_the_stops_own_said_first() {
        let state = state_of("both-unread");
        let (stop, pause) = (
            state.join("stops/n-1.json"),
            state.join(PAUSED).join("n-1.json"),
        );
        let whole = json!({"id": "n-1", "at": 1, "machines": []});
        let resumed = json!({"id": "n-1", "at": 1, "resumed": {"at": 2, "by": "joel"}});
        let torn = json!("{");
        let why = torn_why();
        let rows = [
            (
                "a torn stop",
                torn.clone(),
                whole.clone(),
                unread(&stop, &why),
            ),
            (
                "a stop that is a list",
                json!([]),
                whole.clone(),
                unread(&stop, NO_RECORD),
            ),
            (
                "a stop that is a number",
                json!(1),
                whole.clone(),
                unread(&stop, NO_RECORD),
            ),
            (
                "a torn pause",
                whole.clone(),
                torn.clone(),
                unread(&pause, &why),
            ),
            (
                "a pause that is a list",
                whole.clone(),
                json!([]),
                unread(&pause, NO_RECORD),
            ),
            (
                "neither reads",
                json!([]),
                torn.clone(),
                unread(&stop, NO_RECORD),
            ),
            (
                "a torn pause, resumed",
                resumed,
                torn.clone(),
                unread(&pause, &why),
            ),
            (
                "a torn pause, no stop",
                Value::Null,
                torn,
                unread(&pause, &why),
            ),
        ];

        for (case, said, paused, wanted) in rows {
            keep(&state, "stops", &said);
            keep(&state, PAUSED, &paused);
            assert_eq!(
                found(&state),
                wanted,
                "{case}: a record that is there and no JSON, or JSON and no object, \
                 says nothing of its stop, so it is said by its path with why, the \
                 stop's own and its own reason where neither reads, and the pause's \
                 though the stop beside it reads as resumed or isn't there"
            );
        }
        keep(&state, PAUSED, &Value::Null);
        fs::create_dir(&pause).expect("a folder in its place");
        keep(&state, "stops", &whole);
        assert_eq!(
            found(&state),
            unread(&pause, "Is a directory (os error 21)"),
            "as is one there that isn't to be opened as a record, in the \
             machine's words"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
