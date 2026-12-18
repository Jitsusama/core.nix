//! A carry of an agents' machine's one session to a machine beside it that
//! a program on the machine that made it asks, handed to the machine's node
//! by its own end of that machine's link. The node tells the session, keeps
//! the carry as ordered by its own name with the unit that asked named
//! beside it, and carries it on; what it would not carry it refuses before
//! the session is told.

use super::carried_beside::as_its_links_end;
use super::carries_itself::skiff_given_a_session_alone;
use super::carries_itself::told_its_session;
use super::run_whole::QUEST;
use super::weighed::on_its_word::quest_reads;
use super::weighed::{WEIGHED, handed, skiff_given_a_session, stopped as stops, weighs_beside};
use super::*;
use crate::share::exchange::AskedGiven;

mod ahead_let_go;
mod ahead_unfollowed;
mod ahead_weighed;
mod carried_unwhole;
mod emptier_alone;
mod ended_hurried;
// The carry a lane's starter asks, judged by the node's own book.
mod for_its_starter;
mod its_words_bound;
mod lay_ahead_asked;
mod lays_ahead;
mod order_stands;
// A session at rest, packed by its node with no pi started.
mod packed;
mod settle_asked;
mod taken_back_by;
mod timed_told;
mod told_no_second;

/// The unit the program that asks runs in, on kestrel.
const UNIT: &str = "mover.service";

/// Why that program asks.
const WHY: &str = "tern has more room";

/// The hypha HARBOR's session works on.
const HARBOUR: &str = "QEST-20261115-HARBOR";

/// Puts `script` in `dir` as the `pi-carry` a machine there runs.
fn stands_in_as(dir: &Path, script: &str) {
    let text = dir.join("pi-carry.sh");
    fs::write(&text, script).expect("the stand-in is written");
    // Put in place by a child process: a fork of another test's that
    // held the file open for writing would keep it from running.
    let put = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join("pi-carry"))
        .status()
        .expect("install runs");
    assert!(put.success(), "the stand-in is put in place");
}

/// What the stand-in in `dir` wrote down in `dir`'s `given`, a line
/// each time it ran.
fn given(dir: &Path) -> Vec<String> {
    // One that never ran wrote nothing, which reads as no line.
    let given = fs::read_to_string(dir.join("given")).unwrap_or_default();
    given.lines().map(str::to_owned).collect()
}

/// Has `machine` see `session` running on `on`, idle.
fn seen_on(machine: &Shared<Memory>, session: &str, on: &str) {
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                          "busy": false, "state": "idle", "quest": HARBOUR, "at": at});
    if on == machine.machine {
        machine.store.start_here(session, presence, true);
    } else {
        machine.store.start_elsewhere(session, on, presence);
    }
    machine.read_sessions();
}

/// The carry of `quest`'s session to `to` that `unit` on `from` asks for
/// `why`, as an agents' machine's end of a link hands it to its node: read
/// from its words, as the node reads what its socket is asked.
fn asked((quest, to): (&str, &str), from: &str, (unit, why): (&str, &str)) -> Request {
    let said = json!({"CarryAsked": {
        "quest": quest, "to": to, "from": from, "unit": unit, "why": why,
    }});
    serde_json::from_value(said).expect("a node of this build reads the ask")
}

/// The carry of skiff's session to `to` that [`UNIT`] on kestrel, which
/// made skiff, asks for [`WHY`].
fn asks(to: &str) -> Request {
    asked((QUEST, to), "kestrel", (UNIT, WHY))
}

/// The carry of skiff's session to tern that [`UNIT`] on kestrel
/// asks for `why`, said with `more` beside its words: how long its
/// order stands, or that it is taken back.
fn asks_with(why: &str, more: &Value) -> Request {
    let mut said =
        json!({"quest": QUEST, "to": "tern", "from": "kestrel", "unit": UNIT, "why": why});
    for (word, value) in more.as_object().expect("words beside the ask's own") {
        said[word.as_str()] = value.clone();
    }
    serde_json::from_value(json!({"CarryAsked": said})).expect("a node of this build reads it")
}

/// Why `told` was refused, where it was.
fn refused(told: &Answer) -> &str {
    match told {
        Answer::Err(why) => why,
        Answer::Refused(refused) => &refused.why,
        Answer::Ok(_) => "",
    }
}

