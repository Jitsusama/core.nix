//! Taking a build, proved against stand-ins for nix, in a store, links
//! and profiles of a test's own.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use rustix::fs::{Mode, OFlags};
use serde_json::json;

use places::{HASH, Stood, entry, stood};

use super::*;

mod asking;
mod floor;
mod linking;
mod needing;
mod on_trial;
mod owning;
mod passing;
mod pi;
mod places;
mod proving;
mod rooting;
mod signing;
mod staying;
mod swapping;
mod telling;
mod unproved;
mod went;

/// How long a test waits for what should come.
const PATIENCE: Duration = Duration::from_secs(10);

/// Takes `take` on `given`'s machine as one a machine beside it passed
/// on.
async fn passed_here(given: &Given, take: &Take) -> Result<Value, String> {
    // As the kind that claims least: nothing here may rest on a
    // machine having vouched. The node's tests hand each kind through
    // its socket, and those of `stood` one a machine vouched for.
    here_as_passed(given, take, Passed::Unknown).await
}

/// What a path spelled as no store path is is refused with.
fn unspelled(path: &str) -> String {
    format!(
        "{path} is spelled as no store path is, so it isn't taken: one is a folder and, below \
         it, a name of 32 letters of nix's hash, a dash, and letters, digits and + - . _ ? ="
    )
}

/// A take of mycelium at `path`.
fn mycelium_at(path: &Path) -> Take {
    Take {
        kind: Kind::Mycelium,
        path: path.to_owned(),
        onward: Onward::No,
        named: false,
    }
}

