//! The sessions a boot ended, begun again by the node that held
//! them: each line an earlier boot left in the node's `comes-back`
//! is asked once, each at the first look, as pi's bare resume of its
//! session in the folder and the fence it ran in, and a line whose
//! cell lives or left begins nothing. The lines are laid as JSON, as
//! a node of any build keeps them, and the holder is a stand-in that
//! says what it was given.

use super::carry_failed::said_to;
use super::*;
use crate::carry::ordered;

mod launched; // Where its launcher is declared, said to its holder.
mod maker; // Who asked for a session's cell, said again as it is begun.

/// Skiff's node over `dir` after a boot: no session stands, its
/// carries and the lines of its holds are kept in `dir`, and it runs
/// a fenced command through a launcher's stand-in.
pub(super) fn booted(dir: &Path) -> Shared<Memory> {
    let mut skiff = forking_skiff(dir, &[], By::Person);
    skiff.vouched = None;
    skiff.carry_starts = None;
    skiff.carries = dir.join("carries.jsonl");
    runs_commands(&mut skiff, dir);
    declares_agent_fence(&skiff.declared, |_| {});
    skiff
}

/// Lays the line an earlier boot left of the hold `id`, which held
/// `session`, addressed `address`, in `dir`'s harbour, saying `more`
/// besides; and has skiff's store hold that session as ended here.
pub(super) fn left_by_a_boot(
    skiff: &Shared<Memory>,
    dir: &Path,
    id: &str,
    (session, address): (&str, &str),
    more: &Value,
) {
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let mut line = json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                          "folder": dir.join("harbour"), "cwd": dir.join("harbour"),
                          "session": session, "address": address});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    fs::write(folder.join(format!("{id}.json")), line.to_string()).expect("its line");
    let ended = json!({"session": session, "addresses": [address], "groups": []});
    skiff.store.start_here(session, ended, false);
    skiff.read_sessions();
}

/// The line `dir` keeps of the hold `id`, where it keeps one.
pub(super) fn line(dir: &Path, id: &str) -> Option<Value> {
    let kept = fs::read(dir.join("comes-back").join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&kept).ok()
}