/// Whether skiff's session was told nothing and no carry is kept.
fn untold(dir: &Path) -> bool {
    told_its_session(dir).is_empty() && !dir.join("carries.jsonl").exists()
}

/// Where skiff, all it keeps in `dir`, keeps which machines kestrel
/// said were given its quests.
fn said_given(dir: &Path) -> PathBuf {
    dir.join("places").join("state").join("siblings")
}

/// Takes away all kestrel said of the machines it gave its quests,
/// in what skiff keeps in `dir`: skiff as it stands before that word
/// first comes.
fn nothing_said_given(dir: &Path) {
    fs::remove_dir_all(said_given(dir)).expect("what kestrel said is taken away");
}

// The owner's order of 9 December 2026: a program on the machine that
// made the rooms may ask a room's seat carried to the room beside,
// with nothing of the person's hand; until then only the person's
// login and the seat itself could. The room's node tells its seat an
// ordered carry under its own name, the one a room beside takes of
// the room that asks it a seat's arrival, and names the unit that
// asked in the reason and in a word of the kept line.
#[tokio::test]
async fn a_machines_node_carries_its_session_beside_as_a_program_on_its_maker_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let before = crate::lines::said().len();
    let told = answered(&end, Ok(asks("tern"))).await;
    // Stopped, so the carry it carries on goes no further: what it
    // then keeps of failing is a later line of the file.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("its node answers that it carries the seat on: {told:?}");
    };
    assert_eq!(
        (&carried["step"], &carried["machine"], &carried["handed"]),
        (&json!("handed"), &json!("tern"), &json!(["7WRKR1"])),
        "answered as a carry handed to the room's node: {carried}"
    );
    let why = format!("asked by {UNIT} on kestrel: {WHY}");
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("its seat is told once: {steers:?}");
    };
    assert_eq!(
        (
            &steer["act"],
            &steer["to"],
            &steer["why"],
            &steer["by"],
            &steer["from"]
        ),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!(why),
            &json!("node@skiff"),
            &json!("node@skiff")
        ),
        "told as a carry its own node ordered, the reason naming who asked: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["session"],
            &line["quest"],
            &line["from"],
            &line["to"],
            &line["why"],
            &line["askedBy"],
            &line["itself"]
        ),
        (
            &json!("node@skiff"),
            &json!("01b2"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("tern"),
            &json!(why),
            &json!({"machine": "kestrel", "unit": UNIT}),
            &Value::Null
        ),
        "kept as its node's, naming the machine and the unit that asked: {line}"
    );
    let said = format!(
        "7WRKR1 is told the carry of {QUEST} to tern that {UNIT} on kestrel asks, and this \
         node carries it on"
    );
    assert!(
        crate::lines::said()[before..].contains(&said),
        "and its node's log says which seat, where to and who asked"
    );
    assert_eq!(
        crate::lines::said_holding("keeps tern as given"),
        [""; 0],
        "and nothing of keeping a word kestrel had said already"
    );
}

// Whoever opens a node's socket may say the ask, so the node believes
// it as it believes a mark asked laid or lifted: only of an asker
// it takes to hand on a link's word, which where a person works is
// any it judges the person's, and only where it reads the machine
// named as the one that made it. Anyone else is refused before
// anything is read of the session, in words that name nothing the asker
// chose.
#[tokio::test]
async fn a_programs_carry_is_believed_only_as_its_makers_word_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let unbelieved = "this asker isn't believed to hand on either's word";
    // No process stands behind this ask, so it is judged an agent's.
    let nobody = answered(&machine, Ok(asks("tern"))).await;
    assert!(
        refused(&nobody).contains(unbelieved),
        "an asker that is no link's end is refused: {nobody:?}"
    );
    let other = asked((QUEST, "tern"), "wren", (UNIT, WHY));
    let other = answered(&end, Ok(other)).await;
    assert!(
        refused(&other).contains(unbelieved),
        "its link's end saying another machine than its maker asks is refused: {other:?}"
    );
    assert!(
        !refused(&other).contains("wren"),
        "in words that name nothing the asker chose: {other:?}"
    );
    assert!(untold(dir.path()), "so its seat is told nothing by either");
    // The same end, saying its maker asks, is believed.
    let told = answered(&end, Ok(asks("tern"))).await;
    // Asked again while that carry waits on its session, the session is
    // told no other: a program that asks twice has one carry.
    let again = answered(&end, Ok(asks("tern"))).await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(told, Answer::Ok(Response::Carried(_))),
        "and the end of its maker's link is believed: {told:?}"
    );
    assert!(
        refused(&again).contains("was told a carry to tern at "),
        "a second ask while the first is on its way is refused: {again:?}"
    );
}

