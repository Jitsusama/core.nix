//! Joel's presses on the rows src/tell.rs makes, taken back from the
//! launcher: `{"ask": <verb>, "key": <row's key>}`. A press acts only on a
//! row served now, and only with a verb that row offers, so a row gone
//! or changed since it was drawn is refused rather than acted on, and
//! nothing in the ask but the row's key and verb is believed: what a
//! press does comes from the row as it stands on disk. Who may press is
//! src/peer.rs's to say, before this is asked.
//!
//! - `resume` marks a stop resumed by Joel, as `pineapple resume` does.
//! - `widen` makes a stop reach everything, keeping what it reached.
//! - `stop` makes an alert's saying a stop of its own, reaching what a
//!   stop said there would have, as if the safe word had been said. It
//!   stands though a stop of that saying was resumed before, or one
//!   in shadow is kept under its name.
//! - `approve` resumes what someone else's resume reaches.
//! - `dismiss` only hides the row, until something is heard there
//!   since: said new, found an alert by a later weighing, or first
//!   written live.
//!
//! Every press is written to acted.jsonl, which hides what it answered.

use std::io;
use std::path::Path;

use serde_json::{Value, json};

use crate::pause::typed::{first_unread, record_unread, unseen};
use crate::placed::{self, Unsynced};
use crate::record;
use crate::resume;
use crate::tell;
use crate::vocabulary::Words;

/// The asks a press makes.
pub const VERBS: [&str; 5] = ["resume", "widen", "stop", "approve", "dismiss"];

/// Who every press is written down as made by.
const BY: &str = "joel";

/// Why a press was refused, by the interface's error code and a message.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused {
    /// The error's code.
    pub code: &'static str,
    /// What went wrong, for the journal and the launcher.
    pub message: String,
}

impl Refused {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The answer the socket gives for it.
    #[must_use]
    pub fn answer(&self) -> Value {
        json!({"error": {"code": self.code, "message": self.message}})
    }
}

/// Takes the press `said` under the state folder `state` at `now`
/// (milliseconds since the epoch), answering what it did.
///
/// # Errors
///
/// A press on no row served now, with a verb its row doesn't offer, or
/// one whose records couldn't be written.
pub fn press(state: &Path, said: &Value, now: u64, words: &Words) -> Result<Value, Refused> {
    let verb = said["ask"].as_str().unwrap_or_default();
    let key = said["key"].as_str().unwrap_or_default();
    let kept = tell::kept(state);
    let rows = tell::rows(&kept, now, words);
    let row = rows
        .iter()
        .find(|row| row["key"] == key && row["shadow"] == false)
        .ok_or_else(|| gone(&kept, &state.join("stops"), verb, key))?;
    let offered = row["acts"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|act| act["ask"]["ask"] == verb);
    if !offered {
        return Err(Refused::new(
            "not-offered",
            format!("{key:?} doesn't offer {verb:?}"),
        ));
    }
    let stops = state.join("stops");
    let failed = |error: io::Error| Refused::new("failed", error.to_string());
    let done = match verb {
        "resume" => resume_row(&stops, key, row["stop"].as_str().unwrap_or_default(), now)?,
        "widen" => {
            let stop = row["stop"].as_str().unwrap_or_default();
            widen(&stops, key, stop, now)?;
            json!({"widened": stop})
        }
        "stop" => {
            let id = row["saying"].as_str().unwrap_or_default();
            let said = said_whole(&kept, id, row);
            stand(&stops, id, &stopped(row, &said, now)).map_err(failed)?;
            json!({"stopped": id})
        }
        "approve" => json!({"resumed": approve(&stops, row, now).map_err(failed)?}),
        _ => json!({"dismissed": key}),
    };
    record::append(
        &state.join("acted.jsonl"),
        &json!({"at": now, "act": verb, "key": key, "by": BY}),
    )
    .map_err(failed)?;
    Ok(done)
}

