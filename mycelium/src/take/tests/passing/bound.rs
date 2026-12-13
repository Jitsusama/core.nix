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

/// How a line of the log ends that says the file stood as something
/// other than the word of the take on trial. Our council 000150
/// (F29), 7 December 2026: it ended as the older link's line does,
/// blaming a node from before the word named its build, which never
/// writes this file.
const KEPT_TAIL: &str =
    "so its take is read as asking for no passing, and each machine is asked by name";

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
fn to(path: &Path, machines: &[&str]) -> Take {
    worded(path, &json!({"to": machines}))
}

/// The take of the build at `path` that says the bare word, as a node
/// or a client from before a take named its machines says it.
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
fn a_machine_passes_a_build_on_only_to_the_machines_its_word_names() {
    let take = to(&a_build().path, &["wren", "osprey", "skiff"]);
    let others = [
        worker_machine("tern"),
        worker_machine("wren"),
        worker_machine("kestrel"),
    ];
    let reached = ["kestrel", "tern", "wren"];
    assert_eq!(
        whom(&take, Some(&a_workers()), Ok(None), (&others, &reached)),
        Ok(vec!["wren".to_owned()]),
        "of the rooms beside it in reach, those its word names and no other; a room it \
         names that is out of reach, or is itself, is asked by nothing here"
    );
}

