//! Taking a build, proved against stand-ins for nix, in a store, links
//! and profiles of a test's own.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use tokio::sync::{mpsc, watch};

use super::started::Started;
use super::*;
use crate::link::starts::Unsent;
use crate::wire::{Reply, Request, Response};

/// A machine's places for taking builds, in a folder of the test's own,
/// with how many times its node was asked to restart.
struct Stood {
    dir: tempfile::TempDir,
    given: Given,
    restarts: Arc<AtomicUsize>,
}

impl Stood {
    /// What its stand-ins for nix were asked, a line each.
    fn asked_of_nix(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.path().join("asked"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// A build in its store named `name`, holding a mycelium to run
    /// where `runs`.
    fn build(&self, name: &str, runs: bool) -> PathBuf {
        let path = self.given.store.join(name);
        std::fs::create_dir_all(path.join("bin")).expect("the build is made");
        if runs {
            crate::stand_in::program(&path.join("bin/mycelium"), "#!/bin/sh\n");
        }
        path
    }

    /// What its link names.
    fn linked(&self) -> Option<PathBuf> {
        std::fs::read_link(self.given.links.join(pointed::LINK)).ok()
    }

    /// Its `taken` fact.
    fn fact(&self) -> Option<Value> {
        last(&self.given.kept)
    }
}

/// A machine's places, with stand-ins for nix that say what they were
/// asked: its `nix-store` fetches any path but one naming `unfetched`,
/// and its `nix` finds any signed but one naming `unsigned`, each
/// refusing in words of its own. Its `nix` describes a path naming
/// `added` as content-addressed, as an older nix writes it, and any
/// other as signed, as a newer one does.
fn stood() -> Stood {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = |name: &str| dir.path().join(name);
    let asked = at("asked").display().to_string();
    crate::stand_in::program(
        &at("nix-store"),
        &format!(
            "#!/bin/sh\necho \"nix-store $*\" >> '{asked}'\ncase \"$*\" in *unfetched*) \
             echo 'warning: trying the cache' >&2; \
             echo \"error: path '$2' is required, but there is no substituter that can \
             build it\" >&2; exit 1;; esac\n"
        ),
    );
    crate::stand_in::program(
        &at("nix"),
        &format!(
            "#!/bin/sh\necho \"nix $*\" >> '{asked}'\ncase \"$*\" in *unsigned*) \
             echo \"error: path '$6' is untrusted\" >&2; exit 1;; \
             path-info*added*) printf '[{{\"path\":\"%s\",\"narHash\":\"sha256-AAAA\",\
             \"ca\":\"fixed:r:sha256:1b\"}}]\\n' \"$3\";; \
             path-info*) printf '{{\"%s\":{{\"narHash\":\"sha256-AAAA\",\"ca\":null,\
             \"signatures\":[\"cache.example:c2ln\"]}}}}\\n' \"$3\";; esac\n"
        ),
    );
    for folder in ["store", "asks", "profiles"] {
        std::fs::create_dir(at(folder)).expect("a folder is made");
    }
    let restarts = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&restarts);
    let given = Given {
        store: at("store"),
        realise: at("nix-store"),
        verify: at("nix"),
        links: at("links"),
        kept: at("taken.json"),
        // Its image's own mycelium, which is no build of its store.
        runs: at("mycelium"),
        harness: harness::Places {
            asks: at("asks"),
            profiles: at("profiles"),
        },
        restart: Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
        busy: Arc::default(),
    };
    Stood {
        dir,
        given,
        restarts,
    }
}

/// A take of mycelium at `path`.
fn mycelium_at(path: &Path) -> Take {
    Take {
        kind: Kind::Mycelium,
        path: path.to_owned(),
    }
}

#[test]
fn a_kind_is_mycelium_or_harness_and_nothing_else() {
    assert_eq!("mycelium".parse(), Ok(Kind::Mycelium));
    assert_eq!("harness".parse(), Ok(Kind::Harness));
    assert_eq!(
        "kernel".parse::<Kind>(),
        Err("a build's kind is mycelium or harness, not kernel".to_owned())
    );
    assert_eq!(
        serde_json::to_value(Kind::Harness).expect("a kind writes"),
        json!("harness"),
        "a kind crosses as its word"
    );
}

#[test]
fn only_an_entry_of_the_store_is_a_path_to_take() {
    let store = Path::new("/nix/store");
    assert_eq!(checked(store, Path::new("/nix/store/abc-mycelium")), Ok(()));
    for other in [
        "/tmp/abc-mycelium",
        "/nix/store",
        "/nix/store/abc-mycelium/bin/mycelium",
        "/nix/store/../../tmp/abc-mycelium",
        "nix/store/abc-mycelium",
    ] {
        assert_eq!(
            checked(store, Path::new(other)),
            Err(format!(
                "{other} is no path of /nix/store, so it isn't taken"
            )),
            "{other}"
        );
    }
}

#[tokio::test]
async fn a_signed_build_of_mycelium_is_pointed_at_and_restarted_on() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    std::fs::create_dir(&tern.given.links).expect("its links");
    std::os::unix::fs::symlink(&before, tern.given.links.join(pointed::LINK)).expect("its link");
    let path = tern.build("bbb-mycelium", true);

    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(said["ended"], "restarting", "it answers that it restarts");
    assert_eq!(said["kind"], "mycelium");
    assert_eq!(said["path"], json!(path));
    assert_eq!(
        tern.asked_of_nix(),
        [
            format!("nix-store --realise {}", path.display()),
            format!(
                "nix store verify --sigs-needed 1 --recursive {}",
                path.display()
            ),
            format!("nix path-info --json {}", path.display()),
        ],
        "the path is fetched, checked as signed, then asked what it is, with no key of \
         the ask's"
    );
    assert_eq!(
        tern.linked(),
        Some(path.clone()),
        "its link names the build"
    );
    assert_eq!(
        pointed::read(&tern.given.links),
        Ok(Some(pointed::Was {
            was: Some(before),
            path,
            starts: 0,
        })),
        "what it named before is recorded beside it"
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        1,
        "its node is asked to restart"
    );
    assert_eq!(tern.fact(), None, "how it ended is the new build's to say");
}

