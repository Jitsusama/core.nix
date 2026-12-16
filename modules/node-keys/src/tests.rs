use super::*;

const LINK: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILinkLinkLinkLinkLinkLinkLinkLinkLinkLink home-links";
const RUN: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIRunRunRunRunRunRunRunRunRunRunRunRunRun home-runs";
const MYCELIUM: &str = "/nix/store/mycelium/bin/mycelium";
const SECOND: &str = "\nssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISomeoneElse";

/// What the provider puts in a VM's metadata, the keys as files of them end.
fn provider_said() -> Said {
    Said {
        link_key: format!("{LINK}\n").into_bytes(),
        run_key: format!("{RUN}\n").into_bytes(),
        realm: b"work".to_vec(),
        from: b"home".to_vec(),
    }
}

#[test]
fn mycelium_runs_its_end_of_the_link_alone() {
    assert_eq!(
        keys(&provider_said(), MYCELIUM).mycelium,
        format!(
            "restrict,pty,command=\"{MYCELIUM} --realm work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n"
        ),
        "mycelium's key isn't held to its end of the link"
    );
}

#[test]
fn worker_is_held_to_a_terminal() {
    assert_eq!(
        keys(&provider_said(), MYCELIUM).worker,
        format!("restrict,pty {RUN}\n"),
        "worker's key isn't held to a terminal"
    );
}

#[test]
fn a_link_key_of_two_lines_lets_nobody_in() {
    let said = Said {
        link_key: format!("{LINK}{SECOND}").into_bytes(),
        ..provider_said()
    };
    assert_eq!(
        keys(&said, MYCELIUM).mycelium,
        "",
        "a link key of two lines let a second key in"
    );
}

#[test]
fn a_run_key_of_two_lines_lets_nobody_in() {
    let said = Said {
        run_key: format!("{RUN}{SECOND}\n").into_bytes(),
        ..provider_said()
    };
    assert_eq!(
        keys(&said, MYCELIUM).worker,
        "",
        "a run key of two lines let a second key in"
    );
}

#[test]
fn a_key_with_a_carriage_return_lets_nobody_in() {
    for key in [
        format!("{RUN}\r"),
        format!("{RUN}\r\n"),
        RUN.replace(' ', "\r"),
    ] {
        let said = Said {
            run_key: key.into_bytes(),
            ..provider_said()
        };
        assert_eq!(
            keys(&said, MYCELIUM).worker,
            "",
            "a run key with a carriage return let worker in"
        );
    }
}

#[test]
fn a_key_that_isnt_ed25519_lets_nobody_in() {
    for key in [
        "ssh-rsa AAAAB3NzaC1yc2E someone",
        "ssh-ed25519",
        "ssh-ed25519 ",
        "ssh-ed25519 AAAA====",
        "ssh-ed25519 AAAA\"x",
        "ssh-ed25519 AAAA Someone",
        "ssh-ed25519 AAAA two words",
        "ssh-ed25519  AAAA",
        "command=\"sh\" ssh-ed25519 AAAA",
        " ssh-ed25519 AAAA",
    ] {
        let said = Said {
            run_key: key.as_bytes().to_vec(),
            ..provider_said()
        };
        assert_eq!(
            keys(&said, MYCELIUM).worker,
            "",
            "it let worker in with {key:?}"
        );
    }
}

#[test]
fn a_key_with_its_padding_and_no_comment_is_let_in() {
    let key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIL==";
    let said = Said {
        run_key: key.as_bytes().to_vec(),
        ..provider_said()
    };
    assert_eq!(
        keys(&said, MYCELIUM).worker,
        format!("restrict,pty {key}\n"),
        "it refused a padded key alone"
    );
}

#[test]
fn no_key_said_lets_nobody_in() {
    let said = Said {
        link_key: Vec::new(),
        run_key: Vec::new(),
        ..provider_said()
    };
    let kept = keys(&said, MYCELIUM);
    assert_eq!(
        kept.mycelium, "",
        "it let mycelium in with no key in the metadata"
    );
    assert_eq!(
        kept.worker, "",
        "it let worker in with no key in the metadata"
    );
}

#[test]
fn a_realm_of_more_than_plain_words_lets_mycelium_in_by_no_key() {
    for realm in [
        "work\" ssh-ed25519 AAAA",
        "Work",
        "work\nwork",
        "work\n\n",
        "-work",
        "work realm",
        "",
    ] {
        let said = Said {
            realm: realm.as_bytes().to_vec(),
            ..provider_said()
        };
        assert_eq!(
            keys(&said, MYCELIUM).mycelium,
            "",
            "a realm of more than plain words, {realm:?}, let mycelium in"
        );
    }
}

#[test]
fn a_machines_name_of_more_than_plain_words_lets_mycelium_in_by_no_key() {
    let said = Said {
        from: b"home,permitopen=\"*\"".to_vec(),
        ..provider_said()
    };
    assert_eq!(
        keys(&said, MYCELIUM).mycelium,
        "",
        "a machine's name of more than plain words let mycelium in"
    );
}

#[test]
fn a_program_sshd_cant_quote_lets_mycelium_in_by_no_key() {
    assert_eq!(
        keys(&provider_said(), "/bin/my\"celium").mycelium,
        "",
        "a program with a quote in its path let mycelium in"
    );
}

#[test]
fn an_attribute_that_isnt_text_lets_nobody_in() {
    let mut link_key = LINK.as_bytes().to_vec();
    link_key.push(0xff);
    let said = Said {
        link_key,
        ..provider_said()
    };
    assert_eq!(
        keys(&said, MYCELIUM).mycelium,
        "",
        "a link key that isn't text let mycelium in"
    );
}