/// What the holder in `dir` is given at each of the next `starts`
/// starts skiff's node asks, one after another, each held for real
/// once it is read so the next may be asked; with what lets them go.
pub(super) async fn begun(dir: &Path, starts: usize) -> (Vec<Vec<String>>, LetGo) {
    let given = dir.join("given");
    let (mut all, mut let_go) = (Vec::new(), LetGo::default());
    for _ in 0..starts {
        let said = tokio::time::timeout(PATIENCE, async {
            loop {
                if let Ok(said) = fs::read_to_string(&given) {
                    break said;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("a session is begun again");
        let words: Vec<String> = said.lines().map(str::to_owned).collect();
        // Before it is held, since the next start is asked once it is.
        fs::remove_file(&given).expect("what it was given is read once");
        let (holder, program) = holds_for_real(&dir.join("held"), given_after(&words, "--id"));
        let_go.0.extend([holder, program]);
        all.push(words);
    }
    (all, let_go)
}

/// Has skiff's node judge its sessions as the node asks it, one
/// judgement at a time, and waits for one begun after this ask to
/// end. A look asks judgements of its own, and one that read the
/// holds before a stand-in's was whole, and set what it made after
/// a judgement a case made beside it, left a row with its presence
/// and no hold (11 December 2026, in a gate under load).
pub(super) async fn judged(skiff: &Shared<Memory>) {
    assert!(
        skiff.judged_anew(PATIENCE).await,
        "a judgement begun after the ask has ended"
    );
}

/// Waits until the line of the hold `id` in `dir` says its session
/// was asked to begin again, and answers what it says of that.
pub(super) async fn asked(dir: &Path, id: &str) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let again = line(dir, id).map(|line| line["again"].clone());
            if let Some(again) = again.filter(|again| !again.is_null()) {
                break again;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its line says it was asked")
}

/// Whether skiff's node asks no start within half a second of the
/// look it makes now.
pub(super) async fn looks_and_begins_none(skiff: &Shared<Memory>, dir: &Path) -> bool {
    skiff.settle_carries();
    tokio::time::sleep(Duration::from_millis(500)).await;
    !dir.join("given").exists()
}

/// The session the holder was `given` a resume of.
fn resumed(given: &[String]) -> &str {
    given_after(given, "--session")
}

// On 10 December 2026 a boot ended every session a machine held and
// nothing began any of them again. Three lines of an earlier boot
// make three starts, once: those that ran before the one that was
// parked, the longest held first, each pi's bare resume of its
// session on the model it ran on and nothing more of its command;
// and the next look begins none. The node says nothing to a session
// it begins.
#[tokio::test]
async fn sessions_a_boot_ended_are_begun_again_once_and_none_at_the_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let ran = json!({"since": "2026-12-09T05:00:00Z", "ran": "none",
                     "flags": ["--model", "anthropic/claude-opus-5", "--thinking", "high"]});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-reef", "REEF01"), &ran);
    let parked = json!({"since": "2026-12-09T04:00:00Z", "ran": "none", "parked": true});
    left_by_a_boot(&skiff, dir.path(), "a2", ("s-kelp", "KELP01"), &parked);
    let later = json!({"since": "2026-12-09T06:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a3", ("s-tide", "TIDE01"), &later);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 3).await;
    let order: Vec<&str> = given.iter().map(|given| resumed(given)).collect();
    assert_eq!(
        order,
        ["s-reef", "s-tide", "s-kelp"],
        "those that ran first, the longest held before, and the parked one last"
    );
    assert_eq!(
        given[0][given[0].len() - 5..],
        [
            "pi",
            "--session",
            "s-reef",
            "--model",
            "anthropic/claude-opus-5"
        ],
        "pi's bare resume on the model it ran on, and no other word: {:?}",
        given[0]
    );
    assert_eq!(
        given[1][given[1].len() - 3..],
        ["pi", "--session", "s-tide"],
        "and its bare resume where no model is kept: {:?}",
        given[1]
    );
    let harbour = dir.path().join("harbour").display().to_string();
    assert!(
        given.iter().all(|given| given.contains(&harbour)),
        "each in the folder it ran in: {given:?}"
    );
    for id in ["a1", "a2", "a3"] {
        let again = asked(dir.path(), id).await;
        assert_eq!(
            (again["boot"].as_str().map(str::to_owned), again.get("why")),
            (store::folders::boot_id(), None),
            "its line keeps that it was asked in this boot, and no failure: {again}"
        );
    }
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "each is begun once, so the next look begins none"
    );
    for address in ["REEF01", "KELP01", "TIDE01"] {
        assert!(
            said_to(&skiff, address).is_empty(),
            "and the node says nothing to a session it begins"
        );
    }
}

// One cell lives once: a line whose session was carried from here,
// stands on another machine or runs here already, or whose address
// another session stands by, begins nothing and is let go, and the
// log says why.
#[tokio::test]
async fn a_line_whose_cell_lives_or_left_begins_nothing_and_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "c1", ("s-away", "AWAY01"), &none);
    left_by_a_boot(&skiff, dir.path(), "c2", ("s-far", "FAR001"), &none);
    left_by_a_boot(&skiff, dir.path(), "c3", ("s-here", "HERE01"), &none);
    left_by_a_boot(&skiff, dir.path(), "c4", ("s-old", "CELL01"), &none);
    // Carried to tern, and arrived there, before the boot.
    let carry = json!({"at": jiff::Timestamp::now().to_string(), "by": "person",
                       "session": "s-away", "address": "AWAY01",
                       "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
                       "why": "it goes to tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let runs = |session: &str, address: &str| {
        json!({"session": session, "addresses": [address], "groups": [], "busy": false,
               "state": "listening", "at": jiff::Timestamp::now().to_string()})
    };
    (skiff.store)
        .put_presence("s-far", "tern", &runs("s-far", "FAR001"))
        .expect("it stands on tern");
    skiff
        .store
        .start_here("s-here", runs("s-here", "HERE01"), true);
    skiff
        .store
        .start_here("s-new", runs("s-new", "CELL01"), true);
    skiff.read_sessions();

    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "none of them is begun again"
    );
    let said = crate::lines::said()[before..].join("\n");
    for (id, session, why) in [
        ("c1", "s-away", "it was carried from here"),
        ("c2", "s-far", "it runs on tern already"),
        ("c3", "s-here", "it runs here already"),
        (
            "c4",
            "s-old",
            "another session, s-new, stands by its address CELL01 here",
        ),
    ] {
        assert_eq!(
            line(dir.path(), id),
            None,
            "the line of {session} is let go"
        );
        let told = format!(
            "{session}, which the boot before this one ended in the hold {id}, isn't begun \
             again and its line is let go: {why}"
        );
        assert!(said.contains(&told), "and the log says why: {told}\n{said}");
    }
}

