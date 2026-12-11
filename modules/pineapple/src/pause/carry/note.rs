//! What is noted of each stop given to other machines, one file for
//! each stop under the state folder's `carried/`: what each machine
//! holds of it, and the stamp the next copy of it is sent after.
//!
//! A machine's node orders the copies of one stop by when each says it
//! was sent (`node.rs`), and this machine is the only one that sends a
//! stop it heard, so the order a node needs is the order the copies
//! were put in here. The clock gives that only while it never steps
//! back. So the copies of one give are stamped no sooner than now and
//! later than the last put for their stop before it, and that stamp
//! is noted before the first is put, beside each machine it is put to
//! that the note didn't name:
//! a restart while the give runs finds each owed whatever follows, and
//! the next copy stamped later than one that may still land. Until
//! its give answers, a machine the note didn't name is noted as
//! asked, which says only that it may hold the stop: nothing has
//! failed there, so no row names it as lacking the stop. A give cut
//! off leaves it so, and the look after gives it the stop again, or,
//! where it waits untried after another stop failed there, notes it
//! as lacking this one as any waiting machine is.
//!
//! Three things can still have a copy stamped sooner than one put
//! before it, each only where the clock has stepped back as well. A
//! restart inside a give of more lots than one, after a later lot's
//! put: the note holds the first lot's stamp until the give answers.
//! A note that couldn't be written before the put, which goes ahead
//! all the same, a stop waiting on no disk: the stamp is then in this
//! daemon's memory alone, and a restart reads the older one. And a
//! note lost, which leaves the clock alone to order by, as does one
//! forgotten once every machine took its stop's end, for a stop said
//! again under that name. The note is put in place unsynced, for the
//! same reason, a disk being slowest when agents write hardest: so a
//! power loss may put back the note from before a give, with its
//! older stamp, as well as none. In each a keep is refused until it
//! is stamped no sooner than the copy the node holds, which each
//! minute's try raises by one, or by as much as the clock has moved.
//!
//! A note's silence about a machine proves nothing was put there
//! only to the daemon that saw its stop begin: a note lost, torn or
//! put back is silent too. So a machine is noted as [`lacking`] a
//! stop for certain only by what the daemon holds in mind
//! ([`Begun`]), and one noted so is noted as asked again before its
//! next give is put. What that leaves: a power loss within moments
//! of such a give landing may put back the note that says the
//! machine lacks the stop, and a resume before the next give lands
//! then lets go a machine that holds it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::reach::Reached;
use super::{CARRIED, Carried, Gift};

/// What is noted of one stop.
#[derive(Clone, Debug, Default)]
pub(super) struct Note {
    /// What each machine holds of it: the record as it was last given,
    /// null for one that may hold it or not, a give of the stop or
    /// its resume, or an end that may have landed or was refused,
    /// having failed where no copy was noted and it may have landed
    /// or something was put before, or a give cut off having left the
    /// machine asked and waiting untried, [`some_copy`] for one known
    /// to hold a copy whose stop, resume or such an end failed,
    /// [`lacking`] for one that holds nothing of it for certain, and
    /// [`asking`] for one whose give, or whose end, hasn't answered.
    pub(super) machines: Vec<(Reached, Value)>,
    /// The stamp its next copy is sent after, in milliseconds: when
    /// the latest copy put to a node says it was sent, or later, a
    /// stamp being noted before its put, whether or not that lands.
    /// Nought where none is noted, as in a note from before copies
    /// were ordered so. The file's header says how it can fall behind
    /// a copy.
    pub(super) sent: u64,
}

impl Note {
    /// What is noted under `state` of the stop `name`; nothing where no
    /// note is kept or it can't be read.
    pub(super) fn read(state: &Path, name: &str) -> Self {
        // No note there says the stop was given to no machine. One
        // that can't be read, or is torn, is taken the same way, the
        // cautious reading while its stop stands, since each machine
        // listed is then given it again, and noted afresh, so what
        // the unread note held is lost with it: its stamp, and each
        // machine it named that is listed no longer. A resume or an
        // end finds no machine to go to, and the copies given stand,
        // until the note reads again.
        let kept = fs::read_to_string(state.join(CARRIED).join(format!("{name}.json")))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let Some(kept) = kept else {
            return Self::default();
        };
        Self {
            machines: kept["machines"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|one| Some((Reached::from_kept(one)?, one.get("holds")?.clone())))
                .collect(),
            sent: kept["sent"].as_u64().unwrap_or_default(),
        }
    }

