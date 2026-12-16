//! A line of a session that lives on its machine, sent before its
//! link had said that session's presence: it goes again behind the
//! presence, as one whose sayer lived nowhere there does.
//!
//! A machine that hears another as a worker takes a line only from
//! a sender holding a presence through the link, waits two minutes
//! for one and, where 64 more wait, lets the oldest go. A link says
//! a line as the store's watch tells of it, and a presence the watch
//! told nothing of only at its next keep, so a session's first line
//! can cross up to a minute ahead of its presence. Such a line was
//! counted as sent and left out of what is said again, since its
//! sayer lived: one the far end let go meanwhile reached it by no
//! frame of that link.
//!
//! A worker's link leaves a session past the most it tells another
//! worker untold. A line signed with a name that such a session and
//! one the link comes to tell both answer to is the other's as much,
//! and goes again behind that one's presence; and a reading of
//! presence that says nothing of some session judges no name, so
//! a line that went by one goes again as well.
//!
//! And a line of a session a worker's link leaves the other end
//! untold of, past the most it tells another worker: it goes once,
//! since no presence of that session is said while it is left so.
//! One left untold while the other end has yet to say its machine
//! may be told at that word, so its line goes again behind its
//! presence.
//!
//! And an answer goes behind its sayer's presence the other way: one
//! a session gave before it came to live on a worker this machine
//! reached is held from that worker until a session there says the
//! name that signed it, goes then, and is noted as held there. A
//! link holds such an answer for the two hours a node counts a
//! question as waiting, through its keeps and while the row the
//! session left holds its name; every other line it holds an hour,
//! and an answer too where one follows no sender.

use super::*;

/// Lets skiff's link do all its opening left it owing. A change
/// of presence is held no longer than a beat
/// ([`store::PRESENCE_BEAT`]), so three of them, let pass as
/// [`time_passes`] lets time pass, end behind each pass over
/// presence a held change makes and behind the look due
/// meanwhile, and in the millisecond of no look, which fall due
/// a second apart. A look due after it is not waited for: none
/// passes over presence in these cases, where no machine is
/// leaving, no stub is told and no park ended.
async fn at_rest() {
    time_passes(store::PRESENCE_BEAT * 3).await;
}

/// The id of the `n`th of skiff's sessions that fill what an
/// older worker is told.
fn ebb(n: usize) -> String {
    format!("ebb{n:03}")
}

/// What the `n`th of them says of itself: no address but its id.
fn lane(n: usize) -> Value {
    json!({"session": ebb(n), "addresses": [], "groups": []})
}

// The watch tells of the line and misses the start of the session
// that said it, so the link says the line, at once or first in its
// next keep, and the presence behind it in that keep. The line is
// owed again behind that presence,
// once: the far end may have let it go, and answers one it kept
// unsaid. The link is at rest before the session starts
// ([`at_rest`]), so no pass over presence that its opening left it
// owing reads the session ahead of its line; and it is read until
// both have gone, since no count of rounds says a keep has run.
#[tokio::test(start_paused = true)]
async fn a_line_that_went_ahead_of_its_living_sayers_presence_goes_again_behind_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    let (_end, mut lines, _writing) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    at_rest().await;
    let sayer = |state: &str| json!({"session": "ebb002", "addresses": ["EBB002"], "state": state});
    skiff.miss_start("ebb002", sayer("listening"), true);
    let (ahead, said) = line_to(0, "EBB002", "@WREN09");
    skiff.send_here(&ahead, said);

    let heard = keeps_until(&mut lines, |heard| {
        heard.iter().any(|frame| presence_of(frame, "ebb002")) && times(heard, &ahead) >= 2
    })
    .await;
    let came = heard.iter().position(|frame| presence_of(frame, "ebb002"));
    let went: Vec<usize> = (heard.iter().enumerate())
        .filter(|(_, frame)| message_of(frame, &ahead))
        .map(|(nth, _)| nth)
        .collect();
    let Some(came) = came else {
        panic!("the presence of the line's sayer was said in none of sixty rounds: {heard:?}");
    };
    assert_eq!(
        went.len(),
        2,
        "the line went {} times, where it is owed once ahead of its sayer's presence and \
         once behind it: {heard:?}",
        went.len()
    );
    assert!(
        went[0] < came && came < went[1],
        "the line went as frames {went:?} and its sayer's presence as frame {came}, where \
         the presence is owed between the two: {heard:?}"
    );

    // Its sayer's presence moves after: the line is the far end's
    // by now, and goes no more.
    skiff.start_here("ebb002", sayer("busy"), true);
    let moved = |heard: &[Frame]| heard.iter().any(|frame| presence_of(frame, "ebb002"));
    let mut heard = keeps_until(&mut lines, moved).await;
    assert!(
        moved(&heard),
        "its presence, moved, was said in none of sixty rounds: {heard:?}"
    );
    heard.extend(through_keeps(&mut lines, 2).await);
    assert_eq!(
        times(&heard, &ahead),
        0,
        "a line said again went a third time as its sayer's presence moved: {heard:?}"
    );
}

