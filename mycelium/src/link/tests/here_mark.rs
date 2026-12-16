//! Whether the person is at a machine, as that machine says it with
//! what else it says of itself: kept only of the machine that made
//! this one, over a link a key proved, with when this end heard it.
//!
//! The owner's seat, 9 December 2026 (213d1753): a seat on a room
//! reads none of the files of the machine the person works at, so it
//! couldn't tell here from away. The word is spelt here as it
//! crosses, so these tests name nothing that came with it.
//!
//! A line the person typed crosses by the same proof: words said
//! as typed read in their session as the person's own line, so an
//! end writes them only from the machine that made this one, over
//! a link a key proved, and refuses the steer whole from any other.

use super::*;

/// `far`'s machine under the model `tag`, saying `mark` of whether
/// the person is at it, as the word crosses.
fn saying(far: Far, tag: &str, mark: &Value) -> Frame {
    let mut machine = facts::measure(far.machine, &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.attended = far.attended.into();
    machine.declared = far.costs.map(declares);
    machine.model = Some(tag.to_owned());
    let mut said = serde_json::to_value(&machine).expect("a machine is JSON");
    said["here_mark"] = mark.clone();
    Frame::Machine(serde_json::from_value(said).expect("a machine as it crosses"))
}

/// What skiff's record of `far`'s machine keeps of whether the
/// person is at it, once it keeps the machine said under `tag`.
async fn kept_once_said(skiff: &Memory, far: Far, tag: &str) -> Option<Value> {
    let tagged = |store: &Memory| {
        (store.machines().into_iter())
            .find(|one| one.name == far.machine && one.model.as_deref() == Some(tag))
    };
    until(skiff, |store| tagged(store).is_some()).await;
    let kept = tagged(skiff).expect("kept as said");
    let kept = serde_json::to_value(kept).expect("a machine is JSON");
    kept.get("here_mark").cloned()
}

#[tokio::test]
async fn what_its_maker_says_of_the_person_is_kept_with_when_this_end_heard_it() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let written = 1_796_835_000_000_i64;
    let before = now();
    // What it says of when it was heard is none of its to say.
    let away = json!({"mark": "away", "written": written, "heard": 7});
    says(&mut writing, &[saying(HOME, "first", &away)]).await;
    let mark = kept_once_said(&skiff, HOME, "first").await;
    let mark = mark.expect("the mark of the machine that made this one is kept");
    assert_eq!(mark["mark"], "away", "the word as said: {mark}");
    assert_eq!(mark["written"], written, "and when its file was written");
    assert!(
        mark["heard"].as_i64().is_some_and(|heard| heard >= before),
        "heard by this end's own clock, whatever was said: {mark}"
    );

    let here = json!({"mark": "here", "written": written + 1});
    says(&mut writing, &[saying(HOME, "second", &here)]).await;
    let mark = kept_once_said(&skiff, HOME, "second").await;
    assert_eq!(
        mark.as_ref().map(|mark| &mark["mark"]),
        Some(&json!("here")),
        "the word as it moved: {mark:?}"
    );

    // A word that is no mark costs the record only the mark.
    for (tag, word) in [
        ("third", json!({"mark": "asleep", "written": written})),
        ("fourth", json!({"mark": "here"})),
        ("fifth", json!("here")),
    ] {
        says(&mut writing, &[saying(HOME, tag, &word)]).await;
        assert_eq!(
            kept_once_said(&skiff, HOME, tag).await,
            None,
            "{word} is no mark, and the machine is kept all the same"
        );
    }
}

// Only its maker's, and only over a link a key proved: what any
// other machine says of the person is kept in no record, so a seat
// reads no room's word of where the person is, nor a desk's.
#[tokio::test]
async fn what_any_other_machine_says_of_the_person_is_kept_in_no_record() {
    let said = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    for far in [BY_NO_KEY, DESK, SIBLING] {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), far).await;
        says(&mut writing, &[saying(far, "marked", &said)]).await;
        assert_eq!(
            kept_once_said(&skiff, far, "marked").await,
            None,
            "{} made nothing here by a key's proof",
            far.machine
        );
    }
}

/// `far`'s machine under the model `tag` as its end says it where
/// its node did not answer: nothing declared, no word that it
/// declares nothing, and no mark.
fn unanswered(far: Far, tag: &str) -> Frame {
    let mut said = serde_json::to_value(saying(far, tag, &Value::Null)).expect("a frame is JSON");
    let machine = said["Machine"].as_object_mut().expect("a machine's words");
    for word in ["declared", "declares_nothing", "here_mark"] {
        machine.remove(word);
    }
    serde_json::from_value(said).expect("a machine as it crosses")
}

