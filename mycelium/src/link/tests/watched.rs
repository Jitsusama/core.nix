//! The sessions a worker's viewers show, as the end that tells them
//! hears it: a worker reads no status line of another machine's
//! session, so a viewer there drew its own bar for each. A worker's
//! end names those shown in a frame, and each named that goes whole
//! to that worker goes with its `footer` while it is named.
//!
//! The frame is spelt here as it crosses, and a hello read as its
//! line, so these cases name nothing that came with either. Skiff is
//! a machine a person works at; gull is a worker it reached, whose
//! one session works on the quest two of skiff's three sessions are
//! on, a quest skiff keeps nothing of home. The third is on a quest
//! skiff keeps home. Each case reads what skiff said up to a session
//! it starts last, whose name comes after the others': a presence
//! due by then went ahead of it. One case links wren instead, a
//! machine beside skiff that reads whole what works with a session
//! of its own, as a worker does.
//!
//! `watched/` holds the other side of it: a held session no terminal
//! is joined to, which nobody shows but an end that names it.

mod in_view;
mod unjoined;

use super::*;

/// The status line a session says in parts, its left part `left`.
fn footer(left: &str) -> Value {
    json!({"drawn": true, "left": [left]})
}

/// Stands `session` on skiff, on `quest`, saying a footer of `left`
/// and a step, which goes only of a session told whole.
fn stands(skiff: &Memory, session: &str, quest: &str, left: &str) {
    let body = json!({
        "session": session, "quest": quest, "footer": footer(left), "step": "reads",
    });
    skiff.start_here(session, body, true);
}

/// Skiff linked with gull, a worker it reached whose session works
/// on [`KEPT_OPEN`]. Skiff holds tide01 and tide02 on that quest,
/// which go to gull whole, and reef01 on [`KEPT_HOME`], which goes
/// as who it is and where a word reaches it; each says a footer of
/// `first`.
async fn skiff_telling_gull(skiff: &Memory, kept: &std::path::Path) -> SkiffsLink {
    // The link reads each quest's mark under `kept` as it tells.
    places_keeping_home(kept);
    for (session, quest) in [
        ("tide01", KEPT_OPEN),
        ("tide02", KEPT_OPEN),
        ("reef01", KEPT_HOME),
    ] {
        stands(skiff, session, quest, "first");
    }
    let (end, lines, mut writing) = skiff_linking(skiff, (kept, false), DIALLED).await;
    works_on(skiff, &mut writing, "lane-2", KEPT_OPEN).await;
    (end, lines, writing)
}

/// Says over `writing` a session of the far end's own, `session`,
/// that works on `quest`, and waits until skiff holds it.
async fn works_on(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    session: &str,
    quest: &str,
) {
    let own = Frame::presence(
        session.to_owned(),
        json!({"session": session, "quest": quest}),
    );
    says(writing, &[own]).await;
    until(skiff, |store| {
        store.presences().iter().any(|one| one.session == session)
    })
    .await;
}

/// Says over `writing` that gull's viewers show `sessions`, as the
/// frame crosses, and then a session of gull's own, `mark`: skiff
/// holds that one by the time this ends, so it has taken the frame.
async fn shows(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    sessions: &[&str],
    mark: &str,
) {
    let mut line = json!({"Watched": {"sessions": sessions}}).to_string();
    line.push('\n');
    (writing.write_all(line.as_bytes()).await).expect("the far end speaks");
    heard_saying(skiff, writing, mark).await;
}

/// All skiff says over `lines` once a pace has gone by, up to its
/// presence of `mark`, a session it starts then.
async fn told_by(
    skiff: &Memory,
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    mark: &str,
) -> Vec<Frame> {
    tokio::time::advance(paced::PACE).await;
    told_now(skiff, lines, mark).await
}

/// All skiff says over `lines` with no time gone by, up to its
/// presence of `mark`, a session it starts now: what no pace held.
async fn told_now(
    skiff: &Memory,
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    mark: &str,
) -> Vec<Frame> {
    skiff.start_here(mark, json!({"session": mark}), true);
    heard_until(
        lines,
        |frame| matches!(frame, Frame::Presence { session, .. } if session == mark),
    )
    .await
}

/// Each presence of `session` among `heard`, as the footer it says,
/// or says none.
fn footers(heard: &[Frame], session: &str) -> Vec<Option<Value>> {
    let said = heard.iter().filter_map(|frame| match frame {
        Frame::Presence {
            session: of, body, ..
        } if of == session => Some(body.get("footer").cloned()),
        _ => None,
    });
    said.collect()
}

/// Each presence of `session` among `heard`, as the body it says.
fn bodies(heard: &[Frame], session: &str) -> Vec<Value> {
    let said = heard.iter().filter_map(|frame| match frame {
        Frame::Presence {
            session: of, body, ..
        } if of == session => Some(body.clone()),
        _ => None,
    });
    said.collect()
}

