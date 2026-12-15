use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixListener;
use tokio::sync::{mpsc, oneshot};

use crate::lend::forge::BORROWER;
use crate::lend::{BACKLOG, Lend, Lent};

use super::answering::{answer, carry, lent};
use super::day::kept;
use super::drain::CUT;
use super::held::Finds;
use super::refusal::CUTS_UNREAD;
use super::spend::SPEND_WATCH;
use super::*;

mod asked_again;
mod draining;
mod families;
mod feeding;
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
mod kept;
#[cfg(target_os = "linux")]
mod moved_onto;
mod noting;
mod spending;

/// Longer than any of these waits should take, so a test fails rather
/// than hangs.
const PATIENCE: Duration = Duration::from_secs(10);

/// What the relay was asked, and how the test answers it.
struct Asked {
    /// The request's line and headers, as they came.
    head: String,
    /// Its body.
    body: Vec<u8>,
    /// Each piece the relay writes back, as the test says it; dropping
    /// it hangs the relay up.
    answer: mpsc::UnboundedSender<Vec<u8>>,
    /// Told once the lender hangs up on the relay.
    left: oneshot::Receiver<()>,
}

/// A model relay on a socket, telling its test each request it is asked.
struct Relay {
    asked: mpsc::Receiver<Asked>,
}

impl Relay {
    fn at(socket: &Path) -> Self {
        fs::create_dir_all(socket.parent().expect("a folder")).expect("the relay's folder");
        let listener = UnixListener::bind(socket).expect("the fake relay binds");
        let (tell, asked) = mpsc::channel(8);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let tell = tell.clone();
                tokio::spawn(async move {
                    let (reading, mut writing) = stream.into_split();
                    let mut reading = BufReader::new(reading);
                    let mut head = String::new();
                    loop {
                        let mut line = String::new();
                        reading.read_line(&mut line).await.expect("the lender asks");
                        head.push_str(&line);
                        if line == "\r\n" || line.is_empty() {
                            break;
                        }
                    }
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .map_or(0, |length| length.parse().expect("a length"));
                    let mut body = vec![0; length];
                    reading.read_exact(&mut body).await.expect("the body comes");
                    let (answer, mut answers) = mpsc::unbounded_channel::<Vec<u8>>();
                    let (gone, left) = oneshot::channel();
                    tell.send(Asked {
                        head,
                        body,
                        answer,
                        left,
                    })
                    .await
                    .expect("the test listens");
                    let mut leaving = Some(gone);
                    let mut rest = Vec::new();
                    loop {
                        tokio::select! {
                            piece = answers.recv() => {
                                let Some(piece) = piece else { return };
                                if writing.write_all(&piece).await.is_err() {
                                    return;
                                }
                            }
                            _ = reading.read_to_end(&mut rest), if leaving.is_some() => {
                                if let Some(gone) = leaving.take() {
                                    let _ = gone.send(());
                                }
                            }
                        }
                    }
                });
            }
        });
        Self { asked }
    }

    async fn asked(&mut self) -> Asked {
        tokio::time::timeout(PATIENCE, self.asked.recv())
            .await
            .expect("the lender asks in time")
            .expect("the fake relay runs")
    }

    /// Whether it was asked anything, once the lend it might have been
    /// carried for has answered.
    fn was_asked(&mut self) -> bool {
        self.asked.try_recv().is_ok()
    }
}

/// A lender over a lend file and relay in a folder of its own, lending
/// `agents-` machines 3 requests a day through `models`.
struct Lending {
    folder: tempfile::TempDir,
    lender: Arc<Lender>,
    relay: Relay,
}

impl Lending {
    fn new() -> Self {
        Self::with(&json!({
            "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 3}],
            "budgets": {"models": {
                "upstream": "relay/agents.sock",
                "host": "models.example",
                "paths": ["/v1/messages"],
                "auth_header": "authorization",
                "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
            }},
        }))
    }

    /// A lender over `lend`, each machine it names capped at $10 a day
    /// where it names no cap, each budget of models pricing `a-model` and
    /// spending spend-watch's `proxy` where it prices none, and
    /// spend-watch saying `proxy` is within its allowance.
    fn with(lend: &serde_json::Value) -> Self {
        let mut lend = lend.clone();
        for vm in lend["vms"].as_array_mut().into_iter().flatten() {
            if vm.get("usd_a_day").is_none() {
                vm["usd_a_day"] = json!(10.0);
            }
        }
        for budget in lend["budgets"]
            .as_object_mut()
            .into_iter()
            .flat_map(|all| all.values_mut())
        {
            let models = budget.get("kind").is_none_or(|kind| kind == "models");
            if models && budget.get("prices").is_none() {
                budget["prices"] = json!({"a-model": a_model()});
                budget["spend_watch"] = json!("proxy");
            }
        }
        let lending = Self::bare(&lend);
        lending.spend_watch_says(&json!([{
            "name": "proxy",
            "allowances": [{"label": "Week", "unit": "dollars", "state": "ok",
                            "allowance": 100.0, "spent": 1.0}],
        }]));
        lending
    }

    /// A lender over `lend` as it is, with no word from spend-watch.
    fn bare(lend: &serde_json::Value) -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let relay = Relay::at(&folder.path().join("relay/agents.sock"));
        let lender = Arc::new(Lender::new(
            file,
            vec![0, 65534, rustix::process::getuid().as_raw()],
            folder.path().join("state"),
            Some(folder.path().to_owned()),
        ));
        Self {
            folder,
            lender,
            relay,
        }
    }

    fn state(&self) -> PathBuf {
        self.folder.path().join("state")
    }

    /// Has spend-watch say `budgets` stand as they do, now.
    fn spend_watch_says(&self, budgets: &serde_json::Value) {
        self.spend_watch_said(jiff::Timestamp::now(), budgets);
    }

    /// Has spend-watch have said `budgets` stand as they do, `at`.
    fn spend_watch_said(&self, at: jiff::Timestamp, budgets: &serde_json::Value) {
        let file = self.folder.path().join(SPEND_WATCH);
        fs::create_dir_all(file.parent().expect("its folder")).expect("spend-watch's folder");
        let said = json!({"v": 1, "at": at.to_string(), "budgets": budgets});
        fs::write(file, said.to_string()).expect("spend-watch's word is written");
    }

    /// What `machine` has spent today, in millionths of a dollar.
    fn spent(&self, machine: &str) -> u64 {
        let day = jiff::Timestamp::now().strftime("%Y-%m-%d").to_string();
        kept(&self.state().join(format!("spent-{day}.json")))
            .expect("the day's spend reads")
            .get(machine)
            .copied()
            .unwrap_or_default()
    }
}

/// What `a-model` costs: $3 a million tokens asked, $15 a million
/// answered, at most 1000 answered.
fn a_model() -> serde_json::Value {
    json!({"input": 3.0, "output": 15.0, "most_output": 1000})
}

/// A model call's body, as pi sends it.
const ASKED: &[u8] = br#"{"model":"a-model","max_tokens":64,"messages":[]}"#;

/// A model call as pi's shim hands it on, with what pi sent of its own
/// credentials beside it.
fn lend(path: &str) -> Lend {
    Lend {
        budget: None,
        method: "POST".to_owned(),
        path: path.to_owned(),
        headers: vec![
            ("content-type".to_owned(), "application/json".to_owned()),
            ("authorization".to_owned(), "Bearer the-vms-own".to_owned()),
            ("x-api-key".to_owned(), "the-vms-key".to_owned()),
            ("host".to_owned(), "elsewhere.example".to_owned()),
        ],
        body: STANDARD.encode(ASKED),
    }
}

/// The next piece of a lend's answer.
async fn next(answers: &mut mpsc::Receiver<Lent>) -> Option<Lent> {
    tokio::time::timeout(PATIENCE, answers.recv())
        .await
        .expect("the lender answers in time")
}

/// The status a lend is refused with, before any head.
async fn refusal(answers: &mut mpsc::Receiver<Lent>) -> u16 {
    refusal_and_why(answers).await.0
}

/// The status a lend is refused with, before any head, and why, so a
/// test can tell refusals of one status apart.
async fn refusal_and_why(answers: &mut mpsc::Receiver<Lent>) -> (u16, String) {
    match next(answers).await {
        Some(Lent::Refused { status, why }) => (status, why),
        other => panic!("the lend is refused, not {other:?}"),
    }
}

/// Every piece of a lend's answer until it ends, its body's pieces
/// joined. It stops at the last piece, as the link does, since the lender
/// holds its answer open until the link lets it go.
async fn whole(answers: &mut mpsc::Receiver<Lent>) -> (Vec<Lent>, Vec<u8>) {
    let mut lent = Vec::new();
    let mut body = Vec::new();
    while let Some(piece) = next(answers).await {
        if let Lent::Body(piece) = &piece {
            body.extend(STANDARD.decode(piece).expect("base64"));
        }
        let ends = piece.ends();
        lent.push(piece);
        if ends {
            break;
        }
    }
    (lent, body)
}

#[tokio::test]
async fn a_lend_is_carried_with_this_machines_key_and_none_of_the_borrowers() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    let head = asked.head.to_ascii_lowercase();
    assert!(head.starts_with("post /v1/messages http/1.1\r\n"), "{head}");
    assert!(head.contains("\r\nhost: models.example\r\n"), "{head}");
    assert!(
        head.contains("\r\nauthorization: bearer lent-key\r\n"),
        "{head}"
    );
    assert!(
        head.contains("\r\ncontent-type: application/json\r\n"),
        "{head}"
    );
    assert!(head.contains("\r\naccept-encoding: identity\r\n"), "{head}");
    for kept in [
        "the-vms-own",
        "the-vms-key",
        "elsewhere.example",
        "x-api-key",
    ] {
        assert!(
            !head.contains(kept),
            "{kept} stays with the borrower: {head}"
        );
    }
    assert_eq!(asked.body, ASKED);
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n".to_vec())
        .expect("the relay answers");
    asked
        .answer
        .send(b"5\r\nhello\r\n".to_vec())
        .expect("a chunk");
    asked
        .answer
        .send(b"6\r\n world\r\n0\r\n\r\n".to_vec())
        .expect("the last");
    let (lent, body) = whole(&mut answers).await;
    assert!(
        matches!(&lent[0], Lent::Head { status: 200, headers }
            if headers.contains(&("content-type".to_owned(), "text/event-stream".to_owned()))),
        "{lent:?}"
    );
    assert_eq!(body, b"hello world");
    assert_eq!(lent.last(), Some(&Lent::Done), "{lent:?}");
    let said = format!("{lent:?}");
    assert!(!said.contains("lent-key"), "the key stays here: {said}");
}

#[tokio::test]
async fn a_forge_beside_its_models_is_told_which_machine_asked_by_its_link() {
    let mut lending = Lending::with(&json!({
        "vms": [{
            "prefix": "agents-", "budget": "models", "also": ["forge"],
            "requests_a_day": 3,
        }],
        "budgets": {
            "models": {
                "upstream": "relay/agents.sock", "host": "models.example",
                "paths": ["/v1/messages"], "auth_header": "authorization",
            },
            "forge": {
                "upstream": "relay/agents.sock", "host": "forge.example",
                "paths": ["/push"], "auth_header": "authorization", "kind": "forge",
            },
            "another": {
                "upstream": "relay/agents.sock", "host": "another.example",
                "paths": ["/push"], "auth_header": "authorization", "kind": "forge",
            },
        },
    }));
    let asking = |budget: Option<&str>, path: &str| {
        let mut asking = lend(path);
        asking.budget = budget.map(str::to_owned);
        // What the borrower says of itself is never handed on.
        asking
            .headers
            .push((BORROWER.to_owned(), "agents-someone-else".to_owned()));
        asking
    };
    let _forge = answer(&lending.lender, "agents-1", asking(Some("forge"), "/push"));
    let head = lending.relay.asked().await.head.to_ascii_lowercase();
    assert!(head.starts_with("post /push http/1.1\r\n"), "{head}");
    assert!(head.contains("\r\nhost: forge.example\r\n"), "{head}");
    assert!(
        head.contains(&format!("\r\n{BORROWER}: agents-1\r\n")),
        "the forge hears the machine its link names: {head}"
    );
    assert!(!head.contains("agents-someone-else"), "{head}");
    let _models = answer(&lending.lender, "agents-1", asking(None, "/v1/messages"));
    let head = lending.relay.asked().await.head.to_ascii_lowercase();
    assert!(head.contains("\r\nhost: models.example\r\n"), "{head}");
    assert!(
        !head.contains(BORROWER),
        "a model relay is told nothing of who asked: {head}"
    );
    let mut another = answer(
        &lending.lender,
        "agents-1",
        asking(Some("another"), "/push"),
    );
    assert_eq!(
        refusal(&mut another).await,
        403,
        "a budget neither its own nor beside it"
    );
    assert!(!lending.relay.was_asked());
}

