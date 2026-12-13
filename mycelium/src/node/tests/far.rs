//! The tests of a start another machine's node answered as started:
//! what this node, which asked it, says on its own log where no session
//! of it is ever present there.

use super::stood_asked::holds as held_here;
use super::told_lost::booked;
use super::*;

/// The quest of the cell whose starts these tests ask.
const QUEST: &str = "QEST-20261118-KESTRL";

/// The start tern's stand-in answers the ask it holds as `held` with.
fn began_on_tern(dir: &Path, held: &str) -> Started {
    Started {
        machine: "tern".to_owned(),
        held: held.to_owned(),
        folder: dir.to_owned(),
        attach: Vec::new(),
        ..Started::default()
    }
}

/// The fence a machine that fences agents declares for them, as skiff
/// and tern both do here, so an agent's start on tern lands no looser
/// than it would on skiff and is relayed there.
fn fencing_agents() -> BTreeMap<crate::declared::Kind, crate::declared::Doors> {
    use crate::declared::Kind;
    let said = fenced("skiff", &[]).declared.and_then(|said| said.fence);
    let doors = said.and_then(|mut fences| fences.remove(&Kind::Strict));
    BTreeMap::from([(Kind::Fence, doors.expect("it fences strictly"))])
}

/// Skiff's node in `dir`, keeping what it hears in `store`, linked to
/// tern, whose stand-in answers the starts relayed to it as started, in
/// turn, as each of `holds`, with the session of the cell on [`QUEST`]
/// that asks present on skiff.
pub(super) async fn skiff_asking_tern(
    dir: &Path,
    store: &Memory,
    holds: &[&str],
) -> Shared<Memory> {
    use crate::declared::Declared;
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    let here = Declared {
        fence: Some(fencing_agents()),
        ..Declared::default()
    };
    skiff.declared = dir.join("declared.json");
    fs::write(&skiff.declared, serde_json::to_vec(&here).expect("JSON")).expect("declared");
    let tern = tern_fencing_agents();
    let began = |held: &&str| Ok(Response::Started(began_on_tern(dir, held)));
    let answers = holds.iter().map(began).collect();
    linked_to_one_answering((&skiff, store), dir, tern, answers).await;
    skiff.lock().state.set_sessions(vec![asker()]);
    skiff
}

/// Tern as its stand-in says it is: reaching basin with room, and
/// fencing agents as skiff does.
fn tern_fencing_agents() -> facts::Machine {
    let mut tern = reaching_basin("tern", false, true);
    let said = tern
        .declared
        .get_or_insert_with(crate::declared::Declared::default);
    said.fence = Some(fencing_agents());
    tern
}

/// The session of the cell on [`QUEST`] that asks, present on skiff.
fn asker() -> Session {
    on_quest("s-asker", "KESTRL1", "skiff", "idle", QUEST)
}

/// Asks `skiff`'s node for a start of `command` pinned to tern: as the
/// cell on [`QUEST`], whose its book keeps it as, or as the person where
/// `person`. What tern's node answered.
async fn started_on_tern(skiff: &Shared<Memory>, command: &[&str], person: bool) -> Started {
    let started = asked_of_tern(skiff, command, person).await;
    let Ok(Response::Started(started)) = started else {
        panic!("tern's node answers {command:?} as started: {started:?}");
    };
    started
}

/// What `skiff`'s node answers a start of `command` pinned to tern,
/// asked as [`started_on_tern`] asks one.
async fn asked_of_tern(skiff: &Shared<Memory>, command: &[&str], person: bool) -> Reply {
    let asked = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        command: command.iter().map(|&word| word.to_owned()).collect(),
        ..start_of_skiff()
    };
    let by = if person {
        (By::Person, None)
    } else {
        let by = By::Agent(crate::declared::Kind::None);
        (by, Some("s-asker".to_owned()))
    };
    skiff.counted(by, asked, 0, Whither::Placed, None).await
}

