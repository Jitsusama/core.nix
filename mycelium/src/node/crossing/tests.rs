use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::{Given, bind, demand, run};
use crate::awake::Awake;
use crate::client::Client;
use crate::flow::{Code, Flows};
use crate::group::{Group, Pattern};
use crate::guarded::Guards;
use crate::link::dial::Ssh;
use crate::link::discovery::Listed;
use crate::link::membership::Realm;
use crate::link::refused::Refusals;
use crate::made::Book;
use crate::record::{Intent, Message};
use crate::store::Store;
use crate::store::memory::Memory;
use crate::wire::{Answer, Draft, Event, Request, Response};

/// How long a test waits on a node before failing. Each wait ends the
/// moment what it waits for happens, so this only bounds a hang, as
/// long as the node's other tests give it for a machine under load.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);

/// A realm's node on skiff, its socket among every realm's.
struct Node {
    store: Memory,
    socket: PathBuf,
    log: PathBuf,
    _stop: tokio::sync::oneshot::Sender<()>,
}

/// A store whose sessions go by `heard`.
fn hearing(heard: &[&str]) -> Memory {
    let store = Memory::default();
    for address in heard {
        let presence = json!({
            "session": address.to_lowercase(),
            "addresses": [address],
            "at": "2026-11-03T21:00:00Z",
        });
        store.start_here(&address.to_lowercase(), presence, true);
    }
    store
}

/// Runs `realm`'s node in `dir`, with flows `to` and `from`, its
/// realm's sessions going by `heard`.
fn node(dir: &Path, realm: &str, to: &[&str], from: &[&str], heard: &[&str]) -> Node {
    let store = hearing(heard);
    let sockets = dir.join("mycelium");
    let socket = sockets.join(format!("{realm}.sock"));
    let log = dir.join(realm).join("crossings.jsonl");
    let realms = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
    let given = Given {
        entries: Vec::new(),
        glimpses: Vec::new(),
        sharing: None,
        rests: None,
        starter: None,
        fences_held: false,
        counts_busy: false,
        queue_record: None,
        stops: None,
        refusals: Refusals::default(),
        steers: dir.join(realm).join("steer"),
        waiting: "/nowhere/waiting".into(),
        awake: Awake::by(None),
        updater: "/nowhere".into(),
        serves: BTreeMap::new(),
        providers: Vec::new(),
        book: Book::at("/nowhere/made.jsonl".into()),
        demand: demand::Given::default(),
        flows: Flows {
            to: realms(to),
            from: realms(from),
            sockets,
            before: None,
            log: log.clone(),
        },
        parked: "/nowhere/parked".into(),
        held: "/nowhere/held".into(),
        mesh: "/nowhere/mesh".into(),
        state: "/nowhere/state".into(),
        holds: None,
        processes: crate::node::Processes::Folder("/nowhere/proc".into()),
        carries: "/nowhere/carries.jsonl".into(),
        runs: run::Given::default(),
        hosts: "/nowhere/hosts".into(),
        orchestrations: "/nowhere/orchestrations.json".into(),
        logs: "/nowhere/sessions".into(),
        words: crate::words::Book::at("/nowhere/said.jsonl".into()),
        declared: "/nowhere/declared.json".into(),
        guards: Guards::of(&[]),
        receptors: None,
        stimuli: None,
        senses: None,
        builders: crate::builders::Given::default(),
        placements: None,
        health: None,
        scratch: None,
        eases: None,
        eases_onto: None,
        here_mark: None,
        holds_kept: None,
        after_boot: crate::node::AfterBoot::Begins,
        settles: None,
        lends_from: None,
        feeds_to: None,
        lend: None,
        worker: None,
        gates: None,
        builds: crate::take::Given::here(Path::new("/nowhere"), "", std::sync::Arc::new(|| ())),
        secret_asks: Vec::new(),
        recalls: Vec::new(),
    };
    let membership = Realm {
        name: realm.to_owned(),
        machine: "skiff".to_owned(),
    };
    let bound = bind(&socket).expect("the socket binds");
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn({
        let store = store.clone();
        async move {
            // A dropped sender stops the node as surely as a sent stop.
            let stopped = async { stopped.await.unwrap_or_default() };
            run(
                store,
                membership,
                Listed::<Ssh>(Vec::new()),
                given,
                bound,
                stopped,
            )
            .await
        }
    });
    Node {
        store,
        socket,
        log,
        _stop: stop,
    }
}

fn peer(address: &str) -> Group {
    Group::new(format!("peer.{}", address.to_lowercase())).expect("a valid group")
}

fn draft(intent: Intent, to: Vec<Group>, realm: Option<&str>) -> Draft {
    Draft {
        from: "Q9METH".to_owned(),
        groups: to,
        intent: Some(intent),
        text: "the finding vanished".to_owned(),
        re: None,
        realm: realm.map(str::to_owned),
        proposes: false,
    }
}