/// Skiff's end with wren, a worker beside it that neither made, as
/// [`skiff_linking`] links the two, but that wren's hello is one
/// from before the word `many`: a worker tells such an end no more
/// than [`stubs::MOST_FROM`] of its sessions.
async fn skiff_linking_an_older_wren(skiff: &Memory, kept: &std::path::Path) -> SkiffsLink {
    let (near, pipe) = tokio::io::duplex(1 << 16);
    let shaped = |connection: Connection| Connection {
        worker: false,
        ..connection
    };
    let shares = (places_in(kept), shaped);
    let end = end_shaped((skiff, "skiff"), near, (kept, true), shares);
    let (reading, mut writing) = tokio::io::split(pipe);
    let lines = BufReader::new(reading).lines();
    let mut opening = SIBLING.opening(&["lane-9"], "link-older");
    let Frame::Hello(hello) = &mut opening[0] else {
        panic!("an opening begins with a hello");
    };
    hello.many = false;
    says(&mut writing, &opening).await;
    until(skiff, |store| {
        (store.presences().iter()).any(|one| one.session == "link-older")
    })
    .await;
    (end, lines, writing)
}

/// Skiff linked to an older wren and at rest, with 65 sessions of
/// which wren is told 64: tide01, the last by its id, is left
/// untold and answers to SHOAL too. Then ebb999, which answers to
/// SHOAL as well, starts unseen: the link has passed over it at
/// no time, so it is neither told nor left untold. The store
/// here reads presence afresh at each asking, so its next reading
/// holds ebb999. The folders' keeps a reading for a minute at
/// most, or until its watch tells of a change of presence, and
/// holds a session whose start the watch missed from the first of
/// those: what these cases hold of a shared name is held there
/// from then.
async fn skiff_leaving_tide01_untold(skiff: &Memory, kept: &std::path::Path) -> SkiffsLink {
    for n in 0..stubs::MOST_FROM {
        skiff.start_here(&ebb(n), lane(n), true);
    }
    let tide = json!({"session": "tide01", "addresses": ["TIDE01", "SHOAL"]});
    skiff.start_here("tide01", tide, true);
    let link = skiff_linking_an_older_wren(skiff, kept).await;
    at_rest().await;
    let unseen = json!({"session": "ebb999", "addresses": ["SHOAL"]});
    skiff.miss_start("ebb999", unseen, true);
    link
}

