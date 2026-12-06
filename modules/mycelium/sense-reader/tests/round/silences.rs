//! What a round gives a node that gave no answer: no shorter a round
//! while it may be starting, by how far apart the reader was told its
//! rounds come, and nothing where that can't be known.

use super::*;

/// What a round falls short by where work's node gave no answer past
/// what a start is given.
const SHORT: Option<&str> = Some("no answer from the realm work");

/// How the stand-in mycelium ends where nothing answers at work's
/// socket, in mycelium's own words of that.
const NONE_AT_WORK: &str = "it ended 1: mycelium: no node answers at /run/work.sock: refused";

/// The line a round says of work's node having given no answer, with
/// `how` between what it didn't do and why.
fn unsaid(how: &str) -> String {
    format!(
        "sense-reader: the work realm's node didn't say what its cells sense{how}: \
         {NONE_AT_WORK}\n"
    )
}

/// What a round says, as a warning, of work's node not having said
/// what its cells sense where it may be starting.
fn starting() -> String {
    format!(
        "<4>sense-reader: the work realm's node didn't say what its cells sense, as one \
         starting doesn't, so the round is no shorter for it while the next comes within \
         300 s of its first silence: {NONE_AT_WORK}\n"
    )
}

/// A machine whose reader is told its rounds come `every` seconds
/// apart, and whose home realm's node answers that it wants nothing.
fn told_every(every: u64) -> Machine {
    let mut machine = Machine::new();
    machine.kept = Some(Kept { every, keeper: 1 });
    machine.wants("home", &[]);
    machine
}

/// Has a round of `machine` read, for home's cells, a program that
/// puts a folder where the count's draft goes: a count kept as the
/// round began can't be kept as it ends.
fn spoiled_as_it_reads(machine: &mut Machine) {
    machine.wants("home", &[TERN]);
    let spoils = machine.at("spoils");
    executable(
        &spoils,
        "#!/bin/sh\ncat > /dev/null\nmkdir \"$(dirname \"$0\")/state/silent.json.new\"\n",
    );
    machine.reads("git.example", vec![spoils], None);
}

/// What a round for home and work at `now` fell short by, and its
/// notes.
fn round_at(machine: &Machine, now: u64) -> (Option<String>, String) {
    let (outcome, notes) = machine.round(&["home", "work"], now);
    (outcome.short(), notes)
}

#[test]
fn a_node_newly_silent_ends_no_round_short_while_the_next_comes_within_five_minutes() {
    let machine = told_every(60);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.unanswered, names(&["work"]));
    assert_eq!(outcome.starting, names(&["work"]));
    assert_eq!(outcome.short(), None, "it may be starting: {notes}");
    assert_eq!(
        notes,
        starting(),
        "and the round says so as a warning, since nothing else of it does"
    );
    let mut last = String::new();
    for (now, ends) in [(1120, None), (1240, None), (1241, SHORT), (1420, SHORT)] {
        let (short, notes) = round_at(&machine, now);
        assert_eq!(
            short.as_deref(),
            ends,
            "at {now}, silent since 1000: {notes}"
        );
        last = notes;
    }
    assert_eq!(
        last,
        unsaid(", and first gave no answer 420 s ago"),
        "past a start's time the silence is said with how long ago it began"
    );
    let (short, notes) = round_at(&machine, 900);
    assert_eq!(
        short, None,
        "a silence stamped ahead of the clock is counted from now, so a clock set back \
         gives it five minutes more and never holds it unsaid for good: {notes}"
    );
    let (short, notes) = round_at(&machine, 1141);
    assert_eq!(short.as_deref(), SHORT, "{notes}");
}

