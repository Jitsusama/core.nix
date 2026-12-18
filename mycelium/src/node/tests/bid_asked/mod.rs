//! What a node keeps of a bid a surface asks at its socket: the
//! bidding, written with the node's own person and instant, of an ask
//! whose surface it proves, and nothing of any other, each refused
//! saying why. The kernel's folder of processes, the program and what
//! the machine declares are the stand-ins a sprout's surface is
//! proved against (`sprout_said::surface`). What it keeps of a bidding
//! a link's end hands it is in `heard.rs`.

use super::sprout_said::surface::the_portals::{in_the_window, portal_asks};
use super::sprout_said::surface::{UNIT, grouped, skiff_proving};
use super::*;
use crate::node::bidding::Biddings;
use crate::record::bidding::{Bidding, Mode};
use crate::wire::{Bid, Bidden, Reply};

mod heard;

/// The change each case bids on.
const TIDE: &str = "https://harbour.example/tide/pull/12";

/// A showing as a harness names one: the sum of what a row showed, in
/// 64 lowercase hex letters.
const SHOWN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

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
/// record's fields, the interface's own three and the machine that
/// told it taken off.
fn held(skiff: &Shared<Memory>, change: &str) -> Option<Bidding> {
    let listed = daemon::Holds::records(skiff, "bidding").expect("the node holds the kind");
    listed.into_values().find_map(|record| {
        let mut fields = record.value();
        let said = fields.as_object_mut().expect("a record is a map");
        said.retain(|name, _| !["key", "kind", "heard", "from"].contains(&name.as_str()));
        let bid = serde_json::from_value::<Bidding>(fields)
            .unwrap_or_else(|error| panic!("a record of the kind reads as no bidding: {error}"));
        (bid.change == change).then_some(bid)
    })
}

/// The bidding `answer` says was kept.
fn kept(answer: Reply) -> Bidding {
    match answer {
        Ok(Response::Bidding(kept)) => *kept,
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

// The row a press is made on shows one draft of a review, and the
// review posts that draft alone: the bid names it, in its harness's
// sum of what was shown, and the node keeps the word whole, holding
// it to a sum's shape and reading nothing in it. A press that names
// none is kept as it always was, and takes the word away.
#[tokio::test]
async fn a_bid_that_names_its_showing_is_kept_with_it_and_one_in_another_shape_is_refused() {
    let (skiff, _, _dir) = proving(By::Person);
    let on = |showing: &str| -> Bid {
        let mut said = serde_json::to_value(bid(TIDE, "post", "launcher")).expect("a bid");
        said["showing"] = json!(showing);
        serde_json::from_value(said).expect("a bid that names its showing reads")
    };
    for (showing, what) in [
        (SHOWN[1..].to_owned(), "a letter short"),
        (format!("{SHOWN}0"), "a letter long"),
        (SHOWN.to_uppercase(), "in capitals"),
        (SHOWN.replace('0', "g"), "with a letter that is no hex"),
    ] {
        let why = refused(&skiff, asked(&skiff, on(&showing)).await);
        assert_eq!(
            why, "no bidding is kept: `showing` is 64 lowercase hex letters",
            "of a showing {what}"
        );
    }
    let answered = kept(asked(&skiff, on(SHOWN)).await);
    let said = serde_json::to_value(&answered).expect("a bidding writes");
    assert_eq!(
        said["showing"],
        json!(SHOWN),
        "the bidding answered: {said}"
    );
    assert_eq!(held(&skiff, TIDE), Some(answered), "it is held as answered");
    let record = |skiff: &Shared<Memory>| {
        let listed = daemon::Holds::records(skiff, "bidding").expect("the node holds the kind");
        let mut listed = listed.into_values();
        listed.next().expect("the bidding's record").value()
    };
    assert_eq!(
        record(&skiff).get("showing"),
        Some(&json!(SHOWN)),
        "its record says the showing it was pressed on"
    );
    let plain = kept(asked(&skiff, bid(TIDE, "show", "launcher")).await);
    let said = serde_json::to_value(&plain).expect("a bidding writes");
    assert_eq!(said.get("showing"), None, "a press that names none: {said}");
    assert_eq!(
        record(&skiff).get("showing"),
        None,
        "and the record says the showing of the press before it"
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

// A bid lets something go out in the person's name, and the portal
// is proved by less than a surface's own program is. So the word
// `portal`, which the node keeps of a sprout and a steer the portal
// asks, is kept of no bid: said by the very program the machine
// declares as saying where the person's keys go, from a terminal
// the person opened, it is refused as any surface no unit proves,
// and nothing is kept.
#[tokio::test]
async fn a_bid_the_proved_portal_asks_is_not_kept_as_a_surfaces() {
    let (skiff, dir, _dir) = proving(By::Person);
    portal_asks(&dir);
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "portal")).await);
    assert_eq!(
        why,
        format!(
            "no bidding is kept: the surface portal isn't proved: {}; a bidding is kept \
             only of a press at a surface this node proves",
            in_the_window()
        ),
        "the refusal says why no surface is proved, as of any other asker"
    );
}

// The word `command` is proved by less of a sprout alone. A bid
// that says it is the person's say only where the declared program
// says it, as any surface's word, so from a terminal's unit nothing
// is kept.
#[tokio::test]
async fn a_bid_that_says_the_command_asks_is_proved_as_any_surface_and_so_refused() {
    let (skiff, dir, _dir) = proving(By::Person);
    let found = "app.slice/app-kitty-2830.scope";
    grouped(
        &dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{found}"),
    );
    let why = refused(&skiff, asked(&skiff, bid(TIDE, "post", "command")).await);
    assert_eq!(
        why,
        format!(
            "no bidding is kept: the surface command isn't proved: its asker runs in the unit \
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
        showing: None,
    }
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
    let (surface, end) = ("answered by `of_a_surface`", "answered by `of_a_link`");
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
