//! A line said typed at the node's own socket: taken from the pi the
//! node proves owns the session, at each line, and from no command
//! that session runs; told back to whoever asks, by the sum alone or
//! by its session too, the newest where two sessions were typed the
//! same words; and bounded by its session's share alone.

use super::*;

/// The session standing on skiff, HARBOR's.
const SESSION: &str = "s-harbour";

/// The pi that owns it, as its presence, the kernel and its log say.
const PI: i32 = P7003;

/// Skiff with HARBOR's session standing on it, strictly fenced, its
/// socket in `dir`, and the same node as HARBOR's own pi asks it.
async fn skiff_and_its_pi(dir: &Path) -> (Shared<Memory>, Shared<Memory>) {
    let skiff = easing_skiff(&dir.join("work.sock"), &["remote"]).await;
    let pi = asked_by(&skiff, PI, Some(started_at(PI)));
    (skiff, pi)
}

/// The word that a line of `words` was typed in `session` at `at`.
fn typed(session: &str, words: &str, at: i64) -> Value {
    json!({"Typed": {"session": session, "sha": sum_of(words.as_bytes()), "at": at}})
}

/// The mark of a line typed in [`SESSION`] at `at`, as it is
/// answered, saying `fenced`.
fn marked(at: i64, fenced: bool) -> Value {
    json!({"Ok": {"WasTyped": {"at": at, "session": SESSION, "machine": "skiff",
                               "joined": null, "fenced": fenced}}})
}

/// Why the process `pid` is refused a line said typed in `session`.
fn not_its_pi(pid: i32, session: &str) -> String {
    words::naming(words::NOT_ITS_PI, pid, session)
}

// A session's files say a line was typed in it and any process of
// the account writes them, so the node keeps the word itself, said
// by the one process it proves is that session's pi. Whoever asks
// is told, and of two things only the node knows: whether a
// terminal was joined, which it can't count of a session in no
// hold, and whether the session's commands were fenced away from
// its pi.
#[tokio::test]
async fn a_line_its_sessions_own_pi_says_typed_is_marked_and_told_to_whoever_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, pi) = skiff_and_its_pi(dir.path()).await;
    let at = now_ms();
    let taken = said(&pi, &typed(SESSION, "make tea", at)).await;
    assert_eq!(taken, json!({"Ok": "Typed"}), "wanted its pi's line taken");
    // Told to an asker nothing is known of. No word says who may
    // trace whom on this machine, so its fence proves nothing.
    assert_eq!(
        said(&skiff, &was_typed("make tea")).await,
        marked(at, false),
        "wanted the mark whole, read as unfenced where a process may trace another"
    );
    assert_eq!(
        said(&skiff, &was_typed("make coffee")).await,
        none_of("WasTyped"),
        "wanted none of words nobody typed"
    );
    // By its session too: its own, and never another's.
    let of = |session: &str| json!({"WasTyped": {"sha": sum_of(b"make tea"), "session": session}});
    assert_eq!(
        said(&skiff, &of(SESSION)).await,
        marked(at, false),
        "wanted the mark of the session named"
    );
    assert_eq!(
        said(&skiff, &of("s-quay")).await,
        none_of("WasTyped"),
        "wanted none of a session typed no such words"
    );
    // Once the kernel lets none trace another of its user, the strict
    // fence its pi shows is read, and the line said again takes the
    // first's place.
    let scope = procs_of(&dir.path().join("work.sock")).join("sys/kernel/yama/ptrace_scope");
    fs::create_dir_all(scope.parent().expect("its folder")).expect("its folder is made");
    fs::write(scope, "1\n").expect("the scope is written");
    let again = at + 1;
    let taken = said(&pi, &typed(SESSION, "make tea", again)).await;
    assert_eq!(taken, json!({"Ok": "Typed"}), "wanted the line taken again");
    assert_eq!(
        said(&skiff, &was_typed("make tea")).await,
        marked(again, true),
        "wanted the later word, read as fenced away from its pi"
    );
}

// HBZALA's ruling (the head's security read): a command a session
// runs is its pi's child and shares its account, and what it would
// forge is exactly this word. It is another process than the one the
// node proves owns the session, so its word is refused whatever it
// names, as is a pi's word for a session it doesn't own and an
// asker the kernel names no process for; and none marks anything.
#[tokio::test]
async fn a_line_said_typed_by_any_but_its_sessions_own_pi_is_refused_and_marks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, pi) = skiff_and_its_pi(dir.path()).await;
    fences_below(&dir.path().join("work.sock"), P7100, PI);
    let command = asked_by(&skiff, P7100, None);
    let refused = [
        (&command, SESSION, not_its_pi(P7100, SESSION), "a command"),
        (&pi, "s-quay", not_its_pi(PI, "s-quay"), "another's session"),
        (
            &skiff,
            SESSION,
            words::UNNAMED.to_owned(),
            "an asker unnamed",
        ),
    ];
    for (asker, session, why, of) in refused {
        let answer = said(asker, &typed(session, "make tea", now_ms())).await;
        refused_as(&answer, &why, of);
    }
    assert_eq!(
        said(&skiff, &was_typed("make tea")).await,
        none_of("WasTyped"),
        "wanted no mark laid by a word refused"
    );
}