#[tokio::test]
async fn an_unsigned_build_is_refused_in_nixs_words_and_nothing_is_pointed() {
    let tern = stood();
    let unsigned = tern.build("ccc-unsigned-mycelium", true);
    assert_eq!(
        here(&tern.given, &mycelium_at(&unsigned)).await,
        Err(format!(
            "nix couldn't find signed {0}: error: path '{0}' is untrusted",
            unsigned.display()
        )),
        "nix's own words say why"
    );
    let unfetched = tern.given.store.join("ddd-unfetched-mycelium");
    assert_eq!(
        here(&tern.given, &mycelium_at(&unfetched)).await,
        Err(format!(
            "nix couldn't fetch {0}: warning: trying the cache\nerror: path '{0}' is required, \
             but there is no substituter that can build it",
            unfetched.display()
        )),
        "a path its cache doesn't hold is refused as nix says it"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(pointed::read(&tern.given.links), Ok(None));
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "nor its node restarted"
    );
}

#[tokio::test]
async fn a_build_anyone_could_have_added_is_refused_though_nix_asks_it_no_signature() {
    let tern = stood();
    let added = tern.build("ggg-added-mycelium", true);
    assert_eq!(
        here(&tern.given, &mycelium_at(&added)).await,
        Err(format!(
            "{} is content-addressed, which nix takes unsigned from anyone who can add to \
             its store, so it isn't taken",
            added.display()
        )),
        "a path named by its own content proves no signer"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

#[test]
fn a_build_is_signed_only_where_nix_describes_one_path_that_isnt_content_addressed() {
    let path = Path::new("/nix/store/hhh-mycelium");
    for signed in [
        json!([{"path": path, "narHash": "sha256-AAAA", "signatures": ["cache.example:c2ln"]}]),
        json!({"/nix/store/hhh-mycelium": {"narHash": "sha256-AAAA", "ca": null}}),
        json!({"version": 2, "info": {"hhh-mycelium": {"narHash": "sha256-AAAA"}}}),
    ] {
        assert_eq!(
            super::signed(path, signed.to_string().as_bytes()),
            Ok(()),
            "{signed}"
        );
    }
    let content_addressed = json!({"/nix/store/hhh-mycelium": {
        "narHash": "sha256-AAAA",
        "ca": {"method": "nar", "hash": "sha256-AAAA"},
    }});
    assert!(
        super::signed(path, content_addressed.to_string().as_bytes())
            .is_err_and(|why| why.contains("is content-addressed")),
        "however nix writes what addresses it"
    );
    for unread in [
        "",
        "[]",
        "{}",
        "error",
        r#"[{"narHash": "a"}, {"narHash": "b"}]"#,
    ] {
        assert_eq!(
            super::signed(path, unread.as_bytes()),
            Err(
                "nix described /nix/store/hhh-mycelium as nothing that says whether it is \
                 content-addressed, so it isn't known to be signed and isn't taken"
                    .to_owned()
            ),
            "{unread}"
        );
    }
}

#[tokio::test]
async fn a_path_outside_the_store_is_refused_before_nix_runs() {
    let tern = stood();
    let outside = tern.dir.path().join("eee-mycelium");
    let refused = here(&tern.given, &mycelium_at(&outside)).await;
    assert_eq!(
        refused,
        Err(format!(
            "{} is no path of {}, so it isn't taken",
            outside.display(),
            tern.given.store.display()
        ))
    );
    assert_eq!(tern.asked_of_nix(), [""; 0], "nix is asked nothing");
}

#[tokio::test]
async fn a_build_holding_no_mycelium_isnt_taken_as_mycelium() {
    let tern = stood();
    let path = tern.build("fff-harness", false);
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "{} holds no bin/mycelium to run, so it isn't taken as mycelium",
            path.display()
        ))
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_build_waits_while_the_one_taken_last_proves_itself() {
    let tern = stood();
    let first = tern.build("ggg-mycelium", true);
    let second = tern.build("hhh-mycelium", true);
    here(&tern.given, &mycelium_at(&first))
        .await
        .expect("the first is taken");
    assert_eq!(
        here(&tern.given, &mycelium_at(&second)).await,
        Err(format!(
            "the build taken last, {}, hasn't proved itself yet, so {} waits: ask again once \
             the `taken` fact says how that ended",
            first.display(),
            second.display()
        ))
    );
    assert_eq!(tern.linked(), Some(first), "the link stays on the first");
}

/// A machine whose link a take pointed at the build `name` from the
/// build before, as its node starts again, as that build. Pointed
/// without nix, so a test of a wait runs no program on a paused clock.
fn restarted_on(name: &str) -> (Stood, PathBuf, PathBuf) {
    let mut tern = stood();
    let before = tern.build("iii-mycelium", true);
    std::fs::create_dir(&tern.given.links).expect("its links");
    std::os::unix::fs::symlink(&before, tern.given.links.join(pointed::LINK)).expect("its link");
    let path = tern.build(name, true);
    pointed::point(&tern.given.links, &path).expect("its link is pointed");
    tern.given.runs = path.join("bin/mycelium");
    (tern, before, path)
}

#[tokio::test]
async fn a_build_whose_health_passes_stands_and_says_it_took() {
    let (tern, _, path) = restarted_on("jjj-mycelium");
    let Started::Proving(was) = started::started(&tern.given) else {
        panic!("its first start proves it");
    };
    assert_eq!(
        pointed::read(&tern.given.links).map(|was| was.map(|was| was.starts)),
        Ok(Some(1)),
        "its start is counted in the record"
    );
    let taken = started::prove(&tern.given, &was, async { Ok(()) }).await;
    assert_eq!(taken.ended, "took");
    assert_eq!(tern.linked(), Some(path.clone()), "its link stays");
    assert_eq!(
        pointed::read(&tern.given.links),
        Ok(None),
        "the record is let go"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["kind"], &fact["path"], &fact["ended"]),
        (&json!("mycelium"), &json!(path), &json!("took")),
        "its `taken` fact says it took: {fact}"
    );
    assert_eq!(fact.get("why"), None);
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "a later start finds nothing to prove"
    );
}

