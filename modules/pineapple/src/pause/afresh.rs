//! One of Joel's stops on everything said on this machine that stands
//! with nothing kept of what it paused. A power loss can leave that,
//! the stop's record written back and the other not, and so can a
//! press that kept its record and couldn't write what it paused, or
//! a hand that took the file away. A look holds by what a stop
//! paused, so with none kept it held nothing for a stop that stood:
//! work agents started since ran on, and the stop's resume undid
//! nothing here.
//!
//! So a look keeps for such a stop what its press notes first
//! (src/pause/stopping.rs), as a press cut off there leaves it:
//! nothing paused yet and nothing listed. The look then holds by it
//! as by any: agents' work and timers found running are noted and
//! held, their starts are asked refused at once, and the carrier
//! gives each machine listed the stop again, none being named as
//! holding it (src/pause/carry/every.rs), all for the stop's resume
//! to undo. What the record lost had noted isn't brought back: a
//! timer the press stopped that is stopped still isn't found
//! running, starts found refused already read as refused before
//! the stop, and a machine the press stopped is named again only
//! once it is listed, so the resume lets none of those go. The
//! journal is told so at the look that keeps it.

use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::words::{SAID_MOST, closed, cut};
use super::{Tended, Unheld, Unpaused, one_line, paused_file, standing, stopping};
use crate::resume::{Standing, Unread};

/// What a stop said here that stands with nothing kept of what it
/// pauses is told as being of, where that couldn't be kept afresh.
pub(super) const AFRESH: &str = "pause kept afresh";

/// Keeps afresh what each of `stops`, those standing, pauses under
/// `state`, where it was said on this machine, `host`, and nothing is
/// kept of what it paused: no record among `paused`, those read,
/// names it. Each kept is added to `paused` in its file's order, so
/// the look holds by it, and `tended` is given what the journal is
/// told of it; one that couldn't be written, another stop's record
/// being kept in its place among them, is left in `tended` as what
/// the look couldn't hold, and tried again by the next. Nothing is
/// kept where `unpaused` says a record there gave none or the folder
/// didn't list whole, since what went unread may be the stop's: that
/// is told as it is, and this waits for a look that reads them all.
/// Answers each stop said here that it left with nothing kept of what
/// it pauses, as far as it read: one whose pause it couldn't keep, and
/// one it didn't try beside what went unread.
pub(super) fn kept(
    state: &Path,
    host: &str,
    stops: &[Standing],
    (paused, unpaused): (&mut Vec<(PathBuf, Value)>, &Unpaused),
    tended: &mut Tended,
) -> Vec<Left> {
    if *unpaused != Unpaused::default() {
        let lacking = stops.iter().filter(|stop| lacks(stop, host, paused));
        return lacking.map(Left::of).collect();
    }
    let mut left = Vec::new();
    for stop in stops {
        if !lacks(stop, host, paused) {
            continue;
        }
        let path = paused_file(state, &stop.id);
        // As the press notes it first, but for when agents' starts
        // were asked: no press asked them under this record, so the
        // look asks at once.
        let said = stop.record["heard_at"].as_u64().unwrap_or_default();
        let mut fresh = stopping::first(&stop.id, said);
        fresh["starts_asked"] = Value::Null;
        let anothers = paused.iter().find(|(kept, _)| *kept == path);
        let written = match anothers {
            Some((_, other)) => {
                let other = one_line(other["id"].as_str().unwrap_or_default(), " ");
                let why = format!("what the stop {other} paused is kept there");
                Err(unkept(&stop.id, &path, &why))
            }
            // A name no look lists, as a stop that gives an empty id
            // has: nothing is written under it.
            None if path.extension().is_none() => Err(unnamed(&Left::of(stop).stem)),
            None => {
                let written = super::write_paused(state, &stop.id, &fresh);
                written.map_err(|why| unkept(&stop.id, &path, &why))
            }
        };
        match written {
            Ok(()) => {
                tended.afresh.push(told(&stop.id, &path));
                paused.push((path, fresh));
            }
            Err(unheld) => {
                tended.unheld.push(unheld);
                left.push(Left::of(stop));
            }
        }
    }
    paused.sort_by(|one, other| one.0.cmp(&other.0));
    left
}

