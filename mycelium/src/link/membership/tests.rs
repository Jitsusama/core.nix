use jiff::{SignedDuration, Timestamp};

use super::*;

// Council 000169, 7 December 2026: nothing held what a way's pin
// keeps of the membership it marks. It says a way pinned the key
// and is otherwise that membership: its hello, whom it admits,
// that a key proved the far end, and whether it is withdrawn.
#[test]
fn a_key_a_way_pinned_is_its_membership_in_all_but_what_pinned_it() {
    let proven = Proven {
        by: realm("work", "skiff"),
        far: "kestrel".to_owned(),
    };
    let marked = FromAWay(proven.clone());
    assert_eq!(proven.pinned(), Pinned::ByAHand, "a key is a hand's unsaid");
    assert_eq!(
        marked.pinned(),
        Pinned::FromAWay,
        "and a way's where marked"
    );
    assert_eq!(marked.hello(), proven.hello(), "it says the same hello");
    assert!(marked.proves(), "a key proved its far end all the same");
    for far in ["kestrel", "tern"] {
        let hello = realm("work", far).hello();
        assert_eq!(
            marked.admit(&hello),
            proven.admit(&hello),
            "{far}: it admits whom its membership does"
        );
    }
    assert_eq!(
        marked.withdrawn(),
        proven.withdrawn(),
        "and is withdrawn as it is"
    );
    // Council 000172 (F4, F9): neither of those can be withdrawn,
    // so one that can is asked too.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = Timestamp::now();
    let holds = || HeldOff(dir.path().to_owned());
    let held = || Holding::new(realm("work", "skiff"), holds());
    let (plain, marked) = (held(), FromAWay(held()));
    let kestrel = realm("work", "kestrel").hello();
    assert_eq!(
        (plain.admit(&kestrel), marked.admit(&kestrel)),
        (Ok(()), Ok(())),
        "each admits kestrel while nothing holds it off"
    );
    holds()
        .hold("kestrel", 10, now)
        .expect("kestrel is held off");
    assert!(plain.withdrawn().is_some(), "a hold withdraws its link");
    assert_eq!(
        marked.withdrawn(),
        plain.withdrawn(),
        "and a way's pin over it is withdrawn as it is"
    );
    assert!(
        !FromAWay(realm("work", "skiff")).proves(),
        "it proves nothing its membership doesn't"
    );
}

// Council 000169 (F4, F9, F15, F23): the mark lasted in one order
// of wrapping alone, the one the program happens to build. What
// proves a far end by its key says what pinned that key as the
// membership beneath it does, so a way's pin shows through.
#[test]
fn a_ways_pin_shows_whichever_way_round_it_is_wrapped() {
    let beneath = Proven {
        by: FromAWay(realm("work", "skiff")),
        far: "kestrel".to_owned(),
    };
    assert_eq!(beneath.pinned(), Pinned::FromAWay, "beneath what proves");
    let above = FromAWay(Proven {
        by: realm("work", "skiff"),
        far: "kestrel".to_owned(),
    });
    assert_eq!(above.pinned(), Pinned::FromAWay, "and above it");
    // Council 000025 (F15), 8 December 2026: and through what
    // holds a machine off, which a link's end reads it through.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = |by| Holding::new(by, HeldOff(dir.path().to_owned()));
    assert_eq!(
        held(FromAWay(realm("work", "skiff"))).pinned(),
        Pinned::FromAWay,
        "and beneath what holds a machine off"
    );
    assert_eq!(
        Holding::new(realm("work", "skiff"), HeldOff(dir.path().to_owned())).pinned(),
        Pinned::ByAHand,
        "which says a hand's, unsaid, where no way's pin is said"
    );
}

