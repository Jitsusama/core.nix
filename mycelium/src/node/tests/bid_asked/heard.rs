//! What a node keeps of a bidding a link's end hands it at its
//! socket: one from its own process or the end of its link with the
//! machine that made it, kept with the person and instant it was told
//! with where it was bid later than the one held, and any other
//! refused saying why, the name it was handed in and what is shown of
//! why held to their bounds.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::sprout_said::surface::hearing;
use super::super::starter_said::ends_link_with;
use super::*;

/// What `skiff` answers its link's end handing it `bidding` as osprey
/// told it.
async fn handed(skiff: &Shared<Memory>, bidding: Value) -> Reply {
    at_socket(skiff, bidden("osprey", bidding)).await
}

/// What `asking` comes to within the case's patience, for a case that
/// waits on nothing else.
fn waited<T>(asking: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let ended = async { tokio::time::timeout(PATIENCE, asking).await };
    let ended = runtime.expect("a runtime starts").block_on(ended);
    ended.expect("it ended within the case's patience")
}

/// What a node answers a bidding handed it by an asker that is no
/// link's end it takes one from.
const NO_END: &str = "no bidding is kept: a bidding a link heard is handed this node only by a \
                      link's end in its own process or the end of its link with the machine \
                      that made it, never by another client of its socket";

// Any client could else bid a post in the person's name on any change
// by saying a link heard it.
#[tokio::test]
async fn a_bidding_a_link_heard_is_taken_from_a_links_end_alone() {
    let (mut skiff, _, _dir) = proving(By::Person);
    let post = told(Mode::Post, jiff::Timestamp::now());
    let said = serde_json::to_value(&post).expect("a bidding writes");
    for client in [None, Some(1)] {
        skiff.client = client;
        let why = refused(&skiff, handed(&skiff, said.clone()).await);
        assert_eq!(why, NO_END, "asked by {client:?}");
    }
    skiff.client = i32::try_from(std::process::id()).ok();
    assert_eq!(
        kept(handed(&skiff, said).await),
        post,
        "the node's own process, as a link it keeps there, is taken"
    );
    assert_eq!(held(&skiff, TIDE), Some(post), "it is held");
}

#[test]
fn a_bidding_a_link_heard_is_kept_with_the_person_and_instant_it_was_told_with() {
    let (skiff, dir, _dir) = hearing(proving(By::Person));
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(2);
    let show = told(Mode::Show, before);
    let said = serde_json::to_value(&show).expect("a bidding writes");
    assert_eq!(
        kept(waited(handed(&skiff, said))),
        show,
        "it is answered as told, the instant its own"
    );
    let file = fs::read(dir.join("biddings-work.json")).expect("the file reads");
    let listed: Value = serde_json::from_slice(&file).expect("it lists biddings");
    let mut with = serde_json::to_value(&show).expect("a bidding writes");
    let fields = with.as_object_mut().expect("a bidding is a map");
    fields.insert("from".to_owned(), Value::from("osprey"));
    assert_eq!(
        listed,
        Value::Array(vec![with]),
        "the file holds it as told, with the machine that told it"
    );
    let earlier = told(Mode::Post, before - jiff::SignedDuration::from_secs(1));
    let said = serde_json::to_value(&earlier).expect("a bidding writes");
    assert_eq!(
        kept(waited(handed(&skiff, said))),
        show,
        "one bid before the one held is answered the one held"
    );
    assert_eq!(held(&skiff, TIDE), Some(show), "and the one held stays");
}

#[test]
fn a_bidding_a_link_heard_that_this_node_cant_keep_is_refused_saying_why() {
    let (skiff, _, _dir) = hearing(proving(By::Person));
    let now = jiff::Timestamp::now();
    let post = told(Mode::Post, now);
    let with = |name: &str, value: Value| {
        let mut said = serde_json::to_value(&post).expect("a bidding writes");
        let fields = said.as_object_mut().expect("a bidding is a map");
        fields.insert(name.to_owned(), value);
        said
    };
    let another = with("person", json!("wren"));
    let narrowed = with("until", json!("2027-01-01T00:00:00Z"));
    let ahead = told(Mode::Post, now + jiff::SignedDuration::from_hours(1));
    let lapsed = told(Mode::Post, now - jiff::SignedDuration::from_hours(31 * 24));
    let cases = [
        (
            json!("post"),
            "what \"osprey\" told reads as no bidding (invalid type: string \"post\", expected \
             struct Bidding)",
        ),
        (
            narrowed,
            "what \"osprey\" told reads as no bidding (unknown field `until`, expected one of \
             `change`, `person`, `mode`, `by`, `surface`, `at`, `showing`)",
        ),
        (
            another,
            "what \"osprey\" told is \"wren\"'s, and this node keeps its one person's alone",
        ),
        (
            serde_json::to_value(&ahead).expect("a bidding writes"),
            "it says it was bid more than 300 seconds past this node's clock; set the clock of \
             the machine it was bid at, or this one's, and it is kept when told again",
        ),
        (
            serde_json::to_value(&lapsed).expect("a bidding writes"),
            "it was bid 30 days ago or longer, so it is none by now",
        ),
    ];
    for (said, wanted) in cases {
        let why = refused(&skiff, waited(handed(&skiff, said)));
        assert_eq!(
            why,
            format!("no bidding is kept: {wanted}"),
            "the refusal is said whole, to its last word"
        );
    }
}