// A carry ordered before a hold began is one its session came back
// from: it stood in that hold after, so the boot that ended it there
// ended it here, and it is begun again as any other. However long
// ago the carry was ordered: a line outlives the hour a fresh end is
// told from a carry within, so one whose hold began before that same
// carry left by it, and is let go.
#[tokio::test]
async fn a_session_that_came_back_from_a_carry_before_its_hold_began_is_begun_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let now = jiff::Timestamp::now();
    let ago = |hours: i64| (now - jiff::SignedDuration::from_hours(hours)).to_string();
    let held = json!({"since": ago(1), "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-back", "BACK01"), &held);
    let held = json!({"since": ago(3), "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g2", ("s-gone", "GONE01"), &held);
    // Each carried to tern two hours ago: the hold of one began here an
    // hour ago, after it; the other's three hours ago, before it.
    for (session, address) in [("s-back", "BACK01"), ("s-gone", "GONE01")] {
        let carry = json!({"at": ago(2), "by": "person",
                           "session": session, "address": address,
                           "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
                           "why": "it goes to tern", "fence": "none"});
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    }

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;

    assert_eq!(resumed(&given[0]), "s-back", "it is begun again");
    let again = asked(dir.path(), "g1").await;
    assert_eq!(again["why"], Value::Null, "and its line says it began");
    assert_eq!(
        line(dir.path(), "g2"),
        None,
        "the one carried since its hold began is let go, two hours on"
    );
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and is begun at no look"
    );
}

// A session comes back in the fence its line says it ran in, strict
// where the line says none: an agent's fenced session is never begun
// looser by a boot.
#[tokio::test]
async fn a_session_is_begun_again_in_the_fence_its_line_keeps_and_strictly_where_it_keeps_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let fenced = json!({"since": "2026-12-09T01:00:00Z", "ran": "fence"});
    left_by_a_boot(&skiff, dir.path(), "d1", ("s-fenced", "LANE01"), &fenced);
    let unsaid = json!({"since": "2026-12-09T02:00:00Z"});
    left_by_a_boot(&skiff, dir.path(), "d2", ("s-unsaid", "LANE02"), &unsaid);
    let open = json!({"since": "2026-12-09T03:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "d3", ("s-open", "LANE03"), &open);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 3).await;
    let within = |given: &[String]| {
        (given.iter().any(|word| word == "--within"))
            .then(|| given_after(given, "--within").to_owned())
    };
    assert!(
        within(&given[0]).is_some_and(|fence| fence.contains("\"PI_SANDBOX=fence\"")),
        "one that ran in the agent fence is begun within it: {:?}",
        given[0]
    );
    assert!(
        within(&given[1]).is_some_and(|fence| fence.contains("\"PI_SANDBOX=strict\"")),
        "one whose line says no fence is begun strictly fenced: {:?}",
        given[1]
    );
    assert_eq!(
        within(&given[2]),
        None,
        "and one that ran in none is begun in none, as the person's: {:?}",
        given[2]
    );
}

// A start that fails is said once and kept on the line, and never
// asked again in that boot: here a line that says it ran looser than
// strict in a folder another account could write, which the node
// believes in nothing.
#[tokio::test]
async fn a_start_that_fails_is_kept_on_its_line_and_asked_no_more_that_boot() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let loose = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "e1", ("s-loose", "LANE01"), &loose);
    let folder = dir.path().join("comes-back");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o777)).expect("it is opened");

    skiff.settle_carries();
    let again = asked(dir.path(), "e1").await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        why.contains("could be written by another account than this node's"),
        "a line open to another account is believed in nothing: {why}"
    );
    assert!(!dir.path().join("given").exists(), "so nothing is started");
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and it is asked no more in this boot"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "s-loose, which the boot before this one ended in the hold e1, isn't begun again, \
         and isn't asked again before this machine next boots: {why}"
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");
}

