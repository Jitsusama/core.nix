//! What the machine a session would land on keeps of the passes it
//! laid ahead, and which of them it takes away once the next ask is
//! answered: skiff is the landing, tern the machine that asks, and
//! a `pi-carry` the test writes stands in for the harness's. The
//! book is read and written as the file skiff keeps beside its
//! record of carries. A taking away runs after its ask is answered,
//! so a case waits for what it comes to in the book; where it must
//! come to nothing for one session, a session after it in the book
//! is taken away, and the case waits for that.

use super::super::makers::MAKER;
use super::lay_ahead_asked::{
    DROPS, LAYS_THREE, asked_to_lay, given_for_harbour, given_in, of_harbour, skiff_landing,
};
use super::*;

/// As long as a case waits for what a taking away comes to.
const PATIENCE: Duration = Duration::from_secs(30);

/// A time before any a session that ended here says it last said
/// anything (`ended_on_the_machine`).
const BEFORE_IT_ENDED: &str = "2026-11-14T09:00:00Z";

/// What a pass that laid whole answers.
fn laid_three() -> Value {
    json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}})
}

/// What a landing dropped answers.
pub(super) fn dropped() -> Value {
    json!({"LaidAhead": {"dropped": true}})
}

/// A stand-in that drops a landing as `drops` says and lays pass 3
/// whole of any other ask.
fn lays_and(drops: &str) -> String {
    format!("case \"$*\" in *--dropped) {drops}; exit $?;; esac\n{LAYS_THREE}")
}

/// Where skiff, all it keeps in `dir`, keeps the passes it laid
/// ahead.
fn book(dir: &Path) -> PathBuf {
    dir.join("laid-ahead-work.json")
}

/// What skiff's book in `dir` keeps, none where it was never
/// written.
fn kept(dir: &Path) -> Vec<Value> {
    let Ok(kept) = fs::read(book(dir)) else {
        return Vec::new();
    };
    serde_json::from_slice(&kept).expect("the book is a list")
}

/// The sessions skiff's book in `dir` keeps passes of, in its order.
pub(super) fn sessions_kept(dir: &Path) -> Vec<String> {
    let session = |one: &Value| one["session"].as_str().expect("a session").to_owned();
    kept(dir).iter().map(session).collect()
}

/// What skiff's book in `dir` keeps of `session`'s passes, null
/// where it keeps none.
fn kept_of(dir: &Path, session: &str) -> Value {
    let its = |one: &Value| one["session"] == json!(session);
    kept(dir).into_iter().find(its).unwrap_or(Value::Null)
}

/// Has skiff's book in `dir` keep `passes`.
pub(super) fn keeps(dir: &Path, passes: &[Value]) {
    fs::write(book(dir), json!(passes).to_string()).expect("the book is written");
}

/// HARBOR's passes of `session` from tern, as the book keeps them:
/// first laid at `first`, last named at `named`, 7000 bytes as laid.
pub(super) fn passes_of(session: &str, first: &str, named: &str) -> Value {
    json!({
        "quest": HARBOUR, "session": session, "from": MAKER, "fence": "fence",
        "at": first, "since": named, "bytes": 7000,
    })
}

/// A time `hours` before now, as the book writes one.
pub(super) fn hours_ago(hours: i64) -> String {
    (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours)).to_string()
}

/// A time well over a day ago, and after each time a session that
/// ended here says it last said anything (`ended_on_the_machine`).
pub(super) fn long_ago() -> String {
    hours_ago(48)
}

/// What the stand-in is given to drop the landing of `session` on
/// HARBOR's hypha.
fn given_to_drop(session: &str) -> String {
    format!(
        "fence DIR/scratch/{HARBOUR}/tmp: ahead {HARBOUR} --session {session} --from tern \
         --dropped"
    )
}

/// Waits until `holds`, which the taking away that runs after an ask
/// is answered brings about, as long as a case waits; `what` says
/// what was waited for.
pub(super) async fn until(dir: &Path, what: &str, holds: impl Fn() -> bool) {
    let waiting = async {
        while !holds() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, waiting).await.is_ok(),
        "{what}: the book keeps {:?}, its pi-carry was given {:?}, and the log says {:?}",
        sessions_kept(dir),
        given_in(dir),
        crate::lines::said()
    );
}

