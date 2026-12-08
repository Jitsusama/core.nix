//! What a stop's record keeps of a show in parts. Where one show of
//! the running units gets no answer, the record says when it was asked
//! and what it came to, so the looks of the hour after ask the parts at
//! once and don't wait on it again; a show systemd refuses costs no
//! wait, and is kept by none.

use std::fs;
use std::path::Path;

use pineapple::pause::{self, Tending};
use serde_json::Value;

use super::parts::{ALL, AT_LOOK, LATE, SECOND, Whole, crowded, froze, shows, work_and};
use super::standing::{tended, whys};
use super::{FORKS, Machine, asked_with, json, plan, resumed, running, scratch};

/// What a show killed at its limit comes to.
const UNANSWERED: &str = "no answer in 6 s";

/// What a look tells where every part was shown and the one show got
/// no answer, at that look or as the record keeps it.
const KEPT: &str = "couldn't show the running units in one ask within the last hour: no \
                    answer in 6 s, so each look shows them in parts and takes longer, \
                    though none of agents' work goes unlisted; one ask is tried again hourly";

/// How that begins where the record couldn't be written to keep it.
const UNKEPT: &str = "couldn't show the running units in one ask: no answer in 6 s, so each \
                      look shows them in parts and takes longer, though none of agents' \
                      work goes unlisted; one ask is tried again at each look, as the \
                      stop's record couldn't be written to keep that it got no answer: ";

/// What a look tells where the one show got no answer, and then the
/// first part none either.
const NONE_SHOWN: &str = "couldn't list agents' work: systemd named the running units, and \
                          showing them all got no answer in 6 s, so any started since the \
                          stop runs on; it is listed again at each look";

/// What it tells where it took the record's word, and the first part
/// got no answer.
const NO_PART: &str = "couldn't list agents' work: systemd named the running units, and \
                       showing them in parts got no answer in 6 s, so any started since the \
                       stop runs on; it is listed again at each look";

/// How long a record's word of the one show is taken, in milliseconds.
const HOUR: u64 = 3_600_000;

/// [`crowded`], whose show of them all gets no answer while each part
/// is shown.
fn slow() -> Machine {
    let mut here = crowded();
    here.refusing = Some(ALL);
    here.refusal = Some(UNANSWERED);
    here
}

/// What the first stop's record keeps of the one show.
fn kept(state: &Path) -> Value {
    kept_by(state, "stop-all-1")
}

/// What the record of the stop `id` keeps of the one show.
fn kept_by(state: &Path, id: &str) -> Value {
    json(&state.join(format!("paused/{id}.json")))["parted"].clone()
}

/// Has the first stop's record keep `word` of the one show.
fn keeps(state: &Path, word: &Value) {
    let path = state.join("paused/stop-all-1.json");
    let mut record = json(&path);
    record["parted"] = word.clone();
    fs::write(&path, format!("{record:#}\n")).expect("the record rewritten");
}

/// What the record would keep of a show unanswered at `at`.
fn unanswered_at(at: u64) -> Value {
    serde_json::json!({"at": at, "why": UNANSWERED})
}

/// A look at `at`: how many shows it asked, and what it told.
fn look(state: &Path, at: u64, here: &mut Machine) -> (usize, Vec<String>) {
    let tended = tended(&plan(), state, at, here);
    let told = whys(&tended).into_iter().map(str::to_owned).collect();
    (shows(here), told)
}

