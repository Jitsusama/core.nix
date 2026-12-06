//! What a round gives a node that gave no answer: no shorter a round
//! while it may be starting, by how far apart the reader was told its
//! rounds come, and nothing where that can't be known.

use super::*;

/// What a round falls short by where work's node gave no answer past
/// what a start is given.
const SHORT: Option<&str> = Some("no answer from the realm work");

/// The line a round says of work's node having given no answer, with
/// `how` between what it didn't do and why.
fn unsaid(how: &str) -> String {
    format!(
        "sense-reader: the work realm's node didn't say what its cells sense{how}: it ended \
         1: no node answers\n"
    )
}

/// What a round says, as a warning, of the `realm` realm's node not
/// having done `did` where it may be starting, ending `why`.
fn starting(realm: &str, did: &str, why: &str) -> String {
    format!(
        "<4>sense-reader: the {realm} realm's node didn't {did}, as one starting doesn't, so \
         the round is no shorter for it while the next comes within 300 s of its first \
         silence: {why}\n"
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
        starting(
            "work",
            "say what its cells sense",
            "it ended 1: no node answers"
        ),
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
        "1 the node at /run/work.sock didn't answer within 4s",
        "1 the node at /run/work.sock hung up unanswered: reset",
    ] {
        let machine = told_every(60);
        fs::write(machine.at("fails-wants-work"), gone).expect("how work's node fails");
        let (outcome, notes) = machine.round(&["home", "work"], 1000);
        assert_eq!(outcome.starting, names(&["work"]), "{gone}: {notes}");
    }
    for other in [
        "64 mycelium takes no such word",
        "1 this machine keeps no realm named work",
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
fn a_node_gone_as_it_is_handed_what_was_found_is_read_as_newly_silent() {
    let mut machine = told_every(60);
    machine.wants("home", &[TERN]);
    let git = machine.program(
        "git",
        &[holds("changes/git.example/jsama/tern/12", &json!({}))],
        0,
    );
    machine.reads("git.example", vec![git], None);
    let gone = "no node answers at /run/home.sock";
    fs::write(machine.at("fails-found-home"), format!("1 {gone}")).expect("home's node goes");

    let (outcome, notes) = machine.round(&["home"], 1000);

    assert_eq!(outcome.untaken, names(&["home"]));
    assert_eq!(outcome.starting, names(&["home"]));
    assert_eq!(
        (outcome.short(), notes),
        (
            None,
            starting(
                "home",
                "take all that was found",
                &format!("it ended 1: {gone}")
            )
        ),
        "a node taken while the hosts were read ends the round no shorter than one taken \
         before it"
    );
    let (outcome, notes) = machine.round(&["home"], 1300);
    assert_eq!(
        outcome.short().as_deref(),
        Some("not all taken by the realm home"),
        "and past a start's time it does: {notes}"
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
        (
            None,
            starting(
                "work",
                "say what its cells sense",
                "it ended 1: no node answers"
            )
        ),
        "the round kept the count anew, so the next reads it and counts from that round"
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
    let machine = told_every(60);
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
