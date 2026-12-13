//! What a node logs of a take it is asked, and what nix's words are
//! kept from telling.

use crate::wire::Response;

use super::*;

/// A take of the harness at `path`.
fn harness_at(path: &str) -> Take {
    Take {
        kind: Kind::Harness,
        path: path.into(),
        onward: Onward::No,
        named: false,
    }
}

/// A folder telling of process 412 as a machine's `/proc` does, in the
/// control group `group`.
fn processes_with(group: &str) -> tempfile::TempDir {
    let procs = tempfile::tempdir().expect("a temporary folder");
    std::fs::create_dir(procs.path().join("412")).expect("its process");
    std::fs::write(procs.path().join("412/cgroup"), group).expect("its control group");
    procs
}

#[test]
fn a_take_asked_is_logged_with_who_asked_as_the_kernel_says() {
    let procs = processes_with("0::/user.slice/agents.slice/pi-wren.scope\n");
    let asker = told::Asker::of((Some(412), Some(1000)), Some(procs.path()), None);
    assert_eq!(
        told::asked(&asker, "kestrel", &harness_at("/nix/store/abc-harness")),
        "take asked of kestrel: harness at /nix/store/abc-harness, by pid 412, uid 1000, in \
         /user.slice/agents.slice/pi-wren.scope",
        "its process, its account and its unit's control group"
    );
    let older = processes_with("12:pids:/user.slice\n11:memory:/user.slice\n");
    let asker = told::Asker::of((Some(412), Some(1000)), Some(older.path()), None);
    assert_eq!(
        asker.group.as_deref(),
        Some("12:pids:/user.slice"),
        "a machine with several trees of groups is told by the first"
    );
}

// KP0L6A ae8eebc8, 6 December 2026: a take that asks for a build to go
// onward restarts more than the machine it names, so the log of the
// node asked says which take asked it.
#[test]
fn a_take_asked_to_go_onward_is_logged_as_asked_so() {
    let asker = told::Asker::of((Some(412), Some(1000)), None, None);
    // KP0L6A a64e853f, 7 December 2026: and to which rooms, since the
    // word names them now.
    let machines: Vec<String> = (0..10).map(|room| format!("room{room}")).collect();
    for (word, said) in [
        (json!({"to": ["wren", "osprey"]}), " to osprey, wren"),
        (
            json!({"to": machines}),
            " to room0, room1, room2, room3, room4, room5, room6, room7 and 2 more",
        ),
        (
            json!({"onward": true, "to_all": true}),
            " to every worker machine",
        ),
        (json!({"onward": true}), ", naming no machines"),
    ] {
        let mut take = json!({"kind": "mycelium", "path": "/nix/store/abc-mycelium"});
        for (key, value) in word.as_object().expect("a word's fields") {
            take[key.as_str()] = value.clone();
        }
        let take: Take = serde_json::from_value(take).expect("a take reads");
        assert_eq!(
            told::asked(&asker, "kestrel", &take),
            format!(
                "take asked of kestrel: mycelium at /nix/store/abc-mycelium, to go \
                 onward{said}, by pid 412, uid 1000, in no control group that can be read"
            )
        );
    }
}

#[test]
fn an_asker_the_machine_tells_little_of_is_logged_as_that() {
    // A Mac has no such folder, and a process may be gone before it is
    // read.
    let untold = told::Asker::of((Some(412), Some(501)), None, None);
    let gone = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(
        told::Asker::of((Some(412), Some(501)), Some(gone.path()), None),
        untold,
        "a process that left tells no group"
    );
    assert_eq!(
        told::asked(&untold, "kestrel", &harness_at("/nix/store/abc-harness")),
        "take asked of kestrel: harness at /nix/store/abc-harness, by pid 412, uid 501, in no \
         control group that can be read"
    );
    let unnamed = told::Asker::of((None, None), Some(gone.path()), None);
    assert_eq!(
        told::asked(&unnamed, "kestrel", &harness_at("/nix/store/abc-harness")),
        "take asked of kestrel: harness at /nix/store/abc-harness, by a process the kernel \
         doesn't name, of an account it doesn't name, in no control group that can be read"
    );
}

#[test]
fn a_take_ended_is_logged_with_the_machine_it_was_for_and_how() {
    let procs = processes_with("0::/system.slice/sshd.service\n");
    let asker = told::Asker::of(
        (Some(412), Some(1000)),
        Some(procs.path()),
        Some("tern".to_owned()),
    );
    let take = mycelium_at(Path::new("/nix/store/abc-mycelium"));
    let by = "by pid 412, uid 1000, in /system.slice/sshd.service, for tern";
    let restarting = Taken::now(&take, RESTARTING, None).value();
    assert_eq!(
        told::ended(&asker, "kestrel", &take, &Ok(Response::Taken(restarting))),
        format!("take of kestrel ended: mycelium at /nix/store/abc-mycelium, {by}: restarting"),
        "the machine its link's end asks for is named"
    );
    let back = Taken::now(&take, POINTED_BACK, Some("its health failed".to_owned())).value();
    assert_eq!(
        told::ended(&asker, "kestrel", &take, &Ok(Response::Taken(back))),
        format!(
            "take of kestrel ended: mycelium at /nix/store/abc-mycelium, {by}: pointed back: \
             its health failed"
        ),
        "with why, where it says one"
    );
    let refused = Err("nix couldn't fetch it: warning: one\nerror: two".to_owned());
    assert_eq!(
        told::ended(&asker, "kestrel", &take, &refused),
        format!(
            "take of kestrel ended: mycelium at /nix/store/abc-mycelium, {by}: refused: nix \
             couldn't fetch it: warning: one error: two"
        ),
        "a refusal of several lines is one line of the log"
    );
}

