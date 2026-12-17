//! A steer the person asked on the machine that made this one, as
//! this end has its node mark it: the node is asked to lay the mark
//! before any of the steer is written, of a steer that machine's
//! node checked alone, and the mark bears the surface that node
//! proved asked where the steer's frame says one. A word that is no
//! surface is read as none, a node that lays no mark leaves the
//! steer delivered without one, and one that answered nothing is
//! asked of no steer for a minute after. A steer a page asked is
//! held closer: unmarked it is refused and none of it written,
//! but for the person's bare words from a proved machine beside,
//! which are written as that machine's page's. And
//! the other end's half: the surface its node proved rides the
//! frame, and none of the steer's own words, and a page's steer
//! stays there where this end's hello says it reads no surface.
//!
//! The words cross here as a line of JSON, never as a frame built
//! and written back, so what this end reads of each is what is held.

use super::*;

/// The session on skiff a steer is carried to.
const TO: &str = "LANE09";

/// What this end's log says of a steer its node laid no mark for.
const UNMARKED: &str = "it is delivered unmarked";

/// What a node standing in says to an ask.
#[derive(Clone, Copy)]
enum Node {
    /// That the steer is marked.
    Marks,
    /// That it isn't, in these words.
    Refuses(&'static str),
    /// Nothing, for as long as the test runs.
    Silent,
}

/// A steer named into an inbox: its file's name, the sum of its
/// bytes and what it says.
type Held = (String, String, Value);

/// The steers named into [`TO`]'s inbox under `kept`, by name.
fn held(kept: &std::path::Path) -> Vec<Held> {
    let inbox = std::fs::read_dir(kept.join("inboxes").join(TO));
    let files = inbox.into_iter().flatten().flatten();
    let mut held: Vec<Held> = files
        .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
        .map(|entry| {
            let bytes = std::fs::read(entry.path()).expect("a steer reads");
            let says = serde_json::from_slice(&bytes).expect("a steer is JSON");
            let name = entry.file_name().to_string_lossy().into_owned();
            (name, steer::sum(&bytes), says)
        })
        .collect();
    held.sort_by(|one, other| one.0.cmp(&other.0));
    held
}

/// The name of each file in [`TO`]'s inbox under `kept`, one still
/// being written among them.
fn lying(kept: &std::path::Path) -> Vec<String> {
    let inbox = std::fs::read_dir(kept.join("inboxes").join(TO));
    let files = inbox.into_iter().flatten().flatten();
    let mut lying: Vec<String> = files
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    lying.sort();
    lying
}

/// Each ask a node standing in heard, with the name of each file
/// [`TO`]'s inbox held as it heard it.
type Heard = mpsc::UnboundedReceiver<(Value, Vec<String>)>;

/// A node at the socket skiff's end asks under `kept`, answering
/// each ask as `node` says.
fn node_in(kept: &std::path::Path, node: Node) -> Heard {
    let listener = tokio::net::UnixListener::bind(kept.join("node.sock"));
    let listener = listener.expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let kept = kept.to_owned();
    tokio::spawn(async move {
        // A silent node keeps each asker waiting on it.
        let mut askers = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            let (reading, mut writing) = stream.into_split();
            let mut lines = BufReader::new(reading).lines();
            let Ok(Some(line)) = lines.next_line().await else {
                continue;
            };
            let asked: Value = serde_json::from_str(&line).expect("a request");
            let _ = heard.send((asked, lying(&kept)));
            let said = match node {
                Node::Marks => json!({"Ok": "SteerCrossed"}),
                Node::Refuses(why) => json!({"Err": why}),
                Node::Silent => {
                    askers.push((lines, writing));
                    continue;
                }
            };
            let _ = writing.write_all(format!("{said}\n").as_bytes()).await;
        }
    });
    asks
}

