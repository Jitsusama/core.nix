//! The fence a lane sprouted below its own hold declares on a room
//! whose node was started as a machine's a person may work at, as
//! every room's is while none runs unattended: the room's agent
//! fence where the node reads for itself the machine that made it,
//! or where the machine declares itself a worker whose strict fence
//! holds no session of the agent's; and strict, or refused in words,
//! wherever neither holds, the agent fence opens something of the
//! person's, or the hold wasn't started looser than strict by the
//! node's word, with the log saying which.

use super::super::super::super::Shared;
use super::beside::{a_machine, fenced_by, skiff_beside_machines, sprouts};
use super::*;
use crate::declared::{Declared, Kind};
use crate::share::exchange::Places;

/// What a node refuses a strict start with where its machine declares
/// that the strict fence holds no session of the agent's.
const HOLDS_NONE: &str = "strictly fenced: it declares that no agent's session starts";

/// Skiff as [`a_machine`] stands it in `dir`, a worker by what it
/// declares, but with its node started as any machine's is, not as
/// one no person works on. Its node, and the file its stand-in
/// holder keeps what it was given in.
fn skiff(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let (mut machine, given, _) = a_machine(dir, "skiff");
    machine.processes = Arc::new(machine.processes.kernel().clone());
    declares(&machine, |said| said.costs_money = true);
    (machine, given)
}

/// Has `machine` declare what `saying` makes of what it declares now.
fn declares(machine: &Shared<Memory>, saying: impl FnOnce(&mut Declared)) {
    let mut said = crate::declared::read(&machine.declared).expect("it declares");
    saying(&mut said);
    fs::write(&machine.declared, serde_json::to_vec(&said).expect("JSON")).expect("it is declared");
}

/// Has `machine` keep, in the folder answered, a record laid as it was
/// made that kestrel made it.
fn kestrel_made(machine: &mut Shared<Memory>, dir: &Path) -> PathBuf {
    let state = dir.join("state");
    fs::create_dir_all(&state).expect("the shares' state");
    fs::write(state.join("made-by"), "kestrel").expect("who made the room");
    machine.shares = Some(Arc::new(Places {
        quests: dir.join("quests"),
        scratch: dir.join("scratch"),
        home: dir.join("home"),
        state: state.clone(),
    }));
    state
}

/// Has `machine` declare that its strict fence holds no session of the
/// agent's, as a room's image does, its agent fence saying no such
/// thing.
fn strict_holds_no_agent(machine: &Shared<Memory>) {
    declares(machine, |said| {
        let fences = said.fence.as_mut().expect("its fences");
        fences
            .get_mut(&Kind::Strict)
            .expect("a strict fence")
            .holds_no_agent = true;
    });
}

/// The fence `machine` begins a lane in that this process sprouts below
/// its own hold, by what its stand-in holder kept in `given`, or why
/// it began none.
async fn sprouts_below(machine: &Shared<Memory>, given: &Path) -> Result<&'static str, String> {
    // What an earlier lane was given says nothing of this one.
    let _ = fs::remove_file(given);
    sprouts(machine, json!({"words": ["hello"]})).await?;
    Ok(fenced_by(given).expect("its holder says its fence"))
}

// Joel's seats, 8 December 2026: a seat on a room sprouted a lane
// below itself, was answered "Sprouted", and the lane never stood.
// No node runs unattended yet, so the room's node declared the lane
// strict, and a room's image starts no session strict: its launcher
// ended 64 with words only the room's own log kept. A room is told
// from a machine a person works at by more than how its node was
// started: its node reads for itself the machine that made it.
#[tokio::test]
async fn a_sprout_below_its_hold_on_a_machine_its_maker_made_begins_at_its_fence_level() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given) = skiff(dir.path());
    kestrel_made(&mut machine, dir.path());
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=fence"),
        "on a room its node reads kestrel made, started as any machine's is"
    );
}