// A name may be answered to by two of a machine's sessions, as an
// address one took up from another. Where the link leaves one of
// them untold and comes to tell the other, a line signed with the
// name is the other's as much, so it is remembered and goes again
// behind that one's presence; and a line whose sayer lives nowhere
// is remembered as ever, whoever is left untold. A line goes as
// SHOAL and one as EBB998 while ebb999 has started unseen
// ([`skiff_leaving_tide01_untold`]) and ebb998 has not started.
// Once both lines have gone ebb998 starts and two of the 64 end,
// in that order, so that tide01 is past the 64 at each step, and
// both are told in their places, tide01 still behind them.
#[tokio::test(start_paused = true)]
async fn a_line_goes_again_behind_a_told_sayer_though_one_left_untold_answers_to_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    let (_end, mut lines, _writing) = skiff_leaving_tide01_untold(&skiff, dir.path()).await;
    let (shared, said) = line_to(0, "SHOAL", "@WREN09");
    skiff.send_here(&shared, said);
    let (unborn, said) = line_to(1, "EBB998", "@WREN09");
    skiff.send_here(&unborn, said);
    let mut heard = keeps_until(&mut lines, |heard| {
        times(heard, &shared) >= 1 && times(heard, &unborn) >= 1
    })
    .await;
    let born = json!({"session": "ebb998", "addresses": ["EBB998"]});
    skiff.start_here("ebb998", born, true);
    for n in 0..2 {
        skiff.start_here(&ebb(n), lane(n), false);
    }
    let again = keeps_until(&mut lines, |heard| {
        times(heard, &shared) >= 1 && times(heard, &unborn) >= 1
    })
    .await;
    heard.extend(again);

    let came = heard.iter().position(|frame| presence_of(frame, "ebb999"));
    let went: Vec<usize> = (heard.iter().enumerate())
        .filter(|(_, frame)| message_of(frame, &shared))
        .map(|(nth, _)| nth)
        .collect();
    let Some(came) = came else {
        panic!("ebb999 was told in none of sixty rounds, two of the 64 ahead ended: {heard:?}");
    };
    assert_eq!(
        went.len(),
        2,
        "the line said as SHOAL went {} times, where it is owed once ahead of the \
         presence of ebb999, which the link comes to tell and which answers to SHOAL, and once \
         behind it, though tide01, left untold, answers to SHOAL too: {heard:?}",
        went.len()
    );
    assert!(
        went[0] < came && came < went[1],
        "the line said as SHOAL went as frames {went:?} and the presence of ebb999 as \
         frame {came}, where the presence is owed between the two: {heard:?}"
    );
    assert_eq!(
        times(&heard, &unborn),
        2,
        "the line said as EBB998 went {} times, where one whose sayer lived nowhere is \
         owed again behind that sayer's presence, whoever else is left untold: {heard:?}",
        times(&heard, &unborn)
    );
    assert!(
        !heard.iter().any(|frame| presence_of(frame, "tide01")),
        "wren was told of tide01, which is still the last of 65 by its id: {heard:?}"
    );
}

// A reading of presence that says nothing of some session may
// lack the very one that shares a name with one left untold, so
// it judges no name: a line that goes while such a reading is all
// there is to read is remembered, and goes again behind the
// presence of the session the reading left out, once that is read
// and told. The presence of ebb999 is `unread` as the line goes as
// SHOAL, `how` saying in which way; it reads again once the line
// has gone, and one of the 64 ends.
async fn goes_again_once_ebb999_is_read(unread: fn(&Memory, &[&str]), how: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    let (_end, mut lines, _writing) = skiff_leaving_tide01_untold(&skiff, dir.path()).await;
    unread(&skiff, &["ebb999"]);
    let (shared, said) = line_to(0, "SHOAL", "@WREN09");
    skiff.send_here(&shared, said);
    let mut heard = keeps_until(&mut lines, |heard| times(heard, &shared) >= 1).await;
    unread(&skiff, &[]);
    skiff.start_here(&ebb(0), lane(0), false);
    let again = keeps_until(&mut lines, |heard| times(heard, &shared) >= 1).await;
    heard.extend(again);

    assert!(
        heard.iter().any(|frame| presence_of(frame, "ebb999")),
        "ebb999 was told in none of sixty rounds, its presence read again and one of the \
         64 ahead of it ended: {heard:?}"
    );
    assert_eq!(
        times(&heard, &shared),
        2,
        "the line said as SHOAL went {} times, where it is owed once as the reading of \
         presence {how}, ebb999 unread, and once behind the presence of ebb999, which \
         answers to SHOAL: such a reading says of no name that only sessions left untold \
         answer to it: {heard:?}",
        times(&heard, &shared)
    );
}

// A reading comes up short where a file wasn't read for a cause
// that may pass.
#[tokio::test(start_paused = true)]
async fn a_line_judged_by_a_reading_that_came_up_short_goes_again_behind_its_sayer() {
    goes_again_once_ebb999_is_read(Memory::refuse_presences, "came up short").await;
}

// A reading is whole and leaves a session out where its file,
// still there, was read as none, as one given up unread is.
#[tokio::test(start_paused = true)]
async fn a_line_judged_by_a_reading_that_left_one_out_goes_again_behind_its_sayer() {
    goes_again_once_ebb999_is_read(Memory::give_up_presences, "left one out").await;
}

