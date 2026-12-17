//! A worker's word of the lines it got by other links, and the
//! copies the machine that made it holds back for that word.
//!
//! Workers that link each other carry a line between them by their
//! own link, and the machine that made them, which keeps every
//! worker's lines, sent each a copy of what it already held. The
//! worker that says a line names the machines it sends it to
//! itself, for a group's line as for a peer's; this machine's own
//! link to a machine so named holds its copy until that machine
//! says it got the line, and sends it a minute on where it says
//! nothing, so a line the workers' own link never carried still
//! arrives.
//!
//! A frame of the word is said here as its line is written, and
//! read back so, since each case stands as well over the frames of
//! an end that knows no such word.

use super::*;

/// Says over `writing` that the far end got the lines `ids`, as an
/// end that says the word writes it.
async fn says_got(writing: &mut WriteHalf<DuplexStream>, ids: &[String]) {
    let mut line = json!({"Got": {"ids": ids}}).to_string();
    line.push('\n');
    (writing.write_all(line.as_bytes()).await).expect("the far end speaks");
}

/// The lines skiff said it got among `heard`, in the order it said
/// them.
fn got(heard: &[Frame]) -> Vec<String> {
    let written = |frame: &Frame| serde_json::to_value(frame).expect("a frame is written");
    let ids = |said: Value| said["Got"]["ids"].as_array().cloned();
    (heard.iter().map(written).filter_map(ids).flatten())
        .filter_map(|id| id.as_str().map(str::to_owned))
        .collect()
}

/// Links skiff with `far` as [`skiff_linking`] does, but that `far`
/// says the hello of an end from before the word `got`, which
/// leaves it out, and last a session of its own, `mark`.
async fn skiff_linking_before_got(
    skiff: &Memory,
    (kept, costs): (&std::path::Path, bool),
    (far, mark): (Far, &str),
) -> SkiffsLink {
    let (near, pipe) = tokio::io::duplex(1 << 16);
    let shaped = move |connection| Connection {
        worker: far.reached_as_a_worker,
        ..connection
    };
    let shares = (places_in(kept), shaped);
    let end = if far.proved {
        let by = Proven {
            by: member("skiff"),
            far: far.machine.to_owned(),
        };
        end_admitting((skiff, by), near, (kept, costs), shares)
    } else {
        end_shaped((skiff, "skiff"), near, (kept, costs), shares)
    };
    let (reading, mut writing) = tokio::io::split(pipe);
    let lines = BufReader::new(reading).lines();
    let mut opening = far.opening(&["lane-9"], mark);
    let mut hello = serde_json::to_value(&opening[0]).expect("a hello is written");
    let said = hello["Hello"].as_object_mut();
    said.expect("a hello is an object").remove("got");
    opening[0] = serde_json::from_value(hello).expect("a hello with a word left out is read");
    says(&mut writing, &opening).await;
    until(skiff, |store| {
        store.presences().iter().any(|one| one.session == mark)
    })
    .await;
    (end, lines, writing)
}

/// Wren and heron, each a machine skiff's node dialled, so reached as
/// a worker.
const WREN: Far = Far {
    reached_as_a_worker: true,
    ..SIBLING
};
const HERON: Far = Far {
    machine: "heron",
    ..WREN
};

/// Says over `writing` a session of the far end's that answers to
/// `address`, and waits until skiff holds it.
async fn lives_there(skiff: &Memory, writing: &mut WriteHalf<DuplexStream>, address: &str) {
    let session = format!("lane-{address}");
    says(writing, &[reached_by(&session, &[address])]).await;
    until(skiff, |store| {
        store.presences().iter().any(|one| one.session == session)
    })
    .await;
}

