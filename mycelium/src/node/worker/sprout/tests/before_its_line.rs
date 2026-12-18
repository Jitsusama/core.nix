//! What a lane's session is told of its own start where it asks
//! before this node's book keeps that start's line. The line is kept
//! once the lane's holder has answered that it holds, and the lane's
//! program runs from before then, so nothing orders its first ask
//! after the line. A session that read no word there would take
//! itself for attended, or for real work, and ask the person.

use super::beside::{a_machine, sprouts};
use super::sprouted_own::answers_each;
use super::*;
use crate::node::Shared;

/// How long a case waits for a holder to be begun before failing.
/// The wait ends the moment one is.
const PATIENCE: Duration = Duration::from_secs(30);

/// A starter for `dir` whose holder keeps the words it was given to
/// hold in the file answered second, as the stand-in holder does,
/// and says it holds only once the file answered last stands. It
/// looks for that file for five seconds and no longer, so a case
/// that never lays it fails and none hangs.
fn a_holder_that_waits(dir: &Path) -> (Starter, PathBuf, PathBuf) {
    let (given, let_go) = (dir.join("given-late"), dir.join("let-go"));
    let program = dir.join("holder-late");
    let keeps = crate::stand_in::keeps(&given);
    let waits = format!(
        "n=0\nwhile [ ! -e '{}' ] && [ $n -lt 100 ]; do sleep 0.05; n=$((n+1)); done\n",
        let_go.display()
    );
    let holds = crate::stand_in::HOLDS;
    crate::stand_in::program(&program, &format!("#!/bin/sh\n{keeps}{waits}{holds}"));
    let starter = Starter {
        program,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    };
    (starter, given, let_go)
}

/// The id the holder that keeps its words in `given` was told to
/// hold by, once one was begun.
async fn minted(given: &Path) -> String {
    let began = Instant::now();
    loop {
        let words = fs::read_to_string(given).unwrap_or_default();
        let mut after = words.lines().skip_while(|word| *word != "--id");
        if let Some(id) = after.nth(1) {
            return id.to_owned();
        }
        assert!(
            began.elapsed() < PATIENCE,
            "no holder was begun within {PATIENCE:?}, having been given {words:?}"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// Has this process stand below the program of the hold `now` kept
/// in `held`, and no longer below that of the hold `was`: the one
/// hold the kernel's stand-in shows it below is found by the record
/// its holder keeps, which is laid here as a holder lays it.
fn stands_below(dir: &Path, held: &Path, (was, now): (&str, &str)) {
    fs::remove_file(held.join(format!("{was}.json"))).expect("the record it stood by goes");
    let keeps = json!({
        "id": now, "command": ["pi"], "folder": dir, "holder": std::process::id(),
        "pid": P4242, "parked": false, "since": "2026-11-28T06:00:00Z",
    });
    fs::write(held.join(format!("{now}.json")), keeps.to_string()).expect("its record is laid");
    fs::write(held.join(format!("{now}.sock")), "").expect("its socket stands");
}

/// What `machine`'s worker socket answers this process of who
/// started the hold it runs in.
async fn told(machine: &Shared<Memory>) -> Value {
    let mut answered = answers_each(machine, &[&json!({"StartedOwn": {}})]).await;
    answered.pop().expect("the ask is answered")
}

/// What a session is answered of the hold `lane` that the book keeps
/// no line of, saying `word` beside it.
fn unbooked_saying(lane: &str, word: &str) -> Value {
    let mut own = json!({"held": lane, "by": "unknown"});
    own[word] = json!(true);
    json!({"Ok": {"StartedOwn": own}})
}

/// Sprouts a lane that says `word` below this process's hold, on a
/// machine whose holder answers only once it is let go, and holds
/// what the lane's own process is told of its start to saying
/// `word` twice: while its holder has yet to answer, so the book
/// keeps no line of it and the answer says no `at`, and once the
/// sprout is answered, off the line.
async fn is_told_as_it_lands(word: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, _given, _) = a_machine(dir.path(), "skiff");
    let (starter, given, let_go) = a_holder_that_waits(dir.path());
    machine.starter = Some(Arc::new(starter));
    let mut asked = json!({"words": ["hello"]});
    asked[word] = json!(true);
    let mut sprouting = std::pin::pin!(sprouts(&machine, asked.clone()));
    let lane = tokio::select! {
        lane = minted(&given) => lane,
        began = &mut sprouting => {
            panic!("the sprout {asked} ended before a holder was begun for it: {began:?}")
        }
    };

    stands_below(dir.path(), &machine.held, ("5e551011", &lane));
    let landing = told(&machine).await;
    stands_below(dir.path(), &machine.held, (&lane, "5e551011"));
    fs::write(&let_go, "").expect("its holder is let go");
    let began = sprouting.await;
    assert!(began.is_ok(), "the sprout {asked} begins: {began:?}");
    stands_below(dir.path(), &machine.held, ("5e551011", &lane));
    let landed = told(&machine).await;

    assert_eq!(
        landing,
        unbooked_saying(&lane, word),
        "what the lane is told while its holder has yet to answer"
    );
    let own = &landed["Ok"]["StartedOwn"];
    assert!(
        own.get("at").is_some() && own.get(word) == Some(&json!(true)),
        "the book's line says the same once it is kept: {landed}"
    );
}

// A session started to work with nobody watching reads that word
// once, as it starts. Its node knows the word from the moment it
// mints the hold's id, so it says it from then, and the answer's
// `at` still says whether the book keeps the start's line.
#[tokio::test]
async fn a_lane_that_asks_before_its_start_is_booked_is_told_nobody_attends_it() {
    is_told_as_it_lands("unattended").await;
}

// A rehearsal is known as one by its node's word alone, and a session
// that read no word would lay its asks unmarked, where the person's
// lists show them. So the node says that word from the same moment.
#[tokio::test]
async fn a_rehearsals_lane_that_asks_before_its_start_is_booked_is_told_it_is_one() {
    is_told_as_it_lands("rehearsal").await;
}