// A pass laid ahead stands on the landing as a second copy of a
// scratch until something asks it dropped, which a session that
// ended where it ran, or whose machine was lost, never does. The
// node that laid it keeps it in a book of its own, and once it has
// answered the next ask on the machine, whoever's, takes away each
// other session's passes that no ask has named for a day: by the
// word the machine that sent them would have dropped them by, in
// their fence. Its log says the hypha, the bytes and why.
#[tokio::test]
async fn a_pass_no_ask_named_for_a_day_is_taken_away_as_the_next_ask_is_honoured() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let long_ago = long_ago();
    keeps(dir.path(), &[passes_of("s-gull", &long_ago, &long_ago)]);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the pass asked is laid"
    );
    let gone = || sessions_kept(dir.path()) == ["s-harbour"];
    until(dir.path(), "the book keeps the pass laid now alone", gone).await;
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", ""), given_to_drop("s-gull")],
        "the pass asked is laid, then the landing nobody followed is dropped"
    );
    assert_eq!(
        crate::lines::said_holding("took away"),
        [format!(
            "skiff took away the pass ahead of s-gull that tern sent, of hypha {HARBOUR}, \
             7000 bytes as laid: that session didn't arrive here, and no ask named the \
             pass since {long_ago}, over a day"
        )],
        "the log says the hypha, the bytes and why"
    );
}

// No asker waits on another session's pass being taken away: a drop
// may run for minutes, and a lay is in a carry's road. The ask is
// answered while the drop it set going runs, here one that ends
// only when the case lets it. One taking away runs at a time on a
// node: an ask honoured while it runs begins no other, and the one
// that runs goes on to the next pass when its drop ends.
#[tokio::test]
async fn an_ask_is_answered_while_a_pass_nobody_followed_is_taken_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (gate, folder) = (dir.path().join("let-go"), dir.path().display());
    // It stops waiting where the case's folder is gone, so a case
    // that fails leaves no process behind.
    let waits = format!(
        "case \"$*\" in *s-gull*) while [ ! -e {} ] && [ -d {folder} ]; do sleep 0.05; done;; \
         esac; {DROPS}",
        gate.display()
    );
    let machine = skiff_landing(dir.path(), &lays_and(&waits));
    let long_ago = long_ago();
    let unfollowed = ["s-gull", "s-heron"].map(|session| passes_of(session, &long_ago, &long_ago));
    keeps(dir.path(), &unfollowed);
    let asked = tokio::time::timeout(PATIENCE, asked_to_lay(&machine, of_harbour("fence")));
    assert_eq!(
        asked.await.expect("the ask waits on no drop"),
        Ok(laid_three()),
        "the pass asked is laid"
    );
    let begun = || given_in(dir.path()).contains(&given_to_drop("s-gull"));
    until(dir.path(), "the drop of the first pass begins", begun).await;
    let asked = tokio::time::timeout(PATIENCE, asked_to_lay(&machine, of_harbour("fence")));
    assert_eq!(
        asked
            .await
            .expect("nor does an ask that comes while it runs"),
        Ok(laid_three()),
        "a pass asked while a drop runs is laid"
    );
    assert_eq!(
        sessions_kept(dir.path()),
        ["s-gull", "s-heron", "s-harbour"],
        "both stand kept while the first one's drop runs"
    );
    fs::write(&gate, "").expect("the drop is let go");
    let gone = || sessions_kept(dir.path()) == ["s-harbour"];
    until(dir.path(), "both passes are taken away", gone).await;
    assert_eq!(
        given_in(dir.path()),
        [
            given_for_harbour("fence", ""),
            given_to_drop("s-gull"),
            given_for_harbour("fence", ""),
            given_to_drop("s-heron"),
        ],
        "the second ask began no taking of its own: the one in hand went on to the next"
    );
}