/// Whether `stop` was said on this machine, `host`, and no record
/// among `paused`, those read, names it.
fn lacks(stop: &Standing, host: &str, paused: &[(PathBuf, Value)]) -> bool {
    let names = |one: &Value| one["id"].as_str() == Some(stop.id.as_str());
    said_here(stop, host) && !paused.iter().any(|(_, one)| names(one))
}

/// A stop a look left with nothing kept of what it pauses.
#[derive(Debug)]
pub(super) struct Left {
    /// Its id.
    id: String,
    /// The name of the file its record is kept in, without the
    /// `.json`, which a read of the stops says what went unread by.
    /// It isn't always the name the id is kept under: a record may
    /// give an id, an empty one among them, that its file isn't
    /// named for.
    stem: String,
}

impl Left {
    /// `stop` as one left so.
    fn of(stop: &Standing) -> Self {
        let stem = stop.file.file_stem().unwrap_or_default();
        Self {
            id: stop.id.clone(),
            stem: stem.to_string_lossy().into_owned(),
        }
    }
}

/// Each stop a look left with nothing kept of what it pauses, minded
/// from look to look by whoever tends: until the next look where its
/// record reads, and past it while that goes unread, since it may
/// stand so still. It is minded in memory alone: a daemon
/// started again while such a stop's record goes unread minds none,
/// and says nothing of that stop until a look reads its record.
#[derive(Default)]
pub(super) struct Unkept(Vec<Left>);

impl Unkept {
    /// Tells in `tended`, of each stop minded whose own record this
    /// look's read of the stops left `unread`, that it went unread
    /// with nothing kept of what it pauses
    /// ([`standing::unread_unkept`]). Where `unpaused` says the look
    /// didn't read whole what stops paused here, the line says a
    /// record left unread may be this stop's own. Nothing is told of
    /// one this look read something kept for, or read through another
    /// file: one it told unread as any stop's is, or held by or left
    /// with nothing kept, as where another file's record gives the
    /// same id. Told or not, such a stop is minded while its record
    /// is unread, and the answer is whether any is: the look didn't
    /// read that record, whatever it read of the stop through
    /// another, so it says no end of what couldn't be kept, or of a
    /// record told unread: those two wait on that record whether
    /// this look tells it or not, where the rest wait only on a
    /// record this look tells unread, but for what a stop paused
    /// unread, whose end waits on no stop's record. One
    /// whose record the look read, standing or resumed, or found gone
    /// is minded no longer. Each of `left`, those this look left
    /// with nothing kept, is minded from now, a look that tried none
    /// of them minding each as one that failed does.
    pub(super) fn mind(
        &mut self,
        left: Vec<Left>,
        unread: &Unread,
        unpaused: &Unpaused,
        tended: &mut Tended,
    ) -> bool {
        let whole = *unpaused == Unpaused::default();
        self.0.retain(|one| {
            let Some(missed) = unread.of(&one.stem) else {
                return false;
            };
            let read = |ids: &[String]| ids.contains(&one.id);
            let by_another = left.iter().any(|other| other.id == one.id);
            if !(read(&tended.unread) || read(&tended.stood) || by_another) {
                let told = standing::unread_unkept(&one.id, &one.stem, missed, whole);
                tended.unheld.push(told);
            }
            true
        });
        let unread_still = !self.0.is_empty();
        self.0.extend(left);
        unread_still
    }
}

/// Whether `stop` is one of Joel's on everything said on this
/// machine, `host`, as its record says where it was said
/// ([`super::record`]) and that no reader's carrier brought it: one
/// said on another machine pauses nothing here a look holds by,
/// whether a run or a node kept it here. A machine that goes by the
/// name of the one a stop was said on takes it for its own.
fn said_here(stop: &Standing, host: &str) -> bool {
    let here = super::record(&stop.id, host, 0);
    let carried = stop.record.get("carried_from").is_some();
    stop.record["by_joel"] == true && stop.record["where"] == here["where"] && !carried
}

