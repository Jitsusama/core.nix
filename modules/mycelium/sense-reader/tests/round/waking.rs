//! What a round gives a host read none of by programs that each said
//! what they ask isn't answering: no shorter a round while its daemon
//! may be starting, and nothing where a program ended any other way.

use super::*;

/// The host the wanted change is of.
const HOST: &str = "git.example";

/// A machine whose reader says nothing of itself and is told its
/// rounds come a minute apart, whose home realm's cells want a
/// change, and whose one program for its host ends `ends`.
fn away(ends: i32) -> Machine {
    let mut machine = Machine::new();
    machine.apart = Some(60);
    machine.wants("home", &[TERN]);
    let program = machine.program("asks", &[], ends);
    machine.reads(HOST, vec![program], None);
    machine
}

/// The warning a round says of the change's host, first met so
/// `lasted` seconds before.
fn waking(lasted: u64) -> String {
    format!(
        "<4>sense-reader: nothing was read of {HOST}, which 1 wanted units are of, by programs \
         that each ended saying what they ask isn't answering, as one whose daemon is starting \
         does, so the round is no shorter for it while its next read comes within 300 s of the \
         first such, {lasted} s ago\n"
    )
}

#[test]
fn a_host_whose_daemon_may_be_starting_ends_no_round_short_for_five_minutes() {
    for ends in [69, 75] {
        let machine = away(ends);

        let (outcome, notes) = machine.round(&["home"], 1000);

        assert_eq!(outcome.waking, names(&[HOST]), "ended {ends}: {notes}");
        assert_eq!(outcome.unread, names(&[]), "ended {ends}");
        assert_eq!(outcome.short(), None, "ended {ends}: {notes}");
        // Which program ended so is said each round, so a daemon that
        // never comes up reads as such before it fails for good.
        let program = machine.at("asks");
        let ended = format!(
            "sense-reader: {} read nothing of {HOST}: it ended {ends}\n",
            program.display()
        );
        assert_eq!(notes, format!("{ended}{}", waking(0)));
        for (now, short) in [
            (1060, None),
            (1240, None),
            (1300, Some("nothing read of git.example")),
        ] {
            let (outcome, notes) = machine.round(&["home"], now);
            assert_eq!(outcome.short().as_deref(), short, "at {now}: {notes}");
        }
        assert_eq!(
            machine.round(&["home"], 1360).0.short().as_deref(),
            Some("nothing read of git.example"),
            "and it stays said until some of it is read"
        );
    }
}

#[test]
fn a_host_read_again_is_given_the_same_time_at_its_next_outage() {
    let machine = away(75);
    for now in [1000, 1060] {
        assert_eq!(machine.round(&["home"], now).0.short(), None, "at {now}");
    }

    fs::write(machine.at("asks.ends"), "0").expect("its daemon answers");
    let (outcome, notes) = machine.round(&["home"], 1120);
    assert_eq!(outcome.read, names(&[HOST]), "{notes}");
    assert!(
        !machine.at("state/away.json").exists(),
        "the first round that reads some of it lets its count go"
    );

    fs::write(machine.at("asks.ends"), "69").expect("its daemon is taken new again");
    let (outcome, notes) = machine.round(&["home"], 1180);
    assert_eq!(outcome.waking, names(&[HOST]), "{notes}");
    assert!(
        notes.ends_with(&waking(0)),
        "counted from this round: {notes}"
    );
}

#[test]
fn a_host_is_given_no_time_where_a_program_ended_another_way_or_the_reader_wasnt_told() {
    // Usage, configuration and a plain failure say nothing of a daemon
    // that may answer a moment on.
    for ends in [2, 64, 78] {
        let machine = away(ends);
        let (outcome, notes) = machine.round(&["home"], 1000);
        assert_eq!(outcome.unread, names(&[HOST]), "ended {ends}: {notes}");
        assert_eq!(
            outcome.short().as_deref(),
            Some("nothing read of git.example")
        );
    }

    // One of two that ended so beside one that ended otherwise.
    let mut machine = away(75);
    let other = machine.program("other", &[], 2);
    machine.reads(HOST, vec![machine.at("asks"), other], None);
    let (outcome, notes) = machine.round(&["home"], 1000);
    assert_eq!(outcome.unread, names(&[HOST]), "{notes}");

    // A reader told nothing of how far apart its rounds come.
    let mut machine = away(75);
    machine.apart = None;
    let (outcome, notes) = machine.round(&["home"], 1000);
    assert_eq!(outcome.unread, names(&[HOST]), "{notes}");

    // One whose count can't be kept.
    let machine = away(75);
    fs::create_dir(machine.at("state/away.json")).expect("a folder in the count's place");
    let (outcome, notes) = machine.round(&["home"], 1000);
    assert_eq!(outcome.unread, names(&[HOST]), "{notes}");
    assert!(
        notes.contains("the hosts' count couldn't be"),
        "and the round says so: {notes}"
    );
}

#[test]
fn a_reader_that_says_nothing_of_itself_gives_a_starting_node_time_once_told_its_wait() {
    let mut machine = Machine::new();
    machine.apart = Some(60);
    machine.wants("home", &[]);

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.starting, names(&["work"]), "{notes}");
    assert_eq!(outcome.short(), None, "{notes}");
    assert_eq!(
        sayings(&machine),
        Vec::<String>::new(),
        "and it still says nothing of itself"
    );
}

#[test]
fn a_node_that_closed_its_socket_as_it_was_asked_is_one_that_gave_no_answer() {
    let mut machine = Machine::new();
    machine.apart = Some(60);
    machine.wants("home", &[]);
    fs::write(
        machine.at("fails-wants-work"),
        "1 mycelium: Connection reset by peer (os error 104)",
    )
    .expect("how mycelium ends as a node stops under it");

    let (outcome, notes) = machine.round(&["home", "work"], 1000);

    assert_eq!(outcome.starting, names(&["work"]), "{notes}");
    assert_eq!(outcome.short(), None, "{notes}");
}