// What is never taken away: a pass an ask named within the day; the
// asking session's own, which this ask names; one whose hypha,
// session or machine no ask could have named, which this node never
// wrote down; and one a session arrived in, whether it stands here
// now or was present here since its first pass was laid and left,
// since what was laid is then that session's scratch. Those are
// forgotten, however lately an ask named them, and nothing runs for
// them. A session that was here only before its first pass was laid
// arrived in nothing, and its pass goes.
#[tokio::test]
async fn a_pass_named_within_the_day_or_that_a_session_arrived_in_is_never_taken_away() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    // Each last said something here after s-left's first pass was
    // laid, and before s-before's.
    ended_on_the_machine(&machine, &["s-left", "s-before"]);
    seen_on(&machine, "s-stands", "skiff");
    let long_ago = long_ago();
    keeps(
        dir.path(),
        &[
            passes_of("s-harbour", &long_ago, &long_ago),
            passes_of("s-named", &long_ago, &hours_ago(23)),
            passes_of("s-stands", &long_ago, &hours_ago(1)),
            passes_of("s-left", BEFORE_IT_ENDED, &long_ago),
            passes_of("-s-odd", &long_ago, &long_ago),
            passes_of("s-before", &long_ago, &long_ago),
        ],
    );
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the pass asked is laid"
    );
    // The last in the book, so each before it was read by then.
    let gone = || sessions_kept(dir.path()) == ["s-harbour", "s-named"];
    until(dir.path(), "the last pass in the book is taken away", gone).await;
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", ""), given_to_drop("s-before")],
        "only the pass no session arrived in and no ask named for a day is dropped"
    );
    let arrived = |session: &str| {
        format!(
            "skiff forgets the pass ahead of {session} that tern sent, of hypha \
             {HARBOUR}: that session arrived here, so what was laid is the session's and \
             is not taken away"
        )
    };
    assert_eq!(
        crate::lines::said_holding("skiff forgets"),
        [arrived("s-stands"), arrived("s-left")],
        "the two a session arrived in are forgotten, one named an hour ago among them"
    );
    let own = kept_of(dir.path(), "s-harbour");
    assert_ne!(own["since"], json!(long_ago), "the ask named its own anew");
    assert_eq!(
        own["at"],
        json!(long_ago),
        "and it was first laid when it was"
    );
}

// The book: a lay is written down before its word runs, with the
// machine that asked, the fence it ran in and when; the bytes each
// pass says it laid are added up; a landing dropped is forgotten;
// and a first pass whose word never ran, as for a hypha not shared
// with the asker, leaves nothing kept.
#[tokio::test]
async fn a_pass_laid_is_kept_in_the_nodes_book_until_its_landing_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let mut unshared = of_harbour("fence");
    unshared["quest"] = json!("QEST-20261115-OTHERS");
    let refused = asked_to_lay(&machine, unshared).await;
    assert!(refused.is_err(), "a hypha not shared: {refused:?}");
    assert_eq!(
        kept(dir.path()),
        Vec::<Value>::new(),
        "nothing ran, nothing kept"
    );

    assert_eq!(
        asked_to_lay(&machine, of_harbour("strict")).await,
        Ok(laid_three()),
        "the first pass is laid"
    );
    let first = kept(dir.path());
    assert_eq!(first.len(), 1, "{first:?}");
    let named = |kept: &Value, word: &str| {
        let at = kept[word].as_str().expect("a time");
        at.parse::<jiff::Timestamp>().expect("it reads as a time")
    };
    assert_eq!(
        first[0],
        json!({
            "quest": HARBOUR, "session": "s-harbour", "from": MAKER, "fence": "strict",
            "at": first[0]["at"], "since": first[0]["at"], "bytes": 4096,
        }),
        "whose pass, who asked it, the fence it ran in and the bytes it said it laid"
    );
    assert!(
        jiff::Timestamp::now().duration_since(named(&first[0], "at"))
            < jiff::SignedDuration::from_mins(5),
        "first laid now"
    );

    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the second pass is laid"
    );
    let second = kept(dir.path());
    assert_eq!(second.len(), 1, "one session, one entry: {second:?}");
    assert_eq!(second[0]["bytes"], json!(8192), "the two passes' bytes");
    assert_eq!(second[0]["fence"], json!("fence"), "the fence last laid in");
    assert_eq!(
        second[0]["at"], first[0]["at"],
        "first laid when it first was"
    );
    assert!(
        named(&second[0], "since") >= named(&first[0], "since"),
        "named anew by the second ask: {second:?}"
    );

    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Ok(dropped()),
        "the landing is dropped as asked"
    );
    assert_eq!(
        kept(dir.path()),
        Vec::<Value>::new(),
        "a landing dropped is forgotten"
    );
}

