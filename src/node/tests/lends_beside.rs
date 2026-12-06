//! The tests of a room's hand lent a room beside it: a node holding
//! what the machine it borrows from handed it lends of that hand to a
//! room a link proved a sibling, asked for it by that link's end and by
//! no other process, counts each such lend in its own day and again
//! under the sibling's name, and keeps half of its day for its own
//! sessions.

use super::apart::{call, hands, relay_at, said};
use super::*;

/// How the kernel tells of the asker in [`a_room`], a link's end as a
/// room runs one: a child of the SSH daemon's, below its login's own
/// session.
const SSHDS_CHILD: &str = "Name:\tmycelium\nPPid:\t30\n";

/// How it tells of one a fence started: forked away from the pi that
/// fenced it, and still barred from gaining privileges.
const FENCED: &str = "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n";

/// Skiff's node, a room no person works on, which borrows from osprey,
/// which no link reaches, and holds what osprey handed it: `requests`
/// requests a day through the relay in `dir`, where its counts and
/// cuts are kept too. It judges its askers by a folder in `dir`, where
/// the process asking in these tests, this one, is as `asker` says, and
/// runs in a login's session scope, while the node's own group is its
/// account's service manager's unit for it.
fn a_room(dir: &Path, asker: &str, requests: u64) -> Shared<Memory> {
    let procs = dir.join("proc");
    let this = std::process::id();
    let processes = [
        ("30".to_owned(), "Name:\tsshd\nPPid:\t1\n", 300),
        (this.to_string(), asker, 7),
    ];
    for (pid, status, began) in processes {
        let process = procs.join(&pid);
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(process.join("status"), status).expect("its status is written");
        fs::write(
            process.join("cgroup"),
            "0::/user.slice/user-1000.slice/session-4.scope\n",
        )
        .expect("its group is written");
        // Its start, the twentieth field after its name.
        let stat = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {began} 0\n");
        fs::write(process.join("stat"), stat).expect("its stat is written");
    }
    let node = procs.join("self");
    fs::create_dir_all(&node).expect("the node's own folder is made");
    fs::write(
        node.join("cgroup"),
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/mycelium-node.service\n",
    )
    .expect("the node's own group is written");
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = Given {
        lends_from: Some("osprey".to_owned()),
        processes: Processes::Folder(procs).unattended(),
        ..bare("/nowhere/steer".into(), None)
    };
    let (mut shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    let own = dir.join("own");
    let handed =
        crate::lend::lender::Lender::handed_in(own.join("handed"), own, Some(dir.to_owned()))
            .lasting(Duration::ZERO);
    shared.handed = Arc::new(handed);
    relay_at(&dir.join("relay.sock"));
    shared
        .handed
        .hand(hands(dir, requests))
        .expect("the lend is taken");
    shared
}

/// What skiff's node first answers a model call asked of it on its
/// socket for `sibling`, a room beside it, by the process [`a_room`]
/// tells of.
async fn lent_beside(shared: &Shared<Memory>, sibling: &str) -> Value {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, shared.clone()));
    let (reading, mut writing) = ours.into_split();
    let asked = json!({"LendBeside": {"from": sibling, "lend": call()}});
    writing
        .write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("the link's end asks it");
    let mut lines = BufReader::new(reading).lines();
    let line = tokio::time::timeout(PATIENCE, lines.next_line())
        .await
        .expect("the node answers in time")
        .expect("the connection holds")
        .expect("a line");
    serde_json::from_str(&line).expect("a line of JSON")
}

/// The status of the head `lent` is, and nothing where it is no head.
fn head_of(lent: &Value) -> Option<u64> {
    lent["Head"]["status"].as_u64()
}

/// The status `lent` is refused with and why, and nothing where it is
/// no refusal.
fn refusal_of(lent: &Value) -> Option<(u64, &str)> {
    let refused = &lent["Refused"];
    Some((refused["status"].as_u64()?, refused["why"].as_str()?))
}

/// The requests each machine made today of what skiff was handed, as
/// the counts kept in `dir` say; none where it keeps no day's counts.
fn counted(dir: &Path) -> Value {
    kept_today(dir, "counts-")
}