/// Refuses a press on the row `key`, which isn't offered now. A stop's
/// row is made of a record that was read, so a `resume` or a `widen`
/// pressed on a stop whose record under `stops` the read `kept` is of
/// left unread, or didn't reach in a folder not listed whole, finds no
/// row while that stop may stand: the journal is warned, by the path
/// with why, of the same read the refusal is of, and the refusal's
/// code is `unread`, so the launcher doesn't say of a stop that may
/// stand that it moved on, which is what it says of `gone`. The code
/// is a fixed word and its message names the row alone: no path and
/// no word of what failed goes in the answer. In a folder that
/// listed whole, a row gone any other way is `gone` and says nothing
/// more, as is one whose record is kept under another name than its
/// stop's id gives. A key is matched by the name its id gives a
/// record's file, so one that differs from an unread record's id
/// only in what that name folds is `unread` too. Where the folder
/// didn't list whole, a stop's record may be among what the listing
/// didn't come to, so a `resume` or a `widen` on a key of a stop's
/// shape is `unread` there, whether or not a stop was ever kept by
/// it, unless the listing read a record under the name the key's id
/// gives: that key is `gone`, as in a folder that listed whole.
/// Every other verb is `gone` wherever it finds no row.
fn gone(kept: &tell::Kept, stops: &Path, verb: &str, key: &str) -> Refused {
    let does = match verb {
        "resume" => Some("resumes"),
        "widen" => Some("widens"),
        _ => None,
    };
    let stop = key
        .strip_prefix(tell::KIND)
        .and_then(|id| id.strip_prefix(':'));
    does.zip(stop)
        .and_then(|(does, id)| unread_stop(stops, &kept.unread, does, key, id))
        .unwrap_or_else(|| Refused::new("gone", format!("no row {key:?} is offered now")))
}

/// The refusal of a press on the row `key` that `does` something to
/// the stop `id`, where a read of `stops` left that stop's record
/// `unread`, which the journal is warned of; none where it read.
fn unread_stop(
    stops: &Path,
    unread: &resume::Unread,
    does: &str,
    key: &str,
    id: &str,
) -> Option<Refused> {
    let what = record_unread(stops, unread, &record::file_name(id))?;
    journalled(&may_stand(&what, does));
    Some(Refused::new(
        "unread",
        format!("the record of {key:?} couldn't be read, so its stop may stand"),
    ))
}

/// What a press says in the journal, as a warning, of `what` among
/// the stops that went unread: the words `pineapple stops` says of
/// it ([`unseen`]), which keep a name there from writing a line of its
/// own, and what no press `does` to it.
fn may_stand(what: &str, does: &str) -> String {
    format!("<4>{}; a press {does} none it can't read", unseen(what))
}

/// What the alert's saying `id` said, whole, as the reader heard it: its
/// newest live decision line's text, as its row is made of, since the
/// row shows only its gist; the row's words where no line names it.
fn said_whole(kept: &tell::Kept, id: &str, row: &Value) -> Value {
    kept.decisions
        .iter()
        .rev()
        .find(|line| line["key"] == id && line["shadow"] == false)
        .map_or_else(|| row["words"].clone(), |line| line["text"].clone())
}

/// A stop of Joel's making from an alert's row: its saying, said as
/// `words`, reaching what a stop said there would have.
fn stopped(row: &Value, words: &Value, now: u64) -> Value {
    json!({
        "id": row["saying"],
        "shadow": false,
        "said_by": row["said_by"],
        "where": row["link"],
        "words": words,
        "said_at": row["said_at"],
        "heard_at": now,
        "by_joel": false,
        "stopped_by": BY,
        "reaches": row["reaches"],
        "fell_back": row["fell_back"],
        "resumed": Value::Null,
    })
}

