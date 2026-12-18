//! A hold on another machine that two sessions claim. This node's
//! book names one starter of a start, and can't say which of two
//! sessions in its hold that cell started, so it is ended for no
//! starter from here, as a hold held here is: the cell the book names
//! is refused in words that say so, a cell it doesn't name hears no
//! more than it did, nothing is asked of the machine that holds it,
//! and the log says who asked and which sessions claim it, since only
//! the person ends it then.

use super::*;

/// The hold tern holds in these tests.
const HELD: &str = "7e7e7e7e";

/// What ASKER1, whom the book names, is refused of [`HELD`] while two
/// sessions claim it.
const SHARED: &str = "7e7e7e7e is held on tern, and more than one session there claims it, so \
                      this node's book can't say which of them ASKER1 started: only the person \
                      ends it from here";

/// What OTHER1, whom the book names of nothing, is refused of
/// [`HELD`], whoever claims it.
const NOT_ITS: &str = "7e7e7e7e is held on tern, and this node's book doesn't name OTHER1 its \
                       starter: tell its session to end its own, or end the hypha, whose end \
                       ends its holds; the person ends it too";

/// What a hold one session claims is answered, sent to tern, which no
/// link reaches in these tests.
const SENT: &str = "7e7e7e7e wasn't asked to end on tern: no link reaches tern now";

/// Keeps `session` in `store` as one tern says it holds as [`HELD`].
fn claims_it(store: &Memory, session: &str, address: &str) {
    let says = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "state": "listening", "heldAs": HELD,
                      "at": jiff::Timestamp::now().to_string()});
    store
        .put_presence(session, "tern", &says)
        .expect("tern's session is kept");
}

/// Stands `session` on skiff as `address`, its pi the process `pid`.
fn stands_here(store: &Memory, socket: &Path, session: &str, address: &str, pid: i32) {
    store.start_here(
        session,
        json!({"session": session, "addresses": [address], "groups": [],
               "busy": false, "state": "listening", "fence": "strict",
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": pid, "startTicks": started_at(pid)}}),
        true,
    );
    asks_below(socket, pid);
    holds_log(socket, pid, session);
}

/// What skiff's node at `socket` answers the session whose pi is
/// `pid`, asking it to end [`HELD`].
async fn ends_it(socket: &Path, pid: i32) -> Reply {
    asks_below(socket, pid);
    let held = HELD.to_owned();
    ask(
        socket.to_owned(),
        Request::End(crate::wire::EndAsked { held, tree: None }),
    )
    .await
}

/// Skiff's node, whose book says ASKER1 started [`HELD`] on tern,
/// with ASKER1 standing on skiff below [`P7001`] and OTHER1, whom
/// the book names of nothing, below [`P7002`].
struct Skiff {
    store: Memory,
    socket: PathBuf,
    stop: tokio::sync::oneshot::Sender<()>,
    node: tokio::task::JoinHandle<io::Result<()>>,
    _dir: tempfile::TempDir,
}

impl Skiff {
    fn stood() -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        declares_runs(&socket, true);
        let at = jiff::Timestamp::now().as_millisecond();
        let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "ASKER1",
                          "machine": "tern", "held": HELD});
        fs::write(socket.with_file_name("starts.jsonl"), format!("{line}\n")).expect("a book");
        let store = Memory::default();
        store
            .put_machine(&fenced("tern", &["remote"]))
            .expect("what tern said is kept");
        let (stop, node) = node(&store, "skiff", Vec::<Piped>::new(), None, &socket);
        stands_here(&store, &socket, "s-other", "OTHER1", P7002);
        stands_here(&store, &socket, "s-asker", "ASKER1", P7001);
        Self {
            store,
            socket,
            stop,
            node,
            _dir: dir,
        }
    }

    /// Stands `session` in [`HELD`] on tern, once the node lists it.
    async fn claimed_by(&self, session: &'static str, address: &str) {
        claims_it(&self.store, session, address);
        listed(self.socket.clone(), session).await;
    }

    async fn stops(self) {
        drop(self.stop);
        let stopped = self.node.await.expect("the node runs to its end");
        assert!(stopped.is_ok(), "the node stops cleanly: {stopped:?}");
    }
}