#[tokio::test]
async fn an_answer_of_a_length_is_streamed_whole_as_it_comes() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(b"HTTP/1.1 400 Bad Request\r\ncontent-length: 11\r\n\r\nhello".to_vec())
        .expect("the relay answers");
    assert!(matches!(
        next(&mut answers).await,
        Some(Lent::Head { status: 400, .. })
    ));
    asked.answer.send(b" world".to_vec()).expect("the rest");
    let (lent, body) = whole(&mut answers).await;
    assert_eq!(body, b"hello world");
    assert_eq!(lent.last(), Some(&Lent::Done));
}

#[tokio::test]
async fn an_interim_head_is_passed_over_and_a_304_has_no_body() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(
            b"HTTP/1.1 103 Early Hints\r\nlink: </a>\r\n\r\n\
              HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nhi"
                .to_vec(),
        )
        .expect("the relay answers");
    let (lent, body) = whole(&mut answers).await;
    assert!(
        matches!(lent.first(), Some(Lent::Head { status: 200, .. })),
        "the final head is the answer's: {lent:?}"
    );
    assert_eq!(body, b"hi", "and the interim head is no part of its body");
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    // Held open, so only the head can end the answer.
    asked
        .answer
        .send(b"HTTP/1.1 304 Not Modified\r\ncontent-length: 5\r\n\r\n".to_vec())
        .expect("the relay answers");
    let (lent, body) = whole(&mut answers).await;
    assert_eq!(
        (lent.last(), body.len()),
        (Some(&Lent::Done), 0),
        "a 304 ends at its head, whatever its length says: {lent:?}"
    );
}

#[tokio::test]
async fn an_answer_the_relay_ends_short_is_refused_partway() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ncontent-length: 50\r\n\r\nhello".to_vec())
        .expect("the relay answers");
    drop(asked.answer);
    let (lent, _) = whole(&mut answers).await;
    assert!(
        matches!(lent.last(), Some(Lent::Refused { status: 502, .. })),
        "{lent:?}"
    );
}

#[tokio::test]
async fn a_machine_the_lend_names_none_for_or_two_for_is_refused() {
    let mut lending = Lending::with(&json!({
        "vms": [
            {"prefix": "agents-", "budget": "models", "requests_a_day": 3},
            {"prefix": "agents-b", "budget": "models", "requests_a_day": 3},
            {"prefix": "agents-b", "budget": "models", "requests_a_day": 3},
        ],
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
        }},
    }));
    // Its two longest say the same prefix, so neither is the one
    // meant, and the shorter beside them lends it nothing either: the
    // words name the prefix said twice, for whoever mends the file.
    let twice = "2 lends here say the prefix \"agents-b\", the longest that starts \
                 \"agents-b1\", so it is lent by none";
    assert_eq!(
        lending.lender.looks_at("agents-b1").hand(),
        Err(Unhanded::Unread(twice.to_owned())),
        "and the hand says the same of it, so what it was handed stands"
    );
    for (machine, why) in [
        ("tern", "this machine lends nothing to tern"),
        ("agents-b1", twice),
    ] {
        let mut answers = answer(&lending.lender, machine, lend("/v1/messages"));
        assert_eq!(
            refusal_and_why(&mut answers).await,
            (403, why.to_owned()),
            "{machine}"
        );
    }
    assert!(
        !lending.relay.was_asked(),
        "nothing refused reaches the relay"
    );
}

// A lend whose prefix is one machine's name stands beside the lend its
// provider's machines share, as one handed a budget the rest aren't:
// both start its name, and the machine was refused every lend for it.
#[tokio::test]
async fn of_the_lends_that_name_a_machine_the_longest_prefix_is_its_own() {
    let mut lending = Lending::with(&json!({
        "vms": [
            {"prefix": "agents-", "budget": "models", "requests_a_day": 0},
            {"prefix": "agents-b1", "budget": "models", "requests_a_day": 3,
             "hands": "models"},
            {"prefix": "", "budget": "models", "requests_a_day": 3},
        ],
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
        }},
    }));
    let mut answers = answer(&lending.lender, "agents-b2", lend("/v1/messages"));
    assert_eq!(
        refusal(&mut answers).await,
        429,
        "agents-b2 is lent by the longer lend that starts its name, which lends none a day, \
         never by the empty prefix beside it, which would lend it"
    );
    assert!(!lending.relay.was_asked(), "so it doesn't reach the relay");
    // An empty prefix starts every name, so it is the lend of each
    // machine no longer one names: a default, meant as one.
    let _answers = answer(&lending.lender, "tern", lend("/v1/messages"));
    lending.relay.asked().await;
    let _answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
    lending.relay.asked().await;
    assert_eq!(
        handed_a_budget(&lending.lender, "agents-b1"),
        Ok(true),
        "the machine the longer prefix starts is lent, and handed, by that lend"
    );
    assert_eq!(
        handed_a_budget(&lending.lender, "agents-b2"),
        Ok(false),
        "and one beside it by the lend they share, which hands nothing"
    );
    assert_eq!(
        lending.lender.looks_at("agents-b2").hand(),
        Ok(Hand::Nothing(Some(
            "its lend here names no budget to hand it, so agents-b2 borrows each here".to_owned()
        ))),
    );
}

/// A lend file whose machines are `vms`, lent through one budget that
/// runs a key command.
fn lending_to(vms: &serde_json::Value) -> Lending {
    Lending::with(&json!({
        "vms": vms,
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
        }},
    }))
}

// A prefix names a family: a lend written for agents-b1 by its prefix
// is agents-b10's too. A lend that says a `name` is for the machine
// named so alone, and is its own whatever prefix starts its name.
#[tokio::test]
async fn a_lend_naming_a_machine_whole_is_that_machines_alone() {
    let mut lending = lending_to(&json!([
        {"prefix": "agents-b1", "budget": "models", "requests_a_day": 0},
        {"name": "agents-b1", "budget": "models", "requests_a_day": 3, "hands": "models"},
        {"prefix": "agents-", "budget": "models", "requests_a_day": 0},
    ]));
    for machine in ["agents-b10", "agents-b1x", "agents-b"] {
        let mut answers = answer(&lending.lender, machine, lend("/v1/messages"));
        assert_eq!(
            refusal(&mut answers).await,
            429,
            "{machine} is lent by a prefix that starts its name, which lends none a day, \
             never by the lend that names another machine whole"
        );
        assert_eq!(
            lending.lender.looks_at(machine).hand(),
            Ok(Hand::Nothing(Some(format!(
                "its lend here names no budget to hand it, so {machine} borrows each here"
            )))),
            "nor is {machine} handed what the machine named whole is"
        );
    }
    assert!(!lending.relay.was_asked(), "so none reaches the relay");
    let _answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
    lending.relay.asked().await;
    assert_eq!(
        handed_a_budget(&lending.lender, "agents-b1"),
        Ok(true),
        "the machine named whole is lent and handed by the lend naming it, over the prefix \
         as long as its name that lends it none"
    );
    // What it is handed says its name as a prefix, as every hand does,
    // so a machine on an older build, which knows no `name`, takes it.
    let handing = budget_of(&lending.lender, "agents-b1").await;
    assert_eq!(
        handing.lend["vms"],
        json!([{"prefix": "agents-b1", "budget": "models", "requests_a_day": 3,
                "usd_a_day": 10.0}]),
        "the entry that names it, with that entry's day"
    );
}

// A link's word of its far end's name is all a lender has where no
// make of its own booked it, and any machine that link lets in may
// say any name. So the lend that names one machine whole is no such
// machine's, and no prefix stands in for it: the prefix's lend holds
// more here than the lend written for one.
#[tokio::test]
async fn a_name_only_said_is_lent_and_handed_nothing_by_the_lend_that_names_it_whole() {
    let mut lending = lending_to(&json!([
        {"name": "agents-b1", "budget": "models", "requests_a_day": 1, "hands": "models"},
        {"prefix": "agents-", "budget": "models", "requests_a_day": 3, "hands": "models"},
    ]));
    let why = "this machine lends nothing to agents-b1 by the lend that names it whole, as its \
               link only said that name: no make of this machine's booked it for the way its \
               link came by";
    let mut answers = answer_named(&lending.lender, ("agents-b1", false), lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut answers).await,
        (403, why.to_owned()),
        "a machine known by its link's word alone isn't lent by the lend naming it whole, nor \
         by the prefix that starts its name"
    );
    assert!(
        refuses_its_machine(403, why),
        "and its borrower knows the refusal for one of its machine, so asks no other to lend \
         past it"
    );
    let looked = lending.lender.looks_at_named("agents-b1", false);
    assert_eq!(
        looked.hand(),
        Ok(Hand::Nothing(Some(why.to_owned()))),
        "nor is it handed the budget's key, by either lend, so what it was handed is taken \
         back"
    );
    assert!(!lending.relay.was_asked(), "so nothing reaches the relay");
    let _answers = answer_named(&lending.lender, ("agents-b2", false), lend("/v1/messages"));
    lending.relay.asked().await;
    assert_eq!(
        lending.lender.looks_at_named("agents-b2", false).hand(),
        Ok(Hand::Budget),
        "a name only said that no lend names whole is lent and handed by its prefix, as ever"
    );
    let _answers = answer_named(&lending.lender, ("agents-b1", true), lend("/v1/messages"));
    lending.relay.asked().await;
    let handed = lending
        .lender
        .looks_at_named("agents-b1", true)
        .handing()
        .await;
    let Ok(Handed::Budget(hands)) = handed else {
        panic!("the machine named whole, its name booked, is handed its budget: {handed:?}");
    };
    assert_eq!(
        hands.lend["vms"][0]["requests_a_day"], 1,
        "by the lend that names it, with that lend's day, and not the prefix's"
    );
    let mut second = answer_named(&lending.lender, ("agents-b1", true), lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut second).await.0,
        429,
        "and it is lent by that lend too: its one request a day is made"
    );
}

#[tokio::test]
async fn a_machine_two_lends_name_whole_is_refused_and_a_lend_naming_none_isnt_taken() {
    let mut lending = lending_to(&json!([
        {"name": "agents-b1", "budget": "models", "requests_a_day": 3},
        {"name": "agents-b1", "budget": "models", "requests_a_day": 3, "hands": "models"},
        {"prefix": "agents-", "budget": "models", "requests_a_day": 3},
    ]));
    let twice = "2 lends here name \"agents-b1\" whole, so it is lent by none";
    let mut answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut answers).await,
        (403, twice.to_owned()),
        "two lends naming it whole can't say which is its own, and the prefix beside \
         them doesn't lend it in their place"
    );
    assert!(
        refuses_its_machine(403, twice),
        "which is a refusal of the machine, so it asks no other to lend past it"
    );
    assert_eq!(
        lending.lender.looks_at("agents-b1").hand(),
        Err(Unhanded::Unread(twice.to_owned())),
        "and the hand says the same"
    );
    assert!(
        !lending.relay.was_asked(),
        "nothing refused reaches the relay"
    );
    // A lend says a prefix or a name: one saying both, or neither, or
    // a name that is empty, or either as null, is no lend, so the file
    // isn't taken, and why says which entry and what it says wrong.
    let null = "says a prefix or a name that is null, where each is a string or left out";
    for (entry, wrong) in [
        (
            json!({"prefix": "agents-", "name": "agents-b1", "budget": "models",
                   "requests_a_day": 3}),
            "says a prefix and a name, where a lend says one of them",
        ),
        (
            json!({"budget": "models", "requests_a_day": 3}),
            "says neither a prefix nor a name, so it is for no machine",
        ),
        (
            json!({"name": "", "budget": "models", "requests_a_day": 3}),
            "says a name that is empty, where a name is a machine's whole name",
        ),
        (
            json!({"prefix": null, "name": "agents-b1", "budget": "models",
                   "requests_a_day": 3}),
            null,
        ),
        (
            json!({"prefix": "agents-", "name": null, "budget": "models", "requests_a_day": 3}),
            null,
        ),
        (
            json!({"name": null, "budget": "models", "requests_a_day": 3}),
            null,
        ),
    ] {
        let lending = lending_to(&json!([
            {"prefix": "agents-", "budget": "models", "requests_a_day": 3},
            entry.clone(),
        ]));
        let mut answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
        assert_eq!(
            refusal(&mut answers).await,
            503,
            "{entry}: the file isn't taken"
        );
        assert_eq!(
            lending.lender.looks_at("agents-b1").hand(),
            Err(Unhanded::Unread(format!(
                "it isn't a lend: of its vms, entry 2 counting from 1 {wrong}"
            ))),
            "{entry}: and the hand can't read it, so what was handed stands"
        );
    }
}

