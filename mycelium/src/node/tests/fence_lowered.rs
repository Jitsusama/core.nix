//! A session's fence lowered at the node's socket. A session the node
//! saw in the agent fence by mistake is returned to none by the
//! person's own login or an agent shown unfenced, while it stands
//! nowhere here: what was seen, and each line kept of its holds, says
//! none from then on, the lowering is kept with who asked and why,
//! and the log says it. Any other asker, a session that stands, the
//! strict fence and a fence a hypha's own needs asked for are each
//! refused, nothing changed, in words that end on what works. Each
//! ask is said as the JSON a client writes, and what the node keeps
//! is read off its files.

use super::asked_as_json::answer_to;
use super::begins_again::{begun, booted, left_by_a_boot, line};
use super::*;
use crate::declared::Kind;

/// The session whose fence is lowered, and the address it went by.
const DESK: (&str, &str) = ("s-desk", "DESK01");

/// Why its fence was a mistake, as its asker says it.
const WHY: &str = "listed for the fence by hand, by mistake";

/// Skiff after a boot, keeping what it saw of its sessions' fences in
/// `dir`, asked by `by`, as its judge names the asker, which a second
/// reading shows unfenced where `unfenced`, claimed by `s-harbour`.
fn skiff(dir: &Path, by: By, unfenced: bool) -> Shared<Memory> {
    let mut skiff = booted(dir);
    skiff.fences = Arc::new(fences::Seen::at(dir.join("fences.json")));
    skiff.vouched = Some(Arc::new(Vouched {
        by,
        charged: None,
        unfenced: unfenced.then(|| vec![("s-harbour".to_owned(), Value::Null)]),
        sprouted_from: None,
    }));
    skiff
}

/// Skiff asked by an agent shown unfenced.
fn asked_unfenced(dir: &Path) -> Shared<Memory> {
    skiff(dir, By::Agent(Kind::Fence), true)
}

/// Has `skiff` see `session` in the fence `kind`, as a look does.
fn seen_in(skiff: &Shared<Memory>, session: &str, kind: Kind) {
    let shown = [(session.to_owned(), kind)].into_iter().collect();
    assert!(skiff.fences.raise(&shown), "it is seen in {kind}");
}

/// What `skiff` answers an ask to lower `session`'s fence for [`WHY`].
async fn lowered(skiff: &Shared<Memory>, session: &str) -> Result<Value, String> {
    answer_to(
        skiff,
        json!({"LowerFence": {"session": session, "why": WHY}}),
    )
    .await
}

/// The lowering `answer` says was kept of [`DESK`]: none where it
/// says none.
fn kept_of(answer: Result<Value, String>) -> Value {
    let answer = answer.unwrap_or_else(|why| panic!("wanted its fence lowered: {why}"));
    let said = &answer["FenceLowered"];
    assert_eq!(said["session"], json!(DESK.0), "of the session asked");
    said["lowered"].clone()
}

/// What `dir`'s file `name` keeps, read as JSON: null where there is
/// none.
fn file(dir: &Path, name: &str) -> Value {
    let kept = fs::read(dir.join(name)).ok();
    kept.map_or(Value::Null, |kept| {
        serde_json::from_slice(&kept).expect("it reads as JSON")
    })
}

/// The fence the line `dir` keeps of the hold `id` says its session
/// ran in.
fn ran(dir: &Path, id: &str) -> Value {
    line(dir, id).expect("its line is kept")["ran"].clone()
}

/// The lines skiff's log said of a lowering.
fn logged() -> Vec<String> {
    crate::lines::said_holding("is lowered from the agent fence")
}