// Our council 000070 (F3, F5, F14), 10 December 2026: the name
// a key is pinned to is asked through what wraps the key in a
// real link, and nothing held that each wrapper hands it on.
#[test]
fn the_name_a_key_is_pinned_to_shows_through_whatever_wraps_it() {
    let proven = || Proven {
        by: realm("work", "skiff"),
        far: "tern".to_owned(),
    };
    assert_eq!(proven().keyed_to(), Some("tern"), "a key's own name");
    assert_eq!(
        realm("work", "skiff").keyed_to(),
        None,
        "a realm alone is pinned to none"
    );
    assert_eq!(
        KeepsCopies(proven()).keyed_to(),
        Some("tern"),
        "through the word that its machine keeps copies"
    );
    assert_eq!(
        FromAWay(proven()).keyed_to(),
        Some("tern"),
        "through a way's pin"
    );
    let passed = PassedOnBy {
        by: proven(),
        passer: "osprey".to_owned(),
    };
    assert_eq!(
        passed.keyed_to(),
        Some("tern"),
        "through the name of the machine that passed a way on, which is no name of the key's"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = Holding::new(KeepsCopies(proven()), HeldOff(dir.path().to_owned()));
    assert_eq!(
        held.keyed_to(),
        Some("tern"),
        "and through what holds a machine off, as a link's end reads it"
    );
    assert_eq!(
        KeepsCopies(realm("work", "skiff")).keyed_to(),
        None,
        "a wrapper adds no name of its own"
    );
}

// Our council 000027 (F1, F7, F8, F12, F20), 8 December 2026:
// nothing held the guard of the word that a machine keeps
// copies, nor what its wrapper keeps of the membership beneath
// it: `true` outright passed every test. A room's node reads the
// word now, for which machine a quest's open view falls to.
#[test]
fn only_a_key_a_hand_pinned_that_proves_its_far_end_keeps_copies() {
    let proven = || Proven {
        by: realm("work", "skiff"),
        far: "tern".to_owned(),
    };
    let keeping = KeepsCopies(proven());
    assert!(
        keeping.keeps_copies(),
        "a hand's key, started with the word"
    );
    assert!(!proven().keeps_copies(), "and none that wasn't");
    assert!(
        !KeepsCopies(realm("work", "skiff")).keeps_copies(),
        "none whose far end no key proves"
    );
    assert!(
        !KeepsCopies(FromAWay(proven())).keeps_copies(),
        "none a way pinned"
    );
    let beneath = Proven {
        by: FromAWay(realm("work", "skiff")),
        far: "tern".to_owned(),
    };
    assert!(
        !KeepsCopies(beneath).keeps_copies(),
        "whichever way round the way's pin is wrapped"
    );
    assert!(
        !FromAWay(KeepsCopies(proven())).keeps_copies(),
        "nor one a way's pin is laid over"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let holds = || HeldOff(dir.path().to_owned());
    assert!(
        Holding::new(KeepsCopies(proven()), holds()).keeps_copies(),
        "it shows through what holds a machine off, as a link's end reads it"
    );
    assert!(
        !Holding::new(proven(), holds()).keeps_copies(),
        "which says it of none that didn't"
    );
    // It is the membership beneath it in all else.
    assert_eq!(keeping.hello(), proven().hello(), "the same hello");
    assert!(keeping.proves(), "a key proved its far end all the same");
    assert!(
        !KeepsCopies(realm("work", "skiff")).proves(),
        "and it proves nothing its membership doesn't"
    );
    assert_eq!(keeping.pinned(), Pinned::ByAHand, "a hand's pin");
    assert_eq!(
        KeepsCopies(FromAWay(proven())).pinned(),
        Pinned::FromAWay,
        "and a way's where a way pinned it"
    );
    for far in ["tern", "kestrel"] {
        let hello = realm("work", far).hello();
        assert_eq!(
            keeping.admit(&hello),
            proven().admit(&hello),
            "{far}: it admits whom its membership does"
        );
    }
    assert_eq!(keeping.withdrawn(), proven().withdrawn());
    let held = Holding::new(realm("work", "skiff"), holds());
    holds()
        .hold("tern", 10, Timestamp::now())
        .expect("tern is held off");
    assert_eq!(
        held.admit(&realm("work", "tern").hello()).is_err(),
        Holding::new(KeepsCopies(realm("work", "skiff")), holds())
            .admit(&realm("work", "tern").hello())
            .is_err(),
        "a machine held off is refused under it as without it"
    );
}

#[test]
fn a_proven_end_is_admitted_only_as_the_machine_its_key_is() {
    let proven = Proven {
        by: realm("work", "skiff"),
        far: "kestrel".to_owned(),
    };
    assert_eq!(
        proven.admit(&realm("work", "kestrel").hello()),
        Ok(()),
        "the machine its key is"
    );
    assert_eq!(
        proven.admit(&realm("work", "tern").hello()),
        Err("this link came in by kestrel's key, so it can't be tern".to_owned()),
        "another machine saying it is itself"
    );
    assert!(
        proven.admit(&realm("personal", "kestrel").hello()).is_err(),
        "and what its realm refuses still is"
    );
}

#[test]
fn an_older_hello_takes_no_patches() {
    // Proves a hello from a build before patches, which names none,
    // reads as taking none, so it is sent each presence whole.
    let mut older =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    let said = older
        .as_object_mut()
        .and_then(|fields| fields.remove("patches"));
    assert_eq!(said, Some(serde_json::Value::Bool(true)));
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    assert!(!older.patches, "{older:?}");
}

#[test]
fn an_older_hello_takes_no_build() {
    // Proves a hello from a build before takes, which names none,
    // reads as taking none, so it is asked to take no build.
    let mut older =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    let said = older
        .as_object_mut()
        .and_then(|fields| fields.remove("takes"));
    assert_eq!(said, Some(serde_json::Value::Bool(true)));
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    assert!(!older.takes, "{older:?}");
}

#[test]
fn an_older_hello_answers_no_senses() {
    // Proves a hello from a build before a machine's senses were asked over
    // a link, which names no `senses`, reads as answering none, so none is
    // asked of an end that would skip the ask.
    let mut older =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    let said = older
        .as_object_mut()
        .and_then(|fields| fields.remove("senses"));
    assert_eq!(said, Some(serde_json::Value::Bool(true)));
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    assert!(!older.senses, "{older:?}");
}

// Our council 000102: an end from before a quest's view can't read
// one, and ends its link at the answer, so an end says whether it
// reads them and one that doesn't say reads as reading none.
#[test]
fn an_older_hello_reads_no_view() {
    let mut older =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    let said = older
        .as_object_mut()
        .and_then(|fields| fields.remove("views"));
    assert_eq!(
        said,
        Some(serde_json::Value::Bool(true)),
        "an end says it reads a view"
    );
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    let read = serde_json::to_value(&older).expect("a hello is written");
    assert_eq!(
        read["views"],
        serde_json::Value::Bool(false),
        "and one that doesn't say reads none: {older:?}"
    );
}

#[test]
fn an_older_hello_answers_no_quest() {
    // Proves a hello from a build before quests were asked over a
    // link, which names no `hyphae`, reads as answering none, so
    // no quest is asked of an end that would skip the ask.
    let mut older =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    let said = older
        .as_object_mut()
        .and_then(|fields| fields.remove("hyphae"));
    assert_eq!(said, Some(serde_json::Value::Bool(true)));
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    assert!(!older.hyphae, "{older:?}");
}

// An end is sent word that the other end's node is away, or back,
// only where its hello says it reads both. This build's says so,
// and is kept as said; one from before the word reads as saying
// it reads neither.
#[test]
fn a_hello_says_whether_its_end_reads_away_and_back() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(said["away"], true, "what this build's hello says: {said}");

    let reads: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(reads).expect("a hello is written");
    assert_eq!(
        back["away"], true,
        "a hello that says it, written back: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("away");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(back["away"], false, "an older hello, written back: {back}");
}

// An end is told a bidding the other end's node keeps only where
// its hello says it takes one for its own node. This build's says
// so, and is kept as said; one from before the word reads as
// saying it takes none.
#[test]
fn a_hello_says_whether_its_end_takes_a_bidding_told() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["biddings"], true,
        "what this build's hello says: {said}"
    );

    let reads: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(reads).expect("a hello is written");
    assert_eq!(
        back["biddings"], true,
        "a hello that says it, written back: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("biddings");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(
        back["biddings"], false,
        "an older hello, written back: {back}"
    );
}