// A worker tells another worker no more of its sessions than that
// one keeps, and leaves each past them untold. No presence of such
// a session is said while it is left so, and each line remembered
// of it would hold, an hour long, a place of those kept for the
// lines that are owed. So its line goes once, also where the
// session comes to be told as the others end, and though a session
// of another machine answers to its name, as a lane of the same
// quest there does, and one of its own machine that has ended:
// only this machine's living sessions are told over its link.
// Skiff has 65 sessions and tide01 is the last by its id; a lane
// on tern answers to TIDE01 too, and so does tide00, which ended.
#[tokio::test(start_paused = true)]
async fn a_line_of_a_session_left_untold_goes_once_though_it_is_told_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    for n in 0..stubs::MOST_FROM {
        skiff.start_here(&ebb(n), lane(n), true);
    }
    let beside = json!({"session": "lane-7", "addresses": ["TIDE01"]});
    skiff
        .put_presence("lane-7", "tern", &beside)
        .expect("a memory store puts");
    let ended = json!({"session": "tide00", "addresses": ["TIDE01"]});
    skiff.start_here("tide00", ended, false);
    let (_end, mut lines, _writing) = skiff_linking_an_older_wren(&skiff, dir.path()).await;
    let (own, said) = line_to(0, "TIDE01", "@WREN09");
    skiff.send_here(&own, said);
    let heard = keeps_until(&mut lines, |heard| times(heard, &own) >= 1).await;
    assert!(
        !heard.iter().any(|frame| presence_of(frame, "tide01")),
        "wren is told 64 of skiff's 65 sessions, so nothing of the last by its id: {heard:?}"
    );
    assert_eq!(
        times(&heard, &own),
        1,
        "the line of a session left untold went {} times, where it is owed once, being for \
         a session of wren's: {heard:?}",
        times(&heard, &own)
    );

    for n in 0..stubs::MOST_FROM {
        skiff.start_here(&ebb(n), lane(n), false);
    }
    let told = |heard: &[Frame]| heard.iter().any(|frame| presence_of(frame, "tide01"));
    let mut after = keeps_until(&mut lines, told).await;
    assert!(
        told(&after),
        "tide01 was told in none of sixty rounds, the 64 ahead of it ended: {after:?}"
    );
    after.extend(through_keeps(&mut lines, 2).await);
    assert_eq!(
        times(&after, &own),
        0,
        "a line that went while its sayer was left untold was said again behind that \
         sayer's presence, told after: {after:?}"
    );
}

/// Skiff's end with wren, a worker beside it that neither made, as
/// [`skiff_linking`] links the two, but that wren has yet to say
/// its machine: it has said its hello, its Have and a session of
/// its own. A worker tells an end it has yet to hear a worker no
/// more than [`stubs::MOST_FROM`] of its sessions. Where the hello
/// says wren takes `many`, as many as a worker tells another, it
/// is told the others once it says it is a worker; where it is
/// one from before that word, it is told no more for that. One
/// that says it is no worker is told every session, either way.
async fn skiff_linking_a_wren_yet_to_say_its_machine(
    skiff: &Memory,
    kept: &std::path::Path,
    many: bool,
) -> SkiffsLink {
    let (near, pipe) = tokio::io::duplex(1 << 16);
    let shaped = |connection: Connection| Connection {
        worker: false,
        ..connection
    };
    let shares = (places_in(kept), shaped);
    let end = end_shaped((skiff, "skiff"), near, (kept, true), shares);
    let (reading, mut writing) = tokio::io::split(pipe);
    let lines = BufReader::new(reading).lines();
    let mut opening = SIBLING.opening(&["lane-9"], "link-unheard");
    assert!(
        matches!(opening.remove(2), Frame::Machine(_)),
        "an opening's third word is its machine"
    );
    let Frame::Hello(hello) = &mut opening[0] else {
        panic!("an opening begins with a hello");
    };
    hello.many = many;
    says(&mut writing, &opening).await;
    until(skiff, |store| {
        (store.presences().iter()).any(|one| one.session == "link-unheard")
    })
    .await;
    (end, lines, writing)
}

