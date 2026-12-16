//! What a node keeps of a bid a surface asks at its socket: the
//! bidding, written with the node's own person and instant, of an ask
//! whose surface it proves, and nothing of any other, each refused
//! saying why. The kernel's folder of processes, the program and what
//! the machine declares are the stand-ins a sprout's surface is
//! proved against (`sprout_said::surface`).

use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::sprout_said::surface::{UNIT, grouped, skiff_proving};
use super::starter_said::ends_link_with;
use super::*;
use crate::node::bidding::Biddings;
use crate::record::bidding::{Bidding, Mode};
use crate::wire::{Bid, Bidden, Reply};

/// The change each case bids on.
const TIDE: &str = "https://harbour.example/tide/pull/12";

/// A bid of `mode` on `change`, made by a press, that says `surface`
/// asks it.
fn bid(change: &str, mode: &str, surface: &str) -> Bid {
    let said = json!({"change": change, "mode": mode, "by": "press", "surface": surface});
    serde_json::from_value(said).expect("a bid reads")
}

/// What `skiff` answers `bid`, waited on no longer than a case waits
/// for any answer.
async fn asked(skiff: &Shared<Memory>, bid: Bid) -> Reply {
    tokio::time::timeout(PATIENCE, skiff.bid_asked(bid))
        .await
        .expect("a bid is answered within the case's patience")
}

/// The bidding `skiff` lists for `change`, where one stands: its
/// record's fields, the interface's own three taken off.
fn held(skiff: &Shared<Memory>, change: &str) -> Option<Bidding> {
    let listed = daemon::Holds::records(skiff, "bidding").expect("the node holds the kind");
    listed.into_values().find_map(|record| {
        let mut fields = record.value();
        let said = fields.as_object_mut().expect("a record is a map");
        said.retain(|name, _| !["key", "kind", "heard"].contains(&name.as_str()));
        let bid = serde_json::from_value::<Bidding>(fields)
            .unwrap_or_else(|error| panic!("a record of the kind reads as no bidding: {error}"));
        (bid.change == change).then_some(bid)
    })
}

/// The bidding `answer` says was kept.
fn kept(answer: Reply) -> Bidding {
    match answer {
        Ok(Response::Bidding(kept)) => kept,
        other => panic!("wanted the bidding as kept: {other:?}"),
    }
}

/// Why `answer` refused, where it kept nothing for [`TIDE`] on `skiff`.
fn refused(skiff: &Shared<Memory>, answer: Reply) -> String {
    let why = answer.expect_err("wanted a refusal");
    assert_eq!(held(skiff, TIDE), None, "a bid refused ({why}) was kept");
    why
}

/// Skiff under a new folder, everything a surface is proved by
/// standing, its asker judged `by`, its biddings kept in that folder's
/// `biddings-work.json`; the folder is kept with it.
fn proving(by: By) -> (Shared<Memory>, PathBuf, tempfile::TempDir) {
    let kept = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(kept.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, by);
    skiff.biddings = Arc::new(Biddings::beside(&dir.join("carries.jsonl"), "work"));
    (skiff, dir, kept)
}

// The press the launcher's row makes: the node writes who bids and
// when, the ask saying neither, and answers the bidding as it keeps
// it, which a list of the kind then says.
#[tokio::test]
async fn a_bid_at_a_proved_surface_is_kept_and_answered_as_kept() {
    let (skiff, _, _dir) = proving(By::Person);
    let before = jiff::Timestamp::now();
    let answered = kept(asked(&skiff, bid(TIDE, "show", "launcher")).await);
    assert_eq!(
        (answered.change.as_str(), answered.person.as_str()),
        (TIDE, "person"),
        "it is kept for the change as said and the node's own person"
    );
    assert_eq!(
        (
            answered.mode,
            answered.by.as_str(),
            answered.surface.as_str()
        ),
        (Mode::Show, "press", "launcher"),
        "it says what was bid, how, and the surface proved"
    );
    assert!(
        answered.at >= before,
        "it is stamped {}, before it was asked",
        answered.at
    );
    assert!(
        answered.at <= jiff::Timestamp::now(),
        "it is stamped {}, after it was answered",
        answered.at
    );
    assert_eq!(held(&skiff, TIDE), Some(answered.clone()), "it is held");
    let listed = daemon::Holds::records(&skiff, "bidding").expect("the node holds the kind");
    let ids: Vec<&String> = listed.keys().collect();
    let id = format!("bidding:{}", json!([TIDE, "person"]));
    assert_eq!(
        ids,
        [&id],
        "a list of the kind says it, by its change and person"
    );
}