/// Fails unless `heard` holds a presence of `session` told `whom`,
/// and none of them says a footer.
fn told_with_no_footer(heard: &[Frame], session: &str, whom: &str) {
    let said = footers(heard, session);
    assert_ne!(
        said,
        [],
        "skiff told {whom} nothing of {session}, so the case names no session skiff \
         tells it of"
    );
    assert!(
        said.iter().all(Option::is_none),
        "{session} went to {whom} with a footer: {said:?}"
    );
}

/// Fails unless `heard` holds a presence of `session` told `whom`,
/// none of them says a footer, and none says its step: it went as
/// who it is, as it does unnamed, and not whole less its footer.
fn told_as_who_it_is(heard: &[Frame], session: &str, whom: &str) {
    told_with_no_footer(heard, session, whom);
    let steps: Vec<Value> = (bodies(heard, session).iter())
        .filter_map(|body| body.get("step").cloned())
        .collect();
    assert_eq!(
        steps,
        [] as [Value; 0],
        "the steps {session} went to {whom} with, which only a session told whole says"
    );
}

#[tokio::test(start_paused = true)]
async fn a_session_a_workers_viewers_show_is_told_it_with_its_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    let before = told_by(&skiff, &mut lines, "zulu-1").await;
    for session in ["tide01", "tide02", "reef01"] {
        told_with_no_footer(&before, session, "gull, a worker that named none,");
    }

    shows(&skiff, &mut writing, &["tide01"], "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&named, "tide01"),
        [Some(footer("first"))],
        "what skiff told gull of tide01, which gull's viewers show and which goes whole to it"
    );
    assert_eq!(
        footers(&named, "tide02"),
        [],
        "what skiff told gull of tide02, which went whole and which gull named in no frame"
    );
}

// Naming a session adds its footer to what goes of it and nothing
// else: each field a worker is told of no session, its fence among
// them, stays cut whoever shows it.
#[tokio::test(start_paused = true)]
async fn a_session_named_is_told_as_it_was_but_for_its_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    let untold = || interest::LAUNCHER.into_iter().chain([interest::UNTOLD]);
    let mut said = json!({"session": "tide03", "quest": KEPT_OPEN, "step": "reads"});
    for field in untold() {
        said[field] = json!([field]);
    }
    said["footer"] = footer("first");
    skiff.start_here("tide03", said, true);
    let before = bodies(&told_by(&skiff, &mut lines, "zulu-1").await, "tide03");
    assert_eq!(
        before.len(),
        1,
        "how often skiff told gull of tide03, which gull's viewers have yet to show: \
         {before:?}"
    );
    assert_eq!(
        before[0].get("step"),
        Some(&json!("reads")),
        "the step skiff told gull of tide03, which goes whole to it"
    );
    for field in untold() {
        assert_eq!(
            before[0].get(field),
            None,
            "the {field} skiff told gull of tide03 before gull named it"
        );
    }

    shows(&skiff, &mut writing, &["tide03"], "lane-3").await;
    let named = bodies(&told_by(&skiff, &mut lines, "zulu-2").await, "tide03");
    let mut with_its_footer = before[0].clone();
    with_its_footer["footer"] = footer("first");
    assert_eq!(
        named,
        [with_its_footer],
        "what skiff told gull of tide03 once gull's viewers show it: what it was told \
         before with its footer, and no field more"
    );
}

// What goes to a worker as who it is, as a session on a quest kept
// home does, is cut to that whoever shows it: a frame opens nothing
// a worker's own sessions and the person's gifts don't.
#[tokio::test(start_paused = true)]
async fn a_session_named_that_goes_as_who_it_is_goes_with_no_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["reef01", "tide01"], "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01, named beside reef01"
    );
    told_as_who_it_is(&named, "reef01", "gull, which named it,");
}

// Nor does saying a session of its own on the quest kept home open
// it: what a worker wants of such a quest it says of its own
// sessions, and only the person's gift lets it read one whole.
#[tokio::test(start_paused = true)]
async fn a_session_named_on_a_quest_kept_home_the_worker_says_goes_with_no_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    works_on(&skiff, &mut writing, "lane-3", KEPT_HOME).await;
    shows(&skiff, &mut writing, &["reef01", "tide01"], "lane-4").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01, named beside reef01"
    );
    told_as_who_it_is(
        &named,
        "reef01",
        "gull, which named it and says a session on its quest,",
    );
}

/// A quest of skiff's that keeps nothing home and that no session
/// of gull's works on.
const APART: &str = "QEST-20261116-APARTQ";