// The place of a fault is found by reading the text again, which
// stops at a key said twice, though a lend is read with the last of
// them: so a key said twice before the fault was once given as the
// fault's place. It is placed still, in words that say it is a key
// said twice, and the fault's own place waits until it is said once.
#[tokio::test]
async fn a_key_said_twice_before_a_fault_is_placed_in_the_faults_stead() {
    let lending = Lending::new();
    let file = lending.folder.path().join("lend.json");
    let unread = |text: &str| {
        fs::write(&file, text).expect("the lend is written");
        lending.lender.looks_at("agents-1").hand()
    };
    let placed = unread("{\"vms\": [{\"prefix\": \"b\", \"budget\": 3}], \"budgets\": {}}");
    assert_eq!(
        placed,
        Err(Unhanded::Unread(
            "it isn't a lend at line 1, column 36".to_owned()
        )),
        "a fault alone is said where it is"
    );
    assert_eq!(
        unread(
            "{\"vms\": [{\"prefix\": \"a\", \"prefix\": \"b\", \"budget\": 3}], \
             \"budgets\": {}}"
        ),
        Err(Unhanded::Unread(
            "it isn't a lend, and a key is said twice at line 1, column 33".to_owned()
        )),
        "a key said twice before it is no fault of the lend's, so the fault's place isn't \
         said, and the key's is"
    );
    assert_eq!(
        unread(
            "{\"vms\": [{\"prefix\": \"a\", \"pre\\u0066ix\": \"b\", \"budget\": 3}], \
             \"budgets\": {}}"
        ),
        Err(Unhanded::Unread(
            "it isn't a lend, and a key is said twice at line 1, column 38".to_owned()
        )),
        "a key spelt the second time with an escape is the same key, as the lend reads it"
    );
    // The place was where the reading stood once it had passed the
    // white space after the key: a column on where the colon stood
    // apart, and the start of the line below where it stood there.
    for apart in [" ", "\t ", "\n", "\r\n  "] {
        assert_eq!(
            unread(&format!(
                "{{\"vms\": [{{\"prefix\": \"a\", \"prefix\"{apart}: \"b\", \"budget\": 3}}], \
                 \"budgets\": {{}}}}"
            )),
            Err(Unhanded::Unread(
                "it isn't a lend, and a key is said twice at line 1, column 33".to_owned()
            )),
            "the key's own end is its place, whatever stands between it and its colon: \
             {apart:?}"
        );
    }
}

// Each place tested stood in a file whose every key was said once in
// the whole text, so a reading that took a key of a second entry for
// one said twice would have passed them all.
#[tokio::test]
async fn a_key_two_entries_each_say_once_is_not_one_said_twice() {
    let lending = Lending::new();
    let file = lending.folder.path().join("lend.json");
    fs::write(
        &file,
        "{\"vms\": [{\"prefix\": \"a-\", \"budget\": \"m\", \"requests_a_day\": 3}, \
         {\"prefix\": \"b-\", \"budget\": \"m\", \"requests_a_day\": \"3\"}], \
         \"budgets\": {\"m\": {\"paths\": []}, \"n\": {\"paths\": []}}}",
    )
    .expect("the lend is written");
    assert_eq!(
        lending.lender.looks_at("agents-1").hand(),
        Err(Unhanded::Unread(
            "it isn't a lend at line 1, column 116".to_owned()
        )),
        "the fault of the second entry is placed, though both say the same keys"
    );
}

// The fault's place was said only where the text's reading and the
// JSON's met faults that read alike. The JSON is read with its keys in
// order, budgets before vms, so a file with a fault in each lost its
// place; and two faults that read alike, the first under a key said
// again after it, were placed at the value the lend is never read with.
#[tokio::test]
async fn a_fault_is_placed_by_the_text_alone_where_it_says_no_key_twice() {
    let lending = Lending::new();
    let file = lending.folder.path().join("lend.json");
    let unread = |text: &str| {
        fs::write(&file, text).expect("the lend is written");
        lending.lender.looks_at("agents-1").hand()
    };
    let why = |why: &str| Err(Unhanded::Unread(why.to_owned()));
    let budget = "{\"upstream\": \"relay/agents.sock\", \"host\": \"models.example\", \
                  \"paths\": [\"/v1/messages\"], \"auth_header\": \"authorization\"}";
    assert_eq!(
        unread(
            "{\n  \"vms\": [\n    {\"prefix\": \"a-\", \"budget\": \"models\", \
             \"requests_a_day\": \"3\"}\n  ],\n  \"budgets\": {\"models\": {\"paths\": 3}}\n}"
        ),
        why("it isn't a lend at line 3, column 62"),
        "of a fault in an entry and one in a budget, the first in the text is placed, on \
         its own line, though the JSON is read budgets first"
    );
    assert_eq!(
        unread(
            "{\"vms\": [{\"prefix\": 3, \"prefix\": \"a\", \"budget\": 3, \
             \"requests_a_day\": 1}], \"budgets\": {}}"
        ),
        why("it isn't a lend, and a key is said twice at line 1, column 31"),
        "a key said twice whose first value reads as the fault does isn't given as the \
         fault's place"
    );
    assert_eq!(
        unread(&format!(
            "{{\"vms\": [], \"budgets\": {{\"models\": {{}}, \"models\": {budget}, \
             \"forge\": {{}}}}}}"
        )),
        why("it isn't a lend, and a key is said twice at line 1, column 46"),
        "nor is a budget said twice, the first of which the lend isn't read with"
    );
    assert_eq!(
        unread(&format!(
            "{{\"vms\": [], \"budgets\": {{\"models\": {budget}, \"forge\": {{\"kind\": 3}}}}}}"
        )),
        why("it isn't a lend at line 1, column 173"),
        "and a fault the text's reading words as no JSON is still one of a lend, placed"
    );
}

// A pin of which lend is said where more than one can't be held: the
// first, by its own place among them, whatever stands before it.
#[tokio::test]
async fn of_lends_that_cant_be_held_the_first_is_said_by_its_own_place() {
    let neither = json!({"budget": "models", "requests_a_day": 3});
    let good = json!({"prefix": "agents-", "budget": "models", "requests_a_day": 3});
    let other = json!({"prefix": "wren-", "budget": "models", "requests_a_day": 3});
    let both = json!({"prefix": "agents-", "name": "agents-b1", "budget": "models",
                      "requests_a_day": 3});
    let unread = |vms: serde_json::Value| lending_to(&vms).lender.looks_at("agents-b1").hand();
    assert_eq!(
        unread(json!([neither, good, both])),
        Err(Unhanded::Unread(
            "it isn't a lend: of its vms, entry 1 counting from 1 says neither a prefix nor a \
             name, so it is for no machine"
                .to_owned()
        )),
        "the first of two is said, not the last"
    );
    assert_eq!(
        unread(json!([good, other, both, neither])),
        Err(Unhanded::Unread(
            "it isn't a lend: of its vms, entry 3 counting from 1 says a prefix and a name, \
             where a lend says one of them"
                .to_owned()
        )),
        "by its place among them all, the lends held before it counted"
    );
}

// However many lends say one thing of a machine, each is counted.
#[tokio::test]
async fn three_lends_that_say_one_thing_of_a_machine_are_said_as_three() {
    let named = json!({"name": "agents-b1", "budget": "models", "requests_a_day": 3});
    let started = json!({"prefix": "agents-", "budget": "models", "requests_a_day": 3});
    let lending = lending_to(&json!([
        named.clone(),
        started.clone(),
        named.clone(),
        started.clone(),
        {"prefix": "agents", "budget": "models", "requests_a_day": 3},
        named,
        started,
    ]));
    let mut answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut answers).await,
        (
            403,
            "3 lends here name \"agents-b1\" whole, so it is lent by none".to_owned()
        ),
    );
    let mut answers = answer(&lending.lender, "agents-b2", lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut answers).await,
        (
            403,
            "3 lends here say the prefix \"agents-\", the longest that starts \"agents-b2\", \
             so it is lent by none"
                .to_owned()
        ),
        "the shorter prefix between them is no part of the count"
    );
}

// The longest lend is a machine's own though it lends it less than a
// shorter one would, and a shorter prefix said twice refuses only the
// machines it is the longest for.
#[tokio::test]
async fn a_longer_lend_is_a_machines_own_whatever_the_shorter_ones_say() {
    let mut lending = lending_to(&json!([
        {"prefix": "agents-", "budget": "models", "requests_a_day": 3},
        {"prefix": "agents-", "budget": "models", "requests_a_day": 3},
        {"prefix": "agents-b1", "budget": "models", "requests_a_day": 0},
    ]));
    let mut answers = answer(&lending.lender, "agents-b1", lend("/v1/messages"));
    assert_eq!(
        refusal(&mut answers).await,
        429,
        "agents-b1 is lent by its own lend, which lends none a day, though the shorter \
         prefix would lend it and is said twice"
    );
    let mut answers = answer(&lending.lender, "agents-b2", lend("/v1/messages"));
    assert_eq!(
        refusal_and_why(&mut answers).await,
        (
            403,
            "2 lends here say the prefix \"agents-\", the longest that starts \"agents-b2\", \
             so it is lent by none"
                .to_owned()
        ),
        "the machine the doubled prefix is longest for is refused, by words naming it"
    );
    assert!(!lending.relay.was_asked(), "neither reaches the relay");
}

#[tokio::test]
async fn a_path_or_a_budget_or_a_method_not_lent_is_refused() {
    let mut lending = Lending::new();
    let mut asks = Vec::new();
    for path in [
        "/v1/messagesx",
        // Below a path lent, a batch spends thousands of requests as one.
        "/v1/messages/batches",
        "/v1/messages/count",
        "/v1/models",
        "/v1/messages/../../admin",
        "/v1/messages/%2e%2e/admin",
        "/v1/messages#/../../admin",
        "/v1/messages/x#y",
        "/v1/messages?a=1#/../../admin",
        "/v1/messages/..\\..\\v1/files",
        "/v1/messages?to=%2e%2e",
        "/v1/messages?to=/admin",
        "/v1/messages HTTP/1.1\r\nhost: elsewhere.example",
        "http://elsewhere.example/v1/messages",
    ] {
        asks.push(lend(path));
    }
    asks.push(Lend {
        budget: Some("another".to_owned()),
        ..lend("/v1/messages")
    });
    asks.push(Lend {
        method: "DELETE".to_owned(),
        ..lend("/v1/messages")
    });
    for asked in asks {
        let said = format!("{asked:?}");
        let mut answers = answer(&lending.lender, "agents-1", asked);
        assert_eq!(refusal(&mut answers).await, 403, "{said}");
    }
    assert!(
        !lending.relay.was_asked(),
        "nothing refused reaches the relay"
    );
}

