//! The tests of an agents' machine's hand lent a machine beside it: a node
//! holding what the machine it borrows from handed it lends of that hand to
//! a machine a link proved a sibling, asked for it by that link's end and
//! by no other process, counts each such lend in its own day and again
//! under the sibling's name, and keeps half of its day for its own
//! sessions.

use super::apart::{call, hands, relay_answering, relay_at, said};
use super::*;

/// How the kernel tells of the asker in [`a_machine`], a link's end as an
/// agents' machine runs one: a child of the SSH daemon's, below its login's
/// own session.
const SSHDS_CHILD: &str = "Name:\tmycelium\nPPid:\t30\n";

/// How it tells of one a fence started: forked away from the pi that
/// fenced it, and still barred from gaining privileges.
const FENCED: &str = "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n";

/// Skiff's node, an agents' machine no person works on, which borrows from
/// osprey, which no link reaches, and holds what osprey handed it:
/// `requests` requests a day through the relay in `dir`, where its counts
/// and cuts are kept too. It judges its askers by a folder in `dir`, where
/// the process asking in these tests, this one, is as `asker` says, and
/// runs in a login's session scope, while the node's own group is its
/// account's service manager's unit for it.
fn a_machine(dir: &Path, asker: &str, requests: u64) -> Shared<Memory> {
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

/// What skiff's node answers a lend asked of it on its socket, a line
/// each, and the half that asked it, which lets the lend go once
/// dropped.
type Answering = (
    tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    tokio::net::unix::OwnedWriteHalf,
);

/// Asks skiff's node on its socket for `lend` for `sibling`, a machine
/// beside it, as the process [`a_machine`] tells of.
async fn asked_beside(shared: &Shared<Memory>, sibling: &str, lend: Lend) -> Answering {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(serve(nodes, shared.clone()));
    let (reading, mut writing) = ours.into_split();
    let asked = json!({"LendBeside": {"from": sibling, "lend": lend}});
    writing
        .write_all(format!("{asked}\n").as_bytes())
        .await
        .expect("the link's end asks it");
    (BufReader::new(reading).lines(), writing)
}

/// What skiff's node answers next of the lend `answering` asked.
async fn next_of(answering: &mut Answering) -> Value {
    let line = tokio::time::timeout(PATIENCE, answering.0.next_line())
        .await
        .expect("the node answers in time")
        .expect("the connection holds")
        .expect("a line");
    serde_json::from_str(&line).expect("a line of JSON")
}

/// What skiff's node first answers a model call asked of it on its
/// socket for `sibling`, a machine beside it, by the process [`a_machine`]
/// tells of.
async fn lent_beside(shared: &Shared<Memory>, sibling: &str) -> Value {
    let mut answering = asked_beside(shared, sibling, call()).await;
    next_of(&mut answering).await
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
// sessions what it was handed, so a room beside it that home never
// reached, and so handed nothing, borrowed of nobody. The end of the link
// that room dialled now asks the node for it, and the node lends it of
// its hand: an end as a room runs one, the SSH daemon's child in its
// login's session scope, while the node runs in its account's service
// manager's unit.
#[tokio::test]
async fn a_machines_node_lends_a_machine_beside_it_of_its_hand_when_a_links_end_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);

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
    // for it is given back under the machine's name and the borrower's.
    shared
        .handed
        .hand(hands(&dir.path().join("gone"), 4))
        .expect("a lend whose relay is gone is taken");
    let lent = lent_beside(&shared, "tern").await;
    let (status, why) = refusal_of(&lent).unwrap_or_else(|| panic!("a refusal, not {lent}"));
    assert_eq!(status, 503, "its relay can't be reached: {why}");
    assert!(
        why.starts_with("this machine's model relay isn't answering"),
        "said by skiff's own hand, which borrows it of nobody for tern: {why}"
    );
    assert_eq!(
        counted(dir.path()),
        json!({"skiff": 1, "tern": 1}),
        "given back under both names, so only the lend made is counted"
    );
}

// Only a link's end says which machine it speaks for: a session in an
// agents' machine could otherwise name any sibling and spend the hand under
// its name.
#[tokio::test]
async fn a_machines_node_lends_no_worker_machine_beside_it_for_an_asker_that_is_no_links_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), FENCED, 4);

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