// A line whose hold's folder is gone begins nothing: its start names
// that folder and resumes a session, so it is held to the folder as
// a strict start is and refused before anything is held. Begun at
// home instead, pi would ask, of a terminal nobody is at, whether to
// fork the session there. The line keeps why, and the log says it
// once.
#[tokio::test]
async fn a_session_whose_folder_is_gone_is_begun_nowhere_and_its_line_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let gone = dir.path().join("sunk");
    let sunk = json!({"ran": "none", "folder": gone, "cwd": gone});
    left_by_a_boot(&skiff, dir.path(), "i1", ("s-sunk", "SUNK01"), &sunk);

    skiff.settle_carries();
    let again = asked(dir.path(), "i1").await;
    let why = again["why"].as_str().expect("why nothing began is kept");
    assert!(
        start::lacks_folder(why, "skiff", &gone),
        "it is refused the folder it names, which isn't there: {why}"
    );
    assert!(!dir.path().join("given").exists(), "so nothing is started");
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and it is asked no more in this boot"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "s-sunk, which the boot before this one ended in the hold i1, isn't begun again, \
         and isn't asked again before this machine next boots: {why}"
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");
}

// The machine's memory is read before each: with under a fifth of it
// free a look begins none and marks no line, the log saying so once,
// and a look that finds more free begins them.
#[tokio::test]
async fn no_session_is_begun_again_while_its_machine_is_short_of_memory() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let procs = dir.path().join("proc");
    fs::create_dir_all(&procs).expect("the kernel's folder");
    let free = |kib: u64| {
        let meminfo = format!("MemTotal:       1000000 kB\nMemAvailable:   {kib} kB\n");
        fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    };
    skiff.processes = Arc::new(Processes::Folder(procs.clone()));
    let before = crate::lines::said().len();
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s-waits", "LANE01"), &none);
    free(199_999);
    for _ in 0..2 {
        assert!(
            looks_and_begins_none(&skiff, dir.path()).await,
            "none is begun with under a fifth of its memory free"
        );
    }
    assert!(
        line(dir.path(), "f1").is_some_and(|line| line["again"].is_null()),
        "and its line is as it was, to be asked at a later look"
    );
    let short = "this machine has under a fifth of its memory free, so no session the boot \
                 before this one ended is begun again at this look";
    let said = crate::lines::said()[before..].join("\n");
    assert_eq!(said.matches(short).count(), 1, "said once: {said}");
    free(200_000);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        resumed(&given[0]),
        "s-waits",
        "a look with a fifth free begins it"
    );
}