#[tokio::test]
async fn a_path_with_a_query_is_lent_as_it_was_asked() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages?beta=true"));
    let asked = lending.relay.asked().await;
    let head = asked.head.to_ascii_lowercase();
    assert!(
        head.starts_with("post /v1/messages?beta=true http/1.1\r\n"),
        "{head}"
    );
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n".to_vec())
        .expect("the relay answers");
    let (lent, _) = whole(&mut answers).await;
    assert_eq!(lent.last(), Some(&Lent::Done), "{lent:?}");
}

#[tokio::test]
async fn a_header_that_would_say_more_than_itself_is_refused() {
    let mut lending = Lending::new();
    for value in [
        "application/json\r\ncontent-length: 0\r\n\r\nPOST /v1/anything HTTP/1.1",
        "a\r\nx: y",
        " application/json",
    ] {
        let mut asked = lend("/v1/messages");
        asked.headers[0].1 = value.to_owned();
        let mut answers = answer(&lending.lender, "agents-1", asked);
        assert_eq!(refusal(&mut answers).await, 400, "{value:?}");
    }
    assert!(
        !lending.relay.was_asked(),
        "no header smuggles a request to the relay"
    );
}

#[tokio::test]
async fn a_machine_past_its_days_count_is_refused_while_another_still_borrows() {
    let mut lending = Lending::new();
    for _ in 0..3 {
        let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
        let asked = lending.relay.asked().await;
        asked
            .answer
            .send(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n".to_vec())
            .expect("the relay answers");
        let (lent, _) = whole(&mut answers).await;
        assert_eq!(lent.last(), Some(&Lent::Done));
    }
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 429);
    assert!(!lending.relay.was_asked(), "a fourth isn't carried");
    let _answers = answer(&lending.lender, "agents-2", lend("/v1/messages"));
    lending.relay.asked().await;
}

#[tokio::test]
async fn a_lends_line_names_its_upstream_only_once_it_was_asked() {
    let mut lending = Lending::new();
    let (sending, _answers) = mpsc::channel(BACKLOG);
    let carrying = {
        let lender = lending.lender.clone();
        let sending = sending.clone();
        tokio::spawn(async move {
            let mut used = Used::default();
            lent(
                &lender,
                ("agents-1", true),
                lend("/v1/messages"),
                &sending,
                &mut used,
            )
            .await;
            used.upstream
        })
    };
    lending
        .relay
        .asked()
        .await
        .answer
        .send(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n".to_vec())
        .expect("the relay answers");
    assert_eq!(
        carrying.await.expect("it was carried").as_deref(),
        Some("models.example"),
        "one carried names the host it was asked of"
    );

    fs::write(
        lending.state().join(format!(
            "counts-{}.json",
            jiff::Timestamp::now().strftime("%Y-%m-%d")
        )),
        json!({"agents-1": 3}).to_string(),
    )
    .expect("the day is spent");
    let mut used = Used::default();
    let ended = lent(
        &lending.lender,
        ("agents-1", true),
        lend("/v1/messages"),
        &sending,
        &mut used,
    )
    .await;
    assert!(matches!(ended, Ended::Refused(Refusal { status: 429, .. })));
    assert_eq!(
        used.upstream, None,
        "one refused by its count asked no upstream"
    );
    assert!(!lending.relay.was_asked(), "and none was asked");
}

#[tokio::test]
async fn a_machine_cut_off_is_refused_by_name_or_with_every_other_until_let_back() {
    let mut lending = Lending::new();
    let state = lending.state();
    cut(&state, &Cut::Machine("agents-1".to_owned())).expect("cut");
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 403);
    cut(&state, &Cut::All).expect("cut every one");
    let mut answers = answer(&lending.lender, "agents-2", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 403);
    let refused = uncut(&state, &Cut::Machine("agents-2".to_owned()))
        .expect_err("one machine isn't let back while every one is cut");
    assert!(
        refused.to_string().contains("let every machine back first"),
        "{refused}"
    );
    assert_eq!(
        uncut(&state, &Cut::All).expect("let every one back"),
        Vec::<String>::new()
    );
    cut(&state, &Cut::Machine("agents-2".to_owned())).expect("cut");
    assert_eq!(
        uncut(&state, &Cut::Machine("agents-2".to_owned())).expect("let back"),
        Vec::<String>::new(),
        "one machine cut by name is let back by name"
    );
    assert!(!lending.relay.was_asked(), "nothing cut reaches the relay");
    let _answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    lending.relay.asked().await;
}

#[tokio::test]
async fn a_cut_partway_through_an_answer_ends_it_short() {
    let mut lending = Lending::new();
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n".to_vec())
        .expect("the relay answers");
    assert!(matches!(next(&mut answers).await, Some(Lent::Head { .. })));
    assert!(matches!(next(&mut answers).await, Some(Lent::Body(_))));
    cut(&lending.state(), &Cut::Machine("agents-1".to_owned())).expect("cut");
    assert!(
        matches!(
            next(&mut answers).await,
            Some(Lent::Refused { status: 403, .. })
        ),
        "the cut ends the answer"
    );
    tokio::time::timeout(PATIENCE, asked.left)
        .await
        .expect("the relay is hung up on in time")
        .expect("the fake relay tells");
}

#[tokio::test]
async fn a_borrower_that_stops_reading_lets_its_lend_go() {
    let mut lending = Lending::new();
    let answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n".to_vec())
        .expect("the relay answers");
    drop(answers);
    tokio::time::timeout(PATIENCE, asked.left)
        .await
        .expect("the relay is hung up on in time")
        .expect("the fake relay tells");
}

#[tokio::test]
async fn a_lend_with_no_relay_answering_is_refused_as_unavailable() {
    let lending = Lending::new();
    fs::remove_file(lending.folder.path().join("relay/agents.sock")).expect("the relay goes");
    for _ in 0..4 {
        let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
        assert_eq!(refusal(&mut answers).await, 503);
    }
    // Four refused for the relay's outage spend none of the day's three.
    let mut relay = Relay::at(&lending.folder.path().join("relay/agents.sock"));
    let _answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    relay.asked().await;
}

#[tokio::test]
async fn a_relay_that_says_no_head_once_asked_still_spends_the_day() {
    let mut lending = Lending::new();
    for _ in 0..3 {
        let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
        let asked = lending.relay.asked().await;
        asked
            .answer
            .send(b"not a head at all\r\n\r\n".to_vec())
            .expect("the relay says nonsense");
        drop(asked);
        assert_eq!(refusal(&mut answers).await, 502);
    }
    // Each was asked whole, so the model may have made its answer.
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 429);
    assert!(!lending.relay.was_asked(), "a fourth isn't carried");
}

