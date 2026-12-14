use super::*;

/// A folder made new and for its user alone, so another's fails the test.
fn own_folder(name: &str) -> std::path::PathBuf {
    use std::os::unix::fs::DirBuilderExt;
    let at = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos());
    let id = std::process::id();
    let folder = std::env::temp_dir().join(format!("cadence-spec-{name}-{id}-{at}"));
    let made = std::fs::DirBuilder::new().mode(0o700).create(&folder);
    made.map(|()| folder).expect("a folder made new")
}

#[test]
fn what_cadence_prints_reads_as_rows_and_a_headline() {
    let printed = br#"{"rows": [{"key": "row:spec:scale"}],
        "head": {"key": "head:spec", "said": "all in spec"}}"#;
    let Made { rows, head } = parsed(printed, "spec").expect("rows and a headline");
    assert_eq!(rows, Some(vec![json!({"key": "row:spec:scale"})]));
    assert_eq!(
        head,
        json!({"key": "head:spec", "kind": "head",
            "head": {"key": "head:spec", "said": "all in spec"}}),
        "the headline is served as a whole record, its fields under its kind, as every \
         place's reader reads it (ReadyRows.qml's held)"
    );
}

#[test]
fn unwatched_it_sleeps_until_a_watch_however_stale_the_rows() {
    let fresh = Duration::from_mins(5);
    let stale = Some(fresh + Duration::from_secs(60));
    assert_eq!(
        waiting(false, stale, fresh),
        None,
        "stale rows nobody watches must not wake it at once, again and again"
    );
    assert_eq!(
        waiting(false, None, fresh),
        None,
        "never made, never watched"
    );
    assert_eq!(
        waiting(true, Some(Duration::from_mins(2)), fresh),
        Some(Duration::from_mins(3)),
        "watched, it wakes as the rows go stale"
    );
}

#[test]
fn it_sleeps_the_soonest_wait_of_the_places_watched() {
    let minute = Duration::from_mins(1);
    let four = Duration::from_mins(4);
    assert_eq!(soonest([Some(four), Some(minute)]), Some(minute));
    assert_eq!(soonest([Some(minute), Some(four)]), Some(minute));
    assert_eq!(
        soonest([None, Some(four)]),
        Some(four),
        "a place unwatched waits on nothing"
    );
    assert_eq!(
        soonest([None, None]),
        None,
        "nothing watched sleeps till a watch"
    );
}

#[test]
fn each_place_is_asked_of_cadence_by_its_own_flag_and_keeps_its_own_head() {
    let names: Vec<(&str, &str)> = PLACES.iter().map(|p| (p.name, p.flag)).collect();
    assert_eq!(
        names,
        [("asked", "--asked"), ("spec", "--served")],
        "Asked For, read in milliseconds, before Spec's seconds"
    );
    let printed = br#"{"rows": [], "head": {"said": "3 open"}}"#;
    let Made { head, .. } = parsed(printed, "asked").expect("a headline");
    assert_eq!(head["key"], "head:asked");
}

#[test]
fn only_asked_fors_read_is_given_his_order_each_rank_as_the_day_takes_one() {
    let asking = Asking {
        cadence: PathBuf::from("cadence"),
        words: PathBuf::from("words.json"),
        ranks: vec!["typing=launcher.,A".to_owned(), "rooms=B".to_owned()],
    };
    let words = |place: &Place| -> Vec<String> {
        let command = asked_of(&asking, place);
        let words = command
            .get_args()
            .map(|word| word.to_string_lossy().into_owned());
        words.collect()
    };
    let [asked, spec] = &PLACES;
    assert_eq!(
        words(asked),
        [
            "axes",
            "--asked",
            "words.json",
            "--rank",
            "typing=launcher.,A",
            "--rank",
            "rooms=B"
        ],
        "Asked For's read wasn't given each rank, highest first"
    );
    assert_eq!(
        words(spec),
        ["axes", "--served", "words.json"],
        "Spec's read, which takes no rank, was given one and so would fail"
    );
}

#[test]
fn a_headline_that_says_keep_is_served_beside_the_last_rows() {
    let mut kept = Kept::default();
    let rows = vec![json!({"key": "row:asked:b"}), json!({"key": "row:asked:a"})];
    let head = json!({"key": "head:asked", "kind": "head", "head": {"said": "2 open"}});
    kept.take(rows, vec![head]);
    let printed = br#"{"keep": true, "head": {"said": "can't read what you asked for now"}}"#;
    let made = parsed(printed, "asked").expect("a headline");
    assert_eq!(made.rows, None, "no rows of its own");
    let keys: Vec<Value> = last_rows(&kept)
        .iter()
        .map(|row| row["key"].clone())
        .collect();
    assert_eq!(
        keys,
        ["row:asked:b", "row:asked:a"],
        "in the order last shown"
    );
    // As the serving loop takes it, into this place's own kept.
    assert!(took(&mut kept, Some(made), || None), "the headline moved");
    assert_eq!(last_rows(&kept).len(), 2, "and its rows stay beside it");
    assert_eq!(
        kept.get("head:asked").expect("its headline")["head"]["said"],
        "can't read what you asked for now"
    );
    assert_eq!(last_rows(&Kept::default()), Vec::<Value>::new());
}