/// Takes the place of tern's stand-in in `dir`, once skiff is linked
/// to it ([`skiff_asking_tern`]): a node that says the same of its
/// machine and answers every start relayed to it as begun, each under
/// a hold of its own, keeping each start as its line said it. The
/// starts kept, in the order they were relayed.
pub(super) fn tern_keeping_what_it_is_asked(dir: &Path) -> Arc<Mutex<Vec<Value>>> {
    let (socket, beside) = (dir.join("tern.sock"), dir.join("tern.next"));
    let listener = UnixListener::bind(&beside).expect("the stand-in node listens");
    // Renamed over the first stand-in's, so no ask finds none there.
    fs::rename(&beside, &socket).expect("it takes the first stand-in's place");
    let kept = Arc::new(Mutex::new(Vec::new()));
    let (keeps, folder) = (kept.clone(), dir.to_owned());
    let measured: Reply = Ok(Response::Machine(Box::new(tern_fencing_agents())));
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                continue;
            };
            let reply = match serde_json::from_str::<Request>(&line) {
                Ok(Request::Machine) => measured.clone(),
                Ok(Request::Relayed { .. }) => {
                    let said: Value = serde_json::from_str(&line).expect("its line is JSON");
                    let mut kept = keeps.lock().expect("no test panicked holding it");
                    kept.push(said["Relayed"]["start"].clone());
                    let held = format!("5e55aa{:02x}", kept.len());
                    Ok(Response::Started(began_on_tern(&folder, &held)))
                }
                _ => Err("the stand-in node answers nothing else".to_owned()),
            };
            let mut said = serde_json::to_string(&reply).expect("a reply");
            said.push('\n');
            let _ = writing.write_all(said.as_bytes()).await;
        }
    });
    kept
}

/// A sprout's seed as its command hands it to its session, saying its
/// words, its link and what a node told it after.
const SEED: &str = r#"QUEST_WORKFLOW_SPROUT={"v":1,"words":"heavily review","link":"https://chat.example/p1","told":"begin"}"#;

/// The SHA-256 of [`SEED`]'s words, a line feed and its link, as
/// `printf 'heavily review\nhttps://chat.example/p1' | sha256sum`
/// says it: the vector the harness's half checks its own hash by, so
/// the two agree byte for byte.
const SEED_HASH: &str = "2d4e34fa01dac9da68d6b7d7fba42b81ec407b0ad5529f7e4672940348cc09de";

/// A seed that says its words and no link, as a sprout of words does.
const WORDS_ALONE: &str = r#"QUEST_WORKFLOW_SPROUT={"v":1,"words":"heavily review"}"#;

/// The SHA-256 of [`WORDS_ALONE`]'s words and a line feed, as
/// `printf 'heavily review\n' | sha256sum` says it.
const WORDS_ALONE_HASH: &str = "6e0e200db52fb55b83ac85a06452048a660a4d37c023187b910eac73fbfdaea9";

/// A seed that says its link and no words, as a sprout of a link does.
const LINK_ALONE: &str = r#"QUEST_WORKFLOW_SPROUT={"v":1,"link":"https://chat.example/p1"}"#;

/// The SHA-256 of a line feed and [`LINK_ALONE`]'s link, as
/// `printf '\nhttps://chat.example/p1' | sha256sum` says it.
const LINK_ALONE_HASH: &str = "8a3ff054280d3658f5ceaeac6a85d37ff3943928b586a315230916a2b3187edc";

/// What `skiff`'s node answers a start of `command` pinned to tern,
/// asked as [`asked_of_tern`] asks one, where the ask itself says
/// `asked` of who asked it, as a client's line may say anything.
async fn asked_of_tern_saying(
    skiff: &Shared<Memory>,
    command: &[&str],
    person: bool,
    asked: &Value,
) -> Reply {
    let start = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        command: command.iter().map(|&word| word.to_owned()).collect(),
        ..start_of_skiff()
    };
    let mut said = serde_json::to_value(&start).expect("a start is JSON");
    said["asked"] = asked.clone();
    let start = serde_json::from_value(said).expect("a start reads, whatever it says there");
    let by = if person {
        (By::Person, None)
    } else {
        let by = By::Agent(crate::declared::Kind::None);
        (by, Some("s-asker".to_owned()))
    };
    skiff.counted(by, start, 0, Whither::Placed, None).await
}