// A later press on the same change is the person's newer say: it
// takes the place of the one held, and is never stamped at or before
// it, so wherever both reach, the newer stands.
#[tokio::test]
async fn a_later_bid_takes_the_place_of_the_one_held() {
    let (skiff, _, _dir) = proving(By::Person);
    let post = kept(asked(&skiff, bid(TIDE, "post", "launcher")).await);
    let decline = kept(asked(&skiff, bid(TIDE, "decline", "launcher")).await);
    assert!(
        decline.at > post.at,
        "the later bid is stamped {}, no later than the one it follows, {}",
        decline.at,
        post.at
    );
    assert_eq!(
        held(&skiff, TIDE).map(|held| held.mode),
        Some(Mode::Decline),
        "a decline stands as the bidding held"
    );
}

// Any process of the account may say a surface's word. Said from
// another unit it proves nothing, and a bid is the person's say only
// where it is proved, so nothing is kept and the refusal says why.
#[tokio::test]
async fn a_bid_from_a_surface_that_isnt_proved_is_refused_and_nothing_is_kept() {
    let (skiff, dir, _dir) = proving(By::Person);
    let found = "app.slice/app-kitty-2830.scope";
    grouped(
        &dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{found}"),
    );
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        why,
        format!(
            "no bidding is kept: the surface launcher isn't proved: its asker runs in the unit \
             {found}, not in {UNIT}, which this machine declares as proving its surfaces; a \
             bidding is kept only of a press at a surface this node proves"
        ),
        "the refusal says the unit found, the one declared and what is kept"
    );
}

// What is said for a surface in any other shape than its word is
// never said back, as a sprout's isn't.
#[tokio::test]
async fn a_bid_that_names_its_surface_in_no_word_is_refused_and_never_said_back() {
    let (skiff, _, _dir) = proving(By::Person);
    for surface in ["", "Launcher", "the launcher", &"a".repeat(33)] {
        let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", surface)).await);
        assert_eq!(
            why,
            "no bidding is kept: a bid names the surface that asks it in one word of lowercase \
             letters, 32 at most",
            "of a surface said as {surface:?}"
        );
    }
}

// An agent's process is never the person: one the kernel tells runs
// in an agents' unit is refused as any ask of the person's alone is,
// and one judged an agent's by another mark proves no surface.
#[tokio::test]
async fn an_agents_bid_is_refused_and_nothing_is_kept() {
    let (skiff, dir, _dir) = proving(By::Person);
    grouped(
        &dir,
        "/user.slice/user-1000.slice/user@1000.service/agents.slice/pi-host-7.service",
    );
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        why,
        "this asks from pi-host-7.service, an agent's, so it can't bid on a change: only the \
         person's own login does",
        "an asker in an agents' unit is refused as an agent, by its unit"
    );
    let (skiff, _, _dir) = proving(By::Agent(crate::declared::Kind::Fence));
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        why,
        "no bidding is kept: the surface launcher isn't proved: its asker is an agent's \
         process; a bidding is kept only of a press at a surface this node proves",
        "an asker judged an agent's by another mark proves no surface"
    );
}

// The key is the change's address whole, so one a reader couldn't
// spell again is refused and never mended, each refusal naming the
// field and what is wrong with it.
#[tokio::test]
async fn a_bid_a_bidding_cant_hold_is_refused_naming_its_field() {
    let (skiff, _, _dir) = proving(By::Person);
    let long = format!("https://harbour.example/{}", "a".repeat(300));
    for (change, wrong) in [
        ("", "`change` is 1 to 300 letters"),
        (long.as_str(), "`change` is 1 to 300 letters"),
        (
            " https://harbour.example/tide/pull/12",
            "`change` begins or ends with a blank",
        ),
        (
            "https://harbour.example/tide/pull/12\n",
            "`change` holds a letter that doesn't show",
        ),
        (
            "https://harbour.example/tide\u{200b}/pull/12",
            "`change` holds a letter that doesn't show",
        ),
    ] {
        let why = asked(&skiff, bid(change, "post", "launcher")).await;
        let why = why.expect_err("wanted a refusal");
        assert_eq!(why, format!("no bidding is kept: {wrong}"), "of {change:?}");
        assert_eq!(held(&skiff, change), None, "a change refused was kept");
    }
    let mut wordless = bid(TIDE, "post", "launcher");
    wordless.by = String::new();
    let why = refused(&skiff, asked(&skiff, wordless).await);
    assert_eq!(
        why, "no bidding is kept: `by` is 1 to 64 letters",
        "a bid that says nothing of how it was made names `by`"
    );
}

