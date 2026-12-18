//! The landings the daemon has seen in a session's presence, kept in a
//! file of its own, so one outlives the presence that said it.
//!
//! A presence keeps a session's newest five landings (the harness's
//! landings.ts), and the realm's node serves the landing records of this
//! machine's sessions only. So a landing by a session on another machine
//! reached Landed and To Try by its presence alone, and left both once
//! that session landed five more things: on 8 December 2026 a landing
//! asking Joel to try something, made on a cloud machine at 05:47Z, was in
//! neither by 08:16Z, its lander five landings on.
//!
//! Each landing a session's presence says is kept here as the node keeps
//! one, with its session's id, address, quest and machine. One a presence
//! takes back is let go: it's no longer among what the presence says
//! while an older one still is, which neither the five nor the presence's
//! day explains. Only a session running or parked takes one back, since
//! the node may hold a closed record of the same session beside it, whose
//! presence says what it landed before and none of what came after. A
//! session started again says none at first, and then
//! only what it lands after, so what it said before is kept. Those a week
//! old go as a new one is kept, which is often enough to bound the file
//! and spares weighing every one's age each time a presence is written.
//!
//! What it can't tell: a session taking back the oldest landing it says,
//! or its only one, reads as the five letting it go, so that one stays
//! its week, and so does one taken back that is older than every landing
//! its presence still says but a review already answered, whose landing
//! is said again as old as the review and no longer counts as the older
//! one; and one landed while the daemon heard no presence of its
//! session, more than five landings ago, was never seen.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::approval;
use crate::clock;
use crate::session::{Lives, Session};

/// The file they're kept in, beside what Joel has read of the landings.
pub const FILE: &str = "landings-seen.json";

/// How long a landing seen is kept, from when it landed, in ms: a week,
/// which Landed's days reach back past.
const KEPT_FOR_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// How far ahead of now a landing may be dated and still be kept, in ms:
/// a day, which a lander's clock is never off by, so one dated wrongly
/// waits in To Try no more than a day longer than a true one.
const AHEAD_MS: i64 = 24 * 60 * 60 * 1000;

/// How many are kept at the most, the newest, so the file stays bounded
/// whatever the presences say.
const MOST: usize = 2000;

/// The landings seen, each by its session and what it says.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Seen {
    by: BTreeMap<String, Value>,
    /// How many times what's kept moved, as each source Landed is made
    /// from counts its own (inputs.rs).
    moved: u64,
}

/// Whether a landing dated `at` is one to keep at `now`, both in ms:
/// landed within the week before it, or dated no more than a day ahead,
/// so one a clock dated far ahead never outstays the true ones.
fn within_its_week(at: i64, now: i64) -> bool {
    let ago = now.saturating_sub(at);
    ago < KEPT_FOR_MS && ago > -AHEAD_MS
}

fn text(one: &Value, field: &str) -> String {
    one[field].as_str().unwrap_or_default().to_owned()
}

/// The name a landing of the session going `by` is kept under: who landed
/// it, what, and when, as Landed keys one (landed.rs).
fn key_of(by: &str, one: &Value) -> String {
    let at = match &one["at"] {
        Value::String(at) => at.clone(),
        other => other.to_string(),
    };
    format!("{by} {} {at}", text(one, "ref"))
}

impl Seen {
    /// Where they're kept: beside `landed`, the file of what Joel read.
    #[must_use]
    pub fn beside(landed: &Path) -> PathBuf {
        landed.with_file_name(FILE)
    }