// G2E0EI's finding (30cc017b, 9 December 2026): a start held here
// that two sessions claim is ended for no starter, since the book
// can't say which of them it started, and the same start gone to
// another machine was sent there to end for the cell the book names,
// read without that.
#[tokio::test]
async fn a_hold_elsewhere_two_sessions_claim_is_sent_to_end_for_no_starter() {
    let skiff = Skiff::stood();

    // One session in it alone: the book's starter is its starter, and
    // its end goes to tern, which no link reaches here.
    skiff.claimed_by("s-lane", "LANE01").await;
    let alone = ends_it(&skiff.socket, P7001).await;
    assert_eq!(
        alone,
        Err(SENT.to_owned()),
        "a hold one session claims is sent to tern to end"
    );
    let sent = "asking tern to end 7e7e7e7e, for ASKER1, whose start it is";
    assert!(
        crate::lines::said().iter().any(|line| line.contains(sent)),
        "and for its starter, by the log"
    );

    // A second session claims it: the book can't say which of the two
    // ASKER1 started.
    skiff.claimed_by("s-twin", "TWIN01").await;
    let before = crate::lines::said().len();
    let shared = ends_it(&skiff.socket, P7001).await;
    assert_eq!(
        shared,
        Err(SHARED.to_owned()),
        "a hold two sessions claim is ended for no starter"
    );
    let since = crate::lines::said().split_off(before);
    assert!(
        !since.iter().any(|line| line.contains("asking tern to end")),
        "and nothing is asked of tern: {since:?}"
    );
    skiff.stops().await;
}

// KP0L6A (f67a8843, 9 December 2026) and our council 000037: a cell
// refused so has only the person left to end that hold, and the node
// told the person nothing of it: its socket said the refusal to the
// cell and its log said no line. The log says who asked, of which
// hold and machine, how many sessions claim it and which, no more
// than four by name.
#[tokio::test]
async fn a_shared_holds_refused_end_is_said_in_the_log_with_who_claims_it() {
    let skiff = Skiff::stood();
    skiff.claimed_by("s-lane", "LANE01").await;
    skiff.claimed_by("s-twin", "TWIN01").await;
    assert_eq!(ends_it(&skiff.socket, P7001).await, Err(SHARED.to_owned()));
    let two = "ASKER1 asked to end 7e7e7e7e on tern, refused: 2 sessions claim it \
               (\"s-lane\", \"s-twin\"), so only the person ends it";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(two)),
        "the log says who asked and who claims it: {said:?}"
    );

    for (session, address) in [
        ("s-t3", "TWIN03"),
        ("s-t4", "TWIN04"),
        ("s-t5", "TWIN05"),
        ("s-t6", "TWIN06"),
    ] {
        skiff.claimed_by(session, address).await;
    }
    assert_eq!(ends_it(&skiff.socket, P7001).await, Err(SHARED.to_owned()));
    let six = "ASKER1 asked to end 7e7e7e7e on tern, refused: 6 sessions claim it \
               (\"s-lane\", \"s-t3\", \"s-t4\", \"s-t5\" and 2 more), so only the person ends it";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(six)),
        "no more than four are named: {said:?}"
    );
    skiff.stops().await;
}