// Home gives the landing machine a quest and asks the carry as soon
// as that machine holds it, and its word of the gift reaches the
// machine left at its link's own pace, which may be a quarter of a
// second after the ask. Home asks a carry only to a machine it gave
// the quest, so its ask is its word of the gift: the machine left
// keeps it as that word, where home's own word of every machine is
// kept, and then asks the landing machine first, as it asks any
// machine beside it. Skiff here keeps nothing kestrel said of any
// machine, so only a word kept, and not one merely believed, has it
// take tern for a machine beside it and ask it before it carries.
#[tokio::test]
async fn a_makers_ask_that_comes_before_its_word_of_the_gift_is_carried_and_kept_as_that_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    nothing_said_given(dir.path());
    let shares = machine.shares.clone().expect("skiff shares quests");
    assert!(
        !(shares.sibling_given("tern", QUEST)).expect("the record reads"),
        "kestrel's word that tern was given the quest hasn't come"
    );
    let mut weighed = weighs_beside(&machine, "tern", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let before = crate::lines::said().len();
    let told = answered(&end, Ok(asks("tern"))).await;
    // Stopped, so the carry it carries on goes no further.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "kestrel's ask is its word that tern was given the quest, so the carry is made: {told:?}"
    );
    assert!(
        handed(&mut weighed).await.is_some(),
        "tern, kept as a machine beside skiff, is asked first whether it lets the arrival"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its session told once"
    );
    assert!(
        (shares.sibling_given("tern", QUEST)).expect("the record reads"),
        "and skiff keeps tern as given the quest, where kestrel's own word is kept"
    );
    let kept = format!(
        "skiff keeps tern as given {QUEST} on the asking of the machine that made it, which \
         asks a carry there and hadn't said so here"
    );
    let said = crate::lines::said();
    assert_eq!(
        said[before..].iter().filter(|line| **line == kept).count(),
        1,
        "its log says once that it kept the word by an asking"
    );
}

// What kestrel says of the machines it gave a quest is kept of 32 a
// quest and no more. Its asking keeps a 32nd, counted as one
// kestrel's own word kept, and no machine past them, or a program
// that asked a carry to each name it could write would fill skiff's
// record a folder an ask.
#[tokio::test]
async fn a_makers_ask_keeps_no_more_machines_a_quest_than_its_word_of_them_does() {
    for said in [31, 32] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_given_a_session(dir.path(), &store).await;
        nothing_said_given(dir.path());
        for beside in 1..=said {
            let name = format!("wren-{beside}");
            let mark = said_given(dir.path()).join(name).join(QUEST);
            fs::create_dir_all(&mark).expect("the mark's folder");
            fs::write(mark.join("given"), "").expect("kestrel said it was given the quest");
        }
        // A folder that keeps no mark of this quest is no machine
        // given it, and counts for nothing.
        let other = said_given(dir.path())
            .join("gull")
            .join("QEST-20261106-OTHER1");
        fs::create_dir_all(other).expect("a machine given another quest");
        let end = as_its_links_end(dir.path(), &machine);
        let told = answered(&end, Ok(asks("tern"))).await;
        machine
            .stopped
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let mark = said_given(dir.path()).join("tern");
        if said == 31 {
            assert!(
                matches!(&told, Answer::Ok(Response::Carried(_))),
                "a 32nd machine is kept by an asking, and carried to: {told:?}"
            );
            assert!(mark.join(QUEST).join("given").is_file(), "kept as the 32nd");
            continue;
        }
        let most = format!(
            "7WRKR1 isn't carried: skiff keeps 32 machines as given {QUEST}, the most it keeps \
             of one hypha, and \"tern\" is none of them, so its session is carried to one of \
             those or not at all"
        );
        assert_eq!(refused(&told), most, "a 33rd machine is kept by no asking");
        assert!(!mark.exists(), "and nothing is kept of tern");
        assert!(untold(dir.path()), "with its session told nothing");
    }
}

