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

#[test]
fn a_lends_result_is_read_only_once_it_is_its_own() {
    let dir = tempfile::tempdir().expect("a folder");
    let id = new_id().expect("an id");
    let refused = Outcome::Refused(75, "the cap".to_owned());
    fs::write(dir.path().join(RESULT), refused.json(&id)).expect("written");
    assert_eq!(waited(dir.path(), &id), Some(refused));
}
