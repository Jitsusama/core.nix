//! A carry whose hypha has ended at both ends of a link: the scratch
//! that holds its done file stays on the machine it left until its
//! settling is answered for good or its week is up, a mark of that
//! wait hurries the node's settling of it, and the mark is laid once,
//! read as nothing where it says nothing, and let go with the wait.

use super::*;
use crate::carry::settle::ended::{self, holds};
use crate::carry::{ordered, through};
use crate::share::exchange::Places;

/// The hypha HARBOR's session works on.
const HARBOUR: &str = "QEST-20261115-HARBOR";

/// A hypha another session works on.
const QUAY: &str = "QEST-20261115-QUAYED";

/// Skiff's folders under `dir`, its node's state `dir` itself, where
/// the cases' settler keeps its lines.
fn skiff(dir: &Path) -> Places {
    Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: dir.to_owned(),
    }
}

/// Keeps in skiff's record a carry of `session`, of `quest`, from
/// `from` to tern, ordered at `at`, and answers it as it reads.
fn ordered_at(
    places: &Places,
    (session, quest, from): (&str, &str, &str),
    at: jiff::Timestamp,
) -> Kept {
    let line = json!({"at": at.to_string(), "session": session, "address": session,
                      "quest": quest, "from": from, "to": "tern"});
    ordered::keep(&places.state.join(ended::CARRIES), &line).expect("the carry is kept");
    Kept {
        id: format!("{session}:{at}"),
        at,
        line,
    }
}

/// Lays `session`'s done file in skiff's handover of `quest`, as a
/// session leaving on a carry does.
fn left(places: &Places, session: &str, quest: &str) {
    let handover = through::handover(&places.scratch, quest, "skiff");
    fs::create_dir_all(&handover).expect("the handover is made");
    let done = handover.join(format!("{session}{}", through::DONE));
    fs::write(done, json!({"session": session}).to_string()).expect("the done file is laid");
}

/// Where skiff keeps its mark of `quest`.
fn mark(places: &Places, quest: &str) -> PathBuf {
    places
        .state
        .join("settles-ended")
        .join(format!("{quest}.jsonl"))
}

/// The time skiff's mark of `quest` holds, where one stands that
/// reads.
fn marked_at(places: &Places, quest: &str) -> Option<jiff::Timestamp> {
    let held = fs::read(mark(places, quest)).ok()?;
    let held: Value = serde_json::from_slice(&held).ok()?;
    held["at"].as_str()?.parse().ok()
}

/// So long after `now`, in minutes.
fn after(now: jiff::Timestamp, minutes: i64) -> jiff::Timestamp {
    now + jiff::SignedDuration::from_mins(minutes)
}

/// HARBOR's session carried from skiff an hour before `now`, its done
/// file in the scratch: the carry, as it reads.
fn harbour_left(places: &Places, now: jiff::Timestamp) -> Kept {
    let carry = ordered_at(places, ("s-harbour", HARBOUR, "skiff"), after(now, -60));
    left(places, "s-harbour", HARBOUR);
    carry
}

// A session carried on whose hypha ended inside the day left its trees
// on the machine it left for good: the hypha's scratch was taken away
// at once, the carry's done file with it, and the day's settling then
// found no done file to let a tree go by. The scratch now stays while
// such a carry has no answer kept for good, through an answer that
// pi-carry kept its trees, which is asked again by the same done file.
#[test]
fn an_ended_hyphas_scratch_stays_until_its_carrys_answer_is_kept_for_good() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    let carry = harbour_left(&places, now);
    assert!(
        holds(&places, HARBOUR, "skiff", now),
        "a carry from here with its done file in the scratch and no answer kept holds it"
    );
    assert_eq!(
        marked_at(&places, HARBOUR),
        Some(now),
        "and a mark says when it was first held, for the node to settle the carry by"
    );

    let node = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
    let held = Outcome::Held("a shell stands in w/harbour".to_owned());
    node.keep(&carry.id, &held).expect("the answer is kept");
    assert!(
        holds(&places, HARBOUR, "skiff", after(now, 1)),
        "trees pi-carry kept are asked for again by that done file, so the scratch stays"
    );

    node.keep(&carry.id, &Outcome::Settled { let_go: 2 })
        .expect("the answer is kept");
    assert!(
        !holds(&places, HARBOUR, "skiff", after(now, 2)),
        "settled for good, the carry waits on nothing in the scratch"
    );
    assert!(
        !mark(&places, HARBOUR).exists(),
        "and the mark is let go at that same try"
    );
}