// Paused, so the two minutes a health has to pass are waited on no clock.
#[tokio::test(start_paused = true)]
async fn a_build_whose_health_fails_or_never_answers_is_pointed_back() {
    for (health, why) in [
        (
            Some("no node answers at work.sock"),
            "its health failed: no node answers at work.sock",
        ),
        (None, "its health didn't pass within 120s of its start"),
    ] {
        let (tern, before, path) = restarted_on("kkk-mycelium");
        let Started::Proving(was) = started::started(&tern.given) else {
            panic!("its first start proves it");
        };
        let restarts = tern.restarts.load(Ordering::SeqCst);
        let asked = async {
            match health {
                Some(why) => Err(why.to_owned()),
                None => std::future::pending().await,
            }
        };
        started::settle(&tern.given, &was, asked).await;
        assert_eq!(
            tern.linked(),
            Some(before),
            "its link names the build before"
        );
        assert_eq!(
            pointed::read(&tern.given.links),
            Ok(None),
            "the record is let go"
        );
        let fact = tern.fact().expect("its fact is kept");
        assert_eq!(
            (&fact["path"], &fact["ended"], &fact["why"]),
            (&json!(path), &json!("pointed back"), &json!(why)),
            "its `taken` fact says it was pointed back, and why: {fact}"
        );
        assert_eq!(
            tern.restarts.load(Ordering::SeqCst),
            restarts + 1,
            "its node is asked to restart, on the build before"
        );
    }
}