/// Each steer that crossed the node was asked to mark so far, as
/// the ask said it, with the files the inbox held by then.
fn asked_to_mark(asks: &mut Heard) -> Vec<(Value, Vec<String>)> {
    let mut crossed = Vec::new();
    while let Ok((mut asked, held)) = asks.try_recv() {
        if let Some(steer) = asked.get_mut("SteerCrossed") {
            crossed.push((steer.take(), held));
        }
    }
    crossed
}

/// The person's words to [`TO`], as the node that saw them ask
/// sends them across.
fn persons_words() -> Value {
    json!({"text": "carry on", "from": "joel"})
}

/// A steer's frame as its words cross: `said` to [`TO`] as `ask`,
/// its node having `checked` who asked, with `more` beside them.
fn crossing(ask: u64, said: &Value, checked: bool, more: &Value) -> Value {
    let mut steer = json!({"ask": ask, "address": TO, "steer": said, "checked": checked});
    for (word, value) in more.as_object().expect("words beside a steer's") {
        steer[word] = value.clone();
    }
    json!({ "Steer": steer })
}

/// Says `frame` to skiff's end as a line of the link, and gives
/// what that end answers the steer it says as `ask`.
async fn answered(
    (lines, writing): (&mut FarLines, &mut WriteHalf<DuplexStream>),
    ask: u64,
    frame: &Value,
) -> Result<Response, String> {
    let line = format!("{frame}\n");
    let written = writing.write_all(line.as_bytes()).await;
    written.expect("the far end speaks");
    let its = |said: &Frame| matches!(said, Frame::Started { ask: of, .. } if *of == ask);
    match heard_until(lines, its).await.pop() {
        Some(Frame::Started { reply, .. }) => reply,
        other => panic!("wanted the steer answered: {other:?}"),
    }
}

/// The surface an answer says its steer was marked by, where it is
/// the answer of a steer delivered on skiff.
fn surface_answered(answer: &Result<Response, String>) -> Option<&str> {
    match answer {
        Ok(Response::Steered {
            machine, surface, ..
        }) if machine == "skiff" => surface.as_deref(),
        other => panic!("wanted the steer delivered on skiff: {other:?}"),
    }
}

// The launcher on the machine the person works at steers a session
// on a room that machine made. The room's end writes the steer, and
// the session that reads it asks its node whether the person asked:
// so the end has the node mark it before any of it is written, by
// the name its file is to have and the sum of its bytes, as typed
// where the end laid that on its line, and by the surface the far
// node proved. A link that ends while its node is asked so leaves
// no file in the inbox, read or unread. The answer names the
// surface once the node has marked it.
#[tokio::test]
async fn a_steer_its_maker_checked_is_marked_by_its_surface_before_any_of_it_is_written() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Marks);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let typed = json!({"text": "carry on", "from": "joel", "typed": true});
    let frame = crossing(7, &typed, true, &json!({"surface": "launcher"}));
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        surface_answered(&answer),
        Some("launcher"),
        "wanted the answer to name the surface the steer was marked by"
    );
    let named = held(kept.path());
    let [(name, sum, says)] = named.as_slice() else {
        panic!("wanted the one steer named into its inbox: {named:?}");
    };
    assert_eq!(says, &typed, "wanted the line as its maker's node laid it");
    assert_eq!(
        asked_to_mark(&mut asks),
        [(
            json!({"from": "tern", "address": TO, "name": name, "sha": sum, "typed": true,
                   "surface": "launcher"}),
            Vec::new()
        )],
        "wanted the node asked once to mark the steer, by its file's name and sum and the \
         surface said, while no file of it lay in the inbox, named in or not"
    );
}