// A worker's own word for a group names the machines it links itself
// where a session lists that group, as its word for a peer names
// those a session answering the peer lives on: a group as it is
// matched, in either spelling and for one listed under it. The far
// end's own session, one held by its home's word alone and a group
// no session lists name none.
#[tokio::test(start_paused = true)]
async fn a_worker_machines_word_for_a_group_names_the_machines_whose_sessions_list_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_among_machines();
    let held = |session: &str, machine: &str, groups: &[&str], relayed: bool| {
        let mut body = json!({"session": session, "addresses": [], "groups": groups});
        if relayed {
            body["relayedFrom"] = json!("gull");
        }
        (skiff.put_presence(session, machine, &body)).expect("a memory store puts");
    };
    held("lane-3", "osprey", &["#tide/low"], false);
    held("lane-4", "wren", &["#Tide.Low", "#ebb/neap"], false);
    held("lane-1", "tern", &["#tide"], false);
    held("lane-7", "gull", &["#tide"], true);

    let said = [
        (own_to(&skiff, 0, &["#tide"]), json!(["osprey", "wren"])),
        (
            own_to(&skiff, 1, &["#TIDE.low", "@N0B0DY"]),
            json!(["osprey", "wren"]),
        ),
        (own_to(&skiff, 2, &["#ebb"]), json!(["wren"])),
        (own_to(&skiff, 3, &["#tide/low/neap"]), Value::Null),
        (own_to(&skiff, 4, &["#flood"]), Value::Null),
    ];
    let (_end, mut lines, _writing) =
        skiff_linking(&skiff, (&dir.path().join("worker"), true), HOME).await;
    let all = |heard: &[Frame]| said.iter().all(|(id, _)| times(heard, id) > 0);
    let heard = keeps_until(&mut lines, all).await;
    for (id, path) in &said {
        assert_eq!(
            &path_said(&heard, id),
            path,
            "the path a worker's own word for a group is said with: {id}"
        );
    }
}

// A worker holds what a worker beside it sent it, and tells the
// machine that made it so: each line it kept that it heard over
// another link, once, and the line itself it passes on to nobody.
// What that machine sent it itself it names in no such word, and
// an end from before the word is said none, since it would skip
// the frame as one it can't read.
#[tokio::test(start_paused = true)]
async fn a_worker_tells_the_machine_that_made_it_which_lines_it_got_by_another_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let from_wren = |skiff: &Memory, n: usize| {
        let (id, body) = line_to(n, "WREN09", "@TIDE01");
        skiff.send_here(&id, heard_from(body, "wren"));
        id
    };

    let older = skiff_among_machines();
    let home = (HOME, "link-before-got");
    let (_end, mut lines, _writing) =
        skiff_linking_before_got(&older, (&dir.path().join("older"), true), home).await;
    let unsaid = from_wren(&older, 0);
    let heard = through_keeps(&mut lines, 2).await;
    assert_eq!(
        (got(&heard), times(&heard, &unsaid)),
        (Vec::new(), 0),
        "an end from before the word is told which lines a worker got: {heard:?}"
    );

    let skiff = skiff_among_machines();
    let (_end, mut lines, mut writing) =
        skiff_linking(&skiff, (&dir.path().join("worker"), true), HOME).await;
    let first = from_wren(&skiff, 1);
    let (homes, body) = line_to(2, "TERN01", "@TIDE01");
    says(&mut writing, &[pathless(&homes, body)]).await;
    until(&skiff, |store| store.message(&homes).is_some()).await;
    let second = from_wren(&skiff, 3);
    let both = |heard: &[Frame]| got(heard).contains(&second);
    let heard = keeps_until(&mut lines, both).await;
    assert_eq!(
        got(&heard),
        [first.clone(), second.clone()],
        "a worker tells the machine that made it each line it got by another link, once, \
         and none that machine sent it: {heard:?}"
    );
    assert_eq!(
        [&first, &homes, &second].map(|id| times(&heard, id)),
        [0; 3],
        "and passes none of them on to it: {heard:?}"
    );
}

