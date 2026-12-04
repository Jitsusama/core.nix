use super::*;

const KEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJAa3/HJLQDBJYXbdew9q1w2e3r4t5y6u7i8o9p0a1s2";
const ID: &str = "0123456789abcdef0123456789abcdef01234567";

fn loan() -> Loan {
    Loan {
        size: Size::Large,
        hours: 3,
        key: KEY.to_owned(),
        session: Some("SK1FF0".to_owned()),
    }
}

#[test]
fn a_loan_reads_back_as_it_was_written() {
    assert_eq!(Loan::parse(&loan().json()), Ok(loan()));
}

#[test]
fn a_loan_past_its_grammar_is_refused() {
    let with = |field: &str, value: Value| {
        let mut asked: Value = serde_json::from_str(&loan().json()).expect("json");
        asked[field] = value;
        Loan::parse(&asked.to_string())
    };
    for (field, value) in [
        ("size", Value::from("huge")),
        ("hours", Value::from(0)),
        ("hours", Value::from(LONGEST_HOURS + 1)),
        ("key", Value::from(format!("restrict {KEY}"))),
        ("key", Value::from(format!("{KEY} tern@kestrel"))),
        ("key", Value::from(format!("{KEY}\n{KEY}"))),
        ("key", Value::from("ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQ")),
        ("session", Value::from("not one")),
        ("zone", Value::from("us-central1-a")),
    ] {
        assert!(
            with(field, value.clone()).is_err(),
            "{field} = {value} was taken"
        );
    }
    assert!(Loan::parse("[]").is_err(), "a list was taken");
}

#[test]
fn only_a_name_a_link_is_pinned_to_is_a_worker() {
    for worker in ["skiff-1796177807", "tern", "a"] {
        assert!(plain_worker(worker), "{worker} was refused");
    }
    for worker in [
        "",
        "Skiff",
        "1skiff",
        "skiff 2",
        "skiff,owner=me",
        &"a".repeat(64),
    ] {
        assert!(!plain_worker(worker), "{worker} was taken");
    }
}

#[test]
fn an_outcome_reads_back_only_for_its_own_lend() {
    let lent = Outcome::Lent(Lent {
        builder: "tern-room-1796300000".to_owned(),
        address: "10.128.0.9".to_owned(),
        host_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHostKey".to_owned(),
        jobs: 16,
        until: 1_796_310_800,
    });
    let refused = Outcome::Refused(NOT_NOW, "the cap".to_owned());
    for outcome in [lent, refused] {
        let json = outcome.json(ID);
        assert_eq!(Outcome::parse(&json, ID), Some(outcome));
        assert_eq!(Outcome::parse(&json, &"f".repeat(40)), None);
    }
}