#[test]
fn a_place_cadence_made_nothing_of_is_headed_unread_beside_the_rows_it_served() {
    let unread = || {
        Some(json!({"key": "head:asked", "kind": "head",
        "head": {"said": "can't read what you asked for now", "glyph": "failed"}}))
    };
    let mut cold = Kept::default();
    assert!(
        took(&mut cold, None, unread),
        "a place never headed is headed unread"
    );
    assert_eq!(
        cold.get("head:asked").expect("its headline")["head"]["glyph"],
        "failed"
    );
    assert!(last_rows(&cold).is_empty(), "with no rows");
    let mut headed = Kept::default();
    headed.take(
        vec![json!({"key": "row:asked:a"})],
        vec![json!({"key": "head:asked", "kind": "head", "head": {"said": "1 open"}})],
    );
    assert!(
        took(&mut headed, None, unread),
        "one headed before is headed unread too"
    );
    assert_eq!(
        headed.get("head:asked").expect("its headline")["head"]["glyph"],
        "failed",
        "a read that stopped says so rather than the last headline"
    );
    let rows: Vec<Value> = last_rows(&headed)
        .iter()
        .map(|row| row["key"].clone())
        .collect();
    assert_eq!(rows, ["row:asked:a"], "beside the rows it served");
    assert!(
        !took(&mut headed, None, unread),
        "a second stopped read moves nothing"
    );
    let mut spec = Kept::default();
    spec.take(
        vec![json!({"key": "row:spec:a"})],
        vec![json!({"key": "head:spec", "kind": "head", "head": {"said": "1 due"}})],
    );
    assert!(
        !took(&mut spec, None, || None),
        "a place with no unread words keeps all it served"
    );
    assert_eq!(
        spec.get("head:spec").expect("its headline")["head"]["said"],
        "1 due"
    );
}