// The word is the far node's to say, and believed as its `checked`
// is: of a steer no node checked it is dropped, and so it is from
// an end no key proved made this machine, whose node this one's
// takes no mark from. Such a steer is delivered as it was before
// the word: the node is asked nothing and the answer names none.
#[tokio::test]
async fn a_surface_said_with_no_check_or_by_no_maker_is_dropped_and_no_mark_asked() {
    let a_cells = json!({"text": "the build is done", "from": "LANE01"});
    let persons = persons_words();
    let surface = json!({"surface": "launcher"});
    let unproved = [
        (HOME, false, &a_cells, "a steer its node didn't check"),
        (BY_NO_KEY, true, &persons, "an end no key proved"),
        (DESK, true, &persons, "a desk that made nothing here"),
    ];
    for (far, checked, said, what) in unproved {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let mut asks = node_in(kept.path(), Node::Marks);
        let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), far).await;
        let frame = crossing(7, said, checked, &surface);
        let answer = answered((&mut lines, &mut writing), 7, &frame).await;
        assert_eq!(
            surface_answered(&answer),
            None,
            "wanted no surface answered of {what}"
        );
        assert_eq!(
            asked_to_mark(&mut asks),
            Vec::new(),
            "wanted the node asked for no mark of {what}"
        );
        let named: Vec<Value> = (held(kept.path()).into_iter())
            .map(|(_, _, says)| says)
            .collect();
        assert_eq!(
            named.as_slice(),
            std::slice::from_ref(said),
            "wanted {what} delivered all the same"
        );
    }
}

// A surface is a word of 1 to 32 lowercase letters. Anything else
// said in its place is read as no word at all: an end from before
// the word says none, so one that says it badly is heard as that
// end is, and its steer is marked, bearing no surface, and refused
// nothing.
#[tokio::test]
async fn a_word_that_is_no_surface_is_read_as_none_and_its_steer_marked_without_one() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Marks);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let no_surface = [
        json!(7),
        json!(null),
        json!(["launcher"]),
        json!(""),
        json!("Launcher"),
        json!("the launcher"),
        json!("a".repeat(33)),
    ];
    for (ask, word) in (7..).zip(no_surface) {
        let said = json!({"text": format!("carry on, {ask}"), "from": "joel"});
        let frame = crossing(ask, &said, true, &json!({ "surface": word }));
        let answer = answered((&mut lines, &mut writing), ask, &frame).await;
        assert_eq!(
            surface_answered(&answer),
            None,
            "wanted the steer delivered and no surface answered of the word {word}"
        );
        let marked = asked_to_mark(&mut asks);
        let [(mark, _)] = marked.as_slice() else {
            panic!("wanted the steer saying {word} marked once: {marked:?}");
        };
        assert_eq!(
            (mark.get("surface"), &mark["typed"]),
            (None, &json!(false)),
            "wanted the mark of a steer saying {word} to bear no surface: {mark}"
        );
    }
    assert_eq!(held(kept.path()).len(), 7, "wanted each steer delivered");
}

// The person's login may run a tool that steers as itself, and its
// node checks that login all the same. Such a steer is marked, as
// one asked on this machine is, but a surface is which of the
// person's surfaces asked their own words: of a steer that names
// another writer the word is dropped.
#[tokio::test]
async fn a_checked_steer_that_names_another_writer_is_marked_bearing_no_surface() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Marks);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let a_tools = json!({"text": "the build is done", "from": "LANE01"});
    let frame = crossing(7, &a_tools, true, &json!({"surface": "launcher"}));
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        surface_answered(&answer),
        None,
        "wanted no surface answered of words that aren't the person's"
    );
    let marked = asked_to_mark(&mut asks);
    let [(mark, _)] = marked.as_slice() else {
        panic!("wanted the steer its maker checked marked once: {marked:?}");
    };
    assert_eq!(
        mark.get("surface"),
        None,
        "wanted the mark of words that aren't the person's to bear no surface: {mark}"
    );
}