// The same seats: few rooms keep a record of their maker, laid by a
// hand. Every room's image comes to declare that its strict fence
// holds no session of the agent's, so a strict lane there is refused
// every time, in words now. Its asker's hold is already looser than
// strict by the node's own word, and the agent fence opens nothing,
// so the lane begins at its asker's level rather than nowhere.
#[tokio::test]
async fn a_sprout_below_its_hold_begins_at_its_fence_level_where_strict_holds_no_agent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given) = skiff(dir.path());
    strict_holds_no_agent(&machine);
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=fence"),
        "on a machine that keeps no record of its maker and says strict holds no agent"
    );
}

// Our council 000132, 8 December 2026: that a strict fence holds no
// agent's session is any machine's to say whose strict sandbox is too
// tight for one, a person's own among them, and as first written the
// word alone told a room. On a machine declaring itself no worker a
// lane below a fenced hold began in the agent fence, among that
// person's things. It tells a room only beside a worker's
// declaration: anywhere else the lane is refused in words, as it was.
#[tokio::test]
async fn a_sprout_below_its_hold_is_refused_where_no_worker_says_strict_holds_no_agent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given) = skiff(dir.path());
    declares(&machine, |said| said.costs_money = false);
    strict_holds_no_agent(&machine);
    let refused = sprouts_below(&machine, &given)
        .await
        .expect_err("on a machine that declares itself no worker");
    assert!(refused.contains(HOLDS_NONE), "{refused}");
    assert!(!given.exists(), "and nothing began there");
}

// The same council: a lane held strict said nowhere which bar held
// it, and where the strict fence holds none the refusal that follows
// names that fence alone and sends its asker to another machine. So
// a hold whose fence was never said, an agent fence that gained a
// secret and a machine no word tells a room read alike to the seat
// and to whoever read the room's log. The log says which.
#[tokio::test]
async fn the_log_says_which_bar_held_a_lane_below_its_hold_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given) = skiff(dir.path());
    strict_holds_no_agent(&machine);
    opens_a_secret(&machine, true);
    let _ = sprouts_below(&machine, &given).await;
    opens_a_secret(&machine, false);
    let said = machine.held.join("5e551011.fenced");
    fs::remove_file(&said).expect("its fence is said no more");
    let _ = sprouts_below(&machine, &given).await;
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Fence).expect("said fenced");
    declares(&machine, |said| said.costs_money = false);
    let _ = sprouts_below(&machine, &given).await;
    let logged = crate::lines::said();
    for why in [
        "a lane sprouted below 5e551011 is declared strict: the agent fence skiff declares opens",
        "a lane sprouted below 5e551011 is declared strict: this node said no fence it started",
        "a lane sprouted below 5e551011 is declared strict: no word of skiff or its node tells",
    ] {
        assert!(
            logged.iter().any(|line| line.contains(why)),
            "the log says {why:?}: {logged:?}"
        );
    }
}

/// Has `machine`'s agent fence open a secret of the person's, or none
/// once more.
fn opens_a_secret(machine: &Shared<Memory>, opens: bool) {
    declares(machine, |said| {
        let fences = said.fence.as_mut().expect("its fences");
        let agents = fences.get_mut(&Kind::Fence).expect("an agent fence");
        agents.secrets.clear();
        if opens {
            agents.secrets.insert("a-key".to_owned());
        }
    });
}

// The reading that tells a room is the one a node grants its maker's
// relay on, never the one that only denies: a record it shares
// nothing to keep, kept on the first word of an end that said it made
// this machine, missing, or past reading, and a declaration that is
// no worker's, each leave the lane strict, as on any machine a person
// may work at.
#[tokio::test]
async fn a_sprout_below_its_hold_is_strict_where_its_node_reads_no_maker_for_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given) = skiff(dir.path());
    let strict = Ok("FENCED=strict");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "sharing nothing, so keeping no record of its maker"
    );
    let state = kestrel_made(&mut machine, dir.path());
    let (record, mark) = (state.join("made-by"), state.join("said-made-by"));
    fs::write(&mark, "kestrel").expect("the mark is left");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "its record kept on the first word of an end that said it made it"
    );
    fs::remove_file(&mark).expect("the mark is taken away");
    fs::remove_file(&record).expect("the record is taken away");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "keeping no record of its maker"
    );
    fs::create_dir(&record).expect("a folder where the record goes");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "its record past reading"
    );
    fs::remove_dir(&record).expect("the folder is taken away");
    fs::write(&record, "kestrel").expect("who made the room");
    declares(&machine, |said| said.costs_money = false);
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "declaring itself no worker"
    );
}

