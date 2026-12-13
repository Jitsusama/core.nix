//! A build goes onward only where its take asked: what a take that
//! says so of every room lays beside the link, and what a proof does
//! by it. What a take that names its rooms does is in `bound.rs`.

use super::super::proving::beside;
use super::*;

/// The take of the build of mycelium at `path` that asks for it to go
/// onward to every room, read as it crosses a socket or a link.
fn onward(path: &Path) -> Take {
    let said = json!({"kind": "mycelium", "path": path, "onward": true, "to_all": true});
    serde_json::from_value(said).expect("a take reads")
}

/// Lays beside `tern`'s link what a take that asked onward to every
/// room of the build at `path` leaves there: the link an older build
/// reads, naming the build, and the take as it was said.
fn word_of(tern: &Stood, path: &Path) {
    link_of(tern, path);
    let word = serde_json::to_vec(&onward(path)).expect("a take writes");
    std::fs::write(tern.given.links.join("mycelium.onward-to"), word).expect("the word is laid");
}

/// Lays beside `tern`'s link what a node from before a take named its
/// rooms leaves there for one that asked onward of the build at
/// `path`: the link alone.
fn link_of(tern: &Stood, path: &Path) {
    std::os::unix::fs::symlink(path, tern.given.links.join("mycelium.onward"))
        .expect("the word is laid");
}

/// What a node's log says of a build it proved whose take asked for
/// no passing.
fn unasked(path: &Path) -> String {
    format!(
        "take passed on no further: mycelium at {}, which this node proved: its take asked \
         for no passing, and a build goes onward only where its take asks",
        path.display()
    )
}

/// What a node's log says of a build it proved beside a word that
/// stood as `what`: a link to another build, or no link.
fn stray(tern: &Stood, path: &Path, what: &str) -> String {
    format!(
        "take passed on no further: mycelium at {}, which this node proved: {} stood as \
         {what}, so its take is read as asking for no passing; one that did ask was heard \
         by a node from before the word named its build, and each machine is then asked by name",
        path.display(),
        tern.given.links.join("mycelium.onward").display()
    )
}

// KP0L6A ae8eebc8, 6 December 2026: a proof passed its build on
// whoever asked its take and whatever they meant by it, and then no
// proof did, since a take had no word to ask a passing with. The word
// is `onward`, kept beside the link across the restart the take ends
// in: a proof tells its node only of a take that said it, and tells it
// the take as it was said, so each room asked is asked the same.
#[tokio::test]
async fn a_build_proved_goes_onward_where_its_take_asked_and_no_mark_holds_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    // What its take laid beside the link as it asked for the passing.
    word_of(&tern, &path);
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    assert_eq!(
        told(&tern.given).await,
        Some(onward(&path)),
        "its node is told of the proof, and of a take that goes onward"
    );
    assert_eq!(
        said_of_passing(),
        Vec::<String>::new(),
        "and its log says of no hold"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the word is let go with the trial it was said of"
    );

    // A room's own no stands over the word: the mark holds a build
    // whatever its take asked.
    let (tern, _, path) = restarted_on("kkk-mycelium");
    word_of(&tern, &path);
    let mark = tern.given.links.join("mycelium.alone");
    std::fs::write(&mark, "").expect("the mark is laid");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands all the same");
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {}, which this node proved: {} stands, \
             and holds the build to this machine",
            path.display(),
            mark.display()
        )],
        "and its log gives the mark as why"
    );
}

#[tokio::test]
async fn a_take_says_beside_the_link_that_it_goes_onward_only_where_it_asked() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &onward(&path)).await;
    assert_eq!(
        said.expect("it is taken")["ended"],
        "restarting",
        "the word decides nothing of whether the build is taken"
    );
    assert_eq!(
        std::fs::read_link(tern.links().join("mycelium.onward")).ok(),
        Some(path),
        "what it asked is kept beside the link, naming the build it asked it of, for the \
         node that starts as that build"
    );

    // A take says so only for itself: what an earlier one left there
    // is taken away by one that asks for no passing.
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    word_of(&tern, &before);
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "a take that asks for no passing leaves no word of one"
    );
}