/// What each machine spent or holds reserved today of what skiff was
/// handed, in millionths of a dollar, as kept in `dir`; none where it
/// keeps no day's spending.
fn spent(dir: &Path) -> Value {
    kept_today(dir, "spent-")
}

/// What the day's file in `dir` whose name begins `kind` holds by
/// machine; nothing where it keeps no such file.
fn kept_today(dir: &Path, kind: &str) -> Value {
    let kept = dir.join("own").join("handed");
    let file = fs::read_dir(&kept).ok().and_then(|entries| {
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with(kind))
            })
    });
    file.map_or_else(
        || json!({}),
        |file| {
            serde_json::from_slice(&fs::read(file).expect("the day's file read"))
                .expect("a day's file in JSON")
        },
    )
}

// KP0L6A's piece (212f234d, ruled 425f46f7): a room lent only its own
// sessions what it was handed, so a room beside it whose own hand ran
// out, with home out of reach, borrowed of nobody. The end of the link
// that room dialled now asks the node for it, and the node lends it of
// its hand: an end as a room runs one, the SSH daemon's child in its
// login's session scope, while the node runs in its account's service
// manager's unit.
#[tokio::test]
async fn a_rooms_node_lends_a_room_beside_it_of_its_hand_when_a_links_end_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_room(dir.path(), SSHDS_CHILD, 4);

    let lent = lent_beside(&shared, "tern").await;

    assert_eq!(
        head_of(&lent),
        Some(200),
        "lent of what osprey handed skiff, through its relay: {lent}"
    );
    assert_eq!(
        counted(dir.path()),
        json!({"skiff": 1, "tern": 1}),
        "counted in the hand's own day, and again under the borrower's name"
    );

    // A lend its relay never took spends nobody's day: what was counted
    // for it is given back under the room's name and the borrower's.
    shared
        .handed
        .hand(hands(&dir.path().join("gone"), 4))
        .expect("a lend whose relay is gone is taken");
    let lent = lent_beside(&shared, "tern").await;
    let (status, why) = refusal_of(&lent).unwrap_or_else(|| panic!("a refusal, not {lent}"));
    assert_eq!(status, 503, "its relay can't be reached: {why}");
    assert_eq!(
        counted(dir.path()),
        json!({"skiff": 1, "tern": 1}),
        "given back under both names, so only the lend made is counted"
    );
}

// Only a link's end says which room it speaks for: a session in a room
// could otherwise name any sibling and spend the hand under its name.
#[tokio::test]
async fn a_rooms_node_lends_no_room_beside_it_for_an_asker_that_is_no_links_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_room(dir.path(), FENCED, 4);

    let lent = lent_beside(&shared, "tern").await;

    let (status, why) = refusal_of(&lent).unwrap_or_else(|| panic!("a refusal, not {lent}"));
    assert_eq!(status, 403, "refused as one that may not ask it: {why}");
    assert!(
        why.contains("this asker isn't a link's end, since it is barred from gaining privileges"),
        "saying which bar held, as its log does: {why}"
    );
    let logged = said("asked for \"tern\" as a room beside it, is refused");
    assert_eq!(logged.len(), 1, "and its log says so once: {logged:?}");
    assert_eq!(counted(dir.path()), json!({}), "nothing is counted for it");
}