// A line's session is what the session in its hold said of itself,
// so two lines keeping one session are that session and one that
// took its name: neither is begun, which the log says once, and a
// line that stands alone is begun beside them.
#[tokio::test]
async fn a_session_two_lines_keep_is_begun_by_neither() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let first = json!({"since": "2026-12-09T01:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-twin", "TWIN01"), &first);
    left_by_a_boot(&skiff, dir.path(), "g2", ("s-twin", "TWIN02"), &first);
    let alone = json!({"since": "2026-12-09T02:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g3", ("s-lone", "LONE01"), &alone);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(resumed(&given[0]), "s-lone", "the one that stands alone");
    asked(dir.path(), "g3").await;
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and neither line of the session two keep begins it, at that look or the next"
    );
    for id in ["g1", "g2"] {
        assert!(
            line(dir.path(), id).is_some_and(|line| line["again"].is_null()),
            "each is left as it was, to be begun once one stands alone"
        );
    }
    let told = "s-twin, which the boot before this one ended, isn't begun again while the \
                lines of the holds g1 and g2 each keep it as theirs";
    let said = crate::lines::said()[before..].join("\n");
    assert_eq!(said.matches(told).count(), 1, "said once: {said}");
}

// The folder a session says it ran in is its own word: it is begun
// there only where that is its hold's folder or lies within it, and
// otherwise in the folder its hold's program started in.
#[tokio::test]
async fn a_session_is_begun_in_no_folder_its_hold_did_not_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let harbour = dir.path().join("harbour");
    let (deck, elsewhere) = (harbour.join("deck"), dir.path().join("elsewhere"));
    fs::create_dir_all(&deck).expect("a folder within its hold's");
    fs::create_dir_all(&elsewhere).expect("a folder outside it");
    let within = json!({"since": "2026-12-09T01:00:00Z", "ran": "none", "cwd": deck});
    left_by_a_boot(&skiff, dir.path(), "h1", ("s-deck", "DECK01"), &within);
    let outside = json!({"since": "2026-12-09T02:00:00Z", "ran": "none", "cwd": elsewhere});
    left_by_a_boot(&skiff, dir.path(), "h2", ("s-far", "FAR001"), &outside);
    let above = json!({"since": "2026-12-09T03:00:00Z", "ran": "none",
                       "cwd": harbour.join("..").join("elsewhere")});
    left_by_a_boot(&skiff, dir.path(), "h3", ("s-up", "UP0001"), &above);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 3).await;
    let folder = |path: &Path| path.display().to_string();
    assert!(
        given[0].contains(&folder(&deck)),
        "in the folder it said, which lies within its hold's: {:?}",
        given[0]
    );
    for given in &given[1..] {
        assert!(
            given.contains(&folder(&harbour))
                && !given.iter().any(|word| word.contains("elsewhere")),
            "in its hold's folder where it said one outside it: {given:?}"
        );
    }
}