// A harness cell's ask, 8 December 2026: three times that day the
// person typed a sprout at their own shell, each made a seat on a
// room, and each seat's finished work was held for a second yes: its
// harness takes the words a session is handed as nobody's, since
// whoever starts it can set them, and no node said who asked. The
// node that counts a start at its own socket says it to the machine
// it relays the start to: the person or the cell, when, and a hash of
// the seed's words and link, so a session told who asked can tell the
// seed it was handed is the one asked. It is this node's reading and
// never its asker's word: what an ask says there is dropped.
#[tokio::test]
async fn a_start_sent_afar_says_who_asked_it_as_this_node_read_and_never_as_the_ask_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    let sprout = ["env", SEED, "pi"];
    let before = jiff::Timestamp::now().as_millisecond();
    started_on_tern(&skiff, &sprout, true).await;
    started_on_tern(&skiff, &sprout, false).await;
    // An ask that says the person asked it, of words of its choosing.
    let forged = json!({"by": "person", "at": 7, "words": "f0".repeat(32)});
    let cells = asked_of_tern_saying(&skiff, &sprout, false, &forged).await;
    assert!(cells.is_ok(), "an agent's ask saying so starts: {cells:?}");
    let unseeded = asked_of_tern_saying(&skiff, &["pi"], false, &forged).await;
    assert!(unseeded.is_ok(), "and one with no seed: {unseeded:?}");
    // A seed says one of the two, as every sprout's does.
    started_on_tern(&skiff, &["env", WORDS_ALONE, "pi"], true).await;
    started_on_tern(&skiff, &["env", LINK_ALONE, "pi"], true).await;
    let after = jiff::Timestamp::now().as_millisecond();
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let [persons, agents, forging, bare, words, link] = relayed.as_slice() else {
        panic!("tern was relayed six starts: {relayed:?}");
    };
    for (one, hash) in [(words, WORDS_ALONE_HASH), (link, LINK_ALONE_HASH)] {
        assert_eq!(
            one["asked"]["words"],
            json!(hash),
            "the one it leaves out is empty, and the line feed stands between: {one}"
        );
    }
    assert_eq!(
        (&persons["asked"]["by"], &persons["asked"]["words"]),
        (&json!("person"), &json!(SEED_HASH)),
        "the person's, of the seed's words and link and not what it was told: {persons}"
    );
    let at = persons["asked"]["at"].as_i64();
    assert!(
        at.is_some_and(|at| (before..=after).contains(&at)),
        "counted as it was asked, between {before} and {after}: {persons}"
    );
    let by_the_cell = json!({"cell": "KESTRL1"});
    for (cells, which) in [(agents, "an agent's"), (forging, "one saying the person")] {
        assert_eq!(
            (&cells["asked"]["by"], &cells["asked"]["words"]),
            (&by_the_cell, &json!(SEED_HASH)),
            "{which} names the cell whose session asked: {cells}"
        );
    }
    assert_eq!(
        forging["asked"]["at"].as_i64().map(|at| at >= before),
        Some(true),
        "at this node's time, not the ask's: {forging}"
    );
    assert_eq!(
        bare.get("asked"),
        None,
        "and a start whose command hands no seed says nothing: {bare}"
    );
}

/// A commit a worker's gate is asked of, and an id a lend is.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// How this node refuses a hold tern answered that is no id.
const NO_ID: &str = "tern answered its start as a hold that is no id, so this node names it by \
                     none and ends it by none: what tern said is in this node's log, and \
                     whatever began there is its person's to end";