// The showing a press was made on is the person's word as much as
// its mode is, so one a link heard is kept with it, in the file as
// in the answer; and one whose showing is no sum is no bidding, the
// review held, since a part of the word would name no draft.
#[test]
fn a_bidding_a_link_heard_is_kept_with_the_showing_it_was_told_with_or_refused() {
    let (mut skiff, dir, _dir) = proving(By::Person);
    // Asked by its own process, as a link it keeps there asks it.
    skiff.client = i32::try_from(std::process::id()).ok();
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(2);
    let mut said = serde_json::to_value(told(Mode::Post, before)).expect("a bidding writes");
    said["showing"] = json!(SHOWN[1..]);
    let why = refused(&skiff, waited(handed(&skiff, said.clone())));
    assert_eq!(
        why,
        "no bidding is kept: what \"osprey\" told reads as no bidding (`showing` is 64 \
         lowercase hex letters)",
        "of a showing a letter short"
    );
    said["showing"] = json!(SHOWN);
    let answered = kept(waited(handed(&skiff, said.clone())));
    assert_eq!(
        serde_json::to_value(&answered).expect("a bidding writes"),
        said,
        "it is answered as told, its showing with it"
    );
    let file = fs::read(dir.join("biddings-work.json")).expect("the file reads");
    let listed: Value = serde_json::from_slice(&file).expect("it lists biddings");
    said["from"] = json!("osprey");
    assert_eq!(
        listed,
        Value::Array(vec![said]),
        "the file holds it as told, with its showing and the machine that told it"
    );
}

/// What a node answers a bidding handed it in a name that is no
/// machine's.
const NO_MACHINE: &str = "no bidding is kept: `from` names no machine: a machine's name is 1 to \
                          255 letters, digits, `-`, `_` and `@`";

// The name is said back in a refusal and in the log, at any length
// and with any letter, until it is held to a machine's.
#[tokio::test]
async fn a_bidding_handed_in_a_name_that_is_no_machines_is_refused_and_the_name_not_said() {
    let (mut skiff, _, _dir) = hearing(proving(By::Person));
    let post = told(Mode::Post, jiff::Timestamp::now());
    let said = serde_json::to_value(&post).expect("a bidding writes");
    let long = "o".repeat(256);
    for from in ["", long.as_str(), "../osprey", "osprey\u{202e}"] {
        let answer = at_socket(&skiff, bidden(from, said.clone())).await;
        assert_eq!(refused(&skiff, answer), NO_MACHINE, "handed as {from:?}");
    }
    let own = skiff.client.replace(1);
    let answer = at_socket(&skiff, bidden(&long, said.clone())).await;
    assert_eq!(
        refused(&skiff, answer),
        NO_MACHINE,
        "the name is judged before who hands it"
    );
    assert_eq!(
        crate::lines::said_holding(&long),
        Vec::<String>::new(),
        "so the log holds no line with the name"
    );
    skiff.client = own;
    let longest = "o".repeat(255);
    let answer = at_socket(&skiff, bidden(&longest, said)).await;
    assert_eq!(kept(answer), post, "a name of 255 letters is a machine's");
}

// A bid here has its change spelled and its surface proved. One a
// link brought is the other machine's to write, so it is held to the
// same, and the refusal shows no more of why than a line holds.
#[tokio::test]
async fn a_bidding_a_link_heard_is_spelled_as_one_bid_here_and_why_not_shown_past_200_letters() {
    let (skiff, _, _dir) = hearing(proving(By::Person));
    let post = serde_json::to_value(told(Mode::Post, jiff::Timestamp::now()));
    let post = post.expect("a bidding writes");
    let mut cases = vec![];
    for (key, word, wrong) in [
        (
            "change",
            format!("{TIDE}\n"),
            "holds a letter that doesn't show",
        ),
        (
            "by",
            "press\u{200b}".to_owned(),
            "holds a letter that doesn't show",
        ),
        (
            "surface",
            " launcher".to_owned(),
            "begins or ends with a blank",
        ),
    ] {
        let mut said = post.clone();
        said[key] = json!(word);
        cases.push((said, format!("`{key}` {wrong}")));
    }
    let mut more = post;
    more[format!("until\u{2028}{}", "l".repeat(400))] = json!(1);
    cases.push((more, format!("unknown field `until {}", "l".repeat(179))));
    for (said, wanted) in cases {
        let why = refused(&skiff, handed(&skiff, said).await);
        assert_eq!(
            why,
            format!("no bidding is kept: what \"osprey\" told reads as no bidding ({wanted})"),
            "the refusal is said whole, to its last word"
        );
    }
}