// A scratch held protects only a done file that lies in it: with none,
// pi-carry lets nothing go whenever it is asked. A carry another
// machine ordered left no trees here, and a hypha named as a path
// names no scratch of its own and no mark.
#[test]
fn a_scratch_is_held_only_for_a_carry_from_here_whose_done_file_lies_in_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    harbour_left(&places, now);
    ordered_at(&places, ("s-quay", QUAY, "skiff"), after(now, -60));
    let handover = through::handover(&places.scratch, QUAY, "skiff");
    fs::create_dir_all(handover).expect("a handover with no done file in it");
    let wren = "QEST-20261115-WRENCH";
    ordered_at(&places, ("s-wren", wren, "kestrel"), after(now, -60));
    left(&places, "s-wren", wren);
    let sideways = format!("../scratch/{HARBOUR}");
    ordered_at(&places, ("s-side", &sideways, "skiff"), after(now, -60));
    left(&places, "s-side", &sideways);

    let held = [HARBOUR, QUAY, wren, &sideways].map(|quest| holds(&places, quest, "skiff", now));
    assert_eq!(
        held,
        [true, false, false, false],
        "held for the carry whose done file lies there alone: not for one with no done \
         file, one carried from kestrel, or a hypha named as a path"
    );
    let marks = fs::read_dir(places.state.join("settles-ended")).expect("the marks are listed");
    let marks: Vec<_> = marks
        .map(|mark| mark.expect("a mark is read").file_name())
        .collect();
    assert_eq!(
        marks,
        [format!("{HARBOUR}.jsonl").as_str()],
        "and only that hypha has a mark, by its own name"
    );
}

// The mark says when the hypha was found ended, so the node hurries
// only the carries ordered before it: a hypha grown again and carried
// again keeps that later carry's day.
#[test]
fn a_carry_ordered_after_its_hyphas_mark_keeps_its_day() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    let before = ordered_at(&places, ("s-harbour", HARBOUR, "skiff"), after(now, -120));
    left(&places, "s-harbour", HARBOUR);
    let laid = holds(&places, HARBOUR, "skiff", after(now, -60));
    let since = ordered_at(&places, ("s-quay", HARBOUR, "skiff"), after(now, -30));
    let node = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
    let due = [&before, &since].map(|carry| node.due(carry, &State::Arrived, "skiff", now));
    assert_eq!(
        (laid, due),
        (true, [true, false]),
        "the carry ordered before the mark is settled now, inside its day, and the one \
         ordered after it waits its day"
    );
}

// Hurried or not, a carry is settled only once its node saw its session
// where it went. One never seen there holds the scratch to the end of
// its week, and then the scratch goes, the log saying which carry never
// settled, since its trees then stay for good.
#[test]
fn a_carry_never_seen_where_it_went_is_not_hurried_and_holds_its_scratch_a_week() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    let carry = harbour_left(&places, now);
    let laid = holds(&places, HARBOUR, "skiff", now);
    let node = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
    let due = [
        (State::Arrived, "skiff"),
        (State::Carrying, "skiff"),
        (State::Back, "skiff"),
        (State::Arrived, "tern"),
    ]
    .map(|(state, here)| node.due(&carry, &state, here, now));
    assert_eq!(
        (laid, due),
        (true, [true, false, false, false]),
        "settled now only as arrived, from here: not while it is seen nowhere, nor back \
         here, nor by a node of another machine"
    );

    let nearly = now + jiff::SignedDuration::from_hours(7 * 24 - 2);
    let past = now + jiff::SignedDuration::from_hours(7 * 24);
    assert_eq!(
        [nearly, past].map(|at| holds(&places, HARBOUR, "skiff", at)),
        [true, false],
        "the scratch stays to the end of the week from the carry's order, and no longer"
    );
    assert!(
        !mark(&places, HARBOUR).exists(),
        "the mark goes as the week ends"
    );
    let said = crate::lines::said_holding("never settled");
    assert!(
        said.len() == 1 && said[0].contains("s-harbour") && said[0].contains(HARBOUR),
        "and the log says once which carry never settled: {said:?}"
    );
}

// A mark may be laid on a disk that is nearly full, by a sweep tried
// each minute for a week: it is written as the scratch is first held
// and again only for a carry ordered after the time it holds.
#[test]
fn a_mark_is_written_once_and_again_only_for_a_carry_ordered_after_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    harbour_left(&places, now);
    let laid = holds(&places, HARBOUR, "skiff", now);
    let first = fs::read(mark(&places, HARBOUR)).unwrap_or_default();
    assert!(
        laid && !first.is_empty(),
        "the first try that holds the scratch lays the mark"
    );
    let again = holds(&places, HARBOUR, "skiff", after(now, 1));
    assert_eq!(
        (again, fs::read(mark(&places, HARBOUR)).ok()),
        (true, Some(first)),
        "a later try holds on and writes nothing"
    );

    ordered_at(&places, ("s-quay", HARBOUR, "skiff"), after(now, 2));
    left(&places, "s-quay", HARBOUR);
    let later = holds(&places, HARBOUR, "skiff", after(now, 3));
    assert_eq!(
        (later, marked_at(&places, HARBOUR)),
        (true, Some(after(now, 3))),
        "a carry ordered after the mark's time has it written again, with the time of \
         that try"
    );
}