// A session lands on a machine it left: its passes kept here are
// those of the arrival it made, which took them up as its scratch.
// A pass laid for it after it left begins them again, first laid
// now and with no byte of the old, so that the arrival before says
// nothing of whether this one is followed.
#[tokio::test]
async fn a_pass_laid_for_a_session_that_arrived_and_left_begins_its_passes_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    ended_on_the_machine(&machine, &["s-harbour"]);
    let before = passes_of("s-harbour", BEFORE_IT_ENDED, &long_ago());
    keeps(dir.path(), &[before]);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "a session that left has a pass laid ahead of it"
    );
    let now = kept_of(dir.path(), "s-harbour");
    assert_eq!(
        now["bytes"],
        json!(4096),
        "the bytes of the pass laid now alone"
    );
    assert_eq!(
        now["at"], now["since"],
        "first laid as this ask named it, not when the arrival's were: {now}"
    );
}

// A pass that couldn't be taken away stays kept, the log says why
// in its pi-carry's words, and it is tried again only by an ask a
// day on: the asks between run nothing for it.
#[tokio::test]
async fn a_pass_that_couldnt_be_taken_away_is_tried_again_only_a_day_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = "echo '{\"kind\":\"failed\",\"why\":\"Another process holds the folder.\"}'; \
                (exit 1)";
    let machine = skiff_landing(dir.path(), &lays_and(held));
    let long_ago = long_ago();
    keeps(dir.path(), &[passes_of("s-gull", &long_ago, &long_ago)]);
    let tried = |session: &'static str| {
        let dir = dir.path().to_owned();
        move || kept_of(&dir, session)["failed_at"].is_string()
    };
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the ask is honoured all the same"
    );
    until(dir.path(), "the drop is tried and fails", tried("s-gull")).await;
    assert_eq!(
        crate::lines::said_holding("couldn't take away"),
        [format!(
            "skiff couldn't take away the pass ahead of s-gull that tern sent, of hypha \
             {HARBOUR}, 7000 bytes as laid, which that session didn't arrive in and no ask \
             named since {long_ago}, over a day, so an ask a day on tries again: Another \
             process holds the folder."
        )],
        "the log says why in its pi-carry's words"
    );
    assert_eq!(
        sessions_kept(dir.path()),
        ["s-gull", "s-harbour"],
        "the pass that couldn't be taken away stays kept"
    );

    // One after it in the book, whose try says the first was read.
    let mut with_one_more = kept(dir.path());
    with_one_more.push(passes_of("s-heron", &long_ago, &long_ago));
    keeps(dir.path(), &with_one_more);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "an ask inside the day is honoured"
    );
    until(dir.path(), "the pass after it is tried", tried("s-heron")).await;
    assert_eq!(
        given_in(dir.path()),
        [
            given_for_harbour("fence", ""),
            given_to_drop("s-gull"),
            given_for_harbour("fence", ""),
            given_to_drop("s-heron"),
        ],
        "the second ask, inside the day, tried no drop of the first again"
    );

    let a_day_on = hours_ago(25);
    let mut tried_long_ago = kept(dir.path());
    tried_long_ago[0]["failed_at"] = json!(a_day_on);
    keeps(dir.path(), &tried_long_ago);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "an ask a day after the try is honoured"
    );
    let again = || {
        let at = &kept_of(dir.path(), "s-gull")["failed_at"];
        at.is_string() && *at != json!(a_day_on)
    };
    until(dir.path(), "the drop is tried again", again).await;
    let drops_of_the_first = given_in(dir.path())
        .iter()
        .filter(|given| **given == given_to_drop("s-gull"))
        .count();
    assert_eq!(
        drops_of_the_first, 2,
        "an ask a day after the try drops it again"
    );
}