// Neither word of a room makes a lane looser than its asker's hold
// or lets it into a fence that opens something of the person's:
// where the node reads its maker the lane is strict, as it was where
// no person works.
#[tokio::test]
async fn a_sprout_below_its_hold_on_a_machine_its_maker_made_is_no_looser_than_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given) = skiff(dir.path());
    kestrel_made(&mut machine, dir.path());
    let strict = Ok("FENCED=strict");
    opens_a_secret(&machine, true);
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "where the agent fence opens a secret"
    );
    opens_a_secret(&machine, false);
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=fence"),
        "and in the agent fence once it opens none, so what follows holds it"
    );
    fs::remove_file(machine.held.join("5e551011.fenced")).expect("its fence is said no more");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "from a hold whose fence was never said"
    );
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
    assert_eq!(
        sprouts_below(&machine, &given).await,
        strict,
        "from a hold started strict"
    );
}

// Where the strict fence holds no session of the agent's, a lane
// that may not begin in the agent fence begins nowhere and its asker
// reads why: the machine's word that strict starts none never lets a
// lane into a fence that opens a secret, or makes it looser than a
// hold the node didn't say it started looser than strict.
#[tokio::test]
async fn a_sprout_below_its_hold_is_refused_where_strict_holds_none_and_it_may_be_no_looser() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given) = skiff(dir.path());
    strict_holds_no_agent(&machine);
    opens_a_secret(&machine, true);
    let refused = sprouts_below(&machine, &given)
        .await
        .expect_err("where the agent fence opens a secret");
    assert!(refused.contains(HOLDS_NONE), "{refused}");
    assert!(!given.exists(), "and nothing began");
    opens_a_secret(&machine, false);
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=fence"),
        "and in the agent fence once it opens none, so what follows holds it"
    );
    fs::remove_file(machine.held.join("5e551011.fenced")).expect("its fence is said no more");
    let refused = sprouts_below(&machine, &given)
        .await
        .expect_err("from a hold whose fence was never said");
    assert!(refused.contains(HOLDS_NONE), "{refused}");
    assert!(!given.exists(), "and nothing began");
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
    let refused = sprouts_below(&machine, &given)
        .await
        .expect_err("from a hold started strict");
    assert!(refused.contains(HOLDS_NONE), "{refused}");
    assert!(!given.exists(), "and nothing began");
}

// Both words of a room stand behind the same bars, so neither lets a
// lane below past one: a hold whose fence another account may say,
// sessions that run as the node's own account, and an agent fence
// that opens a forge each leave the lane strict where the node reads
// its maker, and refused where the strict fence holds none.
#[tokio::test]
async fn neither_word_of_a_machine_lets_a_lane_below_past_a_bar_on_its_hold_or_its_fence() {
    use std::os::unix::fs::PermissionsExt as _;
    for by_its_maker in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut machine, given) = skiff(dir.path());
        if by_its_maker {
            kestrel_made(&mut machine, dir.path());
        } else {
            strict_holds_no_agent(&machine);
        }
        let held = |began: Result<&'static str, String>, why: &str| match began {
            Ok(fence) if by_its_maker => assert_eq!(fence, "FENCED=strict", "{why}"),
            Err(said) if !by_its_maker => assert!(said.contains(HOLDS_NONE), "{why}: {said}"),
            other => panic!("{why}, by its maker {by_its_maker}: {other:?}"),
        };
        let agents = Ok("FENCED=fence");
        assert_eq!(sprouts_below(&machine, &given).await, agents, "a room");
        let said = machine.held.join("5e551011.fenced");
        fs::set_permissions(&said, fs::Permissions::from_mode(0o666)).expect("open to all");
        held(
            sprouts_below(&machine, &given).await,
            "from a hold whose fence anyone may say",
        );
        fs::remove_file(&said).expect("it goes");
        crate::hold::say_fenced(&machine.held, "5e551011", Kind::Fence).expect("said fenced");
        assert_eq!(sprouts_below(&machine, &given).await, agents, "said anew");
        machine.starts_apart = false;
        held(
            sprouts_below(&machine, &given).await,
            "where sessions run as the node's own account",
        );
        machine.starts_apart = true;
        assert_eq!(sprouts_below(&machine, &given).await, agents, "apart again");
        declares(&machine, |said| {
            let fences = said.fence.as_mut().expect("its fences");
            let doors = fences.get_mut(&Kind::Fence).expect("an agent fence");
            doors.forges.insert("github".to_owned());
        });
        held(
            sprouts_below(&machine, &given).await,
            "where the agent fence opens a forge",
        );
    }
}