// The owner's seat, 10 December 2026 (eb50ded9): an end whose node
// did not answer it in time says its machine as the end measures it,
// which reads no mark. A room that took that as no mark would wipe
// what it held, and none reads as «here» there: while the person is
// away its seats would ask into nothing. So such a word says nothing
// of the mark, and only one the node answered takes it back.
#[tokio::test]
async fn a_word_its_makers_node_did_not_answer_takes_back_no_mark() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let away = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    says(&mut writing, &[saying(HOME, "first", &away)]).await;
    let held = kept_once_said(&skiff, HOME, "first").await;
    assert!(held.is_some(), "the mark its maker said is kept");

    says(&mut writing, &[unanswered(HOME, "second")]).await;
    assert_eq!(
        kept_once_said(&skiff, HOME, "second").await,
        held,
        "a word the node did not answer says nothing of the mark: what was held stands, \
         with when it was heard"
    );

    says(&mut writing, &[saying(HOME, "third", &json!("neither"))]).await;
    assert_eq!(
        kept_once_said(&skiff, HOME, "third").await,
        None,
        "a node that answered and read no word says there is none"
    );
}

// A mark said in a way this build doesn't read is none kept, and
// the log is told once, by the name the link proved, which key the
// machine's record was read without; the record kept holds no such
// key, and a machine said again at once has no second line.
#[tokio::test]
async fn a_mark_this_build_doesnt_read_is_told_once_of_the_machine_that_said_it() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let told = || crate::lines::said_holding("build doesn't read");
    for tag in ["first", "second"] {
        let said = saying(HOME, tag, &Value::Null);
        let mut said = serde_json::to_value(said).expect("a frame is JSON");
        said["Machine"]["here_mark"] = json!(7);
        (writing.write_all(format!("{said}\n").as_bytes()).await).expect("the far end speaks");
        let mark = kept_once_said(&skiff, HOME, tag).await;
        assert_eq!(mark, None, "a mark that is a count is kept as one");
    }
    let kept = (skiff.machines().into_iter()).find(|one| one.name == HOME.machine);
    let misread = kept.map(|kept| kept.misread);
    assert_eq!(
        misread,
        Some(Vec::new()),
        "the record kept holds the keys it was read without"
    );
    let line = format!(
        "{} said `here_mark` in a way skiff's build doesn't read, so each is read as none said, \
         or without what isn't read; update whichever of the two holds the older build",
        HOME.machine
    );
    assert_eq!(
        told(),
        [line],
        "one line, of the machine as its link names it"
    );
}

// Each word of the maker's machine is stamped with when it was
// heard, so until 10 December 2026 each read as saying more than
// the last written and was written as said: the machines the
// record linked were no longer joined with those said, and a word
// said again unchanged rewrote the whole record (eb50ded9, term 3).
#[tokio::test]
async fn a_mark_said_again_unchanged_moves_only_when_it_was_heard() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let away = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    let Frame::Machine(mut machine) = saying(HOME, "first", &away) else {
        panic!("a machine is said");
    };
    machine.links = vec!["gull".to_owned(), "wren".to_owned()];
    says(&mut writing, &[Frame::Machine(machine.clone())]).await;
    let heard = |mark: Option<Value>| mark.and_then(|mark| mark["heard"].as_i64());
    let first = heard(kept_once_said(&skiff, HOME, "first").await).expect("when it was heard");

    // Long enough that this end's clock reads another millisecond.
    tokio::time::sleep(Duration::from_millis(20)).await;
    machine.links = vec!["wren".to_owned()];
    says(&mut writing, &[Frame::Machine(machine)]).await;
    let tern = |store: &Memory| {
        (store.machines().into_iter())
            .find(|one| one.name == HOME.machine)
            .expect("its maker's machine is kept")
    };
    let heard_again = |store: &Memory| {
        let kept = serde_json::to_value(tern(store)).expect("a machine is JSON");
        heard(kept.get("here_mark").cloned()).is_some_and(|heard| heard > first)
    };
    until(&skiff, heard_again).await;
    assert_eq!(
        tern(&skiff).links,
        ["gull", "wren"],
        "the word is the last written's but for when it was heard, so the machines \
         the record links are joined with those said, as for any word that says no more"
    );
}

