//! Root's bringing back, case by case: what an asking may say, which
//! builder root copies from and with whose key, what it refuses before
//! any copy runs, and what the asker is told.

use super::*;

use crate::testing::executable;
use std::thread;

/// A lent builder's host key, as a known hosts line has it, and as base64
/// writes it for a store's URI.
const HOST_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHost";
const CARRIED: &str = "c3NoLWVkMjU1MTkgQUFBQUMzTnphQzFsWkRJMU5URTVBQUFBSUhvc3Q=";
/// Another builder's, which root's lent file names under no lender here.
const OTHER_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOther";
/// Two store paths by their shape.
const PATH: &str = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-a-1.0";
const SECOND: &str = "/nix/store/zyxwvsrqpnmlkjihgfdcba9876543210-b.drv";
/// The URI the machine's settings name the first lender's builder by,
/// with the user root's link logs in as.
const URI: &str = "ssh-ng://hook@nix-offload?compress=true";

/// The lines' settings of a machine lending through `nix-offload` and
/// `nix-offload-vm`, root's files in `into`.
fn settings_in(into: &Path) -> Settings {
    let text = serde_json::json!({
        "from": "/run/nix-offload",
        "into": into,
        "files": ["machines"],
        "forAnyWork": "machines",
        "key": "/etc/nix/offload_ed25519",
        "standing": [],
        "lent": [
            {"uri": URI, "instance": "/run/nix-offload/instance", "token": "/t/a"},
            {
                "uri": "ssh-ng://hook@nix-offload-vm",
                "instance": "/run/nix-offload-vm/instance",
                "token": "/t/b",
            },
        ],
        "project": "a-lab",
        "prefix": "a-builder-",
        "zones": ["a-zone"],
        "gcloud": "gcloud",
        "hookKey": "/etc/nix/offload_ed25519.pub",
        "images": [],
    });
    lines::settings(&text.to_string()).expect("the settings")
}

fn settings() -> Settings {
    settings_in(Path::new("/run/nix-offload-lines"))
}

/// Root's lent file vouching for the first lender's builder with
/// [`HOST_KEY`], and for nothing of the VM lender's.
fn vouched() -> String {
    format!("nix-offload a-builder-1 {HOST_KEY}\n")
}

fn asked() -> Asked {
    Asked {
        lender: "nix-offload".to_owned(),
        host_key: HOST_KEY.to_owned(),
        paths: vec![PATH.to_owned(), SECOND.to_owned()],
        port: None,
    }
}

#[test]
fn an_asking_is_heard_as_it_was_written() {
    let plain = asked();
    assert_eq!(heard(&plain.written()), Ok(plain.clone()));
    let through = Asked {
        port: Some(31130),
        ..plain
    };
    assert_eq!(
        heard(&through.written()),
        Ok(through.clone()),
        "its way's port was dropped"
    );
}

// Each path reaches root's Nix as a word of its command, so one that
// isn't a store path by its shape could be read as an option, a flake to
// evaluate as root, or a file elsewhere.
#[test]
fn a_word_that_isnt_a_store_path_is_refused() {
    for word in [
        "--option",
        "--to",
        "github:o/r#x",
        ".#x",
        "/etc/shadow",
        "/nix/store/../../etc/shadow",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxyz",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxy-short",
        "/nix/store/0123456789abcdefghijklmnpqrsvwxy-e-is-no-hash-letter",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-a b",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-a/bin/sh",
        "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-a^out",
        "",
    ] {
        let asking = Asked {
            paths: vec![PATH.to_owned(), word.to_owned()],
            ..asked()
        };
        let said = heard(&asking.written());
        assert!(
            said.as_ref()
                .is_err_and(|why| why.contains("isn't a store path")),
            "{word:?} was taken as a store path: {said:?}"
        );
    }
}