#[test]
fn an_answer_forgets_no_silence_until_the_node_has_answered_long_enough() {
    let machine = told_every(60);
    // Down, up for a round, down again: one start is one silence, so
    // a node that keeps falling over is counted from its first.
    for (now, answers, ends) in [
        (1000, false, None),
        (1060, false, None),
        (1120, true, None),
        (1180, false, None),
        (1240, true, None),
        (1300, false, SHORT),
        (1360, false, SHORT),
        (1420, true, None),
        (1600, true, None),
    ] {
        if answers {
            machine.wants("work", &[]);
        } else {
            let _ = fs::remove_file(machine.at("wants-work"));
        }
        let (short, notes) = round_at(&machine, now);
        assert_eq!(
            short.as_deref(),
            ends,
            "at {now}, first silent at 1000 and answering at times since: {notes}"
        );
        assert_eq!(notes.is_empty(), answers, "at {now}: {notes}");
    }
    fs::remove_file(machine.at("wants-work")).expect("the node stops answering");
    let (short, notes) = round_at(&machine, 1721);
    assert_eq!(
        short, None,
        "last silent at 1360, it has answered a round's wait and five minutes more, so \
         this silence is a new one: {notes}"
    );
    let (short, notes) = round_at(&machine, 90_000);
    assert_eq!(
        short, None,
        "and a silence met before a day no round was made in says nothing of how long \
         the node gave no answer: {notes}"
    );
}

#[test]
fn a_silence_is_given_no_time_where_the_next_round_comes_too_late_to_say_it() {
    let machine = told_every(300);
    assert_eq!(round_at(&machine, 1000).0, None, "the next comes at five");
    let (short, notes) = round_at(&machine, 1300);
    assert_eq!(short.as_deref(), SHORT, "and says it: {notes}");

    let machine = told_every(301);
    let (short, notes) = round_at(&machine, 1000);
    assert_eq!(
        (short.as_deref(), notes),
        (SHORT, unsaid("")),
        "rounds further apart than five minutes say a silent node at the first, as \
         nothing would sooner"
    );
}

#[test]
fn only_a_node_mycelium_says_gave_no_answer_may_be_starting() {
    for gone in [
        "1 mycelium: no node answers at /run/work.sock: no such file",
        "1 mycelium: the node at /run/work.sock didn't answer within 4s",
        // As it says a hang-up at the node's own socket, naming none,
        // and at a worker socket, naming it.
        "1 mycelium: the node hung up before it answered",
        "1 mycelium: the node at /run/work.sock hung up before it answered",
        "1 mycelium: the node at /run/work.sock hung up unanswered: reset",
        "1 mycelium: the node at /run/work.sock hung up before it read the ask whole: reset",
    ] {
        let machine = told_every(60);
        fs::write(machine.at("fails-wants-work"), gone).expect("how work's node fails");
        let (outcome, notes) = machine.round(&["home", "work"], 1000);
        assert_eq!(outcome.starting, names(&["work"]), "{gone}: {notes}");
    }
    for other in [
        "64 mycelium: mycelium takes no such word",
        "1 mycelium: this machine keeps no realm named work",
        // The words of no answer, but not as mycelium opens with them:
        // quoted from something else, or said of something else.
        "1 mycelium: the node refused it: a change is titled the node at CI hung up again",
        "1 mycelium: it was told that no node answers at /run/work.sock",
        "1 mycelium: it was told that the node hung up before it answered",
        "1 mycelium: the node hung upon its own word",
        "1 mycelium: the node at /run/work.sock answered what can't be read",
        "1 no node answers at /run/work.sock: refused",
        // And not on the line the round says, which is its first.
        "1 mycelium: a word of its own first\\nmycelium: no node answers at /run/work.sock",
    ] {
        let machine = told_every(60);
        fs::write(machine.at("fails-wants-work"), other).expect("how mycelium fails");
        let (outcome, notes) = machine.round(&["home", "work"], 1000);
        assert_eq!(
            (outcome.short().as_deref(), outcome.starting),
            (SHORT, names(&[])),
            "{other}: mycelium ending badly for another reason is no node starting: {notes}"
        );
    }
    let machine = told_every(60);
    fs::remove_file(machine.at("mycelium")).expect("mycelium goes");
    let (outcome, notes) = machine.round(&["home", "work"], 1000);
    assert_eq!(
        (outcome.short().as_deref(), outcome.starting),
        (Some("no answer from the realm home, work"), names(&[])),
        "nor is a mycelium that can't be run: {notes}"
    );
    assert!(notes.contains("couldn't be run"), "{notes}");
}