#[test]
fn a_build_started_a_second_time_before_it_proved_itself_is_pointed_back() {
    let (tern, before, path) = restarted_on("lll-mycelium");
    assert!(
        matches!(started::started(&tern.given), Started::Proving(_)),
        "its first start proves it"
    );
    // It crashed before its health passed, and is started again.
    let Started::PointedBack(taken) = started::started(&tern.given) else {
        panic!("its second start points back");
    };
    assert_eq!(taken.ended, "pointed back");
    assert_eq!(
        taken.why.as_deref(),
        Some("it was started 2 times before its health passed, so it crashed or was stopped first")
    );
    assert_eq!(
        tern.linked(),
        Some(before),
        "its link names the build before"
    );
    assert_eq!(
        tern.fact().map(|fact| fact["path"].clone()),
        Some(json!(path)),
        "its `taken` fact names the build that didn't stand"
    );
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "the build before starts with nothing to prove"
    );
}

#[test]
fn a_node_started_as_another_build_than_the_one_taken_points_back_and_runs_on() {
    let (mut tern, before, path) = restarted_on("nnn-mycelium");
    // What starts its node reads no link, so it starts the build before.
    let runs = before.join("bin/mycelium");
    tern.given.runs.clone_from(&runs);
    assert_eq!(
        started::started(&tern.given),
        Started::Standing,
        "it runs on as the build it is, with nothing to prove"
    );
    assert_eq!(
        tern.linked(),
        Some(before),
        "its link names the build before"
    );
    assert_eq!(
        pointed::read(&tern.given.links),
        Ok(None),
        "the record is let go"
    );
    let fact = tern.fact().expect("its fact is kept");
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&json!(path), &json!("pointed back")),
        "its `taken` fact never says a build it doesn't run took: {fact}"
    );
    assert_eq!(
        fact["why"],
        json!(format!(
            "its node was started as {}, not as the build taken, so what starts it doesn't \
             start what its link names",
            runs.display()
        ))
    );
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "and isn't restarted"
    );
}

#[tokio::test]
async fn a_machine_with_no_link_before_is_pointed_back_to_none() {
    let mut tern = stood();
    let path = tern.build("mmm-mycelium", true);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    tern.given.runs = path.join("bin/mycelium");
    assert!(matches!(started::started(&tern.given), Started::Proving(_)));
    assert!(matches!(
        started::started(&tern.given),
        Started::PointedBack(_)
    ));
    assert_eq!(
        tern.linked(),
        None,
        "its link is taken away, so its unit starts its image's own mycelium"
    );
}

#[tokio::test]
async fn a_nodes_own_health_is_its_socket_answering_its_machines_and_sessions() {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("work.sock");
    assert!(
        started::answers(socket.clone())
            .await
            .is_err_and(|why| why.starts_with("no node answers at")),
        "no node there fails it"
    );
    let listener = tokio::net::UnixListener::bind(&socket).expect("a node listens");
    let node = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("it is asked");
        let (reading, mut writing) = stream.into_split();
        let mut lines = BufReader::new(reading).lines();
        let mut asked = Vec::new();
        while let Some(line) = lines.next_line().await.expect("it reads") {
            let request: Request = serde_json::from_str(&line).expect("a request");
            let reply: Reply = match &request {
                Request::Machines => Ok(Response::Machines(Vec::new())),
                Request::Sessions => Ok(Response::Sessions(Vec::new())),
                other => Err(format!("{other:?} isn't its health")),
            };
            asked.push(request);
            let mut said = serde_json::to_vec(&reply).expect("a reply");
            said.push(b'\n');
            writing.write_all(&said).await.expect("it answers");
        }
        asked
    });
    assert_eq!(started::answers(socket).await, Ok(()));
    assert_eq!(
        node.await.expect("the node ends"),
        [Request::Machines, Request::Sessions],
        "it is asked what `mycelium health` asks"
    );
}