// A node that is stuck must not hold a steer back: the end waits on
// it two seconds, on the link's clock, and then delivers the steer
// with no mark, so its session reads it as one nobody vouched for.
// The link's loop hears nothing else in those two seconds, so the
// end asks a node that was silent of no steer for a minute after:
// one that crosses in it is delivered unmarked at once, and one
// that crosses after it is asked of again. The log says so once
// while the link stands, however many steers go unmarked.
#[tokio::test(start_paused = true)]
async fn a_node_that_answers_nothing_in_time_is_asked_of_no_steer_for_a_minute_after() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Silent);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let within = Duration::from_secs(2);
    let crossings = [
        (7, true, "the first steer"),
        (8, false, "a steer in the minute after the node was silent"),
        (9, true, "a steer a minute after the node was silent"),
    ];
    for (ask, asked, what) in crossings {
        if ask == 9 {
            tokio::time::advance(Duration::from_secs(60)).await;
        }
        let said = json!({"text": format!("carry on, {ask}"), "from": "joel"});
        let frame = crossing(ask, &said, true, &json!({"surface": "launcher"}));
        let began = tokio::time::Instant::now();
        let answer = answered((&mut lines, &mut writing), ask, &frame).await;
        assert_eq!(
            surface_answered(&answer),
            None,
            "wanted {what} delivered, its answer naming no surface, as none was marked"
        );
        let waited = began.elapsed();
        assert_eq!(
            (asked_to_mark(&mut asks).len(), waited >= within),
            (usize::from(asked), asked),
            "wanted the node asked of {what} and waited on two seconds of the link's clock \
             only where it is {asked}, and it waited {waited:?}"
        );
    }
    assert_eq!(held(kept.path()).len(), 3, "wanted each steer named in");
    let told = crate::lines::said_holding(UNMARKED);
    assert_eq!(told.len(), 1, "wanted it said once in the log: {told:?}");
    assert!(
        told[0].contains("gave no answer in 2 s"),
        "wanted the line to say the node gave no answer in time: {told:?}"
    );
}

// A node that refuses the mark, as one does that can't prove the
// end its own link's, says why: the steer is delivered with no
// mark, and the log holds the node's words.
#[tokio::test]
async fn a_node_that_refuses_the_mark_leaves_the_steer_delivered_unmarked_saying_why() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let why = "skiff marks a steer that crossed only for the end of its link with the machine \
               that made it, and this asker isn't proved that end: deliver it unmarked";
    let mut asks = node_in(kept.path(), Node::Refuses(why));
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let frame = crossing(7, &persons_words(), true, &json!({"surface": "launcher"}));
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        surface_answered(&answer),
        None,
        "wanted the steer delivered, its answer naming no surface, as none was marked"
    );
    assert_eq!(
        asked_to_mark(&mut asks).len(),
        1,
        "wanted the node asked to mark it"
    );
    let named: Vec<Value> = (held(kept.path()).into_iter())
        .map(|(_, _, says)| says)
        .collect();
    assert_eq!(named, [persons_words()], "wanted the steer named in");
    let told = crate::lines::said_holding(UNMARKED);
    assert_eq!(told.len(), 1, "wanted it said once in the log: {told:?}");
    assert!(
        told[0].contains(why),
        "wanted the line to hold what the node said: {told:?}"
    );
}

/// What skiff's end answers a steer a page asked on `on` and no
/// mark was laid of.
fn unlaid(on: &str) -> String {
    format!(
        "skiff laid no mark of a steer a page asked on {on}, so a page's words aren't \
         delivered: say them from the launcher"
    )
}

