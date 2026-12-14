//! A take of pi: the pi a session on a worker machine starts, taken as
//! the harness is, by the harness's unit, under a profile of its own,
//! `node-pi`. Its kind goes by its own word, its ask is written under
//! its own name and never the harness's, and it is held to a floor of
//! its own, by a revision it says in a file of its own, against the pi
//! that profile names. Each take is built as a node reads one, from its
//! words, so these compile on a build that knows no such kind and fail
//! there.

use std::time::Duration;

use serde_json::json;
use tokio::sync::mpsc;

use super::*;

/// A take of pi at `path`, as a node reads one from its words.
fn pi_take(path: &Path) -> Take {
    serde_json::from_value(json!({"kind": "pi", "path": path}))
        .expect("a take of pi is read from its words")
}

/// What `tern`'s unit is asked under `name` by `take`, once that ask is
/// moved into place, its unit reading nothing; one that ends first is a
/// failure.
async fn asked_as(tern: &Stood, take: &Take, name: &str) -> String {
    let ask = tern.given.harness.asks.join(name);
    let (heard, mut moved) = mpsc::unbounded_channel();
    let mut watching = crate::watching::watcher(move |_: notify::Result<notify::Event>| {
        let _ = heard.send(());
    })
    .expect("a watch is made");
    notify::Watcher::watch(
        &mut watching,
        &tern.given.harness.asks,
        notify::RecursiveMode::NonRecursive,
    )
    .expect("its asks are watched");
    let written = async {
        loop {
            if let Ok(asked) = std::fs::read_to_string(&ask) {
                return asked;
            }
            moved.recv().await;
        }
    };
    tokio::select! {
        ended = here(&tern.given, take) => {
            panic!("it ended with no unit to read its ask: {ended:?}")
        }
        asked = written => asked,
    }
}

/// A pi in `tern`'s store named `name`, which says `revision` as a pi
/// says its own, or says none.
fn pi_at(tern: &Stood, name: &str, revision: Option<&str>) -> PathBuf {
    let path = tern.path(name);
    let file = path.join("share/pi/revision");
    std::fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
    if let Some(revision) = revision {
        std::fs::write(&file, revision).expect("its revision is written");
    }
    path
}

#[test]
fn pi_goes_by_its_own_word() {
    assert_eq!(
        "pi".parse::<Kind>().map(|kind| kind.to_string()),
        Ok("pi".to_owned()),
        "a take's kind may be pi, said as pi"
    );
    let take = pi_take(Path::new("/nix/store/0123456789abcdfghijklmnpqrsvwxyz-pi"));
    assert_eq!(
        serde_json::to_value(&take).expect("a take is written")["kind"],
        "pi",
        "and is written as it is read"
    );
    assert!(
        "lamp".parse::<Kind>().is_err_and(|why| why.contains("pi")),
        "a kind it knows not says pi among those it knows"
    );
}

#[test]
fn a_pi_goes_onward_to_no_machine() {
    let take = Take {
        onward: Onward::To(["wren".to_owned()].into()),
        ..pi_take(Path::new("/nix/store/0123456789abcdfghijklmnpqrsvwxyz-pi"))
    };
    assert_eq!(
        word::refused(&take, false),
        Some(
            "pi goes onward to no machine: a worker machine passes on only a build of mycelium, \
             which its own health proves, so ask each machine to take this one"
                .to_owned()
        ),
        "no room passes on a pi, which nothing its node can tell proves, as a harness"
    );
}

#[tokio::test]
async fn a_pi_is_asked_of_the_harnesss_unit_under_its_own_name() {
    let tern = stood();
    let path = tern.build("ppp-pi", false);
    let asked = tokio::time::timeout(
        Duration::from_secs(30),
        asked_as(&tern, &pi_take(&path), "node-pi"),
    )
    .await
    .expect("its unit is asked under pi's own name");
    assert_eq!(
        asked,
        format!("{} sha256-AAAA\n", path.display()),
        "the ask is the path, a space and its hash, a line, as a harness's is"
    );
    assert!(
        !tern.given.harness.asks.join(harness::NAME).exists(),
        "and nothing is asked under the harness's name"
    );
}

#[tokio::test]
async fn a_pi_older_than_the_one_its_profile_names_isnt_taken() {
    let tern = stood();
    let linked = pi_at(&tern, "aaa-linked-pi", Some("2000\n"));
    std::os::unix::fs::symlink(&linked, tern.given.harness.profiles.join("node-pi"))
        .expect("its profile");
    let path = pi_at(&tern, "bbb-older-pi", Some("1999\n"));
    let ended = tokio::time::timeout(Duration::from_secs(30), here(&tern.given, &pi_take(&path)))
        .await
        .expect("it ends without its unit");
    assert_eq!(
        ended,
        Err(format!(
            "{} is revision 1999, older than the 2000 pi's profile names, so it isn't \
             taken: a take never goes back to an older build; take one of revision 2000 \
             or later",
            path.display()
        )),
        "a pi is held to the pi its own profile names"
    );
    assert!(
        !tern.given.harness.asks.join("node-pi").exists(),
        "and its unit is asked nothing"
    );
}