/// Whether `frame` is a machine that says the person is `there`.
fn says_the_person(frame: &Frame, there: facts::Here) -> bool {
    matches!(frame, Frame::Machine(machine)
        if machine.here_mark.as_ref().map(|mark| mark.mark) == Some(there))
}

/// Writes `word` at `file` whole, as a desktop does that writes it
/// beside and moves it over: no read meets it empty.
fn marks(file: &std::path::Path, word: &str) {
    let beside = file.with_extension("new");
    std::fs::write(&beside, word).expect("the desktop writes its word");
    std::fs::rename(&beside, file).expect("the word is moved over the file");
}

/// A link of skiff's that its node keeps in its own process, the
/// node watching `file` for whether the person is here, and the far
/// end, tern, saying hello with `facts` as whether it takes them:
/// how many times the link measured its machine, what is told each
/// wake of the node's links, and what tern reads.
async fn kept_link_watching(
    dir: &std::path::Path,
    file: &std::path::Path,
    facts: bool,
) -> (
    Arc<AtomicU64>,
    mpsc::Receiver<()>,
    tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) {
    let count = Arc::new(AtomicU64::new(0));
    let measure: starts::Measure = Arc::new({
        let (file, count) = (file.to_owned(), Arc::clone(&count));
        move || {
            count.fetch_add(1, Ordering::SeqCst);
            let mut machine = facts::measure("skiff", &facts::Sources::nowhere());
            machine.here_mark = facts::HereMark::read(&file);
            machine
        }
    });
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        measure: Some(measure),
        ..starting_in(&dir.join("node"))
    };
    // Heard as a link hears it, and told on as each wake comes.
    let mut heard = starts::moves_of(Some(&starting));
    let (wakes, woken) = mpsc::channel(8);
    tokio::spawn(async move {
        loop {
            starts::moved(&mut heard).await;
            if wakes.send(()).await.is_err() {
                return;
            }
        }
    });
    tokio::spawn(here_watch::keep(file.to_owned(), asks));
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    tokio::spawn(async move {
        let made = connection(reading, writing);
        run(
            Memory::default(),
            &realm("skiff"),
            made,
            None,
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let hello = Hello {
        facts,
        ..realm("tern").hello()
    };
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far_writing, &[Frame::Hello(hello), have]).await;
    // The far end's writing half is let go: it says no more.
    (count, woken, BufReader::new(far_reading).lines())
}

/// Writes the word `file` holds, here, again until the node has
/// woken its links `times` for it. The first shows the watch is
/// made, whenever that was; each after comes a second on, by which
/// a link has taken the one before.
async fn woken_by_the_word_again(
    file: &std::path::Path,
    woken: &mut mpsc::Receiver<()>,
    times: usize,
) {
    let rewritten = within_patience(async {
        let mut wakes = 0;
        while wakes < times {
            marks(file, "here\n");
            let wake = tokio::time::timeout(Duration::from_millis(200), woken.recv());
            if matches!(wake.await, Ok(Some(()))) {
                wakes += 1;
            }
        }
    })
    .await;
    assert!(
        rewritten.is_some(),
        "the node wakes its links as the file is written"
    );
}

// Our council on the watch (000010, F1, F18, F28), 10 December 2026:
// a woken link measured its whole machine to learn the word and
// compared it only then, so a file written again with the word it
// held cost each link a measure at each wake and said nothing: a
// desktop that writes its word each second cost a measure a link a
// second for ever. The node reads the file once a wake, for every
// link, and a link that said that word last measures nothing.
#[tokio::test]
async fn a_file_written_again_with_the_word_it_held_costs_a_link_no_measure() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let desk = dir.path().join("desk");
    std::fs::create_dir_all(&desk).expect("the folder the desktop writes in");
    let file = desk.join("here-or-away");
    marks(&file, "here\n");
    let (count, mut woken, mut lines) = kept_link_watching(dir.path(), &file, true).await;
    heard_until(&mut lines, |frame| {
        says_the_person(frame, facts::Here::Here)
    })
    .await;
    let before = count.load(Ordering::SeqCst);

    // Twice, so the link has taken the first wake of the word it
    // said before the word moves: it measured then, or it did not.
    woken_by_the_word_again(&file, &mut woken, 2).await;
    marks(&file, "away\n");
    let heard = heard_until(&mut lines, |frame| {
        says_the_person(frame, facts::Here::Away)
    })
    .await;
    let machines = heard
        .iter()
        .filter(|frame| matches!(frame, Frame::Machine(_)))
        .count();
    let since = count.load(Ordering::SeqCst) - before;
    assert_eq!(
        usize::try_from(since).expect("a count"),
        machines,
        "each measure since is of a machine said: the word written again woke the link \
         and cost it no measure"
    );
}