// The shell begins a session he asks a window for as a hold of its
// own round pi's resume of it, and that pi says no presence until it
// has read its log. A line whose session such a hold of this boot
// resumes is let go at the look that finds the hold, read by its
// command, and no start is asked beside it: neither the person's,
// as a line that ran in no fence is asked, nor an agent's in the
// fence a line keeps. The holds are as home's were on 10 December
// 2026: one names the session by its log's path under a pi in the
// store, one in the script a shell runs. And a hold whose pi moved
// on to another session, as thirteen of home's had, holds back no
// line of the session its command still names.
#[tokio::test]
async fn a_line_whose_session_a_hold_here_resumes_already_is_let_go_and_asks_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the held folder");
    let shell = "01a22da8-30f3-763c-a199-99f6dbcf9629";
    let by_path = json!([
        "/nix/store/x-pi-windowed-1.6.1/bin/pi",
        "--session",
        format!(
            "/home/skiff/.pi/agent/sessions/--home-skiff-src--/\
                 2026-11-30T18-12-07-028Z_{shell}.jsonl"
        ),
        "--model",
        "anthropic/claude-opus-5"
    ]);
    let in_a_script = json!(["sh", "-c", "exec pi --session s-quay"]);
    let lines = [
        ("d1", "d8", shell, "SHEL01", "none", by_path),
        ("d2", "d9", "s-quay", "QUAY01", "fence", in_a_script),
    ];
    for (id, resumes, session, address, ran, command) in &lines {
        let ran = json!({"ran": ran});
        left_by_a_boot(&skiff, dir.path(), id, (session, address), &ran);
        let record = json!({"id": resumes, "command": command,
                            "folder": dir.path().join("harbour"),
                            "holder": std::process::id(), "pid": 4242,
                            "since": jiff::Timestamp::now().to_string()});
        fs::write(held.join(format!("{resumes}.json")), record.to_string()).expect("its record");
        fs::write(held.join(format!("{resumes}.sock")), "").expect("its socket");
    }

    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside a hold that resumes its session"
    );
    let said = crate::lines::said()[before..].join("\n");
    for (id, resumes, session, ..) in &lines {
        assert_eq!(line(dir.path(), id), None, "the line {id} is let go");
        let told = format!(
            "{session}, which the boot before this one ended in the hold {id}, isn't begun \
             again and its line is let go: the hold {resumes} here resumes it already"
        );
        assert!(said.contains(&told), "and the log says why: {said}");
    }

    let (named, runs) = (
        "01a2f0aa-1111-7222-8333-4444441dd400",
        "01a2f0bb-5555-7666-8777-8888880f2067",
    );
    let record = json!({"id": "d7", "command": ["pi", "--session", named],
                        "folder": dir.path().join("harbour"),
                        "holder": std::process::id(), "pid": 4244,
                        "since": jiff::Timestamp::now().to_string()});
    fs::write(held.join("d7.json"), record.to_string()).expect("its record");
    fs::write(held.join("d7.sock"), "").expect("its socket");
    let moved = json!({"session": runs, "addresses": ["MOVED1"], "groups": [],
                       "busy": false, "state": "listening", "owner": {"pid": 4244},
                       "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(runs, moved, true);
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "d3", (named, "TIDE01"), &none);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(
        resumed(&given[0]),
        named,
        "one a hold moved on from is begun as any other"
    );
}

// A session begun again is a program that draws each key itself,
// and the node that begins it made its command: its holder is told
// the echo is off, so what is typed before the program has set its
// own modes is shown by nothing.
#[tokio::test]
async fn a_session_begun_again_has_its_holder_told_the_echo_is_off() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let open = json!({"since": "2026-12-09T03:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "e1", ("s-quiet", "LANE04"), &open);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    // Among the holder's own words, ahead of the `--` that opens
    // the command's: the same word after it would be the program's
    // to read.
    assert!(
        given[0].iter().any(|word| word == "--"),
        "its holder is given a command after its own words: {:?}",
        given[0]
    );
    let mut its_own = given[0].iter().take_while(|word| *word != "--");
    assert!(
        its_own.any(|word| word == "--no-echo"),
        "its holder is told so, not its program: {:?}",
        given[0]
    );
}

/// The newest start's line in the book of starts in `dir`.
pub(super) fn booked_last(dir: &Path) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    serde_json::from_str(starts_said(&book).last().expect("a line")).expect("the book's line")
}

// What keeping a starter on a line rests on. A line that names no
// starter, and holds a word only a later build knows, is read and
// its session begun, booked as one that left with no starter: so a
// node of this build reads the line a later one wrote, and a line
// written before any named a starter begins as it did.
#[tokio::test]
async fn a_line_naming_no_starter_with_a_word_of_a_later_build_begins_as_left_with_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let later = json!({"ran": "none", "word_of_a_later_build": {"said": ["anything"]}});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &later);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let held = given_after(&given[0], "--id");
    let booked = booked_last(dir.path());
    assert_eq!(
        (&booked["left_started_by"], &booked["left_with_no_starter"]),
        (&Value::Null, &json!("s-one")),
        "its start is booked as its session's that left with no starter: {booked}"
    );
    assert_eq!(
        skiff.starts.starters().of(&skiff.machine, held),
        None,
        "so the book names no starter of the hold it runs in again"
    );
}