/// Tide01, the last by its id of skiff's 65 sessions, says a line
/// while wren has yet to say its machine and is left untold of
/// it, as an end a worker has yet to hear is told no more than
/// [`stubs::MOST_FROM`]. Wren, which takes `many` or is an end
/// from before that word, says `word` then, and is told tide01
/// for it: `why` says why. The line is owed once ahead of
/// tide01's presence and once behind it, as any living sayer's
/// is, since nothing says before that word who it will have told.
async fn goes_again_once_wren_says(many: bool, word: Frame, why: &str) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    for n in 0..stubs::MOST_FROM {
        skiff.start_here(&ebb(n), lane(n), true);
    }
    let tide = json!({"session": "tide01", "addresses": ["TIDE01"]});
    skiff.start_here("tide01", tide, true);
    let (_end, mut lines, mut writing) =
        skiff_linking_a_wren_yet_to_say_its_machine(&skiff, dir.path(), many).await;
    at_rest().await;
    let (own, said) = line_to(0, "TIDE01", "@WREN09");
    skiff.send_here(&own, said);
    let mut heard = keeps_until(&mut lines, |heard| times(heard, &own) >= 1).await;
    assert!(
        !heard.iter().any(|frame| presence_of(frame, "tide01")),
        "wren, yet to say its machine, was told of tide01, the last of skiff's 65 \
         sessions by its id, where it is told 64 until it says its machine: {heard:?}"
    );

    says(&mut writing, &[word]).await;
    let again = keeps_until(&mut lines, |heard| times(heard, &own) >= 1).await;
    heard.extend(again);
    let came = heard.iter().position(|frame| presence_of(frame, "tide01"));
    let went: Vec<usize> = (heard.iter().enumerate())
        .filter(|(_, frame)| message_of(frame, &own))
        .map(|(nth, _)| nth)
        .collect();
    let Some(came) = came else {
        panic!("tide01 was told in none of sixty rounds, where {why}: {heard:?}");
    };
    assert_eq!(
        went.len(),
        2,
        "the line tide01 said went {} times, where it is owed once ahead of the presence \
         of tide01, left untold until wren said its machine, and once behind it: {heard:?}",
        went.len()
    );
    assert!(
        went[0] < came && came < went[1],
        "the line tide01 said went as frames {went:?} and its presence as frame {came}, \
         where the presence is owed between the two: {heard:?}"
    );
}

// A worker that links another has yet to hear what that end's
// machine is as the link opens, and until it does tells it no more
// of its sessions than an older end keeps. Wren says it is a
// worker that takes as many as this one tells, and is told the
// rest then.
#[tokio::test(start_paused = true)]
async fn a_line_of_a_session_untold_until_the_far_end_says_its_machine_goes_again() {
    let why = "wren said it is a worker, which is told 256";
    goes_again_once_wren_says(true, SIBLING.declaring(), why).await;
}

// An end from before the word `many` keeps 64 of a worker's
// sessions where it is a worker itself, and every one where it is
// not: wren says it is no worker, and is told each then.
#[tokio::test(start_paused = true)]
async fn a_line_of_a_session_untold_until_an_older_end_says_it_is_no_worker_goes_again() {
    let no_worker = Far {
        costs: Some(false),
        ..SIBLING
    };
    let why = "wren said it is no worker, which is told each session";
    goes_again_once_wren_says(false, no_worker.declaring(), why).await;
}

// An answer follows its sender only to a worker this end reached by
// its way in. Skiff is a lasting machine here, which passes each
// line an end can use and so judges this one, and wren a worker it
// reached by no way in: a session wren sent says it answers to
// 7ARV2T, and an answer signed 7ARV2T for osprey's session stays on
// skiff, up to a line said after it. Over such a link the far end
// may only tell of a session another machine holds, and an answer
// sent after it would go back the way it came.
#[tokio::test]
async fn an_answer_follows_its_sayer_to_no_worker_reached_by_no_way_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let ospreys = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    skiff
        .put_presence("osprey-1", "osprey", &ospreys)
        .expect("a memory store puts");
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (dir.path(), false), SIBLING).await;
    says(&mut writing, &[reached_by("lane-1", &["7ARV2T"])]).await;
    until(&skiff, |store| {
        (store.presences().iter()).any(|one| one.session == "lane-1")
    })
    .await;
    let (answer, marker) = (recent(0, "7ARV2T", 0), recent(0, "7ARV2T", 1));
    let body = json!({"id": answer, "from": "7ARV2T", "to": ["@20KSI7"], "re": "asked"});
    skiff.send_here(&answer, body);
    said(&skiff, &marker, "#nobody");
    let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    assert!(
        !early.iter().any(|frame| message_of(frame, &answer)),
        "an answer for osprey's session followed its sayer to wren: {early:?}"
    );
}