// A word that can't be kept is no word: where the record's folder
// for tern is a file, skiff can keep nothing under it; and where
// the mark itself is a link, what skiff writes there reads back as
// no mark, since the record takes a link for nothing. Either way
// the carry is refused as one whose word can't be read, and the log
// alone names the file.
#[tokio::test]
async fn a_makers_ask_whose_word_of_the_gift_cant_be_kept_tells_its_session_nothing() {
    fn a_file_for_its_folder(said: &Path) {
        fs::create_dir_all(said).expect("the record's folder");
        fs::write(said.join("tern"), "").expect("a file where a folder goes");
    }
    fn a_link_for_its_mark(said: &Path) {
        let pair = said.join("tern").join(QUEST);
        fs::create_dir_all(&pair).expect("the pair's folder");
        std::os::unix::fs::symlink(said.join("elsewhere"), pair.join("given"))
            .expect("a link where the mark goes");
    }
    let unkeepable = [
        ("a file for its folder", a_file_for_its_folder as fn(&Path)),
        ("a link for its mark", a_link_for_its_mark),
    ];
    for (which, laid) in unkeepable {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_given_a_session(dir.path(), &store).await;
        nothing_said_given(dir.path());
        laid(&said_given(dir.path()));
        let end = as_its_links_end(dir.path(), &machine);
        let told = answered(&end, Ok(asks("tern"))).await;
        machine
            .stopped
            .store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(
            refused(&told).ends_with("so 7WRKR1 isn't carried: asking again reads it again")
                && !refused(&told).contains("siblings"),
            "{which}: refused in words that name none of skiff's files: {told:?}"
        );
        assert!(untold(dir.path()), "{which}: with its session told nothing");
    }
}

// A session told to carry ends, so whatever the node or the machine beside
// would refuse is refused first: a machine its maker's record keeps for no
// quest, which its maker, itself and a name that is no machine's are, and
// no asking makes one; a quest no session here runs; a reason or a unit's
// name the machine beside would not take; a hold its node says runs strict;
// and a quest with a second session standing here, since a program's asking
// carries one session.
#[tokio::test]
async fn a_session_is_told_nothing_of_a_programs_carry_its_node_would_not_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    for to in ["kestrel", "skiff", "tern/../heron", "-tern"] {
        let told = answered(&end, Ok(asks(to))).await;
        let none_beside = format!(
            "7WRKR1 isn't carried: skiff carries its session at a program's asking only to \
             another machine made by the machine that made it, and {to:?} is skiff itself, \
             that machine, or no machine's name"
        );
        assert_eq!(
            refused(&told),
            none_beside,
            "{to} is no machine beside skiff, whoever asks"
        );
    }
    // The share's own word keeps a machine under nothing that is no
    // quest's id, though no ask here reaches it with one.
    let shares = machine.shares.clone().expect("skiff shares quests");
    assert_eq!(
        (shares.given_as_asked("skiff", "heron", "../heron")).expect("the record reads"),
        AskedGiven::NoneBeside,
        "a machine is kept under a quest's id alone"
    );
    let kept: Vec<_> = fs::read_dir(said_given(dir.path()))
        .expect("what kestrel said is listed")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(kept, ["tern"], "and none of them is kept as given a quest");
    let elsewhere = asked(("QEST-20261106-OTHER1", "tern"), "kestrel", (UNIT, WHY));
    let told = answered(&end, Ok(elsewhere)).await;
    assert!(
        refused(&told).contains("no session of QEST-20261106-OTHER1 stands on skiff"),
        "a quest no seat here runs: {told:?}"
    );
    let long = "x".repeat(1100);
    let unit_long = "u".repeat(129);
    let unsaid = [
        (UNIT, " "),
        (UNIT, long.as_str()),
        (UNIT, "a line\nand another"),
        ("", WHY),
        ("mover\u{7}.service", WHY),
        (unit_long.as_str(), WHY),
    ];
    for (unit, why) in unsaid {
        let told = asked((QUEST, "tern"), "kestrel", (unit, why));
        let told = answered(&end, Ok(told)).await;
        assert!(
            refused(&told).contains("so nothing was asked"),
            "a unit of {} bytes and a reason of {} are no carry's: {told:?}",
            unit.len(),
            why.len()
        );
    }
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    let told = answered(&end, Ok(asks("tern"))).await;
    assert!(
        refused(&told).contains("this node names no hold of its own that 8WRKR2 runs in"),
        "a second session of its quest that no hold of this node's runs keeps both: {told:?}"
    );
    hold::say_fenced(&machine.held, "5e551011", crate::declared::Kind::Strict)
        .expect("said strict");
    let told = answered(&end, Ok(asks("tern"))).await;
    assert!(
        refused(&told).contains("this node says 5e551011 runs strictly fenced"),
        "a session in a strict hold is carried at no program's asking, judged first: {told:?}"
    );
    assert!(
        untold(dir.path()),
        "and no session was told anything by any"
    );
}