// It is the strict fence's own word that is read. A machine saying
// it of its agent fence alone says nothing of its strict one, so its
// lane is no looser than it was. One declaring what can't be read
// starts no lane at all: an agent fence nobody can read opens what
// it may, so the lane is held strict before any word of a room is
// asked for, and no launcher is read to start it.
#[tokio::test]
async fn a_sprout_below_its_hold_is_strict_where_the_strict_fence_says_no_such_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given) = skiff(dir.path());
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=strict"),
        "on a machine that says the word of no fence"
    );
    declares(&machine, |said| {
        let fences = said.fence.as_mut().expect("its fences");
        fences
            .get_mut(&Kind::Fence)
            .expect("an agent fence")
            .holds_no_agent = true;
    });
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=strict"),
        "on a machine that says it of its agent fence alone"
    );
    fs::write(&machine.declared, "{").expect("a declaration past reading");
    let refused = sprouts_below(&machine, &given)
        .await
        .expect_err("a declaration past reading");
    assert!(
        refused.contains("declares no way to run a command as its strictly fenced sessions run"),
        "{refused}"
    );
    assert!(!given.exists(), "and nothing began");
}

// The person, 11 December 2026: a session on a room, told to spread
// its work as cells, named its own room for one and was refused as
// naming no room beside it, where the same ask naming no machine
// began on that very room; refused three ways, it ran helpers inside
// itself. A sprout begins on its asker's own room where it names
// none, so one naming that room says the same thing and is taken so.
#[tokio::test]
async fn a_sprout_naming_its_own_worker_machine_begins_there_as_one_naming_none_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = a_machine(dir.path(), "skiff");
    let book = dir.path().join("mycelium").join("starts.jsonl");
    let named = json!({"words": ["hello"], "on": "skiff"});
    let sprouted = sprouts(&skiff, named)
        .await
        .expect("a sprout naming its own room begins there");
    assert_eq!(
        sprouted.machine, "skiff",
        "begun on the room it named, which is its own"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "at the room's fence level, as one naming no machine begins"
    );
    let kept = fs::read_to_string(&book).expect("a book");
    let line: Value = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["held"] == json!(sprouted.held))
        .expect("the book keeps its start");
    assert_eq!(
        (&line["by"], &line["sprouted_from"]),
        (&json!({"Agent": "fence"}), &json!("5e551011")),
        "booked a sprout of its asker's hold, as one naming no machine is: {line}"
    );
    // A folder within its asker's tree is named with it as with none.
    fs::remove_file(&given).expect("what the first was given goes");
    let within = json!({"words": ["hello"], "on": "skiff", "folder": "."});
    let sprouted = sprouts(&skiff, within)
        .await
        .expect("its own room and a folder within its tree");
    assert_eq!(
        (sprouted.machine.as_str(), given.exists()),
        ("skiff", true),
        "begun here too, where a room beside takes no folder"
    );
}