// A session listed for the agent fence by mistake was seen fenced
// once, and what was seen only rises: its fence taken off again, it
// came back fenced at each regrow and was judged fenced by every
// reader, and no act of anyone returned it. An agent shown unfenced
// vouches for it once it has ended, and the node lowers it in what
// it saw and in the line it keeps, and writes down who and why.
#[tokio::test]
async fn an_unfenced_agent_lowers_an_ended_sessions_agent_fence_and_the_lowering_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    let fenced = json!({"ran": "fence"});
    left_by_a_boot(&skiff, dir.path(), "d1", DESK, &fenced);
    seen_in(&skiff, DESK.0, Kind::Fence);
    let before = jiff::Timestamp::now();

    let kept = kept_of(lowered(&skiff, DESK.0).await);

    assert_eq!(
        (
            &kept["was"],
            &kept["by"],
            &kept["asker_session"],
            &kept["why"]
        ),
        (
            &json!("fence"),
            &json!("agent"),
            &json!("s-harbour"),
            &json!(WHY)
        ),
        "the answer says what it was lowered from, who asked and why: {kept}"
    );
    let at: jiff::Timestamp = serde_json::from_value(kept["at"].clone()).expect("an instant");
    assert!(
        at >= before && at <= jiff::Timestamp::now(),
        "stamped {at} by the node's clock as it was asked"
    );
    assert_eq!(
        skiff.fences.strictest(DESK.0),
        Ok(Kind::None),
        "it is judged as seen in no fence from then on"
    );
    assert_eq!(
        ran(dir.path(), "d1"),
        json!("none"),
        "and the line kept of its hold says it ran in none, so a boot begins it in none"
    );
    assert_eq!(
        file(dir.path(), "fences-lowered.json"),
        json!([{"session": DESK.0, "lowered": kept}]),
        "the lowering is kept beside what was seen, as it was answered"
    );
    assert_eq!(
        logged(),
        [format!(
            "mycelium: the fence of the session s-desk is lowered from the agent fence to \
             none, asked by the session s-harbour: {WHY}"
        )],
        "and the log says it once, with who asked and why"
    );
    // A node started again reads what it kept.
    let again = fences::Seen::at(dir.path().join("fences.json"));
    assert_eq!(
        again.strictest(DESK.0),
        Ok(Kind::None),
        "the lowering outlasts the node"
    );
}

// What the lowering is for: the session begun again runs in no fence.
// Its line said the agent fence, so the node's own bringing back
// began it within that fence however its starter asked.
#[tokio::test]
async fn a_lowered_session_is_begun_again_in_no_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_unfenced(dir.path());
    let fenced = json!({"since": "2026-12-09T01:00:00Z", "ran": "fence"});
    left_by_a_boot(&skiff, dir.path(), "d1", DESK, &fenced);
    seen_in(&skiff, DESK.0, Kind::Fence);
    assert_ne!(
        kept_of(lowered(&skiff, DESK.0).await),
        Value::Null,
        "its fence is lowered before the node begins it again"
    );

    // The node's own asking, judged as it judges itself.
    skiff.vouched = None;
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert!(
        !given[0].iter().any(|word| word == "--within"),
        "it is begun within no fence, as the person's: {:?}",
        given[0]
    );
}

// The person's own login lowers one too, and is kept as the person,
// with no session named as asking.
#[tokio::test]
async fn the_persons_own_login_lowers_one_and_is_kept_as_the_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff(dir.path(), By::Person, false);
    seen_in(&skiff, DESK.0, Kind::Fence);

    let kept = kept_of(lowered(&skiff, DESK.0).await);

    assert_eq!(
        (&kept["by"], kept.get("asker"), kept.get("asker_session")),
        (&json!("person"), None, None),
        "kept as the person's, naming no session: {kept}"
    );
    assert_eq!(
        logged(),
        [format!(
            "mycelium: the fence of the session s-desk is lowered from the agent fence to \
             none, asked by the person's own login: {WHY}"
        )],
        "and the log names the person's own login"
    );
}

// A lowering vouches for what a session read while fenced, so no
// session that may itself have read a stranger's text makes one: an
// agent not shown unfenced, whatever the judge names it, and a
// strictly fenced one though shown so.
#[tokio::test]
async fn an_asker_not_shown_unfenced_lowers_nothing() {
    let unproved = "skiff lowers no fence: its asker isn't proved to run in no fence, by the \
                    sessions that claim its process and by the kernel; ask from a session \
                    begun outside every fence, or at the person's own login";
    let strict = "skiff lowers no fence: a strictly fenced session asks it, and only the \
                  person's own login or a session that runs in no fence lowers one; ask from \
                  a session begun outside every fence";
    let askers = [
        (By::Agent(Kind::Fence), false, unproved),
        (By::Agent(Kind::None), false, unproved),
        (By::Agent(Kind::Strict), true, strict),
    ];
    for (by, unfenced, refusal) in askers {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff(dir.path(), by, unfenced);
        let fenced = json!({"ran": "fence"});
        left_by_a_boot(&skiff, dir.path(), "d1", DESK, &fenced);
        seen_in(&skiff, DESK.0, Kind::Fence);

        assert_eq!(
            lowered(&skiff, DESK.0).await,
            Err(refusal.to_owned()),
            "asked {by}, shown unfenced: {unfenced}"
        );
        assert!(refusal.len() < 240, "a refusal is short: {}", refusal.len());
        assert_eq!(
            (skiff.fences.strictest(DESK.0), ran(dir.path(), "d1")),
            (Ok(Kind::Fence), json!("fence")),
            "so what was seen and its line say the agent fence still, asked {by}"
        );
        assert_eq!(
            file(dir.path(), "fences-lowered.json"),
            Value::Null,
            "and no lowering is kept, asked {by}"
        );
    }
}