// An agents' machine keeps half of its day for its own sessions: the
// machines beside it borrow until the hand's day, their lends and its own,
// is half made, and its own go on to the whole.
#[tokio::test]
async fn a_machine_beside_is_lent_until_half_the_hands_day_is_made_and_the_machines_own_go_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);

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
                "skiff lends {sibling}, a room beside it, no more for now: 2 of its 4 \
                 requests a day are made, and one more would pass the one part in 2 it \
                 lends the rooms beside it"
            ),
            "saying whose hand, how much of it is made and why the rest is kept"
        );
    }
    let logged = said("the log says so once a day for tern, however often");
    assert_eq!(
        logged.len(),
        1,
        "said in the log once a room a day: {logged:?}"
    );
    assert_eq!(
        said("the log says so once a day for wren, however often").len(),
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
// day has spent or holds reserved, its own lends' and every machine's.
#[tokio::test]
async fn a_machine_beside_is_lent_nothing_once_half_the_hands_dollars_are_spent_or_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);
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
            "skiff lends tern, a room beside it, no more for now: $5.00 of its $10.00 a day \
             is spent or held, and this request at its most would pass the one part in 2 it \
             lends the rooms beside it"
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
// as a machine beside it either, and the lend's own line names the borrower
// and whose hand it was.
#[tokio::test]
async fn a_machine_beside_cut_off_is_refused_and_one_lent_is_named_in_the_lends_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);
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

// Council 000037 (F1, F9, F18, F24): a cut looked at the room beside
// only before its ask went upstream, so `mycelium lend cut` of a room
// beside left a model's stream it was being answered running to its
// end, charged whole, where PROTOCOL.md says a cut ends each lend being
// answered within a second.
#[tokio::test]
async fn a_machine_beside_cut_off_while_its_answer_streams_has_it_ended_short() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);
    // A relay whose answer begins and never ends, as a model's stream.
    let slow = dir.path().join("slow");
    fs::create_dir_all(&slow).expect("the slow relay's folder is made");
    let begun = "HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n";
    relay_answering(&slow.join("relay.sock"), begun.to_owned());
    shared
        .handed
        .hand(hands(&slow, 4))
        .expect("a lend through the slow relay is taken");

    let mut answering = asked_beside(&shared, "tern", call()).await;
    let head = next_of(&mut answering).await;
    assert_eq!(head_of(&head), Some(200), "its answer begins: {head}");
    let body = next_of(&mut answering).await;
    assert!(body.get("Body").is_some(), "and streams: {body}");

    let cut = crate::lend::lender::Cut::Machine("tern".to_owned());
    crate::lend::lender::cut(&dir.path().join("own"), &cut).expect("tern is cut off");

    let ended = next_of(&mut answering).await;
    assert_eq!(
        refusal_of(&ended),
        Some((403, "tern is cut off from this machine's lend")),
        "the cut ends what tern was being answered: {ended}"
    );
}

// Council 000037 (F2, F14, F17): the half was weighed on what the day
// held before the lend, so a room beside was lent the only request of
// a day of one, two of a day of three, and a request whose most took
// the day's dollars past half. The room keeps its half whole: a lend
// that would pass it is refused.
#[tokio::test]
async fn a_machine_beside_is_lent_nothing_that_would_take_the_day_past_the_half_it_keeps() {
    let one = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(one.path(), SSHDS_CHILD, 1);
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(
        refusal_of(&lent),
        Some((
            429,
            "skiff lends tern, a room beside it, no more for now: 0 of its 1 requests a day \
             are made, and one more would pass the one part in 2 it lends the rooms beside it"
        )),
        "a day of one request is the room's own: {lent}"
    );

    let three = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(three.path(), SSHDS_CHILD, 3);
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(head_of(&lent), Some(200), "one of three is lent: {lent}");
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(
        refusal_of(&lent).map(|(status, _)| status),
        Some(429),
        "a second of three would leave the room less than half: {lent}"
    );
    assert_eq!(
        counted(three.path()),
        json!({"skiff": 1, "tern": 1}),
        "and the one refused is counted under no name"
    );

    // A tenth of a cent short of half the $10 a day it was handed, and
    // the call's most, $0.00111, would take it past.
    let dollars = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dollars.path(), SSHDS_CHILD, 4);
    let kept = dollars.path().join("own").join("handed");
    fs::create_dir_all(&kept).expect("the counts' folder is made");
    let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
    fs::write(
        kept.join(format!("spent-{day}.json")),
        json!({"skiff": 4_999_000}).to_string(),
    )
    .expect("what skiff spent today is written");
    let lent = lent_beside(&shared, "tern").await;
    assert_eq!(
        refusal_of(&lent),
        Some((
            429,
            "skiff lends tern, a room beside it, no more for now: $4.99 of its $10.00 a day \
             is spent or held, and this request at its most would pass the one part in 2 it \
             lends the rooms beside it"
        )),
        "what the request may cost is weighed with what is spent: {lent}"
    );
}