/// What the node at `socket` answers `request`.
async fn answer(socket: &Path, request: Request) -> Answer {
    let socket = socket.to_owned();
    let asked = tokio::task::spawn_blocking(move || {
        Client::connect(&socket)
            .expect("the client connects")
            .answer(&request)
            .expect("the node answers")
    });
    tokio::time::timeout(PATIENCE, asked)
        .await
        .expect("the node answers in time")
        .expect("the client asks")
}

/// The code of a refused answer.
fn refused(answer: Answer) -> Code {
    match answer {
        Answer::Refused(refusal) => refusal.code,
        other => panic!("it was refused: {other:?}"),
    }
}

/// Each line of the crossings log at `log`.
fn kept(log: &Path) -> Vec<Value> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

/// Watches the node at `socket`, once it is watching, until a message
/// to a peer reaches it, answering it.
async fn heard(socket: &Path) -> tokio::task::JoinHandle<Message> {
    let socket = socket.to_owned();
    let (watching, ready) = tokio::sync::oneshot::channel();
    let hearing = tokio::task::spawn_blocking(move || {
        let mut watch = Client::connect(&socket).expect("the watch connects");
        let peers = Pattern::new("peer.*").expect("a valid pattern");
        let answered = watch.ask(&Request::Watch(crate::wire::Watch::of(Some(peers), 0)));
        assert_eq!(answered.expect("the node answers"), Ok(Response::Watching));
        let _ = watching.send(());
        loop {
            match watch.next_event().expect("the watch reads") {
                Some(Event::Message { message }) => return *message,
                Some(_) => {}
                None => panic!("the node hung up before the message came"),
            }
        }
    });
    tokio::time::timeout(PATIENCE, ready)
        .await
        .expect("the node watches in time")
        .expect("the watch starts");
    hearing
}

#[tokio::test]
async fn a_flow_carries_text_one_way_and_keeps_its_id_and_origin() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let personal = node(dir.path(), "personal", &["work"], &[], &["Q9METH"]);
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);

    let flows = answer(&personal.socket, Request::Flows).await;
    assert_eq!(
        flows,
        Answer::Ok(Response::Flows {
            to: vec!["work".to_owned()]
        })
    );
    let none = answer(&work.socket, Request::Flows).await;
    assert_eq!(none, Answer::Ok(Response::Flows { to: Vec::new() }));

    let finding = draft(Intent::Finding, vec![peer("16V6F4")], Some("work"));
    let Answer::Ok(Response::Sent(sent)) =
        answer(&personal.socket, Request::Send(finding.into())).await
    else {
        panic!("the finding crosses");
    };
    assert_eq!(sent.from_realm.as_deref(), Some("personal"));
    let there = work
        .store
        .message(&sent.id)
        .expect("it is in the work realm's mesh");
    assert_eq!(there["fromRealm"], "personal");
    assert_eq!(there["from"], "Q9METH");
    assert_eq!(there["to"], json!(["@16V6F4"]));
    assert_eq!(there["intent"], "finding");
    assert!(
        personal.store.message_ids(0).is_empty(),
        "nothing of the crossing stays in the realm it left"
    );
    for log in [&personal.log, &work.log] {
        let lines = kept(log);
        assert_eq!(lines.len(), 1, "each end keeps the crossing once");
        assert_eq!(lines[0]["id"], sent.id.as_str());
        assert_eq!(lines[0]["taken"], true);
    }

    let back = draft(Intent::Fyi, vec![peer("Q9METH")], Some("personal"));
    let code = refused(answer(&work.socket, Request::Send(back.into())).await);
    assert_eq!(code, Code::NoFlow, "the reverse is refused where it starts");
    assert!(
        personal.store.message_ids(0).is_empty(),
        "nothing reaches back"
    );
    assert_eq!(kept(&work.log)[1]["refused"]["code"], "no_flow");
}

// A crossing carries only the fields the node reads, so a proposal
// would land as a plain answer and close the ask it meant to leave open.
#[tokio::test]
async fn a_proposal_stays_in_its_realm_and_its_refusal_is_kept_as_a_crossings() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let personal = node(dir.path(), "personal", &["work"], &[], &["Q9METH"]);
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);
    let proposal = Draft {
        re: Some("1793046604647-16V6F4-7-1".to_owned()),
        proposes: true,
        ..draft(Intent::Fyi, vec![peer("16V6F4")], Some("work"))
    };

    let code = refused(answer(&personal.socket, Request::Send(proposal.into())).await);

    assert_eq!(code, Code::NotText, "a proposal isn't plain text to cross");
    assert!(
        work.store.message_ids(0).is_empty(),
        "nothing crosses as a plain answer"
    );
    let lines = kept(&personal.log);
    assert_eq!(lines.len(), 1, "the refusal is kept where it starts");
    assert_eq!(lines[0]["refused"]["code"], "not_text");
}