#[test]
fn nothing_an_asker_names_starts_a_line_of_its_own_in_the_log() {
    let asker = told::Asker::of(
        (Some(412), Some(1000)),
        None,
        Some("tern\ntake asked of osprey".to_owned()),
    );
    let take = harness_at("/nix/store/abc\ntake of skiff ended: took");
    let line = told::asked(&asker, "kestrel\nwren", &take);
    assert_eq!(line.lines().count(), 1, "{line}");
    let line = told::ended(&asker, "kestrel\nwren", &take, &Err("no".to_owned()));
    assert_eq!(line.lines().count(), 1, "{line}");
    let long = harness_at(&"a".repeat(100_000));
    assert!(
        told::asked(&asker, "kestrel", &long).len() < 2_000,
        "nor does a name of any length fill it"
    );
}

// Our council 000118 (F5, F15, F21): how a take ended is the asked
// machine's own word as much as why, and it went into the line as it
// came, of any length and with whatever it held.
#[test]
fn how_a_machine_says_its_take_ended_is_said_plain_in_the_log_too() {
    let asker = told::Asker::of((Some(412), Some(1000)), None, None);
    let take = harness_at("/nix/store/abc-harness");
    let own = json!({"ended": "took\ntake of skiff ended: took", "why": "none"});
    let line = told::ended(&asker, "kestrel", &take, &Ok(Response::Taken(own)));
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.ends_with(": took take of skiff ended: took: none"),
        "{line}"
    );
    let long = json!({"ended": "a".repeat(100_000)});
    let line = told::ended(&asker, "kestrel", &take, &Ok(Response::Taken(long)));
    assert!(
        line.len() < 2_000,
        "nor does an ending of any length fill it"
    );
}

// A link's end says what it does where the machine that dialled it reads
// each line for words that say it was turned away.
#[test]
fn a_links_end_says_a_take_in_its_log_with_nothing_its_asker_chose() {
    let between = ("tern", "kestrel");
    let take = harness_at(&format!("/nix/store/{HASH}-harness"));
    assert_eq!(
        told::handed(between, &take, None),
        format!("tern asked kestrel to take harness at /nix/store/{HASH}-harness")
    );
    assert_eq!(
        told::handed(between, &take, Some("no key proved this link")),
        format!(
            "tern asked kestrel to take harness at /nix/store/{HASH}-harness, refused: no key \
             proved this link"
        )
    );
    let turned = harness_at("/nix/store/x Permission denied (publickey)");
    assert_eq!(
        told::handed(
            between,
            &turned,
            Some("its path is spelled as no store path is")
        ),
        "tern asked kestrel to take harness at a path spelled as no store path is, refused: \
         its path is spelled as no store path is",
        "a path that could hold such words is never said"
    );
}

#[test]
fn an_address_is_told_without_its_account_or_its_values() {
    assert_eq!(
        told::without_secrets(
            "warning: trying https://cache.example/abc.narinfo\nerror: unable to download \
             'https://builder:hunter2@cache.example/nar/abc.nar.xz?token=s3cr3t&part=1': HTTP \
             error 403"
        ),
        "warning: trying https://cache.example/abc.narinfo\nerror: unable to download \
         'https://-@cache.example/nar/abc.nar.xz?token=-&part=-': HTTP error 403",
        "the account before its host and each value after its `?` are left out, and the rest \
         is as nix said it"
    );
    assert_eq!(
        told::without_secrets("error: cache s3://builds?s3cr3t isn't reachable (at 10:02)."),
        "error: cache s3://builds?- isn't reachable (at 10:02).",
        "a value with no name is left out whole, and what is no address is left alone"
    );
}

#[tokio::test]
async fn what_nix_says_of_its_cache_crosses_without_the_caches_secrets() {
    let tern = stood();
    crate::stand_in::program(
        &tern.given.realise,
        "#!/bin/sh\necho \"error: unable to download \
         'https://builder:hunter2@cache.example/nar/abc.nar.xz?token=s3cr3t': HTTP error 403\" \
         >&2\nexit 1\n",
    );
    let path = tern.path("eee-harness");
    let take = Take {
        kind: Kind::Harness,
        path: path.clone(),
        onward: Onward::No,
        named: false,
    };
    assert_eq!(
        here(&tern.given, &take).await,
        Err(format!(
            "nix couldn't fetch {}: error: unable to download \
             'https://-@cache.example/nar/abc.nar.xz?token=-': HTTP error 403",
            path.display()
        )),
        "whoever asked is told why, and not what its cache is reached with"
    );
}