// A landing whose sessions run as an account of their own has two
// accounts, and a drop the node ran as its own would answer whole
// and take nothing away: the scratch is the sessions' account's.
// So a pass is taken away as it was laid, through the launcher of
// the fence its session runs in, raised to the agent fence there
// whatever the book keeps. Where the landing declares no launcher
// for it nothing runs, nothing is forgotten, and the log says so
// once: the asks inside the day say nothing more of it.
#[tokio::test]
async fn a_pass_is_taken_away_as_the_account_its_session_runs_as_or_not_at_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let long_ago = long_ago();
    let mut bare = passes_of("s-gull", &long_ago, &long_ago);
    bare["fence"] = json!("none");
    keeps(dir.path(), &[bare]);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the pass asked is laid"
    );
    let gone = || sessions_kept(dir.path()) == ["s-harbour"];
    until(dir.path(), "the pass kept as bare is taken away", gone).await;
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", ""), given_to_drop("s-gull")],
        "the drop ran in the agent fence, never bare as the node's own account"
    );

    declares_launcher(&dir.path().join("node.sock"), None);
    let tried = |session: &'static str| {
        let dir = dir.path().to_owned();
        move || kept_of(&dir, session)["failed_at"].is_string()
    };
    keeps(dir.path(), &[passes_of("s-heron", &long_ago, &long_ago)]);
    let refused = asked_to_lay(&machine, of_harbour("fence")).await;
    assert!(
        refused.is_err(),
        "no launcher lays the asker's own pass either: {refused:?}"
    );
    until(dir.path(), "the drop is tried", tried("s-heron")).await;
    // One after it in the book, whose try says the first was read.
    let mut with_one_more = kept(dir.path());
    with_one_more.push(passes_of("s-rook", &long_ago, &long_ago));
    keeps(dir.path(), &with_one_more);
    let refused = asked_to_lay(&machine, of_harbour("fence")).await;
    assert!(refused.is_err(), "nor at the second ask: {refused:?}");
    until(dir.path(), "the pass after it is tried", tried("s-rook")).await;
    let said = crate::lines::said_holding("couldn't take away");
    assert_eq!(
        said.len(),
        2,
        "once of each, by the first ask that read it: {said:?}"
    );
    assert!(
        said[0].starts_with(&format!(
            "skiff couldn't take away the pass ahead of s-heron that tern sent, of hypha \
             {HARBOUR}, 7000 bytes as laid, which that session didn't arrive in and no ask \
             named since {long_ago}, over a day, so an ask a day on tries again: skiff \
             lays no pass ahead, having no way to run its pi-carry in that session's fence"
        )),
        "{said:?}"
    );
    assert!(said[1].contains("s-rook"), "{said:?}");
    assert_eq!(given(dir.path()).len(), 2, "and its pi-carry ran no more");
    assert_eq!(
        sessions_kept(dir.path()),
        ["s-heron", "s-rook"],
        "nothing is forgotten of a pass it couldn't run the drop of"
    );
}

// One taking away runs a word for four sessions' passes at the
// most, so one ask sets no more going: the rest go as the asks
// after it are honoured. The fifth isn't in hand when the fourth is
// gone: a drop asked of it then runs at once and joins nothing.
#[tokio::test]
async fn one_ask_takes_away_four_sessions_passes_at_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let long_ago = long_ago();
    let sessions = ["s-1", "s-2", "s-3", "s-4", "s-5", "s-6"];
    let all = sessions.map(|session| passes_of(session, &long_ago, &long_ago));
    keeps(dir.path(), &all);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the pass asked is laid"
    );
    let four_gone = || sessions_kept(dir.path()) == ["s-5", "s-6", "s-harbour"];
    until(dir.path(), "the first four are taken away", four_gone).await;
    assert_eq!(given(dir.path()).len(), 5, "the lay and four drops");

    let mut drops_the_fifth = of_harbour("fence");
    drops_the_fifth["session"] = json!("s-5");
    drops_the_fifth["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops_the_fifth).await,
        Ok(dropped()),
        "the fifth is dropped as its machine asks"
    );
    assert_eq!(
        crate::lines::said_holding("while a run for that session is in hand"),
        Vec::<String>::new(),
        "which joined no drop of this node's own"
    );
    let all_gone = || sessions_kept(dir.path()) == ["s-harbour"];
    until(dir.path(), "the sixth goes by the ask after", all_gone).await;
    assert_eq!(
        given(dir.path()).len(),
        7,
        "the fifth's drop as asked, and the sixth's"
    );
}