#[test]
fn an_asking_that_names_more_than_a_lender_a_key_and_paths_is_refused() {
    let with = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut asking: serde_json::Value = serde_json::from_str(&asked().written()).unwrap();
        change(&mut asking);
        heard(&asking.to_string())
    };
    for (said, why) in [
        (
            with(&|asking| asking["lender"] = "hook@nix-offload".into()),
            "a lender naming its user",
        ),
        (
            with(&|asking| asking["lender"] = "nix-offload?ssh-key=/mine".into()),
            "a lender naming a key",
        ),
        (with(&|asking| asking["lender"] = "".into()), "no lender"),
        (
            with(&|asking| asking["paths"] = "".into()),
            "paths not a list",
        ),
        (
            with(&|asking| asking["paths"] = serde_json::json!([])),
            "no path",
        ),
        (
            with(&|asking| asking["hostKey"] = serde_json::Value::Null),
            "no host key",
        ),
        (with(&|asking| asking["port"] = 0.into()), "port 0"),
        (
            with(&|asking| asking["port"] = 65536.into()),
            "a port past the last",
        ),
        (
            with(&|asking| asking["port"] = "22 -o ProxyCommand=x".into()),
            "a port of words",
        ),
        (heard("copy everything"), "words that aren't JSON"),
    ] {
        assert!(said.is_err(), "{why} was heard: {said:?}");
    }
    let many = Asked {
        paths: vec![PATH.to_owned(); PATHS_AT_MOST + 1],
        ..asked()
    };
    assert!(
        heard(&many.written()).is_err(),
        "more paths than the bound were heard"
    );
}

// The store, its user and its key are root's own: the settings' URI for
// the lender, with root's key and the host key root vouches for.
#[test]
fn root_copies_from_its_own_link_to_the_lender_asked() {
    assert_eq!(
        source(&settings(), &vouched(), &asked()),
        Ok(format!(
            "{URI}&ssh-key=/etc/nix/offload_ed25519&base64-ssh-public-host-key={CARRIED}"
        ))
    );
    // A URI with no setting of its own takes its first.
    let vm = Asked {
        lender: "nix-offload-vm".to_owned(),
        ..asked()
    };
    let lent = format!("{}nix-offload-vm a-builder-2 {HOST_KEY}\n", vouched());
    assert_eq!(
        source(&settings(), &lent, &vm),
        Ok(format!(
            "ssh-ng://hook@nix-offload-vm?ssh-key=/etc/nix/offload_ed25519&\
             base64-ssh-public-host-key={CARRIED}"
        ))
    );
}

#[test]
fn a_builder_root_doesnt_vouch_for_brings_nothing() {
    let refused = |vouched: &str, asked: &Asked| {
        source(&settings(), vouched, asked).expect_err("it was given a store to copy from")
    };
    let other = Asked {
        host_key: OTHER_KEY.to_owned(),
        ..asked()
    };
    assert!(
        refused(&vouched(), &other).contains("doesn't vouch"),
        "a host key root's file doesn't hold"
    );
    assert!(
        refused("", &asked()).contains("doesn't vouch"),
        "a builder root dropped"
    );
    // Vouched for, but under another lender: its key gets no login as
    // this one's builder.
    let vm = Asked {
        lender: "nix-offload-vm".to_owned(),
        ..asked()
    };
    assert!(
        refused(&vouched(), &vm).contains("doesn't vouch"),
        "a key vouched for under another lender"
    );
    let elsewhere = Asked {
        lender: "elsewhere".to_owned(),
        ..asked()
    };
    let lent = format!("elsewhere a-builder-9 {HOST_KEY}\n");
    assert!(
        refused(&lent, &elsewhere).contains("names no lender"),
        "a lender the machine's settings don't name"
    );
}

#[test]
fn settings_whose_uri_names_a_key_of_its_own_bring_nothing() {
    let mut settings = settings();
    let named = "the settings' URI for nix-offload names a key of its own";
    settings.lent[0].uri = format!("{URI}&ssh-key=/another");
    assert_eq!(
        source(&settings, &vouched(), &asked()),
        Err(named.to_owned())
    );
    settings.lent[0].uri = format!("{URI}&base64-ssh-public-host-key=QQ==");
    assert_eq!(
        source(&settings, &vouched(), &asked()),
        Err(named.to_owned())
    );
}

/// A stand-in for root's Nix in `folder`, which notes its words and its
/// ssh's options there, says `words` as a copy would, and ends `status`.
fn stand_in_nix(folder: &Path, words: &str, status: u8) -> String {
    let nix = folder.join("nix");
    executable(
        &nix,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" > \"$0.given\"\n\
             printf '%s' \"${{NIX_SSHOPTS-unset}}\" > \"$0.sshopts\"\n\
             printf '%s\\n' {words} >&2\nexit {status}\n"
        ),
    );
    nix.to_string_lossy().into_owned()
}