#[test]
fn the_words_of_no_answer_count_only_straight_after_the_socket() {
    for other in [
        // Said of the node at its socket, but further on than where
        // mycelium says a node gave none: of something else.
        "1 mycelium: the node at /run/work.sock refused it: its store hung up again",
        "1 mycelium: the node at /run/work.sock answered that it didn't answer within 4s",
        // A socket is read up to its first space, so one whose path
        // holds a space is read as said of something else.
        "1 mycelium: the node at /run/my node/work.sock hung up unanswered: reset",
    ] {
        let machine = told_every(60);
        fs::write(machine.at("fails-wants-work"), other).expect("how mycelium fails");
        let (outcome, notes) = machine.round(&["home", "work"], 1000);
        assert_eq!(
            (outcome.short().as_deref(), outcome.starting),
            (SHORT, names(&[])),
            "{other}: only mycelium saying straight after the socket that its node gave \
             no answer is a node that may be starting: {notes}"
        );
    }
}

#[test]
fn a_mycelium_stopped_at_its_time_is_no_node_starting_whatever_it_said() {
    let mut machine = told_every(60);
    let said = "mycelium: no node answers at /run/work.sock: refused";
    fs::write(machine.at("fails-wants-work"), format!("1 {said}")).expect("what it says");
    fs::write(machine.at("hangs-wants-work"), "").expect("and then it never ends");
    // Three seconds, since the stand-in must have said its words
    // before its time is up, and a loaded machine starts a shell
    // late. Only the mycelium that never ends is asked in this round,
    // so nothing else waits them out.
    machine.asking = Duration::from_secs(3);

    let (outcome, notes) = machine.round(&["work"], 1000);

    assert_eq!(
        (outcome.short().as_deref(), outcome.starting),
        (SHORT, names(&[])),
        "a mycelium that had to be stopped says nothing of its node, so the silence is \
         given no time: {notes}"
    );
    assert_eq!(
        notes,
        format!(
            "sense-reader: the work realm's node didn't say what its cells sense: it was \
             stopped at its time: {said}\n"
        ),
        "and the round says it was stopped, with what it had said"
    );
    assert!(
        !machine.at("state/silent.json").exists(),
        "nor is it counted as a silence for a later round to read"
    );
}

#[test]
fn a_node_that_doesnt_take_what_was_found_ends_the_round_short_whatever_mycelium_says() {
    for gone in [
        "mycelium: no node answers at /run/home.sock: refused",
        "mycelium: the node at /run/home.sock didn't answer within 30s",
        "mycelium: the node at /run/home.sock hung up unanswered: reset",
    ] {
        let mut machine = told_every(60);
        machine.wants("home", &[TERN]);
        let git = machine.program(
            "git",
            &[holds("changes/git.example/jsama/tern/12", &json!({}))],
            0,
        );
        machine.reads("git.example", vec![git], None);
        fs::write(machine.at("fails-found-home"), format!("1 {gone}")).expect("its node goes");

        let (outcome, notes) = machine.round(&["home"], 1000);

        let short = outcome.short();
        assert_eq!(
            (outcome.untaken, outcome.starting),
            (names(&["home"]), names(&[])),
            "{gone}: {notes}"
        );
        assert_eq!(
            (short.as_deref(), notes),
            (
                Some("not all taken by the realm home"),
                format!(
                    "sense-reader: the home realm's node didn't take all that was found: it \
                     ended 1: {gone}\n"
                )
            ),
            "{gone}: its host is marked read, so what it didn't take isn't handed it again \
             until that host is next due, and the round that lost it says so by its end"
        );
        assert!(
            !machine.at("state/silent.json").exists(),
            "{gone}: and no silence is kept of it, which only an ask every round could \
             meet again"
        );
    }
}

