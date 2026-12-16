//! A session whose presence says the person chose its realm as it
//! started, which no quest need show to be the realm's work: the
//! cases of the one judge of what leaves a machine, asked of such
//! a session by each road a node sends by.

use super::*;

/// What a session's presence says beside the rest where `starter`
/// chose its realm.
fn chosen_by(starter: &str) -> Value {
    json!({"realmChosenBy": starter})
}

/// A README that opens with a front matter and says no realm.
const SAYS_NONE: &str = "---\ntitle: A quest that says no realm\n---\n";

/// skiff's node, not running, its one session s-harbour saying
/// `also` in its presence, on HARBOR's quest, whose README is
/// `readme`, unless `also` says another or none; tern beside it,
/// which the node has heard nothing of this run, so it holds it as
/// none of the person's own.
async fn skiff_saying(socket: &Path, also: &Value, readme: &str) -> Shared<Memory> {
    harbours_readme(socket, readme);
    easing_skiff_with(socket, &["remote"], also, &harbour_quests()).await
}

/// What the judge answers of s-harbour on `shared`'s node by each
/// road a node sends by, in the order the day's record keeps them:
/// a line it typed, a run it asks for tern and its carry there.
fn sent_by_each_road(shared: &Shared<Memory>) -> (Option<bool>, bool, bool) {
    let agent = By::Agent(crate::declared::Kind::Strict);
    let (marked, _) = lines::read_from(shared, "HARBOR", &lines::typed());
    let ran = shared.run_may_leave((agent, None), Some("s-harbour"), "tern");
    let carried = shared.session_may_be_carried("HARBOR", "s-harbour", "tern");
    (marked, ran.is_ok(), carried.is_ok())
}

/// What the day's record keeps where each road was asked of
/// s-harbour once and answered `answer`.
fn each_road_kept(answer: &str) -> Vec<Value> {
    ["typed-line", "run", "carry"]
        .map(|road| json!([road, "s-harbour", answer]))
        .to_vec()
}

// A node lists every session that presents to it, and a session
// begun with no realm named presents to its machine's first, so
// the judge of what a node sends asked the session's quest to say
// the realm. Many a quest that is work never said it, and a
// session on no quest can say nothing, so work stayed that should
// have gone. A starter that is the person's own surface now says
// in the session's presence that it chose the realm (H06VBZ's
// `realmChosenBy`, KP0L6A 702634d7 and 5120df3a), and the judge
// takes that word where no quest says otherwise: on a quest whose
// README says no realm, with a front matter or with none, and on
// no quest at all, by a typed line, a run and a carry alike. The
// day's record says of each what it says of any that may leave.
#[tokio::test]
async fn a_session_whose_realm_the_person_chose_is_shown_work_where_no_quest_says_otherwise() {
    let launcher = chosen_by("launcher");
    let mut on_none = launcher.clone();
    on_none["quest"] = Value::Null;
    let rows = [
        (&launcher, UNSHOWN[0].0),
        (&launcher, SAYS_NONE),
        (&on_none, SAYS_NONE),
    ];
    for (also, readme) in rows {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let shared = skiff_saying(&socket, also, readme).await;
        let _stops = Stops(shared.stopped.clone());
        assert_eq!(
            sent_by_each_road(&shared),
            (Some(true), true, true),
            "a session that says {also} on a quest that says {readme:?} goes by each road"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            each_road_kept("may-leave"),
            "and the day's record keeps each as one that may leave"
        );
    }
}

// What the word doesn't do. A quest that says another realm, alone
// or beside the node's own, and one kept home hold a session back
// whoever chose its realm, as they hold any other. And only the
// person's own surface counts (KP0L6A 5120df3a): a cell's start, a
// session's own and a node's each take the realm of whatever asked
// them, which that asker may have come to by default. So their
// words, one out of shape and one that is no word are read as
// none, and the session is judged by its quest alone, as one that
// says nothing is.
#[tokio::test]
async fn a_realm_chosen_shows_no_session_its_quest_holds_back_and_only_the_persons_own_counts() {
    let launcher = chosen_by("launcher");
    let beside = "---\nrealm: work\nrealm: personal\n---\n";
    let mut rows = vec![
        (launcher.clone(), UNSHOWN[1].0, "not-shown"),
        (launcher.clone(), beside, "not-shown"),
        (launcher, UNSHOWN[2].0, "kept-home"),
        (
            json!({"realmChosenBy": ["launcher"]}),
            SAYS_NONE,
            "not-shown",
        ),
        (json!({"quest": null}), SAYS_NONE, "no-quest"),
    ];
    let others = [
        "sprout",
        "inoculate",
        "reopen",
        "carry",
        "regrow",
        "Launcher",
        "launcher ",
    ];
    for other in others {
        rows.push((chosen_by(other), SAYS_NONE, "not-shown"));
    }
    for (also, readme, answer) in rows {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let shared = skiff_saying(&socket, &also, readme).await;
        let _stops = Stops(shared.stopped.clone());
        assert_eq!(
            sent_by_each_road(&shared),
            (Some(false), false, false),
            "a session that says {also} on a quest that says {readme:?} stays by each road"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            each_road_kept(answer),
            "and the day's record says why, as of a session that says nothing"
        );
    }
}

// What can't be read is read as staying, of such a session too: a
// quest whose README is gone, and a node that keeps no store of
// quests to read one in.
#[tokio::test]
async fn a_realm_chosen_shows_no_session_whose_quest_cant_be_read() {
    for (keeps_no_store, answer) in [(false, "not-shown"), (true, "no-store")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut socket = dir.path().join("skiff").join("work.sock");
        if keeps_no_store {
            socket = storeless(socket);
        }
        let shared = skiff_saying(&socket, &chosen_by("launcher"), SAYS_NONE).await;
        let _stops = Stops(shared.stopped.clone());
        if !keeps_no_store {
            let beside = socket.parent().expect("the socket's folder");
            let quests = beside.with_extension("shown").join("quests");
            fs::remove_file(quests.join(QUESTS[2]).join("README.md")).expect("its README goes");
        }
        assert_eq!(
            sent_by_each_road(&shared),
            (Some(false), false, false),
            "where its record says {answer}, it stays by each road"
        );
        assert_eq!(
            judged_in(&socket.with_file_name("leaves")),
            each_road_kept(answer),
            "and the day's record says so"
        );
    }
}