#[test]
fn a_take_is_written_with_the_machines_it_names_and_never_as_the_bare_word() {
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
async fn a_take_keeps_the_machines_it_names_beside_the_link_and_lays_no_bare_word() {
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
async fn a_build_proved_goes_onward_to_the_machines_its_take_named() {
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
                "its take asked for it to go onward and named no machines, as one said to a \
                 node from before a take named its machines, so it goes to none: ask each \
                 further machine to take it by name"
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
async fn machines_named_of_another_build_send_this_one_no_further() {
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
                    "{} stood as the word of a take of {}, which isn't it, {KEPT_TAIL}",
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
    let (tern, _, path) = restarted_on("kkk-mycelium");
    let word = tern.links().join(NAMED);
    std::fs::write(&word, "wren\n").expect("something is laid");
    assert_eq!(
        proved(&tern).await,
        (
            None,
            vec![no_further(
                &path,
                &format!("{} stood as no take's word, {KEPT_TAIL}", word.display())
            )]
        ),
        "what can't be read as a take's word names no rooms"
    );
}

#[test]
fn machines_named_with_no_build_on_trial_are_taken_away_as_the_node_starts() {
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
            "mycelium: the take of {} asked for it to go onward and named no machines, as one \
             said to a node from before a take named its machines; it is taken, and goes to \
             no machine from here",
            path.display()
        );
        assert!(
            crate::lines::said().contains(&line),
            "and its log says so: {:?}",
            crate::lines::said()
        );
    }
}

// Our council 000150 (F17), 7 December 2026: the word moved from a
// link, which is read without being followed or opened, to a file
// whose content says which rooms restart. So it is read only where
// it is a plain file, of a size a take's word could be, and what it
// says is judged as a take asked at a socket is.
#[tokio::test]
async fn a_word_kept_as_no_plain_file_sends_a_build_no_further() {
    // A link in its place, to a file that holds the very take.
    let aside = tempfile::tempdir().expect("a folder aside");
    let elsewhere = aside.path().join("word");
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let take = serde_json::to_vec(&to(&path, &["wren"])).expect("a take writes");
    std::fs::write(&elsewhere, &take).expect("a take's word, elsewhere");
    let word = tern.links().join(NAMED);
    std::os::unix::fs::symlink(&elsewhere, &word).expect("a link in its place");
    let no_file = format!("{} stood as no plain file, {KEPT_TAIL}", word.display());
    assert_eq!(
        proved(&tern).await,
        (None, vec![no_further(&path, &no_file)]),
        "a link is followed to nothing, whatever stands where it leads"
    );
    assert_eq!(
        std::fs::read(&elsewhere).ok(),
        Some(take),
        "and what it led to is left as it was"
    );

    // And a folder there says so, where it read as an older node's doing.
    let (tern, _, path) = restarted_on("kkk-mycelium");
    let word = tern.links().join(NAMED);
    std::fs::create_dir(&word).expect("a folder in its place");
    let no_file = format!("{} stood as no plain file, {KEPT_TAIL}", word.display());
    // The last line of the two this test's thread has said by now.
    let (told, said) = proved(&tern).await;
    assert_eq!(
        (told, said.last()),
        (None, Some(&no_further(&path, &no_file))),
        "a folder holds no take's word"
    );
}

#[tokio::test]
async fn a_word_kept_that_no_take_is_asked_with_sends_a_build_no_further() {
    let many: Vec<String> = (0..65).map(|room| format!("room-{room}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let named: &[&str] = &["wren", "os\u{202e}prey"];
    let cases = [
        (
            many.as_slice(),
            "a take names at most 64 machines to go onward to, and this names 65",
        ),
        (
            named,
            "a take names each machine it goes onward to as a machine is named, in at most 64 \
             bytes of letters, digits, dashes, dots and underscores; named otherwise: 1 of \
             the 2 this names",
        ),
    ];
    for (machines, refused) in cases {
        let (tern, _, path) = restarted_on("jjj-mycelium");
        keep_word_of(&tern, &to(&path, machines));
        let word = tern.links().join(NAMED);
        let why = format!(
            "{} stood as a word no take is asked with ({refused}), {KEPT_TAIL}",
            word.display()
        );
        // The last line this test's thread has said, of each in turn.
        let (told, said) = proved(&tern).await;
        assert_eq!(
            (told, said.last()),
            (None, Some(&no_further(&path, &why))),
            "a word the socket refuses is no word where it is kept either"
        );
    }
}

#[tokio::test]
async fn a_word_kept_past_the_size_of_one_sends_a_build_no_further() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    // A take's word as it is kept, and blanks after it, which read as
    // the same take: only its size says it is no word a node kept.
    let mut kept = serde_json::to_vec(&to(&path, &["wren"])).expect("a take writes");
    kept.resize(64 * 1024, b' ');
    let word = tern.links().join(NAMED);
    std::fs::write(&word, kept).expect("the word is laid");
    let why = format!(
        "{} stood as 65536 bytes, more than the 16384 a take's word is kept in, {KEPT_TAIL}",
        word.display()
    );
    assert_eq!(
        proved(&tern).await,
        (None, vec![no_further(&path, &why)]),
        "it is read only up to the size a take's word could be"
    );
}

// Our council 000150 (F17), 7 December 2026: the word was written
// through whatever stood at the name it is written as before it is
// moved into place, so a link there had the node write the take
// where the link led, and then moved the link into the word's place.
#[tokio::test]
async fn a_take_writes_its_word_through_no_link_left_where_it_is_written() {
    let aside = tempfile::tempdir().expect("a folder aside");
    let elsewhere = aside.path().join("another's");
    std::fs::write(&elsewhere, "another's").expect("a file elsewhere");
    let (tern, path) = about_to_take();
    std::os::unix::fs::symlink(&elsewhere, tern.links().join(".mycelium.onward-to.new"))
        .expect("a link where the word is written");
    let take = to(&path, &["wren"]);
    let said = here(&tern.given, &take).await;
    assert_eq!(said.expect("it is taken")["ended"], "restarting");
    assert_eq!(
        std::fs::read_to_string(&elsewhere).ok().as_deref(),
        Some("another's"),
        "what the link led to is left as it was"
    );
    let word = tern.links().join(NAMED);
    assert!(
        std::fs::symlink_metadata(&word).is_ok_and(|kept| kept.is_file()),
        "and the word stands as a file of its own"
    );
    assert_eq!(kept(&tern), Some(take), "holding the take as it was said");
}

// The same finding: what the file says was put in a line of the log
// as it stood, and a build's path in it may hold what ends a line.
#[test]
fn a_word_left_naming_a_build_in_words_that_end_a_line_is_said_on_one_line() {
    let tern = stood();
    let path = Path::new("/nix/store/jjj-mycelium\nmycelium: no line of this node's");
    keep_word_of(&tern, &to(path, &["wren"]));
    assert_eq!(started::started(&tern.given), Started::Standing);
    let word = tern.links().join(NAMED);
    let line = format!(
        "mycelium: {}, left with no build on trial and naming /nix/store/jjj-mycelium \
         mycelium: no line of this node's, is taken away",
        word.display()
    );
    assert!(
        !beside(&tern, NAMED) && crate::lines::said().contains(&line),
        "what a file says of a build is said plain: {:?}",
        crate::lines::said()
    );
}

// Our council 000150 (F16), 7 December 2026: a line of the log named
// each room a take named before the take was judged, so a room named
// as no machine is, in letters that turn a line about or stand as
// two rooms, was said there, and on each room the take went on to.
#[test]
fn a_room_named_as_no_machine_is_counted_in_the_log_and_never_said() {
    let path = a_build().path;
    let said = |machines: &[&str]| to(&path, machines).onward.to_string();
    assert_eq!(
        said(&["wren", "os\u{202e}prey", "a,b", "tern skiff", "osprey"]),
        ", to go onward to osprey, wren, and 3 named as no machine is",
        "the rooms that are named as a machine is, and how many aren't"
    );
    assert_eq!(
        said(&["a room", "\u{2800}"]),
        ", to go onward to 2 named as no machine is",
        "and a take that names none so says only how many it names"
    );
    let long = "r".repeat(65);
    assert_eq!(
        said(&["wren", &long]),
        ", to go onward to wren, and 1 named as no machine is",
        "a name past the longest a machine's is, is none"
    );
}

// Our council 000150 (F4, F10), 7 December 2026: nothing held that a
// link let go takes the rooms a take named with it, so a build
// taken after it could have been read as asking for them.
#[test]
fn a_link_let_go_takes_the_machines_a_take_named_with_it() {
    let (tern, path) = about_to_take();
    keep_word_of(&tern, &to(&path, &["wren"]));
    let left = pointed::let_go(&tern.given.links).expect("the link is let go");
    assert!(
        left.is_empty() && !beside(&tern, NAMED),
        "the word goes with the link it stood beside: {left:?}"
    );
}

// Our council 000150 (F7, F11), 7 December 2026: the bounds were
// tried one past each, and never at them.
#[test]
fn machines_named_up_to_the_most_and_a_name_at_its_longest_are_no_cause_to_refuse() {
    let path = a_build().path;
    let many: Vec<String> = (0..64).map(|room| format!("room-{room}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let longest = "r".repeat(64);
    let spelled: &[&str] = &[longest.as_str(), "a-b_c.d", "Wren9"];
    for machines in [many.as_slice(), spelled] {
        assert_eq!(
            word::refused(&to(&path, machines), false),
            None,
            "a take that names {} rooms, the longest in {} bytes",
            machines.len(),
            machines.iter().map(|room| room.len()).max().unwrap_or(0)
        );
    }
}