#[tokio::test]
async fn a_realm_takes_only_what_its_own_flow_lets_in_and_someone_there_hears() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A work node whose own flow wrongly opens the reverse is still
    // refused by the personal realm, which takes nothing from work.
    let personal = node(dir.path(), "personal", &["work"], &[], &["Q9METH"]);
    let work = node(
        dir.path(),
        "work",
        &["personal"],
        &["personal"],
        &["16V6F4"],
    );

    let back = draft(Intent::Fyi, vec![peer("Q9METH")], Some("personal"));
    let code = refused(answer(&work.socket, Request::Send(back.into())).await);
    assert_eq!(code, Code::NoFlow, "the reverse is refused where it lands");
    assert!(
        personal.store.message_ids(0).is_empty(),
        "nothing reaches back"
    );
    assert_eq!(kept(&personal.log)[0]["refused"]["code"], "no_flow");

    let nobody = draft(Intent::Question, vec![peer("ZZZZZZ")], Some("work"));
    let code = refused(answer(&personal.socket, Request::Send(nobody.into())).await);
    assert_eq!(code, Code::Unheard, "no session there goes by it");
    assert!(
        work.store.message_ids(0).is_empty(),
        "an unheard message isn't kept"
    );
}

#[tokio::test]
async fn only_a_fyi_finding_or_question_to_peers_crosses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let personal = node(dir.path(), "personal", &["work"], &[], &["Q9METH"]);
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);
    let machine = Group::new("machine").expect("a valid group");
    let all = Group::new("all").expect("a valid group");
    let quest = Group::new("quest.wcjqsg").expect("a valid group");
    for refused_draft in [
        draft(Intent::Hold, vec![peer("16V6F4")], Some("work")),
        draft(Intent::Pivot, vec![peer("16V6F4")], Some("work")),
        draft(Intent::Fyi, vec![machine], Some("work")),
        draft(Intent::Fyi, vec![all], Some("work")),
        draft(Intent::Fyi, vec![peer("16V6F4"), quest], Some("work")),
    ] {
        let code = refused(answer(&personal.socket, Request::Send(refused_draft.into())).await);
        assert_eq!(code, Code::NotText);
    }

    // Handed straight to the work realm's node, as a faulty node might,
    // a hold is still refused there.
    let mut hold = Message {
        id: "1762200000000-Q9METH-1-00000001".to_owned(),
        at: "2026-11-03T21:00:00Z".to_owned(),
        from: "Q9METH".to_owned(),
        groups: vec![peer("16V6F4")],
        intent: Some(Intent::Hold),
        text: "hold".to_owned(),
        re: None,
        supersedes: None,
        from_realm: None,
        for_realm: None,
        ends_hold: false,
        pid: None,
        hosted: false,
        invite: None,
        rest: serde_json::Map::new(),
    };
    let crossing = crate::flow::Crossing {
        message: hold.clone(),
        from_realm: "personal".to_owned(),
    };
    assert_eq!(
        refused(answer(&work.socket, Request::Cross(crossing)).await),
        Code::NotText
    );
    assert!(
        work.store.message_ids(0).is_empty(),
        "nothing but text crosses"
    );

    hold.intent = Some(Intent::Question);
    hold.pid = Some(1);
    hold.hosted = true;
    hold.invite = Some("#harness".to_owned());
    hold.rest
        .insert("starts".to_owned(), json!("2026-11-03T21:15:00Z"));
    let crossing = crate::flow::Crossing {
        message: hold.clone(),
        from_realm: "personal".to_owned(),
    };
    let Answer::Ok(Response::Sent(first)) =
        answer(&work.socket, Request::Cross(crossing.clone())).await
    else {
        panic!("a question crosses");
    };
    let there = work.store.message(&first.id).expect("it is in the mesh");
    let taker = std::process::id();
    assert_eq!(
        (first.pid, there["pid"].as_u64()),
        (Some(taker), Some(u64::from(taker))),
        "said and written as the taking node's own"
    );
    assert!(
        !first.hosted && first.invite.is_none() && first.rest.is_empty(),
        "the sender's conversation, invite and unread fields stay behind: {first:?}"
    );
    assert!(
        there.get("hosted").is_none()
            && there.get("invite").is_none()
            && there.get("starts").is_none(),
        "none written: {there}"
    );
    let Answer::Ok(Response::Sent(again)) = answer(&work.socket, Request::Cross(crossing)).await
    else {
        panic!("a question crossed twice is answered as sent");
    };
    assert_eq!(first.id, again.id, "it keeps its id");
    assert_eq!(work.store.message_ids(0).len(), 1, "it isn't written twice");
}