fn realm(name: &str, machine: &str) -> Realm {
    Realm {
        name: name.to_owned(),
        machine: machine.to_owned(),
    }
}

// The machine held off reads the words it was refused by, so what
// makes them and what reads them are shown against each other.
#[test]
fn the_words_a_hold_refuses_by_say_until_when_to_the_machine_held_off() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let holds = || HeldOff(dir.path().to_owned());
    let now = Timestamp::now();
    holds().hold("skiff", 10, now).expect("skiff is held off");
    let until = holds().until("skiff", now).expect("the hold stands");
    let said = Holding::new(realm("work", "wren"), holds())
        .admit(&realm("work", "skiff").hello())
        .expect_err("skiff is refused while it is held off");
    assert_eq!(
        held_off_until(&said, "skiff", "wren", now),
        Some(until),
        "the words say until when skiff is held off: {said}"
    );
    assert_eq!(
        held_off_until(&said, "tern", "wren", now),
        None,
        "a hold of another machine holds nothing of this one"
    );
    assert_eq!(
        held_off_until(&said, "skiff", "tern", now),
        None,
        "nor does a word said on another machine than the one that refused"
    );
    assert_eq!(
        held_off_until(&said, "skiff", "wren", until),
        None,
        "a time that has come holds nothing"
    );
    let early = now - SignedDuration::from_mins(i64::from(HELD_OFF_MOST) + 1);
    assert_eq!(
        held_off_until(&said, "skiff", "wren", early),
        None,
        "nor does one further off than a hold can be set"
    );
    assert_eq!(
        held_off_until("skiff speaks another version", "skiff", "wren", now),
        None,
        "nor any other refusal"
    );
}