// A page writes words in the person's name, and a session that
// reads a steer with no mark reads it as the person's own line. So
// a steer that claims the person and whose frame says a page asked
// it is delivered only marked by that surface: where no mark was
// laid, since the node refused, the sending end made nothing here
// or no key proved it, the end refuses the steer and writes nothing
// of it. Marked, it is delivered, and a page's steer that names
// another writer is delivered as any is.
#[tokio::test]
async fn a_steer_a_page_asked_is_refused_and_none_of_it_written_where_no_mark_is_laid() {
    let shut = "the book is shut";
    let page = json!({"surface": "page"});
    let unlaid_of = [
        (HOME, Node::Refuses(shut), "a node that refuses the mark"),
        (BY_NO_KEY, Node::Marks, "an end no key proved"),
        (DESK, Node::Marks, "a desk that made nothing here"),
    ];
    for (far, node, what) in unlaid_of {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let _asks = node_in(kept.path(), node);
        let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), far).await;
        let frame = crossing(7, &persons_words(), true, &page);
        let answer = answered((&mut lines, &mut writing), 7, &frame).await;
        assert_eq!(
            answer,
            Err(unlaid(far.machine)),
            "wanted a page's steer refused of {what}, saying the way"
        );
        assert_eq!(
            lying(kept.path()),
            Vec::<String>::new(),
            "wanted nothing of a page's steer written of {what}"
        );
    }

    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let mut asks = node_in(kept.path(), Node::Marks);
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let frame = crossing(7, &persons_words(), true, &page);
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        (surface_answered(&answer), asked_to_mark(&mut asks).len()),
        (Some("page"), 1),
        "wanted a page's steer its node marked delivered, the answer naming the page"
    );
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let _asks = node_in(kept.path(), Node::Refuses(shut));
    let (_end, mut lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let a_tools = json!({"text": "the build is done", "from": "LANE01"});
    let frame = crossing(7, &a_tools, true, &page);
    let answer = answered((&mut lines, &mut writing), 7, &frame).await;
    assert_eq!(
        (surface_answered(&answer), held(kept.path()).len()),
        (None, 1),
        "wanted a steer that names another writer delivered unmarked, whatever surface \
         its frame says"
    );
}

/// A steer of the person's words to [`TO`] as skiff's node hands it
/// to its link's end: `checked` or not, and bearing the `surface`
/// the node proved where it proved one.
fn handed(checked: bool, surface: Option<&str>) -> steer::Steer {
    let mut steer = steer::Steer::new(TO, &persons_words()).expect("a steer");
    steer.checked = checked;
    if let Some(surface) = surface {
        assert!(steer.asked_by(surface, 1), "a line's steer bears who asked");
    }
    steer
}

// An end from before a steer's frame said its surface drops the
// word unread and delivers the steer with no mark, which its
// session reads as the person's own line. So this end sends a steer
// a page asked to no end whose hello doesn't say it reads the word,
// checked or not, and answers the asker why, with the way. Every
// other steer crosses to such an end as it did, by another surface
// or by none, and a page's crosses to an end that says the word.
#[tokio::test]
async fn a_steer_a_page_asked_stays_here_where_the_other_end_reads_no_steers_surface() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut older = serde_json::to_value(realm("tern").hello()).expect("a hello is written");
    (older.as_object_mut().expect("a hello is an object")).remove("steers_surface");
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    let (mut lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older).await;
    let stays = "this machine's link with tern is from before a steer could say its surface, \
                 so a page's words stay here: say them from the launcher";
    for (checked, what) in [(true, "checked"), (false, "unchecked")] {
        assert_eq!(
            asks.steer("tern", handed(checked, Some("page"))).await,
            Err(stays.to_owned()),
            "wanted a page's steer, {what}, kept from an end that reads no surface"
        );
    }
    for (surface, what) in [
        (Some("launcher"), "a steer the launcher asked"),
        (None, "a steer of no surface"),
    ] {
        let said = said_of(&mut lines, &asks, handed(true, surface)).await;
        assert_eq!(
            (said.get("surface"), &said["steer"]),
            (surface.map(|word| json!(word)).as_ref(), &persons_words()),
            "wanted {what} to cross to an end that reads no surface, as it did: {said}"
        );
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) =
        skiff_asking_tern(dir.path(), realm("tern").hello()).await;
    let said = said_of(&mut lines, &asks, handed(true, Some("page"))).await;
    assert_eq!(
        said.get("surface"),
        Some(&json!("page")),
        "wanted a page's steer to cross to an end that says it reads the word: {said}"
    );
}