// Our council on that change (000011, F3, F9, F15), the same day: an
// end said no machine where its far end takes no facts, so it never
// held a word it said, and each wake cost it a measure whatever the
// file held: the far end's own hello chose that. It holds the word
// it would have said, and a wake with that word costs it nothing.
#[tokio::test]
async fn a_far_end_that_takes_no_facts_costs_a_link_no_measure_at_a_wake() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let desk = dir.path().join("desk");
    std::fs::create_dir_all(&desk).expect("the folder the desktop writes in");
    let file = desk.join("here-or-away");
    marks(&file, "here\n");
    let (count, mut woken, mut lines) = kept_link_watching(dir.path(), &file, false).await;
    // The link stands: skiff's end has said what it has in answer.
    heard_until(&mut lines, |frame| matches!(frame, Frame::Have { .. })).await;

    woken_by_the_word_again(&file, &mut woken, 3).await;
    assert!(
        count.load(Ordering::SeqCst) <= 1,
        "the machine is measured as the link begins and at no wake of the word it holds"
    );
}

/// The session on skiff a line is typed to.
const TYPED_TO: &str = "LANE09";

/// A line the person typed to [`TYPED_TO`], as the node that saw
/// their login say it sends it across.
fn typed_line() -> Value {
    json!({"text": "carry on", "from": "joel", "typed": true})
}

/// What skiff's end answers a steer said to it as `ask`.
async fn steer_answered(lines: &mut FarLines, ask: u64) -> Result<Response, String> {
    let its = |frame: &Frame| matches!(frame, Frame::Started { ask: of, .. } if *of == ask);
    match heard_until(lines, its).await.pop() {
        Some(Frame::Started { reply, .. }) => reply,
        other => panic!("wanted the steer answered: {other:?}"),
    }
}

/// The steers written in the inbox [`TYPED_TO`] has under `kept`.
fn typed_to_holds(kept: &std::path::Path) -> Vec<Value> {
    let inbox = std::fs::read_dir(kept.join("inboxes").join(TYPED_TO));
    let files = inbox.into_iter().flatten().flatten();
    files
        .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
        .map(|entry| std::fs::read_to_string(entry.path()).expect("a steer reads"))
        .map(|steer| serde_json::from_str(&steer).expect("a steer is JSON"))
        .collect()
}

// A line the person typed in a window on the machine they work at
// reaches a session on a machine that one made. The made machine's
// end writes it bearing the word only of its maker, over a link a
// key proved, whose node saw the person ask; said by any other end,
// or by its maker's with no such word, the steer is refused whole,
// in words that end on a way, and nothing of it is written: a desk
// let in by no key never passes a line off as the person's own, and
// a worker beside is refused as every steer of a worker's is.
#[tokio::test]
async fn a_line_the_person_typed_crosses_only_from_the_machine_that_made_this_one() {
    let steer = |checked| Frame::Steer {
        ask: 7,
        address: TYPED_TO.to_owned(),
        steer: typed_line(),
        checked,
    };
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    says(&mut writing, &[steer(true)]).await;
    let told = steer_answered(&mut lines, 7).await;
    assert!(told.is_ok(), "wanted its maker's typed line told: {told:?}");
    assert_eq!(
        typed_to_holds(kept.path()),
        [typed_line()],
        "wanted the line written bearing the word, as its maker's node laid it"
    );
    let only = "a line the person typed crosses a link only from the machine that made this \
                one, where its node saw the person's own login say it: say it on that machine, \
                or without `typed`";
    assert!(only.len() < 240, "a refusal under 240: {}", only.len());
    let a_worker_s = "skiff takes no steers from a worker";
    let unproved = [
        (BY_NO_KEY, true, only),
        (DESK, true, only),
        (SIBLING, true, a_worker_s),
        (HOME, false, only),
    ];
    for (far, checked, refused) in unproved {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), far).await;
        says(&mut writing, &[steer(checked)]).await;
        assert_eq!(
            steer_answered(&mut lines, 7).await,
            Err(refused.to_owned()),
            "{} didn't prove both that it made this machine and that it saw who asked",
            far.machine
        );
        assert_eq!(
            typed_to_holds(kept.path()),
            Vec::<Value>::new(),
            "wanted nothing of a steer {} said typed written",
            far.machine
        );
    }
}
