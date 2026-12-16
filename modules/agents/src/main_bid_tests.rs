//! Cases of a pick that bids on a change (wants/bid.rs): what the
//! daemon's answers ask a stand-in node, in what order, and what they
//! say where the node keeps no bidding. Beside `main_pressed_tests.rs`,
//! which is near its length.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;

use super::*;

/// The change every choice here bids on.
const CHANGE: &str = "https://example.test/pull/7";

/// What the stand-in node says to an ask past the replies it was
/// given, so a case that asks too much fails by what it asserts and
/// never waits on an answer.
const PAST: &str = r#"{"Err":"asked past its replies"}"#;

/// A session asking whether a review is posted in his name, as the
/// daemon holds its record: Post It and Don't Post It each bid on the
/// change, Later bids nothing, and one more bids in words nothing
/// here reads. `unheard` is whether nothing hears the session now.
fn bidding_want(unheard: bool) -> Value {
    json!({"kind": wants::KIND, "address": "ABCDEF", "unheard": unheard,
        "answers": {"want": "which", "choices": [
            {"value": "post", "label": "Post It",
                "bid": {"change": CHANGE, "mode": "post"}},
            {"value": "no", "label": "Don't Post It",
                "bid": {"change": CHANGE, "mode": "decline"}},
            {"value": "later", "label": "Later"},
            {"value": "odd", "label": "Odd", "bid": false}]}})
}

/// The daemon's answers over one want, beside a stand-in node.
struct Bidding {
    answers: Answers,
    folder: PathBuf,
    /// What the answers tell the daemon's loop.
    heard: mpsc::Receiver<Heard>,
    /// The stand-in node, which gives every ask made of it once ended.
    node: thread::JoinHandle<Vec<Value>>,
}