#[tokio::test]
async fn a_path_ending_in_a_star_lends_only_what_is_below_it() {
    let mut lending = Lending::with(&json!({
        "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 3}],
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/*"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
        }},
    }));
    for path in [
        "/v1",
        "/v1/",
        "/v1x/messages",
        "/v2/messages",
        // Below /v1 by their start, so only the segments and the
        // characters refuse these.
        "/v1/../admin",
        "/v1/./messages",
        "/v1/messages/..",
        "/v1/%2e%2e/admin",
        "/v1/..\\admin",
        "/v1/x#/../y",
        "/v1/x?to=/admin",
    ] {
        let mut answers = answer(&lending.lender, "agents-1", lend(path));
        assert_eq!(refusal(&mut answers).await, 403, "{path}");
    }
    assert!(
        !lending.relay.was_asked(),
        "none of those is below /v1 as it reads"
    );
    let _answers = answer(&lending.lender, "agents-1", lend("/v1/messages/batches"));
    let asked = lending.relay.asked().await;
    let head = asked.head.to_ascii_lowercase();
    assert!(
        head.starts_with("post /v1/messages/batches http/1.1\r\n"),
        "{head}"
    );
}

#[test]
fn cuts_made_at_once_each_hold() {
    let folder = tempfile::tempdir().expect("a folder");
    let state = folder.path().join("state");
    let cutting: Vec<_> = (0..16)
        .map(|n| {
            let state = state.clone();
            std::thread::spawn(move || cut(&state, &Cut::Machine(format!("agents-{n}"))))
        })
        .collect();
    for one in cutting {
        one.join().expect("the cut runs").expect("the cut is kept");
    }
    let mut kept = uncut(&state, &Cut::Machine("agents-0".to_owned())).expect("read");
    kept.sort();
    let mut wanted: Vec<_> = (1..16).map(|n| format!("agents-{n}")).collect();
    wanted.sort();
    assert_eq!(kept, wanted, "no cut made beside another is lost");
}

#[tokio::test]
async fn cuts_that_cant_be_read_cut_every_machine_until_every_one_is_let_back() {
    let mut lending = Lending::new();
    let state = lending.state();
    fs::create_dir_all(&state).expect("the state folder");
    fs::write(state.join("cuts.json"), "[\"agents-1\",").expect("broken");
    let mut answers = answer(&lending.lender, "agents-2", lend("/v1/messages"));
    match next(&mut answers).await {
        Some(Lent::Refused { status: 403, why }) => {
            assert!(why.contains("cuts can't be read"), "{why}");
        }
        other => panic!("the lend is refused, not {other:?}"),
    }
    uncut(&state, &Cut::All).expect("every one let back, over what can't be read");
    assert!(!lending.relay.was_asked(), "nothing cut reaches the relay");
    let _answers = answer(&lending.lender, "agents-2", lend("/v1/messages"));
    lending.relay.asked().await;
}

#[tokio::test]
async fn a_lend_file_that_cant_be_read_lends_nothing() {
    let lending = Lending::new();
    fs::write(lending.folder.path().join("lend.json"), "{\"vms\": []").expect("broken");
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 503);
    // A key pasted where a list belongs is quoted by the parser, which
    // the borrower never hears.
    fs::write(
        lending.folder.path().join("lend.json"),
        "{\"vms\": \"sk-pasted-key\", \"budgets\": {}}",
    )
    .expect("broken");
    assert!(
        serde_json::from_str::<named::Said>("{\"vms\": \"sk-pasted-key\", \"budgets\": {}}")
            .expect_err("not a lend")
            .to_string()
            .contains("sk-pasted"),
        "the parser quotes it, so the test can fail"
    );
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    match next(&mut answers).await {
        Some(Lent::Refused { status: 503, why }) => {
            assert!(!why.contains("sk-pasted"), "{why}");
            assert!(!why.contains("lend.json"), "nor where it is: {why}");
        }
        other => panic!("the lend is refused, not {other:?}"),
    }
    let logged = unparsed(
        &serde_json::from_str::<named::Said>("{\"vms\": \"sk-pasted-key\", \"budgets\": {}}")
            .expect_err("not a lend"),
    );
    assert!(
        logged.starts_with("it isn't a lend at line 1") && !logged.contains("sk-pasted"),
        "the lender's own log says where, never what: {logged}"
    );
    // As the log itself holds it: where in the file, though a lend is
    // read of JSON parsed already, which has no place of its own.
    let said = said_of("isn't taken: ");
    assert!(
        said.iter()
            .any(|line| line.ends_with("isn't taken: it isn't a lend at line 1, column 23")),
        "the place is where the string that is no list ends: {said:?}"
    );
    assert!(
        said.iter().all(|line| !line.contains("sk-pasted")),
        "{said:?}"
    );
}

#[tokio::test]
async fn a_relay_that_stops_taking_a_request_still_lets_a_cut_end_its_lend() {
    // Its most, four megabytes asked, is past $10.
    let lending = Lending::with(&json!({
        "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 3,
                 "usd_a_day": 100.0}],
        "budgets": {"models": {
            "upstream": "relay/wedged.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
        }},
    }));
    let wedged = UnixListener::bind(lending.folder.path().join("relay/wedged.sock"))
        .expect("the wedged relay binds");
    let request = 4 << 20;
    let mut answers = answer(
        &lending.lender,
        "agents-1",
        Lend {
            body: STANDARD.encode(format!(
                r#"{{"model":"a-model","max_tokens":64,"messages":"{}"}}"#,
                "x".repeat(request)
            )),
            ..lend("/v1/messages")
        },
    );
    let (stream, _) = tokio::time::timeout(PATIENCE, wedged.accept())
        .await
        .expect("the lender connects in time")
        .expect("the lender connects");
    let mut stream = BufReader::new(stream);
    let mut first = String::new();
    stream
        .read_line(&mut first)
        .await
        .expect("the lender begins asking");
    assert!(first.starts_with("POST /v1/messages "), "{first}");
    // Read no further, the relay leaves the lender's write stopped on a
    // full socket with most of the request unsent.
    cut(&lending.state(), &Cut::Machine("agents-1".to_owned())).expect("cut");
    assert_eq!(
        refusal(&mut answers).await,
        403,
        "the cut ends a lend stopped sending"
    );
    let mut rest = Vec::new();
    tokio::time::timeout(PATIENCE, stream.read_to_end(&mut rest))
        .await
        .expect("the relay is hung up on in time")
        .expect("what was sent is read");
    assert!(rest.len() < request, "the request never went up whole");
}

#[tokio::test]
async fn a_key_that_cant_be_had_is_refused_and_never_said() {
    let mut lending = Lending::with(&json!({
        "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 3}],
        "budgets": {"models": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'half-a-key'; exit 1"],
        }},
    }));
    let mut answers = answer(&lending.lender, "agents-1", lend("/v1/messages"));
    match next(&mut answers).await {
        Some(Lent::Refused { status: 502, why }) => {
            assert!(!why.contains("half-a-key"), "{why}");
        }
        other => panic!("the lend is refused, not {other:?}"),
    }
    assert!(
        !lending.relay.was_asked(),
        "nothing keyless reaches the relay"
    );
}

/// A lend handed to `skiff-` machines through the budget `agents`, whose
/// upstream is `relay`, with `key` as its key.
fn hands(relay: &Path, key: &str) -> Hands {
    Hands {
        lend: json!({
            "vms": [{"prefix": "skiff-", "budget": "agents", "requests_a_day": 3,
                     "usd_a_day": 10.0}],
            "budgets": {"agents": {
                "upstream": relay,
                "host": "models.example",
                "paths": ["/v1/messages"],
                "auth_header": "authorization",
                "prices": {"a-model": a_model()},
            }},
        }),
        key: Key(key.to_owned()),
        feeds: Vec::new(),
    }
}

#[tokio::test]
async fn a_lender_handed_its_lend_lends_nothing_until_handed_and_then_with_the_key_handed() {
    // Spend-watch is never asked here: a budget handed is held by its
    // day's cap and count alone.
    let mut lending = Lending::new();
    let handed = Arc::new(Lender::handed_in(
        lending.folder.path().join("handed"),
        lending.folder.path().join("own"),
        Some(lending.folder.path().to_owned()),
    ));
    assert!(!handed.lends(), "nothing was handed yet");
    let mut answers = answer(&handed, "skiff-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 503);
    assert!(!lending.relay.was_asked(), "nothing reaches the relay");

    let relay = lending.folder.path().join("relay/agents.sock");
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");
    assert!(handed.lends());
    let mut answers = answer(&handed, "skiff-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    let head = asked.head.to_ascii_lowercase();
    assert!(
        head.contains("\r\nauthorization: bearer handed-key\r\n"),
        "{head}"
    );
    assert!(
        !head.contains("lent-key") && !head.contains("the-vms-own"),
        "neither the file's key nor the borrower's goes up: {head}"
    );
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok".to_vec())
        .expect("the relay answers");
    let (lent, body) = whole(&mut answers).await;
    assert_eq!(body, b"ok");
    assert_eq!(lent.last(), Some(&Lent::Done), "{lent:?}");
    assert!(
        !format!("{lent:?}").contains("handed-key"),
        "the key stays here"
    );
}

#[tokio::test]
async fn a_hand_whose_key_or_upstream_cant_be_trusted_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    );
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("a lend is taken first");
    let mut commanded = hands(&relay, "Bearer handed-key");
    commanded.lend["budgets"]["agents"]["key"] = json!(["/bin/sh", "-c", "printf key"]);
    let why = handed
        .hand(commanded)
        .expect_err("a budget handed runs no command of its own");
    assert!(why.contains("key command"), "{why}");
    let why = handed
        .hand(hands(&relay, "Bearer kittiwake\nplover"))
        .expect_err("a key of two lines can't stand in a request");
    assert!(
        !why.contains("kittiwake") && !why.contains("plover"),
        "the key isn't said: {why}"
    );
    assert!(why.contains("can't stand"), "{why}");
    // Round 3's F2, F10, F17 and F25: a key goes only to an upstream
    // within the login's runtime folder, where no other account's
    // process can stand a socket to read it.
    handed
        .hand(hands(Path::new("relay/agents.sock"), "Bearer handed-key"))
        .expect("an upstream named within the runtime folder is taken");
    for upstream in [
        PathBuf::from("/elsewhere/relay.sock"),
        PathBuf::from("../relay.sock"),
        folder.path().join("../relay.sock"),
    ] {
        let why = handed
            .hand(hands(&upstream, "Bearer handed-key"))
            .expect_err("an upstream outside the runtime folder can't be trusted with the key");
        assert!(
            why.contains("outside this login's runtime folder"),
            "{}: {why}",
            upstream.display()
        );
    }
    // Where there is no runtime folder, an upstream named whole is
    // outside it too.
    let homeless = Lender::handed_in(
        folder.path().join("homeless"),
        folder.path().to_owned(),
        None,
    );
    let why = homeless
        .hand(hands(&relay, "Bearer handed-key"))
        .expect_err("no runtime folder holds an upstream named whole");
    assert!(why.contains("outside this login's runtime folder"), "{why}");
    assert!(!homeless.lends(), "and nothing is handed");
    homeless
        .hand(hands(Path::new("relay/agents.sock"), "Bearer handed-key"))
        .expect("one named within it is found there once there is one");
    // Round 2's F18: a refused hand can't stand in for the lend before
    // it, but leaves it standing neither, so it fails closed.
    assert!(
        !handed.lends(),
        "nothing refused is taken, and what it would replace stands no more"
    );

    let lending = Lending::new();
    let why = lending
        .lender
        .hand(hands(&relay, "Bearer handed-key"))
        .expect_err("a lender reading its file is handed nothing");
    assert!(!why.contains("handed-key"), "{why}");
}

#[tokio::test]
async fn a_machine_its_vm_hands_a_budget_is_handed_it_alone_with_its_key() {
    let lending = Lending::bare(&json!({"vms": [], "budgets": {}}));
    let script = lending.folder.path().join("key.sh");
    fs::write(&script, "printf 'Bearer agents-key\\n'\n").expect("the key's script");
    let shell = std::env::var("BASH").unwrap_or_else(|_| "/bin/sh".to_owned());
    let key = json!([shell, script]);
    let machine = json!({
        "upstream": "relay/agents.sock",
        "host": "models.example",
        "paths": ["/v1/messages"],
        "auth_header": "authorization",
        "prices": {"a-model": a_model()},
        "spend_watch": "proxy",
    });
    let mut handed = machine.clone();
    handed
        .as_object_mut()
        .expect("a budget")
        .remove("spend_watch");
    let mut keyed = machine.clone();
    keyed["key"] = key.clone();
    let lend = json!({
        "vms": [
            {"prefix": "skiff-", "budget": "models", "hands": "agents",
             "requests_a_day": 40, "usd_a_day": 12.5},
            {"prefix": "tern-", "budget": "models", "requests_a_day": 3},
            {"prefix": "wren-", "budget": "models", "hands": "agents",
             "requests_a_day": 5},
        ],
        "budgets": {
            "models": {
                "upstream": "relay/agents.sock",
                "host": "models.example",
                "paths": ["/v1/messages"],
                "auth_header": "authorization",
                "key": key,
            },
            "agents": keyed,
        },
    });
    fs::write(lending.folder.path().join("lend.json"), lend.to_string()).expect("the lend");
    lending.spend_watch_says(&proxy(1.0));

    let handing = budget_of(&lending.lender, "skiff-1").await;
    assert_eq!(handing.key, Key("Bearer agents-key".to_owned()));
    assert_eq!(
        handing.lend,
        json!({
            "vms": [{"prefix": "skiff-1", "budget": "agents", "requests_a_day": 40,
                     "usd_a_day": 12.5}],
            "budgets": {"agents": handed},
        }),
        "the lend names skiff-1 alone, and its budget no key command or spend-watch"
    );
    let taking = Lender::handed_in(
        lending.folder.path().join("handed"),
        lending.folder.path().to_owned(),
        Some(lending.folder.path().to_owned()),
    );
    taking.hand(handing).expect("what is handed is taken");
    let uncapped = budget_of(&lending.lender, "wren-1").await;
    assert_eq!(
        uncapped.lend["vms"][0]["usd_a_day"],
        serde_json::Value::Null,
        "a vm capping no spend hands none"
    );
    taking
        .hand(uncapped)
        .expect("and that is taken too, lending no model");
    assert!(taking.lends(), "what is taken lends");
    let mut answers = answer_handed(&Arc::new(taking), "wren-1", self::lend("/v1/messages"));
    let (status, why) = refusal_and_why(&mut answers).await;
    assert_eq!(status, 403, "a model is refused: {why}");
    assert!(why.contains("caps no spend"), "and that stands: {why}");
    assert_eq!(
        lending.lender.looks_at("tern-1").handing().await,
        Ok(Handed::Nothing(Some(
            "its lend here names no budget to hand it, so tern-1 borrows each here".to_owned()
        ))),
        "a vm handed no budget is handed nothing"
    );
}

/// Spend-watch's word on `proxy`: its week's $100, `spent` of it.
fn proxy(spent: f64) -> serde_json::Value {
    json!([{
        "name": "proxy",
        "allowances": [{"label": "Week", "unit": "dollars", "allowance": 100.0,
                        "spent": spent}],
    }])
}

#[tokio::test]
async fn a_budget_spend_watch_wont_let_be_spent_is_handed_no_one_until_it_will() {
    let lending = Lending::with(&json!({
        "vms": [{"prefix": "skiff-", "budget": "agents", "hands": "agents",
                 "requests_a_day": 3}],
        "budgets": {"agents": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer agents-key\\n'"],
        }},
    }));
    assert_eq!(
        handed_a_budget(&lending.lender, "skiff-1"),
        Ok(true),
        "within its week"
    );
    lending.spend_watch_says(&proxy(100.0));
    let spent = handed_a_budget(&lending.lender, "skiff-1");
    assert!(
        matches!(&spent, Err(Unhanded::Refused(why)) if why.contains("past its Week allowance")),
        "a budget spent is handed no one, so what was handed is taken back: {spent:?}"
    );
    assert!(
        lending.lender.looks_at("skiff-1").handing().await.is_err(),
        "nor is its key had"
    );
    let stale = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(20);
    lending.spend_watch_said(stale, &proxy(1.0));
    let silent = handed_a_budget(&lending.lender, "skiff-1");
    assert!(
        matches!(&silent, Err(Unhanded::Refused(why)) if why.contains("spend-watch is silent")),
        "nor while spend-watch is silent: {silent:?}"
    );
    lending.spend_watch_says(&proxy(1.0));
    // Within its week again, it is handed again.
    let handing = budget_of(&lending.lender, "skiff-1").await;
    assert_eq!(handing.key, Key("Bearer agents-key".to_owned()));
}

#[tokio::test]
async fn a_lend_that_cant_be_read_says_nothing_of_a_hand_though_a_cut_still_takes_it_back() {
    let lend = json!({
        "vms": [{"prefix": "skiff-", "budget": "agents", "hands": "agents", "requests_a_day": 3},
                 {"prefix": "kestrel-", "budget": "agents", "requests_a_day": 3},
                 {"prefix": "kestrel-", "budget": "agents", "requests_a_day": 3}],
        "budgets": {"agents": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer agents-key\\n'"],
        }},
    });
    let lending = Lending::with(&lend);
    assert_eq!(
        handed_a_budget(&lending.lender, "skiff-1"),
        Ok(true),
        "it is handed"
    );
    assert_eq!(
        handed_a_budget(&lending.lender, "wren-1"),
        Ok(false),
        "a lend that reads and names no lend for a machine hands it nothing"
    );
    assert!(
        matches!(
            handed_a_budget(&lending.lender, "kestrel-1"),
            Err(Unhanded::Unread(_))
        ),
        "two lends naming a machine can't say which it is handed"
    );
    let file = lending.folder.path().join("lend.json");
    let looked = lending.lender.looks_at("skiff-1");
    fs::write(&file, "{").expect("the lend broken");
    assert_eq!(
        looked.handing().await.map(|handed| match handed {
            Handed::Budget(hands) => Some(hands.key),
            _ => None,
        }),
        Ok(Some(Key("Bearer agents-key".to_owned()))),
        "a hand is made of what its look found, the file not read again"
    );
    assert!(
        matches!(
            handed_a_budget(&lending.lender, "skiff-1"),
            Err(Unhanded::Unread(_))
        ),
        "a lend that can't be read says nothing of whether it is handed, so it stands"
    );
    cut(&lending.state(), &Cut::Machine("skiff-1".to_owned())).expect("cut");
    assert_eq!(
        handed_a_budget(&lending.lender, "skiff-1"),
        Ok(false),
        "a cut takes it back though the lend can't be read"
    );
}

// A lender that hands a machine nothing says why: a lend naming no budget
// to hand, no lend for the machine, a cut whatever the file hands, cuts
// that can't be read though the file can't be either. Short of those, a
// file unread or naming the machine twice can't say, and no file, no why.
#[tokio::test]
async fn a_machine_handed_nothing_is_told_why_where_the_lend_says_so() {
    let lend = json!({
        "vms": [{"prefix": "skiff-", "budget": "agents", "hands": "agents", "requests_a_day": 3},
                 {"prefix": "tern-", "budget": "agents", "requests_a_day": 3},
                 {"prefix": "kestrel-", "budget": "agents", "requests_a_day": 3},
                 {"prefix": "kestrel-", "budget": "agents", "requests_a_day": 3}],
        "budgets": {"agents": {
            "upstream": "relay/agents.sock",
            "host": "models.example",
            "paths": ["/v1/messages"],
            "auth_header": "authorization",
            "key": ["/bin/sh", "-c", "printf 'Bearer agents-key\\n'"],
        }},
    });
    let lending = Lending::with(&lend);
    // Why comes of the look that decides whether it is handed.
    let hand = |machine| lending.lender.looks_at(machine).hand();
    let nothing = |why: &str| Ok(Hand::Nothing(Some(why.to_owned())));
    assert_eq!(hand("skiff-1"), Ok(Hand::Budget), "one handed a budget");
    assert_eq!(
        hand("tern-1"),
        nothing("its lend here names no budget to hand it, so tern-1 borrows each here"),
        "a lend that names no budget to hand says so"
    );
    assert_eq!(
        hand("wren-1"),
        nothing("this machine lends nothing to wren-1"),
        "as does a file that names no lend for the machine"
    );
    assert!(
        matches!(hand("kestrel-1"), Err(Unhanded::Unread(_))),
        "two lends naming it can't say"
    );
    cut(&lending.state(), &Cut::Machine("skiff-1".to_owned())).expect("cut");
    assert_eq!(
        hand("skiff-1"),
        nothing("skiff-1 is cut off from this machine's lend"),
        "a cut is why, whatever the file hands"
    );
    fs::write(lending.folder.path().join("lend.json"), "{").expect("the lend broken");
    assert!(
        matches!(hand("tern-1"), Err(Unhanded::Unread(_))),
        "a lend that can't be read can't say"
    );
    assert_eq!(
        Lender::handed(false, false).looks_at("skiff-1").hand(),
        Ok(Hand::Nothing(None)),
        "and one that reads no lend file hands no machine anything"
    );
    // Cuts that can't be read are why, and are said in the log by the
    // look that found them: once a look, where the reason asked again.
    fs::write(lending.state().join("cuts.json"), "{").expect("the cuts broken");
    let unread = || said_of("lend cuts, in").len();
    let before = unread();
    let looked = lending.lender.looks_at("tern-1");
    assert_eq!(
        looked.hand(),
        nothing(CUTS_UNREAD),
        "cuts that can't be read cut every machine off"
    );
    assert!(!looked.is_fed(), "and from what it is fed");
    assert_eq!(
        unread(),
        before + 1,
        "said once for the one look, its hand and whether it is fed alike"
    );
}

// The lender answers what a hand changed of what stood: none said anew
// then not again, a lend then the same again, one taken back, no lend
// where none stood or in one's place; and says each in the hand's turn.
#[test]
fn a_hand_answers_what_it_changed_of_what_stood() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    );
    let lend = || hands(&relay, "Bearer handed-key");
    let no_lend = || Hands {
        key: Key(String::new()),
        ..lend()
    };
    let taken_back = || handed.heard(Hands::taken_back());
    assert_eq!(taken_back(), Heard::NoneAnew, "none held, said once");
    assert_eq!(taken_back(), Heard::NoneAgain, "and not again");
    assert!(
        matches!(handed.heard(no_lend()), Heard::NoLend { stood: false, .. }),
        "what is no lend, where none stood, changes nothing"
    );
    // What was handed is read of JSON parsed already, so why names no
    // place in a text, and says which of its lends is none.
    let unread = |said: serde_json::Value| match handed.heard(Hands {
        lend: said,
        ..lend()
    }) {
        Heard::NoLend { why, .. } => why,
        other => panic!("it is no lend, not {other:?}"),
    };
    assert_eq!(
        unread(json!({"vms": "none", "budgets": {}})),
        "what was handed isn't a lend"
    );
    assert_eq!(
        unread(json!({
            "vms": [{"prefix": "skiff-", "name": "skiff-1", "budget": "agents",
                     "requests_a_day": 3}],
            "budgets": {},
        })),
        "what was handed isn't a lend: of its vms, entry 1 counting from 1 says a prefix and \
         a name, where a lend says one of them"
    );
    assert_eq!(
        taken_back(),
        Heard::NoneAgain,
        "so it lets none be said anew"
    );
    assert_eq!(handed.heard(lend()), Heard::Lend);
    assert_eq!(handed.heard(lend()), Heard::LendAgain);
    assert_eq!(taken_back(), Heard::TakenBack);
    assert_eq!(taken_back(), Heard::NoneAgain, "said as it was taken back");
    assert_eq!(handed.heard(lend()), Heard::Lend);
    assert!(
        matches!(handed.heard(no_lend()), Heard::NoLend { stood: true, .. }),
        "what is no lend takes the place of one that stood"
    );
    assert_eq!(
        taken_back(),
        Heard::NoneAgain,
        "which it says, so a take-back after adds no word"
    );
    let reads_a_file = Lender::new(
        folder.path().join("lend.json"),
        Vec::new(),
        folder.path().join("state"),
        None,
    );
    assert!(
        matches!(
            reads_a_file.heard(lend()),
            Heard::NoLend { stood: false, .. }
        ),
        "one that reads its file is handed nothing"
    );
    // It says each in the log itself, in the hand's turn: a lender no
    // node told who hands it names nobody.
    let said = |words: &str| said_of(words).len();
    assert_eq!(
        (
            said("its lender handed this machine a lend of its own, so its sessions' calls go"),
            said("its lender took back the lend it handed this machine, so it holds none and"),
            said("its lender hands this machine no lend of its own, so it borrows each from"),
            said("what its lender handed this machine isn't a lend, so it holds none and"),
        ),
        (2, 1, 1, 1),
        "{:?}",
        crate::lines::said()
    );
}

// A hand that found its lend lapsed said, as it took the word, that no
// word of it had come since.
#[test]
fn a_hand_that_finds_its_lend_lapsed_says_so_as_the_word_it_is() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    )
    .lasting(Duration::ZERO);
    handed.sees("osprey", || true);
    let lend = || hands(&relay, "Bearer handed-key");
    let (anew, lapsed) = (
        "handed this machine a lend of its own",
        "is past its time as",
    );
    // How many say it is past its time, and of them how many that the
    // machine holds none.
    let until_now = || {
        (
            said_of("is past its time as osprey's next word comes").len(),
            said_of(
                "is past its time as osprey's next word comes, so it holds none and borrows \
                 each from osprey",
            )
            .len(),
        )
    };
    assert_eq!(handed.heard(lend()), Heard::Lend);
    assert_eq!(
        handed.heard(lend()),
        Heard::Lend,
        "one that stands no time has lapsed as the next comes, which is a lend anew"
    );
    assert_eq!(
        until_now(),
        (1, 0),
        "said by the hand that found it, which says of no lend it hands that none is held"
    );
    assert_eq!(
        handed.heard(Hands::taken_back()),
        Heard::NoneAgain,
        "a take-back that finds it lapsed says that, and no more"
    );
    assert_eq!(until_now(), (2, 1), "and that the machine now holds none");
    assert!(
        said_of("has lapsed, with no word of it from osprey since").is_empty(),
        "no hand says there was no word since: it is the word"
    );
    let said = crate::lines::said();
    let order: Vec<&str> = said
        .iter()
        .filter_map(|line| {
            [anew, lapsed]
                .into_iter()
                .find(|words| line.contains(words))
        })
        .collect();
    assert_eq!(
        order,
        [anew, lapsed, anew, lapsed],
        "each said before the word of what the hand changed"
    );
    assert_eq!(handed.heard(lend()), Heard::Lend);
    let no_lend = Hands {
        key: Key(String::new()),
        ..lend()
    };
    assert!(matches!(handed.heard(no_lend), Heard::NoLend { .. }));
    assert_eq!(
        until_now(),
        (3, 2),
        "what is no lend finds it lapsed as a take-back does, and leaves none held"
    );
}

// A hand that came as a link came back said the lend before it had
// lapsed, and that this machine had held none and borrowed each: of a
// lend that stood, and was lent of, until that hand.
#[test]
fn a_hand_as_a_link_comes_back_says_nothing_of_the_time_before_it() {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    )
    .lasting(Duration::ZERO);
    let linked = Arc::new(AtomicBool::new(false));
    let seen = linked.clone();
    handed.sees("osprey", move || seen.load(Relaxed));
    let lend = || hands(&relay, "Bearer handed-key");
    assert_eq!(handed.heard(lend()), Heard::Lend);
    assert!(
        handed.held().is_some(),
        "with no link reaching osprey it stands on past its time"
    );
    assert!(handed.lent_past(Instant::now()).is_some(), "and is lent of");
    linked.store(true, Relaxed);
    assert_eq!(
        handed.heard(lend()),
        Heard::Lend,
        "the hand that comes as the link does finds it past its time, and is a lend anew"
    );
    let (anew, past, again) = (
        "osprey handed this machine a lend of its own",
        "is past its time as osprey's next word comes",
        "this machine heard from osprey again",
    );
    assert!(
        said_of("next word comes, so it holds none").is_empty(),
        "a hand that is a lend says of no moment that the machine holds none"
    );
    let said = crate::lines::said();
    let order: Vec<&str> = said
        .iter()
        .filter_map(|line| {
            [anew, past, again]
                .into_iter()
                .find(|words| line.contains(words))
        })
        .collect();
    assert_eq!(
        order,
        [anew, past, again, anew],
        "it says what it finds, then what was lent of it apart, then the lend: {said:?}"
    );
    assert!(
        said_of("held none").is_empty() && said_of("borrowed each").is_empty(),
        "and of the time before it nothing, when this machine held that lend: {said:?}"
    );
}

// A lend that ended with a link reaching its lender, which sent no word
// of it, said nothing: the log's last word stayed that it was handed.
#[test]
fn a_lend_that_lapses_with_a_link_says_so_once() {
    let lapsed = || said_of("has lapsed, with no word of it from osprey since");
    let before = lapsed().len();
    let seen = Seen::new(true);
    assert!(seen.stands(nearly(HOUR)), "it stands its time");
    assert_eq!(lapsed().len(), before, "and says nothing while it does");
    assert!(!seen.stands(HOUR), "past its time it ends");
    assert!(!seen.stands(HOUR + MINUTE), "for good");
    let said = lapsed();
    assert_eq!(said.len(), before + 1, "said once: {said:?}");
    assert!(
        said.last()
            .is_some_and(|line| line.ends_with("so it holds none and borrows each from osprey")),
        "{said:?}"
    );
    assert_eq!(
        seen.lender.heard(Hands::taken_back()),
        Heard::NoneAgain,
        "a take-back after it adds no word"
    );
    let seen = seen.handed();
    assert!(!seen.stands(HOUR), "handed again, it ends again");
    assert_eq!(lapsed().len(), before + 2, "and says so again");
}

// Pins of what the log's last word is where a lend ends a day apart,
// or as its link comes back just before that day.
#[test]
fn a_lend_ended_a_day_apart_or_as_its_link_came_back_leaves_a_take_back_no_word() {
    let ended = || said_of("has ended, a day on with no link reaching osprey").len();
    let lapsed = || said_of("has lapsed, with no word of it from osprey since").len();
    let before = (ended(), lapsed());
    let day = Seen::new(false);
    assert!(
        !day.stands(HANDED_APART_MOST),
        "a day on with no link it ends"
    );
    assert_eq!(
        (ended(), lapsed()),
        (before.0 + 1, before.1),
        "said as ended, not as lapsed"
    );
    assert_eq!(
        day.lender.heard(Hands::taken_back()),
        Heard::NoneAgain,
        "which says it holds none, so a take-back after adds no word"
    );
    let late = Seen::new(false);
    assert!(late.stands(nearly(HANDED_APART_MOST)));
    late.link(true);
    assert!(
        !late.stands(HANDED_APART_MOST),
        "a link back just before its day doesn't carry it past"
    );
    assert_eq!(
        (ended(), lapsed()),
        (before.0 + 1, before.1 + 1),
        "which, a link reaching osprey, is said as lapsed"
    );
    assert_eq!(
        late.lender.heard(Hands::taken_back()),
        Heard::NoneAgain,
        "and a take-back after that adds none either"
    );
}

// A pin of the turn each hand has: of hands that take back a lend
// that stands, all at once, one finds it standing and the rest find
// what that one left.
#[test]
fn of_hands_taking_back_a_standing_lend_together_one_says_so() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    );
    for round in 0..16 {
        assert_eq!(
            handed.heard(hands(&relay, "Bearer handed-key")),
            Heard::Lend
        );
        let together = std::sync::Barrier::new(8);
        // Each hand with the lines its own thread said, which the log
        // holds a thread apart: the lines are what a hand leaves.
        let answers: Vec<(Heard, Vec<String>)> = std::thread::scope(|scope| {
            let taking: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        together.wait();
                        (handed.heard(Hands::taken_back()), crate::lines::said())
                    })
                })
                .collect();
            taking
                .into_iter()
                .map(|taken| taken.join().expect("a hand is taken"))
                .collect()
        });
        let count = |heard: &Heard| answers.iter().filter(|(answer, _)| answer == heard).count();
        assert_eq!(
            (count(&Heard::TakenBack), count(&Heard::NoneAgain)),
            (1, 7),
            "round {round}: {answers:?}"
        );
        for (answer, said) in &answers {
            let took_back = said
                .iter()
                .filter(|line| line.contains("took back the lend it handed this machine"))
                .count();
            assert_eq!(
                (said.len(), took_back),
                if *answer == Heard::TakenBack {
                    (1, 1)
                } else {
                    (0, 0)
                },
                "round {round}: the one that found it standing says so, once, and the rest say \
                 nothing: {said:?}"
            );
        }
    }
}

// The tokens fed with a hand were written before its turn, so of two
// hands that came together one's lend could stand beside the other's
// feeds. What a hand does first is done within its turn, before its
// lend is held.
#[test]
fn what_a_hand_does_first_is_done_within_its_turn() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    );
    let mut first = None;
    let heard = handed.heard_after(hands(&relay, "Bearer handed-key"), || {
        first = Some((
            handed.hearing.try_lock().is_err(),
            handed.handed_at().is_none(),
        ));
    });
    assert_eq!(heard, Heard::Lend);
    assert_eq!(
        first,
        Some((true, true)),
        "done once, the turn held and the lend not yet"
    );
    let reads_a_file = Lender::new(
        folder.path().join("lend.json"),
        Vec::new(),
        folder.path().join("state"),
        None,
    );
    let mut done = false;
    assert!(matches!(
        reads_a_file.heard_after(hands(&relay, "Bearer handed-key"), || done = true),
        Heard::NoLend { stood: false, .. }
    ));
    assert!(
        done,
        "one that reads its own file takes no turn, and does it all the same"
    );
}

// Pins of which looks take the hands' turn: one that finds a lend
// standing, or over, takes none, so no lend asked waits on a hand; the
// one that finds it past its time weighs it again within the turn, and
// so ends no lend a hand replaced while it waited.
#[test]
fn a_look_takes_the_hands_turn_only_to_end_a_lend() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Arc::new(
        Lender::handed_in(
            folder.path().join("handed"),
            folder.path().to_owned(),
            Some(folder.path().to_owned()),
        )
        .lasting(HOUR),
    );
    // Whether the turn was held each time it was asked how osprey is
    // seen, which each weighing asks once.
    let in_turn = Arc::new(Mutex::new(Vec::new()));
    let (asked, lender) = (in_turn.clone(), Arc::downgrade(&handed));
    handed.sees("osprey", move || {
        if let Some(lender) = lender.upgrade() {
            asked
                .lock()
                .expect("the turns noted")
                .push(lender.hearing.try_lock().is_err());
        }
        true
    });
    let turns = || std::mem::take(&mut *in_turn.lock().expect("the turns noted"));
    let before = Instant::now();
    assert_eq!(
        handed.heard(hands(&relay, "Bearer handed-key")),
        Heard::Lend
    );
    assert_eq!(turns(), [true], "a hand weighs what stood in its turn");
    let at = handed.handed_at().expect("it holds the lend");
    assert!(handed.held_at(at + nearly(HOUR)).is_some());
    assert_eq!(turns(), [false], "a look that finds it standing takes none");
    assert!(
        handed.stands_in_turn(before, Finds::ALook).is_some(),
        "a look from before it was handed, as one that waited its turn while a hand replaced \
         what it found, weighs it again and leaves it standing"
    );
    assert_eq!(turns(), [false], "asked here with no turn held");
    assert!(handed.held_at(at + HOUR).is_none(), "past its time it ends");
    assert_eq!(
        turns(),
        [false, true],
        "found past its time with no turn, and weighed again within one, where it ends"
    );
    assert!(handed.held_at(at + HOUR + MINUTE).is_none());
    assert_eq!(turns(), [false], "one over takes none either");
}

// A pin: what is no lend, where none stood, says nothing, so it doesn't
// stand in for the word that this machine holds none.
#[test]
fn what_is_no_lend_where_none_stood_leaves_the_first_take_back_to_say_so() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    );
    let no_lend = Hands {
        key: Key(String::new()),
        ..hands(&relay, "Bearer handed-key")
    };
    assert!(
        matches!(handed.heard(no_lend), Heard::NoLend { stood: false, .. }),
        "what is no lend, where none stood, changes nothing"
    );
    assert_eq!(
        handed.heard(Hands::taken_back()),
        Heard::NoneAnew,
        "and said nothing, so a take-back after is the first word of it"
    );
    assert_eq!(handed.heard(Hands::taken_back()), Heard::NoneAgain);
}

#[tokio::test]
async fn a_handed_lend_past_its_days_count_or_asked_an_unpriced_model_is_refused_here() {
    let mut lending = Lending::new();
    let handed = Arc::new(Lender::handed_in(
        lending.folder.path().join("handed"),
        lending.folder.path().join("own"),
        Some(lending.folder.path().to_owned()),
    ));
    let relay = lending.folder.path().join("relay/agents.sock");
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");
    let unpriced = Lend {
        body: STANDARD.encode(br#"{"model":"another","max_tokens":64,"messages":[]}"#),
        ..lend("/v1/messages")
    };
    let mut answers = answer_handed(&handed, "skiff-1", unpriced);
    let (status, why) = refusal_and_why(&mut answers).await;
    assert_eq!(
        status, 403,
        "a model it doesn't price is refused here: {why}"
    );
    assert!(why.contains("has no price"), "{why}");
    for _ in 0..3 {
        let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
        let asked = lending.relay.asked().await;
        asked
            .answer
            .send(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n".to_vec())
            .expect("the relay answers");
        let (lent, _) = whole(&mut answers).await;
        assert_eq!(lent.last(), Some(&Lent::Done), "{lent:?}");
    }
    let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
    let (status, why) = refusal_and_why(&mut answers).await;
    assert_eq!(status, 429, "a fourth is refused here, not borrowed: {why}");
    assert!(!lending.relay.was_asked(), "and isn't carried");
}

#[tokio::test]
async fn a_handed_lend_taken_back_partway_through_an_answer_ends_it_short() {
    let mut lending = Lending::new();
    let handed = Arc::new(Lender::handed_in(
        lending.folder.path().join("handed"),
        lending.folder.path().join("own"),
        Some(lending.folder.path().to_owned()),
    ));
    let relay = lending.folder.path().join("relay/agents.sock");
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");
    let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
    let asked = lending.relay.asked().await;
    asked
        .answer
        .send(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n".to_vec())
        .expect("the relay answers");
    assert!(matches!(next(&mut answers).await, Some(Lent::Head { .. })));
    assert!(matches!(next(&mut answers).await, Some(Lent::Body(_))));
    handed
        .hand(Hands::taken_back())
        .expect("a take-back is taken");
    match next(&mut answers).await {
        Some(Lent::Refused { status: 503, why }) => {
            assert!(why.contains("taken back"), "{why}");
        }
        other => panic!("the take-back ends the answer, not {other:?}"),
    }
    tokio::time::timeout(PATIENCE, asked.left)
        .await
        .expect("the relay is hung up on in time")
        .expect("the fake relay tells");
}

#[tokio::test]
async fn a_handed_lend_is_cut_off_by_this_machines_own_cuts() {
    let mut lending = Lending::new();
    let own = lending.folder.path().join("own");
    let handed = Arc::new(Lender::handed_in(
        own.join("handed"),
        own.clone(),
        Some(lending.folder.path().to_owned()),
    ));
    let relay = lending.folder.path().join("relay/agents.sock");
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");

    cut(&own, &Cut::Machine("skiff-1".to_owned())).expect("cut");
    let mut answers = answer(&handed, "skiff-1", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 403, "a cut by name holds");
    uncut(&own, &Cut::Machine("skiff-1".to_owned())).expect("let back");
    cut(&own, &Cut::All).expect("cut every one");
    let mut answers = answer(&handed, "skiff-2", lend("/v1/messages"));
    assert_eq!(refusal(&mut answers).await, 403, "a cut of every one holds");
    assert!(
        !lending.relay.was_asked(),
        "nothing cut off reaches the relay"
    );
}

#[tokio::test]
async fn a_lend_taken_back_or_standing_too_long_lends_nothing_here() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let handed = Arc::new(Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    ));
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");
    assert!(handed.lends(), "what is handed is lent");
    handed
        .hand(Hands::taken_back())
        .expect("a take-back is taken");
    assert!(!handed.lends(), "what is taken back is lent no more");
    let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
    assert_eq!(
        next(&mut answers).await,
        None,
        "it is borrowed from the lender instead, unsaid here"
    );

    let stale = Lender::handed_in(
        folder.path().join("stale"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    )
    .lasting(Duration::ZERO);
    stale
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");
    assert!(!stale.lends(), "a lend not handed again in time ends");
}

// Round 2's F7 and F13: a lend lasting no time can't show that handing it
// again keeps it standing past when the first would have ended.
#[test]
fn a_lend_handed_again_stands_past_the_first_ones_end_until_its_own() {
    let folder = tempfile::tempdir().expect("a folder");
    let relay = folder.path().join("relay.sock");
    let lasts = Duration::from_secs(60 * 60);
    let handed = Lender::handed_in(
        folder.path().join("handed"),
        folder.path().to_owned(),
        Some(folder.path().to_owned()),
    )
    .lasting(lasts);
    handed
        .hand(hands(&relay, "Bearer first"))
        .expect("the lend is taken");
    let first = handed.handed_at().expect("it holds the lend");
    // The clock moves on, if only by a tick, before it is handed again.
    while Instant::now() <= first {}
    handed
        .hand(hands(&relay, "Bearer again"))
        .expect("the lend is taken again");
    let again = handed.handed_at().expect("it holds the lend");
    let standing = handed.held_at(first + lasts).map(|hands| hands.key);
    assert_eq!(
        standing,
        Some(Key("Bearer again".to_owned())),
        "handed again, it stands past the first one's end"
    );
    assert!(
        handed.held_at(again + lasts).is_none(),
        "and ends at its own"
    );

    // Not yet told how its lender is seen, it ended nothing for good.
    handed.sees("osprey", || false);
    assert!(
        handed.held_at(again + lasts).is_some(),
        "told that no link reaches its lender, it stands on"
    );

    a_handed_lend_ends_for_good_with_a_link_and_stands_a_day_with_none();
    lends_past_a_hands_time_are_noted_and_said_at_their_pace();
    a_lend_given_back_or_charged_to_an_older_hand_is_left_out();
    a_handed_lends_day_is_the_longer_of_the_clocks_and_the_machines_running();
}

/// Pins of the day a hand stands with no link, weighed by the clock
/// too, which a machine asleep still counts.
fn a_handed_lends_day_is_the_longer_of_the_clocks_and_the_machines_running() {
    let day = i64::try_from(HANDED_APART_MOST.as_secs()).expect("a day's seconds");
    let ended = || said_of("has ended, a day on with no link reaching osprey");
    let before = ended().len();

    let asleep = Seen::new(false);
    asleep.lender.handed_earlier_by_clock(day - 60);
    assert!(
        asleep.stands(Duration::ZERO),
        "a minute short of a day on by the clock, it stands"
    );
    asleep.lender.handed_earlier_by_clock(60);
    assert!(
        !asleep.stands(Duration::ZERO),
        "and a day on by the clock it has ended, though the machine ran none of it"
    );
    let lines = ended();
    assert_eq!(lines.len(), before + 1, "which the log says: {lines:?}");
    assert!(
        lines.last().is_some_and(|line| line.contains("24h00m ago")),
        "with how long ago by the clock: {lines:?}"
    );

    let set_back = Seen::new(false);
    set_back.lender.handed_earlier_by_clock(-day);
    assert!(set_back.stands(nearly(HANDED_APART_MOST)));
    assert!(
        !set_back.stands(HANDED_APART_MOST),
        "a clock set back a day doesn't carry it past a day of the machine's running"
    );
}

/// A lender handed a lend that stands an hour with a link, told how
/// osprey, which handed it, is seen.
struct Seen {
    lender: Lender,
    /// When it was handed.
    at: Instant,
    /// Whether a link reaches osprey.
    linked: Arc<std::sync::atomic::AtomicBool>,
    /// Where it keeps its counts, and where its relay would be.
    folder: tempfile::TempDir,
}

/// How long what [`Seen`] was handed stands with a link.
const HOUR: Duration = Duration::from_secs(60 * 60);

/// A minute.
const MINUTE: Duration = Duration::from_secs(60);

impl Seen {
    /// One handed its lend now, osprey reached by a link or not as
    /// `linked` says.
    fn new(linked: bool) -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let lender = Lender::handed_in(
            folder.path().join("handed"),
            folder.path().to_owned(),
            Some(folder.path().to_owned()),
        )
        .lasting(HOUR);
        let linked = Arc::new(std::sync::atomic::AtomicBool::new(linked));
        let seen = linked.clone();
        lender.sees("osprey", move || {
            seen.load(std::sync::atomic::Ordering::Relaxed)
        });
        let seen = Self {
            at: Instant::now(),
            lender,
            linked,
            folder,
        };
        seen.handed()
    }

    /// This, handed its lend again, once the clock has moved on.
    fn handed(mut self) -> Self {
        while Instant::now() <= self.at {}
        let relay = self.folder.path().join("relay.sock");
        self.lender
            .hand(hands(&relay, "Bearer handed-key"))
            .expect("the lend is taken");
        self.at = self.lender.handed_at().expect("it holds the lend");
        self
    }

    /// Has a link reach osprey from now on, or none.
    fn link(&self, stands: bool) {
        self.linked
            .store(stands, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether what it was handed stands `after` it was handed.
    fn stands(&self, after: Duration) -> bool {
        self.lender.held_at(self.at + after).is_some()
    }

    /// Notes a lend made `after` it was handed: which hand it was made
    /// of, where that was past its time.
    fn lends(&self, after: Duration) -> Option<Instant> {
        self.lender.lent_past(self.at + after)
    }

    /// Takes back what it was handed, as its lender's word does.
    fn taken_back(&self) {
        self.lender
            .hand(Hands::taken_back())
            .expect("a take-back is taken");
    }
}

/// The budget `lender` hands `machine` now, its key had: for a test of
/// a machine that is handed one.
async fn budget_of(lender: &Lender, machine: &str) -> Hands {
    match lender.looks_at(machine).handing().await {
        Ok(Handed::Budget(hands)) => hands,
        other => panic!("{machine} is handed its budget, not {other:?}"),
    }
}

/// Whether `lender` hands `machine` a budget, as one look at its cuts
/// and file says.
fn handed_a_budget(lender: &Lender, machine: &str) -> Result<bool, Unhanded> {
    lender
        .looks_at(machine)
        .hand()
        .map(|hand| hand == Hand::Budget)
}

/// A second short of `whole`.
fn nearly(whole: Duration) -> Duration {
    whole.saturating_sub(Duration::from_secs(1))
}

/// The lines the log holds that say `words`.
fn said_of(words: &str) -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains(words))
        .collect()
}

/// Pins of [`Lender::held_at`], which no test before the change that
/// made them could ask.
fn a_handed_lend_ends_for_good_with_a_link_and_stands_a_day_with_none() {
    let wedged = Seen::new(true);
    assert!(
        wedged.stands(nearly(HOUR)),
        "with a link it stands its time"
    );
    assert!(
        !wedged.stands(HOUR),
        "a lender a link reaches, however wedged, still ends it at its own"
    );
    wedged.link(false);
    assert!(
        !wedged.stands(HOUR),
        "for good: the link falling after doesn't bring it back"
    );
    assert!(
        wedged.handed().stands(HOUR),
        "though handed again it stands, as no link reaches its lender"
    );

    let apart = Seen::new(false);
    assert!(
        apart.stands(HOUR),
        "with no link to its lender it stands on"
    );
    apart.link(true);
    assert!(
        apart.stands(HOUR + nearly(HOUR)),
        "and, a link back, until its lender's word or its time again"
    );
    assert!(
        !apart.stands(HOUR * 2),
        "which runs from when no link was last seen to reach its lender"
    );

    let ended = || said_of("has ended, a day on with no link reaching osprey");
    let day = Seen::new(false);
    assert!(
        day.stands(nearly(HANDED_APART_MOST)),
        "with no link it stands on for a day from when it was handed"
    );
    assert!(ended().is_empty(), "{:?}", ended());
    assert!(!day.stands(HANDED_APART_MOST), "and no longer");
    assert_eq!(ended().len(), 1, "which the log says: {:?}", ended());
    assert!(!day.stands(HANDED_APART_MOST), "for good");
    assert_eq!(ended().len(), 1, "said once: {:?}", ended());

    let late = Seen::new(false);
    assert!(late.stands(nearly(HANDED_APART_MOST)));
    late.link(true);
    assert!(
        !late.stands(HANDED_APART_MOST),
        "nor does a link back just before carry it past its day"
    );
    assert_eq!(
        ended().len(),
        1,
        "which, a link reaching osprey, is no day with none: {:?}",
        ended()
    );
}

/// Pins of [`Lender::lent_past`] and of what [`Lender::hand`] says of
/// the lends it noted.
fn lends_past_a_hands_time_are_noted_and_said_at_their_pace() {
    let said = || said_of("lends on what osprey handed it");
    let heard = || said_of("heard from osprey again");
    let before = (said().len(), heard().len());

    let within = Seen::new(false);
    assert_eq!(within.lends(nearly(HOUR)), None, "a lend within its time");
    within.taken_back();
    assert_eq!(
        (said().len(), heard().len()),
        before,
        "is none past it, so nothing is said of it: {:?}",
        crate::lines::said()
    );

    let seen = Seen::new(false);
    assert_eq!(
        seen.lends(HOUR),
        Some(seen.at),
        "one at its time is past it"
    );
    let lines = said();
    assert_eq!(lines.len(), before.0 + 1, "which the log says: {lines:?}");
    let first = lines.last().expect("a line");
    assert!(
        first.contains("1h00m ago") && !first.contains("since this was last said"),
        "with how long ago it was handed, and no count of a line never said: {first}"
    );
    assert!(seen.lends(HOUR + MINUTE).is_some());
    assert_eq!(said().len(), before.0 + 1, "never a line a lend");
    assert!(seen.lends(HOUR + nearly(MINUTE * 15)).is_some());
    assert_eq!(said().len(), before.0 + 1, "nor one short of its pace");
    assert!(seen.lends(HOUR + MINUTE * 15).is_some());
    let lines = said();
    assert_eq!(lines.len(), before.0 + 2, "but one a quarter hour on");
    let second = lines.last().expect("a line");
    assert!(
        second.contains("1h15m ago") && second.contains(": 3 such since this was last said"),
        "with how many were made since the last: {second}"
    );
    seen.link(true);
    assert!(seen.lends(HOUR + MINUTE * 31).is_some());
    assert_eq!(
        said().len(),
        before.0 + 2,
        "one made once a link is back is noted and not said"
    );
    seen.taken_back();
    let lines = heard();
    assert_eq!(lines.len(), before.1 + 1, "its lender's word says them");
    assert!(
        lines.last().is_some_and(|line| line.contains("lent 5 ")),
        "each of the five: {lines:?}"
    );
}

/// Pins of what is left out of the lends [`Lender::lent_past`] noted: a
/// lend given back, and the charge of a lend of an older hand.
fn a_lend_given_back_or_charged_to_an_older_hand_is_left_out() {
    let heard = || said_of("heard from osprey again");
    let before = heard().len();

    let given = Seen::new(false);
    let at = given.lends(HOUR).expect("a lend past its time");
    given.lender.given_back_past(at);
    given.taken_back();
    assert_eq!(
        heard().len(),
        before,
        "a lend given back unasked was no lend: {:?}",
        heard()
    );

    let older = Seen::new(false);
    let old = older.lends(HOUR).expect("a lend past its time");
    let newer = older.handed();
    assert_eq!(heard().len(), before + 1, "the older hand's is said");
    let new = newer.lends(HOUR).expect("a lend past its time");
    newer.lender.charged_past(old, 5_000_000);
    newer.lender.charged_past(new, 330);
    newer.taken_back();
    let lines = heard();
    assert!(
        lines
            .last()
            .is_some_and(|line| line.contains("lent 1 ") && line.contains("charged $0.00033")),
        "a charge settled late for the hand before is none of this one's: {lines:?}"
    );
}

#[tokio::test]
async fn a_handed_lend_says_its_cuts_but_leaves_unsaid_what_its_lender_may_lend() {
    let folder = tempfile::tempdir().expect("a folder");
    let own = folder.path().join("own");
    let handed = Arc::new(Lender::handed_in(
        own.join("handed"),
        own.clone(),
        Some(folder.path().to_owned()),
    ));
    // No relay answers there, so its upstream can't be reached.
    let relay = folder.path().join("relay.sock");
    handed
        .hand(hands(&relay, "Bearer handed-key"))
        .expect("the lend is taken");

    let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
    assert_eq!(next(&mut answers).await, None, "an upstream not reached");
    let elsewhere = Lend {
        budget: Some("models".to_owned()),
        ..lend("/v1/messages")
    };
    let mut answers = answer_handed(&handed, "skiff-1", elsewhere.clone());
    assert_eq!(next(&mut answers).await, None, "a budget not handed");
    let mut answers = answer(&handed, "skiff-1", elsewhere);
    assert_eq!(
        refusal(&mut answers).await,
        403,
        "a lend asked over a link is told either"
    );

    cut(&own, &Cut::Machine("skiff-1".to_owned())).expect("cut");
    let mut answers = answer_handed(&handed, "skiff-1", lend("/v1/messages"));
    assert_eq!(
        refusal(&mut answers).await,
        403,
        "a cut is said, and stands"
    );
}