// The machine that made two workers keeps what gull says, and gull
// names wren and heron as where its line goes by its own links.
// This machine's link to wren holds its copy back: it goes no
// sooner than a line said after it, and goes once, a minute on,
// where wren says nothing of it, so a line gull's link never
// carried still arrives. Heron's end is from before the word and
// can't say what it got, so its copy goes at once as it ever did.
#[tokio::test(start_paused = true)]
async fn a_copy_waits_for_its_workers_word_that_it_got_the_line_and_goes_a_minute_on_without_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, _heard, mut gull) = skiff_hearing_gull(&skiff, &dir.path().join("gull")).await;
    let (_wrens, mut wren, mut wren_says) =
        skiff_linking(&skiff, (&dir.path().join("wren"), false), WREN).await;
    lives_there(&skiff, &mut wren_says, "TIDE05").await;
    let heron = (HERON, "link-before-got");
    let (_herons, mut heron, mut heron_says) =
        skiff_linking_before_got(&skiff, (&dir.path().join("heron"), false), heron).await;
    lives_there(&skiff, &mut heron_says, "TIDE06").await;
    let to_both = |n: usize| {
        let (id, mut body) = line_to(n, "GULL02", "@TIDE05");
        body["to"] = json!(["@TIDE05", "@TIDE06"]);
        (id, body)
    };

    let (waits, body) = to_both(0);
    let pathed = json!({"body": body, "path": ["heron", "wren"]});
    says_pathed(&mut gull, &waits, pathed).await;
    let (after, body) = to_both(1);
    says(&mut gull, &[pathless(&after, body)]).await;
    let to_wren = heard_until(&mut wren, |frame| message_of(frame, &after)).await;
    let to_heron = heard_until(&mut heron, |frame| message_of(frame, &after)).await;
    assert_eq!(
        (times(&to_wren, &waits), times(&to_heron, &waits)),
        (0, 1),
        "this machine's copy of a line gull sends wren itself waits for wren's word that it \
         got it, and goes at once to an end that can say no such word: {to_wren:?}"
    );
    let went = keeps_until(&mut wren, |heard| times(heard, &waits) > 0).await;
    assert_eq!(
        times(&went, &waits),
        1,
        "and goes once, a minute on, where wren says nothing of it: {went:?}"
    );
}

// Wren says it got a line, ahead of this machine keeping it or
// behind, and this machine's link sends wren no copy of it at any
// keep after. The word is bounded, since a worker says what it
// likes: one naming more than 512 lines is dropped whole, so the
// copy of a line it named goes a minute on, and the log says so
// once however often wren says it.
#[tokio::test(start_paused = true)]
async fn a_workers_word_that_it_got_a_line_has_no_copy_of_it_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, _heard, mut gull) = skiff_hearing_gull(&skiff, &dir.path().join("gull")).await;
    let (_wrens, mut wren, mut wren_says) =
        skiff_linking(&skiff, (&dir.path().join("wren"), false), WREN).await;
    lives_there(&skiff, &mut wren_says, "TIDE05").await;
    let pathed = |n: usize| {
        let (id, body) = line_to(n, "GULL02", "@TIDE05");
        (id, json!({"body": body, "path": ["wren"]}))
    };

    let (ahead, said) = pathed(0);
    says_got(&mut wren_says, std::slice::from_ref(&ahead)).await;
    heard_saying(&skiff, &mut wren_says, "lane-ahead").await;
    says_pathed(&mut gull, &ahead, said).await;
    let (behind, said) = pathed(1);
    says_pathed(&mut gull, &behind, said).await;
    until(&skiff, |store| store.message(&behind).is_some()).await;
    says_got(&mut wren_says, std::slice::from_ref(&behind)).await;
    heard_saying(&skiff, &mut wren_says, "lane-behind").await;
    let heard = through_keeps(&mut wren, 3).await;
    assert_eq!(
        [&ahead, &behind].map(|id| times(&heard, id)),
        [0; 2],
        "a copy goes of a line wren said it got, ahead of its keeping or behind: {heard:?}"
    );

    let (over, said) = pathed(2);
    let mut many: Vec<String> = (0..512).map(|n| format!("line-{n}")).collect();
    many.push(over.clone());
    says_got(&mut wren_says, &many).await;
    says_got(&mut wren_says, &many).await;
    heard_saying(&skiff, &mut wren_says, "lane-over").await;
    says_pathed(&mut gull, &over, said).await;
    let went = keeps_until(&mut wren, |heard| times(heard, &over) > 0).await;
    assert_eq!(
        times(&went, &over),
        1,
        "the copy of a line named in a word of more than 512 goes: {went:?}"
    );
    assert_eq!(
        crate::lines::said_holding("wren said it got 513 lines").len(),
        1,
        "and the log says once that the word was dropped whole: {:?}",
        crate::lines::said()
    );
}