#[test]
fn the_unread_headline_is_the_launchers_words_for_it() {
    let folder = own_folder("words");
    let words = folder.join("words.json");
    std::fs::write(
        &words,
        r#"{"things": [{"id": "asked:head", "said": {"unread": "can't read it"}}]}"#,
    )
    .expect("the words written");
    let head = unread_head(&words, "asked").expect("Asked For's unread headline");
    assert_eq!(head["head"]["said"], "can't read it");
    assert_eq!(head["head"]["glyph"], "failed");
    assert_eq!(
        head["head"]["unread"], true,
        "an unread headline doesn't say that it is unread as data"
    );
    assert_eq!(unread_head(&words, "spec"), None, "Spec's words say none");
    let torn = words.with_extension("torn");
    std::fs::write(&torn, r#"{"things": [{"id": "asked:head", "sa"#)
        .expect("the torn words written");
    assert_eq!(
        unread_head(&torn, "asked"),
        None,
        "words that don't read as JSON serve no unread headline"
    );
    assert_eq!(
        unread_head(&words.with_extension("missing"), "asked"),
        None,
        "words that aren't there serve no unread headline"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_failed_read_heads_its_own_place_unread_and_no_other() {
    // `false` fails whatever it's asked, as a cadence whose read went
    // wrong, and the words are the launcher's own as cadence's tests
    // hold them, so each place's read runs as the serving loop runs it.
    let asking = Asking {
        cadence: PathBuf::from("false"),
        words: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/words.json")),
        ranks: Vec::new(),
    };
    let [asked, spec] = &PLACES;
    let mut asked_kept = Kept::default();
    assert!(
        read(&mut asked_kept, &asking, asked),
        "Asked For's failed read is headed unread, so it stops waiting"
    );
    assert_eq!(
        asked_kept.get("head:asked").expect("Asked For's headline")["head"],
        json!({"key": "head:asked", "place": "asked",
            "said": "can't read what you asked for now", "glyph": "failed", "unread": true}),
        "headed in Asked For's own words for what can't be read"
    );
    let mut spec_kept = Kept::default();
    spec_kept.take(
        vec![json!({"key": "row:spec:a"})],
        vec![json!({"key": "head:spec", "kind": "head", "head": {"said": "1 due"}})],
    );
    assert!(
        !read(&mut spec_kept, &asking, spec),
        "Spec's failed read moves nothing, since its words say no unread headline"
    );
    let keys: Vec<Value> = spec_kept
        .all()
        .map(|record| record["key"].clone())
        .collect();
    assert_eq!(
        keys,
        ["head:spec", "row:spec:a"],
        "Spec keeps all it served and heads no other place, whose headline it would \
         serve over"
    );
}

#[test]
fn a_read_past_its_deadline_is_stopped_and_one_within_it_is_kept() {
    let shell = std::env::var("BASH").unwrap_or_else(|_| "sh".to_owned());
    let mut quick = Command::new(&shell);
    quick.args(["-c", "echo made"]).stdout(Stdio::piped());
    assert_eq!(
        within(&mut quick, Duration::from_secs(5)),
        Ok(b"made\n".to_vec())
    );
    // What hangs is a child of its own, as cadence's git or niri msg
    // would be, its number written down to look for after. It's written
    // whole and then moved into place, since a redirection makes the
    // file before echo fills it, and a read stopped in between would
    // leave it empty, looking at no child at all (review of #6875, 152).
    let folder = own_folder("hung");
    let numbered = folder.join("hung");
    let mut hung = Command::new(&shell);
    hung.args([
        "-c",
        &format!(
            "sleep 30 & echo $! > {0}.part && mv {0}.part {0}; wait",
            numbered.display()
        ),
    ])
    .stdout(Stdio::piped());
    let started = Instant::now();
    let stopped = within(&mut hung, Duration::from_secs(1));
    assert!(
        stopped.as_ref().is_err_and(|why| why.contains("ran past")),
        "a hung cadence is said to have run past its time, not {stopped:?}"
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "a hung read is stopped at its deadline, not waited out"
    );
    let left = std::fs::read_to_string(&numbered).unwrap_or_default();
    let child: u32 = left.trim().parse().unwrap_or_else(|_| {
        panic!(
            "the hung child's number was never written before its read was stopped, so \
             no child would be looked at: {left:?}"
        )
    });
    let proc = format!("/proc/{child}/stat");
    // Gone, or dead and waiting on whoever reaps it now.
    let ended = || match std::fs::read_to_string(&proc) {
        Err(_) => true,
        Ok(stat) => stat.split(' ').nth(2) == Some("Z"),
    };
    let mut gone = ended();
    for _ in 0..50 {
        if gone {
            break;
        }
        thread::sleep(Duration::from_millis(20));
        gone = ended();
    }
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        gone,
        "what the read started is stopped with it, not left running"
    );
    let mut failing = Command::new(&shell);
    failing.args(["-c", "exit 3"]).stdout(Stdio::piped());
    assert!(
        within(&mut failing, Duration::from_secs(5)).is_err(),
        "a cadence ending in failure is no answer"
    );
}

#[test]
fn what_a_read_left_holding_its_output_is_stopped_once_it_ends() {
    let shell = std::env::var("BASH").unwrap_or_else(|_| "sh".to_owned());
    let folder = own_folder("left");
    let numbered = folder.join("left");
    // It ends at once, leaving a child of its own holding its output.
    let mut leaving = Command::new(&shell);
    leaving
        .args([
            "-c",
            &format!("sleep 30 & echo $! > {}", numbered.display()),
        ])
        .stdout(Stdio::piped());
    let started = Instant::now();
    let read = within(&mut leaving, Duration::from_secs(5));
    assert_eq!(read, Ok(Vec::new()), "read once what it left is stopped");
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "never waiting on what it left to let go of the pipe"
    );
    let left = std::fs::read_to_string(&numbered).expect("the left child's number");
    let proc = format!("/proc/{}/stat", left.trim());
    let ended = || match std::fs::read_to_string(&proc) {
        Err(_) => true,
        Ok(stat) => stat.split(' ').nth(2) == Some("Z"),
    };
    let mut gone = ended();
    for _ in 0..50 {
        if gone {
            break;
        }
        thread::sleep(Duration::from_millis(20));
        gone = ended();
    }
    let _ = std::fs::remove_dir_all(&folder);
    assert!(gone, "what it left is stopped, not left running");
}

#[test]
fn a_read_ended_at_its_deadline_still_waits_a_moment_for_its_output() {
    let minute = Duration::from_mins(1);
    let moment = Duration::from_millis(100);
    assert_eq!(
        output_wait(minute, Duration::from_millis(59_990)),
        moment,
        "a read ending 10 ms inside its deadline is given a moment, not 10 ms"
    );
    assert_eq!(
        output_wait(minute, Duration::from_millis(60_015)),
        moment,
        "one seen ended just past it, as the 20 ms look can, is given a moment too"
    );
    assert_eq!(
        output_wait(minute, Duration::from_secs(10)),
        Duration::from_secs(50),
        "one ending early waits out the rest of its deadline"
    );
}

#[test]
fn anything_else_reads_as_nothing_so_the_last_rows_stay() {
    assert_eq!(parsed(b"", "spec"), None, "nothing printed");
    assert_eq!(parsed(br#"{"rows": []}"#, "spec"), None, "no headline");
    assert_eq!(
        parsed(br#"{"head": {}, "rows": {}}"#, "spec"),
        None,
        "rows not a list"
    );
}
