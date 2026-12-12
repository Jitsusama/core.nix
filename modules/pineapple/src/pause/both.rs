//! The two records a stop on everything pressed here is kept by, read
//! as one: the stop's own, under `stops/`, and what its press paused,
//! under the pause's folder, each by the stop's file name. The
//! press's later road asks by them (src/pause/later.rs), and the
//! carrier reads by them whom that road is to ask
//! (src/pause/carry/every.rs), so each takes a record's state the same
//! way: a stop to ask of, one that is its resume's and nothing more
//! is noted of, or records that don't say which ([`Unsure`]).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::carry::stands;
use super::{PAUSED, file_of};

/// Why the two records don't say whether a stop was resumed, or
/// leave a resume no machine to undo by them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unsure {
    /// The record at this path is there and can't be read: not to be
    /// opened, no JSON, or JSON that is no object, as the stops'
    /// keeper reads one (src/record.rs). The stop's own is said ahead
    /// of what its press paused, and either whatever the other reads
    /// as: a machine named as asked in a pause that can't be read is
    /// undone by nothing, though the stop beside it was resumed.
    Unread(PathBuf),
    /// What the press paused, kept at this path, isn't there beside
    /// a stop's record that stands. As a look begins that is a stop
    /// pressed on another machine, or one whose press kept none, so
    /// nothing here asks by it. Once a machine was named in it as
    /// asked, no resume has that machine to undo.
    Gone(PathBuf),
    /// What the press paused, kept at this path, gives no id, or
    /// another than its file is named by, beside a stop's record
    /// that stands: no resume reads such a pause (`read_paused`), so
    /// a machine asked under it would be stopped with nothing to
    /// undo it, and what is noted of it is written by that id.
    Nameless(PathBuf),
}

/// Why there is no stop to ask of under a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoStop {
    /// Both records read, and the stop's own isn't there, is resumed
    /// or gives another id than the pause's, which is none of this
    /// stop as a resume reads it (src/pause/undoing.rs), or its pause
    /// is undone: what follows is its resume's.
    Ended,
    /// The records don't say.
    Unsure(Unsure),
}

/// The stop kept under `name` beneath `state` and what its press
/// paused, where the stop stands, is this machine's own press and has
/// no pause undone. A stop's record that gives no id is given the
/// pause's, as a resume gives it, so a machine asked is sent the stop
/// by its name.
///
/// # Errors
///
/// Why there is none to ask of ([`NoStop`]).
pub(super) fn read(state: &Path, name: &str) -> Result<(Value, Value), NoStop> {
    let at = |folder: &str| state.join(folder).join(format!("{name}.json"));
    let (stop, pause) = (at("stops"), at(PAUSED));
    let unsure = |why: Unsure| Err(NoStop::Unsure(why));
    let Ok(said) = kept(&stop) else {
        return unsure(Unsure::Unread(stop));
    };
    let Ok(paused) = kept(&pause) else {
        return unsure(Unsure::Unread(pause));
    };
    let Some(mut said) = said.filter(stands) else {
        return Err(NoStop::Ended);
    };
    let Some(paused) = paused else {
        return unsure(Unsure::Gone(pause));
    };
    let Some(id) = paused["id"].as_str().filter(|id| file_of(id) == name) else {
        return unsure(Unsure::Nameless(pause));
    };
    match said["id"].as_str() {
        Some(own) if own != id => return Err(NoStop::Ended),
        Some(_) => {}
        None => said["id"] = json!(id),
    }
    if paused["undone"].is_null() {
        Ok((said, paused))
    } else {
        Err(NoStop::Ended)
    }
}

/// The stop kept under `name` beneath `state` and what its press
/// paused, where there is one to ask of ([`read`]); none otherwise,
/// whatever the reason. The carrier reads whom the road is to ask by
/// this (src/pause/carry/every.rs), so it counts and tells of none
/// the road would ask nothing.
pub(super) fn standing(state: &Path, name: &str) -> Option<(Value, Value)> {
    read(state, name).ok()
}

