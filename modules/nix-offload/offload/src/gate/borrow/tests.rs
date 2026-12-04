use super::*;

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn a_borrow_reads_its_words_and_the_command_after_them() {
    assert_eq!(
        asked(&words(
            "--quest QEST-20261115-ABC123 --size large --hours 3 --on kestrel -- nix build .#a"
        )),
        Ok(Asked {
            quest: "QEST-20261115-ABC123".to_owned(),
            size: Size::Large,
            hours: 3,
            session: None,
            on: Some("kestrel".to_owned()),
            command: words("nix build .#a"),
        })
    );
    let plain = asked(&words("--quest ABC123 -- true")).expect("the plainest borrow");
    assert_eq!((plain.size, plain.hours), (Size::Small, 2));
}

#[test]
fn a_borrow_past_its_words_is_refused() {
    for line in [
        "--quest ABC123",
        "--quest ABC123 --",
        "-- true",
        "--quest abc -- true",
        "--quest ABC123 --size huge -- true",
        "--quest ABC123 --hours 0 -- true",
        "--quest ABC123 --hours 13 -- true",
        "--quest ABC123 --session nobody -- true",
        "--quest ABC123 --zone us-central1-a -- true",
        "--quest ABC123 --hours -- true",
    ] {
        assert!(asked(&words(line)).is_err(), "{line} was taken");
    }
}

// The start names the lend's folder, so the lending machine starts it
// there rather than in its home, which the node's fence refuses (exit 126).
#[test]
fn the_lend_starts_in_the_lends_folder() {
    let folder = Path::new(
        "/home/t/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261115-ABC123\
         /handover/lends/0123456789abcdef0123456789abcdef01234567",
    );
    assert_eq!(
        lending(
            "QEST-20261115-ABC123",
            "kestrel",
            "0123456789abcdef0123456789abcdef01234567",
            folder,
        ),
        [
            "start",
            "--need",
            "machine=kestrel",
            "--folder",
            "/home/t/.cache/pi/agentic-harness.pi/quest-workspace/QEST-20261115-ABC123\
             /handover/lends/0123456789abcdef0123456789abcdef01234567",
            "--",
            "nix-offload",
            "lend",
            "QEST-20261115-ABC123",
            "0123456789abcdef0123456789abcdef01234567",
        ],
        "the start should name the lend's folder before the command"
    );
}

fn lent() -> Lent {
    Lent {
        builder: "tern-room-1796300000".to_owned(),
        address: "10.128.0.9".to_owned(),
        host_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHostKey".to_owned(),
        jobs: 16,
        until: 1_796_310_800,
    }
}

#[test]
fn nix_is_told_of_the_builder_with_its_key_and_host_key() {
    let key = Path::new("/run/user/7/nix-offload-borrow-0123456789ab/key");
    let host = crate::lines::carried(&lent().host_key).expect("a host key");
    assert_eq!(
        machines_line(&lent(), key).as_deref(),
        Some(
            format!(
                "ssh-ng://room@10.128.0.9 x86_64-linux {} 16 1 \
                 kvm,nixos-test,big-parallel,benchmark - {host}\n",
                key.display()
            )
            .as_str()
        )
    );
    assert_eq!(
        store(&lent(), key),
        Some(format!(
            "ssh-ng://room@10.128.0.9?ssh-key={}&base64-ssh-public-host-key={host}",
            key.display()
        ))
    );
}

#[test]
fn a_lends_id_is_forty_lowercase_hex_digits_and_new_each_time() {
    let (one, two) = (new_id().expect("an id"), new_id().expect("an id"));
    assert!(super::super::plain_commit(&one), "{one} isn't an id");
    assert_ne!(one, two);
}

