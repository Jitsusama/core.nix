//! A take's word names the rooms its build may go onward to: what it
//! lays beside the link, whom a proof asks by it, and what becomes of
//! a word that names none.
//!
//! KP0L6A a64e853f, 7 December 2026: one take said to go onward went
//! from the room asked to every room in its reach, seat rooms that
//! had said no to a restart among them. The word carried no bound,
//! and the only brakes were marks a room's own account lays. So the
//! word names its rooms, and a word that names none goes nowhere.

use super::super::proving::beside;
use super::*;

/// The file beside a node's link that keeps a take's word where it
/// names its rooms.
const NAMED: &str = "mycelium.onward-to";

/// The take of the build of mycelium at `path` whose word to go
/// onward is `word`, read as it crosses a socket or a link.
fn worded(path: &Path, word: &Value) -> Take {
    let mut said = json!({"kind": "mycelium", "path": path});
    for (key, value) in word.as_object().expect("a word's fields") {
        said[key.as_str()] = value.clone();
    }
    serde_json::from_value(said).expect("a take reads")
}

/// The take of the build at `path` that names `rooms` to go onward to.
fn to(path: &Path, rooms: &[&str]) -> Take {
    worded(path, &json!({"to": rooms}))
}

/// The take of the build at `path` that says the bare word, as a node
/// or a client from before a take named its rooms says it.
fn bare(path: &Path) -> Take {
    worded(path, &json!({"onward": true}))
}

/// A machine on the build before, its link standing, and a build it
/// is about to be asked to take.
fn about_to_take() -> (Stood, PathBuf) {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::os::unix::fs::symlink(&before, tern.links().join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);
    (tern, path)
}

/// The take kept beside `tern`'s link as the word of one that named
/// its rooms, if one is.
fn kept(tern: &Stood) -> Option<Take> {
    let kept = std::fs::read(tern.links().join(NAMED)).ok()?;
    serde_json::from_slice(&kept).ok()
}

/// Lays beside `tern`'s link the word of `take` as a take that names
/// its rooms leaves it there.
fn keep_word_of(tern: &Stood, take: &Take) {
    let word = serde_json::to_vec(take).expect("a take writes");
    std::fs::write(tern.links().join(NAMED), word).expect("the word is laid");
}

/// What `tern`'s node is told, and what its log says of the passing,
/// once the build its link was pointed at proves itself.
async fn proved(tern: &Stood) -> (Option<Take>, Vec<String>) {
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    let taken = started::settle(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took", "the build stands");
    (told(&tern.given).await, said_of_passing())
}

/// What a node's log says of the build at `path` it proved and passes
/// to no room, for `why`.
fn no_further(path: &Path, why: &str) -> String {
    format!(
        "take passed on no further: mycelium at {}, which this node proved: {why}",
        path.display()
    )
}

#[test]
fn a_room_passes_a_build_on_only_to_the_rooms_its_word_names() {
    let take = to(&a_build().path, &["wren", "osprey", "skiff"]);
    let others = [room("tern"), room("wren"), room("kestrel")];
    let reached = ["kestrel", "tern", "wren"];
    assert_eq!(
        whom(&take, Some(&a_workers()), Ok(None), (&others, &reached)),
        Ok(vec!["wren".to_owned()]),
        "of the rooms beside it in reach, those its word names and no other; a room it \
         names that is out of reach, or is itself, is asked by nothing here"
    );
}

#[test]
fn a_take_is_written_with_the_rooms_it_names_and_never_as_the_bare_word() {
    let path = a_build().path;
    let written = |word: Value| serde_json::to_value(worded(&path, &word)).expect("a take writes");
    let named = written(json!({"to": ["wren", "tern"]}));
    assert_eq!(
        (named.get("to"), named.get("onward")),
        (Some(&json!(["tern", "wren"])), None),
        "an end from before rooms were named drops the names and reads a take of the one \
         machine, where the bare word beside them would have it pass the build to every \
         room: {named}"
    );
    let both = written(json!({"onward": true, "to": ["wren"]}));
    assert_eq!(
        (both.get("to"), both.get("onward")),
        (Some(&json!(["wren"])), None),
        "said with the bare word beside its rooms, it is of those rooms still: {both}"
    );
    let all = written(json!({"onward": true, "to_all": true}));
    assert_eq!(
        (all.get("onward"), all.get("to_all"), all.get("to")),
        (Some(&json!(true)), Some(&json!(true)), None),
        "one said to go to every room says so in a word of its own, and the bare word \
         with it, which a room from before rooms were named reads as it always did: {all}"
    );
    let unnamed = written(json!({"onward": true}));
    assert_eq!(
        (
            unnamed.get("onward"),
            unnamed.get("to_all"),
            unnamed.get("to")
        ),
        (Some(&json!(true)), None, None),
        "and the bare word alone stays what it was said as: {unnamed}"
    );
}

#[tokio::test]
async fn a_take_keeps_the_rooms_it_names_beside_the_link_and_lays_no_bare_word() {
    let (tern, path) = about_to_take();
    let take = to(&path, &["wren", "tern"]);
    let said = here(&tern.given, &take).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert_eq!(
        kept(&tern),
        Some(take),
        "the take is kept beside the link as it was said, its rooms with it, for the node \
         that starts as the build"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "and no bare word is laid: the build taken may be from before rooms were named, \
         and would read it as going to every room"
    );

    // One said to go to every room is kept the same way, and as the
    // bare word too, since a build from before rooms were named
    // reads only that.
    let (tern, path) = about_to_take();
    let all = worded(&path, &json!({"onward": true, "to_all": true}));
    let said = here(&tern.given, &all).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert_eq!(
        (
            std::fs::read_link(tern.links().join("mycelium.onward")).ok(),
            kept(&tern)
        ),
        (Some(path), Some(all)),
        "both stand, each naming the build"
    );

    // A take says so only for itself: the rooms an earlier one left
    // there are taken away by one that asks for no passing.
    let (tern, path) = about_to_take();
    keep_word_of(&tern, &to(&path, &["wren"]));
    let said = here(&tern.given, &mycelium_at(&path)).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert!(
        !beside(&tern, NAMED),
        "a take that asks for no passing leaves no word of one"
    );
}

#[tokio::test]
async fn a_build_proved_goes_onward_to_the_rooms_its_take_named() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let take = to(&path, &["wren", "tern"]);
    keep_word_of(&tern, &take);
    assert_eq!(
        proved(&tern).await,
        (Some(take), Vec::new()),
        "its node is told of the proof and of the take as it was said, so each room it \
         asks is asked with the same rooms named"
    );
    assert!(
        !beside(&tern, NAMED),
        "the word is let go with the trial it was said of"
    );
}