// A room keeps half of its day for its own sessions: the rooms beside
// it borrow until the hand's day, their lends and its own, is half
// made, and its own go on to the whole.
#[tokio::test]
async fn a_room_beside_is_lent_until_half_the_hands_day_is_made_and_the_rooms_own_go_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_room(dir.path(), SSHDS_CHILD, 4);

    for nth in 1..=2 {
        let lent = lent_beside(&shared, "tern").await;
        assert_eq!(head_of(&lent), Some(200), "tern's lend {nth} of 2: {lent}");
    }
    for sibling in ["tern", "tern", "wren"] {
        let lent = lent_beside(&shared, sibling).await;
        let (status, why) = refusal_of(&lent).unwrap_or_else(|| panic!("a refusal, not {lent}"));
        assert_eq!(status, 429, "past half the day, so it asks the next: {why}");
        assert_eq!(
            why,
            format!(
                "skiff lends {sibling}, a room beside it, nothing more today: 2 of its 4 \
                 requests are made, one in 2 or more, and keeps the rest of what it was \
                 handed for its own sessions"
            ),
            "saying whose hand, how much of it is made and why the rest is kept"
        );
    }
    let logged = said("each lend tern asks is refused until tomorrow");
    assert_eq!(
        logged.len(),
        1,
        "said in the log once a room a day: {logged:?}"
    );
    assert_eq!(
        said("each lend wren asks is refused until tomorrow").len(),
        1,
        "each room beside it once"
    );

    for nth in 3..=4 {
        let lent = handed_on(&shared, call()).await;
        assert!(
            matches!(&lent, Lent::Head { status: 200, .. }),
            "skiff's own session's lend, {nth} of the day's 4: {lent:?}"
        );
    }
    let fifth = handed_on(&shared, call()).await;
    assert!(
        matches!(&fifth, Lent::Refused { status: 429, why } if why.contains("its 4 requests")),
        "the day's whole count is its own sessions' bound: {fifth:?}"
    );
    assert_eq!(
        counted(dir.path()),
        json!({"skiff": 4, "tern": 2}),
        "a refusal counts nothing, under neither name"
    );
}

// The half holds of the hand's dollars as of its requests: what its
// day has spent or holds reserved, its own lends' and every room's.
#[tokio::test]
async fn a_room_beside_is_lent_nothing_once_half_the_hands_dollars_are_spent_or_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_room(dir.path(), SSHDS_CHILD, 4);
    let kept = dir.path().join("own").join("handed");
    fs::create_dir_all(&kept).expect("the counts' folder is made");
    let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
    let spent = |micros: u64| {
        fs::write(
            kept.join(format!("spent-{day}.json")),
            json!({"skiff": micros}).to_string(),
        )
        .expect("what skiff spent today is written");
    };

    // Half the $10 a day it was handed.
    spent(5_000_000);
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(
        refusal_of(&lent),
        Some((
            429,
            "skiff lends tern, a room beside it, nothing more today: $5.00 of its $10.00 is \
             spent or held, one part in 2 or more, and keeps the rest of what it was handed \
             for its own sessions"
        )),
        "at half, it is refused in the hand's dollars: {lent}"
    );

    // A cent short of it, and nothing was counted meanwhile.
    spent(4_990_000);
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(
        head_of(&lent),
        Some(200),
        "short of half, it is lent: {lent}"
    );
}

// A machine cut off from this one's lend borrows nothing of its hand
// as a room beside it either, and the lend's own line names the
// borrower and whose hand it was.
#[tokio::test]
async fn a_room_beside_cut_off_is_refused_and_one_lent_is_named_in_the_lends_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_room(dir.path(), SSHDS_CHILD, 4);
    // As `mycelium lend cut` writes it, beside the hand's own folder.
    let cut = crate::lend::lender::Cut::Machine("wren".to_owned());
    crate::lend::lender::cut(&dir.path().join("own"), &cut).expect("wren is cut off");

    let lent = lent_beside(&shared, "wren").await;
    assert_eq!(
        refusal_of(&lent),
        Some((403, "wren is cut off from this machine's lend")),
        "a cut names the room it cuts: {lent}"
    );

    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(head_of(&lent), Some(200), "another is lent: {lent}");
    let settling = async {
        loop {
            let lines = said("mycelium-lend: ");
            let lent =
                |line: &&String| line.contains("\"tern\"") && line.contains("\"status\":200");
            if let Some(line) = lines.iter().find(lent) {
                return line.clone();
            }
            tokio::task::yield_now().await;
        }
    };
    let line = tokio::time::timeout(PATIENCE, settling)
        .await
        .expect("the lend's line is said in time");
    let line: Value =
        serde_json::from_str(line.trim_start_matches("mycelium-lend: ")).expect("a line of JSON");
    assert_eq!(
        (&line["vm"], &line["hand_of"]),
        (&json!("tern"), &json!("skiff")),
        "the borrower by name, and the machine whose hand it borrowed of: {line}"
    );
    assert_eq!(
        counted(dir.path()),
        json!({"skiff": 1, "tern": 1}),
        "and the refused one is counted under no name"
    );
    assert_eq!(
        spent(dir.path()),
        json!({"skiff": 330, "tern": 330}),
        "settled to what it was charged, $0.00033, under both names"
    );
}