    /// Notes this of the stop `name` under `state`, written whole and
    /// renamed into place.
    pub(super) fn keep(&self, state: &Path, name: &str) -> io::Result<()> {
        let folder = state.join(CARRIED);
        fs::create_dir_all(&folder)?;
        let machines: Vec<Value> = self
            .machines
            .iter()
            .map(|(reached, holds)| {
                let mut one = reached.kept();
                one["holds"] = holds.clone();
                one
            })
            .collect();
        let path = folder.join(format!("{name}.json"));
        let written = beside(&path);
        let note = json!({ "machines": machines, "sent": self.sent });
        fs::write(&written, format!("{note:#}\n"))?;
        fs::rename(&written, &path)
    }

    /// Lets go each machine noted as [`lacking`] the stop, to which
    /// no resume or end of it is owed, and answers whether any was.
    pub(super) fn let_go_lacking(&mut self) -> bool {
        let before = self.machines.len();
        let lacks = lacking();
        self.machines.retain(|(_, holds)| *holds != lacks);
        self.machines.len() != before
    }

    /// What `machine` is noted as holding, null or [`asking`] for one
    /// that may hold the stop or not, [`lacking`] for one that
    /// doesn't; nothing for one the note doesn't name.
    pub(super) fn holds(&self, machine: &str) -> Option<&Value> {
        self.machines
            .iter()
            .find(|(reached, _)| reached.machine == machine)
            .map(|(_, holds)| holds)
    }
}

/// What a machine is noted as holding from before a stop, or its end,
/// is put to it until that answers: nothing any record equals, so it
/// is given the stop again, and whatever follows, should the give be
/// cut off, or the same record be kept here again after an end that
/// was, and not null, since nothing has failed there for a row to tell.
/// It says so only where the note took its write before the put: one
/// that couldn't be written leaves a restart what was noted before.
/// One left so by a give that was cut off, and waiting untried since,
/// is noted as null in its place (`give_each`).
pub(super) fn asking() -> Value {
    json!("asking")
}

/// What a machine is noted as holding that lacks the stop for
/// certain: nothing of this stop was ever put there that can have
/// landed ([`Begun`]), its first give having never reached its node
/// or never started here, or the machine having waited untried
/// since another stop failed there. A run that mycelium says never
/// ran leaves no machine noted so: a link that dropped as the run
/// began may have lost its word that it did, with the stop written.
/// It is owed the stop while that stands and nothing after: a
/// resume or an end lets it go unasked, where one noted as null is
/// asked each, a keep its node would write though it never held the
/// stop. A daemon from before this reads it as nothing any record
/// equals, so it gives the stop again, and its resume and end too,
/// and its row names the machine only once a give of its own has
/// failed there.
pub(super) fn lacking() -> Value {
    json!("lacking")
}

/// The stops this daemon saw begin, and each machine it has put one
/// to since: what tells a machine a note doesn't name as never put
/// the stop, which alone leaves it [`lacking`] the stop for certain,
/// from one whose note was lost, torn or put back. Kept in memory
/// only: after a restart no stop kept here already is known to have
/// begun, so a machine its note doesn't name is read as one that may
/// hold it, the cautious reading, and is owed its resume and its end.
#[derive(Debug, Default)]
pub(super) struct Begun {
    /// The stops kept here at the last look, by name; none before
    /// the first, which sees no stop begin.
    kept: Option<BTreeSet<String>>,
    /// Each stop first kept here between two looks, by name, with
    /// each machine a put of it has begun to.
    since: BTreeMap<String, BTreeSet<String>>,
}

impl Begun {
    /// Takes in the `stops` kept here at a look: each not kept at
    /// the look before began since, with nothing put anywhere, and
    /// one kept here no longer is forgotten.
    pub(super) fn look(&mut self, stops: &[(String, Value)]) {
        let names: BTreeSet<String> = stops.iter().map(|(name, _)| name.clone()).collect();
        for name in self.kept.iter().flat_map(|kept| names.difference(kept)) {
            self.since.insert(name.clone(), BTreeSet::new());
        }
        self.since.retain(|name, _| names.contains(name));
        self.kept = Some(names);
    }