/// What the door answers `asking` with `nix` standing in for root's, its
/// lent file vouching as [`vouched`] does: every line the asker reads,
/// and what root's journal is told.
fn answer_to(folder: &Path, asking: &str, nix: &str) -> (Vec<String>, String) {
    fs::write(folder.join(lines::LENT), vouched()).unwrap();
    let settings = settings_in(folder);
    let (door, mut asker) = UnixStream::pair().unwrap();
    writeln!(asker, "{asking}").unwrap();
    // As an asker piping its line in ends what it says: it hasn't left,
    // and still reads its answer.
    asker.shutdown(std::net::Shutdown::Write).unwrap();
    let (answer, noted) = answered(door, &settings, nix, Some("-o ConnectTimeout=30"));
    let mut read = String::new();
    asker.read_to_string(&mut read).unwrap();
    let mut said: Vec<String> = read.lines().map(str::to_owned).collect();
    said.push(answer);
    (said, noted)
}

#[test]
fn what_a_vouched_builder_built_is_copied_by_root_however_its_signed() {
    let folder = tempfile::tempdir().unwrap();
    let nix = stand_in_nix(folder.path(), "'copying 2 paths'", 0);
    let (said, noted) = answer_to(folder.path(), &asked().written(), &nix);
    assert_eq!(said, ["said: copying 2 paths", "ok"]);
    assert_eq!(
        fs::read_to_string(format!("{nix}.given")).unwrap(),
        format!(
            "--extra-experimental-features nix-command copy --no-check-sigs --from \
             {URI}&ssh-key=/etc/nix/offload_ed25519&base64-ssh-public-host-key={CARRIED} \
             {PATH} {SECOND}\n"
        )
    );
    assert_eq!(
        fs::read_to_string(format!("{nix}.sshopts")).unwrap(),
        "unset",
        "a copy through no way was given options of the door's"
    );
    assert_eq!(noted, "brought 2 paths from nix-offload's builder");
}

// A builder that handed over is reached only through its own way, and
// ssh there is still held to the host key root vouches for.
#[test]
fn a_way_asked_for_is_taken_with_the_host_key_still_the_lenders() {
    let folder = tempfile::tempdir().unwrap();
    let nix = stand_in_nix(folder.path(), "copying", 0);
    let through = Asked {
        port: Some(31130),
        ..asked()
    };
    let (said, noted) = answer_to(folder.path(), &through.written(), &nix);
    assert_eq!(said.last().map(String::as_str), Some("ok"), "{said:?}");
    assert_eq!(
        fs::read_to_string(format!("{nix}.sshopts")).unwrap(),
        format!(
            "{} -o ConnectTimeout=30 -o Port=31130 -o HostKeyAlias=nix-offload",
            crate::asking::NEVER_ASKS
        )
    );
    assert!(noted.ends_with("through its way on port 31130"), "{noted}");
}

#[test]
fn an_asking_root_refuses_runs_no_copy() {
    let folder = tempfile::tempdir().unwrap();
    let nix = stand_in_nix(folder.path(), "copying", 0);
    let unvouched = Asked {
        host_key: OTHER_KEY.to_owned(),
        ..asked()
    };
    let flake = Asked {
        paths: vec!["github:o/r#x".to_owned()],
        ..asked()
    };
    for asking in [unvouched.written(), flake.written(), "{}".to_owned()] {
        let (said, noted) = answer_to(folder.path(), &asking, &nix);
        assert!(
            matches!(said.as_slice(), [only] if only.starts_with("refused: ")),
            "{asking} was answered {said:?}"
        );
        assert!(noted.starts_with("refused an asking: "), "{noted}");
        assert!(
            !Path::new(&format!("{nix}.given")).exists(),
            "{asking} was refused, and root's Nix ran all the same"
        );
    }
}

