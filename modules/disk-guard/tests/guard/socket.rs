use disk_guard::activity::Process;
use disk_guard::band::Band;
use disk_guard::socket::{Reply, Request, Responder, Server, WONT_READ, ask};
use disk_guard::vouch::Answer;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

const SECOND: Duration = Duration::from_secs(1);

fn told() -> Answer {
    Answer {
        vouched: vec![(300, 77)],
        touching: vec![Process {
            pid: 300,
            start_ticks: 77,
            cwd: Some(PathBuf::from("/home/u/src/app")),
            readable: true,
            ..Default::default()
        }],
    }
}

/// A server answering `connections` connections in a thread, reporting
/// who asked and for what. A collect is handed over unanswered, for the
/// test to answer when it likes; anything else is answered at once.
fn serving(
    every: Duration,
    connections: usize,
) -> (
    tempfile::TempDir,
    PathBuf,
    mpsc::Receiver<(u32, Request)>,
    mpsc::Receiver<Responder>,
) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("socket");
    let mut server = Server::bind(&path, every).unwrap();
    let (sender, asked) = mpsc::channel();
    let (handing, handed) = mpsc::channel();
    std::thread::spawn(move || {
        for _ in 0..connections {
            server
                .serve(&mut |uid, request, responder| {
                    sender.send((uid, request.clone())).unwrap();
                    match request {
                        Request::Processes { .. } => responder.send(&Reply::Answer(told())),
                        Request::Watching { paths } => responder.send(&Reply::Collects(paths)),
                        Request::Collect { .. } => handing.send(responder).unwrap(),
                        Request::Footprint { paths } => {
                            responder.send(&Reply::Footprints(vec![Some(4096); paths.len()]));
                        }
                        Request::Leftovers { .. } => responder.send(&Reply::Emptied),
                    }
                })
                .unwrap();
        }
    });
    (dir, path, asked, handed)
}

fn roots() -> Request {
    Request::Processes {
        roots: vec![PathBuf::from("/home/u/src")],
        pids: vec![],
        raw: false,
    }
}

#[test]
fn a_request_is_answered_and_its_asker_known() {
    let (_dir, path, asked, _) = serving(Duration::ZERO, 1);
    assert_eq!(ask(&path, &roots(), SECOND).unwrap(), Reply::Answer(told()));
    let (uid, request) = asked.recv().unwrap();
    assert_eq!(uid, unsafe { libc::geteuid() });
    assert_eq!(request, roots());
}

// A path that is UTF-8 crosses as it always did, so a daemon from before
// and one from after hear each other; one that isn't crosses as the
// guard's files keep it, where serde refused the whole request or reply.
#[test]
fn a_path_crosses_the_socket_as_text_and_one_that_isnt_utf8_to_the_byte() {
    let wire = |request: &Request| serde_json::to_value(request).unwrap();
    assert_eq!(
        (
            wire(&roots()),
            wire(&Request::Collect {
                path: PathBuf::from("/home"),
                band: Band::NearlyFull,
            }),
            serde_json::to_value(Reply::Answer(told())).unwrap()["answer"]["touching"][0]["cwd"]
                .clone(),
        ),
        (
            serde_json::json!({"processes": {"roots": ["/home/u/src"], "pids": []}}),
            serde_json::json!({"collect": {"path": "/home", "band": "nearly-full"}}),
            serde_json::json!("/home/u/src/app"),
        ),
        "a path that is UTF-8 no longer crosses as it did"
    );
    let raw = Request::Processes {
        roots: vec![],
        pids: vec![],
        raw: true,
    };
    assert_eq!(
        wire(&raw),
        serde_json::json!({"processes": {"roots": [], "pids": [], "raw": true}}),
        "an asker that reads such a path doesn't say so"
    );
    let odd = PathBuf::from("/home/u").join(crate::odd(b"caf\xe9"));
    let (_dir, path, asked, _) = serving(Duration::ZERO, 3);
    let watching = Request::Watching {
        paths: vec![odd.clone(), PathBuf::from("/home")],
    };
    assert_eq!(
        ask(&path, &watching, SECOND).unwrap_or_else(|error| panic!("it wasn't asked: {error}")),
        Reply::Collects(vec![odd.clone(), PathBuf::from("/home")]),
    );
    assert_eq!(asked.recv().unwrap().1, watching);
    let footprint = Request::Footprint {
        paths: vec![odd.clone()],
    };
    ask(&path, &footprint, SECOND).unwrap_or_else(|error| panic!("it wasn't asked: {error}"));
    assert_eq!(asked.recv().unwrap().1, footprint);
    let leftovers = Request::Leftovers { path: odd.clone() };
    ask(&path, &leftovers, SECOND).unwrap_or_else(|error| panic!("it wasn't asked: {error}"));
    assert_eq!(asked.recv().unwrap().1, leftovers);
    let process = Process {
        exe: Some(odd.join("bin")),
        cwd: Some(odd.clone()),
        files: vec![odd.join("open")],
        maps: vec![odd.join("lib.so")],
        ..Default::default()
    };
    let reply = Reply::Answer(Answer {
        vouched: vec![],
        touching: vec![process],
    });
    let sent = serde_json::to_string(&reply)
        .unwrap_or_else(|error| panic!("an answer naming such paths won't go: {error}"));
    assert_eq!(serde_json::from_str::<Reply>(&sent).unwrap(), reply);
}

#[test]
fn an_asker_may_ask_once_a_second() {
    let (_dir, path, _asked, _) = serving(Duration::from_secs(60), 2);
    ask(&path, &roots(), SECOND).expect("its first ask was refused");
    let refused = ask(&path, &roots(), SECOND).unwrap_err();
    assert!(refused.to_string().contains("too soon"), "{refused}");
}