/// Makes `stop`, Joel's own of the saying `id`, stand. Where a live
/// stop already stands under that saying, the same stop said again,
/// it is left as it stands and marked as pressed, when and by whom,
/// so a resume of his said before the press doesn't end what he
/// pressed after it (`all_before` in src/resume.rs). The mark is
/// synced before it takes the record's place, as a widening is, so
/// such a press waits on the disk with the folder held, where before
/// the mark it wrote nothing. One that can't be written is said in
/// the journal and fails no press: the stop stands as it did. The mark is this machine's
/// alone: the carrier leaves it off what it gives and compares
/// (src/pause/carry.rs), so a press gives no machine its stop again.
/// A record that holds nothing isn't left: a stop resumed since,
/// as his own earlier press on the saying may have been, one a reader
/// wrote in shadow, or what reads and is no record. His stop is
/// written over such a one, in place at once as a stop said is, so no
/// press answers that it stopped with nothing made to stand. What is
/// there is read once, with the folder held (src/placed/hold.rs), so
/// a resume that listed the record before can't put its copy back
/// over his stop, and what is marked or written over is what was
/// read. What the record there said goes with it, its resume
/// too where that was of a stop in shadow, which is kept nowhere
/// else, so what it said is written to the journal, and before his
/// stop takes its place, so a daemon ended at the stop's syncs has
/// said it; a stop that then can't be written is said as refused
/// after it. The stop takes the
/// saying's id a second time, and what is counted by that id counts
/// both: the sessions its row says it parked are those either parked,
/// and a reply sent where it was said counts again while it stands.
/// Standing live, it is carried to the other machines as any stop is,
/// over a copy of the one before (src/pause/carry.rs).
///
/// # Errors
///
/// Why the stop couldn't be written, or why what is there couldn't be
/// read, which is then left as it is.
fn stand(stops: &Path, id: &str, stop: &Value) -> io::Result<()> {
    std::fs::create_dir_all(stops)?;
    let _alone = placed::alone(stops);
    let path = stops.join(format!("{}.json", record::file_name(id)));
    let mut pressed = match placed::there(&path)? {
        Some(there) if there["shadow"] == false && !resume::ended(&there) => there,
        there => {
            if let Some(was) = there.as_ref().map(was) {
                journalled(&format!(
                    "<5>writing Joel's stop of {id} over what held nothing there: {was}"
                ));
            }
            return placed::place(&path, stop, Unsynced::Stands);
        }
    };
    pressed["pressed"] = json!({"at": stop["heard_at"], "by": BY});
    if let Err(error) = placed::place(&path, &pressed, Unsynced::Left) {
        journalled(&format!(
            "<4>couldn't mark the stop of {id} as pressed where it stands, so a resume \
             of Joel's said before this press may still end it: {error}"
        ));
    }
    Ok(())
}

/// Says `line` in the journal. Where this is built for its tests the
/// line is noted in its place, on the thread that pressed, so a case
/// can hold what a press said.
fn journalled(line: &str) {
    #[cfg(test)]
    tests::SAID.with_borrow_mut(|said| said.push(line.to_owned()));
    #[cfg(not(test))]
    eprintln!("{line}");
}

/// What a record written over said, for the journal: who said its
/// stop or pressed it, when it was heard, what it reached, and how it
/// came to hold nothing; or that it was no record.
fn was(there: &Value) -> Value {
    if !there.is_object() {
        return json!("no record");
    }
    json!({
        "said_by": there["said_by"],
        "stopped_by": there["stopped_by"],
        "heard_at": there["heard_at"],
        "shadow": there["shadow"],
        "reaches": there["reaches"],
        "widened": there["widened"],
        "pressed": there["pressed"],
        "resumed": there["resumed"],
    })
}

/// Resumes what a resume asked for reaches: each reach its row names, and
/// every stop where that's everything. Each reach reads the stops anew,
/// and what those reads left unread is said once for them all, of the
/// first that left something ([`ended`]).
fn approve(stops: &Path, row: &Value, now: u64) -> io::Result<Vec<String>> {
    let mut resumed = Vec::new();
    let mut told = false;
    for reach in row["reaches"].as_array().into_iter().flatten() {
        let scope = match reach.as_str().unwrap_or_default() {
            "everything" => "all",
            reach => reach,
        };
        resumed.extend(ended(
            stops,
            resume::resume(stops, scope, now, BY)?,
            &mut told,
        ));
    }
    Ok(resumed)
}