/// A machine's places with its harness's profile naming the build
/// `before`, and a build to take.
fn with_a_harness() -> (Stood, PathBuf, PathBuf) {
    let tern = stood();
    let before = tern.build("nnn-harness", false);
    let path = tern.build("ooo-harness", false);
    std::os::unix::fs::symlink(&before, tern.given.harness.profiles.join(harness::NAME))
        .expect("its profile");
    (tern, before, path)
}

#[tokio::test(start_paused = true)]
async fn a_harness_is_asked_of_its_unit_and_taken_once_its_profile_resolves() {
    let (tern, _, path) = with_a_harness();
    let places = &tern.given.harness;
    harness::write(places, &path).expect("the ask is written");
    let ask = places.asks.join("node-harness");
    assert_eq!(
        std::fs::read_to_string(&ask).ok(),
        Some(format!("{}\n", path.display())),
        "the ask is the path alone, a line, under the profile's name"
    );
    assert_eq!(
        std::fs::read_dir(&places.asks).expect("its asks").count(),
        1,
        "nothing is left beside it"
    );
    let (tells, mut moved) = mpsc::unbounded_channel();
    let waiting = harness::taken(places, &path, &mut moved, harness::TAKEN_WITHIN);
    tokio::pin!(waiting);
    assert!(
        futures_now(&mut waiting).is_none(),
        "it waits while the profile names the build before"
    );
    // The unit takes the ask away and moves the profile.
    std::fs::remove_file(&ask).expect("the ask is read");
    let profile = places.profiles.join(harness::NAME);
    std::fs::remove_file(&profile).expect("the profile moves");
    std::os::unix::fs::symlink(&path, &profile).expect("the profile moves");
    tells.send(()).expect("the watch tells it");
    assert_eq!(
        waiting.await,
        Ok(()),
        "it is taken once the profile resolves"
    );
}

