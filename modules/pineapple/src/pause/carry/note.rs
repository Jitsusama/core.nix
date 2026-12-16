//! What is noted of each stop given to other machines, one file for
//! each stop under the state folder's `carried/`: what each machine
//! holds of it, by its name in the realm it was given it in, and the
//! stamp the next copy of it is sent after. A pineapple from before
//! a name was noted in each realm, put back over a note that names
//! one in two, reads it by name alone: its next give keeps the first
//! entry and drops the other unasked, so a copy held in that realm
//! stands until a person drops it there by hand, by the words a
//! machine left out is told with (`left.rs`).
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
//! ([`Begun`]), and what a note says in writing of a machine lacking
//! a stop is that daemon's word alone: one started since reads it as
//! a machine that may hold the stop, and owes it the resume and the
//! end ([`Note::doubt`]). So neither a note put back by a power
//! loss nor one that took no write as a later give was put lets go
//! a machine that holds the stop. What that leaves is a stop whose
//! record and note a power loss both took, with a copy landed, and
//! that is heard again under its name once the daemon started since
//! has looked: that daemon sees it begin. And each machine let go
//! is told in the journal, the one line that says a resume or an
//! end was never asked of it. It is told once its look ends, and
//! the note is written without the machine before that, so a
//! restart in between loses the line, as it loses a machine left
//! out its own (`left.rs`): the machine did lack the stop, and
//! nothing says so after.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::one_line;
use super::super::reach::Reached;
use super::kept::{listed, unread_as};
use super::waits::{Key, Place, keyed};
use super::{CARRIED, Carried, Carrier, Gift, Landed, Noted, every};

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
    /// An entry that says nothing of what its machine holds, as none
    /// written here does, is read as null: it may hold the stop.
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
        // that can't be read, is torn, or names in its list what
        // reads as no machine ([`named_in`]) is taken the same way, the
        // cautious reading while its stop stands, since each machine
        // listed is then given it again, and noted afresh, so what
        // the unread note held is lost with it: each machine it named
        // that is listed no longer, and its stamp where it is no JSON
        // or not to be opened. One that is JSON keeps the stamp it
        // names, so the stop given afresh is stamped later than the
        // copies already out. A resume or an
        // end finds no machine to go to, and the copies given stand,
        // until the note reads again: each look says so of a note
        // that is there (`unseen.rs`).
        let kept = fs::read_to_string(state.join(CARRIED).join(format!("{name}.json")))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let Some(kept) = kept else {
            return Self::default();
        };
        Self {
            machines: named_in(&kept).unwrap_or_default(),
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
    /// no resume or end of it is owed, and answers each by name,
    /// with the realm it was found in where it was found in one, as
    /// a give is told of it: the stop was asked of it there, or
    /// never asked of it at all.
    fn let_go_lacking(&mut self) -> Vec<Reached> {
        let lacks = lacking();
        let noted = std::mem::take(&mut self.machines);
        let (gone, kept) = noted.into_iter().partition(|(_, holds)| *holds == lacks);
        self.machines = kept;
        let gone: Vec<(Reached, Value)> = gone;
        gone.into_iter().map(|(one, _)| one).collect()
    }

    /// Reads each machine noted as [`lacking`] the stop that isn't
    /// `vouched` for as one that may hold it, and answers whether
    /// any was: a note says so only on the word of the daemon that
    /// wrote it, which one started since can't take.
    fn doubt(&mut self, vouched: impl Fn(Place<'_>) -> bool) -> bool {
        let lacks = lacking();
        let mut doubted = false;
        for (one, holds) in &mut self.machines {
            if *holds == lacks && !vouched(one.place()) {
                *holds = Value::Null;
                doubted = true;
            }
        }
        doubted
    }

    /// What `machine` is noted as holding in its realm, null or
    /// [`asking`] for one that may hold the stop or not, [`lacking`]
    /// for one that doesn't; nothing for one the note doesn't name
    /// there, whatever it says of the name in another realm: a name
    /// two realms list is one machine with a node in each or two
    /// machines, and nothing here tells which.
    pub(super) fn holds(&self, machine: Place<'_>) -> Option<&Value> {
        self.machines
            .iter()
            .find(|(reached, _)| reached.place() == machine)
            .map(|(_, holds)| holds)
    }
}

/// Each machine `kept`, a note as it is written, names, beside what
/// it holds, one it says nothing of that for being one that may
/// hold the stop. Where it names no list of machines, or an entry
/// of its list reads as no machine, or names a realm that is no
/// text, which read alone would be the machine in no realm, as no
/// note written here does, it answers which instead, the entry by
/// its place in the list, in words a journal line gives
/// (`unseen.rs`): a note is gone by whole or not at all, so that
/// one entry written amiss drops no machine unsaid while the rest
/// are given what they are owed.
fn named_in(kept: &Value) -> Result<Vec<(Reached, Value)>, String> {
    let named = |(nth, one): (usize, &Value)| {
        let nth = nth + 1;
        let realm = &one["realm"];
        let reached =
            Reached::from_kept(one).ok_or_else(|| format!("entry {nth} names no machine"))?;
        if realm.is_null() || realm.is_string() {
            Ok((reached, one["holds"].clone()))
        } else {
            Err(format!("the realm of entry {nth} is no text"))
        }
    };
    let Some(machines) = kept["machines"].as_array() else {
        return Err("no list of machines".to_owned());
    };
    machines.iter().enumerate().map(named).collect()
}

/// Why a note of the stop kept under `name` that is there under
/// `state` reads as none, where it does: not to be read, no JSON,
/// naming no list of machines, which every note written here does,
/// or naming in it what reads as no machine, or a realm that is no
/// text. Such a note is read as naming no machine ([`Note::read`]).
pub(super) fn unread(state: &Path, name: &str) -> Option<String> {
    let note = state.join(CARRIED).join(format!("{name}.json"));
    unread_as(&note, |kept| named_in(kept).err())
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
/// stop. It is the word of the daemon that noted it, taken by no
/// other ([`Note::doubt`]), and is noted as null while the
/// machine's next give is put, which may land. A daemon from before
/// this reads it as nothing any record equals, so it gives the stop
/// again, and its resume and end too, and its row names the machine
/// only once a give of its own has failed there.
pub(super) fn lacking() -> Value {
    json!("lacking")
}

/// The stops this daemon saw begin, and each machine that may hold
/// something of one since: what tells a machine never put a stop,
/// which alone leaves it [`lacking`] the stop for certain, from one
/// whose note was lost, torn or put back. Kept in memory only: after
/// a restart no stop kept here already is known to have begun, so a
/// machine its note doesn't name, or names as lacking it, is read as
/// one that may hold it, the cautious reading, and is owed its
/// resume and its end.
#[derive(Debug, Default)]
pub(super) struct Begun {
    /// Whether a look has yet read which stops are kept here: the
    /// first that does sees none begin.
    looked: bool,
    /// Each name a look found a stop kept under, read or not.
    seen: BTreeSet<String>,
    /// Each stop seen to begin, by name, with each machine a put of
    /// it has begun to, in the realm it was put in, and isn't known
    /// to have left nothing on. It outlasts the stop, whose end is
    /// owed by the same reading, and a stop kept again under the
    /// name, of which it holds as well.
    since: BTreeMap<String, BTreeSet<Key>>,
}

impl Begun {
    /// Takes in the stops kept under `state` at a look. One under a
    /// name no look found before, after a look that read which were
    /// kept, began since, with nothing put anywhere, unless it is
    /// one of Joel's on everything, which its press puts too, or a
    /// note of it is there already or can't be said not to be: what
    /// a note names was put by another's hand. A look that can't
    /// read which stops are kept sees none begin, and a name once
    /// found never begins again, so a record a look couldn't see, as
    /// where the folder wouldn't list, is no new stop when it is
    /// back. A note counts that is held in mind alone, among
    /// `unwritten`, where it took no write. And each stop this look
    /// `read`, which it goes on to give, is found by it whatever the
    /// listing says, so none is given ahead of a look that sees it
    /// begin.
    pub(super) fn look<'a>(
        &mut self,
        state: &Path,
        read: impl Iterator<Item = &'a str>,
        unwritten: &BTreeMap<String, Note>,
    ) {
        let names = listed(&state.join("stops"));
        for name in names.iter().flatten() {
            let note = state.join(CARRIED).join(format!("{name}.json"));
            let unnoted = matches!(note.try_exists(), Ok(false)) && !unwritten.contains_key(name);
            let began = self.looked && !self.seen.contains(name) && !every::is(name) && unnoted;
            if began {
                self.since.insert(name.clone(), BTreeSet::new());
            }
            self.seen.insert(name.clone());
        }
        self.seen.extend(read.map(str::to_owned));
        self.looked |= names.is_ok();
    }

    /// Whether nothing of the stop kept under `name` was ever put to
    /// `machine` in its realm that can have landed, for certain: this
    /// daemon saw the stop begin, and each put of it begun there
    /// since is known to have left nothing.
    pub(super) fn unput(&self, name: &str, machine: Place<'_>) -> bool {
        let unput = |put: &BTreeSet<Key>| !put.contains(&keyed(machine));
        self.since.get(name).is_some_and(unput)
    }

    /// Notes that a put of the stop kept under `name` begins to each
    /// of `machines`.
    pub(super) fn put(&mut self, name: &str, machines: &[Reached]) {
        if let Some(put) = self.since.get_mut(name) {
            put.extend(machines.iter().map(|one| keyed(one.place())));
        }
    }

    /// Notes that the put of the stop kept under `name` begun to
    /// `machine`, where nothing was put before, left nothing there.
    pub(super) fn unmade(&mut self, name: &str, machine: Place<'_>) {
        if let Some(put) = self.since.get_mut(name) {
            put.remove(&keyed(machine));
        }
    }
}

impl Carrier {
    /// Reads `note`, of the stop kept under `name`, as this daemon
    /// can answer for it, before `gift` is given: a machine it says
    /// lacks the stop is one that may hold it unless this daemon
    /// knows nothing was put there ([`Begun`]), and one that does
    /// lack it is owed no resume and no end, so where `gift` is one
    /// it is let go unasked, with a line for the journal that says
    /// it as a give's line that names no words to type says a
    /// machine (`Reached::said`), and what the journal was told of
    /// it failing to take the stop is forgotten
    /// ([`Carrier::take_let_go`]). Answers whether the note changed.
    pub(super) fn vouched(&mut self, note: &mut Note, name: &str, gift: Gift) -> bool {
        let doubted = note.doubt(|machine| self.begun.unput(name, machine));
        if gift == Gift::Stop {
            return doubted;
        }
        let gone = note.let_go_lacking();
        let what = gift.said();
        let let_go = !gone.is_empty();
        for machine in gone {
            self.aside.push(let_go_line(&machine, what, name));
            self.let_go.push((machine, name.to_owned()));
        }
        doubted || let_go
    }

    /// Each machine let go unasked since this was last asked, beside
    /// the name its stop is kept under.
    pub fn take_let_go(&mut self) -> Vec<(Reached, String)> {
        std::mem::take(&mut self.let_go)
    }

    /// Each line told once aside from what a look gave, since this
    /// was last asked: of each machine let go unasked at a resume or
    /// an end, and of one asked a stop whose records left it unsure,
    /// once it answered, that a resume undoes it (`unsure.rs`).
    pub fn take_aside(&mut self) -> Vec<String> {
        std::mem::take(&mut self.aside)
    }
}

/// The journal's line of `machine` let go without `what`, a resume
/// or an end, of the stop kept under `name`.
fn let_go_line(machine: &Reached, what: &str, name: &str) -> String {
    format!(
        "let {} go without {what} {}: nothing of the stop was ever put there, by what \
         this daemon saw since the stop began",
        machine.said(),
        one_line(name, " ")
    )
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
/// first give is still running, or was cut off and is tried again
/// at the next look, where nothing has failed. One that lacked the
/// stop is named through each give put it after.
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
    let failed = format!(
        "the state folder's {CARRIED}/ took no write, so it is kept in mind until that \
         takes one, and a restart before then may leave a stop, a resume or an end \
         ungiven, or a copy refused as sent before the last: {error}"
    );
    of_note(name, gift, Some(failed), Noted::Unwritten)
}

/// What a give answers once what was kept in mind of the stop kept
/// under `name`, its note having taken no write, is kept in mind no
/// longer, and `how`: written, or forgotten with no machine left to
/// name. It ends what [`unnoted`] began: the journal is told where
/// it was told of that, and should the note take no write again
/// within the hour, in the same words, that is told too while the
/// hour's lines of it last (`Told::noted` in `look.rs`).
pub(super) fn noted_since(name: &str, gift: Gift, how: Noted) -> Carried {
    of_note(name, gift, None, how)
}

/// What a give answers of the carrier's own note of the stop kept
/// under `name`, which names no machine: why it took no write, or
/// `how` it is kept in mind no longer.
fn of_note(name: &str, gift: Gift, failed: Option<String>, how: Noted) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: String::new(),
        realm: None,
        gift,
        failed,
        by_hand: None,
        of_note: Some(how),
        landed: Landed::No,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::fs;

    use serde_json::{Value, json};

    use super::{
        Begun, CARRIED, Note, after_failing, asking, beside, forget, lacking, let_go_line,
        some_copy, unreached, unread,
    };
    use crate::pause::reach::Reached;

    #[test]
    fn a_stop_is_known_to_have_begun_between_two_looks_and_unput_until_a_put_of_it_begins() {
        let state = std::env::temp_dir().join(format!("pineapple-begun-{}", std::process::id()));
        let stops = state.join("stops");
        fs::create_dir_all(&stops).expect("a folder for stops");
        let keep = |name: &str| fs::write(stops.join(format!("{name}.json")), "{}");
        keep("old").expect("a stop kept before the first look");
        let mut begun = Begun::default();
        let look = |begun: &mut Begun| begun.look(&state, [].into_iter(), &BTreeMap::new());
        look(&mut begun);
        keep("new").expect("a stop kept since");
        look(&mut begun);
        let (room, mac) = (("room", None), ("mac", None));
        let seen = (begun.unput("old", room), begun.unput("new", room));
        let at = |machine: &str| {
            [Reached {
                machine: machine.to_owned(),
                realm: None,
                asked: false,
            }]
        };
        begun.put("old", &at("room"));
        begun.put("new", &at("room"));
        let elsewhere = begun.unput("new", ("room", Some("work")));
        let put = (begun.unput("new", room), begun.unput("new", mac), elsewhere);
        begun.put("new", &at("mac"));
        begun.unmade("new", room);
        fs::remove_file(stops.join("new.json")).expect("kept here no longer");
        look(&mut begun);
        let ended = begun.unput("new", room);
        keep("new").expect("kept again under its name");
        look(&mut begun);
        let again = (begun.unput("new", room), begun.unput("new", mac));
        assert_eq!(
            (seen, put, ended, again),
            ((false, true), (false, true, true), true, (true, false)),
            "a stop kept at the first look isn't known to have begun, and one kept \
             since is, with nothing put to a machine until a put to it begins, in \
             the realm it begins in alone, and again once that is known to have \
             left nothing; what is known of it \
             outlasts the stop, for its end, and holds of one kept again under its \
             name, which begins nothing anew"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn no_stop_begins_that_a_look_read_unlisted_or_that_a_note_held_in_mind_names() {
        let state = std::env::temp_dir().join(format!("pineapple-given-{}", std::process::id()));
        let stops = state.join("stops");
        fs::create_dir_all(&stops).expect("a folder for stops");
        let mut begun = Begun::default();
        let none = BTreeMap::new();
        begun.look(&state, [].into_iter(), &none);
        // The folder lists no longer, a file standing in its place,
        // at a look that read a stop all the same.
        fs::remove_dir(&stops).expect("the folder gone");
        fs::write(&stops, "").expect("a file in its place");
        begun.look(&state, ["read"].into_iter(), &none);
        fs::remove_file(&stops).expect("the file gone");
        fs::create_dir(&stops).expect("the folder back");
        let keep = |name: &str| fs::write(stops.join(format!("{name}.json")), "{}");
        keep("read").expect("the stop the look read");
        keep("minded").expect("a stop whose note took no write");
        keep("new").expect("a stop kept since");
        let minded = BTreeMap::from([("minded".to_owned(), Note::default())]);

        begun.look(&state, [].into_iter(), &minded);

        let unput = |name: &str| begun.unput(name, ("room", None));
        assert_eq!(
            (unput("read"), unput("minded"), unput("new")),
            (false, false, true),
            "a stop a look read, and so gave, where the folder wouldn't list is one it \
             found, and one whose note is held in mind alone is noted: neither is \
             seen to begin, as a stop first found with neither is"
        );
        let _ = fs::remove_dir_all(&state);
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
    fn a_machine_let_go_is_named_as_a_gives_line_names_one_and_the_rest_are_kept() {
        let machine = |name: &str, realm: Option<&str>| Reached {
            machine: name.to_owned(),
            realm: realm.map(str::to_owned),
            asked: false,
        };
        let mut note = Note {
            machines: vec![
                (machine("my room", Some("work")), lacking()),
                (machine("room\n(in work)", None), lacking()),
                (machine("room (in work)", None), lacking()),
                (machine("", None), lacking()),
                (machine("holds", None), json!({ "id": "n-1.5" })),
            ],
            sent: 1,
        };

        let gone = note.let_go_lacking();
        let line = |one: &Reached| let_go_line(one, "the end of", "n");
        let gone: Vec<String> = gone.iter().map(line).collect();

        let kept: Vec<&str> = note.machines.iter().map(|(one, _)| &*one.machine).collect();
        assert_eq!(
            (gone, kept),
            (
                [
                    "'my room' (in work)",
                    "(not to the letter) 'room (in work)'",
                    "'room (in work)'",
                    "a machine with no usable name"
                ]
                .map(|said| format!(
                    "let {said} go without the end of n: nothing of the stop was ever \
                     put there, by what this daemon saw since the stop began"
                ))
                .to_vec(),
                vec!["holds"]
            ),
            "each machine lacking the stop is let go and named in quotes where its \
             name is more than one bare word or reads as no name, and marked \
             where it isn't whole, \
             so one calling itself by a realm's brackets reads as no \
             machine found in that realm, its quotes alone telling it where it \
             is shown to the letter; one of no name is said in words; one \
             holding the stop is kept"
        );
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

    #[test]
    fn a_note_is_unread_where_something_there_reads_as_none_and_not_where_nothing_is() {
        let state =
            std::env::temp_dir().join(format!("pineapple-note-unread-{}", std::process::id()));
        // One a run cut short left holds a folder where the note goes.
        let _ = fs::remove_dir_all(&state);
        let folder = state.join(CARRIED);
        fs::create_dir_all(&folder).expect("a folder of notes");
        let mut read = vec![unread(&state, "n-1")];
        let amiss = r#"{"machines": [{"machine": "mac"}, {"name": "mini"}], "sent": 7}"#;
        let unrealmed = r#"{"machines": [{"machine": "mac", "realm": 3}]}"#;
        let kept = ["{", "[]", r#"{"machines": 1}"#, r#"{"machines": []}"#];
        for kept in kept.into_iter().chain([
            amiss,
            unrealmed,
            r#"{"machines": [{"machine": "mac", "realm": null}]}"#,
        ]) {
            fs::write(folder.join("n-1.json"), kept).expect("a note");
            read.push(unread(&state, "n-1"));
        }
        fs::write(folder.join("n-1.json"), amiss).expect("a note");
        let named = Note::read(&state, "n-1");
        fs::remove_file(folder.join("n-1.json")).expect("the note taken away");
        fs::create_dir(folder.join("n-1.json")).expect("a folder in its place");
        read.push(unread(&state, "n-1"));

        let whys: Vec<String> = read.into_iter().map(Option::unwrap_or_default).collect();
        assert_eq!(
            (whys.join("|").as_str(), named.machines.len(), named.sent),
            (
                "|no JSON|no list of machines|no list of machines||entry 2 names no machine|\
                 the realm of entry 1 is no text||not read: Is a directory (os error 21)",
                0,
                7
            ),
            "no note there isn't unread, the machine itself saying nothing is; \
             one that is no JSON, names no list of machines, or names in it what \
             reads as no machine, or a realm that is no text, is, each by its own \
             word and an entry by its place, and names no machine at all, beside \
             the stamp it names; and so is one there that isn't to be read"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
