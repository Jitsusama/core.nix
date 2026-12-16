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