// A carry's share step gives the room it goes to the quest to write,
// so a program's carry to a room a person took the quest back from
// would give again what the person took back, with nothing of the
// person's hand (council 20261209T234509716-000002). The node reads
// the taking back before the seat is told, as it does of a carry it
// makes to ease itself. The first test here is this one without the
// taking back, and carries.
#[tokio::test]
async fn a_programs_carry_gives_nothing_again_that_a_person_took_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let shares = machine.shares.clone().expect("skiff shares quests");
    shares.take_back("tern", QUEST).expect("taken back by hand");
    let told = answered(&end, Ok(asks("tern"))).await;
    let why = format!("{QUEST} was taken back from tern on skiff at ");
    assert!(
        refused(&told).contains(&why)
            && refused(&told).contains("isn't carried to tern at a program's asking"),
        "what a person took back stays back: {told:?}"
    );
    assert!(untold(dir.path()), "and its seat is told nothing");
}

// A person's stop of a whole quest keeps no time for any machine, and
// a carry's share step shares the quest by name, which lifts it. So
// a program's carry of a session of that quest is refused before the
// session is told, in words that name the machine the stop was made
// on.
#[tokio::test]
async fn a_programs_carry_shares_nothing_again_that_a_person_stopped_sharing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let shares = machine.shares.clone().expect("skiff shares quests");
    shares.ledgers().stop(QUEST).expect("a person stopped it");

    let told = answered(&end, Ok(asks("tern"))).await;

    assert_eq!(
        refused(&told),
        format!(
            "a person stopped sharing {QUEST} on skiff and nobody shared it by name since, so \
             7WRKR1 isn't carried at a program's asking"
        ),
        "wanted the carry refused for the person's stop, naming the machine it was made on"
    );
    assert!(untold(dir.path()), "wanted its session told nothing");
}

// Where what a taking back kept can't be read, a program's carry is
// refused rather than give the quest again on a guess: its asker is
// told the machine whose record can't be read and that its node's
// log says why.
#[tokio::test]
async fn a_programs_carry_is_refused_where_a_taking_back_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let shares = machine.shares.clone().expect("skiff shares quests");
    shares.take_back("tern", QUEST).expect("taken back by hand");
    let kept = said_given(dir.path()).join("tern").join(QUEST);
    fs::write(kept.join("taken-back"), "no time").expect("written over");

    let told = answered(&end, Ok(asks("tern"))).await;

    assert_eq!(
        refused(&told),
        format!(
            "whether {QUEST} was taken back from tern on skiff can't be read now, as this \
             node's log says why, so 7WRKR1 isn't carried to tern at a program's asking"
        ),
        "wanted the carry refused for a taking back that can't be read, naming both machines"
    );
    assert!(untold(dir.path()), "wanted its session told nothing");
}