// A mark that isn't there, holds nothing or doesn't read is no mark:
// the carry waits its day, as it does where the end that sweeps is
// from before the mark and lays none.
#[test]
fn a_mark_missing_empty_or_unread_hurries_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    let carry = harbour_left(&places, now);
    let node = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
    let hurried = |node: &Settler| node.due(&carry, &State::Arrived, "skiff", now);
    let mark = mark(&places, HARBOUR);
    fs::create_dir_all(mark.parent().expect("a mark has a folder")).expect("the folder is made");
    assert!(!hurried(&node), "with no mark the carry waits its day");
    for (unread, why) in [
        ("", "an empty mark"),
        ("{\"at\":", "a mark cut short"),
        ("{\"at\":\"soon\"}\n", "a mark whose time doesn't read"),
        ("[]\n", "a mark that says no time"),
    ] {
        fs::write(&mark, unread).expect("the mark is written");
        assert!(!hurried(&node), "{why} hurries nothing");
    }
    fs::remove_file(&mark).expect("the mark goes");
    fs::create_dir(&mark).expect("a folder at the mark's name");
    assert!(!hurried(&node), "a folder at its name hurries nothing");
    fs::remove_dir(&mark).expect("the folder goes");
    // A pipe would hold whatever opened it, so the look is made on a
    // thread of its own and waited on only so long.
    let piped = std::process::Command::new("mkfifo").arg(&mark).status();
    assert!(
        piped.is_ok_and(|made| made.success()),
        "a pipe is made at the mark's name"
    );
    let (says, hears) = mpsc::channel();
    let (looks, looked_at) = (Arc::clone(&node), carry.clone());
    std::thread::spawn(move || says.send(looks.due(&looked_at, &State::Arrived, "skiff", now)));
    assert_eq!(
        hears.recv_timeout(PATIENCE).ok(),
        Some(false),
        "a pipe at its name holds no look and hurries nothing"
    );
    fs::remove_file(&mark).expect("the pipe goes");

    fs::write(&mark, json!({"at": now.to_string()}).to_string()).expect("the mark is written");
    assert!(
        hurried(&node),
        "a mark that says a time after the carry's order has it settled now"
    );
}

// Whether a carry waits is read from the node's own lines. Where they
// can't be read the done file may be the only thing its trees can be
// let go by, so the scratch stays, and the log says so once, not at
// each minute's try.
#[test]
fn lines_that_cant_be_read_keep_the_scratch_and_are_said_once() {
    for unread in [ended::CARRIES, ended::SETTLES] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = skiff(dir.path());
        let now = jiff::Timestamp::now();
        harbour_left(&places, now);
        if unread == ended::CARRIES {
            fs::remove_file(places.state.join(unread)).expect("the carries go");
        }
        fs::create_dir(places.state.join(unread)).expect("a folder where the lines are read");
        let before = crate::lines::said().len();
        let held = [0, 1, 2].map(|minutes| holds(&places, HARBOUR, "skiff", after(now, minutes)));
        let said: Vec<String> = crate::lines::said().split_off(before);
        let said: Vec<&String> = (said.iter())
            .filter(|line| line.contains("can't be read"))
            .collect();
        assert_eq!(
            (held, said.len()),
            ([true; 3], 1),
            "with {unread} unread the scratch stays at each try, said once: {said:?}"
        );
        assert!(
            said[0].contains(HARBOUR) && said[0].contains(unread),
            "the line names the hypha and the file: {said:?}"
        );
    }
}

// The marks are a folder with a most: past it a scratch is still held,
// its carry settled at its day, and no mark is laid.
#[test]
fn no_more_marks_are_laid_than_may_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    let carry = harbour_left(&places, now);
    let marks = places.state.join("settles-ended");
    fs::create_dir_all(&marks).expect("the folder is made");
    let stands = json!({"at": now.to_string()}).to_string();
    for other in 0..ended::MARKS_MOST {
        let mark = marks.join(format!("QEST-20261115-{other:06}.jsonl"));
        fs::write(mark, &stands).expect("a mark is laid");
    }
    let before = crate::lines::said().len();
    let held = [0, 1].map(|minutes| holds(&places, HARBOUR, "skiff", after(now, minutes)));
    let said: Vec<String> = crate::lines::said().split_off(before);
    let node = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
    assert_eq!(
        (
            held,
            mark(&places, HARBOUR).exists(),
            node.due(&carry, &State::Arrived, "skiff", now),
            said.len()
        ),
        ([true, true], false, false, 1),
        "held with no mark laid and nothing hurried, the log saying so once: {said:?}"
    );
}

// A scratch taken away by another hand leaves nothing to hold, and the
// mark of its wait goes at the next try.
#[test]
fn a_mark_goes_with_its_hyphas_handover() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = skiff(dir.path());
    let now = jiff::Timestamp::now();
    harbour_left(&places, now);
    let laid = holds(&places, HARBOUR, "skiff", now) && mark(&places, HARBOUR).exists();
    fs::remove_dir_all(places.scratch.join(HARBOUR)).expect("the scratch is taken away");
    let held = holds(&places, HARBOUR, "skiff", after(now, 1));
    assert_eq!(
        (laid, held, mark(&places, HARBOUR).exists()),
        (true, false, false),
        "laid while the done file lay there, and gone with the handover"
    );
}