// A worker's lane is kept with a name no session holds, and lists it
// still once a session here comes to go by it. What that session
// answers a peer elsewhere is its own, and tern's lane is another
// session: the answer stays on skiff, up to a line said after it.
#[tokio::test]
async fn an_answer_follows_its_sayer_to_no_worker_whose_lane_only_shares_its_name() {
    let skiff = Memory::default();
    let ospreys = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    skiff
        .put_presence("osprey-1", "osprey", &ospreys)
        .expect("a memory store puts");
    let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
    says(&mut far_writing, &[reached_by("lane-1", &["7ARV2T"])]).await;
    // Kept with the name first, or the lane is kept without it and
    // nothing here could send it the answer.
    until(&skiff, |store| {
        (store.presences().iter())
            .any(|one| one.session == "lane-1" && one.body["addresses"] == json!(["7ARV2T"]))
    })
    .await;
    let holder = json!({"session": "lane-0", "addresses": ["7ARV2T"]});
    skiff.start_here("lane-0", holder, true);
    let (answer, marker) = (recent(0, "7ARV2T", 0), recent(0, "7ARV2T", 1));
    let body = json!({"id": answer, "from": "7ARV2T", "to": ["@20KSI7"], "re": "asked"});
    skiff.send_here(&answer, body);
    said(&skiff, &marker, "#nobody");
    let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    assert!(
        !early.iter().any(|frame| message_of(frame, &answer)),
        "an answer of a session living here went to tern's lane: {early:?}"
    );
    assert!(
        (skiff.presences().iter())
            .any(|one| one.session == "lane-1" && one.body["addresses"] == json!(["7ARV2T"])),
        "tern's lane lists the name still, so its holder here is what kept the answer back"
    );
}

/// Keeps on skiff the answer `id` that 7ARV2T gave 20KSI7, osprey's:
/// as said on kestrel, a worker, where `labelled`, and as a session
/// of skiff's own said it otherwise, which has ended here since and
/// left its row, as one carried to another machine does.
pub(super) fn answered(skiff: &Memory, id: &str, labelled: bool) {
    let mut body = json!({"id": id, "from": "7ARV2T", "to": ["@20KSI7"], "re": "asked"});
    body["text"] = json!("done");
    if labelled {
        body["worker"] = json!("kestrel");
    } else {
        let ended = json!({"session": "lane-0", "addresses": ["7ARV2T"]});
        skiff.start_here("lane-0", ended, false);
    }
    skiff.send_here(id, body);
}

/// The session that signs 7ARV2T answers osprey's 20KSI7 and comes
/// to live on tern, a worker skiff reached by its way in. The answer
/// is held from tern until a session there says the name, and goes
/// then, ahead of what is said after; a line of the same sender that
/// answers nothing stays. Skiff notes the answer as held at tern and
/// not as sent there, so its node still tells the sender where it
/// reached nobody it was for, and notes as sent a line that is for
/// tern's session.
async fn an_answer_goes_behind_its_sayer_to_tern(labelled: bool) {
    let skiff = Memory::default();
    let ospreys = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    skiff
        .put_presence("osprey-1", "osprey", &ospreys)
        .expect("a memory store puts");
    let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
    let (answer, aside) = (recent(0, "7ARV2T", 0), recent(0, "7ARV2T", 1));
    answered(&skiff, &answer, labelled);
    let unanswering = json!({"id": aside, "from": "7ARV2T", "to": ["@20KSI7"], "text": "aside"});
    skiff.send_here(&aside, unanswering);
    // Signed as the two before it, so its id sorts behind theirs and
    // the link takes it last by its watch and by its catch-up alike.
    let marker = recent(0, "7ARV2T", 2);
    said(&skiff, &marker, "#nobody");
    let early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    let either = |frame: &Frame| message_of(frame, &answer) || message_of(frame, &aside);
    assert!(
        !early.iter().any(either),
        "a line for osprey's session went to tern ahead of its sayer: {early:?}"
    );

    // Tern's frames are taken in turn, so its session's line is kept
    // only once all its presence let go has gone.
    let terns = recent(0, "7ARV2T", 3);
    let says_the_name = [reached_by("lane-1", &["7ARV2T"]), signed(&terns, "7ARV2T")];
    says(&mut far_writing, &says_the_name).await;
    until(&skiff, |store| store.message(&terns).is_some()).await;
    let (theirs, after) = (recent(0, "16V6F4", 4), recent(0, "16V6F4", 5));
    said(&skiff, &theirs, "@7ARV2T");
    said(&skiff, &after, "#nobody");
    let went = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
    assert!(
        went.iter().any(|frame| message_of(frame, &answer)),
        "the answer went behind its sayer's presence: {went:?}"
    );
    assert!(
        !went.iter().any(|frame| message_of(frame, &aside)),
        "one that answers nothing follows nobody: {went:?}"
    );
    let noted = |sent: bool| Some(vec![("tern".to_owned(), sent)]);
    assert_eq!(
        skiff.far_has(&answer),
        noted(false),
        "it is noted as held at tern, having reached nobody it was for"
    );
    assert_eq!(
        skiff.far_has(&theirs),
        noted(true),
        "as one for tern's own session is noted as sent there"
    );
}