/// What `future` has answered by now, polled once.
fn futures_now<F: Future + Unpin>(future: &mut F) -> Option<F::Output> {
    use std::task::{Context, Poll, Waker};
    match std::pin::Pin::new(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

// Paused, so the minute the unit has is waited on no clock.
#[tokio::test(start_paused = true)]
async fn a_harness_its_unit_refuses_or_never_reads_says_which() {
    let (tern, before, path) = with_a_harness();
    let places = &tern.given.harness;
    let ask = places.asks.join("node-harness");
    let (_tells, mut moved) = mpsc::unbounded_channel();

    harness::write(places, &path).expect("the ask is written");
    assert_eq!(
        harness::taken(places, &path, &mut moved, harness::TAKEN_WITHIN).await,
        Err(format!(
            "nothing read the ask at {} within 60s, so the harness still names {} and the ask \
             is taken away: is the unit that takes asks, node-harness-take, there?",
            ask.display(),
            before.display()
        )),
        "an ask nothing read is said as that"
    );
    assert!(
        !ask.exists(),
        "and taken away, so nothing moves unasked later"
    );

    harness::write(places, &path).expect("the ask is written");
    // The unit reads it and refuses: the ask goes, the profile stays.
    std::fs::remove_file(&ask).expect("the ask is read");
    assert_eq!(
        harness::taken(places, &path, &mut moved, harness::TAKEN_WITHIN).await,
        Err(format!(
            "the harness's unit read the ask and left the harness naming {}, so it refused {}: \
             its journal says why, as `node-harness-take: refused`",
            before.display(),
            path.display()
        )),
        "an ask read with the profile left is the unit's refusal, never a bare timeout"
    );
    assert_eq!(tern.fact(), None, "nothing is kept of a take refused");
}

#[test]
fn how_a_take_ended_is_kept_whole_and_read_as_the_fact() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("state").join("taken.json");
    assert_eq!(last(&kept), None, "unknown before any take ended");
    let take = Take {
        kind: Kind::Harness,
        path: "/nix/store/ppp-harness".into(),
    };
    let taken = Taken::now(&take, TOOK, None);
    keep(&kept, &taken);
    assert_eq!(last(&kept), Some(taken.value()), "then as it was kept");
    assert_eq!(
        taken.value(),
        json!({"kind": "harness", "path": "/nix/store/ppp-harness", "ended": "took",
            "at": taken.at}),
        "its kind, its path, how it ended and when"
    );
    std::fs::write(&kept, "{\"kind\": \"harness\"}").expect("written");
    assert_eq!(last(&kept), None, "what says no ending is no fact");
}

/// What tern's asker is answered for a take of mycelium kestrel `said`
/// this to, kestrel's `taken` fact being `before` and then, once told
/// it moved, each of `then` in turn.
async fn answered(
    said: Result<Reply, Unsent>,
    before: Option<Value>,
    then: Vec<Option<Value>>,
) -> Reply {
    let take = mycelium_at(Path::new("/nix/store/qqq-mycelium"));
    let (tells, moved) = watch::channel(0_u64);
    let fact = std::sync::Mutex::new(before.clone());
    let then = std::sync::Mutex::new(then.into_iter());
    let taken = || {
        // Each read past the first is one the watch woke: the fact has
        // moved on to the next it says.
        let now = fact.lock().expect("the fact").clone();
        if let Some(next) = then.lock().expect("what follows").next() {
            *fact.lock().expect("the fact") = next;
            tells.send_modify(|moved| *moved += 1);
        }
        now
    };
    asked::outcome(("kestrel", &take), said, before, moved, taken).await
}

/// A `taken` fact of the build asked, ended as `ended` at `at`.
fn fact(ended: &str, at: &str) -> Value {
    json!({"kind": "mycelium", "path": "/nix/store/qqq-mycelium", "ended": ended, "at": at})
}

#[tokio::test(start_paused = true)]
async fn the_asker_of_a_restarting_machine_is_answered_by_its_fact_once_it_moves() {
    let restarting = || Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
    let other = json!({"kind": "mycelium", "path": "/nix/store/rrr-mycelium", "ended": "took",
        "at": "11:00"});
    assert_eq!(
        answered(
            restarting(),
            Some(other.clone()),
            vec![Some(other.clone()), None, Some(fact("took", "12:01"))]
        )
        .await,
        Ok(Response::Taken(fact("took", "12:01"))),
        "a fact of another build, and none while its link is down, are waited past"
    );
    assert_eq!(
        answered(
            restarting(),
            Some(fact("took", "09:00")),
            vec![
                Some(fact("took", "09:00")),
                Some(fact("pointed back", "12:02"))
            ]
        )
        .await,
        Ok(Response::Taken(fact("pointed back", "12:02"))),
        "the same build taken before isn't read as this take's ending"
    );
    let dropped = Unsent {
        why: "the link to kestrel dropped before it answered".to_owned(),
        sent: true,
    };
    assert_eq!(
        answered(Err(dropped), None, vec![None, Some(fact("took", "12:03"))]).await,
        Ok(Response::Taken(fact("took", "12:03"))),
        "a link that dropped before its answer is one restarting, so the fact answers"
    );
}

// Paused, so the five minutes a link has to return are waited on no clock.
#[tokio::test(start_paused = true)]
async fn the_asker_is_told_a_link_isnt_back_after_five_minutes() {
    let restarting = Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
    assert_eq!(
        answered(restarting, None, vec![None]).await,
        Err(
            "kestrel said it restarts on /nix/store/qqq-mycelium, and its link isn't back to \
             say how that ended after 300s; its `taken` fact says once it is"
                .to_owned()
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_refusal_and_a_harness_taken_are_answered_as_the_machine_said_them() {
    let took = json!({"kind": "harness", "path": "/nix/store/qqq-mycelium", "ended": "took",
        "at": "12:00"});
    assert_eq!(
        answered(Ok(Ok(Response::Taken(took.clone()))), None, Vec::new()).await,
        Ok(Response::Taken(took)),
        "an ending said is the answer"
    );
    let refused = "kestrel takes a build only when asked over a link its key proved";
    assert_eq!(
        answered(Ok(Err(refused.to_owned())), None, Vec::new()).await,
        Err(refused.to_owned()),
        "a refusal is answered at once"
    );
    let unsent = Unsent {
        why: "no link reaches kestrel now".to_owned(),
        sent: false,
    };
    assert_eq!(
        answered(Err(unsent), None, Vec::new()).await,
        Err("no link reaches kestrel now".to_owned()),
        "a take never sent waits on nothing"
    );
}