#[test]
fn a_stop_keeps_that_one_show_got_no_answer_and_its_looks_ask_the_parts_at_once() {
    let state = scratch("parted-kept");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), kept(&state), froze(&state)),
        (3, unanswered_at(1), work_and(&[LATE])),
        "the stop waits on the one show, takes two parts, and its record keeps when \
         that show was asked and what it came to"
    );
    assert_eq!(
        (look(&state, 2, &mut here), kept(&state)),
        ((2, vec![KEPT.to_owned()]), unanswered_at(1)),
        "the look after asks two shows, tells what the one show came to from the \
         record, and leaves when it was asked as it was"
    );
    let asked = asked_with(&here, "systemctl --user show");
    assert!(
        !asked.iter().any(|ask| ask.contains(ALL)),
        "and neither is the show of them all, so the look doesn't wait on it: {asked:?}"
    );
    let frozen = asked_with(&here, "--user freeze");
    assert!(
        frozen.len() == 1 && frozen[0].contains(LATE),
        "the work the parts show is frozen again as ever: {frozen:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_show_systemd_refuses_is_kept_by_none_and_asked_again_at_each_look() {
    let state = scratch("parted-refused");
    let mut here = crowded();
    here.refusing = Some(ALL);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let (asked, told) = look(&state, 2, &mut here);
    assert_eq!(
        (asked, kept(&state)),
        (3, Value::Null),
        "a refusal costs no wait, so neither the stop nor its look keeps it, and the \
         look asks the one show before the parts"
    );
    assert!(
        told.len() == 1 && told[0].ends_with("one ask is tried again at each look"),
        "and says that it does: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parted-refused-later");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusal = None;
    let (asked, told) = look(&state, HOUR + 1, &mut here);
    assert_eq!(
        (asked, kept(&state)),
        (3, Value::Null),
        "a one show kept as unanswered and refused when asked an hour on is kept no more"
    );
    assert!(
        told.len() == 1
            && told[0].contains(": refused here, so each look")
            && told[0].ends_with("one ask is tried again at each look"),
        "and the look tells the refusal, and that each look asks it again: {told:?}"
    );
    assert_eq!(
        look(&state, HOUR + 2, &mut here).0,
        3,
        "as the look after does"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_one_show_is_asked_again_once_an_hour_is_up_and_kept_anew_where_it_fails() {
    let state = scratch("parted-hour");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (look(&state, HOUR, &mut here).0, kept(&state)),
        (2, unanswered_at(1)),
        "a look a millisecond short of an hour after the one show was asked takes \
         the record's word"
    );
    assert_eq!(
        (look(&state, HOUR + 1, &mut here), kept(&state)),
        ((3, vec![KEPT.to_owned()]), unanswered_at(HOUR + 1)),
        "an hour after, it is asked again before the parts, and the record keeps that \
         it got no answer as of this look"
    );
    assert_eq!(
        (look(&state, HOUR + 2, &mut here).0, kept(&state)),
        (2, unanswered_at(HOUR + 1)),
        "so the look after takes the record's word anew"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_one_show_that_would_answer_again_is_asked_and_forgotten_once_the_hour_is_up() {
    let state = scratch("parted-answers");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = Tending::default();
    let mut told = |at: u64, here: &mut Machine| {
        let look = tended(&plan(), &state, at, here);
        tending.lines(&look, at)
    };
    assert_eq!(
        told(2, &mut here),
        [format!(
            "<4>{KEPT}; told again hourly while it fails the same way, line 1 of at most \
             4 in the last hour"
        )],
        "a look that takes the record's word is journalled as one that asked"
    );
    here.refusing = None;
    assert_eq!(
        (told(3, &mut here), shows(&here), kept(&state)),
        (Vec::new(), 2, unanswered_at(1)),
        "within the hour the one show isn't asked, though it would answer: the look \
         takes parts still, and has nothing new to say"
    );
    assert_eq!(
        (told(HOUR + 1, &mut here), shows(&here), kept(&state)),
        (
            vec!["systemd shows the running units in one ask again".to_owned()],
            1,
            Value::Null
        ),
        "an hour on it is asked, answers, and is the only show: the record keeps \
         nothing of it, and the journal is told that it ended"
    );
    assert_eq!(
        (told(HOUR + 2, &mut here), shows(&here)),
        (Vec::new(), 1),
        "and the look after asks it alone, as one at a stop that kept nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_clock_that_reads_earlier_than_the_record_keeps_asks_the_one_show() {
    let state = scratch("parted-clock-back");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 100, &mut here).expect("stops");
    assert_eq!(
        (look(&state, 50, &mut here).0, kept(&state)),
        (3, unanswered_at(50)),
        "an hour can't be counted from a time yet to come, so the one show is asked, \
         and kept as of the clock's reading now"
    );
    assert_eq!(
        look(&state, 51, &mut here).0,
        2,
        "from which the look after counts"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_first_finds_the_one_show_unanswered_keeps_it_though_nothing_is_new() {
    let state = scratch("parted-at-look");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        kept(&state),
        Value::Null,
        "a stop whose one show answered keeps nothing of it"
    );
    here.refusing = Some(ALL);
    here.refusal = Some(UNANSWERED);
    assert_eq!(
        (look(&state, 2, &mut here), kept(&state)),
        ((3, vec![KEPT.to_owned()]), unanswered_at(2)),
        "the look that waits on it writes the record for that alone, no work or \
         timer being new to it"
    );
    assert_eq!(
        look(&state, 3, &mut here).0,
        2,
        "so the look after asks the parts at once"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_that_cant_be_written_has_the_one_show_asked_at_each_look_and_the_line_say_so() {
    let state = scratch("parted-unwritten");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let blocked = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&blocked).expect("a folder in the way of the record's write");
    here.refusing = Some(ALL);
    here.refusal = Some(UNANSWERED);
    for at in [2, 3] {
        let (asked, told) = look(&state, at, &mut here);
        assert_eq!(
            (asked, kept(&state)),
            (3, Value::Null),
            "nothing is kept, so the look after waits on the one show again"
        );
        assert!(
            told.len() == 1 && told[0].starts_with(UNKEPT) && told[0].len() > UNKEPT.len(),
            "and the one line told of the parts says so, and why, in place of saying \
             that it is asked hourly: {told:?}"
        );
    }
    fs::remove_dir(&blocked).expect("the folder out of the way");
    assert_eq!(
        (look(&state, 4, &mut here), kept(&state)),
        ((3, vec![KEPT.to_owned()]), unanswered_at(4)),
        "a look that can write the record keeps it, and says the one show is asked hourly"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_the_record_keeps_it_and_each_part_is_refused_the_one_show_is_asked_once_after_them() {
    let state = scratch("parted-each-refused");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some("--user show");
    here.refusal = Some("the bus is gone");
    assert_eq!(
        (look(&state, 2, &mut here), kept(&state)),
        (
            (
                3,
                vec![
                    "couldn't list agents' work: the bus is gone, so any started since the \
                     stop runs on; it is listed again at each look"
                        .to_owned()
                ]
            ),
            unanswered_at(1)
        ),
        "both parts are refused, so the one show is asked after them, once, with no \
         part asked over again; what is told is why it failed now, not what the record \
         keeps, which stands"
    );
    let asked = asked_with(&here, "systemctl --user show");
    assert!(
        !asked[0].contains(ALL) && asked[2].contains(ALL),
        "the parts come first, as the look took the record's word: {asked:?}"
    );
    assert_eq!(
        (look(&state, HOUR + 1, &mut here).0, kept(&state)),
        (3, unanswered_at(1)),
        "its hour up, the one show is refused as each part is; a look that listed \
         nothing leaves the record's word, which no look takes by then"
    );
    let asked = asked_with(&here, "systemctl --user show");
    assert!(
        asked[0].contains(ALL) && !asked[2].contains(ALL),
        "so the one show is asked first, ahead of the parts: {asked:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_each_part_is_refused_and_the_one_show_unanswered_a_taken_word_isnt_kept_anew() {
    let state = scratch("parted-refused-unanswered");
    let mut here = Whole {
        machine: crowded(),
        why: UNANSWERED,
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.machine.refusing = Some("--user show");
    here.machine.refusal = Some("the bus is gone");
    let mut look = |at: u64| {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        here.machine.asked.clear();
        let tended = pause::tend(&plan(), &state, "here", at, &mut here).expect("tends");
        let told: Vec<String> = whys(&tended).into_iter().map(str::to_owned).collect();
        let asked = asked_with(&here.machine, "systemctl --user show");
        (
            asked.len(),
            asked.last().is_some_and(|ask| ask.contains(ALL)),
            told,
        )
    };
    for at in [2, 3] {
        assert_eq!(
            (look(at), kept(&state)),
            ((3, true, vec![NONE_SHOWN.to_owned()]), unanswered_at(1)),
            "each part is refused, so the one show is asked after them and waited on at \
             each look; the word the look took is left as it was kept, not written anew"
        );
    }
    assert_eq!(
        (look(HOUR + 1), kept(&state)),
        (
            (3, false, vec![NONE_SHOWN.to_owned()]),
            unanswered_at(HOUR + 1)
        ),
        "its hour up, the one show is asked before the parts, and the record keeps \
         that it was"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_no_part_is_shown_a_look_waits_on_one_part_and_on_the_one_show_hourly() {
    let state = scratch("parted-none-shown");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some("--user show");
    assert_eq!(
        (look(&state, 3, &mut here), kept(&state)),
        ((1, vec![NO_PART.to_owned()]), unanswered_at(1)),
        "the first part gets no answer, and the asking ends there: the one show would \
         get none either, so the look waits on one ask where it waited on two"
    );
    let asked = asked_with(&here, "systemctl --user show");
    assert!(
        !asked[0].contains(ALL),
        "and that ask is the first part: {asked:?}"
    );
    assert_eq!(
        (look(&state, HOUR + 1, &mut here), kept(&state)),
        ((2, vec![NONE_SHOWN.to_owned()]), unanswered_at(HOUR + 1)),
        "the record's hour is up, so the one show is asked and then the first part; \
         neither is answered, and the record keeps the one show anew though no part \
         was shown"
    );
    assert_eq!(
        (look(&state, HOUR + 2, &mut here), kept(&state)),
        ((1, vec![NO_PART.to_owned()]), unanswered_at(HOUR + 1)),
        "so the look after waits on one part again, and not on the one show too"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_or_a_look_shown_no_part_keeps_that_the_one_show_got_no_answer() {
    let state = scratch("parted-stop-none");
    let mut here = crowded();
    here.refusing = Some("--user show");
    here.refusal = Some(UNANSWERED);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), kept(&state)),
        (2, unanswered_at(1)),
        "the stop's one show and its first part got no answer: its record keeps the \
         first, though it lists none of agents' work"
    );
    let (asked, told) = look(&state, 2, &mut here);
    assert!(
        asked == 1 && told.len() == 1 && told[0].contains("showing them in parts got no answer"),
        "so its look waits on one part alone, and says it of the parts: {asked} {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parted-look-none");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let blocked = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&blocked).expect("a folder in the way of the record's write");
    here.refusing = Some("--user show");
    here.refusal = Some(UNANSWERED);
    for at in [2, 3] {
        assert_eq!(
            (look(&state, at, &mut here), kept(&state)),
            ((2, vec![NONE_SHOWN.to_owned()]), Value::Null),
            "a record that can't be written keeps nothing, so each look waits on the \
             one show and a part; the line says no more than that it is listed again \
             at each look, which is so"
        );
    }
    fs::remove_dir(&blocked).expect("the folder out of the way");
    assert_eq!(
        (look(&state, 4, &mut here), kept(&state)),
        ((2, vec![NONE_SHOWN.to_owned()]), unanswered_at(4)),
        "a look that can write the record keeps what the one show came to"
    );
    assert_eq!(
        look(&state, 5, &mut here),
        (1, vec![NO_PART.to_owned()]),
        "and the look after waits on one part alone"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_the_record_keeps_it_and_one_part_would_hold_them_all_the_one_show_is_asked() {
    let state = scratch("parted-few");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.truncate(32);
    assert_eq!(
        (look(&state, 2, &mut here), kept(&state)),
        ((1, Vec::new()), Value::Null),
        "no more run than a part holds, so a part would be the show of them all: it \
         is asked, answers, and the record keeps nothing of it"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parted-few-unshown");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let ended = ["kitty-a.scope", "kitty-z.scope"];
    here.units.retain(|unit| !ended.contains(&unit.id));
    here.refusing = Some("--user show");
    for at in [2, 3] {
        assert_eq!(
            (look(&state, at, &mut here), kept(&state)),
            ((1, vec![NONE_SHOWN.to_owned()]), unanswered_at(1)),
            "and where it gets no answer, that is told as of the show of them all, \
             once asked; it is waited on at each look, no part standing in for it, \
             so the record isn't written anew to keep what it keeps already"
        );
    }
    assert_eq!(
        (look(&state, HOUR + 1, &mut here), kept(&state)),
        ((1, vec![NONE_SHOWN.to_owned()]), unanswered_at(HOUR + 1)),
        "its hour up, the look takes no word, and the record keeps this ask of the \
         one show"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_that_couldnt_name_the_running_units_leaves_what_the_record_keeps() {
    const NAMES: &str = "list-units --type=service,scope";
    let state = scratch("parted-unnamed-kept");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(NAMES);
    assert_eq!(
        (look(&state, HOUR + 1, &mut here).0, kept(&state)),
        (0, unanswered_at(1)),
        "the names got no answer, so no show was asked: the record's word, its hour \
         up, isn't kept anew for a one show that wasn't asked"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parted-unnamed");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(NAMES);
    here.refusal = Some(UNANSWERED);
    assert_eq!(
        (look(&state, 2, &mut here).0, kept(&state)),
        (0, Value::Null),
        "nor does a record that kept nothing come to keep it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_word_in_the_record_that_doesnt_read_as_no_answer_is_taken_by_no_look() {
    let state = scratch("parted-unread");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let unread = [
        serde_json::json!({"at": "1", "why": UNANSWERED}),
        serde_json::json!({"at": 1}),
        serde_json::json!({"at": 1, "why": "refused here"}),
        serde_json::json!(7),
    ];
    for (at, word) in (2..).zip(unread) {
        keeps(&state, &word);
        assert_eq!(
            (look(&state, at, &mut here), kept(&state)),
            ((3, vec![KEPT.to_owned()]), unanswered_at(at)),
            "a time that is no number, no reason, one that isn't that it got no \
             answer, or no such note at all: the one show is asked, and what it \
             came to is kept in place of {word}"
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn two_stops_take_the_word_only_where_both_records_keep_it() {
    let state = scratch("parted-two-stops");
    let mut here = slow();
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&plan(), &state, id, "here", at, &mut here).expect("stops");
    }
    let both = |state: &Path| (kept(state), kept_by(state, "stop-all-2"));
    let mut tending = Tending::default();
    let mut told = |at: u64, here: &mut Machine| {
        let look = tended(&plan(), &state, at, here);
        (shows(here), tending.lines(&look, at))
    };
    let (asked, lines) = told(3, &mut here);
    assert!(
        asked == 4 && lines.len() == 1 && lines[0].starts_with(&format!("<4>{KEPT}; ")),
        "each stop's look asks its two parts and neither the one show, and what both \
         tell is one line: {asked} {lines:?}"
    );
    assert_eq!(
        (told(HOUR + 1, &mut here), both(&state)),
        ((5, Vec::new()), (unanswered_at(HOUR + 1), unanswered_at(2))),
        "the first stop's hour is up, so its look asks the one show and keeps it anew; \
         the second's isn't, and both records keep it, so its look takes parts"
    );
    here.refusing = None;
    assert_eq!(
        (told(HOUR + 2, &mut here), both(&state)),
        (
            (
                2,
                vec!["systemd shows the running units in one ask again".to_owned()]
            ),
            (Value::Null, Value::Null)
        ),
        "the second's hour is up, so the first's look doesn't take its own record's \
         word either: each asks the one show, which answers, and no look tells from \
         a record that it got no answer beside one that was just shown them all"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_whose_record_keeps_nothing_has_the_other_ask_the_one_show_too() {
    let state = scratch("parted-one-keeps");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = None;
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops");
    assert_eq!(
        (kept(&state), kept_by(&state, "stop-all-2")),
        (unanswered_at(1), Value::Null),
        "the second stop asked the one show itself, and was answered"
    );
    assert_eq!(
        (look(&state, 3, &mut here), kept(&state)),
        ((2, Vec::new()), Value::Null),
        "so the first's look asks it within its hour, is answered, and forgets; \
         neither tells of parts"
    );
    let _ = fs::remove_dir_all(&state);
    let state = scratch("parted-other-keeps");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(ALL);
    here.refusal = Some(UNANSWERED);
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops");
    here.refusing = None;
    assert_eq!(
        (kept(&state), kept_by(&state, "stop-all-2")),
        (Value::Null, unanswered_at(2)),
        "the same the other way about: the earlier stop's record keeps nothing, and \
         the later's keeps that its own ask got no answer"
    );
    assert_eq!(
        (look(&state, 3, &mut here), kept_by(&state, "stop-all-2")),
        ((2, Vec::new()), Value::Null),
        "so the later's look asks the one show within its hour too, is answered, and \
         forgets; neither tells of parts beside a look just shown them all"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_part_unshown_at_a_look_that_takes_the_records_word_is_told_with_its_own_reason() {
    let state = scratch("parted-part-unshown");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(SECOND);
    here.refusal = None;
    assert_eq!(
        (look(&state, 2, &mut here), kept(&state)),
        ((2, vec![AT_LOOK.to_owned()]), unanswered_at(1)),
        "the second part is refused: the look tells that and why, asks no show of \
         them all, and the record's word stands"
    );
    let frozen = asked_with(&here, "--user freeze");
    assert!(
        frozen.len() == 1 && frozen[0].contains(LATE),
        "and the record's work in the part unshown is frozen again unseen: {frozen:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_shown_only_a_part_keeps_that_the_one_show_got_no_answer() {
    let state = scratch("parted-stop-part");
    let mut here = crowded();
    here.refusing = Some(SECOND);
    here.refusal = Some(UNANSWERED);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        (shows(&here), kept(&state)),
        (3, unanswered_at(1)),
        "the one show and the second part got no answer: the record keeps the first"
    );
    assert_eq!(
        look(&state, 2, &mut here).0,
        2,
        "so its look waits on the second part alone"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_resumed_and_not_yet_undone_keeps_no_look_from_taking_the_word() {
    let state = scratch("parted-beside-resumed");
    let mut here = crowded();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some(ALL);
    here.refusal = Some(UNANSWERED);
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    assert_eq!(
        (look(&state, 4, &mut here), kept_by(&state, "stop-all-2")),
        ((2, vec![KEPT.to_owned()]), unanswered_at(3)),
        "the resumed stop's record keeps nothing, but no look holds it again, so it \
         has no ask of the one show to find otherwise: the standing stop's look \
         takes its own record's word"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_that_cant_be_noted_at_a_look_that_took_the_word_leaves_the_word_kept() {
    let state = scratch("parted-unnoted");
    let mut here = slow();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let blocked = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&blocked).expect("a folder in the way of the record's write");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let (asked, told) = look(&state, 2, &mut here);
    assert!(
        asked == 2
            && told.len() == 2
            && told[0] == KEPT
            && told[1].starts_with("couldn't note agents' work"),
        "the record as it stands keeps the word still, so the one show stays hourly \
         and the line of the parts says so; only the work is told as unnoted: {told:?}"
    );
    assert_eq!(
        kept(&state),
        unanswered_at(1),
        "and what the record keeps is as it was"
    );
    let _ = fs::remove_dir_all(&state);
}