// Whoever lowers vouches, and the lowering names them: an agent
// shown unfenced whose process no session claims is nobody a
// lowering could name, so it lowers nothing.
#[tokio::test]
async fn an_agent_no_session_claims_lowers_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_unfenced(dir.path());
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(Kind::Fence),
        charged: None,
        unfenced: Some(Vec::new()),
        sprouted_from: None,
    }));
    seen_in(&skiff, DESK.0, Kind::Fence);

    assert_eq!(
        lowered(&skiff, DESK.0).await,
        Err(
            "skiff lowers no fence: its asker is no session's process, so nobody would \
             vouch for the lowering; ask from a session begun outside every fence"
                .to_owned()
        ),
        "an agent shown unfenced that no session claims asked it"
    );
    assert_eq!(
        skiff.fences.strictest(DESK.0),
        Ok(Kind::Fence),
        "so it is seen in the agent fence as it was"
    );
    assert_eq!(
        file(dir.path(), "fences-lowered.json"),
        Value::Null,
        "and no lowering is kept"
    );
}

// A process that runs was begun in its fence and stays in it, so a
// judgement changed beneath it would be judged of a session still
// fenced: one that stands here is refused, in words that say the
// order that works.
#[tokio::test]
async fn a_session_that_stands_here_is_not_lowered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    let live = json!({"session": DESK.0, "addresses": [DESK.1], "groups": [], "busy": false,
                      "state": "listening", "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(DESK.0, live, true);
    skiff.read_sessions();
    seen_in(&skiff, DESK.0, Kind::Fence);

    assert_eq!(
        lowered(&skiff, DESK.0).await,
        Err(
            "skiff lowers no fence: s-desk is still live on skiff; end it, then lower its \
             fence, then start it again"
                .to_owned()
        ),
        "a session whose process runs here is lowered by nobody"
    );
    assert_eq!(
        skiff.fences.strictest(DESK.0),
        Ok(Kind::Fence),
        "so it is seen in the agent fence still"
    );
}

// A strictly fenced session read what strangers wrote by design: its
// way back is a new session, never a lowering, whether what was seen
// or the line kept of its hold says strict.
#[tokio::test]
async fn the_strict_fence_is_never_lowered() {
    let refusal = "skiff lowers no fence of s-desk: it ran strictly fenced, and only the \
                   agent fence is lowered; begin a new session for its work";
    for by_line in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = asked_unfenced(dir.path());
        let said = if by_line { "strict" } else { "fence" };
        left_by_a_boot(&skiff, dir.path(), "d1", DESK, &json!({"ran": said}));
        let seen = if by_line { Kind::Fence } else { Kind::Strict };
        seen_in(&skiff, DESK.0, seen);

        assert_eq!(
            lowered(&skiff, DESK.0).await,
            Err(refusal.to_owned()),
            "strict by its line: {by_line}"
        );
        assert_eq!(
            (skiff.fences.strictest(DESK.0), ran(dir.path(), "d1")),
            (Ok(seen), json!(said)),
            "what was seen and its line stand as they were, strict by its line: {by_line}"
        );
    }
}

/// Fills `dir`'s book of starts with one an agent asked that began
/// the hold `e0d4` on skiff and reopened [`DESK`], declaring the agent
/// fence from `from`.
fn started_declaring(dir: &Path, from: &str) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "KESTRL",
                      "machine": "skiff", "held": "e0d4", "reopens": DESK.0,
                      "declared": {"kind": "fence", "from": from}});
    fs::write(dir.join("starts.jsonl"), format!("{line}\n")).expect("a book");
}