// Our council 000133, F8, 7 December 2026: each half of the word's way
// was shown, the take laying it and the proof reading it, and nothing
// showed one take carry it from the one to the other.
#[tokio::test]
async fn a_take_that_asked_onward_is_told_to_its_node_once_its_build_proves() {
    let mut tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);
    let said = here(&tern.given, &onward(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");

    // The node that starts as the build taken.
    tern.given.runs = path.join("bin/mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    assert_eq!(
        told(&tern.given).await,
        Some(onward(&path)),
        "its node is told of the take as it was asked"
    );
}

// Our council 000131, F1, 7 December 2026: the word was an empty
// file, so it named no build. A node of a build older than the word
// neither lays it nor takes it away: one asked onward onto such a
// build left the word standing, and the next build taken there, by a
// take that asked for no passing, read it as its own and went onward
// to every room. The word names the build it was said of, and counts
// for no other.
#[tokio::test]
async fn a_word_said_of_another_build_sends_this_one_no_further() {
    // What an older node leaves standing through a take of its own:
    // the word of the build it ran before, and one that names nothing.
    for named in [true, false] {
        let (tern, before, path) = restarted_on("jjj-mycelium");
        let said_before = said_of_passing().len();
        if named {
            link_of(&tern, &before);
        } else {
            std::fs::write(tern.given.links.join("mycelium.onward"), "").expect("a file");
        }
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
        assert_eq!(taken.ended, "took", "the build stands");
        assert_eq!(
            told(&tern.given).await,
            None,
            "its node is told nothing of a build nobody asked onward (named: {named})"
        );
        // Our council 000133, F1: the log said its take asked for no
        // passing, which the word left by a node that wrote it as an
        // empty file makes untrue. It says what it read instead. And
        // our council 000136, F1: it said the word `stands`, of one
        // the proof had taken away by then, and not what it was.
        let what = if named {
            format!("a link to {}, which isn't it", before.display())
        } else {
            "no link, naming no build".to_owned()
        };
        assert_eq!(
            said_of_passing()[said_before..],
            [stray(&tern, &path, &what)],
            "and its log says once what stood there (named: {named})"
        );
        assert!(
            !beside(&tern, "mycelium.onward"),
            "which goes with the trial all the same"
        );
    }

    // A take that asked for no passing leaves nothing there, and is
    // said as that.
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(said_of_passing().last(), Some(&unasked(&path)));
}

// Our council 000136, F13, 7 December 2026: nothing held the room's
// own hold to be the reason said beside a stray word, where the first
// mark must win whatever else stands.
#[tokio::test]
async fn a_machines_hold_is_the_reason_said_beside_a_stray_word() {
    let (tern, before, path) = restarted_on("jjj-mycelium");
    word_of(&tern, &before);
    let mark = tern.given.links.join("mycelium.alone");
    std::fs::write(&mark, "").expect("the mark is laid");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert_eq!(
        said_of_passing(),
        [format!(
            "take passed on no further: mycelium at {}, which this node proved: {} stands, \
             and holds the build to this machine",
            path.display(),
            mark.display()
        )],
        "and its log gives the mark as why, once"
    );
}

// The same council, F10: PROTOCOL.md says a take onward of the build
// a node runs already is answered `took` and passes nothing, and a
// log line sends its reader to rely on that, with no test of it. The
// tempting mend, a re-ask that tells the node, would pass a build on
// the say of a take that proved nothing.
#[tokio::test]
async fn a_take_onward_of_the_build_a_node_runs_passes_nothing() {
    let mut tern = stood();
    let path = tern.build("jjj-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");

    let said = here(&tern.given, &onward(&path))
        .await
        .expect("it is answered");
    assert_eq!(said["ended"], "took");
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert!(!beside(&tern, "mycelium.onward"), "and no word is laid");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0, "and none restarts");
}