// A session on a lent machine has no node socket, so its first borrow on
// 4 December asked a start nothing could carry; it's told its worker
// socket instead, and asks there.
/// What a borrow is told on a lent machine whose session has `socket`
/// and `workspaces`, configured to gate on kestrel and with a home of its
/// own.
fn told(socket: Option<&str>, workspaces: Option<&str>) -> Told {
    Told {
        socket: socket.map(OsString::from),
        workspaces: workspaces.map(OsString::from),
        configured: Some("kestrel".to_owned()),
        scratches: Some(PathBuf::from("/home/worker/.cache/quests")),
    }
}

#[test]
fn a_session_told_an_absolute_worker_socket_asks_there_in_its_node_s_scratch() {
    assert_eq!(
        road(
            None,
            told(Some("/run/node/worker.sock"), Some("/world/quests"))
        ),
        Ok(Road::Worker {
            socket: PathBuf::from("/run/node/worker.sock"),
            scratches: PathBuf::from("/world/quests"),
        }),
        "a session on a lent machine didn't ask its node, or left its request at home"
    );
}

#[test]
fn a_session_with_no_absolute_worker_socket_keeps_its_own_road_and_scratch() {
    for socket in [Some("node/worker.sock"), Some(""), None] {
        assert_eq!(
            road(None, told(socket, Some("/world/quests"))),
            Ok(Road::Node {
                on: "kestrel".to_owned(),
                scratches: PathBuf::from("/home/worker/.cache/quests"),
            }),
            "a worker socket told as {socket:?} moved the borrow off its own road"
        );
    }
}

// Its request would never cross, and it would wait 40 minutes for nothing.
#[test]
fn a_worker_s_session_with_no_shared_scratch_is_refused_at_once() {
    for workspaces in [Some("quests"), Some(""), None] {
        let refused = road(None, told(Some("/run/node/worker.sock"), workspaces));
        assert_eq!(
            refused.as_ref().map_err(Failure::code),
            Err(Exit::Config.code()),
            "a shared scratch told as {workspaces:?} wasn't refused: {refused:?}"
        );
    }
}

#[test]
fn a_borrow_on_its_own_road_asks_on_before_the_configured_lender() {
    let home = |configured: Option<&str>, scratches: Option<&str>| Told {
        socket: None,
        workspaces: None,
        configured: configured.map(str::to_owned),
        scratches: scratches.map(PathBuf::from),
    };
    let own = |on: &str| {
        Ok(Road::Node {
            on: on.to_owned(),
            scratches: PathBuf::from("/h/quests"),
        })
    };
    for (on, configured, road_taken) in [
        (Some("osprey"), Some("kestrel"), own("osprey")),
        (Some("osprey"), None, own("osprey")),
        (None, Some("kestrel"), own("kestrel")),
    ] {
        assert_eq!(
            road(on.map(str::to_owned), home(configured, Some("/h/quests"))),
            road_taken,
            "--on {on:?} with {configured:?} configured asked the wrong lender"
        );
    }
    for (on, configured, scratches, why) in [
        (None, None, Some("/h/quests"), "no lender named"),
        (Some("osprey"), None, None, "no scratches"),
    ] {
        let refused = road(on.map(str::to_owned), home(configured, scratches));
        assert_eq!(
            refused.as_ref().map_err(Failure::code),
            Err(Exit::Config.code()),
            "a borrow with {why} wasn't refused: {refused:?}"
        );
    }
}

// A folder made under a stale PI_QUEST_WORKSPACES is one no node shares,
// and the borrow would wait 40 minutes on it.
#[test]
fn a_worker_s_borrow_needs_its_quest_s_scratch_already_there() {
    let dir = tempfile::tempdir().expect("a folder");
    let worker = Road::Worker {
        socket: PathBuf::from("/run/node/worker.sock"),
        scratches: dir.path().to_owned(),
    };
    let refused = shared(&worker, "QEST-20261204-AAAAAA");
    assert_eq!(
        refused.as_ref().map_err(Failure::code),
        Err(Exit::Config.code()),
        "a quest with no scratch there wasn't refused: {refused:?}"
    );
    assert!(
        !dir.path().join("QEST-20261204-AAAAAA").exists(),
        "the refusal made the scratch it found missing"
    );
    fs::create_dir(dir.path().join("QEST-20261204-AAAAAA")).expect("the quest's scratch");
    assert_eq!(
        shared(&worker, "QEST-20261204-AAAAAA")
            .as_ref()
            .map_err(Failure::code),
        Ok(&()),
        "a quest whose scratch its node made was refused"
    );
    let own = Road::Node {
        on: "kestrel".to_owned(),
        scratches: dir.path().to_owned(),
    };
    assert_eq!(
        shared(&own, "QEST-20261204-BBBBBB")
            .as_ref()
            .map_err(Failure::code),
        Ok(&()),
        "a borrow on its own road was refused a scratch it makes itself"
    );
}