/// The metadata as the provider says it, each attribute asked by name.
fn metadata(name: &str) -> Vec<u8> {
    let said = provider_said();
    match name {
        "mycelium-link-key" => said.link_key,
        "mycelium-run-key" => said.run_key,
        "mycelium-realm" => said.realm,
        "mycelium-from" => said.from,
        _ => Vec::new(),
    }
}

#[test]
fn a_link_key_unsaid_at_first_is_asked_again() {
    let mut asked = 0;
    let said = read(
        |name| {
            if name == "mycelium-link-key" {
                asked += 1;
                if asked == 1 {
                    return Ok(Vec::new());
                }
            }
            Ok(metadata(name))
        },
        3,
        || {},
    )
    .expect("the metadata said everything on its second try");
    assert_ne!(
        keys(&said, MYCELIUM).mycelium,
        "",
        "a link key unsaid at first was kept as none"
    );
}

#[test]
fn a_run_key_that_failed_to_read_at_first_is_asked_again() {
    let mut asked = 0;
    let said = read(
        |name| {
            if name == "mycelium-run-key" {
                asked += 1;
                if asked == 1 {
                    return Err("curl: (7) couldn't connect".to_owned());
                }
            }
            Ok(metadata(name))
        },
        3,
        || {},
    )
    .expect("the metadata said everything on its second try");
    assert_ne!(
        keys(&said, MYCELIUM).worker,
        "",
        "a run key that failed to read at first was kept as none"
    );
}

#[test]
fn metadata_that_never_says_a_key_keeps_nothing() {
    let mut waited = 0;
    let said = read(
        |name| {
            if name == "mycelium-run-key" {
                Err("curl: (7) couldn't connect".to_owned())
            } else {
                Ok(metadata(name))
            }
        },
        3,
        || waited += 1,
    );
    let why = said.expect_err("metadata that never said the run key was kept");
    assert!(why.contains("curl: (7)"), "the failure went unsaid: {why}");
    assert_eq!(waited, 2, "it didn't wait between each of its three tries");
}

#[test]
fn keys_kept_once_are_never_kept_over() {
    let root = std::env::temp_dir().join(format!("node-keys-over-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("the test's folder can't be made");
    let into = root.join("kept");
    let first = keys(&provider_said(), MYCELIUM);
    let later = Kept {
        mycelium: format!("{RUN}\n"),
        worker: format!("{LINK}\n"),
    };
    let wrote = (keep(&into, &first), keep(&into, &later));
    let worker = fs::read_to_string(into.join("worker"));
    let _ = fs::remove_dir_all(&root);
    assert!(
        matches!(wrote, (Ok(true), Ok(false))),
        "kept again: {wrote:?}"
    );
    assert_eq!(
        worker.expect("what it kept first isn't there"),
        first.worker,
        "keys kept later took the place of those kept first"
    );
}

/// The program a first boot's system named, which a switch in place left.
const OLD: &str = "/nix/store/old/bin/mycelium";
/// A sibling's line and a way's, as their own writers keep them, each
/// naming a program of its own.
const SIBLING: &str = "from=\"10.0.0.7\",command=\"/var/lib/mycelium-end/mycelium --realm work ssh --steer /var/lib/mycelium-steer --from sibling-a\",restrict ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISibling room-peer\n";
const WAY: &str = "command=\"MYCELIUM_FROM_A_WAY=home /nix/store/way/bin/mycelium --realm work ssh --steer /var/lib/mycelium-steer --from sibling-b\",restrict ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIWay ways-peer\n";

#[test]
fn a_line_an_older_system_wrote_runs_the_systems_mycelium() {
    let kept = format!("{}{SIBLING}{WAY}", keys(&provider_said(), OLD).mycelium);
    assert_eq!(
        following(&kept, MYCELIUM),
        Some(format!(
            "{}{SIBLING}{WAY}",
            keys(&provider_said(), MYCELIUM).mycelium
        )),
        "mycelium's line still runs the program the first boot named, or another line moved"
    );
}

#[test]
fn a_line_that_runs_the_systems_mycelium_changes_nothing() {
    let kept = format!(
        "{}{SIBLING}{WAY}",
        keys(&provider_said(), MYCELIUM).mycelium
    );
    assert_eq!(
        following(&kept, MYCELIUM),
        None,
        "a file already running the system's mycelium was written again"
    );
}

#[test]
fn lines_their_own_writers_keep_are_left() {
    assert_eq!(
        following(&format!("{SIBLING}{WAY}"), MYCELIUM),
        None,
        "a sibling's or a way's line was taken for mycelium's own"
    );
}

#[test]
fn a_line_not_in_the_shape_node_keys_writes_is_left() {
    for line in [
        format!(
            "restrict,pty,command=\"{OLD} --realm work ssh --steer /var/lib/mycelium-steer --from home;x\" {LINK}\n"
        ),
        format!(
            "restrict,pty,command=\"{OLD} --realm work ssh --steer /elsewhere --from home\" {LINK}\n"
        ),
        format!(
            "restrict,pty,command=\"{OLD} --realm Work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n"
        ),
        format!(
            "restrict,pty,command=\"{OLD} --realm work ssh --steer /var/lib/mycelium-steer --from home\" \n"
        ),
        format!(
            "restrict,command=\"{OLD} --realm work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n"
        ),
    ] {
        assert_eq!(
            following(&line, MYCELIUM),
            None,
            "a line node-keys never writes was changed: {line}"
        );
    }
}

#[test]
fn a_program_sshd_cant_quote_changes_nothing() {
    let kept = keys(&provider_said(), OLD).mycelium;
    for mycelium in ["", "mycelium", "/a\"b", "/a\\b", "/a\nb"] {
        assert_eq!(
            following(&kept, mycelium),
            None,
            "mycelium's line was made to run {mycelium:?}"
        );
    }
}