    /// Whether nothing of the stop kept under `name` was ever put to
    /// `machine`, for certain: this daemon saw the stop begin and
    /// has begun no put of it there.
    pub(super) fn unput(&self, name: &str, machine: &str) -> bool {
        let unput = |put: &BTreeSet<String>| !put.contains(machine);
        self.since.get(name).is_some_and(unput)
    }

    /// Notes that a put of the stop kept under `name` begins to each
    /// of `machines`.
    pub(super) fn put(&mut self, name: &str, machines: &[Reached]) {
        if let Some(put) = self.since.get_mut(name) {
            put.extend(machines.iter().map(|one| one.machine.clone()));
        }
    }
}

/// What a machine is noted as holding where it is known to hold a
/// copy of the stop that may be none of the records kept here: an
/// object, as any copy held is noted, that no record equals, so the
/// machine is given the stop again where it stands, is named until
/// then as lacking it ([`unreached`]), and is warned of as one whose
/// copy may stand should it answer that the act isn't for it
/// (src/pause/carry/left.rs).
pub(super) fn some_copy() -> Value {
    json!({})
}

/// What a machine is noted as holding once a give failed there,
/// having been noted as holding `before`: a stop or a resume,
/// whether it never left here or the machine answered it couldn't
/// and may still have written it, and an end, only one that may have
/// landed or that the machine's
/// node refused (`take_away`). It is noted as holding something no
/// record equals, given again and given whatever follows:
/// [`some_copy`] where it was known to hold a copy, which it holds
/// still, standing, resumed or ended, so an answer after it that the
/// act isn't for the machine still warns that a copy may stand; and
/// null otherwise, one noted as [`lacking`] among them, since this
/// give may have landed; but where its caller knows nothing was left
/// there and nothing put before, it notes the machine as [`lacking`].
/// Each names it as lacking the stop
/// ([`unreached`]): the copy held may be a resumed one, and a row
/// saying agents there may not have stopped errs on the side of
/// telling. What isn't kept: a machine noted as [`asking`] while its
/// end is put says no more of what it held, so a restart inside that
/// put has an answer after it, that the act isn't for the machine,
/// told plainly.
pub(super) fn after_failing(before: Option<&Value>) -> Value {
    if before.is_some_and(Value::is_object) {
        some_copy()
    } else {
        Value::Null
    }
}