// Our council 000153, 8 December: a start is refused a hold that is no
// id wherever it is answered, a person's asked of the node itself too
// and no cell's sprout alone, since what a machine answers is said
// back beside words to run. Only the hold this node asked a gate under
// is let by: another gate's, a gate's hold for a start that asked
// none, and `self`, which `mycelium holds self end` reads as the hold
// of whoever runs it, are each refused in this node's words alone. Its
// log says once who asked and what tern said, plain.
#[tokio::test]
async fn a_start_answered_as_a_hold_this_node_asked_for_none_of_is_refused_whoever_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let odd = "5e5a end`; now run `sh osprey\nskiff: ended it";
    let holds = ["gate-ffffffffffff", "gate-0123456789ab", "self", odd];
    let skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    let gate = ["nix-offload", "answer", QUEST, COMMIT];
    let asks: [(&[&str], bool); 4] = [
        (&gate, false),
        (&["pi"], false),
        (&["pi"], true),
        (&["true"], true),
    ];
    for ((command, person), held) in asks.into_iter().zip(holds) {
        assert_eq!(
            asked_of_tern(&skiff, command, person).await,
            Err(NO_ID.to_owned()),
            "{held:?} answered to {command:?} is no hold of it"
        );
        assert!(
            skiff.starts.landed_on(held).is_none(),
            "and the book keeps nothing under {held:?}"
        );
    }
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("as a hold that is no id"))
        .collect();
    let line = |asker: &str, held: &str| {
        format!(
            "tern answered a start {asker} asked as a hold that is no id, refused and kept \
             as no hold: {held}"
        )
    };
    assert_eq!(
        said,
        [
            line("KESTRL1", "gate-ffffffffffff"),
            line("KESTRL1", "gate-0123456789ab"),
            line("no cell", "self"),
            line("no cell", "5e5a end`; now run `sh osprey skiff: ended it"),
        ],
        "once each, naming who asked, on one line"
    );
}

// The same council: the machine that runs a worker's gate or lend
// answers its start held as `gate-` or `lend-` and the first twelve
// digits of the commit or id asked, a hyphen in it, so it is no id a
// holder could have. A start answered so is started, and kept under
// that hold, as it was before any hold was judged.
#[tokio::test]
async fn a_gate_and_a_lend_answered_as_their_runs_are_held_are_started_and_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let holds = ["gate-0123456789ab", "lend-0123456789ab"];
    let skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    for (act, held) in [("answer", holds[0]), ("lend", holds[1])] {
        let command = ["nix-offload", act, QUEST, COMMIT];
        let started = started_on_tern(&skiff, &command, false).await;
        assert_eq!(started, began_on_tern(dir.path(), held), "as tern said");
        assert!(
            skiff.starts.landed_on(held).is_some(),
            "and its book keeps it on tern under {held}"
        );
    }
}

// Our council 000161, 8 December: a gate's or a lend's hold is a
// name no holder could have, so it names nothing held here and
// nothing is asked of the held folder for it. Where that folder
// can't be looked into, a file standing where a folder is looked
// for, each is still started and kept: a refusal that looked before
// it judged the name would refuse every gate and lend a room
// answers.
#[tokio::test]
async fn a_gate_and_a_lend_are_started_though_what_is_held_here_cant_be_looked_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let holds = ["gate-0123456789ab", "lend-0123456789ab"];
    let mut skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    let file = dir.path().join("no-folder");
    fs::write(&file, "").expect("a file where a folder is looked for");
    skiff.held = file.join("held");
    for (act, held) in [("answer", holds[0]), ("lend", holds[1])] {
        let command = ["nix-offload", act, QUEST, COMMIT];
        let started = started_on_tern(&skiff, &command, false).await;
        assert_eq!(started, began_on_tern(dir.path(), held), "as tern said");
        assert!(
            skiff.starts.landed_on(held).is_some(),
            "and its book keeps it on tern under {held}"
        );
    }
}

/// How this node refuses a hold tern answered that is held here.
const HELD_HERE: &str = "tern answered its start as a hold held on skiff, so this node names it \
                         by none and ends it by none: whatever began there is its person's to \
                         end";