#[test]
fn a_lending_names_an_absolute_helper_and_a_cap() {
    assert_eq!(
        Lending::parse(r#"{"helper":"/run/helper","most":8,"prefix":"tern-room-"}"#),
        Some(Lending {
            helper: PathBuf::from("/run/helper"),
            most: 8,
            prefix: "tern-room-".to_owned(),
        })
    );
    for wrong in [
        r#"{"helper":"helper","most":8,"prefix":"tern-room-"}"#,
        r#"{"helper":"/run/helper","prefix":"tern-room-"}"#,
        r#"{"helper":"/run/helper","most":8}"#,
        r#"{"helper":"/run/helper","most":8,"prefix":"tern-room"}"#,
        r#"{"helper":"/run/helper","most":8,"prefix":"../tern-"}"#,
    ] {
        assert_eq!(Lending::parse(wrong), None, "{wrong} was taken");
    }
}

#[test]
fn what_the_helper_made_is_read_only_when_it_says_where() {
    let said = "zone us-central1-b\naddress 10.128.0.9\n\
                host-key ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHostKey\njobs 16\nprice 1.68\n";
    let lent = made(said, "b", 9).expect("a builder");
    assert_eq!(
        (lent.address.as_str(), lent.jobs, lent.until),
        ("10.128.0.9", 16, 9)
    );
    for wrong in [
        said.replace("10.128.0.9", "10.128.0.9 -oProxyCommand=x"),
        said.replace("host-key ssh-ed25519", "host-key ssh-rsa"),
        said.replace("address", "addr"),
    ] {
        assert_eq!(made(&wrong, "b", 9), None, "{wrong} was read");
    }
}

#[test]
fn a_holder_gives_back_once_idle_ended_or_unanswered() {
    let until = 1000;
    assert_eq!(next(Some("0\n"), 0, 10, until), Next::Wait);
    assert_eq!(next(Some("899"), 0, 10, until), Next::Wait);
    assert!(
        matches!(next(Some("900"), 0, 10, until), Next::GiveBack(_)),
        "a builder idle for 900 s is given back"
    );
    assert_eq!(next(Some("gone"), 0, 10, until), Next::Gone);
    assert!(
        matches!(next(Some("0"), 0, until, until), Next::GiveBack(_)),
        "a builder at its end time is given back, busy or not"
    );
    assert_eq!(next(None, UNANSWERED - 1, 10, until), Next::Wait);
    assert!(
        matches!(next(None, UNANSWERED, 10, until), Next::GiveBack(_)),
        "a builder unanswered {UNANSWERED} times is given back"
    );
}

/// A lend's state in `dir`, owned, with `lent` naming this machine's own.
fn places(dir: &Path, lent_here: usize) -> (Places, PathBuf) {
    let places = Places::of(dir);
    places.owned().expect("its folders are made");
    let lent = dir.join("lent");
    fs::write(&lent, "nix-offload a ssh-ed25519 K\n".repeat(lent_here)).expect("lent");
    (places, lent)
}

fn lending(most: usize) -> Lending {
    Lending {
        helper: PathBuf::from("/nonexistent/helper"),
        most,
        prefix: "tern-room-".to_owned(),
    }
}

#[test]
fn the_cap_counts_this_machines_builders_and_workers_together() {
    let dir = tempfile::tempdir().expect("a folder");
    let (places, lent) = places(dir.path(), 2);
    let record = serde_json::json!({ "worker": "skiff" });
    let (first, counted) =
        reserved(&places, &lending(4), &lent, &loan(), &record).expect("the first is lent");
    assert_eq!(counted, 2);
    let (second, counted) =
        reserved(&places, &lending(4), &lent, &loan(), &record).expect("the second is lent");
    assert_eq!(counted, 3);
    assert_ne!(first, second, "two lends took one name");
    assert_eq!(
        reserved(&places, &lending(4), &lent, &loan(), &record).map(|_| ()),
        Err((
            NOT_NOW,
            "4 builders are lent, this machine's and workers', and 4 is the most".to_owned()
        )),
        "a lend at the cap must be refused, not queued"
    );
    let key = fs::read_to_string(places.key(&first)).expect("its key");
    assert_eq!(key, format!("{KEY}\n"));
}

#[test]
fn a_machine_whose_own_builders_cant_be_counted_lends_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let (places, lent) = places(dir.path(), 0);
    fs::remove_file(&lent).expect("the lines' file gone");
    let record = serde_json::json!({ "worker": "skiff" });
    let refused = reserved(&places, &lending(4), &lent, &loan(), &record);
    assert!(
        matches!(&refused, Err((NOT_NOW, why)) if why.contains("can't be counted")),
        "a missing count of this machine's own lent: {refused:?}"
    );
    assert_eq!(
        live(&places, "tern-room-"),
        Vec::<String>::new(),
        "a refused lend left a record"
    );
}

#[test]
fn a_record_no_holder_kept_stops_counting_once_old() {
    let dir = tempfile::tempdir().expect("a folder");
    let (places, lent) = places(dir.path(), 0);
    let record = serde_json::json!({ "worker": "skiff" });
    let (builder, _) = reserved(&places, &lending(1), &lent, &loan(), &record).expect("lent");
    assert!(
        reserved(&places, &lending(1), &lent, &loan(), &record).is_err(),
        "a second lend is refused at a cap of one while the first's record is new"
    );
    let old = SystemTime::now() - MAKING - Duration::from_secs(60);
    fs::File::options()
        .write(true)
        .open(places.record(&builder))
        .and_then(|file| file.set_modified(old))
        .expect("aged");
    assert_eq!(
        live(&places, "tern-room-"),
        Vec::<String>::new(),
        "a lend whose holder never ran still counted"
    );
    assert!(!places.record(&builder).exists(), "its record was left");
    assert!(!places.key(&builder).exists(), "its key was left");
    assert!(
        reserved(&places, &lending(1), &lent, &loan(), &record).is_ok(),
        "a lend past one that ended unsaid was refused"
    );
}

// A lend's folder opens through openat2, which Linux alone has, so
// elsewhere a lend never opens its folder, and journals and answers
// nothing: on 4 December a Mac's update failed on this test.
#[cfg(target_os = "linux")]
#[test]
fn a_lend_is_journalled_with_its_quest_id_and_worker_even_refused() {
    let dir = tempfile::tempdir().expect("a folder");
    let (places, _) = places(dir.path(), 0);
    let id = "ab".repeat(20);
    let scratches = dir.path().join("scratch");
    let asked = scratches.join("QEST-1").join(LENDS).join(&id);
    fs::create_dir_all(&asked).expect("its folder");
    fs::write(asked.join(REQUEST), "{}").expect("its request");
    let folder = GateFolder::open_within(&scratches, "QEST-1", LENDS, &id).expect("opened");
    let outcome = super::lending(&places, &folder, ["QEST-1", id.as_str(), "skiff"]);
    assert!(
        matches!(outcome, Outcome::Refused(REFUSED, _)),
        "{outcome:?}"
    );
    let journal = fs::read_to_string(places.state.join("journal.jsonl")).expect("journalled");
    let line: Value = serde_json::from_str(journal.trim()).expect("one line");
    assert_eq!(line["quest"], "QEST-1");
    assert_eq!(line["id"], Value::from(id));
    assert_eq!(line["worker"], "skiff");
    assert_eq!(line["exit"], REFUSED);
}