/// Resumes the stop `id` of the row `key`, and answers what it ended.
/// Its row was made of a record that read; where this read of the
/// stops ends none and leaves that record unread the stop may stand,
/// so the press is refused as a widen's is ([`widen`]): it isn't
/// answered as done, which would be kept as acted on.
fn resume_row(stops: &Path, key: &str, id: &str, now: u64) -> Result<Value, Refused> {
    let failed = |error: io::Error| Refused::new("failed", error.to_string());
    let resumed = resume::resume(stops, id, now, BY).map_err(failed)?;
    let unread = resumed.ended.is_empty().then_some(&resumed.unread);
    match unread.and_then(|unread| unread_stop(stops, unread, "resumes", key, id)) {
        Some(refused) => Err(refused),
        None => Ok(json!({"resumed": ended(stops, resumed, &mut false)})),
    }
}

/// The stops a press resumed, its journal saying when the resume couldn't
/// be kept for a stop heard late, and what of `stops` its read left
/// unread first, by its path with why: a stop there that couldn't be
/// read is resumed by no press, and may stand whatever the press
/// answers. That is said where `told` isn't yet so, which it then is,
/// so a press that reads the stops for each of its reaches says it
/// once.
fn ended(stops: &Path, resumed: resume::Resumed, told: &mut bool) -> Vec<String> {
    if let Some(why) = &resumed.unkept {
        journalled(&format!("<3>{why}"));
    }
    if let Some(what) = first_unread(stops, &resumed.unread).filter(|_| !*told) {
        journalled(&may_stand(&what, "resumes"));
        *told = true;
    }
    resumed.ended
}