#[test]
fn a_round_that_ran_long_lets_no_silence_go_by_its_own_length() {
    let mut machine = told_every(60);
    machine.ran = Duration::from_secs(361);
    let (short, notes) = round_at(&machine, 1000);
    assert_eq!(short, None, "newly silent, it may be starting: {notes}");
    assert_eq!(
        machine.text("state/silent.json"),
        r#"{"work":[1000,1361]}"#,
        "the silence is held as met until the round's end, which the next round's wait \
         is counted from"
    );

    // The timer waits from a round's end, so the next starts its
    // wait after the six minutes this one ran.
    let (short, notes) = round_at(&machine, 1421);

    assert_eq!(
        (short.as_deref(), notes),
        (SHORT, unsaid(", and first gave no answer 421 s ago")),
        "a round longer than a start's time is no answer of the node's, so the silence \
         is the same one still and past a start's time"
    );
}

#[test]
fn a_silence_that_cant_be_held_to_the_rounds_end_is_given_no_time_after_all() {
    let mut machine = told_every(60);
    machine.ran = Duration::from_secs(1);
    spoiled_as_it_reads(&mut machine);

    let (short, notes) = round_at(&machine, 1000);

    assert_eq!(
        short.as_deref(),
        SHORT,
        "a silence the next round may let go by how long this one ran is given no time, \
         as one that couldn't be kept at all: {notes}"
    );
    assert!(
        notes.contains(
            "silent.json couldn't be kept as the round ended, so no node's silence is taken \
             as a start after all"
        ),
        "and the round says why: {notes}"
    );
}

#[test]
fn a_count_kept_anew_that_cant_be_held_to_the_rounds_end_takes_back_no_start() {
    let mut machine = told_every(60);
    machine.ran = Duration::from_secs(1);
    fs::write(machine.at("state/silent.json"), "{\"work\": ").expect("half a file");
    spoiled_as_it_reads(&mut machine);

    let (short, notes) = round_at(&machine, 1000);

    assert_eq!(
        short.as_deref(),
        SHORT,
        "a count that can't be read gives no silence any time: {notes}"
    );
    assert!(
        notes.contains("silent.json couldn't be read, so no node's silence is taken as a start")
            && notes.contains(
                "silent.json couldn't be kept as the round ended, so no node's silence is \
                 taken as a start: "
            ),
        "the round says both that it couldn't read the count and that it couldn't hold \
         the one it kept anew to its end: {notes}"
    );
    assert!(
        !notes.contains("after all"),
        "and takes back no start, having given none: {notes}"
    );
}

#[test]
fn each_silence_is_judged_by_its_own_age() {
    let mut machine = Machine::new();
    machine.kept = Some(Kept {
        every: 60,
        keeper: 1,
    });
    machine.wants("away", &[]);
    for now in [1000, 1120, 1240] {
        machine.round(&["away", "work"], now);
    }
    fs::remove_file(machine.at("wants-away")).expect("the other node stops answering too");

    let (outcome, notes) = machine.round(&["away", "work"], 1300);

    assert_eq!(outcome.answered, names(&[]));
    assert_eq!(
        (outcome.short().as_deref(), outcome.starting),
        (SHORT, names(&["away"])),
        "one newly silent beside one long silent excuses only itself: {notes}"
    );
}