// A carry its node carries on is timed by that node alone, in a log
// its maker reads none of. So the line says each session it carried,
// and a machine another made lays it where its maker takes files
// home.
#[tokio::test]
async fn a_programs_carry_is_kept_naming_its_session_and_laid_for_the_machines_maker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let scratch = dir.path().join("places").join("scratch");
    fs::create_dir_all(&scratch).expect("the quests' scratch");
    let before = jiff::Timestamp::now();
    let told = answered(&end, Ok(asks("tern"))).await;
    // Stopped, so the carry it carries on fails, and is kept as it
    // ends.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(matches!(told, Answer::Ok(Response::Carried(_))), "{told:?}");
    comes_of_looking("its carry ends", || {
        carry_timed(&dir.path().join("work.sock"))
    })
    .await;
    let lines = |folder: PathBuf| -> Vec<Value> {
        let files = fs::read_dir(folder).into_iter().flatten().flatten();
        let held: String =
            (files.filter_map(|file| fs::read_to_string(file.path()).ok())).collect();
        (held.lines())
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    };
    let kept = lines(dir.path().join("timings"));
    let [line] = kept.as_slice() else {
        panic!("the carry is kept as one line: {kept:?}");
    };
    let sessions = line["sessions"].as_array().map(Vec::as_slice);
    let Some([said]) = sessions else {
        panic!("its line says the one session it carried: {line}");
    };
    let asked = said["asked"].as_str().and_then(|asked| asked.parse().ok());
    assert_eq!(
        (&line["act"], &line["subject"], &said["session"]),
        (&json!("carry"), &json!(QUEST), &json!("01b2")),
        "by its id, beside the carry's own record: {line}"
    );
    assert_eq!(
        line["by"], "node@skiff",
        "ordered by its node under its own name, as a program's asking is: {line}"
    );
    assert!(
        asked.is_some_and(|asked: jiff::Timestamp| asked
            >= before - jiff::SignedDuration::from_secs(1)
            && asked <= jiff::Timestamp::now()),
        "with when its carry was asked, before it was told: {said}"
    );
    assert_eq!(
        said.as_object().map(serde_json::Map::len),
        Some(2),
        "and nothing of a handover no done file says: {said}"
    );
    assert_eq!(
        lines(scratch.join(QUEST).join("handover").join("outbox")),
        kept,
        "and kestrel made skiff, so the same line is laid in the quest's outbox for it"
    );
}

// A session whose quest had ended on the machine it rested on
// could be neither carried off it nor ended, so a machine holding
// one could not be emptied. The machine that made the two gives a
// quest that ended to no machine, so its asking is no word of a
// gift: kept as one, the machine left read the machine beside as
// given a quest its maker gives to none.
#[tokio::test]
async fn a_programs_carry_of_a_session_whose_quest_ended_goes_on_its_machines_own_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(
        dir.path(),
        "---\nrealm: work\nstatus: concluded\n---\n# Carried\n",
    );
    let shares = machine.shares.clone().expect("skiff shares quests");
    assert!(shares.ended(QUEST), "the control: the quest ended on skiff");
    let mut weighed = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let before = crate::lines::said().len();
    let told = answered(&end, Ok(asks("heron"))).await;
    // Stopped, so the carry it carries on goes no further.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the carry is made, kestrel having given heron nothing of the quest: {told:?}"
    );
    assert!(
        handed(&mut weighed).await.is_some(),
        "heron is asked first whether it lets the arrival on skiff's word"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its session told once"
    );
    assert!(
        !(shares.sibling_given("heron", QUEST)).expect("the record reads"),
        "and skiff keeps no word that kestrel gave heron a quest that ended"
    );
    let on_its_word = format!(
        "skiff carries 7WRKR1 to heron on its own word at a program's asking: {QUEST} ended \
         here, and the machine that made skiff gives a hypha that ended to no machine"
    );
    assert!(
        crate::lines::said()[before..].contains(&on_its_word),
        "its log says on whose word the carry goes, and why"
    );
}

// One realm: an ended quest goes on this machine's own word only as
// a session's own carry would, so one not shown to be the realm's
// stays, with its session told nothing and heron asked nothing.
#[tokio::test]
async fn a_programs_carry_of_an_ended_quest_not_shown_to_be_its_realms_tells_its_session_nothing() {
    let stays = "skiff doesn't carry 7WRKR1: its node finds it on no hypha its realm shares, so \
                 nothing shows its words may leave: start a new session on heron instead";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    quest_reads(dir.path(), "---\nstatus: concluded\n---\n# Carried\n");
    let shares = machine.shares.clone().expect("skiff shares quests");
    let mut weighed = weighs_beside(&machine, "heron", Some(WEIGHED)).await;
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks("heron"))).await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(
        refused(&told),
        stays,
        "refused in the one line a carry on a machine's own word is"
    );
    assert!(
        weighed.try_recv().is_err(),
        "heron is asked nothing of a quest that stays"
    );
    assert!(untold(dir.path()), "its session is told nothing");
    assert!(
        !(shares.sibling_given("heron", QUEST)).expect("the record reads"),
        "and skiff keeps no word that kestrel gave heron the quest"
    );
}