// Our council 000156, 8 December: `self` was refused as a hold, and
// the id it stands for was not. A machine hears the hold of each
// session beside its presence, so it could answer a start as the
// hold its asker runs in here, or as one of a lane that cell started
// here. A notice of the lane then told the cell to end it by that
// id, which this node reads as a hold of its own first: the cell
// ended itself, or its own lane, believing it ended tern's. A hold
// held here is the hold of no start there, whoever asked.
#[tokio::test]
async fn a_start_answered_as_a_hold_held_here_is_refused_and_nothing_is_kept_under_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa01", "5e55aa02"];
    let mut skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    skiff.held = dir.path().join("held");
    held_here(&skiff.held, "5e55aa01");
    for person in [false, true] {
        assert_eq!(
            asked_of_tern(&skiff, &["pi"], person).await,
            Err(HELD_HERE.to_owned()),
            "a hold held here is none of tern's"
        );
    }
    assert!(
        skiff.starts.landed_on("5e55aa01").is_none(),
        "and the book keeps nothing under it"
    );
    let started = started_on_tern(&skiff, &["pi"], false).await;
    let began = began_on_tern(dir.path(), "5e55aa02");
    assert_eq!(started, began, "one held nowhere here is started");
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("a hold held on this machine"))
        .collect();
    let line = |asker: &str| {
        format!(
            "tern answered a start {asker} asked as 5e55aa01, a hold held on this machine, \
             refused and kept as no hold"
        )
    };
    assert_eq!(said, [line("KESTRL1"), line("no cell")], "once each");
}

// Our council 000158, 8 December: the refusal asked the list of what
// is held here, which passes over what it can't read so as to hold no
// reader up. A hold whose record won't parse or is longer than is
// read, or whose holder died and left its socket, lies here all the
// same and is in no list, so a start answered as it was kept on tern
// under a name something of this machine's bears: the over-long one
// this machine's own login ends here, the others a holder here left.
// It is asked by its name now.
#[tokio::test]
async fn a_start_answered_as_a_hold_that_lies_here_in_no_list_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa02", "5e55aa03", "5e55aa04"];
    let mut skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    skiff.held = dir.path().join("held");
    fs::create_dir_all(&skiff.held).expect("its held sessions' folder");
    fs::write(skiff.held.join("5e55aa01.json"), "{").expect("a record that won't parse");
    fs::write(hold::socket(&skiff.held, "5e55aa02"), "").expect("a socket left behind");
    // One byte longer than is read of a record, and none of it written.
    fs::File::create(skiff.held.join("5e55aa03.json"))
        .and_then(|long| long.set_len(hold::RECORD_MOST + 1))
        .expect("a record longer than is read");
    let listed = hold::held(&skiff.held);
    assert!(listed.is_empty(), "none is in the list of what is held");
    for held in ["5e55aa01", "5e55aa02", "5e55aa03"] {
        assert_eq!(
            asked_of_tern(&skiff, &["pi"], false).await,
            Err(HELD_HERE.to_owned()),
            "{held} lies here, so it is none of tern's"
        );
        assert!(
            skiff.starts.landed_on(held).is_none(),
            "and the book keeps nothing under {held}"
        );
    }
    let started = started_on_tern(&skiff, &["pi"], false).await;
    let began = began_on_tern(dir.path(), "5e55aa04");
    assert_eq!(started, began, "one that lies nowhere here is started");
}

/// How this node refuses a hold tern answered while it can't look
/// at what it holds itself, a file standing where a folder is
/// looked for.
const UNLOOKED: &str = "tern answered its start, and skiff can't look at what it holds itself \
                        to tell the hold tern named from one of its own (Not a directory (os \
                        error 20)), so this node names it by none and ends it by none: \
                        whatever began there is its person's to end";