#[test]
fn a_silence_that_cant_be_read_is_given_no_time_and_is_counted_from_then() {
    let machine = told_every(60);
    fs::write(machine.at("state/silent.json"), "{\"work\": ").expect("half a file");

    let (short, notes) = round_at(&machine, 1000);

    assert_eq!(
        short.as_deref(),
        SHORT,
        "when its silence began can't be told, so it is taken as a node that is down: \
         {notes}"
    );
    assert!(
        notes.contains("silent.json couldn't be read, so no node's silence is taken as a start")
            && !notes.contains("couldn't be kept")
            && notes.ends_with(&unsaid("")),
        "why is said, and the silence as a reader that gives none any time says it: {notes}"
    );
    let (short, notes) = round_at(&machine, 1060);
    assert_eq!(
        (short, notes),
        (None, starting()),
        "the round kept the count anew, so the next reads it"
    );
    for (now, ends) in [(1240, None), (1241, SHORT)] {
        let (short, notes) = round_at(&machine, now);
        assert_eq!(
            short.as_deref(),
            ends,
            "at {now}: and counts from the round that couldn't read it, at 1000: {notes}"
        );
    }
}

#[test]
fn a_count_kept_anew_is_held_to_its_rounds_end_as_any_other_is() {
    let mut machine = told_every(60);
    machine.ran = Duration::from_secs(361);
    fs::write(machine.at("state/silent.json"), "{\"work\": ").expect("half a file");

    let (short, notes) = round_at(&machine, 1000);

    assert_eq!(
        short.as_deref(),
        SHORT,
        "a count that can't be read gives no silence any time: {notes}"
    );
    assert_eq!(
        machine.text("state/silent.json"),
        r#"{"work":[1000,1361]}"#,
        "but the round kept it anew, so it is held as met until the round's end, which \
         the next round's wait is counted from"
    );

    let (short, notes) = round_at(&machine, 1421);

    assert_eq!(
        (short.as_deref(), notes),
        (SHORT, unsaid(", and first gave no answer 421 s ago")),
        "so a round that ran six minutes lets go of no silence it counted anew, and the \
         next round doesn't take the same silence for a new one"
    );
}

#[test]
fn a_count_that_cant_be_read_is_put_right_though_every_node_answers() {
    let machine = told_every(60);
    machine.wants("work", &[]);
    fs::write(machine.at("state/silent.json"), "{\"work\": ").expect("half a file");

    let (_, notes) = round_at(&machine, 1000);

    assert!(notes.contains("silent.json couldn't be read"), "{notes}");
    assert!(
        !machine.at("state/silent.json").exists(),
        "with no silence to keep, what couldn't be read is taken away"
    );
    let (_, notes) = round_at(&machine, 1060);
    assert_eq!(notes, "", "so it is said once and not at every round");
}

#[test]
fn a_silence_that_cant_be_kept_is_given_no_time() {
    let mut machine = told_every(60);
    // The round runs a second, so its end would hold a count had
    // its start handed it one, and would say so where it couldn't.
    machine.ran = Duration::from_secs(1);
    fs::create_dir(machine.at("state/silent.json.new")).expect("a folder where the draft goes");

    for now in [1000, 1060] {
        let (short, notes) = round_at(&machine, now);
        assert_eq!(
            short.as_deref(),
            SHORT,
            "at {now}: a reader that can't keep when a silence began would count every \
             round as its first, and so hide a node down for good: {notes}"
        );
        assert!(
            notes
                .contains("silent.json couldn't be kept, so no node's silence is taken as a start")
                && !notes.contains("couldn't be read")
                && notes.ends_with(&unsaid("")),
            "at {now}: {notes}"
        );
        assert!(
            !notes.contains("as the round ended"),
            "at {now}: and the round's end is handed no count to hold, so it says \
             nothing of one: {notes}"
        );
    }
}

#[test]
fn a_realm_no_longer_asked_leaves_no_silence_behind() {
    let machine = told_every(60);
    round_at(&machine, 1000);
    assert!(
        machine.at("state/silent.json").exists(),
        "work's silence is kept while its realm is asked"
    );

    machine.round(&["home"], 1060);

    assert!(
        !machine.at("state/silent.json").exists(),
        "and goes with the realm"
    );
}