// A session on a quest the worker shares nothing of goes to it as a
// stub of who it is, and naming it changes nothing of that.
#[tokio::test(start_paused = true)]
async fn a_session_named_that_goes_as_a_stub_goes_with_no_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let folder = places_in(dir.path()).quests.join(APART);
    std::fs::create_dir_all(&folder).expect("the quest's folder");
    std::fs::write(
        folder.join("README.md"),
        "---\nstatus: active\n---\n# Row\n",
    )
    .expect("its README");
    // A stub says its session's title, which one told as who it is
    // alone doesn't, so the title tells the two apart.
    let cove = json!({
        "session": "cove01", "quest": APART, "title": "a cove", "footer": footer("first"),
        "step": "reads",
    });
    skiff.start_here("cove01", cove, true);
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["cove01", "tide01"], "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01, named beside cove01"
    );
    told_as_who_it_is(
        &named,
        "cove01",
        "gull, which named it and works on another quest,",
    );
    let titled = named.iter().any(|frame| {
        matches!(frame, Frame::Presence { session, body, .. }
            if session == "cove01" && body["title"] == json!("a cove"))
    });
    assert!(
        titled,
        "cove01 went to gull without its title, so as no stub: {named:?}"
    );
}

// A name longer than any session's id is held as naming none, so
// what an end keeps of a frame is bounded by more than its count:
// a session so named, could one stand, goes as it did, and one
// named by the longest name held goes with its footer.
#[tokio::test(start_paused = true)]
async fn a_name_past_128_bytes_names_no_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let long = format!("tide{}", "0".repeat(125));
    let longest = format!("tide{}", "1".repeat(124));
    stands(&skiff, &long, KEPT_OPEN, "first");
    stands(&skiff, &longest, KEPT_OPEN, "first");
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &[&long, &longest, "tide01"], "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01, named beside a name of 129 bytes"
    );
    assert_eq!(
        footers(&named, &longest).last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of the session it named by 128 bytes"
    );
    told_with_no_footer(&named, &long, "gull, which named it by 129 bytes,");
}

/// `count` names no session of skiff's goes by, numbered from `from`.
fn unheld(from: usize, count: usize) -> Vec<String> {
    (from..from + count).map(|n| format!("s{n}")).collect()
}

/// `first`, then each of `rest`, as the names of one frame.
fn names<'a>(first: &[&'a str], rest: &'a [String]) -> Vec<&'a str> {
    let mut names = first.to_vec();
    names.extend(rest.iter().map(String::as_str));
    names
}

// A name left out is still one the frame said: sixty-four names and
// one past 128 bytes are sixty-five, and the frame is dropped whole.
#[tokio::test(start_paused = true)]
async fn a_name_past_128_bytes_counts_toward_the_bound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["tide01"], "lane-3").await;
    told_by(&skiff, &mut lines, "zulu-1").await;

    let long = vec!["s".repeat(129)];
    let more = unheld(2, 63);
    let mut past = names(&["tide02"], &more);
    past.extend(names(&[], &long));
    let before = crate::lines::said().len();
    shows(&skiff, &mut writing, &past, "lane-4").await;
    stands(&skiff, "tide01", KEPT_OPEN, "second");
    stands(&skiff, "tide02", KEPT_OPEN, "second");
    let after = told_by(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&after, "tide01"),
        [Some(footer("second"))],
        "what skiff told gull of tide01, named in the frame before one of sixty-four \
         names and one more of 129 bytes"
    );
    assert_eq!(
        footers(&after, "tide02"),
        [],
        "what skiff told gull of tide02, named only in a frame of sixty-four names and \
         one more of 129 bytes"
    );
    let said = said_past(before, "gull said it shows 65 of skiff's sessions");
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says it dropped a frame whose last name is left out: \
         {said:?}"
    );
}

// A machine beside this one reads whole what works with a session
// of its own, and a viewer there shows such a session over the
// two machines' own link: it is told the footer as a worker is.
#[tokio::test(start_paused = true)]
async fn a_session_a_machine_beside_shows_is_told_it_with_its_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    places_keeping_home(dir.path());
    stands(&skiff, "tide01", KEPT_OPEN, "first");
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (dir.path(), true), SIBLING).await;
    works_on(&skiff, &mut writing, "wren-2", KEPT_OPEN).await;
    // An end is told whole until each has said what it is, so only
    // what skiff said last of the session is a sibling's reading.
    let before = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&before, "tide01").last(),
        Some(&None),
        "what skiff last told wren of tide01, wren having named none"
    );

    shows(&skiff, &mut writing, &["tide01"], "wren-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&named, "tide01"),
        [Some(footer("first"))],
        "what skiff told wren of tide01, which wren's viewers show and which works with \
         a session of wren's"
    );
}