// A fence a hypha's own needs asked for is one somebody wrote down,
// and its way off is the hypha's: the node refuses it, and one from a
// source it doesn't know, which may be as much. One a spawn named is
// lowered beside one laid by default, since a harness says a spawn of
// the fence it lays with nobody asking, and no book tells them apart.
#[tokio::test]
async fn a_fence_a_hyphas_needs_asked_for_is_not_lowered_and_one_a_spawn_named_is() {
    let written = [
        (
            "quest",
            "skiff lowers no fence of s-desk: its hypha's needs ask for that fence; take it \
             off the hypha's needs, then begin a new session",
        ),
        (
            "a-later-source",
            "skiff lowers no fence of s-desk: a start declared its fence from a source this \
             node doesn't know; begin a new session for its work",
        ),
    ];
    for (from, refusal) in written {
        let dir = tempfile::tempdir().expect("a temporary folder");
        started_declaring(dir.path(), from);
        let skiff = asked_unfenced(dir.path());
        seen_in(&skiff, DESK.0, Kind::Fence);
        assert_eq!(
            lowered(&skiff, DESK.0).await,
            Err(refusal.to_owned()),
            "a start of it declared its fence from {from}"
        );
        assert_eq!(
            skiff.fences.strictest(DESK.0),
            Ok(Kind::Fence),
            "so it is seen in the agent fence still, declared from {from}"
        );
    }
    for from in ["spawn", "default"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        started_declaring(dir.path(), from);
        let skiff = asked_unfenced(dir.path());
        seen_in(&skiff, DESK.0, Kind::Fence);
        assert_eq!(
            kept_of(lowered(&skiff, DESK.0).await)["was"],
            json!("fence"),
            "a fence a start declared from {from} is lowered"
        );
    }
}

// A lowering forgives what was seen and grants nothing forward: a
// look that sees a fence afterwards raises the session as it raises
// any, and a second lowering is a second one kept.
#[tokio::test]
async fn a_look_after_a_lowering_raises_the_session_again_and_each_lowering_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    seen_in(&skiff, DESK.0, Kind::Fence);
    let first = kept_of(lowered(&skiff, DESK.0).await);
    assert_eq!(first["was"], json!("fence"), "it is lowered once: {first}");

    seen_in(&skiff, DESK.0, Kind::Fence);
    assert_eq!(
        skiff.fences.strictest(DESK.0),
        Ok(Kind::Fence),
        "seen fenced again, it is judged fenced again"
    );
    let second = kept_of(lowered(&skiff, DESK.0).await);
    assert_eq!(
        file(dir.path(), "fences-lowered.json"),
        json!([{"session": DESK.0, "lowered": first},
               {"session": DESK.0, "lowered": second}]),
        "both lowerings are kept, the older first"
    );
    seen_in(&skiff, DESK.0, Kind::Strict);
    assert_eq!(
        skiff.fences.strictest(DESK.0),
        Ok(Kind::Strict),
        "and seen strict afterwards it is strict"
    );
}

// Asked again of a session that says no fence, the node answers the
// lowering it kept and writes nothing; of one it never saw fenced it
// answers no lowering and keeps nothing of it, which a caller tells
// from every refusal.
#[tokio::test]
async fn asked_again_it_answers_the_lowering_kept_and_of_one_never_fenced_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = asked_unfenced(dir.path());
    seen_in(&skiff, DESK.0, Kind::Fence);
    let first = kept_of(lowered(&skiff, DESK.0).await);
    let kept = file(dir.path(), "fences-lowered.json");

    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    assert_eq!(
        kept_of(lowered(&skiff, DESK.0).await),
        first,
        "asked again, by another, it answers the lowering kept"
    );
    assert_eq!(
        file(dir.path(), "fences-lowered.json"),
        kept,
        "and writes no second one"
    );
    assert_eq!(logged().len(), 1, "nor says one in its log");

    let never = answer_to(
        &skiff,
        json!({"LowerFence": {"session": "s-never", "why": WHY}}),
    )
    .await;
    assert_eq!(
        never,
        Ok(json!({"FenceLowered": {"session": "s-never"}})),
        "one never seen in a fence is answered with no lowering"
    );
    assert_eq!(
        file(dir.path(), "fences.json"),
        json!({"s-desk": "none"}),
        "and nothing is kept of it among what was seen"
    );
}

// What an asker says is kept, logged and said again, so the ask is
// held to its bounds before anything is looked at, and one past them
// is refused whole.
#[tokio::test]
async fn an_ask_past_its_bounds_is_refused_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    seen_in(&skiff, DESK.0, Kind::Fence);
    let refusal = "skiff lowers no fence: the ask names a session by its id, 1 to 128 bytes, \
                   and says why in one line of 1 to 200 bytes; say both so and ask again";
    let (long, wide) = ("y".repeat(201), "s".repeat(129));
    let asks = [
        (DESK.0, ""),
        (DESK.0, "two\nlines"),
        (DESK.0, "a bell \u{7}"),
        (DESK.0, long.as_str()),
        ("", WHY),
        ("../s-desk", WHY),
        (wide.as_str(), WHY),
    ];
    for (session, why) in asks {
        let asked = json!({"LowerFence": {"session": session, "why": why}});
        assert_eq!(
            answer_to(&skiff, asked).await,
            Err(refusal.to_owned()),
            "asked of {session:?} for {why:?}"
        );
    }
    let most = json!({"LowerFence": {"session": DESK.0, "why": "y".repeat(200)}});
    assert!(
        answer_to(&skiff, most).await.is_ok(),
        "a why of 200 bytes is within its bound"
    );
}