#[test]
fn each_kind_of_request_waits_its_own_turn() {
    let (_dir, path, _asked, _) = serving(Duration::from_secs(60), 3);
    let watching = Request::Watching {
        paths: vec![PathBuf::from("/home")],
    };
    ask(&path, &roots(), SECOND).expect("its first ask of processes was refused");
    assert_eq!(
        ask(&path, &watching, SECOND).unwrap(),
        Reply::Collects(vec![PathBuf::from("/home")]),
        "a heartbeat isn't held up by asking about processes"
    );
    assert!(
        ask(&path, &watching, SECOND).is_err(),
        "but has its own turn"
    );
}

#[test]
fn a_reply_can_come_later_while_others_are_answered() {
    let (_dir, path, _asked, handed) = serving(Duration::ZERO, 2);
    let collecting = path.clone();
    let collected = std::thread::spawn(move || {
        let collect = Request::Collect {
            path: PathBuf::from("/home"),
            band: Band::NearlyFull,
        };
        ask(&collecting, &collect, Duration::from_secs(10))
    });
    let waiting = handed.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(ask(&path, &roots(), SECOND).unwrap(), Reply::Answer(told()));
    assert!(!collected.is_finished(), "still waiting for its reply");
    waiting.send(&Reply::Collected("reached".to_owned()));
    assert_eq!(
        collected.join().unwrap().unwrap(),
        Reply::Collected("reached".to_owned())
    );
}

#[test]
fn a_request_that_wont_read_is_refused_and_the_server_goes_on() {
    let (_dir, path, _asked, _) = serving(Duration::ZERO, 3);
    let mut stream = UnixStream::connect(&path).unwrap();
    stream.write_all(b"{ not json }\n").unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    assert!(reply.contains("error"), "{reply}");
    let mut endless = UnixStream::connect(&path).unwrap();
    endless.write_all(&vec![b'x'; 200_000]).unwrap_or(());
    drop(endless);
    assert_eq!(ask(&path, &roots(), SECOND).unwrap(), Reply::Answer(told()));
}

// A daemon from before a word was added to a request meets it as this
// one meets a word it doesn't know, and an asker goes by that: refused,
// it asks again without the word, which the account's one turn in a
// moment must still be there for.
#[test]
fn a_word_the_server_doesnt_know_is_refused_before_the_ask_is_counted() {
    let (_dir, path, _asked, _) = serving(Duration::from_secs(60), 2);
    let mut stream = UnixStream::connect(&path).unwrap();
    stream
        .write_all(b"{\"processes\":{\"roots\":[],\"pids\":[],\"later\":true}}\n")
        .unwrap();
    let mut reply = String::new();
    stream.read_to_string(&mut reply).unwrap();
    match serde_json::from_str(&reply).unwrap() {
        Reply::Error(why) => assert!(why.starts_with(WONT_READ), "refused otherwise: {why}"),
        other => panic!("a word the server doesn't know was answered: {other:?}"),
    }
    ask(&path, &roots(), SECOND).expect("the refused ask took the account's turn");
}

#[test]
fn an_asker_that_says_nothing_cant_hold_the_server() {
    let (_dir, path, _asked, _) = serving(Duration::ZERO, 2);
    let _silent = UnixStream::connect(&path).unwrap();
    let waits = Duration::from_secs(5);
    // Held short of the ask's own wait, so a server the silent asker holds
    // nearly as long as the ask waits fails however busy the machine,
    // rather than passing on a stretched bound.
    let started = test_pace::Timed::start().short_of(waits);
    assert_eq!(ask(&path, &roots(), waits).unwrap(), Reply::Answer(told()));
    assert!(
        started.within(Duration::from_secs(3)),
        "the silent one held it: {}",
        started.said(Duration::from_secs(3))
    );
}

/// A guard told to stop while it waits on a reply leaves at once, rather
/// than wait out its patience: the stop is held, blocked in this thread,
/// as the guard holds its own until it takes them between steps.
#[test]
fn an_ask_waiting_on_its_reply_gives_up_once_a_stop_waits() {
    let (_dir, path, _asked, handed) = serving(Duration::ZERO, 1);
    // SAFETY: a set made on the stack, filled by sigemptyset before use;
    // the stop is blocked and sent to this thread alone.
    let stops = unsafe {
        let mut stops = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&raw mut stops);
        libc::sigaddset(&raw mut stops, libc::SIGTERM);
        libc::pthread_sigmask(libc::SIG_BLOCK, &raw const stops, std::ptr::null_mut());
        libc::pthread_kill(libc::pthread_self(), libc::SIGTERM);
        stops
    };
    let collect = Request::Collect {
        path: PathBuf::from("/home"),
        band: Band::NearlyFull,
    };
    let started = std::time::Instant::now();
    let asked = ask(&path, &collect, Duration::from_secs(10));
    let took = started.elapsed();
    // SAFETY: takes the stop sent above, so it ends nothing once unblocked.
    unsafe {
        let mut taken = 0;
        libc::sigwait(&raw const stops, &raw mut taken);
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &raw const stops, std::ptr::null_mut());
    }
    drop(handed);
    let error = asked.unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Interrupted, "{error}");
    assert!(took < Duration::from_secs(2), "it waited {took:?}");
}

#[test]
fn no_server_is_an_error_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("socket");
    ask(&path, &roots(), SECOND).expect_err("answered with no server");
}

#[test]
fn a_stale_socket_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("socket");
    drop(Server::bind(&path, Duration::ZERO).unwrap());
    Server::bind(&path, Duration::ZERO).expect("the stale socket kept it from binding");
}