/// What the journal is told of the stop `id` whose record of what it
/// paused, kept at `path`, was there no longer, once it is kept
/// afresh: what the look holds by it from now, and what of the
/// record lost no resume undoes.
fn told(id: &str, path: &Path) -> String {
    format!(
        "nothing was kept of what the stop {} paused here ({}), so it is kept afresh \
         from this look, as a press cut off at its first note leaves it: agents' work \
         and timers found running are held and their starts asked refused, and each \
         machine listed is given the stop again, all for its resume to undo; what the \
         record lost had noted is not: a timer its press stopped that is stopped \
         still, starts it refused that are refused still, and a machine it stopped \
         that isn't listed again before the resume, stay so past the resume until \
         each is let go by hand",
        one_line(id, " "),
        closed(&path.display().to_string())
    )
}

/// `why` what the stop `id` pauses couldn't be kept afresh at `path`,
/// as what the look couldn't hold.
fn unkept(id: &str, path: &Path, why: &dyn fmt::Display) -> Unheld {
    Unheld {
        what: AFRESH.to_owned(),
        why: format!(
            "couldn't keep afresh what the stop {} pauses here ({}), nothing being kept \
             of it: {why}; until it is kept no look pauses agents' work or timers here \
             for the stop or asks their starts refused, and its resume undoes nothing \
             here; it is tried again at each look",
            one_line(id, " "),
            cut(closed(&path.display().to_string()), SAID_MOST)
        ),
    }
}