// Our council 000131, F19: the word was seen let go only where the
// proof passed. A trial that fails takes it too, and tells its node
// nothing, so a build pointed back from goes to no room.
#[tokio::test]
async fn a_trial_that_fails_takes_its_word_with_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    word_of(&tern, &path);
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let failed = async { Err("no answer".to_owned()) };
    let taken = started::settle(&tern.given, &was, failed).await;
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(told(&tern.given).await, None, "its node is told nothing");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "and the word goes with the trial it was said of"
    );
}

// Our council 000133, F9: and so does one a second start ends, which
// points back before any health is asked.
#[test]
fn a_trial_started_twice_takes_its_word_with_it() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    word_of(&tern, &path);
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "its first start proves it"
    );
    assert!(
        matches!(started::started(&tern.given), Started::PointedBack(_)),
        "its second points back"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "and the word goes with the trial it was said of"
    );
}

// The same finding: a build on trial keeps the word its own take said.
// A room beside that passes the same build on, saying onward, is
// answered that it is on trial and adds nothing, so a sibling can't
// turn a take of the one machine into a passing.
#[tokio::test]
async fn a_build_on_trial_gains_no_word_from_a_take_passed_on_after() {
    let tern = stood();
    let path = tern.build("ggg-mycelium", true);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("asked of the one machine, it is taken");
    let said = passed_here(&tern.given, &onward(&path))
        .await
        .expect("it is answered, and not refused");
    assert_eq!(said["ended"], "on trial");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the trial stands as its own take asked it"
    );
}

// Our council 000133, F3 and F18: the word outlived two trials. What
// starts the node points back from a build started twice and takes
// away only what says a take waits, so the word went on naming the
// build that failed, for a node from before the word to leave under a
// later take of that build.
#[test]
fn the_word_of_a_build_its_unit_pointed_back_from_goes_with_it() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let trial = tern.build("rrr-mycelium", true);
    std::os::unix::fs::symlink(&trial, tern.links().join("mycelium.pointed-back"))
        .expect("what its unit left");
    word_of(&tern, &trial);
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the word goes with the trial it was said of"
    );
}

// And a take refused because its record couldn't be written had laid
// the word already, and left it.
#[test]
fn a_take_whose_record_cant_be_written_leaves_no_word_of_it() {
    let tern = stood();
    let path = tern.build("bbb-mycelium", true);
    // A folder that holds something: no link can be moved over it.
    let was = tern.links().join("mycelium.was");
    std::fs::create_dir_all(was.join("kept")).expect("a folder in the record's place");

    pointed::point(&tern.given.links, &path, None, (true, &Onward::All))
        .expect_err("its record can't be written");
    assert!(
        !beside(&tern, "mycelium.onward"),
        "no word is left of a take that wasn't made"
    );
    assert_eq!(tern.linked(), None, "and its link is pointed at nothing");
    // Our council 000136, F2: what else it had laid stood on, since
    // what couldn't be removed first ended the clearing.
    // Our council 000150, F12: the name the word is written as first
    // was looked for here too, and is moved into place before the
    // record is tried, so nothing here could find it left. It has a
    // test of its own, below.
    for left in ["mycelium.linked", ".mycelium.new", "mycelium.onward-to"] {
        assert!(!beside(&tern, left), "nor {left}");
    }
}

// Our council 000150, F12, 7 December 2026: and what a write that
// ended early left under the name a word is written as first is
// taken away by a pointing that fails, which nothing held.
#[test]
fn a_pointing_that_fails_takes_away_what_was_left_where_a_word_is_written_first() {
    let tern = stood();
    let path = tern.build("bbb-mycelium", true);
    let was = tern.links().join("mycelium.was");
    std::fs::create_dir_all(was.join("kept")).expect("a folder in the record's place");
    let first = ".mycelium.onward-to.new";
    std::fs::write(tern.links().join(first), "half a word").expect("half a word is left");

    // A take of the one machine keeps no word, so nothing moves what
    // was left into the word's place before the record is tried.
    pointed::point(&tern.given.links, &path, None, (true, &Onward::No))
        .expect_err("its record can't be written");
    assert!(
        !beside(&tern, first) && !beside(&tern, "mycelium.onward-to"),
        "nothing is left that a later write would find in its way"
    );
}