/// Makes the stop `id` reach everything, keeping what it reached before
/// and when it was widened, written whole, synced and renamed into
/// place, so a power loss leaves the stop as it was or widened, and
/// this writes no record that can't be read, which would end it. One
/// that can't be synced is so answered and the stop left as it was:
/// narrower, and no less likely to last than before. Once found among
/// the stops standing its record is read again with the folder held,
/// and the folder kept so to its place (src/placed/hold.rs), so it
/// widens the stop as it stands then, not one resumed since. Its
/// row, `key`, was made of a record that read; where this read of
/// the stops leaves that record unread the stop may stand, so the
/// press is refused as one on a row unread is ([`gone`]), and isn't
/// told that the stop no longer stands.
fn widen(stops: &Path, key: &str, id: &str, now: u64) -> Result<(), Refused> {
    let failed = |error: io::Error| Refused::new("failed", error.to_string());
    let gone = || Refused::new("failed", "that stop no longer stands");
    let (standing, unread) = resume::read(stops);
    let Some(stop) = standing.into_iter().find(|stop| stop.id == id) else {
        return Err(unread_stop(stops, &unread, "widens", key, id).unwrap_or_else(gone));
    };
    let _alone = placed::alone(stops);
    let mut record = placed::there(&stop.file)
        .map_err(failed)?
        .filter(|there| !resume::ended(there))
        .ok_or_else(gone)?;
    if let Some(fields) = record.as_object_mut() {
        let was = fields.get("reaches").cloned().unwrap_or(Value::Null);
        fields.insert("was_reaching".to_owned(), was);
        fields.insert("reaches".to_owned(), json!(["everything"]));
        fields.insert("widened".to_owned(), json!({"at": now, "by": BY}));
    }
    placed::place(&stop.file, &record, Unsynced::Left).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    mod holding;
    mod offered;
    mod unread;
    mod weighed;

    thread_local! {
        /// Each line a press on this thread said in the journal.
        pub(super) static SAID: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// What [`stand`] answers, and what it said in the journal.
    fn stood(stops: &Path, id: &str, stop: &Value) -> (io::Result<()>, Vec<String>) {
        SAID.take();
        let stood = stand(stops, id, stop);
        (stood, SAID.take())
    }

    fn state(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pineapple-acts-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("stops")).expect("a scratch state folder");
        dir
    }

    fn stop(dir: &Path, id: &str, reaches: &[&str], shadow: bool) {
        let record = json!({"id": id, "shadow": shadow, "reaches": reaches, "heard_at": 1,
            "fell_back": false, "by_joel": false, "resumed": null});
        fs::write(
            dir.join("stops").join(format!("{id}.json")),
            record.to_string(),
        )
        .expect("a stop is written");
    }

    fn decision(dir: &Path, line: &Value) {
        record::append(&dir.join("decisions.jsonl"), line).expect("a decision is written");
    }

    fn record_of(dir: &Path, id: &str) -> Value {
        let file = dir.join("stops").join(format!("{id}.json"));
        serde_json::from_str(&fs::read_to_string(file).expect("kept")).expect("json")
    }

    fn ask(verb: &str, key: &str) -> Value {
        json!({"ask": verb, "key": key})
    }

    /// The key of the alert [`joked`] has offered.
    const JOKE: &str = "pineapple:joke:slack:C1:1.0";

    /// Has a saying waved through as a joke, live, so its alert offers
    /// a Stop.
    fn joked(dir: &Path) {
        let said = json!({"key": "slack:C1:2.0", "thread": "slack:C1:1.0",
            "verdict": "waved:joke", "heard_at": 10, "by_joel": false, "shadow": false,
            "text": "pineapple override jk", "author": "U0OTHER001",
            "link": "https://example.slack.com/archives/C1/p2",
            "reaches": [], "would_reach": ["pr:example/shop#12"], "would_fall_back": false});
        decision(dir, &said);
    }

    #[test]
    fn stop_on_a_saying_written_down_again_takes_its_last_live_line() {
        let dir = state("twice");
        let line = |text: &str, reach: &str, heard_at: u64| {
            json!({"key": "slack:C1:2.0", "thread": "slack:C1:1.0", "verdict": "waved:joke",
                "heard_at": heard_at, "by_joel": false, "shadow": false, "text": text,
                "link": "https://example.slack.com/archives/C1/p2", "author": "U0OTHER001",
                "reaches": [], "would_reach": [reach], "would_fall_back": false})
        };
        decision(
            &dir,
            &line("pineapple override jk", "pr:example/shop#12", 10),
        );
        // The round weighed again, the message edited between.
        decision(
            &dir,
            &line("pineapple override, really", "quest:QEST-A", 15),
        );
        // And weighed once more by a reader in shadow, edited again.
        let mut shadowed = line("pineapple override, in shadow", "quest:QEST-B", 18);
        shadowed["shadow"] = json!(true);
        decision(&dir, &shadowed);
        let words = Words::default();
        press(
            &dir,
            &ask("stop", "pineapple:joke:slack:C1:1.0"),
            20,
            &words,
        )
        .expect("stops");
        let made = resume::standing(&dir.join("stops"));
        assert!(
            made.len() == 1
                && made[0].record["words"] == "pineapple override, really"
                && made[0].record["reaches"] == json!(["quest:QEST-A"]),
            "the stop Joel's press makes says and reaches what the saying's last live \
             line does, as its row showed, and nothing of the line before it, nor of one \
             a reader in shadow wrote after: {:?}",
            made.iter().map(|stop| &stop.record).collect::<Vec<_>>()
        );
    }

    #[test]
    fn stop_on_a_waved_joke_makes_a_stop_reaching_what_it_would_have() {
        let dir = state("joke");
        let said = format!("pineapple override jk\n\n{}", "and more ".repeat(50));
        decision(
            &dir,
            &json!({"key": "slack:C1:2.0", "thread": "slack:C1:1.0", "verdict": "waved:joke",
                "heard_at": 10, "by_joel": false, "shadow": false, "text": said,
                "link": "https://example.slack.com/archives/C1/p2", "author": "U0OTHER001",
                "reaches": [], "would_reach": ["pr:example/shop#12"], "would_fall_back": false}),
        );
        let key = "pineapple:joke:slack:C1:1.0";
        let words = Words::default();
        press(&dir, &ask("stop", key), 20, &words).expect("stops");
        let made = resume::standing(&dir.join("stops"));
        assert_eq!(made.len(), 1, "one stop made");
        assert_eq!(
            made[0].record["reaches"],
            json!(["pr:example/shop#12"]),
            "reaching what a stop said there would"
        );
        assert_eq!(
            made[0].record["shadow"], false,
            "and live, since its alert was"
        );
        assert_eq!(
            made[0].record["words"], said,
            "keeping the whole saying, not the gist its row shows"
        );
        let rows = tell::rows(&tell::kept(&dir), 30, &words);
        let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
        assert_eq!(
            keys,
            ["pineapple:slack:C1:2.0"],
            "the alert is gone and the stop is offered in its place"
        );
    }

    #[test]
    fn stop_on_a_saying_makes_it_stand_over_a_stop_of_it_that_holds_nothing() {
        let key = JOKE;
        let words = Words::default();
        let there = |shadow: bool, resumed: Value| {
            json!({"id": "slack:C1:2.0", "shadow": shadow, "reaches": ["quest:QEST-A"],
                "heard_at": 5, "fell_back": false, "by_joel": false, "resumed": resumed})
        };
        // A stop of the saying resumed before, as an earlier press of
        // his was, one a reader wrote in shadow, and what is no record.
        let hold_nothing = [
            ("resumed", there(false, json!({"at": 7, "by": "joel"}))),
            ("shadowed", there(true, Value::Null)),
            ("no-record", json!(["not", "a", "record"])),
        ];
        for (name, there) in hold_nothing {
            let dir = state(name);
            joked(&dir);
            record::keep(&dir.join("stops"), "slack:C1:2.0", &there).expect("one is kept");
            // A session the stop under that id parked while it stood.
            let parked = json!({"stop": "slack:C1:2.0", "session": "a"});
            record::append(&dir.join("parked.jsonl"), &parked).expect("it is noted");
            let done = press(&dir, &ask("stop", key), 20, &words);
            let made = record_of(&dir, "slack-C1-2.0");
            assert!(
                done == Ok(json!({"stopped": "slack:C1:2.0"}))
                    && made["stopped_by"] == "joel"
                    && made["shadow"] == false
                    && made["resumed"].is_null()
                    && made["heard_at"] == 20
                    && made["reaches"] == json!(["pr:example/shop#12"]),
                "a press that answers it stopped has made the stop stand, live, over \
                 what held nothing under its name ({name}): {done:?} {made}"
            );
            let rows = tell::rows(&tell::kept(&dir), 30, &words);
            let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
            assert_eq!(
                keys,
                ["pineapple:slack:C1:2.0"],
                "and the stop is offered in the alert's place ({name})"
            );
            assert_eq!(
                rows[0]["parked"], 1,
                "its row counts what was parked under its id before, too ({name})"
            );
        }

        // A live stop of the saying that stands is the same stop.
        let dir = state("stands");
        joked(&dir);
        let mut stands = there(false, Value::Null);
        record::keep(&dir.join("stops"), "slack:C1:2.0", &stands).expect("one is kept");
        press(&dir, &ask("stop", key), 20, &words).expect("stops");
        stands["pressed"] = json!({"at": 20, "by": BY});
        assert_eq!(
            record_of(&dir, "slack-C1-2.0"),
            stands,
            "a live stop of the saying that stands is left as it is, but for when \
             he pressed it"
        );

        // What is there and can't be read is left, and the press fails.
        // A link to itself never reads, and a record could take its
        // place, so only the read's failing keeps the press off it.
        let dir = state("unread");
        joked(&dir);
        let looped = dir.join("stops/slack-C1-2.0.json");
        std::os::unix::fs::symlink("slack-C1-2.0.json", &looped).expect("a link to itself");
        let refused = press(&dir, &ask("stop", key), 20, &words);
        let rows = tell::rows(&tell::kept(&dir), 30, &words);
        assert!(
            refused
                .as_ref()
                .is_err_and(|refused| refused.code == "failed")
                && rows.iter().any(|row| row["key"] == key)
                && fs::symlink_metadata(&looped).is_ok_and(|there| there.is_symlink()),
            "a press that could make nothing stand says it failed and leaves the alert \
             offered, and what it couldn't read as it is: {refused:?}"
        );
    }

    #[test]
    fn a_stop_made_to_stand_says_what_the_record_it_is_written_over_said_before_it_is() {
        // No stops' folder yet, as where every saying so far was waved
        // through: the first stop kept there is then Joel's.
        let dir = state("over");
        let stops = dir.join("stops");
        fs::remove_dir(&stops).expect("no stops' folder");
        let mine = json!({"id": "s1", "shadow": false, "heard_at": 20, "resumed": null});
        let later = json!({"id": "s1", "shadow": false, "heard_at": 21, "resumed": null});
        let ((stands, said), held) = placed::held(|| stood(&stops, "s1", &mine));
        assert!(
            stands.is_ok() && said.is_empty() && record_of(&dir, "s1") == mine,
            "it stands where no folder was, nothing there to say anything of: \
             {stands:?} {said:?}"
        );
        assert_eq!(
            held,
            [true, true],
            "its folder made before it is asked for, so held as any is, from the \
             read to the record's place"
        );
        let (stands, said) = stood(&stops, "s1", &later);
        let mut marked = mine.clone();
        marked["pressed"] = json!({"at": 21, "by": BY});
        assert!(
            stands.is_ok() && said.is_empty() && record_of(&dir, "s1") == marked,
            "a live stop that stands is left, marked as pressed when the press was, \
             and nothing is said of it: {stands:?} {said:?}"
        );
        fs::write(stops.join("s1.json"), "{\"id\": \"s1\", \"resu").expect("one torn");
        let (stands, said) = stood(&stops, "s1", &mine);
        assert!(
            stands.is_ok() && said.is_empty() && record_of(&dir, "s1") == mine,
            "what doesn't read as a record is written over, having said nothing: \
             {stands:?} {said:?}"
        );
        let resumed = json!({"id": "s1", "shadow": false, "said_by": "U0OTHER001",
            "words": "pineapple", "heard_at": 5, "reaches": ["quest:QEST-A"],
            "widened": {"at": 6, "by": "joel"}, "pressed": {"at": 6, "by": "joel"},
            "resumed": {"at": 7, "by": "joel"}});
        fs::write(stops.join("s1.json"), resumed.to_string()).expect("one resumed");
        let was = json!({"said_by": "U0OTHER001", "stopped_by": null, "heard_at": 5,
            "shadow": false, "reaches": ["quest:QEST-A"], "widened": {"at": 6, "by": "joel"},
            "pressed": {"at": 6, "by": "joel"}, "resumed": {"at": 7, "by": "joel"}});
        let over = |was: &Value| {
            vec![format!(
                "<5>writing Joel's stop of s1 over what held nothing there: {was}"
            )]
        };
        let (stands, said) = stood(&stops, "s1", &later);
        assert_eq!(
            said,
            over(&was),
            "one resumed says who said it, what it reached and how it ended, not its words"
        );
        assert!(
            stands.is_ok() && record_of(&dir, "s1") == later,
            "and his stop stands in its place: {stands:?}"
        );
        fs::write(stops.join("s1.json"), "[1]").expect("no record");
        let (stands, said) = stood(&stops, "s1", &mine);
        assert!(
            stands.is_ok() && said == over(&json!("no record")),
            "what reads and is no record says so: {stands:?} {said:?}"
        );
        // A folder where the stop is written first, so it can't be.
        fs::write(stops.join("s1.json"), resumed.to_string()).expect("one resumed");
        fs::create_dir(stops.join("s1.new")).expect("a folder in the way");
        let (stands, said) = stood(&stops, "s1", &later);
        assert!(
            stands.is_err() && said == over(&was) && record_of(&dir, "s1") == resumed,
            "what the record said is said before his stop is written, so it is said \
             though the stop then can't be, as it is where the daemon ends at the \
             stop's syncs: {stands:?} {said:?}"
        );
    }

    /// A resume of everything that listed the stops `dir` holds, the
    /// shadow stop `a` and one of the joke's saying, before `since`
    /// was done, as a writer between its listing and its reaching the
    /// second does: what it resumed, and the saying's record after.
    fn raced(dir: &Path, only_shadow: bool, since: &dyn Fn()) -> (Vec<String>, Value) {
        joked(dir);
        stop(dir, "a", &["everything"], true);
        let listed = json!({"id": "slack:C1:2.0", "shadow": true, "reaches": ["everything"],
            "heard_at": 5, "resumed": null});
        fs::write(dir.join("stops/slack-C1-2.0.json"), listed.to_string()).expect("one kept");
        let done = std::cell::Cell::new(false);
        let resumed = resume::resume_only(&dir.join("stops"), "all", 30, BY, |record| {
            if !done.replace(true) {
                since();
            }
            !only_shadow || record["shadow"] != false
        })
        .expect("resumes");
        (resumed, record_of(dir, "slack-C1-2.0"))
    }

    #[test]
    fn a_resume_leaves_a_stop_written_since_it_listed_the_one_before() {
        let words = Words::default();
        let dir = state("raced-pressed");
        let (resumed, made) = raced(&dir, true, &|| {
            press(&dir, &ask("stop", JOKE), 20, &words).expect("stops");
        });
        assert!(
            resumed == ["a"] && made["stopped_by"] == "joel" && made["resumed"].is_null(),
            "a stop Joel pressed over one a resume had listed stands, and isn't \
             answered as resumed: {resumed:?} {made}"
        );
        let dir = state("raced-widened");
        let (resumed, made) = raced(&dir, false, &|| {
            widen(
                &dir.join("stops"),
                "pineapple:slack:C1:2.0",
                "slack:C1:2.0",
                8,
            )
            .expect("widened");
        });
        assert!(
            resumed == ["a", "slack:C1:2.0"]
                && made["resumed"] == json!({"at": 30, "by": BY})
                && made["widened"] == json!({"at": 8, "by": BY})
                && made["was_reaching"] == json!(["everything"]),
            "one widened since the listing is resumed as it was widened, not as it was \
             listed: {resumed:?} {made}"
        );
        let dir = state("raced-resumed");
        let (resumed, made) = raced(&dir, false, &|| {
            resume::resume(&dir.join("stops"), "slack:C1:2.0", 8, "another").expect("resumed");
        });
        assert!(
            resumed == ["a"] && made["resumed"] == json!({"at": 8, "by": "another"}),
            "one resumed since the listing keeps the resume it was given: {resumed:?} {made}"
        );
        let dir = state("raced-live");
        let (resumed, made) = raced(&dir, true, &|| {
            // Heard the same moment as the one listed, and live.
            let live = json!({"id": "slack:C1:2.0", "shadow": false, "reaches": ["everything"],
                "heard_at": 5, "resumed": null});
            fs::write(dir.join("stops/slack-C1-2.0.json"), live.to_string()).expect("one live");
        });
        assert!(
            resumed == ["a"] && made["shadow"] == false && made["resumed"].is_null(),
            "what is there is picked again as it reads with the folder held, so one a \
             resume of shadow stops listed in shadow and finds live is left standing: \
             {resumed:?} {made}"
        );
    }

    #[test]
    fn approve_resumes_what_someone_elses_resume_reaches() {
        let dir = state("approve");
        stop(&dir, "s1", &["quest:QEST-A"], false);
        stop(&dir, "s2", &["quest:QEST-B"], false);
        decision(
            &dir,
            &json!({"key": "slack:C1:3.0", "thread": "t", "verdict": "resume-asked",
                "heard_at": 10, "by_joel": false, "shadow": false, "reaches": ["quest:QEST-A"]}),
        );
        let answer = press(
            &dir,
            &ask("approve", "pineapple:resume:t"),
            20,
            &Words::default(),
        )
        .expect("approves");
        assert_eq!(answer["resumed"], json!(["s1"]), "only the stop it names");
        assert!(
            record_of(&dir, "s2")["resumed"].is_null(),
            "the other still stands"
        );
    }
}