#[test]
fn a_machine_of_the_same_realm_is_admitted() {
    let skiff = realm("work", "skiff");
    assert_eq!(skiff.admit(&realm("work", "kestrel").hello()), Ok(()));
}

#[test]
fn another_version_says_both_and_which_machine_brings_them_level() {
    let skiff = realm("work", "skiff");
    let at = |version| Hello {
        version,
        ..realm("work", "kestrel").hello()
    };
    assert_eq!(
        skiff.admit(&at(VERSION + 1)),
        Err(format!(
            "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once skiff's mycelium is as new as kestrel's",
            VERSION + 1
        )),
        "a newer machine waits on this one"
    );
    assert_eq!(
        skiff.admit(&at(VERSION - 1)),
        Err(format!(
            "kestrel speaks link version {} and skiff {VERSION}, so they link again \
                 once kestrel's mycelium is as new as skiff's",
            VERSION - 1
        )),
        "an older machine is the one to update"
    );
}

#[test]
fn another_realm_this_machine_and_another_version_are_refused() {
    let skiff = realm("work", "skiff");
    for other in [
        realm("personal", "tern").hello(),
        realm("work", "skiff").hello(),
        Hello {
            version: VERSION + 1,
            ..realm("work", "kestrel").hello()
        },
    ] {
        assert!(skiff.admit(&other).is_err(), "{other:?} should be refused");
    }
}

// An end is told an arrangement the other end's node keeps only where
// its hello says it takes one for its own node, in a word of its own:
// an end that takes a bidding may be older than the arrangement's
// frame. This build's says so, and one from before the word reads as
// saying it takes none.
#[test]
fn a_hello_says_whether_its_end_takes_an_arrangement_told() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["arrangements"], true,
        "what this build's hello says: {said}"
    );

    let reads: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(reads).expect("a hello is written");
    assert_eq!(
        back["arrangements"], true,
        "a hello that says it, written back: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("arrangements");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(
        back["arrangements"], false,
        "an older hello, written back: {back}"
    );
    assert_eq!(back["biddings"], true, "which takes a bidding yet: {back}");
}