// Core's council 000138, F19, 7 December 2026, on the script that
// starts a node: a word left with no build on trial was looked at by
// nothing. A node from before the word leaves one under a take, and a
// hand going back leaves one, for a later take of the build it names
// to be read as asking a passing it never asked.
#[test]
fn a_word_left_with_no_build_on_trial_goes_as_the_node_starts() {
    let tern = stood();
    let ran = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&ran, tern.links().join(pointed::LINK)).expect("its link");
    let named = tern.build("rrr-mycelium", true);
    word_of(&tern, &named);
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the word is nobody's, and goes"
    );
    // Our council 000139, F2: it went in silence, where what starts
    // the node says each word it takes away, and what it named is all
    // that tells who laid it.
    let word = tern.links().join("mycelium.onward");
    let swept = |what: &str| {
        format!(
            "mycelium: {}, left with no build on trial and naming {what}, is taken away",
            word.display()
        )
    };
    let said = crate::lines::said;
    assert!(
        said().contains(&swept(&named.display().to_string())),
        "the log says what went, and the build it named: {:?}",
        said()
    );
    std::fs::write(&word, "").expect("a file in the word's place");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        !beside(&tern, "mycelium.onward") && said().contains(&swept("no build")),
        "one that is no link goes as one naming no build: {:?}",
        said()
    );
    let lines = said().len();
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert_eq!(said().len(), lines, "and a start with no word says nothing");

    // Our council 000136, F3: one that can't be taken away is said,
    // where the node went on in silence. Our council 000139, F13: and
    // it didn't say what follows, that every take here then fails,
    // each clearing the word before it lays its own.
    std::fs::create_dir_all(word.join("kept")).expect("a folder in the word's place");
    assert_eq!(started::started(&tern.given), Started::Standing);
    let stands = format!(
        "mycelium: {} isn't taken away, though no build is on trial for it to be said of; \
         it counts only for a build on trial that it names, and no build of mycelium is \
         taken here until a hand takes it away, since each take clears it first: ",
        word.display()
    );
    assert!(
        said().iter().any(|line| line.starts_with(&stands)),
        "the log says the word stands, and what that holds: {:?}",
        said()
    );
    pointed::point(&tern.given.links, &named, None, (false, &Onward::No))
        .expect_err("as a take's pointing shows");
}

// Our council 000139, F14: the sweep went by any failure to read the
// record of a trial, so a record that stands and can't be read, which
// may be a live trial's, lost its word. Only one that isn't there
// says no build is on trial.
#[test]
fn a_word_stays_where_a_trials_record_stands_and_cant_be_read() {
    let tern = stood();
    let ran = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&ran, tern.links().join(pointed::LINK)).expect("its link");
    word_of(&tern, &tern.build("rrr-mycelium", true));
    std::fs::write(tern.links().join("mycelium.was"), "").expect("a record that is no link");
    assert_eq!(started::started(&tern.given), Started::Standing);
    assert!(
        beside(&tern, "mycelium.onward"),
        "the word is left for whoever reads the record"
    );
}

// Our council 000139, F1: a start that says a pointed-back mark took
// the word away with it, so a mark an earlier start left standing
// cost the next take its word. The mark no longer takes it, which
// nothing held: the trial's word is read by the start that says the
// mark, and stands until the proof.
#[test]
fn a_live_trials_word_outlasts_a_pointed_back_mark_left_standing() {
    let mut tern = stood();
    let before = tern.build("iii-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let other = tern.build("ooo-mycelium", true);
    std::os::unix::fs::symlink(&other, tern.links().join("mycelium.pointed-back"))
        .expect("a mark an earlier start left");
    let path = tern.build("jjj-mycelium", true);
    pointed::point(&tern.given.links, &path, None, (false, &Onward::All))
        .expect("its link is pointed");
    tern.given.runs = path.join("bin/mycelium");

    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    assert!(
        was.onward == Onward::All && beside(&tern, "mycelium.onward"),
        "the take's word is read and stands: {was:?}"
    );
    assert!(
        !beside(&tern, "mycelium.pointed-back"),
        "and the mark is said and let go"
    );
}