// What an older node lays for a take said to go onward is the bare
// word alone. Read by a build that knows rooms are named, it names
// none, so the build goes to none: tonight's word, heard by a room
// that runs this, stops there.
#[tokio::test]
async fn a_bare_word_an_older_node_laid_is_proved_and_goes_to_no_room() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    std::os::unix::fs::symlink(&path, tern.links().join("mycelium.onward"))
        .expect("the bare word is laid");
    assert_eq!(
        proved(&tern).await,
        (
            None,
            vec![no_further(
                &path,
                "its take asked for it to go onward and named no rooms, as one said to a \
                 node from before a take named its rooms, so it goes to none: ask the take \
                 again with its rooms named"
            )]
        ),
        "its node is told nothing, and its log says why"
    );
    assert!(
        !beside(&tern, "mycelium.onward"),
        "the word is let go with the trial it was said of"
    );
}

#[tokio::test]
async fn rooms_named_of_another_build_send_this_one_no_further() {
    let tail = "so its take is read as asking for no passing; one that did ask was heard by \
                a node from before the word named its build, and each room is then asked by \
                name";
    let (tern, before, path) = restarted_on("jjj-mycelium");
    keep_word_of(&tern, &to(&before, &["wren"]));
    let word = tern.links().join(NAMED);
    assert_eq!(
        proved(&tern).await,
        (
            None,
            vec![no_further(
                &path,
                &format!(
                    "{} stood as the word of a take of {}, which isn't it, {tail}",
                    word.display(),
                    before.display()
                )
            )]
        ),
        "a word said of another build is another take's"
    );
    assert!(!beside(&tern, NAMED), "and goes with the trial");
}

#[tokio::test]
async fn what_stands_as_no_take_s_word_sends_a_build_no_further() {
    let tail = "so its take is read as asking for no passing; one that did ask was heard by \
                a node from before the word named its build, and each room is then asked by \
                name";
    let (tern, _, path) = restarted_on("kkk-mycelium");
    let word = tern.links().join(NAMED);
    std::fs::write(&word, "wren\n").expect("something is laid");
    assert_eq!(
        proved(&tern).await,
        (
            None,
            vec![no_further(
                &path,
                &format!("{} stood as no take's word, {tail}", word.display())
            )]
        ),
        "what can't be read as a take's word names no rooms"
    );
}

#[test]
fn rooms_named_with_no_build_on_trial_are_taken_away_as_the_node_starts() {
    let tern = stood();
    let path = tern.build("jjj-mycelium", true);
    keep_word_of(&tern, &to(&path, &["wren"]));
    assert_eq!(started::started(&tern.given), Started::Standing);
    let word = tern.links().join(NAMED);
    assert!(
        !beside(&tern, NAMED)
            && crate::lines::said().contains(&format!(
                "mycelium: {}, left with no build on trial and naming {}, is taken away",
                word.display(),
                path.display()
            )),
        "a word no trial stands for would be read by the next take's proof: {:?}",
        crate::lines::said()
    );
}

// A room that knows rooms are named takes a build asked with the
// bare word, by a node from before, and lays no word of it, whoever
// asked: its own maker's node or a room beside it that passed it on.
#[tokio::test]
async fn a_bare_word_is_taken_and_laid_nowhere_whoever_said_it() {
    for passed in [false, true] {
        let (tern, path) = about_to_take();
        let take = bare(&path);
        let said = if passed {
            passed_here(&tern.given, &take).await
        } else {
            here(&tern.given, &take).await
        };
        assert_eq!(
            said.expect("it is taken")["ended"],
            "restarting",
            "the word decides nothing of whether the build is taken"
        );
        assert!(
            !beside(&tern, "mycelium.onward") && !beside(&tern, NAMED),
            "nothing is laid for the node that starts as the build to pass it on by"
        );
        let line = format!(
            "mycelium: the take of {} asked for it to go onward and named no rooms, as one \
             said to a node from before a take named its rooms; it is taken, and goes to \
             no room from here",
            path.display()
        );
        assert!(
            crate::lines::said().contains(&line),
            "and its log says so: {:?}",
            crate::lines::said()
        );
    }
}
