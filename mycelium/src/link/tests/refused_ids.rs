//! What a line says of a word a worker said that this machine
//! refuses, or holds until its sender stands, where the word's id is
//! none the mesh writes: the id cut and said to be cut where that
//! leaves some of it out, and whole with its length where it leaves
//! none, each line read whole but for why a reading or a put failed,
//! amid or after one, and the milliseconds a wait took, from the one
//! that says it waits or is refused to the ones that say what became
//! of it as its link ended. An id a node writes under its own name, no
//! longer than a refusal quotes, is said whole and bare in each.

use super::*;

/// An id as long as a worker likes, of one letter.
fn long(letter: &str) -> String {
    letter.repeat(300)
}

/// An id as a line says one of [`long`]'s.
fn cut_long(letter: &str) -> String {
    format!("{} (cut from 300 bytes)", letter.repeat(40))
}

/// An id as a node writes one under its own name, of 48 bytes, whose
/// first forty characters leave its tail out.
const NODES: &str = "1765432109876-mycelium@sand_box_1-12345-9f3a1c2e";

/// Skiff's end of a link whose far end is a worker's, on `store`,
/// and the far end's halves of the pipe ([`skiff_over`]).
fn skiff_to_a_worker(
    store: &Memory,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
) {
    let a_workers = |connection: Connection| Connection {
        worker: true,
        ..connection
    };
    skiff_over(store.clone(), a_workers, None)
}

/// A worker's message `id` saying `says` besides its words.
fn word(id: &str, says: &Value) -> Frame {
    let mut body = json!({"id": id, "to": ["@WCJQSG"], "text": "done"});
    for (key, value) in says.as_object().into_iter().flatten() {
        body[key.as_str()] = value.clone();
    }
    Frame::Message {
        id: id.to_owned(),
        body,
        path: Vec::new(),
    }
}

/// `line` with the milliseconds it says a word waited left out,
/// which are the clock's and no word's.
fn unclocked(line: &str) -> String {
    let Some((before, after)) = line.split_once("which waited ") else {
        return line.to_owned();
    };
    let Some((_, after)) = after.split_once(" ms ") else {
        return line.to_owned();
    };
    format!("{before}which waited some ms {after}")
}