// A zone is cut a tree only by a room beside the asker's, so one named
// with the asker's own room, or with none, begins nothing. Each
// refusal named no ask that does begin a lane; it now ends with one:
// the zone left out, which begins here.
#[tokio::test]
async fn a_zone_named_where_none_is_cut_is_refused_saying_the_ask_that_begins_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    // A link reaches tern, the one room beside skiff a zone may name.
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    let own = json!({"words": ["hello"], "on": "skiff", "zone": "areas/rows"});
    let refused = sprouts(&machine, own)
        .await
        .expect_err("its own room, a zone");
    assert!(
        refused.contains("it is this machine, which cuts no tree for a zone")
            && refused.contains("leave the zone out and the lane begins here")
            && refused.ends_with("it could be tern"),
        "its own room with a zone is refused saying the ask that begins here, and the room \
         a zone may be named with: {refused}"
    );
    let none = json!({"words": ["hello"], "zone": "areas/rows"});
    let refused = sprouts(&machine, none).await.expect_err("no room, a zone");
    assert!(
        refused.contains("only on a room beside skiff")
            && refused.contains("leave the zone out and the lane begins here"),
        "a zone with no room is refused saying the ask that begins here: {refused}"
    );
    assert!(
        !given.exists() && tern.lock().expect("what tern was asked").is_empty(),
        "and neither began a lane, here or on the room beside"
    );
}

// A session may ask for a lane stricter than itself, as one that
// studies what a strict cell can reach does. The word only tightens:
// where its hold's lane would begin in the agent fence, a sprout
// that asks for the strict one is declared strict.
#[tokio::test]
async fn a_sprout_below_its_hold_that_asks_for_the_strict_fence_is_declared_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given) = skiff(dir.path());
    kestrel_made(&mut machine, dir.path());
    assert_eq!(
        sprouts_below(&machine, &given).await,
        Ok("FENCED=fence"),
        "saying no fence, the lane begins at its hold's level"
    );
    let _ = fs::remove_file(&given);
    let asked = json!({"words": ["hello"], "fence": "strict"});
    let began = sprouts(&machine, asked).await.map(|_| fenced_by(&given));
    assert_eq!(
        began,
        Ok(Some("FENCED=strict")),
        "asking for the strict fence, the lane is declared strict"
    );
}

// The word only tightens, so any fence but the strict one is no word
// a sprout says: it is refused before its asker's hold is read, in
// words that end on what to do, and nothing begins.
#[tokio::test]
async fn a_sprout_that_asks_for_any_fence_but_the_strict_one_is_refused_and_nothing_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given) = skiff(dir.path());
    kestrel_made(&mut machine, dir.path());
    for other in ["fence", "none", ""] {
        let asked = json!({"words": ["hello"], "fence": other});
        let refused = sprouts(&machine, asked)
            .await
            .expect_err("a fence that could loosen a lane");
        assert!(
            refused.starts_with("skiff starts a sprout in the strict fence or in its asker's")
                && refused.ends_with("ask again with --fence strict or without the option"),
            "{other:?} is refused saying the one fence a sprout asks for: {refused}"
        );
        assert!(
            refused.len() - "skiff".len() + 34 <= 240,
            "in 240 letters at most on a machine named in 34: {refused}"
        );
        assert!(!given.exists(), "{other:?} begins nothing on skiff");
    }
}

// A strict lane begins in no tree a machine beside cuts, so a sprout
// that asks for the strict fence and names one is refused as a
// strict hold's is, and that machine is asked nothing.
#[tokio::test]
async fn a_sprout_that_asks_for_the_strict_fence_on_a_machine_beside_is_refused_unasked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows", "fence": "strict"});
    let refused = sprouts(&machine, asked)
        .await
        .expect_err("a strict lane on a machine beside");
    assert!(
        refused.starts_with("its sprout asks for the strict fence, so its lane would be strict")
            && refused.ends_with("5e551011 sprouts nothing beside skiff, only below itself"),
        "it is refused for what it asked, saying where it may sprout: {refused}"
    );
    assert!(
        !given.exists() && tern.lock().expect("what tern was asked").is_empty(),
        "and no lane began, here or on tern"
    );
}