#[test]
fn a_copy_that_fails_is_told_with_its_last_words() {
    let folder = tempfile::tempdir().unwrap();
    let nix = stand_in_nix(
        folder.path(),
        "'copying' \"error: cannot connect to 'hook@nix-offload'\"",
        1,
    );
    let (said, noted) = answer_to(folder.path(), &asked().written(), &nix);
    assert_eq!(
        said[..2],
        [
            "said: copying",
            "said: error: cannot connect to 'hook@nix-offload'"
        ]
    );
    assert!(
        said[2].starts_with("failed: root's copy ended with"),
        "{said:?}"
    );
    assert!(
        noted.starts_with("couldn't bring 2 paths from nix-offload's builder")
            && noted.ends_with("copying | error: cannot connect to 'hook@nix-offload'"),
        "{noted}"
    );
}

#[test]
fn an_asker_that_leaves_ends_its_copy() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join(lines::LENT), vouched()).unwrap();
    let nix = folder.path().join("nix");
    // Says it began, then copies for longer than any test waits.
    executable(&nix, "#!/bin/sh\necho began >&2\nexec sleep 600\n");
    let settings = settings_in(folder.path());
    let (door, mut asker) = UnixStream::pair().unwrap();
    writeln!(asker, "{}", asked().written()).unwrap();
    let nix = nix.to_string_lossy().into_owned();
    let answering = thread::spawn(move || answered(door, &settings, &nix, None));
    let mut began = String::new();
    BufReader::new(asker.try_clone().unwrap())
        .read_line(&mut began)
        .unwrap();
    assert_eq!(began, "said: began\n");
    let left = Instant::now();
    drop(asker);
    let (answer, _) = answering.join().unwrap();
    assert!(
        left.elapsed() < test_pace::Timed::start().allowed(Duration::from_secs(30)),
        "the copy outlived its asker by {:?}",
        left.elapsed()
    );
    assert!(answer.starts_with("failed: "), "{answer}");
}

#[test]
fn an_asker_that_never_ends_its_line_is_cut_off() {
    let (mut door, mut asker) = UnixStream::pair().unwrap();
    let dripping = thread::spawn(move || {
        for _ in 0..20 {
            if asker.write_all(b"{").is_err() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
    let started = Instant::now();
    let said = line_within(&mut door, Duration::from_millis(300));
    assert!(said.is_err(), "a dripping asker was heard out: {said:?}");
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "it was held {:?}",
        started.elapsed()
    );
    drop(door);
    dripping.join().unwrap();
}

/// What [`ask`] gives and passes on when the door at a socket of the
/// test's own answers one asking with `answer`, and the line it was
/// asked with.
fn asked_of_a_door(answer: &'static str) -> (Result<(), String>, String, String) {
    let folder = tempfile::tempdir().unwrap();
    let socket = folder.path().join("bring.sock");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let door = thread::spawn(move || {
        let (mut asking, _) = listener.accept().unwrap();
        let line = line_within(&mut asking, Duration::from_secs(5)).unwrap();
        asking.write_all(answer.as_bytes()).unwrap();
        line
    });
    let mut said = Vec::new();
    let came = ask(&socket, &asked(), &mut said);
    (came, String::from_utf8(said).unwrap(), door.join().unwrap())
}

#[test]
fn the_asker_passes_on_the_copys_words_and_reads_the_doors_answer() {
    let (came, said, line) = asked_of_a_door("said: copying a\nsaid: ok\nok\n");
    assert_eq!(came, Ok(()));
    assert_eq!(said, "copying a\nok\n", "the copy's words, unmarked");
    assert_eq!(heard(&line), Ok(asked()), "what it asked");

    let (came, said, _) = asked_of_a_door("said: copying a\nrefused: no such lender\n");
    assert_eq!(came, Err("refused: no such lender".to_owned()));
    assert_eq!(said, "copying a\n");

    // A copy's own word reads as no answer, whatever it says.
    let (came, _, _) = asked_of_a_door("said: ok\n");
    assert_eq!(came, Err("root's door said nothing".to_owned()));
    let (came, _, _) = asked_of_a_door("");
    assert_eq!(came, Err("root's door said nothing".to_owned()));
}

#[test]
fn only_a_socket_that_is_there_counts_as_roots_door() {
    // Under test no door is looked for unless one is named, so the
    // machine's own is never asked.
    assert_eq!(door(), None);
}