#[tokio::test(start_paused = true)]
async fn a_refused_words_id_no_mesh_writes_is_said_cut() {
    // Proves each line saying a worker's word was refused says an id
    // no mesh writes cut, with how long it was, or whole with its
    // length where it is short, and a signer's name at length cut
    // too. Both are the worker's own words, so a line that said them
    // whole was as long as the worker chose.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    // A name a session elsewhere answers to. This one is an
    // address; a session's own id answers too, at any length, which
    // `a_signer_that_is_a_session_elsewheres_own_id_is_cut_bare`
    // signs with.
    let taken = "SAK9G3";
    let elsewhere = json!({"session": "tide01", "addresses": [taken]});
    skiff.start_here("tide01", elsewhere, true);
    let ospreys = |id: &str| {
        let body = json!({"id": id, "from": "HBZALA", "to": ["@WCJQSG"], "text": "done"});
        said_on_worker(body, "osprey")
    };
    let (back, other_words, own) = (long("g"), long("h"), long("i"));
    skiff.send_here(&back, ospreys(&back));
    skiff.send_here(&other_words, ospreys(&other_words));
    let terns = json!({"id": own, "from": "lane01", "to": ["@WCJQSG"], "text": "done"});
    skiff.send_here(&own, said_on_worker(terns, "tern"));
    let (_tern_end, _reading, mut writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut writing, &opening("tern")).await;
    // One that fails on what it holds, not on its length.
    let spaced = "an id of no mesh";
    let said_back = Frame::Message {
        id: back.clone(),
        body: ospreys(&back),
        path: Vec::new(),
    };
    let refused = [
        word(&long("a"), &json!({})),
        word(&long("b"), &json!({"from": "lane01", "to": ["#quest"]})),
        word(
            &long("c"),
            &json!({"from": long("N"), "supersedes": "1-tide01-1-1"}),
        ),
        word(&long("d"), &json!({"from": "lane01", "omni": 4})),
        word(spaced, &json!({"from": "lane01", "omni": 4})),
        word(&long("e"), &json!({"from": taken})),
        word(&long("f"), &json!({"from": "lane01", "intent": "hold"})),
        said_back,
        word(&other_words, &json!({"from": "HBZALA", "text": "go"})),
        word(&own, &json!({"from": "lane01", "text": "go"})),
        present("seen1"),
    ];
    says(&mut writing, &refused).await;
    until(&skiff, |store| standing(store, "seen1")).await;

    let signer = "N".repeat(40);
    let refused = [
        ("a", " from no session, which a worker can't".to_owned()),
        (
            "b",
            " to #quest, every group of its kind at once, which a worker can't say to: name \
             one of them"
                .to_owned(),
        ),
        (
            "c",
            format!(
                " as {signer}, withdrawing a message {signer} didn't say, which a worker can't"
            ),
        ),
        ("d", ", but its omni isn't an object".to_owned()),
        (
            "e",
            format!(
                " as {taken}, which a session living elsewhere answers to, so a worker can't; \
                 0 of its sessions' addresses were told of it, each other only once for the \
                 name, since it was sent before this link opened"
            ),
        ),
        ("f", ", a hold, which a worker can't say here".to_owned()),
        (
            "g",
            " back as it was told it, kept here as said on osprey, which a worker can't write \
             over"
                .to_owned(),
        ),
        (
            "h",
            " again in other words, kept here as said on osprey, which a worker can't write over"
                .to_owned(),
        ),
        ("i", " again, which a worker can't write over".to_owned()),
    ];
    for (letter, how) in refused {
        assert_eq!(
            said_of(&letter.repeat(40)),
            [format!(
                "tern said {}{how}, so it isn't taken",
                cut_long(letter)
            )],
            "the one line that says the word of {letter}s refused, whole"
        );
    }
    assert_eq!(
        said_of(spaced),
        ["tern said an id of no mesh (16 bytes), but its omni isn't an object, so it isn't taken"],
        "the one line that says the word with a space in its id refused, whole: it says how \
         long the id is, and not that it was cut, since it says all of it"
    );
}

#[tokio::test(start_paused = true)]
async fn a_signer_that_is_a_session_elsewheres_own_id_is_cut_bare() {
    // Proves the line of a word signed as a session elsewhere
    // answers says no more than the first characters of that name
    // where it is the session's own id, which answers at any length
    // and is as long as its machine chose. The name is cut bare, as
    // each line cuts a signer's: nothing after it says that it was
    // cut or how long it was, which only an id's cut says.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let far = long("T");
    skiff.start_here(&far, json!({"session": far, "addresses": []}), true);
    let (_tern_end, _reading, mut writing) = home_over(skiff.clone(), true, dir.path());
    says(&mut writing, &opening("tern")).await;
    let said = [word(&long("j"), &json!({"from": far})), present("seen1")];
    says(&mut writing, &said).await;
    until(&skiff, |store| standing(store, "seen1")).await;

    assert_eq!(
        said_of(&"j".repeat(40)),
        [format!(
            "tern said {} as {}, which a session living elsewhere answers to, so a worker \
             can't; 0 of its sessions' addresses were told of it, each other only once for \
             the name, since it was sent before this link opened, so it isn't taken",
            cut_long("j"),
            "T".repeat(40)
        )],
        "the one line that says the word refused, whole, its signer's name cut to its \
         first characters with nothing after them saying so"
    );
}