// A steer's frame may say which of the person's surfaces asked it,
// and an end from before that word drops it unread and delivers the
// steer with no mark, which its session reads as the person's own
// line. So an end says in its hello that it reads the word, and one
// that doesn't is sent no steer a page asked. This build's says so,
// and one from before the word reads as saying it reads none.
#[test]
fn a_hello_says_whether_its_end_reads_a_steers_surface() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["steers_surface"], true,
        "wanted this build's hello to say it reads a steer's surface: {said}"
    );

    let reads: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(reads).expect("a hello is written");
    assert_eq!(
        back["steers_surface"], true,
        "wanted a hello that says it read as saying it: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("steers_surface");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(
        back["steers_surface"], false,
        "wanted a hello from before the word read as reading no surface: {back}"
    );
    assert_eq!(
        back["steers"], true,
        "wanted such an end to carry a steer yet: {back}"
    );
}

// An end is told how the holds its machine's relayed starts began
// ended only where its hello says it takes the telling, in a word of
// its own: an end from before the frame would skip it. This build's
// says so, and one from before the word reads as saying it takes
// none.
#[test]
fn a_hello_says_whether_its_end_takes_how_relayed_holds_ended() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["ended_here"], true,
        "what this build's hello says: {said}"
    );

    let reads: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(reads).expect("a hello is written");
    assert_eq!(
        back["ended_here"], true,
        "a hello that says it, written back: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("ended_here");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(
        back["ended_here"], false,
        "an older hello, written back: {back}"
    );
}

// A steer's frame may name the machine its session lives on, for
// the end that hears it to pass on. An end from before the word
// drops it unread and writes the steer into an inbox of its own
// machine, so an end says in its hello whether it passes a steer
// on, and one that doesn't is sent none for another machine. This
// build's says it passes one on, since its end hands its node the
// pick to pass, and a hello from before the word reads as passing
// none.
#[test]
fn a_hello_says_whether_its_end_passes_a_steer_on() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["steers_on"], true,
        "wanted this build's hello to say it passes a steer on: {said}"
    );

    said["steers_on"] = serde_json::Value::Bool(true);
    let passes: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    let back = serde_json::to_value(passes).expect("a hello is written");
    assert_eq!(
        back["steers_on"], true,
        "wanted a hello that says it passes a steer on read as saying it: {back}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("steers_on");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    let back = serde_json::to_value(older).expect("a hello is written");
    assert_eq!(
        back["steers_on"], false,
        "wanted a hello from before the word read as passing no steer on: {back}"
    );
}

// A hypha renamed is said by a word of the share's that an end from
// before it can't read, among words it reads one by one: said to
// such an end, the word would fail its link at each look. So an end
// says in its hello whether it reads a rename, and one that doesn't
// is said none. This build's says it reads one, and a hello from
// before the word reads as reading none.
#[test]
fn a_hello_says_whether_its_end_reads_a_hyphas_rename() {
    let mut said =
        serde_json::to_value(realm("work", "kestrel").hello()).expect("a hello is written");
    assert_eq!(
        said["renames"], true,
        "wanted this build's hello to say it reads a rename: {said}"
    );

    (said.as_object_mut().expect("a hello is an object")).remove("renames");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");
    assert!(
        !older.renames,
        "wanted a hello from before the word read as reading no rename"
    );
}

// An end reads a hello's words by name, in whatever order they come,
// so the order this build writes them in is the one that keeps two
// changes apart: after its machine, realm and version, alphabetical.
// A word added out of its place fails here.
#[test]
fn a_hello_writes_its_words_after_its_version_in_alphabetical_order() {
    let written =
        serde_json::to_string(&realm("work", "kestrel").hello()).expect("a hello is written");
    let words: Vec<&str> = (written.split('"').skip(1).step_by(2))
        .filter(|word| !["kestrel", "work"].contains(word))
        .collect();
    let [machine, realm, version, rest @ ..] = words.as_slice() else {
        panic!("a hello says its machine, realm and version: {written}");
    };
    assert_eq!(
        [*machine, *realm, *version],
        ["machine", "realm", "version"],
        "wanted who the end is said first: {written}"
    );
    let mut ordered = rest.to_vec();
    ordered.sort_unstable();
    assert_eq!(
        rest, ordered,
        "wanted each word after the version written at its alphabetical place"
    );
}