/// The frame skiff's end says of `steer` as its node asks tern to
/// deliver it, as the frame's words cross.
async fn said_of(lines: &mut FarLines, asks: &starts::Asks, steer: steer::Steer) -> Value {
    let asks = asks.clone();
    let asking = tokio::spawn(async move { asks.steer("tern", steer).await });
    let steers = |frame: &Frame| matches!(frame, Frame::Steer { .. });
    let said = heard_until(lines, steers).await.pop();
    // Tern answers nothing here, so the ask is let go.
    asking.abort();
    let said = serde_json::to_value(said.expect("a steer is said")).expect("a frame is JSON");
    said["Steer"].clone()
}

// The node lays the surface it proved on the steer it hands its
// link's end, under the key no steer's own words lay. The end says
// it as a word of the frame, beside `checked`, and takes the key
// out of the steer's words, which cross as the person said them. A
// steer its node proved no surface of says no such word, and one
// the node didn't check says none whatever it bears.
#[tokio::test]
async fn a_surface_its_node_proved_rides_the_frame_and_no_words_of_the_steer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) =
        skiff_asking_tern(dir.path(), realm("tern").hello()).await;
    let said = said_of(&mut lines, &asks, handed(true, Some("launcher"))).await;
    assert_eq!(
        (said.get("surface"), &said["steer"], &said["checked"]),
        (Some(&json!("launcher")), &persons_words(), &json!(true)),
        "wanted the surface said as the frame's own word, and the steer's words as the \
         person said them: {said}"
    );
    for (checked, surface, what) in [
        (true, None, "a steer its node proved no surface of"),
        (false, Some("launcher"), "a steer its node didn't check"),
    ] {
        let said = said_of(&mut lines, &asks, handed(checked, surface)).await;
        assert_eq!(
            (said.get("surface"), &said["steer"]),
            (None, &persons_words()),
            "wanted {what} to say no surface, in the frame or in its words: {said}"
        );
    }
}

// What a proved machine beside says that is no page's words in the
// person's name crosses as it always did: the person's words its
// launcher asked, and a cell's words whatever surface their frame
// says. Each is written as it was said, the node asked for no mark
// of it and the answer naming no surface.
#[tokio::test]
async fn a_proved_machine_beside_says_a_launchers_words_and_a_cells_as_they_were_said() {
    let a_cells = json!({"text": "the build is done", "from": "LANE01"});
    let crossing_so = [
        (
            persons_words(),
            "launcher",
            "the person's words a launcher asked",
        ),
        (a_cells, "page", "a cell's words a page's frame carries"),
    ];
    for (said, surface, what) in crossing_so {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let mut asks = node_in(kept.path(), Node::Marks);
        let linking = skiff_linking(&skiff, (kept.path(), true), BESIDE);
        let (_end, mut lines, mut writing) = linking.await;
        let frame = crossing(7, &said, true, &json!({ "surface": surface }));
        let answer = answered((&mut lines, &mut writing), 7, &frame).await;
        assert_eq!(
            answer.as_ref().map(|_| surface_answered(&answer)),
            Ok(None),
            "wanted {what} delivered from a proved machine beside, the answer naming no surface"
        );
        let named: Vec<Value> = (held(kept.path()).into_iter())
            .map(|(_, _, says)| says)
            .collect();
        assert_eq!(named, [said], "wanted {what} written as it was said");
        assert_eq!(
            asked_to_mark(&mut asks),
            Vec::new(),
            "wanted the node asked for no mark of {what}"
        );
    }
}

/// Wren, a machine beside skiff that made nothing here, proved
/// that machine by the key its link came in by.
const BESIDE: Far = Far {
    machine: "wren",
    made: false,
    reached_as_a_worker: false,
    proved: true,
    costs: Some(true),
    attended: Some(false),
};