// A starter is the book's word and never a presence's own: the cell
// a hold's starter is may end it, so a session that could name one
// by what it says of itself would hand its hold to an accomplice at
// the next boot. A session here whose presence names a starter, in
// a hold the book names none of, has a line that names none.
#[tokio::test]
async fn a_session_whose_presence_names_a_starter_the_book_does_not_has_a_line_naming_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    comes_back::holds(dir.path(), "p1", &json!({}));
    let says = json!({"started_by": "WREN01", "startedBy": "WREN01", "startedByAs": "WREN01",
                      "starter": "WREN01"});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), "p1", &says);
    skiff.read_sessions();
    skiff.tell_idle();
    let kept = line(dir.path(), "p1").expect("its line is kept");
    assert!(kept["starter"].is_null(), "it names no starter: {kept}");
}

// A line another account could have written is believed in no
// starter it names: its session, begun strictly as such a line's
// is, is booked as one that left with none.
#[tokio::test]
async fn a_line_another_account_could_write_names_no_starter_of_the_session_begun() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let named = json!({"starter": "OSPREY"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &named);
    let open = fs::Permissions::from_mode(0o664);
    fs::set_permissions(dir.path().join("comes-back").join("o1.json"), open)
        .expect("opened to a group's writing");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let held = given_after(&given[0], "--id");
    let booked = booked_last(dir.path());
    assert_eq!(
        (&booked["left_started_by"], &booked["left_with_no_starter"]),
        (&Value::Null, &json!("s-one")),
        "its start names no starter: {booked}"
    );
    assert_eq!(
        skiff.starts.starters().of(&skiff.machine, held),
        None,
        "and the book names none of the hold it runs in again"
    );
}

// On 11 December 2026 a session an agent had started was begun
// again after a boot and its row named no starter: the node booked
// each such start as a session that left with none, so the cell
// that started it could no longer end it and was told nothing of
// its loss. The line keeps the starter the book named, the start
// is booked as the session coming back with it, as a failed
// carry's return is, and the line of the hold it runs in again
// keeps that starter in turn.
#[tokio::test]
async fn a_session_begun_again_comes_back_with_the_starter_its_line_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let started = json!({"ran": "none", "starter": "OSPREY"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &started);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let held = given_after(&given[0], "--id");
    let booked = booked_last(dir.path());
    assert_eq!(
        (&booked["left_started_by"], &booked["left_with_no_starter"]),
        (&json!("OSPREY"), &Value::Null),
        "its start is booked naming the starter its line kept: {booked}"
    );
    assert_eq!(
        skiff.starts.starters().of(&skiff.machine, held),
        Some("OSPREY"),
        "so the book names that cell the starter of the hold it runs in again"
    );

    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-one", "LANE01"), held, &none);
    judged(&skiff).await;
    skiff.tell_idle();
    let kept = line(dir.path(), held).expect("the hold it runs in again has a line");
    assert_eq!(
        kept["starter"], "OSPREY",
        "which keeps that starter: {kept}"
    );
}

// The line of a hold keeps the cell the node's book names as
// starting it, read from the book by the hold.
#[tokio::test]
async fn a_hold_the_book_names_a_starter_of_keeps_that_cell_on_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    comes_back::holds(dir.path(), "p1", &json!({}));
    let at = jiff::Timestamp::now().as_millisecond();
    let asked = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001"});
    let asked: starts::Kept = serde_json::from_value(asked).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = (skiff.machine.clone(), "p1".to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), "p1", &none);
    skiff.read_sessions();
    skiff.tell_idle();
    let kept = line(dir.path(), "p1").expect("its line is kept");
    assert_eq!(kept["starter"], "OAR001", "it names the starter: {kept}");
}

// A line laid as a hold here resumes a session keeps the starter
// the old line said, so a second boot before that session stands
// there still brings it back as that cell's.
#[tokio::test]
async fn a_line_laid_as_a_hold_resumes_keeps_the_starter_the_old_line_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let started = json!({"ran": "none", "starter": "OSPREY"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &started);
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    comes_back::holds(dir.path(), "n1", &resumes);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    let kept = line(dir.path(), "n1").expect("the hold that resumes it has a line");
    assert_eq!(kept["starter"], "OSPREY", "with the old line's: {kept}");
}