// Its node asks only the machine that made it, so --on would name a
// machine never asked.
#[test]
fn a_worker_s_session_naming_a_lender_is_refused() {
    let refused = road(
        Some("osprey".to_owned()),
        told(Some("/run/node/worker.sock"), Some("/world/quests")),
    );
    assert_eq!(
        refused.as_ref().map_err(Failure::code),
        Err(Exit::Usage.code()),
        "a lent machine's borrow naming osprey wasn't refused: {refused:?}"
    );
}

/// A stand-in worker socket in `dir` that answers the one ask it takes
/// with `answer`, or hangs up where that's empty, handing back the ask.
fn worker_answering(dir: &Path, answer: &'static str) -> (PathBuf, thread::JoinHandle<String>) {
    let socket = dir.join("worker.sock");
    let listening = std::os::unix::net::UnixListener::bind(&socket).expect("the socket binds");
    let answering = thread::spawn(move || {
        let (stream, _) = listening.accept().expect("the borrow connects");
        let mut asked = String::new();
        BufReader::new(&stream)
            .read_line(&mut asked)
            .expect("the ask is read");
        if !answer.is_empty() {
            writeln!(&stream, "{answer}").expect("the answer is written");
        }
        asked
    });
    (socket, answering)
}

#[test]
fn a_lend_asked_of_a_worker_s_node_names_its_quest_and_id_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    let started = r#"{"Ok":{"Started":{"machine":"kestrel","held":"lend-0123456789ab"}}}"#;
    let (socket, answering) = worker_answering(dir.path(), started);
    let id = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        asked_of_worker(&socket, "QEST-20261115-ABC123", id),
        Ok(()),
        "a lend its node started is asked"
    );
    let asked: serde_json::Value =
        serde_json::from_str(&answering.join().expect("the stand-in")).expect("a line of JSON");
    assert_eq!(
        asked,
        serde_json::json!({"Lend": {"quest": "QEST-20261115-ABC123", "id": id}}),
        "the ask names the quest and the id and nothing else"
    );
}

#[test]
fn a_worker_s_node_s_no_is_a_refusal_and_its_silence_a_failure() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    for (answer, judged) in [
        (
            r#"{"Err":"kestrel: busy"}"#,
            Err(Said::Refused("kestrel: busy".to_owned())),
        ),
        (
            r#"{"Err":"kestrel didn't answer within 90s"}"#,
            Err(Said::Failed("kestrel didn't answer within 90s".to_owned())),
        ),
        (
            "",
            Err(Said::Failed(
                "the worker socket hung up without an answer".to_owned(),
            )),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a folder");
        let (socket, answering) = worker_answering(dir.path(), answer);
        assert_eq!(
            asked_of_worker(&socket, "QEST-20261115-ABC123", id),
            judged,
            "a worker's node answering {answer:?} was misread"
        );
        answering.join().expect("the stand-in");
    }
}

#[test]
fn a_lends_result_is_read_only_once_it_is_its_own() {
    let dir = tempfile::tempdir().expect("a folder");
    let id = new_id().expect("an id");
    let refused = Outcome::Refused(75, "the cap".to_owned());
    fs::write(dir.path().join(RESULT), refused.json(&id)).expect("written");
    assert_eq!(waited(dir.path(), &id), Some(refused));
}