// A process's number is taken again once it ends. The node read the
// asker's start as it took the connection up, so a process that
// began at another time than the one that connected is not taken
// for the pi, though it bears the pi's number.
#[tokio::test]
async fn a_line_said_typed_under_a_pis_number_by_a_process_begun_since_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_and_its_pi(dir.path()).await;
    let since = asked_by(&skiff, PI, Some(started_at(PI) + 1));
    let answer = said(&since, &typed(SESSION, "make tea", now_ms())).await;
    refused_as(&answer, words::TAKEN, "a number taken since");
    assert_eq!(
        said(&skiff, &was_typed("make tea")).await,
        none_of("WasTyped"),
        "wanted no mark laid for it"
    );
}

// The store is the node's memory, so nothing a pi says often may
// grow it: a session keeps 256 marks, and its oldest goes first.
#[tokio::test]
async fn a_session_that_says_more_lines_than_its_share_loses_its_oldest_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, pi) = skiff_and_its_pi(dir.path()).await;
    let at = now_ms();
    for nth in 0..=256_i64 {
        let taken = said(&pi, &typed(SESSION, &format!("line {nth}"), at + nth)).await;
        assert_eq!(taken, json!({"Ok": "Typed"}), "wanted line {nth} taken");
    }
    assert_eq!(
        said(&skiff, &was_typed("line 0")).await,
        none_of("WasTyped"),
        "wanted the oldest of 257 let go"
    );
    for nth in [1_i64, 256] {
        assert_eq!(
            said(&skiff, &was_typed(&format!("line {nth}"))).await,
            marked(at + nth, false),
            "wanted line {nth} of 257 kept"
        );
    }
}

/// The session standing on skiff beside HARBOR's, and its pi.
const BESIDE: (&str, i32) = ("s-quay", P7004);

/// Stands [`BESIDE`]'s session on `skiff`, whose socket is in `dir`,
/// unfenced and owned by its pi as its presence, the kernel and its
/// log say, and answers the same node as that pi asks it.
fn quay_and_its_pi(skiff: &Shared<Memory>, dir: &Path) -> Shared<Memory> {
    let socket = dir.join("work.sock");
    let (session, pi) = BESIDE;
    let mut presence = listening(session, &["QUAY01"]);
    presence["owner"] = json!({"pid": pi, "startTicks": started_at(pi)});
    skiff.store.start_here(session, presence, true);
    skiff.read_sessions();
    pi_runs(&socket, pi, UNFENCED);
    holds_log(&socket, pi, session);
    asked_by(skiff, pi, Some(started_at(pi)))
}

/// Whose line of `words` `node` says was typed, and when, asked by
/// the sum alone or of `session` too: none where it tells no mark.
async fn typed_in(
    node: &Shared<Memory>,
    words: &str,
    session: Option<&str>,
) -> Option<(String, i64)> {
    let mut ask = was_typed(words);
    if let Some(session) = session {
        ask["WasTyped"]["session"] = json!(session);
    }
    let answer = said(node, &ask).await;
    let mark = answer.pointer("/Ok/WasTyped")?;
    Some((mark["session"].as_str()?.to_owned(), mark["at"].as_i64()?))
}