// What a machine beside says to no session here, however its key
// proved it: a line as the person typed it, which crosses only
// from the machine that made this one, and the person's words its
// node didn't check, and an act a page asked there in the person's
// name. Each is refused in the words it always was, the node asked
// for no mark and nothing of it written.
#[tokio::test]
async fn a_proved_machine_beside_says_no_typed_line_and_nothing_unchecked_as_the_person() {
    let typed = json!({"text": "carry on", "from": "joel", "typed": true});
    let persons = persons_words();
    let only = "a line the person typed crosses a link only from the machine that made this \
                one, where its node saw the person's own login say it: say it on that machine, \
                or without `typed`";
    let unseen = "the machine it was asked on didn't say it saw who asked, so it can't come \
                  from the person: that machine's mycelium may be too old to say, or it \
                  couldn't tell";
    let (pausing, unlaid) = (json!({"act": "pause", "from": "joel"}), unlaid("wren"));
    let refused = [
        (&typed, true, only, "a line said typed"),
        (&pausing, true, unlaid.as_str(), "an act a page asked"),
        (
            &persons,
            false,
            unseen,
            "a page's steer its node didn't check",
        ),
    ];
    for (said, checked, why, what) in refused {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let mut asks = node_in(kept.path(), Node::Marks);
        let linking = skiff_linking(&skiff, (kept.path(), true), BESIDE);
        let (_end, mut lines, mut writing) = linking.await;
        let frame = crossing(7, said, checked, &json!({"surface": "page"}));
        let answer = answered((&mut lines, &mut writing), 7, &frame).await;
        assert_eq!(
            answer,
            Err(why.to_owned()),
            "wanted {what} refused of a proved machine beside, in the words it was"
        );
        assert_eq!(
            asked_to_mark(&mut asks),
            Vec::new(),
            "wanted the node asked for no mark of {what}"
        );
        assert_eq!(
            lying(kept.path()),
            Vec::<String>::new(),
            "wanted nothing of {what} written"
        );
    }
}

// A page's words between two machines neither of which made the
// other must not need the machine that made both, and no machine
// but its maker says the person's own line to a session here. So
// the person's bare words that a page asked on a proved machine
// beside, whose node checked who asked, are written here as that
// machine's page's, `page@wren`, by the name this end holds for
// the machine it is linked with: a session reads them as asked by
// that page and not by the person, answers them, and does nothing
// in the person's name on them. The node is asked for no mark of
// them and the answer names no surface, since nothing here says
// the person asked.
#[tokio::test]
async fn a_pages_words_a_proved_machine_beside_checked_are_written_as_that_machines_pages() {
    for from in [json!("joel"), json!("person"), json!(null)] {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let mut asks = node_in(kept.path(), Node::Marks);
        let linking = skiff_linking(&skiff, (kept.path(), true), BESIDE);
        let (_end, mut lines, mut writing) = linking.await;
        let mut said = json!({"text": "carry on", "at": "2026-12-17T05:00:00.000Z"});
        if !from.is_null() {
            said["from"] = from.clone();
        }
        let frame = crossing(7, &said, true, &json!({"surface": "page"}));
        let answer = answered((&mut lines, &mut writing), 7, &frame).await;
        assert_eq!(
            answer.as_ref().map(|_| surface_answered(&answer)),
            Ok(None),
            "wanted a page's words said as from {from} delivered, the answer naming no surface"
        );
        let named: Vec<Value> = (held(kept.path()).into_iter())
            .map(|(_, _, says)| says)
            .collect();
        assert_eq!(
            named,
            [json!({"text": "carry on", "at": "2026-12-17T05:00:00.000Z", "from": "page@wren"})],
            "wanted the words said as from {from} written as the page's on wren, and \
             nothing else of them changed"
        );
        assert_eq!(
            asked_to_mark(&mut asks),
            Vec::new(),
            "wanted the node asked for no mark of words that claim nobody"
        );
    }
}
