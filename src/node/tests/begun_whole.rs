//! Every session a boot ended, begun at the node's first look, by
//! the agent its machine declares.
//!
//! On 10 December 2026 the person's laptop booted with twenty-eight
//! sessions held, and its node began none of them; he reopened each
//! by hand. Two things kept them down. A look began three and a
//! line refused for good spent a turn, so the sixteenth was due nine
//! minutes in. And every line was refused for good: the laptop
//! declares its agent by a path in the store, and in another realm
//! by a name that isn't `pi`, and the node judged the command it
//! built itself as an asker's, by its program word. No room showed
//! it, since each declares plain `pi`. These hold the node to
//! beginning every session at its first look, one after another,
//! by the program its machine declares, and to saying what a line
//! that waits is waiting on.

use super::begins_again::{
    asked, begun, booted, judged, left_by_a_boot, line, looks_and_begins_none,
};
use super::*;

/// Has skiff declare `agent` as what a session of its realm starts
/// with.
fn declares_agent(skiff: &Shared<Memory>, agent: &str) {
    begun_later::declares(skiff, |said| {
        said.agents.insert(skiff.realm.clone(), agent.to_owned());
    });
}

/// What the holder is given for a session that ran in the agent
/// fence on a model and for one that ran in none, on a machine that
/// declares `agent`, or none: each word but the hold's id, with the
/// folder the node works in read as `DIR`.
async fn given_declaring(agent: Option<&str>) -> Vec<Vec<String>> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    if let Some(agent) = agent {
        declares_agent(&skiff, agent);
    }
    let fenced = json!({"since": "2026-12-09T01:00:00Z", "ran": "fence",
                        "flags": ["--model", "anthropic/claude-opus-5"]});
    left_by_a_boot(&skiff, dir.path(), "d1", ("s-fenced", "LANE01"), &fenced);
    let open = json!({"since": "2026-12-09T03:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "d3", ("s-open", "LANE03"), &open);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 2).await;
    let here = dir.path().display().to_string();
    let plain = |words: Vec<String>| {
        let id = given_after(&words, "--id").to_owned();
        (words.into_iter())
            .filter(|word| *word != id)
            .map(|word| word.replace(&here, "DIR"))
            .collect()
    };
    given.into_iter().map(plain).collect()
}

// The laptop's own declaration: a path in the store in one realm, a
// name that isn't `pi` in another. Each kept session is begun by
// that very program, and the holder is given word for word what it
// is given where the machine declares plain `pi`, the program
// aside: the same launcher, fence, folder and model, so a session
// comes back no looser and no stricter than on a room.
#[tokio::test]
async fn a_session_is_begun_again_by_the_agent_its_machine_declares_whatever_names_it() {
    let plain = given_declaring(None).await;
    for agent in ["/nix/store/vngi61n4-pi-windowed-1.6.1/bin/pi", "pi-claude"] {
        let given = given_declaring(Some(agent)).await;
        assert_eq!(given.len(), 2, "both are begun where it declares {agent}");
        for (given, plain) in given.iter().zip(&plain) {
            let at = (given.iter().position(|word| word == "--session")).expect("a resume");
            assert_eq!(given[at - 1], agent, "by the program declared: {given:?}");
            let mut as_pi = given.clone();
            as_pi[at - 1] = "pi".to_owned();
            assert_eq!(&as_pi, plain, "and otherwise as where it declares pi");
        }
    }
}

// A look begins every session the boot ended, one after another: a
// machine that held five has all five begun at its node's first
// look, the longest held first, with no look between.
#[tokio::test]
async fn every_session_a_boot_ended_is_begun_at_the_first_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    for hour in 1..=5 {
        let more = json!({"since": format!("2026-12-09T0{hour}:00:00Z"), "ran": "none"});
        let (id, session) = (format!("b{hour}"), format!("s-{hour}"));
        left_by_a_boot(
            &skiff,
            dir.path(),
            &id,
            (&session, &format!("LANE0{hour}")),
            &more,
        );
    }
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 5).await;
    let order: Vec<&str> = (given.iter())
        .map(|given| given_after(given, "--session"))
        .collect();
    assert_eq!(order, ["s-1", "s-2", "s-3", "s-4", "s-5"], "at one look");
    asked(dir.path(), "b5").await;
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and the next look begins none"
    );
}