/// A stop that gives an empty id, its record kept under the file
/// name `stem`, as what the look couldn't hold: there is no name a
/// look reads to keep what it pauses under, so nothing is written,
/// which lasts until the record is mended or the stop resumed. The
/// mend named is the id the file is named for, or none, which is
/// read as that: the carrier, and a look that can't read the stop's
/// record, pair a stop's two records by the file's name.
fn unnamed(stem: &str) -> Unheld {
    Unheld {
        what: AFRESH.to_owned(),
        why: format!(
            "couldn't keep afresh what a stop said here pauses, nothing being kept of \
             it: its record, {} in pineapple's state folder, gives an empty id, so \
             there is no name a look reads to keep that under; until the record gives \
             the id its file is named for, or none, or the stop is resumed, no look \
             pauses agents' work or timers here for the stop or asks their starts \
             refused, and its resume undoes nothing here",
            closed(&format!("stops/{stem}.json"))
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, io};

    use serde_json::json;

    use super::super::{PAUSED, pauses_read, record};
    use super::*;

    /// A state folder of its own, `name`, holding the pauses `files`
    /// by file name.
    fn state(name: &str, files: &[(&str, Value)]) -> PathBuf {
        let state =
            std::env::temp_dir().join(format!("pineapple-afresh-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(state.join(PAUSED)).expect("a scratch state folder");
        for (file, pause) in files {
            fs::write(state.join(PAUSED).join(file), pause.to_string()).expect("a pause");
        }
        state
    }

    /// What [`kept`] leaves a look of the stops `records` on the
    /// machine `here` beside the pauses `files`: what it tends, those
    /// kept after by id, which the look holds by, and each stop it
    /// answers as left with nothing kept, by id.
    fn looked(
        name: &str,
        records: &[Value],
        files: &[(&str, Value)],
    ) -> (Tended, Vec<String>, Vec<String>) {
        let state = state(name, files);
        let stops: Vec<Standing> = records
            .iter()
            .map(|record| Standing {
                id: record["id"].as_str().expect("its id").to_owned(),
                file: PathBuf::new(),
                record: record.clone(),
            })
            .collect();
        let (mut paused, unpaused) = pauses_read(&state);
        let mut tended = Tended::default();
        let left = kept(
            &state,
            "here",
            &stops,
            (&mut paused, &unpaused),
            &mut tended,
        );
        let left = left.into_iter().map(|one| one.id).collect();
        let (read, _) = pauses_read(&state);
        assert_eq!(
            read, paused,
            "what the look holds by is what is kept, in the files' order"
        );
        let _ = fs::remove_dir_all(&state);
        let ids = |one: &(PathBuf, Value)| one.1["id"].as_str().expect("its id").to_owned();
        (tended, read.iter().map(ids).collect(), left)
    }

    #[test]
    fn only_a_stop_said_here_with_nothing_kept_of_what_it_paused_is_kept_afresh() {
        let here = |id: &str| record(id, "here", 7);
        let mut anothers = here("stop-all-4");
        anothers["by_joel"] = json!(false);
        let mut carried = here("stop-all-5");
        carried["carried_from"] = json!("mac");
        // As a machine's node keeps a copy: nothing of whose it is.
        let mut copied = here("stop-all-6");
        copied["by_joel"].take();
        let heard = json!({"id": "slack:C1:1.0", "shadow": false, "where": "a thread"});
        let stops = [
            here("stop-all-3"),
            here("stop-all-1"),
            record("stop-all-2", "mac", 7),
            anothers,
            carried,
            copied,
            heard,
        ];
        let (tended, read, left) = looked("which", &stops, &[]);
        let both = vec!["stop-all-1".to_owned(), "stop-all-3".to_owned()];
        assert_eq!(
            (tended.afresh.len(), tended.unheld.len(), read, left),
            (2, 0, both, Vec::new()),
            "each stop on everything said on this machine is kept afresh, and none \
             said on another, none that isn't Joel's own or doesn't say whose it is, \
             none carried here and no heard stop; none is left with nothing kept: \
             {tended:?}"
        );
        let long = "a".repeat(5000);
        let (tended, read, _) = looked("long", &[here(&long)], &[]);
        let told = tended
            .unheld
            .first()
            .map_or(0, |one| one.why.chars().count());
        assert!(
            read.is_empty() && tended.unheld.len() == 1 && (1..2000).contains(&told),
            "a stop whose id runs past what a file's name holds can't be kept, and \
             is told so on a line that doesn't run as long, its id and the file \
             both cut: {told} {read:?}"
        );
        let undone = json!({"id": "stop-all-1", "undone": 9});
        let elsewhere = json!({"id": "stop-all-3", "undone": null});
        let pauses = [("stop-all-1.json", undone), ("other.json", elsewhere)];
        let (tended, read, left) = looked("kept", &stops, &pauses);
        let said_here = vec!["stop-all-3".to_owned(), "stop-all-1".to_owned()];
        assert_eq!(
            (tended, read, left),
            (Tended::default(), said_here.clone(), Vec::new()),
            "a stop whose pause is kept, undone or not and under whatever name, has \
             none kept afresh, and isn't left with nothing kept"
        );
        let unread = [("torn.json", json!("no record"))];
        let (tended, read, left) = looked("unread", &stops, &unread);
        assert_eq!(
            (tended, read, left),
            (Tended::default(), Vec::new(), said_here),
            "and none is kept afresh beside a record there that gave none, which \
             may be the stop's: each said here is answered as left with nothing \
             kept, untried, and no stop said elsewhere, carried or heard is"
        );
        let one_read = json!({"id": "stop-all-1", "undone": null});
        let beside = [("stop-all-1.json", one_read), unread[0].clone()];
        let (tended, read, left) = looked("unread-beside", &stops, &beside);
        assert_eq!(
            (tended, read, left),
            (
                Tended::default(),
                vec!["stop-all-1".to_owned()],
                vec!["stop-all-3".to_owned()]
            ),
            "a stop whose pause was read beside the one that gave none isn't \
             answered as left with nothing kept, untried as it is"
        );
    }

    #[test]
    fn a_pause_kept_afresh_is_as_a_press_first_notes_it_with_starts_to_ask_at_once() {
        let state = state("first", &[]);
        fs::remove_dir_all(state.join(PAUSED)).expect("no folder of pauses");
        let stop = Standing {
            id: "stop-all-1".to_owned(),
            file: PathBuf::new(),
            record: record("stop-all-1", "here", 7),
        };
        let mut paused = Vec::new();
        let mut tended = Tended::default();
        let unpaused = Unpaused::default();
        kept(
            &state,
            "here",
            &[stop],
            (&mut paused, &unpaused),
            &mut tended,
        );
        let path = state.join(PAUSED).join("stop-all-1.json");
        let mut first = stopping::first("stop-all-1", 7);
        first["starts_asked"] = Value::Null;
        let written: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("it is kept")).expect("json");
        assert_eq!(
            (&written, &paused),
            (&first, &vec![(path.clone(), first.clone())]),
            "what is kept is what a press notes first, as of when the stop was said, \
             with no ask of agents' starts noted, in a folder made for it"
        );
        assert_eq!(
            (tended.afresh, tended.unheld),
            (vec![told("stop-all-1", &path)], Vec::new()),
            "and the journal is told it was kept"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_pause_that_cant_be_kept_afresh_is_told_with_why_and_tried_at_the_next_look() {
        let other = json!({"id": "stop-all-9", "undone": null});
        let taken = [("stop-all-1.json", other)];
        let stops = [record("stop-all-1", "here", 7)];
        let (tended, read, left) = looked("taken", &stops, &taken);
        assert_eq!(
            (tended.afresh.len(), read, left),
            (
                0,
                vec!["stop-all-9".to_owned()],
                vec!["stop-all-1".to_owned()]
            ),
            "another stop's record kept in its place is left as it is, and the stop \
             is answered as left with nothing kept"
        );
        let whys: Vec<&str> = tended.unheld.iter().map(|one| one.why.as_str()).collect();
        assert!(
            whys.len() == 1
                && tended.unheld[0].what == AFRESH
                && whys[0].contains(": what the stop stop-all-9 paused is kept there; "),
            "and that is why the stop's own couldn't be kept: {whys:?}"
        );
        // A folder in the way of the record's write, and a stop that
        // gives no id beside it.
        let state = state("unwritten", &[]);
        let way = state.join(PAUSED).join("stop-all-1.new");
        fs::create_dir(&way).expect("a folder in the record's way");
        let standing = |record: &Value, file: &str| Standing {
            id: record["id"].as_str().expect("its id").to_owned(),
            file: state.join("stops").join(file),
            record: record.clone(),
        };
        let both = [
            standing(&stops[0], "stop-all-1.json"),
            standing(&record("", "here", 7), "no\nid.json"),
        ];
        let (mut paused, unpaused) = pauses_read(&state);
        let mut tended = Tended::default();
        let failed = kept(&state, "here", &both, (&mut paused, &unpaused), &mut tended);
        let named = |one: &Left| (one.id.clone(), one.stem.clone());
        let failed: Vec<(String, String)> = failed.iter().map(named).collect();
        let whys: Vec<&str> = tended.unheld.iter().map(|one| one.why.as_str()).collect();
        let unnamed = "couldn't keep afresh what a stop said here pauses, nothing being \
                       kept of it: its record, stops/no id.json in pineapple's state \
                       folder, gives an empty id, so there is no name a look reads to \
                       keep that under; until the record gives the id its file is named \
                       for, or none, or the stop is resumed, no look pauses agents' work \
                       or timers here for the stop or asks their starts refused, and its \
                       resume undoes nothing here";
        let both_left = [("stop-all-1", "stop-all-1"), ("", "no\nid")]
            .map(|(id, stem)| (id.to_owned(), stem.to_owned()));
        assert!(
            tended.afresh.is_empty()
                && paused.is_empty()
                && failed == both_left
                && whys.len() == 2
                && whys[1] == unnamed
                && !state.join(PAUSED).join(".json").exists(),
            "a pause that can't be written is held by nothing, told and answered as \
             left unkept, by its stop's id and its record's file; so is that of a \
             stop that gives an empty id, written under no name that no look would \
             list, which names the record to mend on one line, the mend, and no try \
             it doesn't make: {tended:?} {failed:?}"
        );
        fs::remove_dir(&way).expect("the record's way is cleared");
        let mut again = Tended::default();
        let failed = kept(
            &state,
            "here",
            &both[..1],
            (&mut paused, &unpaused),
            &mut again,
        );
        assert_eq!(
            (
                again.afresh.len(),
                again.unheld.len(),
                paused.len(),
                failed.len()
            ),
            (1, 0, 1, 0),
            "and the look after, which can write it, keeps it and leaves none unkept"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn a_stop_is_minded_with_nothing_kept_for_as_long_as_its_file_is_unread() {
        let state = state("minded", &[]);
        let stops = state.join("stops");
        fs::create_dir_all(stops.join("stop-all-1.json")).expect("a folder in a record's place");
        let (_, unread) = crate::resume::read(&stops);
        fs::write(state.join("listless"), "").expect("a file in a folder's place");
        let (_, unlisted) = crate::resume::read(&state.join("listless"));
        let gone = Unread::default();
        let of = |id: &str, stem: &str| Left {
            id: id.to_owned(),
            stem: stem.to_owned(),
        };
        let one = |stem: &str| of("stop-all-1", stem);
        let whole = Unpaused::default();
        let mut minded = Unkept::default();
        // What a look tells of the stop, and whether any minded is
        // unread still, where it left `left` with nothing kept and
        // told `held[0]` unread as any stop's, or held by `held[1]`.
        let mut look = |left: Vec<Left>, unread: &Unread, held: [&[&str]; 2]| {
            let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect();
            let mut tended = Tended {
                unread: ids(held[0]),
                stood: ids(held[1]),
                ..Tended::default()
            };
            let still = minded.mind(left, unread, &whole, &mut tended);
            (tended.unheld.len(), still)
        };
        let none: [&[&str]; 2] = [&[], &[]];
        let said = [
            look(vec![one("stop-all-1")], &unread, none),
            look(Vec::new(), &unread, none),
            look(Vec::new(), &unread, [&["stop-all-1"], &[]]),
            look(Vec::new(), &unread, none),
            look(Vec::new(), &unread, [&[], &["stop-all-1"]]),
            look(vec![one("copy")], &unread, none),
            look(Vec::new(), &unread, none),
            look(Vec::new(), &gone, none),
            look(Vec::new(), &unread, none),
            look(vec![one("stop-all-1")], &gone, none),
            look(Vec::new(), &unlisted, none),
            look(Vec::new(), &gone, none),
            look(vec![one("stop-all-1")], &unread, none),
            look(Vec::new(), &unread, [&["stop-all-2"], &[]]),
            look(Vec::new(), &unread, [&[], &["stop-all-2"]]),
            look(vec![of("stop-all-2", "other")], &unread, none),
        ];
        assert_eq!(
            said,
            [
                (0, false),
                (1, true),
                (0, true),
                (1, true),
                (0, true),
                (0, true),
                (1, true),
                (0, false),
                (0, false),
                (0, false),
                (1, true),
                (0, false),
                (0, false),
                (1, true),
                (1, true),
                (1, true),
            ],
            "a stop left with nothing kept is minded from that look; while its file \
             is unread each look after answers that one is, and tells of it but \
             where the look told it unread as any stop's, held by it, or left it \
             unkept through another file, after any of which it is told again; a \
             look that finds nothing unread in its file's place minds it no \
             longer, so one unread after says nothing; one minded whose folder \
             won't list is told and minded as one whose record won't read; and \
             another stop told unread, held by or left unkept keeps no word of \
             this one back"
        );
        let _ = fs::remove_dir_all(&state);
    }

    #[test]
    fn what_is_told_of_a_pause_kept_afresh_names_it_on_one_line_and_says_what_it_leaves() {
        let path = PathBuf::from("/state/paused/stop\nall-1.json");
        assert_eq!(
            told("stop\nall-1", &path),
            "nothing was kept of what the stop stop all-1 paused here \
             (/state/paused/stop all-1.json), so it is kept afresh from this look, as \
             a press cut off at its first note leaves it: agents' work and timers \
             found running are held and their starts asked refused, and each machine \
             listed is given the stop again, all for its resume to undo; what the \
             record lost had noted is not: a timer its press stopped that is stopped \
             still, starts it refused that are refused still, and a machine it \
             stopped that isn't listed again before the resume, stay so past the \
             resume until each is let go by hand",
            "the line names the stop and the record on one line, and says what the \
             look holds from now and what no resume undoes"
        );
        let unkept = unkept("stop\nall-1", &path, &io::Error::other("read-only"));
        assert_eq!(
            (unkept.what.as_str(), unkept.why.as_str()),
            (
                AFRESH,
                "couldn't keep afresh what the stop stop all-1 pauses here \
                 (/state/paused/stop all-1.json), nothing being kept of it: read-only; \
                 until it is kept no look pauses agents' work or timers here for the \
                 stop or asks their starts refused, and its resume undoes nothing \
                 here; it is tried again at each look"
            ),
            "one that couldn't be written says why, what that leaves and when it is \
             tried again"
        );
    }
}