// A clock ahead at another machine may have stamped the one held
// later than this node's now. The person bid here after this node
// held it, so theirs is stamped the instant past it: with the rule
// out it would be stamped now, and the older say would stand
// wherever both are read.
#[tokio::test]
async fn a_bid_here_after_one_a_link_brought_from_ahead_is_stamped_past_it() {
    let (skiff, _, _dir) = proving(By::Person);
    let mut link = skiff.clone();
    link.client = i32::try_from(std::process::id()).ok();
    let ahead = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(200);
    let post = told(Mode::Post, ahead);
    let said = serde_json::to_value(&post).expect("a bidding writes");
    assert_eq!(
        kept(handed(&link, said).await),
        post,
        "the one from ahead is kept"
    );
    let decline = kept(asked(&skiff, bid(TIDE, "decline", "launcher")).await);
    assert_eq!(
        decline.at,
        ahead + jiff::SignedDuration::from_millis(1),
        "a bid here is stamped the instant past the one held, which was bid ahead of now"
    );
    assert_eq!(
        held(&skiff, TIDE),
        Some(decline),
        "the decline bid here stands in place of the post from ahead"
    );
}

/// Skiff, a machine in `dir` keeping of its maker what `keeps` says, its
/// biddings kept in that folder, asked by a process nothing proves a
/// link's end, or by the end of its link with `linked`.
fn a_made_machine(dir: &Path, keeps: Keeps, linked: Option<&str>) -> Shared<Memory> {
    let (mut skiff, _) = a_machine(dir, keeps, false);
    skiff.biddings = Arc::new(Biddings::beside(&dir.join("carries.jsonl"), "work"));
    if let Some(linked) = linked {
        ends_link_with(&mut skiff, dir, linked);
    }
    skiff
}

/// What `skiff` answers `bidding` handed it at its socket as one
/// `from` told.
async fn handed_as(skiff: &Shared<Memory>, from: &str, bidding: &Bidding) -> Reply {
    let bidding = serde_json::to_value(bidding).expect("a bidding writes");
    at_socket(skiff, bidden(from, bidding)).await
}

// The person bids at the machine their worker machines are made
// from, which dials each: a worker machine's end of that link runs
// apart from its node, in a process the login started. The node
// takes what that end hands it as it takes a secret's value: from
// the end of its link with the machine its own record says made it,
// proved by the kernel's word and the claim it holds, and kept as
// that machine's.
#[tokio::test]
async fn a_bidding_the_end_of_a_node_s_link_with_its_maker_hands_it_is_kept_as_that_machine_s() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = a_made_machine(dir.path(), Keeps::AsAWorker, Some(MAKER));
    let post = told(Mode::Post, jiff::Timestamp::now());
    assert_eq!(
        kept(handed_as(&skiff, MAKER, &post).await),
        post,
        "the end of its link with its maker is taken from"
    );
    assert_eq!(held(&skiff, TIDE), Some(post.clone()), "it is held");
    let file = fs::read(dir.path().join("biddings-work.json")).expect("the file reads");
    let listed: Value = serde_json::from_slice(&file).expect("it lists biddings");
    assert_eq!(
        listed[0]["from"],
        json!(MAKER),
        "the file says which machine told it"
    );
}

// A session's process reaches this socket and can say a link's
// words, and a machine beside is no place the person bids from yet: so
// who the asker says told it counts for nothing, the asker is proved
// the end of the link with that very machine, and that machine is
// the one this node's record says made it.
#[tokio::test]
async fn a_bidding_handed_by_any_other_than_the_end_of_the_link_with_its_maker_is_refused() {
    let post = told(Mode::Post, jiff::Timestamp::now());
    let cases = [
        (Keeps::AsAWorker, None, MAKER, "an asker nothing proves"),
        (
            Keeps::AsAWorker,
            Some(BESIDE),
            BESIDE,
            "a machine beside's end",
        ),
        (
            Keeps::AsAWorker,
            Some(BESIDE),
            MAKER,
            "a machine beside's end that names the maker",
        ),
        (
            Keeps::AsAWorker,
            Some(MAKER),
            BESIDE,
            "the maker's end that names a machine beside",
        ),
        (
            Keeps::None,
            Some(MAKER),
            MAKER,
            "the end of a link with a machine no record says made this one",
        ),
    ];
    for (keeps, linked, from, who) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = a_made_machine(dir.path(), keeps, linked);
        let why = refused(&skiff, handed_as(&skiff, from, &post).await);
        assert_eq!(why, NO_END, "{who}");
    }
}