impl Bidding {
    /// The daemon's answers over `want`, in a folder named for `name`,
    /// beside a node standing in until it is ended: it answers each
    /// ask the next of `replies`, hangs up on one given no words, and
    /// refuses any past them.
    fn over(name: &str, want: &Value, replies: &[&str]) -> Self {
        let folder = std::env::temp_dir().join(format!("agents-bid-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
        let at_node = folder.join("node.sock");
        let listening = UnixListener::bind(&at_node).expect("a node's socket");
        let replies: Vec<String> = replies.iter().map(|reply| (*reply).to_owned()).collect();
        let node = thread::spawn(move || {
            let mut asks = Vec::new();
            loop {
                let (stream, _) = listening.accept().expect("an ask of the node");
                let mut answering = stream.try_clone().expect("a stream to answer on");
                let mut line = String::new();
                let _ = BufReader::new(stream).read_line(&mut line);
                let ask = serde_json::from_str::<Value>(&line).unwrap_or(Value::Null);
                if ask == "end" {
                    return asks;
                }
                let reply = replies.get(asks.len()).map_or(PAST, String::as_str);
                if !reply.is_empty() {
                    let _ = writeln!(answering, "{reply}");
                }
                asks.push(ask);
            }
        });
        let wanted = Wants::default();
        let _ = wanted.hold([want].into_iter(), 0);
        let (told, heard) = mpsc::channel();
        let answers = own(
            told,
            Some(at_node),
            Routes::default(),
            (Landings::default(), wanted),
            folder.join("feedback"),
        );
        Self {
            answers,
            folder,
            heard,
            node,
        }
    }

    /// What his pick of the choice of `value` is answered, as pressed
    /// on `surface`, saying the bid its row showed him as the want
    /// here says it.
    fn picks(&self, value: &str, surface: Option<&'static str>) -> Value {
        let shown = match value {
            "post" => json!({"change": CHANGE, "mode": "post"}),
            "no" => json!({"change": CHANGE, "mode": "decline"}),
            _ => Value::Null,
        };
        self.picks_shown(value, &shown, surface)
    }

    /// [`Self::picks`] for a pick whose row showed him the bid `shown`.
    fn picks_shown(&self, value: &str, shown: &Value, surface: Option<&'static str>) -> Value {
        let pick = json!({"ask": "answer", "address": "ABCDEF", "want": "which",
            "value": value, "bid": shown, "keyed": true});
        (self.answers)(&pick, surface).unwrap_or(Value::Null)
    }

    /// Ends the stand-in node and takes its socket away: every ask
    /// that was made of it, in the order made.
    fn ended(self) -> (Vec<Value>, Self) {
        let at_node = self.folder.join("node.sock");
        let mut end = UnixStream::connect(&at_node).expect("the stand-in node, to end it");
        writeln!(end, "\"end\"").expect("the stand-in node told to end");
        let asks = self.node.join().expect("the node stood in");
        std::fs::remove_file(&at_node).expect("the node's socket taken away");
        let node = thread::spawn(Vec::new);
        (asks, Self { node, ..self })
    }
}

/// The code and the words an answer was refused in.
fn unsent(said: &Value) -> (String, String) {
    (
        said["error"]["code"].as_str().unwrap_or("").to_owned(),
        said["error"]["message"].as_str().unwrap_or("").to_owned(),
    )
}

/// How an answer not sent for its bid is refused, for `why`.
fn unbid(why: &str) -> (String, String) {
    ("unbid".to_owned(), format!("{why}, so no answer was sent"))
}

/// His pick of a choice that bids is the node's to keep before his
/// answer goes: the node is asked the bid first, the change as the
/// choice says it and the surface his key pressed it on, and only
/// then the steer that answers the session. A choice that bids
/// nothing asks the node the steer alone.
#[test]
fn a_pick_that_bids_is_kept_by_the_node_before_its_answer_goes() {
    let kept = json!({"Ok": {"Bidding": {"change": CHANGE, "person": "person",
        "mode": "decline", "by": "press", "surface": "launcher",
        "at": "2026-12-16T08:00:00Z"}}})
    .to_string();
    let laid = r#"{"Ok":{"Steered":{"machine":"skiff","surface":"launcher"}}}"#;
    let bidding = Bidding::over("kept", &bidding_want(false), &[&kept, laid, laid]);
    let declined = bidding.picks("no", Some("launcher"));
    let later = bidding.picks("later", Some("launcher"));
    let (asks, bidding) = bidding.ended();
    let _ = std::fs::remove_dir_all(&bidding.folder);
    assert_eq!(
        asks.first(),
        Some(
            &json!({"Bid": {"change": CHANGE, "mode": "decline", "by": "press",
            "surface": "launcher"}})
        ),
        "the node wasn't asked first to keep what the pick bids"
    );
    let steered: Vec<&Value> = asks
        .iter()
        .skip(1)
        .map(|ask| &ask["Steer"]["steer"]["value"])
        .collect();
    assert_eq!(
        steered,
        [&json!("no"), &json!("later")],
        "after the bid the node wasn't asked the two answers alone, a choice that bids \
         nothing by its steer alone: {asks:?}"
    );
    assert_eq!(
        (
            &declined["steered"]["machine"],
            &later["steered"]["machine"]
        ),
        (&json!("skiff"), &json!("skiff")),
        "an answer wasn't said steered: {declined} and {later}"
    );
}

/// Where the node doesn't say it keeps the bidding, no answer goes
/// and the refusal says why in the node's words: refused in a line,
/// refused by its judging, answered in a shape nothing reads, or
/// hung up on. One no key of his pressed, one whose bid can't be
/// read, and one that bids another change or mode than its row
/// showed him, or whose row showed none, never reach the node, nor
/// does one for a node that's gone.
#[test]
fn a_bid_the_node_doesnt_keep_sends_no_answer_and_says_why() {
    let replies = [
        r#"{"Err":"no bidding is kept: the surface launcher isn't proved"}"#,
        r#"{"Refused":{"code":"held","why":"biddings are held here"}}"#,
        r#"{"Ok":"Done"}"#,
        "",
    ];
    let bidding = Bidding::over("unkept", &bidding_want(false), &replies);
    let refused: Vec<(String, String)> = replies
        .iter()
        .map(|_| unsent(&bidding.picks("post", Some("launcher"))))
        .collect();
    let unpressed = unsent(&bidding.picks("post", None));
    let unread = unsent(&bidding.picks("odd", Some("launcher")));
    let moved: Vec<(String, String)> = [
        json!({"change": "https://example.test/pull/8", "mode": "post"}),
        json!({"change": CHANGE, "mode": "decline"}),
        Value::Null,
    ]
    .iter()
    .map(|shown| unsent(&bidding.picks_shown("post", shown, Some("launcher"))))
    .collect();
    let (asks, bidding) = bidding.ended();
    let gone = unsent(&bidding.picks("post", Some("launcher")));
    let _ = std::fs::remove_dir_all(&bidding.folder);
    let bid = json!({"Bid": {"change": CHANGE, "mode": "post", "by": "press",
        "surface": "launcher"}});
    assert_eq!(
        asks,
        vec![bid; replies.len()],
        "the node was asked other than the four bids: an answer went after a refusal, \
         or a bid nothing pressed or read, or one its row never showed, was asked"
    );
    assert_eq!(
        refused,
        vec![
            unbid("no bidding is kept: the surface launcher isn't proved"),
            unbid("biddings are held here"),
            unbid("the node's answer to what it bids couldn't be read"),
            unbid("the node didn't say whether it keeps what it bids"),
        ],
        "a bidding the node didn't keep wasn't refused in its words"
    );
    assert_eq!(
        unpressed,
        unbid("that answer bids on a change, which only a key of Joel's own bids"),
        "a bid no key of his pressed wasn't refused"
    );
    assert_eq!(
        unread,
        unbid("that answer bids on a change in words that can't be read here"),
        "a bid that can't be read wasn't refused"
    );
    assert_eq!(
        moved,
        vec![unbid("that answer bids on a change, and not as its row showed him"); 3],
        "a bid of another change or mode than its row showed, or of a row that showed \
         none, wasn't refused"
    );
    assert!(
        gone.0 == "unbid"
            && gone
                .1
                .starts_with("the node couldn't be reached to keep what it bids: ")
            && gone.1.ends_with(", so no answer was sent"),
        "a bid to a node that isn't there wasn't refused so: {gone:?}"
    );
}

/// The mark of a showing, as a node keeps one.
const MARK: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A session asking as [`bidding_want`]'s does, whose Post It names
/// the showing its row shows by [`MARK`], and whose Don't Post It
/// names none.
fn marked_want() -> Value {
    json!({"kind": wants::KIND, "address": "ABCDEF", "unheard": false,
        "answers": {"want": "which", "choices": [
            {"value": "post", "label": "Post It",
                "bid": {"change": CHANGE, "mode": "post", "showing": MARK}},
            {"value": "no", "label": "Don't Post It",
                "bid": {"change": CHANGE, "mode": "decline"}}]}})
}

/// A bid that names the showing its row shows is the node's to keep
/// with that showing, and his pick bids it only where his row showed
/// him the same one: a pick whose row showed another showing, or
/// none, or a showing where its choice names none, never reaches the
/// node. A session could else show him one review and, keeping the
/// change and the mode, have his key bid on another.
#[test]
fn a_pick_bids_the_showing_its_row_showed_and_no_other() {
    let kept = r#"{"Ok":{"Bidding":{"change":"https://example.test/pull/7","mode":"post"}}}"#;
    let laid = r#"{"Ok":{"Steered":{"machine":"skiff","surface":"launcher"}}}"#;
    let bidding = Bidding::over("showing", &marked_want(), &[kept, laid]);
    let shown = json!({"change": CHANGE, "mode": "post", "showing": MARK});
    let posted = bidding.picks_shown("post", &shown, Some("launcher"));
    let moved: Vec<(String, String)> = [
        json!({"change": CHANGE, "mode": "post", "showing": MARK.replace('0', "1")}),
        json!({"change": CHANGE, "mode": "post"}),
    ]
    .iter()
    .map(|shown| unsent(&bidding.picks_shown("post", shown, Some("launcher"))))
    .collect();
    let unnamed = json!({"change": CHANGE, "mode": "decline", "showing": MARK});
    let unnamed = unsent(&bidding.picks_shown("no", &unnamed, Some("launcher")));
    let (asks, bidding) = bidding.ended();
    let _ = std::fs::remove_dir_all(&bidding.folder);
    assert_eq!(
        asks.first(),
        Some(
            &json!({"Bid": {"change": CHANGE, "mode": "post", "by": "press",
            "surface": "launcher", "showing": MARK}})
        ),
        "the node wasn't asked to keep the bid with the showing its choice names"
    );
    assert_eq!(
        (asks.len(), &posted["steered"]["machine"]),
        (2, &json!("skiff")),
        "the node was asked other than the one bid and its answer, or the answer \
         wasn't said steered: {asks:?} and {posted}"
    );
    assert_eq!(
        moved,
        vec![unbid("that answer bids on a change, and not as its row showed him"); 2],
        "a pick whose row showed another showing than its choice names, or none, \
         wasn't refused"
    );
    assert_eq!(
        unnamed,
        unbid("that answer bids on a change, and not as its row showed him"),
        "a pick whose row showed a showing its choice names none of wasn't refused"
    );
}

/// His pick for a session nothing hears bids at the node all the
/// same, and is kept here only once the node keeps the bidding: one
/// the node refuses is kept nowhere.
#[test]
fn a_pick_that_bids_for_an_unheard_session_is_kept_only_once_the_node_keeps_it() {
    let replies = [
        r#"{"Err":"no bidding is kept: its file can't be written"}"#,
        r#"{"Ok":{"Bidding":{"change":"https://example.test/pull/7","mode":"post"}}}"#,
    ];
    let bidding = Bidding::over("unheard", &bidding_want(true), &replies);
    let kept_answers = |heard: &mpsc::Receiver<Heard>| {
        heard
            .try_iter()
            .filter(|said| matches!(said, Heard::KeptAnswer(..)))
            .count()
    };
    let refused = bidding.picks("post", Some("launcher"));
    let after_refusal = kept_answers(&bidding.heard);
    let kept = bidding.picks("post", Some("launcher"));
    let after_keeping = kept_answers(&bidding.heard);
    let (asks, bidding) = bidding.ended();
    let _ = std::fs::remove_dir_all(&bidding.folder);
    assert_eq!(
        (unsent(&refused).0.as_str(), after_refusal),
        ("unbid", 0),
        "an answer whose bid the node refused was kept: {refused}"
    );
    assert_eq!(
        (&kept, after_keeping),
        (&json!({"kept": "ABCDEF"}), 1),
        "an answer whose bid the node keeps wasn't kept for its session"
    );
    assert_eq!(
        asks.iter()
            .map(|ask| &ask["Bid"]["surface"])
            .collect::<Vec<_>>(),
        [&json!("launcher"), &json!("launcher")],
        "the node was asked other than the two bids: {asks:?}"
    );
}