#[tokio::test(start_paused = true)]
async fn a_waiting_words_id_no_mesh_writes_is_said_cut_as_its_wait_ends() {
    // Proves the lines that say how a word's wait for its sender's
    // presence ended say its id as the line of its waiting did: one
    // whose sender stands now, one this machine came to hold as it
    // waited, and the oldest let go where too many wait.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    let (stands, held, let_go) = (long("k"), long("l"), long("m"));
    let after = recent(0, "SAK9FZ", 2);
    says(&mut far_writing, &opening("tern")).await;
    let crowd: Vec<Frame> = [word(&let_go, &json!({"from": "QUEST9"}))]
        .into_iter()
        .chain(
            (1..=waiting::MOST).map(|n| word(&recent(0, "QUEST9", n), &json!({"from": "QUEST9"}))),
        )
        .collect();
    says(&mut far_writing, &crowd).await;
    said_holding("behind").await;
    let waits = [
        word(&stands, &json!({"from": "SAK9FZ"})),
        word(&held, &json!({"from": "SAK9FZ"})),
    ];
    says(&mut far_writing, &waits).await;
    said_holding(&format!("said {} as SAK9FZ", cut_long("l"))).await;
    // As it waits, skiff comes to hold its words as the worker's.
    let terns = json!({"id": held, "from": "SAK9FZ", "to": ["@WCJQSG"], "text": "done"});
    skiff.send_here(&held, said_on_worker(terns, "tern"));
    let stood = [present("sak9fz"), word(&after, &json!({"from": "SAK9FZ"}))];
    says(&mut far_writing, &stood).await;
    until(&skiff, |store| store.message(&after).is_some()).await;

    let waited = [
        (
            "k",
            "SAK9FZ",
            ", which waited some ms for its sender's presence, which stands now",
        ),
        (
            "l",
            "SAK9FZ",
            ", which waited some ms for its sender's presence and is held already in these \
             words, so it waits no more",
        ),
        (
            "m",
            "QUEST9",
            ", which waited for its sender's presence behind 64 more, so it isn't taken",
        ),
    ];
    for (letter, sender, ended) in waited {
        let id = cut_long(letter);
        let said: Vec<String> = (said_of(&letter.repeat(40)).iter())
            .map(|line| unclocked(line))
            .collect();
        assert_eq!(
            said,
            [
                format!(
                    "tern said {id} as {sender}, which holds no presence through it, so it \
                     waits for one"
                ),
                format!("tern said {id}{ended}"),
            ],
            "the line that says the word of {letter}s waits and the one that says how its \
             wait ended, each whole"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_word_refused_on_an_unread_reading_has_its_id_said_cut() {
    // Proves a word refused because the presences held couldn't be
    // read, which say whose it may be, is said by its id cut too.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    says(&mut far_writing, &[present("seen1")]).await;
    until(&skiff, |store| standing(store, "seen1")).await;
    // What that presence has this link read to send is read first: a
    // reading made to say presence ends the link where it fails, and
    // the one that judges the word is the one that fails here.
    tokio::time::sleep(2 * paced::PACE).await;
    skiff.fail_readings(true);
    says(
        &mut far_writing,
        &[word(&long("n"), &json!({"from": "seen1"}))],
    )
    .await;
    said_holding("go unread").await;
    skiff.fail_readings(false);

    let said = said_of(&"n".repeat(40));
    let [line] = &said[..] else {
        panic!("one line says the word refused, where these do: {said:?}");
    };
    // Between the two is how the reading failed: the word of its
    // task, lost as this store's reading panics.
    let opens = format!(
        "tern said {}, which a worker can't while the presences held go unread: ",
        cut_long("n")
    );
    assert!(
        line.starts_with(&opens) && line.ends_with(", so it isn't taken"),
        "the line says the id cut, why the reading failed and that the word isn't taken: {line}"
    );
    assert!(
        !line[opens.len()..].contains(&"n".repeat(40)),
        "and nothing more of the id after it: {line}"
    );
}

#[tokio::test(start_paused = true)]
async fn an_id_a_node_writes_under_its_own_name_is_said_whole() {
    // Proves a line says whole an id a node writes under its own
    // name, which holds `@` and `_`: a search by the id finds each
    // line of its story, and two findings of one millisecond, alike
    // in their first forty characters, aren't read as one.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    let waits = [word(NODES, &json!({"from": "SAK9FZ"})), present("seen1")];
    says(&mut far_writing, &waits).await;
    until(&skiff, |store| standing(store, "seen1")).await;

    assert_eq!(
        said_of(NODES),
        [format!(
            "tern said {NODES} as SAK9FZ, which holds no presence through it, so it waits for one"
        )],
        "the one line that says the word waits says the id its node wrote, whole"
    );
}

#[tokio::test(start_paused = true)]
async fn a_waiting_words_id_is_said_alike_as_its_link_ends_and_after() {
    // Proves the lines that say what became of a word still waiting
    // as its link ended say its id as the line of its waiting did:
    // the one that says it is kept for the next link, the one of
    // the link that takes it up, and the one that lets it go where
    // no link stood as its time came. Each said an id's first forty
    // characters and nothing of the rest, so a node's own id lost
    // its tail there, and a search by it found none of the three.
    let skiff = Memory::default();
    let odd = long("p");
    let both = format!("{NODES}, {}", cut_long("p"));
    let lasts = waiting::WAITS_FOR.as_secs();
    let (skiff_end, far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    let waits = [
        word(NODES, &json!({"from": "SAK9FZ"})),
        word(&odd, &json!({"from": "SAK9FZ"})),
    ];
    says(&mut far_writing, &waits).await;
    said_holding(&format!("said {} as SAK9FZ", cut_long("p"))).await;
    drop((far_reading, far_writing));
    let _ = skiff_end.await;
    let kept = said_holding("of its messages waiting for a presence").await;
    assert_eq!(
        kept,
        format!(
            "the link with tern ended with 2 of its messages waiting for a presence, which this \
             node keeps while it runs, for its next link, until {lasts} s from when each was \
             said: {both}"
        ),
        "the line that says two words are kept for the next link, whole, says each id as the \
         line of its waiting did"
    );

    let (skiff_end, far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    let taken = said_holding("takes up 2 of its messages").await;
    assert_eq!(
        taken,
        format!(
            "the link with tern takes up 2 of its messages that waited for a presence as its \
             last link ended: {both}"
        ),
        "the line of the link that takes the two up, whole, says each id so too"
    );
    drop((far_reading, far_writing));
    let _ = skiff_end.await;

    tokio::time::advance(waiting::WAITS_FOR + Duration::from_secs(5)).await;
    let let_go = said_holding("and no link with it stood").await;
    assert_eq!(
        let_go,
        format!(
            "2 of tern's messages waited for a presence as its link ended, and no link with it \
             stood as their time came, {lasts} s from when each was said, so they aren't \
             taken: {both}"
        ),
        "the line that lets the two go as their time comes, whole, says each id so too"
    );
}

#[tokio::test(start_paused = true)]
async fn a_word_too_many_to_take_up_is_said_by_its_id_as_any_is() {
    // Proves the line of the words a link doesn't take up, where more
    // waited as its machine's links ended than a link holds, says
    // an id a node wrote whole: it said its first forty characters.
    let skiff = Memory::default();
    let came = tokio::time::Instant::now();
    let body = |id: &str| json!({"id": id, "from": "SAK9FZ", "to": ["@WCJQSG"]});
    let mut left: Vec<store::Waited> = (1..=waiting::MOST)
        .map(|n| recent(0, "SAK9FZ", n))
        .map(|id| (came + Duration::from_secs(1), id.clone(), body(&id)))
        .collect();
    // The oldest of them, so the one a link holds no room for.
    left.push((came, NODES.to_owned(), body(NODES)));
    skiff.keep_waited("tern", left);
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;

    assert_eq!(
        said_holding("a link holds").await,
        format!(
            "1 more of tern's messages waited as its links ended than the {} a link holds, so \
             the oldest aren't taken up: {NODES}",
            waiting::MOST
        ),
        "the line of the one word not taken up, whole"
    );
}

#[tokio::test(start_paused = true)]
async fn a_word_refused_as_it_is_kept_has_its_id_said_cut() {
    // Proves a word of a session that stands, refused only as this
    // machine comes to keep it, is said by its id as any refused
    // word is: one whose body names another id, and one whose id no
    // store keeps a record under, which the store's own refusal
    // quoted whole beside it.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    says(&mut far_writing, &[present("seen1")]).await;
    until(&skiff, |store| standing(store, "seen1")).await;
    let (anothers, spaced) = (long("q"), "r s".repeat(100));
    let mut named_another = word(&anothers, &json!({"from": "seen1"}));
    if let Frame::Message { body, .. } = &mut named_another {
        body["id"] = json!("1-seen1-1-1");
    }
    let after = recent(0, "seen1", 2);
    let said = [
        named_another,
        word(&spaced, &json!({"from": "seen1"})),
        word(&after, &json!({"from": "seen1"})),
    ];
    says(&mut far_writing, &said).await;
    until(&skiff, |store| store.message(&after).is_some()).await;

    assert_eq!(
        said_of("refused "),
        [
            format!(
                "refused {} from tern: its body names another id",
                cut_long("q")
            ),
            format!(
                "refused {} (cut from 300 bytes) from tern: its id is not a mesh name: use \
                 letters, digits, -, _ and @",
                &spaced[..40]
            ),
        ],
        "the two lines that say a word refused as it is kept, each whole"
    );
}

#[tokio::test(start_paused = true)]
async fn a_word_the_store_refuses_has_its_id_said_cut_before_its_words() {
    // Proves a word of a session that stands, which the store itself
    // refuses as a disk that refuses a write does, is said by its id
    // as any refused word is, the store's own words after it.
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = skiff_to_a_worker(&skiff);
    says(&mut far_writing, &opening("tern")).await;
    says(&mut far_writing, &[present("seen1")]).await;
    until(&skiff, |store| standing(store, "seen1")).await;
    skiff.refuse_messages_to(&["@OAR001"]);
    let after = recent(0, "seen1", 2);
    let said = [
        word(&long("s"), &json!({"from": "seen1", "to": ["@OAR001"]})),
        word(&after, &json!({"from": "seen1"})),
    ];
    says(&mut far_writing, &said).await;
    until(&skiff, |store| store.message(&after).is_some()).await;

    let said = said_of("refused ");
    let [line] = &said[..] else {
        panic!("one line says the word refused, where these do: {said:?}");
    };
    // After it is why the store refused, in the store's words, which
    // this store ends so.
    let opens = format!("refused {} from tern: ", cut_long("s"));
    assert!(
        line.starts_with(&opens) && line.ends_with("is to a target a test has refused"),
        "the line opens with the id cut and who said it, and ends in the store's words: {line}"
    );
}

#[test]
fn an_id_is_said_whole_up_to_what_a_refusal_quotes_and_as_cut_only_where_cut() {
    // Proves where a line stops saying an id whole and bare: at the
    // length a refusal quotes and at the first letter no store keeps
    // a name with; and that past either it says how long the id is,
    // as a cut only where some of it is left out.
    let longest = format!("{}@sand_box-{}", "7".repeat(13), "a".repeat(73));
    assert_eq!(longest.len(), ID_MOST, "the fixture isn't the longest id");
    assert_eq!(id_said(&longest), longest, "the longest id said whole");
    let longer = format!("{longest}a");
    assert_eq!(
        id_said(&longer),
        format!("{} (cut from 97 bytes)", &longer[..40]),
        "one a byte longer is cut"
    );
    assert_eq!(
        id_said(""),
        " (0 bytes)",
        "an empty id is said by its length, so the line shows one was said"
    );
    let edge = format!("1765432109876-lane01-1\u{e9}{}", "t".repeat(17));
    assert_eq!(
        (edge.chars().count(), edge.len()),
        (40, 41),
        "the fixture isn't forty characters of 41 bytes"
    );
    assert_eq!(
        id_said(&edge),
        format!("{edge} (41 bytes)"),
        "an id of just the forty characters a cut keeps, one of them of two bytes, is said \
         with its length and not as cut"
    );
    assert_eq!(
        id_said(&format!("{edge}t")),
        format!("{edge} (cut from 42 bytes)"),
        "and one a character longer is cut"
    );
    for odd in [" ", "/", ".", "\"", "\u{e9}"] {
        let id = format!("1765432109876-lane01-1{odd}1");
        assert_eq!(
            id_said(&id),
            format!("{id} ({} bytes)", id.len()),
            "an id of under forty characters holding {odd:?} is said with its length and \
             not as cut, since nothing of it is left out"
        );
        let id = format!("{id}-{}", "t".repeat(40));
        let shown: String = id.chars().take(40).collect();
        assert_eq!(
            id_said(&id),
            format!("{shown} (cut from {} bytes)", id.len()),
            "a longer id holding {odd:?} is cut, and said to be"
        );
    }
}