    /// What `path` keeps, or none seen when it isn't there or can't be
    /// read whole, which is said, since the first landing kept after
    /// writes over it.
    #[must_use]
    pub fn read(path: &Path) -> Self {
        // A file not there truly holds nothing: none is written until the
        // first landing is seen. One there that can't be read is said.
        let by = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
                .ok()
                .and_then(|said| said["seen"].as_object().cloned()),
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Self::default(),
            Err(_) => None,
        };
        if by.is_none() {
            eprintln!(
                "agents: {} can't be read, so no landing is kept from before",
                path.display()
            );
        }
        Self {
            by: by
                .map(|seen| seen.into_iter().collect())
                .unwrap_or_default(),
            moved: 0,
        }
    }

    /// Writes what's seen to `path` whole, on disk before it's renamed
    /// into place, so a daemon started again reads it as it was, and a
    /// machine that lost its power reads this one or the one before.
    ///
    /// # Errors
    ///
    /// When its folder can't be made or the file can't be written.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let writing = path.with_extension("json.new");
        let mut file = fs::File::create(&writing)?;
        file.write_all(json!({"seen": self.by}).to_string().as_bytes())?;
        file.sync_all()?;
        fs::rename(&writing, path)
    }

    /// Each landing kept, as the node serves one of its own.
    pub fn records(&self) -> impl Iterator<Item = &Value> {
        self.by.values()
    }

    /// Each landing kept with the name it is kept under, in the order
    /// [`Self::records`] gives them.
    pub fn keyed(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.by.iter().map(|(key, one)| (key.as_str(), one))
    }

    /// How many times what's kept has moved.
    #[must_use]
    pub const fn moved(&self) -> u64 {
        self.moved
    }

    /// Takes what `session`'s presence says at `now`, in ms: keeps each
    /// landing of its not yet kept, lets go of one it took back, and says
    /// whether anything kept moved. A landing that says no time, as one
    /// that isn't a record can't, or isn't within its week is never kept,
    /// so a presence saying one moves nothing however often it's heard,
    /// and neither does one the most kept leaves no room for.
    pub fn take(&mut self, session: Session, now: i64) -> bool {
        let by = if session.id().is_empty() {
            session.address()
        } else {
            session.id()
        };
        let Some(landings) = session
            .presence()
            .and_then(|presence| presence["landings"].as_array())
            .filter(|landings| !landings.is_empty() && !by.is_empty())
        else {
            return false;
        };
        let said: Vec<(String, &Value, Option<i64>)> = landings
            .iter()
            .map(|one| (key_of(by, one), one, clock::ms_of(&one["at"])))
            .collect();
        // A closed record's presence says what its session landed before
        // it closed, so beside the same session running again it would
        // take back all that one landed since.
        let alive = matches!(session.lives(), Lives::Running | Lives::Parked);
        // A review's landing said again to answer his taking it back
        // (approval.rs) is as old as the review, and says nothing of
        // what its session landed since.
        let oldest = said
            .iter()
            .filter(|(_, one, _)| approval::stands(one).0 < 2)
            .filter_map(|(_, _, at)| *at)
            .min()
            .filter(|_| alive);
        let theirs = format!("{by} ");
        let taken_back: Vec<String> = self
            .by
            .range(theirs.clone()..)
            .take_while(|(key, _)| key.starts_with(&theirs))
            .filter(|(key, kept)| {
                !said.iter().any(|(said, _, _)| said == *key)
                    && oldest
                        .zip(clock::ms_of(&kept["at"]))
                        .is_some_and(|(oldest, at)| at > oldest)
            })
            .map(|(key, _)| key.clone())
            .collect();
        for key in &taken_back {
            self.by.remove(key);
        }
        let mut anew = Vec::new();
        for (key, one, at) in said {
            if !at.is_some_and(|at| within_its_week(at, now)) {
                continue;
            }
            // One kept is kept as it was first said, but for a review
            // approved for him, which its session says again to say how
            // his taking it back went (approval.rs): the saying that
            // stands further takes the place of the one kept.
            let kept = self.by.get(&key);
            if kept.is_some_and(|kept| approval::stands(one) <= approval::stands(kept)) {
                continue;
            }
            let mut kept = one.clone();
            kept["session"] = json!(session.id());
            kept["address"] = json!(session.address());
            if kept["quest"].as_str().is_none_or(str::is_empty) {
                kept["quest"] = json!(session.quest());
            }
            if kept["machine"].as_str().is_none_or(str::is_empty) {
                kept["machine"] = json!(session.machine());
            }
            self.by.insert(key.clone(), kept);
            anew.push(key);
        }
        // One kept and let go again in the same breath, as the most kept
        // leaves no room for it, moved nothing: told as moving, a presence
        // saying it rewrote the file and remade Landed each time it was
        // written.
        let held = self.by.len();
        if !anew.is_empty() {
            self.bound(now);
        }
        let stayed = anew.iter().filter(|key| self.by.contains_key(*key)).count();
        let made_room = held - self.by.len() > anew.len() - stayed;
        let changed = stayed > 0 || made_room || !taken_back.is_empty();
        if changed {
            self.moved += 1;
        }
        changed
    }

    /// Lets go of those not within their week at `now`, and of the oldest
    /// past the most kept, by name where two landed at once, so the most
    /// is never passed.
    fn bound(&mut self, now: i64) {
        self.by
            .retain(|_, kept| clock::ms_of(&kept["at"]).is_some_and(|at| within_its_week(at, now)));
        if self.by.len() > MOST {
            let mut newest: Vec<(i64, &String)> = self
                .by
                .iter()
                .filter_map(|(key, kept)| Some((clock::ms_of(&kept["at"])?, key)))
                .collect();
            newest.sort_unstable_by(|one, other| other.cmp(one));
            let stay: BTreeSet<String> = newest
                .into_iter()
                .take(MOST)
                .map(|(_, key)| key.clone())
                .collect();
            self.by.retain(|key, _| stay.contains(key));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Noon in UTC on 10 November 2026.
    const NOON: i64 = 1_794_312_000_000;

    fn landing(number: i64) -> Value {
        json!({"ref": format!("o#{number}"), "what": format!("Change {number}"),
            "person": "Try the bar.", "at": NOON + number * 60_000})
    }

    fn session(landings: &[Value]) -> Value {
        json!({"key": "session:p", "standing": "running", "here": false, "machine": "skiff",
            "presence": {"addresses": ["P"], "session": "s-p", "quest": "QEST-P",
                "landings": landings}})
    }

    fn refs(seen: &Seen) -> Vec<String> {
        let mut refs: Vec<String> = seen.records().map(|one| text(one, "ref")).collect();
        refs.sort();
        refs
    }

    #[test]
    fn a_landing_outlives_the_five_its_presence_keeps() {
        let mut seen = Seen::default();
        let first = session(&[landing(1)]);
        assert!(
            seen.take(Session(&first), NOON + 600_000),
            "a landing first said wasn't told as moving what's kept"
        );
        let later: Vec<Value> = (2..=6).rev().map(landing).collect();
        let five_on = session(&later);
        seen.take(Session(&five_on), NOON + 600_000);
        assert_eq!(
            refs(&seen),
            ["o#1", "o#2", "o#3", "o#4", "o#5", "o#6"],
            "the first landing left with the presence's five"
        );
        let kept = seen
            .records()
            .find(|one| one["ref"] == "o#1")
            .expect("the first landing kept");
        assert_eq!(
            [
                text(kept, "session"),
                text(kept, "address"),
                text(kept, "quest"),
                text(kept, "machine"),
                text(kept, "person")
            ],
            ["s-p", "P", "QEST-P", "skiff", "Try the bar."],
            "it's kept as the node keeps one, saying who landed it and where"
        );
        assert!(
            !seen.take(Session(&five_on), NOON + 600_000),
            "the same presence heard again moved what's kept"
        );
    }

    #[test]
    fn a_landing_its_presence_took_back_is_let_go() {
        let mut seen = Seen::default();
        let three = session(&[landing(3), landing(2), landing(1)]);
        seen.take(Session(&three), NOON + 600_000);
        let without = session(&[landing(3), landing(1)]);
        assert!(
            seen.take(Session(&without), NOON + 600_000),
            "taking one back moved nothing"
        );
        assert_eq!(
            refs(&seen),
            ["o#1", "o#3"],
            "one no longer said, though an older one still is, was kept"
        );
    }

    #[test]
    fn a_lander_started_again_keeps_what_it_said_before() {
        let mut seen = Seen::default();
        let before = session(&[landing(2), landing(1)]);
        seen.take(Session(&before), NOON + 600_000);
        let started_again = session(&[]);
        seen.take(Session(&started_again), NOON + 600_000);
        let lands_anew = session(&[landing(9)]);
        seen.take(Session(&lands_anew), NOON + 600_000);
        assert_eq!(
            refs(&seen),
            ["o#1", "o#2", "o#9"],
            "what it said before it started again went with its presence"
        );
    }

    #[test]
    fn a_landing_a_week_old_goes_as_a_new_one_is_kept_and_the_rest_read_back() {
        let mut seen = Seen::default();
        let two = session(&[landing(2), landing(1)]);
        seen.take(Session(&two), NOON + 600_000);
        let path = std::env::temp_dir()
            .join(format!("agents-seen-read-back-{}", std::process::id()))
            .join(FILE);
        seen.write(&path).expect("kept");
        let mut read = Seen::read(&path);
        let _ = fs::remove_dir_all(path.parent().expect("its folder"));
        assert_eq!(
            refs(&read),
            ["o#1", "o#2"],
            "what was written isn't read back"
        );
        let week_on = NOON + 60_000 + KEPT_FOR_MS;
        let mut newer = landing(9);
        newer["at"] = json!(week_on);
        read.take(Session(&session(&[newer])), week_on);
        assert_eq!(refs(&read), ["o#2", "o#9"], "one a week old was kept");
    }

    // A presence is written every few seconds, most of it as it was, so
    // what it says that is never kept may move nothing.
    #[test]
    fn a_landing_never_kept_moves_nothing_however_often_its_said() {
        let mut seen = Seen::default();
        let now = NOON + 600_000;
        let mut old = landing(1);
        old["at"] = json!(now - KEPT_FOR_MS);
        let mut ahead = landing(2);
        ahead["at"] = json!(now + AHEAD_MS);
        let mut undated = landing(3);
        undated["at"] = json!("soon");
        let says = session(&[old, ahead, undated, json!("o#4"), json!(5)]);
        let moved = [
            seen.take(Session(&says), now),
            seen.take(Session(&says), now),
        ];
        assert_eq!(
            (moved, seen.records().count()),
            ([false, false], 0),
            "one a week old, one a day ahead, one undated or one that's no record was kept"
        );
    }

    // The node may hold a session's closed record beside the same session
    // running again, and another session's id may begin as this one's does.
    #[test]
    fn only_a_session_alive_takes_back_and_only_its_own() {
        let mut seen = Seen::default();
        let now = NOON + 600_000;
        let other = |id: &str, landings: &[Value]| {
            let mut other = session(landings);
            other["presence"]["session"] = json!(id);
            other
        };
        seen.take(Session(&other("s-p2", &[landing(12), landing(11)])), now);
        seen.take(Session(&other("s", &[landing(22), landing(21)])), now);
        seen.take(
            Session(&session(&[landing(3), landing(2), landing(1)])),
            now,
        );
        let standing = |standing: Value, landings: &[Value]| {
            let mut record = session(landings);
            record["standing"] = standing;
            record
        };
        let closed = standing(json!("closed"), &[landing(1)]);
        let unsaid = standing(Value::Null, &[landing(1)]);
        let moved = [
            seen.take(Session(&closed), now),
            seen.take(Session(&unsaid), now),
        ];
        assert_eq!(
            (moved, refs(&seen).len(), seen.moved()),
            ([false, false], 7, 3),
            "a closed record, or one the node says no standing of, took back what its \
             session landed since"
        );
        let parked = standing(json!("parked"), &[landing(3), landing(1)]);
        let moved = [
            seen.take(Session(&parked), now),
            seen.take(Session(&session(&[landing(3), landing(1)])), now),
        ];
        assert_eq!(
            (moved, refs(&seen), seen.moved()),
            (
                [true, false],
                ["o#1", "o#11", "o#12", "o#21", "o#22", "o#3"]
                    .map(str::to_owned)
                    .to_vec(),
                4
            ),
            "a parked session took nothing back, or took back another's, or one taken back \
             was told twice"
        );
    }

    // A file from before, or one written by hand, may hold more than the
    // most: the first landing said after cuts it, which is a move though
    // the landing said has no room either.
    #[test]
    fn a_file_holding_more_than_the_most_is_cut_as_a_landing_is_said() {
        let most = i64::try_from(MOST).expect("a count");
        let now = NOON + (most + 2) * 60_000;
        let mut seen = Seen {
            by: (1..=most + 2)
                .map(|number| (key_of("s-p", &landing(number)), landing(number)))
                .collect(),
            moved: 0,
        };
        // Said by another session, so it's no taking back of these.
        let mut says = session(&[landing(0)]);
        says["presence"]["session"] = json!("s-q");
        let moved = [
            seen.take(Session(&says), now),
            seen.take(Session(&says), now),
        ];
        assert_eq!(
            (moved, seen.records().count(), seen.moved()),
            ([true, false], MOST, 1),
            "those past the most stayed, or cutting them wasn't told once as a move"
        );
    }

    #[test]
    fn the_oldest_past_the_most_kept_go() {
        let mut seen = Seen::default();
        let most = i64::try_from(MOST).expect("a count");
        let past: Vec<Value> = (0..=most).map(landing).collect();
        // As the newest of them lands, a minute after the one before it.
        let now = NOON + most * 60_000;
        seen.take(Session(&session(&past)), now);
        assert_eq!(
            (
                seen.records().count(),
                refs(&seen).contains(&"o#0".to_owned())
            ),
            (MOST, false),
            "more than the most were kept, or the oldest stayed"
        );
        // The one there was no room for is still said, at every writing
        // of its presence, and with it one that landed when the oldest
        // kept did.
        let mut twin = landing(1);
        twin["ref"] = json!("o#0b");
        let mut again = past;
        again.push(twin);
        let moved = [
            seen.take(Session(&session(&again)), now),
            seen.take(Session(&session(&again)), now),
        ];
        assert_eq!(
            (moved, seen.records().count()),
            ([false, false], MOST),
            "one the most kept had no room for moved what's kept, or the most was passed"
        );
    }

    /// The first landing as a review approved for him, answered as
    /// `withdrawn` says, or not yet where that's null.
    fn approved(withdrawn: &Value) -> Value {
        let mut one = landing(1);
        one["approval"] = json!({"change": "o#1", "withdrawn": withdrawn});
        one
    }

    #[test]
    fn a_landing_said_again_answering_his_withdraw_takes_the_place_of_the_one_kept() {
        let mut seen = Seen::default();
        let first = session(&[approved(&Value::Null)]);
        seen.take(Session(&first), NOON + 600_000);
        let again = session(&[approved(&json!({"at": NOON + 300_000, "how": "dismissed"}))]);
        assert!(
            seen.take(Session(&again), NOON + 600_000),
            "said again with his withdraw answered, what's kept wasn't told as moving"
        );
        let kept: Vec<&Value> = seen.records().collect();
        assert_eq!(
            (
                kept.len(),
                &kept[0]["approval"]["withdrawn"]["how"],
                &kept[0]["session"]
            ),
            (1, &json!("dismissed"), &json!("s-p")),
            "one landing still: the saying that answers, kept by its session"
        );
        assert!(
            !seen.take(Session(&again), NOON + 600_000)
                && !seen.take(Session(&first), NOON + 600_000),
            "the same saying again moved what's kept, or the one before it took its place"
        );
    }

    #[test]
    fn a_taking_back_kept_gives_way_to_no_refusal_said_after_it() {
        let mut seen = Seen::default();
        let bare = session(&[landing(1)]);
        seen.take(Session(&bare), NOON + 600_000);
        let taken = session(&[approved(&json!({"at": NOON + 300_000, "how": "dismissed"}))]);
        assert!(
            seen.take(Session(&taken), NOON + 600_000),
            "a saying that bears the review didn't take the place of a copy that bore none"
        );
        let refused = json!({"at": NOON + 900_000, "how": "the host said no"});
        let later = session(&[approved(&refused)]);
        let moved = seen.take(Session(&later), NOON + 960_000);
        let kept: Vec<&Value> = seen.records().collect();
        assert_eq!(
            (moved, kept.len(), &kept[0]["approval"]["withdrawn"]["how"]),
            (false, 1, &json!("dismissed")),
            "a refusal answered later took the place of the taking back that was kept"
        );
    }

    #[test]
    fn an_approval_said_again_takes_back_nothing_its_session_landed_since() {
        for how in ["dismissed", "the host said no"] {
            let mut seen = Seen::default();
            let all = session(&[approved(&Value::Null), landing(2), landing(3)]);
            seen.take(Session(&all), NOON + 600_000);
            let answer = json!({"at": NOON + 300_000, "how": how});
            let again = session(&[approved(&answer), landing(3)]);
            seen.take(Session(&again), NOON + 600_000);
            assert_eq!(
                refs(&seen),
                ["o#1", "o#2", "o#3"],
                "the second, said no longer and newer than the review, is kept: the \
                 review's landing said again, answered {how}, says nothing of what landed \
                 since"
            );
        }
    }

    #[test]
    fn an_approval_not_yet_answered_still_tells_a_taking_back_newer_than_it() {
        let mut seen = Seen::default();
        let all = session(&[approved(&Value::Null), landing(2), landing(3)]);
        seen.take(Session(&all), NOON + 600_000);
        let fewer = session(&[approved(&Value::Null), landing(3)]);
        seen.take(Session(&fewer), NOON + 600_000);
        assert_eq!(
            refs(&seen),
            ["o#1", "o#3"],
            "the second, taken back while an older review still stands unanswered, was kept"
        );
    }
}