// A line refused for good costs no other its turn: four whose
// session is no plain id, held longer than one that is, are each
// refused at the first look, and that look begins the fifth.
#[tokio::test]
async fn a_line_refused_for_good_costs_no_other_its_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    for hour in 1..=4 {
        let more = json!({"since": format!("2026-12-09T0{hour}:00:00Z"), "ran": "none"});
        let (id, session) = (format!("u{hour}"), format!("s.no.{hour}"));
        left_by_a_boot(
            &skiff,
            dir.path(),
            &id,
            (&session, &format!("LANE0{hour}")),
            &more,
        );
    }
    let good = json!({"since": "2026-12-09T05:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u5", ("s-good", "LANE05"), &good);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(given_after(&given[0], "--session"), "s-good");
    for hour in 1..=4 {
        let again = asked(dir.path(), &format!("u{hour}")).await;
        let why = again["why"].as_str().unwrap_or_default();
        assert!(
            why.contains("names no session by an id's letters alone") && again["waits"] == 0,
            "each of the four is refused for good at that look: {again}"
        );
    }
}

// A line keeps a model's word with a comma, which a list of models
// may hold; pi's bare resume takes one model's plain name. Such a
// line is refused for its model, in words that name it, and never
// as one that names no session.
#[tokio::test]
async fn a_line_whose_model_is_no_plain_name_is_refused_for_its_model() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let listed = json!({"ran": "none", "flags": ["--model", "opus,sonnet"]});
    left_by_a_boot(&skiff, dir.path(), "c1", ("s-listed", "LANE01"), &listed);
    skiff.settle_carries();
    let again = asked(dir.path(), "c1").await;
    let why = again["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("opus,sonnet") && why.contains("model") && !why.contains("no session"),
        "refused for the model its line keeps: {again}"
    );
    assert!(!dir.path().join("given").exists(), "so nothing is started");
}

// A line the node hasn't asked yet is told as waiting, and says what
// it waits on: the node's next look where nothing holds it back,
// and the memory this machine is short of where a look found that.
#[tokio::test]
async fn a_line_not_asked_yet_is_told_with_what_it_waits_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let procs = dir.path().join("proc");
    fs::create_dir_all(&procs).expect("the kernel's folder");
    let meminfo = "MemTotal:       1000000 kB\nMemAvailable:   199999 kB\n";
    fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    skiff.processes = Arc::new(Processes::Folder(procs));
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-waits", "LANE01"), &none);
    let told = |skiff: &Shared<Memory>| {
        let rows = skiff.holds_kept_told().expect("it tells what it keeps");
        let row = (rows.iter().find(|row| row.session == "s-waits")).expect("its row");
        let why = row.again.as_ref().and_then(|again| again["why"].as_str());
        (row.state.clone(), why.unwrap_or_default().to_owned())
    };
    let (state, why) = told(&skiff);
    assert!(
        state == "waits" && why.contains("hasn't asked it yet"),
        "before any look it waits on the node's look: {state}, {why}"
    );
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "none is begun with under a fifth of its memory free"
    );
    let (state, why) = told(&skiff);
    assert!(
        state == "waits" && why.contains("under a fifth of its memory free"),
        "after a look that found memory short it waits on that: {state}, {why}"
    );
}

/// Has skiff read its kernel's words of memory from `dir`, which
/// say `free` of `total` kB are free.
fn reads_memory(skiff: &mut Shared<Memory>, dir: &Path, free: u64, total: u64) {
    let procs = dir.join("proc");
    fs::create_dir_all(&procs).expect("the kernel's folder");
    let meminfo = format!("MemTotal:       {total} kB\nMemAvailable:   {free} kB\n");
    fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    skiff.processes = Arc::new(Processes::Folder(procs));
}

/// Lays five lines an earlier boot left in `dir`, of the holds `m1`
/// to `m5` and the sessions `s-1` to `s-5`, the longest held first.
fn five_left(skiff: &Shared<Memory>, dir: &Path) {
    for hour in 1..=5 {
        let more = json!({"since": format!("2026-12-09T0{hour}:00:00Z"), "ran": "none"});
        let (id, session) = (format!("m{hour}"), format!("s-{hour}"));
        left_by_a_boot(skiff, dir, &id, (&session, &format!("LANE0{hour}")), &more);
    }
}

// A session begun again that says it is here has taken its memory
// where the kernel reads it, so it costs the starts after it
// nothing more: on a machine with over a fifth free and room for no
// more than three sessions not yet here, five whose presences each
// say so before the next is asked are all begun at one look.
#[tokio::test]
async fn a_session_begun_and_here_already_costs_the_next_start_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    reads_memory(&mut skiff, dir.path(), 3_400_000, 10_000_000);
    five_left(&skiff, dir.path());
    skiff.settle_carries();
    let mut let_go = Vec::new();
    for nth in 1..=5 {
        let (given, held) = begun(dir.path(), 1).await;
        let session = given_after(&given[0], "--session").to_owned();
        assert_eq!(session, format!("s-{nth}"), "each at the one look");
        // Its pi has read its log and says it is here, before the
        // node reads what its start came to.
        let here = json!({"session": session, "addresses": [format!("LANE0{nth}")],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string()});
        skiff.store.start_here(&session, here, true);
        judged(&skiff).await;
        let_go.push(held);
    }
}