// Where the lowering can't be written down, nothing is lowered: a
// session is never returned to no fence with no record of who
// vouched for it.
#[tokio::test]
async fn a_lowering_that_cant_be_kept_lowers_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    left_by_a_boot(&skiff, dir.path(), "d1", DESK, &json!({"ran": "fence"}));
    seen_in(&skiff, DESK.0, Kind::Fence);
    fs::create_dir(dir.path().join("fences-lowered.json")).expect("a folder in its place");

    let refused = lowered(&skiff, DESK.0)
        .await
        .expect_err("nothing is lowered");
    assert!(
        refused
            .starts_with("skiff lowers no fence of s-desk, since the lowering couldn't be kept: ")
            && refused.ends_with("; ask again"),
        "it says the lowering couldn't be kept, and to ask again: {refused}"
    );
    assert_eq!(
        (skiff.fences.strictest(DESK.0), ran(dir.path(), "d1")),
        (Ok(Kind::Fence), json!("fence")),
        "what was seen and its line say the agent fence still"
    );
}

// What was seen that can't be read tells nothing of any session, so
// nothing is lowered by it either.
#[tokio::test]
async fn what_was_seen_that_cant_be_read_lowers_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::write(dir.path().join("fences.json"), "no JSON").expect("a file that doesn't read");
    let skiff = asked_unfenced(dir.path());

    let refused = lowered(&skiff, DESK.0)
        .await
        .expect_err("nothing is lowered");
    assert!(
        refused.starts_with(
            "skiff lowers no fence, since what it saw of its sessions' fences couldn't be \
             read: "
        ) && refused.ends_with("; ask again"),
        "it says what was seen couldn't be read, and to ask again: {refused}"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("fences.json"))
            .ok()
            .as_deref(),
        Some("no JSON"),
        "and the file is left as it lay"
    );
}

// A line laid aside is what a regrow begins a session by, so it is
// lowered with the session; and a line another account could have
// written is believed for nothing, read or lowered.
#[tokio::test]
async fn a_line_laid_aside_is_lowered_and_one_another_account_could_write_is_left() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    let folder = dir.path().join("comes-back");
    let ended = json!({"ran": "fence", "ended": jiff::Timestamp::now().to_string()});
    left_by_a_boot(&skiff, dir.path(), "p1", DESK, &ended);
    fs::rename(folder.join("p1.json"), folder.join("p1.past")).expect("its line, aside");
    left_by_a_boot(&skiff, dir.path(), "w1", DESK, &json!({"ran": "strict"}));
    fs::set_permissions(folder.join("w1.json"), fs::Permissions::from_mode(0o666))
        .expect("a line any account may write");

    assert_eq!(
        kept_of(lowered(&skiff, DESK.0).await)["was"],
        json!("fence"),
        "the line laid aside says the agent fence, and the other is believed for nothing"
    );
    let aside: Value = fs::read(folder.join("p1.past"))
        .map(|kept| serde_json::from_slice(&kept).expect("a line reads"))
        .expect("it lies aside still");
    assert_eq!(
        aside["ran"],
        json!("none"),
        "the line laid aside is lowered"
    );
    assert_eq!(
        ran(dir.path(), "w1"),
        json!("strict"),
        "and the line another account could write is left as it lay"
    );
}

// An agent's relayed reopening of a session never seen here in any
// fence declares strict, since one may have run strict and ended
// unseen. A lowered session was seen and vouched for, so it is not
// read as never seen.
#[tokio::test]
async fn a_lowered_session_is_not_reopened_as_one_never_seen() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_unfenced(dir.path());
    seen_in(&skiff, DESK.0, Kind::Fence);
    assert_ne!(
        kept_of(lowered(&skiff, DESK.0).await),
        Value::Null,
        "its fence is lowered"
    );
    let reopening = |session: &str| Start {
        command: vec!["pi".to_owned(), "--session".to_owned(), session.to_owned()],
        ..bare_start()
    };

    let lowered = skiff.reopened_no_looser_than_it_ran(reopening(DESK.0));
    assert_eq!(
        lowered.work.fence, None,
        "a lowered session's reopening declares no fence of what was seen"
    );
    let unseen = skiff.reopened_no_looser_than_it_ran(reopening("s-never"));
    assert_eq!(
        unseen.work.fence.map(|declared| Kind::from(declared.kind)),
        Some(Kind::Strict),
        "and one never seen here declares strict, as ever"
    );
}