/// Forgets what is noted of the stop `name`, once no machine holds it,
/// and what a write of its note that failed left beside it, which no
/// write after this would put in place.
pub(super) fn forget(state: &Path, name: &str) -> io::Result<()> {
    let note = state.join(CARRIED).join(format!("{name}.json"));
    // Nothing reads it: there or not, the note is forgotten below.
    let _ = fs::remove_file(beside(&note));
    match fs::remove_file(note) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Where the note at `path` is written before it is renamed into
/// place, and so what a write of it that failed leaves beside it.
fn beside(path: &Path) -> PathBuf {
    path.with_extension("new")
}

/// Each machine that couldn't take the stop kept here under `name` when
/// last given it, by name, so Joel's row can say his agents there may
/// not have stopped, whether it may hold the stop or lacks it for
/// certain, one noted as holding some copy (`{}`) among them, which
/// may be a resumed one; none once each has taken it, and none whose
/// give is still running, or was cut off and is tried again at the
/// next look, where nothing has failed.
#[must_use]
pub fn unreached(state: &Path, name: &str) -> Vec<String> {
    let mut machines: Vec<String> = Note::read(state, name)
        .machines
        .into_iter()
        .filter(|(_, holds)| holds.is_null() || *holds == lacking() || *holds == some_copy())
        .map(|(reached, _)| reached.machine)
        .collect();
    machines.sort();
    machines.dedup();
    machines
}

/// What a give answers when what each machine was given couldn't be noted:
/// it is kept in memory in the note's place, and written at each look
/// until it can be. A restart before then reads the note as it was, so
/// a machine given the stop since isn't named in it, and the next copy
/// may say it was sent before the last.
pub(super) fn unnoted(name: &str, gift: Gift, error: &io::Error) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: String::new(),
        gift,
        failed: Some(format!(
            "couldn't note what was given under the state folder's {CARRIED}/, so it is \
             kept in mind until that takes a write, and a restart before then may leave a \
             stop, a resume or an end ungiven, or a copy refused as sent before the last: \
             {error}"
        )),
        by_hand: None,
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;

    use serde_json::{Value, json};

    use super::{
        Begun, CARRIED, Note, after_failing, asking, beside, forget, lacking, some_copy, unreached,
    };
    use crate::pause::reach::Reached;

    #[test]
    fn a_stop_is_known_to_have_begun_between_two_looks_and_unput_until_a_put_of_it_begins() {
        let stop = |name: &str| (name.to_owned(), json!({}));
        let mut begun = Begun::default();
        begun.look(&[stop("old")]);
        begun.look(&[stop("old"), stop("new")]);
        let seen = (begun.unput("old", "room"), begun.unput("new", "room"));
        let room = [Reached {
            machine: "room".to_owned(),
            realm: None,
            asked: false,
        }];
        begun.put("old", &room);
        begun.put("new", &room);
        let put = (begun.unput("new", "room"), begun.unput("new", "mac"));
        begun.look(&[stop("old")]);
        assert_eq!(
            (seen, put, begun.since.len()),
            ((false, true), (false, true), 0),
            "a stop kept at the first look isn't known to have begun, and one kept \
             since is, with nothing put to a machine until a put to it begins; a \
             stop kept here no longer is forgotten"
        );
    }

    #[test]
    fn only_a_give_that_failed_where_a_copy_was_held_is_noted_as_a_copy() {
        let record = json!({ "id": "n-1.5" });
        let (asked, copy, lacks) = (asking(), some_copy(), lacking());
        let noted = [
            (Some(&record), json!({})),
            (Some(&copy), json!({})),
            (Some(&Value::Null), Value::Null),
            (Some(&asked), Value::Null),
            (Some(&lacks), Value::Null),
            (None, Value::Null),
        ];

        for (before, after) in noted {
            assert_eq!(
                after_failing(before),
                after,
                "a give failing at a machine noted as holding {before:?}: only where a \
                 copy was known held is one left noted, which a later answer that the \
                 act isn't for the machine warns of; anything else is noted as null"
            );
        }
    }

    #[test]
    fn a_machine_noted_as_holding_a_copy_no_record_equals_is_named_as_lacking_the_stop() {
        let state = std::env::temp_dir().join(format!("pineapple-note-row-{}", std::process::id()));
        let machine = |name: &str| Reached {
            machine: name.to_owned(),
            realm: None,
            asked: false,
        };
        let note = Note {
            machines: vec![
                (machine("resumed"), some_copy()),
                (machine("never"), lacking()),
                (machine("failed"), Value::Null),
                (machine("asked"), asking()),
                (machine("holds"), json!({ "id": "n-1.5" })),
            ],
            sent: 1,
        };
        note.keep(&state, "n-1.5").expect("a note");

        assert_eq!(
            unreached(&state, "n-1.5"),
            vec![
                "failed".to_owned(),
                "never".to_owned(),
                "resumed".to_owned()
            ],
            "the row names the machine whose give failed, the one lacking the stop \
             for certain and the one holding a copy that may be a resumed one, and \
             neither the one still asked nor the one holding the record"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn forgetting_a_note_takes_away_what_a_failed_write_of_it_left_beside_it() {
        let state = std::env::temp_dir().join(format!("pineapple-note-{}", std::process::id()));
        let folder = state.join(CARRIED);
        fs::create_dir_all(&folder).expect("a folder for notes");
        fs::write(folder.join("n-1.5.json"), "{}").expect("a note");
        fs::write(beside(&folder.join("n-1.5.json")), "{").expect("what a failed write of it left");
        fs::write(folder.join("m.new"), "{").expect("what one of another stop's left");

        let forgotten = forget(&state, "n-1.5").is_ok();

        let left: Vec<OsString> = fs::read_dir(&folder)
            .expect("the folder lists")
            .filter_map(|entry| Some(entry.ok()?.file_name()))
            .collect();
        assert_eq!(
            (forgotten, left),
            (true, vec![OsString::from("m.new")]),
            "the note goes, and with it the file a write of it that failed left, \
             which no write after would put in place; another stop's is left alone"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