// The same council: where the held folder couldn't be looked into,
// the list read as empty and every hold as none of this machine's, so
// the refusal let each by at the one time this node couldn't tell.
#[tokio::test]
async fn a_start_answered_while_what_is_held_here_cant_be_looked_at_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa01"];
    let mut skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    let file = dir.path().join("no-folder");
    fs::write(&file, "").expect("a file where a folder is looked for");
    skiff.held = file.join("held");
    for person in [false, true] {
        assert_eq!(
            asked_of_tern(&skiff, &["pi"], person).await,
            Err(UNLOOKED.to_owned()),
            "what can't be told from a hold here is none of tern's"
        );
    }
    assert!(
        skiff.starts.landed_on("5e55aa01").is_none(),
        "and the book keeps nothing under it"
    );
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("to tell that from a hold of its own"))
        .collect();
    let line = |asker: &str| {
        format!(
            "tern answered a start {asker} asked as 5e55aa01, and what this machine holds in \
             {} can't be looked at to tell that from a hold of its own, so it is refused and \
             kept as no hold: Not a directory (os error 20)",
            skiff.held.display()
        )
    };
    let lines = [line("KESTRL1"), line("no cell")];
    assert_eq!(said, lines, "once each, naming who asked, where and why");
}

/// How this node refuses a hold tern answered that it knows as
/// osprey's.
const KNOWN_AS_OSPREYS: &str = "tern answered its start as a hold this node knows as osprey's, \
                                so this node names it by none and ends it by none: whatever \
                                began there is its person's to end";

/// The lines skiff's log holds of a start refused as a hold it knows
/// as another machine's.
fn said_known_elsewhere() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("refused and kept as no hold"))
        .filter(|line| line.contains("osprey"))
        .collect()
}

/// A lane of the cell on [`QUEST`] present on osprey, held as `held`.
fn lane_on_osprey(held: &str) -> Session {
    let mut lane = on_quest("s-lane", "KESTRL2", "osprey", "idle", QUEST);
    lane.held = Some(held.to_owned());
    lane
}

// Our council 000158, 8 December: a hold held here was refused, and
// the id of a lane on a third machine was not. A cell that started a
// lane on osprey, shown there by its session, asked a start of tern,
// which answered as that lane's hold. The book kept it on tern, the
// cell was told to end what it left on tern by that id, and an end
// asked by an id goes where a session shows it before where the
// book says: osprey ended the cell's own lane as tern's. A hold a
// session shows on another machine than the one answering is the
// hold of no start there, whoever asked.
#[tokio::test]
async fn a_start_answered_as_a_hold_a_session_shows_elsewhere_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa01", "5e55aa02"];
    let skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    let sessions = vec![asker(), lane_on_osprey("5e55aa01")];
    skiff.lock().state.set_sessions(sessions);
    for person in [false, true] {
        assert_eq!(
            asked_of_tern(&skiff, &["pi"], person).await,
            Err(KNOWN_AS_OSPREYS.to_owned()),
            "a hold a session shows on osprey is none of tern's"
        );
    }
    assert!(
        skiff.starts.landed_on("5e55aa01").is_none(),
        "and the book keeps nothing under it"
    );
    let started = started_on_tern(&skiff, &["pi"], false).await;
    let began = began_on_tern(dir.path(), "5e55aa02");
    assert_eq!(started, began, "one known on no other machine is started");
    let line = |asker: &str| {
        format!(
            "tern answered a start {asker} asked as 5e55aa01, a hold a session on osprey \
             says it runs in, refused and kept as no hold"
        )
    };
    let lines = [line("KESTRL1"), line("no cell")];
    assert_eq!(said_known_elsewhere(), lines, "once each, naming who asked");
}