// How it was bid is read beside the change wherever a bidding is, so
// it is held to the same spelling.
#[tokio::test]
async fn a_bid_whose_by_a_reader_couldnt_spell_again_is_refused_naming_it() {
    let (skiff, _, _dir) = proving(By::Person);
    for (by, wrong) in [
        ("press\n", "holds a letter that doesn't show"),
        (" press", "begins or ends with a blank"),
    ] {
        let mut odd = bid(TIDE, "post", "launcher");
        by.clone_into(&mut odd.by);
        let why = refused(&skiff, asked(&skiff, odd).await);
        assert_eq!(
            why,
            format!("no bidding is kept: `by` {wrong}"),
            "of a by said {by:?}"
        );
    }
}

// A disk that takes no write while the person declines: answered as kept, the
// decline would be lost with the node and the post stand again.
#[tokio::test]
async fn a_bid_the_nodes_file_cant_take_is_refused_and_the_bidding_it_held_stands() {
    let (skiff, dir, _dir) = proving(By::Person);
    let post = kept(asked(&skiff, bid(TIDE, "post", "launcher")).await);
    // A folder where the file is first written beside itself: the write fails.
    fs::create_dir(dir.join("biddings-work.json.new")).expect("a folder in its way");
    let why = asked(&skiff, bid(TIDE, "decline", "launcher"))
        .await
        .expect_err("a decline the file didn't take was answered as kept");
    assert!(
        why.starts_with("no bidding is kept: this node's file of biddings couldn't be written ("),
        "the refusal doesn't open by naming the file: {why}"
    );
    assert!(
        why.ends_with("), so what it held stands; ask again once it can be"),
        "the refusal doesn't end on what stands: {why}"
    );
    assert_eq!(
        held(&skiff, TIDE),
        Some(post),
        "the node lists a decline its next start won't read"
    );
}

/// The person's bidding of `mode` on [`TIDE`], bid at `at` at a
/// launcher on another of their machines.
fn told(mode: Mode, at: jiff::Timestamp) -> Bidding {
    Bidding {
        change: TIDE.to_owned(),
        person: "person".to_owned(),
        mode,
        by: "press".to_owned(),
        surface: "launcher".to_owned(),
        at,
    }
}

/// What `skiff` answers its link's end handing it `bidding` as osprey
/// told it.
async fn handed(skiff: &Shared<Memory>, bidding: Value) -> Reply {
    at_socket(skiff, bidden("osprey", bidding)).await
}

/// What `asking` comes to, for a case that waits on nothing else.
fn waited<T>(asking: impl Future<Output = T>) -> T {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    runtime.expect("a runtime starts").block_on(asking)
}

/// The ask a link's end hands its node with `bidding` as one `from`
/// told.
fn bidden(from: &str, bidding: Value) -> Request {
    let from = from.to_owned();
    Request::Bidden(Bidden { from, bidding })
}