// Council 000037 (F4): a room holding nothing handed it, as one home
// never reached, answered a room beside it 503 in the words it tells
// its own sessions, "this machine holds no lend handed it now", which
// the borrower's agent reads as its own machine's.
#[tokio::test]
async fn a_machine_holding_nothing_handed_it_refuses_a_machine_beside_it_in_its_own_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);
    shared
        .handed
        .hand(crate::lend::Hands::taken_back())
        .expect("a take-back is taken");

    let lent = lent_beside(&shared, "tern").await;

    assert_eq!(
        refusal_of(&lent),
        Some((
            403,
            "skiff holds nothing handed it to lend now, so it lends tern, a room beside it, \
             nothing"
        )),
        "a no that stands, naming the room that says it: {lent}"
    );
    assert_eq!(counted(dir.path()), json!({}), "nothing is counted for it");
}

// Council 000037 (F6): a room beside is lent the room's model calls,
// as PROTOCOL.md says, yet nothing kept it from a forge's budget the
// hand held too, whose key it then pushed with.
#[tokio::test]
async fn a_machine_beside_is_lent_model_calls_alone_and_nothing_of_a_forges_budget() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_machine(dir.path(), SSHDS_CHILD, 4);
    let mut with_a_forge = hands(dir.path(), 4);
    with_a_forge.lend["vms"][0]["also"] = json!(["forge"]);
    with_a_forge.lend["budgets"]["forge"] = json!({
        "upstream": dir.path().join("relay.sock"), "host": "forge.example",
        "paths": ["/push"], "auth_header": "authorization", "kind": "forge",
    });
    shared
        .handed
        .hand(with_a_forge)
        .expect("a lend with a forge's budget is taken");
    let push = Lend {
        budget: Some("forge".to_owned()),
        path: "/push".to_owned(),
        ..call()
    };

    let mut answering = asked_beside(&shared, "tern", push).await;
    let lent = next_of(&mut answering).await;

    assert_eq!(
        refusal_of(&lent),
        Some((
            403,
            "skiff lends tern, a room beside it, its model calls alone, and forge is a \
             forge's budget"
        )),
        "a forge's key is the room's own: {lent}"
    );
    assert_eq!(counted(dir.path()), json!({}), "nothing is counted for it");
}

// A lend file's budgets are its workers': a lender reading one, asked
// for a machine beside its machine, lends it none. No end asks a lend
// file's lender this, so it is pinned by the node's word, whatever
// lender that node was given.
#[tokio::test]
async fn a_lend_files_lender_asked_for_a_worker_machine_beside_its_machine_lends_it_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = a_machine(dir.path(), SSHDS_CHILD, 4);
    let names_tern = json!({
        "vms": [{"prefix": "tern", "budget": "models", "requests_a_day": 3}],
        "budgets": {"models": {
            "upstream": dir.path().join("relay.sock"), "host": "models.example",
            "paths": ["/v1/messages"], "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer room-key\\n'"],
        }},
    });
    let file = dir.path().join("lends.json");
    fs::write(&file, names_tern.to_string()).expect("the lend file is written");
    shared.handed = Arc::new(crate::lend::lender::Lender::new(
        file,
        vec![0, 65534, rustix::process::getuid().as_raw()],
        dir.path().join("lend"),
        Some(dir.path().to_owned()),
    ));

    let lent = lent_beside(&shared, "tern").await;

    assert_eq!(
        refusal_of(&lent),
        Some((
            403,
            "skiff lends tern, a room beside it, only what it was handed, and this is its \
             lend file's"
        )),
        "refused as no hand, before anything is counted: {lent}"
    );
}