#[test]
fn a_kind_is_mycelium_harness_or_pi_and_nothing_else() {
    assert_eq!("mycelium".parse(), Ok(Kind::Mycelium));
    assert_eq!("harness".parse(), Ok(Kind::Harness));
    assert_eq!(
        "kernel".parse::<Kind>(),
        Err("a build's kind is mycelium, harness or pi, not kernel".to_owned())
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
    let named = format!("/nix/store/{HASH}-mycelium-1.0+a_b?c=d");
    assert_eq!(checked(store, Path::new(&named)), Ok(()));
    let elsewhere = format!("/tmp/{HASH}-mycelium");
    assert_eq!(
        checked(store, Path::new(&elsewhere)),
        Err(format!(
            "{elsewhere} is no path of /nix/store, so it isn't taken"
        ))
    );
    assert_eq!(
        spelled(Path::new(&elsewhere)),
        Ok(()),
        "which store it is an entry of is the machine taking it's to say"
    );
}

#[test]
fn a_path_spelled_as_no_store_path_is_isnt_taken_nor_one_nix_reads_more_into() {
    for other in [
        "/nix/store".to_owned(),
        "/nix/store/abc-mycelium".to_owned(),
        format!("/nix/store/{HASH}-"),
        format!("/nix/store/{HASH}mycelium"),
        format!("/nix/store/{}-mycelium", HASH.replace('0', "e")),
        format!("/nix/store/{HASH}-mycelium/bin/mycelium"),
        format!("/nix/store/{HASH}-mycelium/{HASH}-mycelium"),
        format!("/{HASH}-mycelium"),
        format!("/nix/store/{HASH}-mycelium/"),
        format!("/nix/store/../../tmp/{HASH}-mycelium"),
        format!("/nix/store/./{HASH}-mycelium"),
        format!("/nix//store/{HASH}-mycelium"),
        format!("nix/store/{HASH}-mycelium"),
        // An output of a derivation, which nix would build.
        format!("/nix/store/{HASH}-mycelium.drv!out"),
        // Words a machine's dialler reads as its key being turned away.
        format!("/nix/store/{HASH}-x Permission denied (publickey)"),
        format!("/nix store/{HASH}-mycelium"),
        format!("/nix/store/{HASH}-mycelium\ntook"),
    ] {
        for refused in [
            spelled(Path::new(&other)),
            checked(Path::new("/nix/store"), Path::new(&other)),
        ] {
            assert_eq!(refused, Err(unspelled(&other)), "{other}");
        }
    }
}

#[test]
fn a_derivation_is_no_build_to_take_since_nix_would_build_it() {
    let derivation = format!("/nix/store/{HASH}-mycelium.drv");
    for refused in [
        spelled(Path::new(&derivation)),
        checked(Path::new("/nix/store"), Path::new(&derivation)),
    ] {
        assert_eq!(
            refused,
            Err(format!(
                "{derivation} is a derivation, which nix would build, and a take builds \
                 nothing, so it isn't taken"
            ))
        );
    }
}

#[tokio::test]
async fn a_signed_build_of_mycelium_is_pointed_at_and_restarted_on() {
    let tern = stood();
    let before = tern.build("aaa-mycelium", true);
    let links = tern.links().to_owned();
    std::os::unix::fs::symlink(&before, links.join(pointed::LINK)).expect("its link");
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
            format!(
                "nix-store --add-root {} --realise {}",
                links.join("mycelium.fetched").display(),
                path.display()
            ),
            signing::asked_by_key(&path),
            needing::ASKED_OF_THE_SYSTEM.to_owned(),
            format!(
                "nix store verify --sigs-needed 1 --recursive {}",
                path.display()
            ),
            format!("nix path-info --json {}", path.display()),
            format!(
                "nix-store --add-root {} --realise {}",
                links.join("mycelium.before").display(),
                before.display()
            ),
            format!(
                "nix-store --add-root {} --realise {}",
                links.join("mycelium.taken").display(),
                path.display()
            ),
        ],
        "the path is fetched and held while it is checked: as signed by the node's own key \
         and no key of the machine's own, with all it needs by a key nix trusts, since \
         nix can't say what this machine's system holds, and asked what it is, with no \
         key of the ask's. Only then are the build its link names and the build itself \
         held as the node's"
    );
    assert_eq!(
        tern.linked(),
        Some(path.clone()),
        "its link names the build"
    );
    assert_eq!(
        pointed::read(&tern.given.links),
        Some(pointed::Was {
            was: Some(before),
            path,
            started: false,
            linked: false,
            onward: Onward::No,
            stray: None,
        }),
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
    let unfetched = tern.path("ddd-unfetched-mycelium");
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
    assert_eq!(pointed::read(&tern.given.links), None);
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
    for described in [
        json!([{"path": path, "narHash": "sha256-AAAA", "signatures": ["cache.example:c2ln"]}]),
        json!({"/nix/store/hhh-mycelium": {"narHash": "sha256-AAAA", "ca": null}}),
        json!({"version": 2, "info": {"hhh-mycelium": {"narHash": "sha256-AAAA"}}}),
    ] {
        assert_eq!(
            signed(path, described.to_string().as_bytes()),
            Ok(()),
            "{described}"
        );
    }
    let content_addressed = json!({"/nix/store/hhh-mycelium": {
        "narHash": "sha256-AAAA",
        "ca": {"method": "nar", "hash": "sha256-AAAA"},
    }});
    assert!(
        signed(path, content_addressed.to_string().as_bytes())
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
            signed(path, unread.as_bytes()),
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
    let outside = tern.dir.path().join(entry("eee-mycelium"));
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
async fn a_build_is_asked_what_it_knows_in_the_nodes_own_realm() {
    let tern = stood();
    let path = tern.build("fff-asks-its-realm", false);
    // A build from before the acts were listed with no realm said: it
    // says them only where its environment names a realm, which a node
    // given its realm by flag doesn't hold.
    crate::stand_in::program(
        &path.join("bin/mycelium"),
        "#!/bin/sh\n[ \"$MYCELIUM_REALM\" = work ] || exit 64\necho 'frame Take'\n",
    );
    assert_eq!(
        floor::taken_restarting(&tern.given, &mycelium_at(&path)).await,
        Ok(()),
        "the node names its own realm as it asks, so the build answers and is taken"
    );
    assert_eq!(tern.linked(), Some(path));
}

#[tokio::test]
async fn a_mycelium_that_knows_no_take_isnt_taken_since_it_could_never_point_back() {
    let tern = stood();
    let path = tern.build("fff-older-mycelium", false);
    let refused = Err(format!(
        "{}'s bin/mycelium doesn't say it takes builds, as `mycelium ssh --acts` naming \
         `frame Take` does, so it could neither prove itself nor point back, and isn't taken \
         as mycelium",
        path.display()
    ));
    for older in [
        "#!/bin/sh\necho 'frame Taken'\necho 'frame Run'\n",
        "#!/bin/sh\necho 'frame Take'\nexit 2\n",
    ] {
        crate::stand_in::program(&path.join("bin/mycelium"), older);
        assert_eq!(
            here(&tern.given, &mycelium_at(&path)).await,
            refused,
            "{older}"
        );
    }
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(pointed::read(&tern.given.links), None);
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
    assert!(
        crate::ssh::acts().iter().any(|act| act == TAKES),
        "this build says what it asks a build it takes to say"
    );
}

#[tokio::test]
async fn a_link_that_cant_be_pointed_leaves_no_record_of_a_take() {
    let tern = stood();
    let path = tern.build("fff-mycelium", true);
    // A folder that holds something sits where the link is, so no link
    // can be moved over it.
    let stuck = tern.links().join(pointed::LINK);
    std::fs::create_dir_all(stuck.join("kept")).expect("a folder in the way");
    assert!(
        here(&tern.given, &mycelium_at(&path))
            .await
            .is_err_and(|why| why.contains("couldn't be pointed at")),
        "the take is refused"
    );
    assert!(
        std::fs::symlink_metadata(tern.given.links.join("mycelium.was")).is_err(),
        "nothing is left to say a take waits, so a later take isn't refused for it"
    );
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(&stuck).expect("the way is cleared");
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken once the link can be pointed");
    assert_eq!(tern.linked(), Some(path));
}

#[tokio::test]
async fn a_take_under_way_holds_its_turn_so_a_second_waits() {
    let tern = stood();
    let held = tern.dir.path().join("held");
    let made = std::process::Command::new("mkfifo")
        .arg(&held)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a fifo is made");
    let path = tern.build("slow-mycelium", true);
    let (given, take) = (tern.given.clone(), mycelium_at(&path));
    let taking = tokio::spawn(async move { here(&given, &take).await });
    // Opening the fifo to write waits until its nix is fetching.
    let opened = held.clone();
    let mut opening = tokio::task::spawn_blocking(move || {
        std::fs::OpenOptions::new()
            .write(true)
            .open(opened)
            .expect("the fifo is opened")
    });
    let Ok(fetching) = tokio::time::timeout(PATIENCE, &mut opening).await else {
        // A take refused before it fetches never reads the fifo, and a
        // runtime waits for its opener as it ends. Both of the fifo's
        // ends opened at once wait on nobody and let the opener go,
        // where an open to read alone would wait in its turn on a nix
        // that came late and left; the name is taken away before they
        // close, so nothing opens it after.
        let both = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let freed = rustix::fs::open(held.as_path(), both, Mode::empty()).expect("both ends open");
        std::fs::remove_file(&held).expect("the fifo's name is taken away");
        drop(opening.await.expect("the opener ends"));
        drop(freed);
        panic!("its nix was fetching within {PATIENCE:?}, and it wasn't");
    };
    let fetching = fetching.expect("its nix is fetching");
    assert!(
        tern.given.busy.try_lock().is_err(),
        "the take under way holds its turn"
    );
    drop(fetching);
    tokio::time::timeout(PATIENCE, taking)
        .await
        .expect("the take ends within the rig's patience once its nix is let go")
        .expect("the take ends")
        .expect("the build is taken");
    assert!(
        tern.given.busy.try_lock().is_ok(),
        "and gives it up once it ends"
    );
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
    assert!(
        !tern
            .asked_of_nix()
            .iter()
            .any(|asked| asked.contains("hhh-mycelium")),
        "and nix is asked nothing of the second"
    );
}

// DU4LUY's finding on the take (76c616a1): a take of the build a node
// already runs by its link pointed the link at it again, restarted
// the node and stood it trial, for nothing. A machine that follows a
// record of builds asks that each time it reads one.
#[tokio::test]
async fn a_take_of_the_build_a_node_runs_by_its_link_took_already() {
    let mut tern = stood();
    let path = tern.build("jjj-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");
    // The last take here was of another build, pointed back from: its
    // asker may have yet to read that ending.
    let other = tern.build("iii-mycelium", true);
    let back = Taken::now(
        &mycelium_at(&other),
        POINTED_BACK,
        Some("it never linked".into()),
    );
    keep(&tern.given.kept, &back);
    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is answered");
    assert_eq!(said["ended"], "took", "it answers that it took, as it has");
    assert_eq!(said["kind"], "mycelium");
    assert_eq!(said["path"], json!(path));
    assert_eq!(
        tern.restarts.load(Ordering::SeqCst),
        0,
        "its node is asked no restart"
    );
    assert_eq!(
        pointed::read(&tern.given.links),
        None,
        "nothing stands trial"
    );
    assert_eq!(
        tern.asked_of_nix(),
        Vec::<String>::new(),
        "and nix is asked nothing of a build the node runs"
    );
    assert_eq!(
        tern.fact(),
        Some(back.value()),
        "and the fact is left as the last take ended, which changed something"
    );

    // A node given no key takes no mycelium, the build it runs included.
    tern.given.keys = Vec::new();
    let refused = here(&tern.given, &mycelium_at(&path)).await;
    let refused = refused.expect_err("a node given no key answered a take of mycelium");
    assert!(refused.contains("was given no key"), "{refused}");

    // The build on trial is the one its link names and its node runs,
    // and a take of it waits on the trial as any other does.
    let mut tern = stood();
    let path = tern.build("ooo-mycelium", true);
    here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    tern.given.runs = path.join("bin/mycelium");
    let waits = here(&tern.given, &mycelium_at(&path)).await;
    let waits = waits.expect_err("a build on trial answered that it took");
    assert!(waits.contains("hasn't proved itself yet"), "{waits}");

    // A node that runs another build than its link names, as one whose
    // link was moved by hand, is restarted on what the link names.
    let mut tern = stood();
    let runs = tern.build("kkk-mycelium", true);
    let path = tern.build("lll-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = runs.join("bin/mycelium");
    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(
        said["ended"], "restarting",
        "a build the link names and the node doesn't run is restarted on"
    );

    // And one that runs the build with no link to name it, as its unit
    // starts it, is pointed at it: its unit starts what the link names
    // from then.
    let mut tern = stood();
    let path = tern.build("mmm-mycelium", true);
    tern.given.runs = path.join("bin/mycelium");
    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(
        said["ended"], "restarting",
        "a build the node runs by no link is pointed at"
    );
    assert_eq!(tern.linked(), Some(path), "its link names the build");

    // And one the fact says stands unproved, its link never pointed
    // back, is tried again: taken again is the one way it is proved.
    let mut tern = stood();
    let path = tern.build("nnn-mycelium", true);
    std::os::unix::fs::symlink(&path, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = path.join("bin/mycelium");
    let unproved = Taken::now(
        &mycelium_at(&path),
        UNPROVED,
        Some("it never linked".into()),
    );
    keep(&tern.given.kept, &unproved);
    let said = here(&tern.given, &mycelium_at(&path))
        .await
        .expect("it is taken");
    assert_eq!(
        said["ended"], "restarting",
        "a build that stands unproved is tried again"
    );
}

#[test]
fn how_a_take_ended_is_kept_whole_and_read_as_the_fact() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("state").join("taken.json");
    assert_eq!(last(&kept), None, "unknown before any take ended");
    let take = Take {
        kind: Kind::Harness,
        path: "/nix/store/ppp-harness".into(),
        onward: Onward::No,
        named: false,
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