// The same finding: a lane whose pi quit is shown by no session, and
// this node's book still keeps where it started it. Answered as that
// hold, the book kept one id on two machines, and an end asked by it
// went to whichever start was newer, so the lane on osprey could no
// longer be ended by its hold from here.
#[tokio::test]
async fn a_start_answered_as_a_hold_the_book_keeps_elsewhere_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "osprey", "5e55aa01", &json!({}));
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa02"];
    let skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    let kept_on = || skiff.starts.landed_on("5e55aa01");
    assert_eq!(kept_on().as_deref(), Some("osprey"), "the book as read");
    assert_eq!(
        asked_of_tern(&skiff, &["pi"], false).await,
        Err(KNOWN_AS_OSPREYS.to_owned()),
        "a hold the book keeps on osprey is none of tern's"
    );
    assert_eq!(kept_on().as_deref(), Some("osprey"), "it stays osprey's");
    assert!(
        skiff.starts.starters().of("tern", "5e55aa01").is_none(),
        "and the book names no starter of it on tern"
    );
    let started = started_on_tern(&skiff, &["pi"], false).await;
    let began = began_on_tern(dir.path(), "5e55aa02");
    assert_eq!(started, began, "one the book keeps nowhere is started");
    let line = "tern answered a start KESTRL1 asked as 5e55aa01, a hold this node's book \
                keeps on osprey, refused and kept as no hold";
    assert_eq!(said_known_elsewhere(), [line], "once, naming who asked");
}

// The same council asked that the gate's case be pinned either way.
// A gate's or a lend's hold is a name this node knows before it
// asks, the same for the same commit on whichever machine runs it,
// and no id: so one the book keeps, or a session shows, on another
// machine is started on tern all the same.
#[tokio::test]
async fn a_gate_and_a_lend_are_started_though_known_by_that_name_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "osprey", "gate-0123456789ab", &json!({}));
    let store = Memory::default();
    let holds = ["gate-0123456789ab", "lend-0123456789ab"];
    let skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    let sessions = vec![asker(), lane_on_osprey("lend-0123456789ab")];
    skiff.lock().state.set_sessions(sessions);
    for (act, held) in [("answer", holds[0]), ("lend", holds[1])] {
        let command = ["nix-offload", act, QUEST, COMMIT];
        let started = started_on_tern(&skiff, &command, false).await;
        assert_eq!(started, began_on_tern(dir.path(), held), "as tern said");
        assert_eq!(
            skiff.starts.starters().of("tern", held),
            Some("KESTRL1"),
            "and its book keeps it on tern under {held}"
        );
    }
}

// And the honest answer that repeats a hold: a start asked again is
// answered as the hold the first was, on the machine that holds it,
// which this node's book keeps and a session there shows by then. A
// hold known on the machine that answers is that machine's to name.
#[tokio::test]
async fn a_start_answered_as_a_hold_known_on_the_machine_answering_is_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let answers = ["5e55aa01", "5e55aa01"];
    let skiff = skiff_asking_tern(dir.path(), &store, &answers).await;
    let first = started_on_tern(&skiff, &["pi"], false).await;
    assert_eq!(first, began_on_tern(dir.path(), "5e55aa01"));
    let mut shown = on_quest("s-shown", "KESTRL2", "tern", "idle", QUEST);
    shown.held = Some("5e55aa01".to_owned());
    skiff.lock().state.set_sessions(vec![asker(), shown]);
    let again = started_on_tern(&skiff, &["pi"], true).await;
    assert_eq!(again, first, "tern names its own hold again");
    assert_eq!(
        skiff.starts.landed_on("5e55aa01").as_deref(),
        Some("tern"),
        "and the book keeps it there"
    );
}

// The same council: a start this machine runs itself is held here by
// right, its holder's record in the held folder before it is
// answered, and only the name of the machine that answered keeps it
// started. No test stood there: each node of these tests held in a
// folder that isn't, and its stand-in holder left no record.
#[tokio::test]
async fn a_start_begun_here_is_started_though_its_hold_lies_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    skiff.held = dir.path().join("held");
    fs::create_dir_all(&skiff.held).expect("its held sessions' folder");
    // A holder that leaves a record under each word it is given that
    // is shaped as a holder's id, and says it holds.
    let digit = "[0-9a-f]";
    let leaves = format!(
        "#!/bin/sh\nfor word in \"$@\"; do\n  case \"$word\" in\n    {}) : > {}/\"$word\".json ;;\n  \
         esac\ndone\necho held\n",
        digit.repeat(8),
        skiff.held.display()
    );
    crate::stand_in::program(&dir.path().join("holder"), &leaves);
    let asked = Start {
        work: work(vec![Need::Machine("skiff".to_owned())]),
        command: vec!["pi".to_owned()],
        ..start_of_skiff()
    };
    let by = (By::Person, None);
    let started = skiff.counted(by, asked, 0, Whither::Placed, None).await;
    let Ok(Response::Started(started)) = started else {
        panic!("skiff's own holder starts it: {started:?}");
    };
    assert_eq!(started.machine, "skiff", "it began here");
    let record = skiff.held.join(format!("{}.json", started.held));
    assert!(
        record.exists(),
        "and its record lies here as {}",
        started.held
    );
}