// The node says a session arrived by what it keeps of one that was
// here, which it keeps thirty days. A pass first laid longer ago is
// one it can say nothing of, so it is left as it stands and the log
// says so, a day apart at the most: only a drop the machine that
// sent it asks takes it away. And where the record of carries can't
// be read, which says whether a session was carried on from here,
// a pass is left the same way and read again a day on.
#[tokio::test]
async fn a_pass_the_node_cant_say_no_session_arrived_in_is_left_as_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let (long_ago, old) = (long_ago(), hours_ago(31 * 24));
    keeps(
        dir.path(),
        &[
            passes_of("s-old", &old, &long_ago),
            passes_of("s-gull", &long_ago, &long_ago),
        ],
    );
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "the pass asked is laid"
    );
    // The last in the book, so the one before it was read by then.
    let gone = || sessions_kept(dir.path()) == ["s-old", "s-harbour"];
    until(dir.path(), "the pass after it is taken away", gone).await;
    assert_eq!(
        given_in(dir.path()),
        [given_for_harbour("fence", ""), given_to_drop("s-gull")],
        "no drop ran for the pass laid over thirty days ago"
    );
    assert_eq!(
        crate::lines::said_holding("as it stands"),
        [format!(
            "skiff leaves the pass ahead of s-old that tern sent, of hypha {HARBOUR} as it \
             stands, 7000 bytes as laid: it was first laid {old}, longer ago than skiff \
             keeps word of a session that was here, so whether that session arrived can't \
             be told; only a drop tern's node asks takes it away"
        )],
        "the log says why it is left"
    );
    assert!(
        kept_of(dir.path(), "s-old")["failed_at"].is_string(),
        "and when, so it is said again only a day on"
    );

    fs::create_dir(dir.path().join("carries.jsonl")).expect("the record is put out of reach");
    keeps(dir.path(), &[passes_of("s-heron", &long_ago, &long_ago)]);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Ok(laid_three()),
        "a pass is laid with no record of carries to read"
    );
    let read = || kept_of(dir.path(), "s-heron")["failed_at"].is_string();
    until(dir.path(), "the pass is read and left", read).await;
    let said = crate::lines::said_holding("its record of carries couldn't be read");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(&format!(
            "skiff leaves the pass ahead of s-heron that tern sent, of hypha {HARBOUR} as \
             it stands, 7000 bytes as laid: its record of carries couldn't be read, so \
             whether that session arrived isn't known, and an ask a day on reads again: "
        )),
        "{said:?}"
    );
    assert_eq!(
        given(dir.path()).len(),
        3,
        "no drop ran for a pass a session may have arrived in"
    );
}

// A pass is laid only where the node can write it down first, since
// one it kept no word of would never be taken away: a book that
// holds its most refuses a first pass until one is followed or
// dropped, and one that can't be read refuses every lay. Neither
// refuses a drop, which only takes away, nor does a full book a
// pass of a session it keeps already.
#[tokio::test]
async fn a_pass_the_book_cant_take_is_not_laid() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_landing(dir.path(), &lays_and(DROPS));
    let now = hours_ago(0);
    let full: Vec<Value> = (0..512)
        .map(|n| passes_of(&format!("s-{n}"), &now, &now))
        .collect();
    keeps(dir.path(), &full);
    assert_eq!(
        asked_to_lay(&machine, of_harbour("fence")).await,
        Err(
            "skiff keeps the passes laid ahead of 512 sessions and lays no more until one \
             is followed or dropped; drop a pass ahead no carry will follow, or send this \
             one to another machine"
                .to_owned()
        ),
        "a full book lays no first pass"
    );
    assert_eq!(given(dir.path()), Vec::<String>::new(), "nothing ran");
    let mut kept_already = of_harbour("fence");
    kept_already["session"] = json!("s-7");
    assert_eq!(
        asked_to_lay(&machine, kept_already).await,
        Ok(laid_three()),
        "a pass of a session it keeps is laid by a full book"
    );
    let mut drops = of_harbour("fence");
    drops["drop"] = json!(true);
    assert_eq!(
        asked_to_lay(&machine, drops.clone()).await,
        Ok(dropped()),
        "a drop is honoured by a full book"
    );
    assert_eq!(
        kept(dir.path()).len(),
        512,
        "and the book keeps what it kept"
    );

    fs::write(book(dir.path()), "no book").expect("the book is spoilt");
    let why = asked_to_lay(&machine, of_harbour("fence"))
        .await
        .expect_err("a pass that can't be written down isn't laid");
    assert!(
        why.starts_with(
            "skiff lays no pass ahead, since it couldn't write down that it laid one and \
             so could never take it away; ask for it again, or carry the session with no \
             pass: "
        ),
        "{why}"
    );
    assert_eq!(given(dir.path()).len(), 2, "its pi-carry ran no more");
    assert_eq!(
        asked_to_lay(&machine, drops).await,
        Ok(dropped()),
        "a drop is honoured with no book to read"
    );
}