// Two sessions may be typed the same words, so a line is named by
// its sum and its session: asked by the sum alone the newest is
// told, and of a session its own. Each session's lines count
// against its own share, so one that says more than its share
// loses its own oldest and never another's.
#[tokio::test]
async fn a_sum_two_sessions_typed_is_told_newest_or_by_session_each_of_its_own_share() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_and_its_pi(dir.path()).await;
    let quays = quay_and_its_pi(&skiff, dir.path());
    let harbours = asked_by(&skiff, PI, Some(started_at(PI)));
    let at = now_ms();
    for (pi, session, at) in [(&quays, BESIDE.0, at), (&harbours, SESSION, at + 1)] {
        let taken = said(pi, &typed(session, "make tea", at)).await;
        assert_eq!(
            taken,
            json!({"Ok": "Typed"}),
            "wanted {session}'s line taken"
        );
    }
    assert_eq!(
        typed_in(&skiff, "make tea", None).await,
        Some((SESSION.to_owned(), at + 1)),
        "wanted the newest told where no session is named"
    );
    assert_eq!(
        typed_in(&skiff, "make tea", Some(BESIDE.0)).await,
        Some((BESIDE.0.to_owned(), at)),
        "wanted the session named told its own"
    );
    // HARBOR's session says 256 lines more, one past its share.
    for nth in 1..=256_i64 {
        let line = typed(SESSION, &format!("line {nth}"), at + 1 + nth);
        let taken = said(&harbours, &line).await;
        assert_eq!(taken, json!({"Ok": "Typed"}), "wanted line {nth} taken");
    }
    assert_eq!(
        typed_in(&skiff, "make tea", Some(SESSION)).await,
        None,
        "wanted the session past its share to lose its own oldest"
    );
    assert_eq!(
        typed_in(&skiff, "make tea", None).await,
        Some((BESIDE.0.to_owned(), at)),
        "wanted the other session's mark left as it was"
    );
}

/// A sum as it is well said.
const SUM: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

// Q6MSGA's ruling on the wire: a word of the wrong shape is still
// one of these words, so it is refused in the page's own words and
// never in a parser's, which would read as a node from before them.
// A word one byte past its bound is refused whole.
#[tokio::test]
async fn a_word_of_a_mark_in_the_wrong_shape_is_refused_in_the_pages_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_, pi) = skiff_and_its_pi(dir.path()).await;
    let (session, sha, at) = (words::SESSION, words::SHA, words::AT);
    let (address, name, from) = (words::ADDRESS, words::NAME, words::FROM);
    let (typed_all, crossed_all) = (words::TYPED_ALL, words::CROSSED_ALL);
    let (was_typed_sha, was_typed_more) = (words::WAS_TYPED_SHA, words::WAS_TYPED_MORE);
    let was_steered_all = words::WAS_STEERED_ALL;
    let now = now_ms();
    let (long, loud) = ("s".repeat(257), SUM.to_ascii_uppercase());
    let crossed = |from: &str, address: &str, typed: Value| {
        json!({"SteerCrossed": {"from": from, "address": address, "name": "1-a.json",
                                "sha": SUM, "typed": typed}})
    };
    let wrong = [
        (
            json!({"Typed": {"session": SESSION, "sha": SUM}}),
            typed_all,
        ),
        (json!({"Typed": "s-harbour"}), typed_all),
        (
            json!({"Typed": {"session": "", "sha": SUM, "at": now}}),
            session,
        ),
        (
            json!({"Typed": {"session": long, "sha": SUM, "at": now}}),
            session,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": loud, "at": now}}),
            sha,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": &SUM[1..], "at": now}}),
            sha,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": SUM, "at": "now"}}),
            at,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": SUM, "at": -1}}),
            at,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": SUM, "at": now - 61_000}}),
            at,
        ),
        (
            json!({"Typed": {"session": SESSION, "sha": SUM, "at": now + 61_000}}),
            at,
        ),
        (json!({"WasTyped": {"session": SESSION}}), was_typed_sha),
        (json!({"WasTyped": {"sha": SUM, "at": now}}), was_typed_more),
        (json!({"WasTyped": {"sha": SUM, "session": 7}}), session),
        (json!({"WasTyped": {"sha": "tea"}}), sha),
        (
            json!({"WasSteered": {"address": "HARBOR", "sha": SUM}}),
            was_steered_all,
        ),
        (
            json!({"WasSteered": {"address": "../x", "name": "a", "sha": SUM}}),
            address,
        ),
        (
            json!({"WasSteered": {"address": "HARBOR", "name": "a/b", "sha": SUM}}),
            name,
        ),
        (
            json!({"WasSteered": {"address": "HARBOR", "name": "a", "sha": "tea"}}),
            sha,
        ),
        (
            json!({"SteerCrossed": {"from": "tern", "address": "HARBOR"}}),
            crossed_all,
        ),
        (crossed("tern", "HARBOR", json!("yes")), crossed_all),
        (crossed("../tern", "HARBOR", json!(true)), from),
        (crossed("tern", "HAR BOR", json!(true)), address),
    ];
    for (ask, why) in wrong {
        let answer = said(&pi, &ask).await;
        refused_as(&answer, why, &ask.to_string());
    }
    // VTE40Q's terms for the head, of every refusal the page says,
    // those of a shape and those of a proof alike.
    for refusal in words::ALL {
        let way = refusal.rsplit_once(": ").map(|(_, way)| way);
        assert!(
            refusal.len() < 240 && way.is_some_and(|way| !way.is_empty()),
            "wanted a refusal under 240 characters that ends on a way: {refusal}"
        );
    }
}