// A footer moves as its session's step does, and to a worker a
// step alone waits ten minutes. One named goes on the pace of an
// end told whole; one not named goes as it did.
#[tokio::test(start_paused = true)]
async fn a_named_sessions_footer_alone_moving_goes_on_the_pace() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["tide01"], "lane-3").await;
    told_by(&skiff, &mut lines, "zulu-1").await;

    stands(&skiff, "tide01", KEPT_OPEN, "second");
    stands(&skiff, "tide02", KEPT_OPEN, "second");
    let at_once = told_now(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&at_once, "tide01"),
        [],
        "what skiff told gull of tide01 before a pace had gone by since it last went, \
         its footer alone having moved"
    );
    let moved = told_by(&skiff, &mut lines, "zulu-3").await;
    assert_eq!(
        footers(&moved, "tide01"),
        [Some(footer("second"))],
        "what skiff told gull of tide01 within a pace of its footer alone moving, gull \
         having named it"
    );
    assert_eq!(
        footers(&moved, "tide02"),
        [],
        "what skiff told gull of tide02 within a pace of its footer alone moving, gull \
         having named it in no frame"
    );
}

#[tokio::test(start_paused = true)]
async fn a_session_named_no_more_goes_once_without_its_footer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["tide01"], "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01 while gull named it"
    );

    shows(&skiff, &mut writing, &[], "lane-4").await;
    let unnamed = told_by(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&unnamed, "tide01"),
        [None],
        "what skiff told gull of tide01 once gull's frame named it no more"
    );
}

// The bound is the most a frame names, which an end's hello says:
// one of sixty-four is taken whole.
#[tokio::test(start_paused = true)]
async fn a_frame_naming_as_many_as_an_end_takes_is_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    let more = unheld(1, 63);
    let mut most = names(&[], &more);
    most.push("tide01");
    shows(&skiff, &mut writing, &most, "lane-3").await;
    let named = told_by(&skiff, &mut lines, "zulu-1").await;
    assert_eq!(
        footers(&named, "tide01").last(),
        Some(&Some(footer("first"))),
        "what skiff last told gull of tide01, the last name of a frame of sixty-four"
    );
}

// An end says what it likes, so a frame is bounded: one naming
// more than sixty-four is dropped whole, what stood before it
// stands, and the log of the end that dropped it says so once.
#[tokio::test(start_paused = true)]
async fn a_frame_naming_more_than_an_end_takes_is_dropped_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, mut writing) = skiff_telling_gull(&skiff, dir.path()).await;
    shows(&skiff, &mut writing, &["tide01"], "lane-3").await;
    told_by(&skiff, &mut lines, "zulu-1").await;

    let more = unheld(3, 63);
    let past = names(&["tide02", "reef01"], &more);
    let before = crate::lines::said().len();
    shows(&skiff, &mut writing, &past, "lane-4").await;
    shows(&skiff, &mut writing, &past, "lane-5").await;
    stands(&skiff, "tide01", KEPT_OPEN, "second");
    stands(&skiff, "tide02", KEPT_OPEN, "second");
    let after = told_by(&skiff, &mut lines, "zulu-2").await;
    assert_eq!(
        footers(&after, "tide01"),
        [Some(footer("second"))],
        "what skiff told gull of tide01, named in the frame before the one of sixty-five"
    );
    assert_eq!(
        footers(&after, "tide02"),
        [],
        "what skiff told gull of tide02, named only in a frame of sixty-five"
    );
    let said = said_past(before, "gull said it shows 65 of skiff's sessions");
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says it dropped a frame of sixty-five, two having come: \
         {said:?}"
    );
    assert!(
        said[0].contains("this end takes 64 at most, as its hello says")
            && said[0].contains("what gull named before stands")
            && said[0].ends_with("once gull's viewers show 64 of skiff's sessions or fewer."),
        "skiff's line of the frame it dropped says the bound, what stands and what mends \
         it: {said:?}"
    );
    assert!(
        past.iter().all(|name| !said[0].contains(name)),
        "skiff's line of the frame it dropped says none of the names it said: {said:?}"
    );
}

// A worker's end sends the frame only to an end whose hello says
// it takes it, so an end that takes it says so.
#[tokio::test(start_paused = true)]
async fn an_end_says_in_its_hello_that_it_takes_the_sessions_shown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut lines, _writing) = skiff_telling_gull(&skiff, dir.path()).await;
    let first = within_patience(lines.next_line()).await;
    let hello = first
        .and_then(Result::ok)
        .flatten()
        .expect("skiff says a first line");
    let hello: Value = serde_json::from_str(&hello).expect("a line of JSON");
    assert_eq!(
        hello.pointer("/Hello/watched"),
        Some(&json!(true)),
        "skiff's hello says it takes the sessions a worker's viewers show: {hello}"
    );
    assert_eq!(
        hello.pointer("/Hello/watched_most"),
        Some(&json!(64)),
        "and how many names of them it takes in one frame: {hello}"
    );
}