#[tokio::test]
async fn a_receptors_signal_never_crosses_into_another_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);
    for from in ["github@kestrel", "GitHub@kestrel"] {
        let crossing = crate::flow::Crossing {
            message: Message {
                id: "1762200000000-Q9METH-1-00000002".to_owned(),
                at: "2026-11-03T21:00:00Z".to_owned(),
                from: from.to_owned(),
                groups: vec![peer("16V6F4")],
                intent: Some(Intent::Fyi),
                text: "github: 9 asked of you, up from 0; 9 today".to_owned(),
                re: None,
                supersedes: None,
                from_realm: None,
                for_realm: None,
                ends_hold: false,
                pid: None,
                hosted: false,
                invite: None,
                rest: serde_json::Map::new(),
            },
            from_realm: "personal".to_owned(),
        };
        let answered = answer(&work.socket, Request::Cross(crossing)).await;
        assert!(
            matches!(answered, Answer::Err(_)),
            "{from} crossed as a receptor: {answered:?}"
        );
    }
    assert!(
        work.store.message_ids(0).is_empty(),
        "a receptor's signal was kept in another realm"
    );
}

#[tokio::test]
async fn a_message_naming_no_other_realm_never_crosses() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let personal = node(
        dir.path(),
        "personal",
        &["work"],
        &[],
        &["Q9METH", "16V6F4"],
    );
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);
    for realm in [None, Some("personal")] {
        let here = draft(Intent::Fyi, vec![peer("16V6F4")], realm);
        let Answer::Ok(Response::Sent(sent)) =
            answer(&personal.socket, Request::Send(here.into())).await
        else {
            panic!("a message within its realm is sent");
        };
        assert!(
            personal.store.message(&sent.id).is_some(),
            "it is in its own realm"
        );
        assert_eq!(sent.from_realm, None);
    }
    assert!(work.store.message_ids(0).is_empty(), "nothing crossed");
    assert!(
        kept(&personal.log).is_empty(),
        "nothing was judged a crossing"
    );
}

#[tokio::test]
async fn a_message_a_link_carried_crosses_where_both_realms_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // osprey runs no work node, so what it sends waits for one.
    let osprey = tempfile::tempdir().expect("a temporary folder");
    let alone = node(osprey.path(), "personal", &["work"], &[], &["Q9METH"]);
    let finding = draft(Intent::Finding, vec![peer("16V6F4")], Some("work"));
    let Answer::Ok(Response::Sent(waiting)) =
        answer(&alone.socket, Request::Send(finding.into())).await
    else {
        panic!("a message for a realm no node here runs waits");
    };
    assert_eq!(waiting.for_realm.as_deref(), Some("work"));
    let body = alone
        .store
        .message(&waiting.id)
        .expect("it waits in its own realm");
    assert_eq!(body["forRealm"], "work");
    let listed = answer(
        &alone.socket,
        Request::Messages {
            groups: Pattern::everything(),
            limit: 10,
        },
    )
    .await;
    assert_eq!(
        listed,
        Answer::Ok(Response::Messages(Vec::new())),
        "no one here hears it"
    );

    // A link carries it to skiff, which runs both realms' nodes.
    let personal = node(dir.path(), "personal", &["work"], &[], &[]);
    let work = node(dir.path(), "work", &[], &["personal"], &["16V6F4"]);
    let hearing = heard(&work.socket).await;
    personal.store.send_here(&waiting.id, body);
    let crossed = tokio::time::timeout(PATIENCE, hearing)
        .await
        .expect("it crosses in time")
        .expect("the watch reads");
    assert_eq!(crossed.id, waiting.id, "it keeps its id");
    assert_eq!(crossed.from_realm.as_deref(), Some("personal"));
    assert_eq!(crossed.for_realm, None);

    // One the work realm refuses is told to its sender, in its own realm.
    let nobody = draft(Intent::Question, vec![peer("ZZZZZZ")], Some("work"));
    let Answer::Ok(Response::Sent(unheard)) =
        answer(&alone.socket, Request::Send(nobody.into())).await
    else {
        panic!("it waits");
    };
    let body = alone
        .store
        .message(&unheard.id)
        .expect("it waits in its own realm");
    let telling = heard(&personal.socket).await;
    personal.store.send_here(&unheard.id, body);
    let told = tokio::time::timeout(PATIENCE, telling)
        .await
        .expect("its sender is told in time")
        .expect("the watch reads");
    assert_eq!(told.from, "mycelium@skiff");
    assert_eq!(told.groups, vec![peer("Q9METH")]);
    assert_eq!(told.intent, Some(Intent::Finding));
    assert_eq!(told.re.as_deref(), Some(unheard.id.as_str()));
    assert!(work.store.message(&unheard.id).is_none(), "it didn't cross");
}