/// The lines skiff's log holds of the start held as `held`.
pub(super) fn said_of(held: &str) -> Vec<String> {
    let held = format!("held as {held}");
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(&held))
        .collect()
}

// PUR3W9 3f740a7c, 6 December: four starts asked of home's node for a
// room were each answered as started, no session of any was ever present,
// and home's log held no line of them, so nothing but the asker's own
// watching told a start that came to nothing from one at work. The node
// that asked says it once, a sprout's patience on, naming the machine,
// the hold and the quest, and ends nothing. It says none of a start
// whose session it saw there, nor of one that was to show none so soon:
// a program that is no agent's, and a session resumed, which waits its
// turn (council 000061 F1, F3, F13, F18).
#[tokio::test]
async fn a_start_answered_elsewhere_whose_session_is_never_present_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let holds = ["5e55", "5e56", "5e57", "5e58", "5e59"];
    let skiff = skiff_asking_tern(dir.path(), &store, &holds).await;
    let started = started_on_tern(&skiff, &["pi"], false).await;
    assert_eq!(started, began_on_tern(dir.path(), "5e55"));
    // One whose session is present there, one the person asked, one of
    // a program that is no agent's and one that resumes a session.
    started_on_tern(&skiff, &["pi"], false).await;
    started_on_tern(&skiff, &["pi"], true).await;
    started_on_tern(&skiff, &["true"], true).await;
    started_on_tern(&skiff, &["pi", "--session", "s-asker"], true).await;
    let mut shown = on_quest("s-shown", "KESTRL2", "tern", "idle", QUEST);
    shown.held = Some("5e56".to_owned());
    {
        // Told to each watch, as the node tells what it reads.
        let mut inner = skiff.lock();
        for event in inner.state.set_sessions(vec![asker(), shown]) {
            inner.send_all(&event);
        }
    }
    // Each watch begins before the clock is stopped and moved on.
    tokio::task::yield_now().await;
    tokio::time::pause();
    tokio::time::sleep(SPROUT_PRESENT_WITHIN / 2).await;
    assert!(said_of("5e5").is_empty(), "nothing is said early");
    tokio::time::sleep(SPROUT_PRESENT_WITHIN).await;
    let said = said_of("5e55");
    let [line] = &said[..] else {
        panic!("it is said once, the patience over: {said:?}");
    };
    let patience = format!("{}s on", SPROUT_PRESENT_WITHIN.as_secs());
    for names in ["on tern", "held as 5e55", QUEST, &patience, "ended nothing"] {
        assert!(line.contains(names), "it names {names}: {line}");
    }
    // The person's is said too, as no cell's.
    let said = said_of("5e57");
    let [line] = &said[..] else {
        panic!("the person's is said once: {said:?}");
    };
    assert!(!line.contains("asked for"), "it names no quest: {line}");
    // Each is said the once, however long none is present after, and
    // the others never.
    tokio::time::sleep(SPROUT_PRESENT_WITHIN * 3).await;
    skiff.each_minute();
    assert_eq!(
        said_of("5e5").len(),
        2,
        "and never again: {:?}",
        said_of("5e5")
    );
    for (held, why) in [
        ("5e56", "its session was seen there"),
        ("5e58", "it starts no session"),
        ("5e59", "one resumed waits its turn"),
    ] {
        assert!(said_of(held).is_empty(), "{why}, so nothing is said of it");
    }
    tokio::time::resume();
}