/// The record kept at `path`; none where nothing is there, the
/// machine itself saying so.
///
/// # Errors
///
/// That what is there can't be read as a record: it isn't to be
/// opened, is no JSON, or is JSON that is no object.
fn kept(path: &Path) -> Result<Option<Value>, ()> {
    // One not there holds no record, and its caller says what that
    // comes to; any other failure is said as one that can't be read.
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(record) if record.is_object() => Ok(Some(record)),
            _ => Err(()),
        },
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::{NoStop, Unsure, read, standing};
    use crate::pause::PAUSED;

    /// A state folder of this test's own, named after `test`, holding
    /// a pause's folder and one of stops.
    fn state_of(test: &str) -> PathBuf {
        let state = std::env::temp_dir().join(format!("pineapple-{test}-{}", std::process::id()));
        fs::create_dir_all(state.join(PAUSED)).expect("a pause's folder");
        fs::create_dir_all(state.join("stops")).expect("a folder of stops");
        state
    }

    /// Keeps `record` in `folder` beneath `state` under the name
    /// `n-1`, as its text where it is a string.
    fn keep(state: &Path, folder: &str, record: &Value) {
        let text = record
            .as_str()
            .map_or_else(|| record.to_string(), str::to_owned);
        fs::write(state.join(folder).join("n-1.json"), text).expect("a record");
    }

    #[test]
    fn a_record_under_a_stops_name_that_gives_another_stops_id_is_no_stop_to_ask() {
        let state = state_of("both-standing");
        keep(
            &state,
            PAUSED,
            &json!({"id": "n-1", "at": 1, "machines": []}),
        );
        let mut found = Vec::new();

        for said in [
            json!({"id": "n-1", "at": 1}),
            json!({"at": 1}),
            json!({"id": "n-2", "at": 1}),
            json!({"id": "n-1", "at": 1, "resumed": {"at": 2, "by": "joel"}}),
        ] {
            keep(&state, "stops", &said);
            found.push(read(&state, "n-1").map(|_| ()));
        }

        assert_eq!(
            found,
            vec![Ok(()), Ok(()), Err(NoStop::Ended), Err(NoStop::Ended)],
            "the stop's own record, and one that gives no id, is the stop to ask; \
             another stop's under its name is none of it, as a resume reads it, \
             and neither is one resumed"
        );
        keep(&state, "stops", &json!({"at": 1}));
        assert_eq!(
            standing(&state, "n-1").map(|(said, _)| said["id"].clone()),
            Some(json!("n-1")),
            "one that gives no id is given the stop's, so what a machine is \
             sent names the stop"
        );
        keep(
            &state,
            PAUSED,
            &json!({"id": "n:1", "at": 1, "machines": []}),
        );
        keep(&state, "stops", &json!({"id": "n-1", "at": 1}));
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            Err(NoStop::Ended),
            "and one whose id is the pause's only as a file's name flattens it \
             is none of this stop, as its resume would read it"
        );
        keep(&state, PAUSED, &json!({"id": "n-1", "at": 1, "undone": 3}));
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            Err(NoStop::Ended),
            "nor is a stop whose pause is undone one to ask"
        );
        fs::remove_file(state.join("stops/n-1.json")).expect("the stop taken away");
        keep(
            &state,
            PAUSED,
            &json!({"id": "n-1", "at": 1, "machines": []}),
        );
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            Err(NoStop::Ended),
            "nor one whose own record isn't there, the machine itself saying so"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_pause_no_resume_reads_beside_a_stop_that_stands_is_said_by_its_path() {
        let state = state_of("both-nameless");
        let pause = state.join(PAUSED).join("n-1.json");
        keep(&state, "stops", &json!({"id": "n-1", "at": 1}));
        let nameless = [
            json!({"at": 1, "machines": []}),
            json!({"id": "n-2", "at": 1, "machines": []}),
            json!({}),
        ];

        let found: Vec<_> = nameless
            .iter()
            .map(|paused| {
                keep(&state, PAUSED, paused);
                read(&state, "n-1").map(|_| ())
            })
            .collect();

        assert_eq!(
            found,
            vec![Err(NoStop::Unsure(Unsure::Nameless(pause.clone()))); 3],
            "a pause that gives no id, or another than its file is named by, is \
             one no resume reads, so nothing is asked under it and it is said by \
             its path"
        );
        keep(
            &state,
            PAUSED,
            &json!({"id": "n-2", "at": 1, "machines": []}),
        );
        keep(&state, "stops", &json!({"id": "n-2", "at": 1}));
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            Err(NoStop::Unsure(Unsure::Nameless(pause.clone()))),
            "though the stop's record beside it gives that pause's id"
        );
        fs::remove_file(&pause).expect("the pause taken away");
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            Err(NoStop::Unsure(Unsure::Gone(pause))),
            "and a pause that isn't there beside a stop that stands is said so, \
             as of a stop pressed on another machine"
        );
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
        let unread = |path: &Path| Err(NoStop::Unsure(Unsure::Unread(path.to_owned())));
        let rows = [
            ("a torn stop", json!("{"), whole.clone(), unread(&stop)),
            ("a stop no object", json!([]), whole.clone(), unread(&stop)),
            ("a stop no object", json!(1), whole.clone(), unread(&stop)),
            ("a torn pause", whole.clone(), json!("{"), unread(&pause)),
            (
                "a pause no object",
                whole.clone(),
                json!([]),
                unread(&pause),
            ),
            ("both torn", json!("{"), json!("{"), unread(&stop)),
            ("a torn pause, resumed", resumed, json!("{"), unread(&pause)),
        ];

        for (case, said, paused, wanted) in rows {
            keep(&state, "stops", &said);
            keep(&state, PAUSED, &paused);
            assert_eq!(
                read(&state, "n-1").map(|_| ()),
                wanted,
                "{case}: a record that is there and no JSON, or JSON and no object, \
                 says nothing of its stop, so it is said by its path, the stop's own \
                 first, and the pause's though the stop beside it reads as resumed"
            );
        }
        fs::remove_file(&stop).expect("the stop taken away");
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            unread(&pause),
            "and the pause's though the stop's own isn't there"
        );
        fs::remove_file(&pause).expect("the pause taken away");
        fs::create_dir(&pause).expect("a folder in its place");
        keep(&state, "stops", &whole);
        assert_eq!(
            read(&state, "n-1").map(|_| ()),
            unread(&pause),
            "as is one there that isn't to be opened as a record"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