#[tokio::test]
async fn an_answer_said_on_a_worker_goes_behind_its_sayer_to_the_worker_it_moved_to() {
    an_answer_goes_behind_its_sayer_to_tern(true).await;
}

#[tokio::test]
async fn an_answer_said_here_goes_behind_its_sayer_to_the_worker_it_moved_to() {
    an_answer_goes_behind_its_sayer_to_tern(false).await;
}

/// The last turn of ten minutes, by the real clock, that fell two
/// hours ago or before, in milliseconds: a link an answer follows
/// its sender over sets aside one sent before it.
fn answers_turn() -> i64 {
    let ten = 10 * 60_000;
    (now() - crate::unanswered::WITHIN_MS).div_euclid(ten) * ten
}

/// The id of the `n`th line 7ARV2T said, sent `minutes` ago.
pub(super) fn ago(minutes: i64, n: usize) -> String {
    recent(minutes * 60_000, "7ARV2T", n)
}

/// Skiff, holding osprey's session, 20KSI7, which 7ARV2T answers.
pub(super) fn skiff_with_an_asker() -> Memory {
    let skiff = Memory::default();
    let ospreys = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    let put = skiff.put_presence("osprey-1", "osprey", &ospreys);
    put.expect("a memory store puts");
    skiff
}

/// Whether the line `id` is among `frames`.
pub(super) fn among(frames: &[Frame], id: &str) -> bool {
    frames.iter().any(|frame| message_of(frame, id))
}

// Over a link an answer follows no sender over, as one to a worker
// reached by no way in, an hour sets an answer aside as it does any
// line: the record skiff keeps for its next link to wren names the
// answer given half an hour before and not the one of ninety
// minutes.
#[tokio::test(start_paused = true)]
async fn an_answer_is_held_an_hour_over_a_link_it_follows_no_sender_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_with_an_asker();
    let (_end, mut lines, _writing) = skiff_linking(&skiff, (dir.path(), false), SIBLING).await;
    let (young, old, marker) = (ago(30, 0), ago(90, 1), ago(0, 2));
    for answer in [&young, &old] {
        let body = json!({"id": answer, "from": "7ARV2T", "to": ["@20KSI7"], "re": "asked"});
        skiff.send_here(answer, body);
    }
    said(&skiff, &marker, "#nobody");
    let mut early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    early.extend(until_kept_as_held(&skiff, &mut lines, (SIBLING.machine, &young)).await);
    let went = among(&early, &young) || among(&early, &old);
    assert!(!went, "an answer for osprey's went to wren: {early:?}");
    let kept = skiff.held_back(SIBLING.machine, 0);
    assert_eq!(
        (kept.contains(&young), kept.contains(&old)),
        (true, false),
        "the answer within its hour is kept for the next link, the other set aside: {kept:?}"
    );
}