// Five sessions on a machine with memory for three. A session begun
// again takes its memory only as its pi reads its log, after its
// holder answers, so the kernel's word read before the next start
// sees none of it: a machine that parked sessions to make room
// would bring every one up at once. The look allows each session it
// began that isn't here yet half a gibibyte off what the kernel
// says is free, begins three and stops itself, the log and each
// waiting row saying why; a later look begins the other two.
#[tokio::test]
async fn a_look_begins_no_more_sessions_than_its_memory_allows() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    // A fifth is 2,000,000 kB. Two not yet here leave 2,351,424 kB
    // free of 3,400,000; three leave 1,827,136.
    reads_memory(&mut skiff, dir.path(), 3_400_000, 10_000_000);
    five_left(&skiff, dir.path());
    let before = crate::lines::said().len();
    skiff.settle_carries();
    let (given, _three) = begun(dir.path(), 3).await;
    let order: Vec<&str> = (given.iter())
        .map(|given| given_after(given, "--session"))
        .collect();
    assert_eq!(order, ["s-1", "s-2", "s-3"], "the longest held first");
    let stops = "once what this look began took its own (sessions begun and not here \
                 yet: 3, each allowed 512 MiB)";
    let fourth = dir.path().join("given");
    tokio::time::timeout(PATIENCE, async {
        while !fourth.exists() && !crate::lines::said()[before..].join("\n").contains(stops) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the look begins a fourth or says why it doesn't");
    assert!(
        !fourth.exists(),
        "the look that began three begins no fourth"
    );
    let rows = skiff.holds_kept_told().expect("it tells what it keeps");
    for session in ["s-4", "s-5"] {
        let row = (rows.iter().find(|row| row.session == session)).expect("its row");
        let why = row.again.as_ref().and_then(|again| again["why"].as_str());
        assert!(
            row.state == "waits" && why.is_some_and(|why| why.contains("memory")),
            "{session} waits, and says it waits on memory: {row:?}"
        );
    }
    skiff.settle_carries();
    let (given, _two) = begun(dir.path(), 2).await;
    let order: Vec<&str> = (given.iter())
        .map(|given| given_after(given, "--session"))
        .collect();
    assert_eq!(order, ["s-4", "s-5"], "a later look begins the rest");
}

/// Has skiff's store hold `session` as one that ended here just
/// now.
fn ended_here(skiff: &Shared<Memory>, session: &str, address: &str) {
    let ended = json!({"session": session, "addresses": [address], "groups": [],
                       "busy": false, "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(session, ended, false);
    skiff.read_sessions();
}

/// Whether a hold lying on skiff resumes `session`, as
/// `mycelium holds` would list it.
fn held_for(skiff: &Shared<Memory>, session: &str) -> bool {
    let resumes = |held: &hold::Held| hold::turn::resumes(&held.command, session);
    hold::held(&skiff.held).iter().any(resumes)
}

/// A person's own start of `session`'s resume on skiff, as his
/// shell asks it: the node's answer, and what the holder was given.
async fn begun_by_hand(
    skiff: &Shared<Memory>,
    dir: &Path,
    session: &str,
) -> (Answer, Vec<String>, LetGo) {
    let mut hand = skiff.clone();
    hand.client = None;
    hand.client_started = None;
    hand.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let start = Start {
        title: None,
        owner: None,
        work: work(vec![Need::Machine("skiff".to_owned())]),
        folder: None,
        strict: false,
        command: ["pi", "--session", session].map(str::to_owned).to_vec(),
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: None,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
    };
    let (answer, (mut given, held)) =
        tokio::join!(answered(&hand, Ok(Request::Start(start))), begun(dir, 1));
    (answer, given.remove(0), held)
}

/// Has `session` stand in the hold the holder was `given`, as its
/// pi does once it has read its log, and waits for the minute's
/// look to take the line of the hold `was` away. The stand-in's
/// hold names no session; a real holder's command is the resume it
/// was asked.
async fn stands_and_its_line_goes(
    skiff: &Shared<Memory>,
    dir: &Path,
    (session, address, was): (&str, &str, &str),
    given: &[String],
) {
    let new = given_after(given, "--id").to_owned();
    let file = dir.join("held").join(format!("{new}.json"));
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", session]);
    fs::write(&file, record.to_string()).expect("its record");
    let wake = dir.join("held").join(format!("{new}.wake"));
    let here = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "state": "listening", "owner": {"pid": record["pid"]},
                      "at": jiff::Timestamp::now().to_string(), "wake": wake});
    skiff.store.start_here(session, here, true);
    tokio::time::timeout(PATIENCE, async {
        while line(dir, was).is_some() {
            skiff.read_sessions();
            skiff.tell_idle();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the minute's look takes the old line away");
}

// A person's shell brings its sessions back itself after a boot:
// before each it asks which holds live here, and begins through the
// node any session no hold resumes (11 December 2026). So a kept
// line whose session waits must stand in no hand's way. No hold is
// listed for the session before the hand's start; that start is
// taken and begun as any is, never refused as one the node keeps
// for itself; and the minute's look takes the old line away once
// the session stands in its new hold. Here no look has come yet,
// and it holds whatever keeps the node from beginning the session.
#[tokio::test]
async fn a_hand_begins_a_session_whose_kept_line_still_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-wait", "WAIT01"), &none);
    ended_here(&skiff, "s-wait", "WAIT01");
    let rows = skiff.holds_kept_told().expect("it tells what it keeps");
    let row = rows.iter().find(|one| one.session == "s-wait");
    assert_eq!(
        row.map(|one| one.state.as_str()),
        Some("waits"),
        "no look has begun it"
    );
    assert!(
        !held_for(&skiff, "s-wait"),
        "and no hold here is listed for it"
    );

    let (answer, given, _held) = begun_by_hand(&skiff, dir.path(), "s-wait").await;
    assert!(
        matches!(answer, Answer::Ok(Response::Started(_))),
        "the hand's start is taken and begun"
    );
    assert_eq!(
        given_after(&given, "--session"),
        "s-wait",
        "as the session's resume: {given:?}"
    );
    stands_and_its_line_goes(&skiff, dir.path(), ("s-wait", "WAIT01", "w1"), &given).await;
}

// A node started to begin none after a boot keeps and tells every
// line and begins no session at any look. Each row waits, saying
// the node was so started, on `holds kept` and on the session's
// own row; no line is marked; and the log says it once while the
// node runs. A hand's start is as it ever was: no hold is listed
// for the session before it, it is taken and begun, the others
// stay waiting, and the look takes that one line away once its
// session stands in the new hold.
#[tokio::test]
async fn a_node_started_to_begin_none_begins_no_session_and_a_hand_begins_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    let none = json!({"ran": "none"});
    let left = [
        ("n1", "s-one", "NONE01"),
        ("n2", "s-two", "NONE02"),
        ("n3", "s-three", "NONE03"),
        ("n4", "s-four", "NONE04"),
        ("n5", "s-five", "NONE05"),
    ];
    for (id, session, address) in left {
        left_by_a_boot(&skiff, dir.path(), id, (session, address), &none);
    }
    ended_here(&skiff, "s-one", "NONE01");
    let before = crate::lines::said().len();
    for look in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "look {look} begins none"
        );
    }
    let waiting = |skiff: &Shared<Memory>| -> Vec<String> {
        let rows = skiff.holds_kept_told().expect("it tells what it keeps");
        let waits = |row: &&crate::wire::KeptHold| {
            let why = row.again.as_ref().and_then(|again| again["why"].as_str());
            row.state == "waits" && why.is_some_and(|why| why.contains("(--boot-begins-none)"))
        };
        rows.iter()
            .filter(waits)
            .map(|row| row.session.clone())
            .collect()
    };
    assert_eq!(
        waiting(&skiff).len(),
        5,
        "every line is kept and waits on a hand"
    );
    for (id, _, _) in left {
        let kept = line(dir.path(), id).expect("its line");
        assert!(kept["again"].is_null(), "no line is marked: {kept}");
    }
    let said = crate::lines::said()[before..].join("\n");
    let told = "was started to begin no session again after a boot (--boot-begins-none)";
    assert_eq!(
        said.matches(told).count(),
        1,
        "the log says it once: {said}"
    );
    let sessions = skiff.lock().state.sessions();
    let one = sessions.iter().find(|one| easing::id(one) == "s-one");
    let row = serde_json::to_value(one.expect("its row")).expect("a row in JSON");
    assert_eq!(
        (&row["returning"]["state"], &row["returning"]["why"]),
        (
            &json!("waits"),
            &json!("its machine's node begins no session after a restart: a hand begins it")
        ),
        "the session's own row says so, in words read cold: {row}"
    );

    assert!(!held_for(&skiff, "s-one"), "no hold is listed for it");
    let (answer, given, _held) = begun_by_hand(&skiff, dir.path(), "s-one").await;
    assert!(
        matches!(answer, Answer::Ok(Response::Started(_))),
        "a hand's start is taken and begun under the word"
    );
    assert_eq!(given_after(&given, "--session"), "s-one", "its resume");
    stands_and_its_line_goes(&skiff, dir.path(), ("s-one", "NONE01", "n1"), &given).await;
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and the look after begins none of the others"
    );
    let still = waiting(&skiff);
    assert_eq!(still.len(), 4, "which wait on a hand yet: {still:?}");
}