/// What `skiff` answers `asked` as its socket's asks are answered, a
/// line each.
async fn at_socket(skiff: &Shared<Memory>, asked: Request) -> Reply {
    let answer = tokio::time::timeout(PATIENCE, answered(skiff, Ok(asked)));
    match answer.await.expect("answered within the case's patience") {
        Answer::Ok(answer) => Ok(answer),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Skiff as [`proving`] makes it, asked by its own process, as a link
/// it keeps there asks it.
fn hearing() -> (Shared<Memory>, PathBuf, tempfile::TempDir) {
    let (mut skiff, dir, kept) = proving(By::Person);
    skiff.client = i32::try_from(std::process::id()).ok();
    (skiff, dir, kept)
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
    let (skiff, dir, _dir) = hearing();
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
    let (skiff, _, _dir) = hearing();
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
             `change`, `person`, `mode`, `by`, `surface`, `at`)",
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

/// What a node answers a bidding handed it in a name that is no
/// machine's.
const NO_MACHINE: &str = "no bidding is kept: `from` names no machine: a machine's name is 1 to \
                          255 letters, digits, `-`, `_` and `@`";

// The name is said back in a refusal and in the log, at any length
// and with any letter, until it is held to a machine's.
#[tokio::test]
async fn a_bidding_handed_in_a_name_that_is_no_machines_is_refused_and_the_name_not_said() {
    let (mut skiff, _, _dir) = hearing();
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
        "the name is judged before who hands it, so the log never holds it"
    );
    skiff.client = own;
    let answer = at_socket(&skiff, bidden(&long[..255], said)).await;
    assert_eq!(kept(answer), post, "a name of 255 letters is a machine's");
}

// A bid here has its change spelled and its surface proved. One a
// link brought is the other machine's to write, so it is held to the
// same, and the refusal shows no more of why than a line holds.
#[tokio::test]
async fn a_bidding_a_link_heard_is_spelled_as_one_bid_here_and_why_not_shown_past_200_letters() {
    let (skiff, _, _dir) = hearing();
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

// What the person asks at a surface and what a link's end hands the
// node are each answered apart from the node's plain answers, which
// say so of all three and keep nothing.
#[tokio::test]
async fn a_bid_and_an_arranging_at_the_socket_are_each_answered_by_what_keeps_it() {
    let (skiff, _, _dir) = proving(By::Person);
    let show = Request::Bid(bid(TIDE, "show", "launcher"));
    assert_eq!(
        kept(at_socket(&skiff, show.clone()).await).mode,
        Mode::Show,
        "a bid at the socket is kept"
    );
    let arranged = json!({"Arrange": {"host": "harbour.example", "author": "wren",
        "repository": "harbour/tide", "paths": [], "mode": "show", "state": "stands",
        "by": "press", "surface": "a surface no node proves"}});
    let arranged: Request = serde_json::from_value(arranged).expect("an arranging reads");
    let why = (at_socket(&skiff, arranged.clone()).await).expect_err("wanted a refusal");
    assert!(
        why.starts_with("no arrangement is kept: "),
        "an arranging is refused in an arrangement's words: {why}"
    );
    let heard = bidden("osprey", json!("post"));
    let (surface, end) = ("answered by `of_a_surface`", "answered by `bidden_asked`");
    for (plain, by) in [(show, surface), (arranged, surface), (heard, end)] {
        assert_eq!(
            skiff.answer(plain),
            Err(by.to_owned()),
            "the node's plain answers reach none of the three"
        );
    }
}

/// Skiff as [`proving`] makes it over what `lay` leaves in its folder
/// first, its biddings read from there as a node's start reads them.
fn started_over(lay: impl Fn(&Path)) -> (Shared<Memory>, PathBuf, tempfile::TempDir) {
    let (mut skiff, dir, kept) = proving(By::Person);
    lay(&dir);
    skiff.biddings = Arc::new(Biddings::beside(&dir.join("carries.jsonl"), "work"));
    (skiff, dir, kept)
}

// The store refuses a bid past its most where each held was bid
// later; the socket says so in the same words, and the file is left
// to the byte.
#[tokio::test]
async fn a_bid_while_4096_stand_each_bid_later_is_refused_and_the_file_left_as_it_was() {
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(100);
    let full: Vec<Bidding> = (0..4096)
        .map(|n| Bidding {
            change: format!("https://harbour.example/oars/pull/{n}"),
            ..told(Mode::Post, later)
        })
        .collect();
    let written = serde_json::to_vec(&full).expect("biddings write");
    let (skiff, dir, _dir) =
        started_over(|dir| fs::write(dir.join("biddings-work.json"), &written).expect("a file"));
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        why, "no bidding is kept: 4096 stand, each bid later than this one",
        "the refusal says how many stand and that each was bid later"
    );
    let after = fs::read(dir.join("biddings-work.json")).expect("the file reads");
    assert_eq!(
        after.len(),
        written.len(),
        "a bid refused changed the file's length"
    );
    assert!(after == written, "a bid refused wrote the file anew");
}

// A file the node couldn't read as it started is left as it is, and
// every bid refused in words that say what puts it right; put right,
// the next start keeps a bid, as those words promise.
#[tokio::test]
async fn a_bid_beside_a_file_unread_at_the_start_is_refused_until_a_start_over_one_put_right() {
    // A folder where the file belongs: the read fails, and not as a file missing.
    let (skiff, dir, _dir) =
        started_over(|dir| fs::create_dir(dir.join("biddings-work.json")).expect("a folder"));
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        why,
        "no bidding is kept: this node couldn't read its file of biddings when it started and \
         has left it as it is; its log says why, and it keeps a bid once the file is put right \
         and it starts again",
        "the refusal says the file wasn't read and what puts it right"
    );
    fs::remove_dir(dir.join("biddings-work.json")).expect("the folder goes");
    let mut again = skiff;
    again.biddings = Arc::new(Biddings::beside(&dir.join("carries.jsonl"), "work"));
    let post = kept(asked(&again, bid(TIDE, "post", "launcher")).await);
    assert_eq!(
        held(&again, TIDE),
        Some(post),
        "a start over the file put right keeps a bid"
    );
}