// A node counts a question as waiting for two hours, so a session
// that comes to live on a worker is sent what it answered in those,
// or it reads there as owing an answer it gave. The link holds an
// answer that long through its keeps, and on to the turn of the ten
// minutes after: one given 119 minutes before is held, and named
// in the record kept for the next link, and one of 131 is set
// aside, as is a line for the session itself said 61 minutes
// before, which an hour holds as it does every line that is no
// answer. One given a second after the last turn of ten minutes
// that fell two hours before or earlier is over two hours old, or
// within a second of it, and held still. That row judges nothing
// where the ten minutes turn as the case runs, or turned under two
// seconds before it, and says so.
#[tokio::test(start_paused = true)]
async fn an_answer_follows_its_sayer_to_a_worker_for_the_two_hours_its_question_waits() {
    let skiff = skiff_with_an_asker();
    let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
    let (within, past, theirs) = (ago(119, 0), ago(131, 1), ago(61, 2));
    answered(&skiff, &within, true);
    answered(&skiff, &past, true);
    said(&skiff, &theirs, "@7ARV2T");
    let turn = answers_turn();
    let since_turn = now() - crate::unanswered::WITHIN_MS - turn;
    let on_turn = recent(now() - turn - 1_000, "7ARV2T", 6);
    answered(&skiff, &on_turn, true);
    let marker = ago(0, 3);
    said(&skiff, &marker, "#nobody");
    let mut early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    early.extend(until_kept_as_held(&skiff, &mut lines, ("tern", &within)).await);
    let any = [&within, &past, &theirs].map(|id| among(&early, id));
    assert_eq!(any, [false; 3], "one went ahead of its session: {early:?}");
    let kept = skiff.held_back("tern", 0);
    let named = [&within, &past, &theirs].map(|id| kept.contains(id));
    assert_eq!(
        named,
        [true, false, false],
        "the record for the next link names the answer of 119 minutes alone: {kept:?}"
    );
    if since_turn > 2_000 && answers_turn() == turn {
        assert!(
            kept.contains(&on_turn),
            "an answer is held until the ten minutes two hours end in have turned: {kept:?}"
        );
    } else {
        eprintln!(
            "skipped: ten minutes turned as this ran or just before, so its row judges nothing"
        );
    }

    let terns = ago(0, 4);
    let says_the_name = [reached_by("lane-1", &["7ARV2T"]), signed(&terns, "7ARV2T")];
    says(&mut far_writing, &says_the_name).await;
    until(&skiff, |store| store.message(&terns).is_some()).await;
    let after = ago(0, 5);
    said(&skiff, &after, "#nobody");
    let went = heard_until(&mut lines, |frame| message_of(frame, &after)).await;
    let fared = [&within, &past, &theirs].map(|id| among(&went, id));
    assert_eq!(
        fared,
        [true, false, false],
        "the answer of 119 minutes goes behind its sayer, and neither the one of 131 \
         nor the line that answers nothing, of 61: {went:?}"
    );
}

// A session carried to a worker is sent its answers once the row it
// left holds its name no longer. Gull's row of the session stands
// as tern's lane says the name and through two of the link's keeps,
// and the answer, given ninety minutes before, is held from tern
// all that while; gull's row is let go, and the answer goes with
// the minute after.
#[tokio::test(start_paused = true)]
async fn an_answer_held_while_the_row_its_sayer_left_stands_follows_once_that_row_is_let_go() {
    let skiff = skiff_with_an_asker();
    let left = json!({"session": "lane-0", "addresses": ["7ARV2T"]});
    let put = skiff.put_presence("lane-0", "gull", &left);
    put.expect("a memory store puts");
    let (_skiff_end, mut far_writing, mut lines) = skiff_linked_to_a_worker(&skiff).await;
    says(&mut far_writing, &[reached_by("lane-1", &["7ARV2T"])]).await;
    let told = |store: &Memory| (store.presences().iter()).any(|one| one.session == "lane-1");
    until(&skiff, told).await;
    let (answer, marker) = (ago(90, 0), ago(0, 1));
    answered(&skiff, &answer, true);
    said(&skiff, &marker, "#nobody");
    let mut early = heard_until(&mut lines, |frame| message_of(frame, &marker)).await;
    early.extend(through_keeps(&mut lines, 2).await);
    let ahead = among(&early, &answer);
    assert!(!ahead, "it went while gull's row held the name: {early:?}");

    let let_go = skiff.remove_presence("lane-0", "gull");
    let_go.expect("a memory store lets a presence go");
    let went = through_keeps(&mut lines, 2).await;
    let followed = among(&went, &answer);
    assert!(
        followed,
        "it went once the row it left was let go: {went:?}"
    );
}