// Our council 000037 (four reviewers): the words that say a hold is
// shared tell that it is a start in this node's book, so they are
// said to the cell the book names and to no other. A cell it doesn't
// name hears of a shared hold what it hears of any other's start.
#[tokio::test]
async fn a_shared_hold_elsewhere_is_said_so_to_no_cell_but_its_starter() {
    let skiff = Skiff::stood();
    skiff.claimed_by("s-lane", "LANE01").await;
    skiff.claimed_by("s-twin", "TWIN01").await;
    let before = crate::lines::said().len();
    assert_eq!(
        ends_it(&skiff.socket, P7002).await,
        Err(NOT_ITS.to_owned()),
        "a cell the book doesn't name hears nothing of who claims it"
    );
    let since = crate::lines::said().split_off(before);
    assert!(
        !since.iter().any(|line| line.contains("sessions claim it")),
        "nor does the log say it as a shared hold's refusal: {since:?}"
    );
    assert!(
        !since.iter().any(|line| line.contains("asking tern to end")),
        "and nothing is asked of tern: {since:?}"
    );
    skiff.stops().await;
}

// Words that send such a cell to the hold's starter send it to one
// who is refused too while more than one session claims the hold,
// so these send it to none, and are the same of every hold the
// book names another's: of one a single session claims they
// are letter for letter what they are of a shared one, so a cell
// that isn't its starter can't tell the two apart.
#[tokio::test]
async fn a_cell_the_book_doesnt_name_hears_the_same_of_a_hold_one_session_claims() {
    let skiff = Skiff::stood();
    skiff.claimed_by("s-lane", "LANE01").await;
    assert_eq!(
        ends_it(&skiff.socket, P7002).await,
        Err(NOT_ITS.to_owned()),
        "a hold one session claims is refused in the words a shared one is"
    );
    skiff.stops().await;
}

// A cell the book doesn't name was refused with no line in the log,
// where the refusal of a hold held here and that of a shared one each
// say one: the log says who asked, of which hold and machine, and
// that the book doesn't name it.
#[tokio::test]
async fn a_cell_the_book_doesnt_name_is_said_refused_in_the_log() {
    let skiff = Skiff::stood();
    skiff.claimed_by("s-lane", "LANE01").await;
    assert_eq!(ends_it(&skiff.socket, P7002).await, Err(NOT_ITS.to_owned()));
    let refused = "OTHER1 asked to end 7e7e7e7e on tern, refused: not its starter by this \
                   node's book";
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(refused)),
        "the log says who asked and why it was refused: {said:?}"
    );
    skiff.stops().await;
}

// No session shows the hold, so it is said by the book alone. The
// cell is sent to no starter there either: one it is never told,
// that may have ended, is no way it can take. Nor is it sent to the
// hold's session, since none shows for it to tell.
#[tokio::test]
async fn a_cell_the_book_doesnt_name_is_sent_to_no_starter_of_a_hold_no_session_shows() {
    let skiff = Skiff::stood();
    assert_eq!(
        ends_it(&skiff.socket, P7002).await,
        Err(
            "This node's book says 7e7e7e7e was started on tern, and doesn't name OTHER1 its \
             starter: end the hypha, whose end ends its holds; the person ends it too"
                .to_owned()
        ),
        "of a hold the book alone says, the words end on the person as of any"
    );
    skiff.stops().await;
}

// Our council 000037: what claims a hold is read at each ask, so a
// hold that was shared ends for its starter again once one session
// claims it.
#[tokio::test]
async fn a_hold_elsewhere_ends_for_its_starter_once_one_session_claims_it_again() {
    let skiff = Skiff::stood();
    skiff.claimed_by("s-lane", "LANE01").await;
    skiff.claimed_by("s-twin", "TWIN01").await;
    assert!(
        ends_it(&skiff.socket, P7001)
            .await
            .is_err_and(|why| why.contains("more than one session there claims it")),
        "shared, it is ended for no starter"
    );

    skiff
        .store
        .remove_presence("s-twin", "tern")
        .expect("the twin's presence goes");
    unlisted(skiff.socket.clone(), "s-twin").await;
    assert_eq!(
        ends_it(&skiff.socket, P7001).await,
        Err(SENT.to_owned()),
        "the end goes to tern for its starter once more"
    );
    skiff.stops().await;
}
