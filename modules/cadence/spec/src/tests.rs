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

/// A read that made something of its place, moving what's served or not.
pub(super) fn read_well(moved: bool) -> Took {
    let stopped = false;
    Took { moved, stopped }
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

// Rows nobody watches are woken for until a look has said their
// headline unread, and then left: as they go stale, and at once where
// they went stale since the look, which a look and a wait that read the
// clock apart would leave unsaid with no wake to come. Once said, stale
// ones wake nothing, or it would wake at once again and again. Rows
// with no age that no look has settled, as where the clock went back
// between the look and the wait, are looked at again at once.
#[test]
fn unwatched_rows_are_woken_for_until_said_unread_and_then_left() {
    let fresh = Duration::from_mins(5);
    let stale = Some(fresh + Duration::from_secs(60));
    let young = Some(Duration::from_mins(2));
    let waits = [
        waiting(false, stale, fresh, true),
        waiting(false, None, fresh, true),
        waiting(false, young, fresh, false),
        waiting(false, Some(fresh), fresh, false),
        waiting(false, stale, fresh, false),
        waiting(true, young, fresh, false),
        waiting(false, None, fresh, false),
    ];
    let three = Some(Duration::from_mins(3));
    assert_eq!(
        waits,
        [
            None,
            None,
            three,
            Some(Duration::ZERO),
            Some(Duration::ZERO),
            three,
            Some(Duration::ZERO)
        ],
        "rows weren't woken for until their headline was said unread, or were after"
    );
}

// A place is read where it's watched and its rows are stale or never
// made, headed unread where nobody watches and they're stale, since
// nothing makes them again, and left where they're fresh, watched or
// not.
#[test]
fn a_place_is_read_headed_unread_or_left_by_who_watches_and_how_old_it_is() {
    let fresh = Duration::from_mins(5);
    let (young, old) = (Some(Duration::from_mins(2)), Some(fresh));
    let older = Some(fresh + Duration::from_secs(1));
    let looks = [
        (true, None),
        (true, old),
        (true, older),
        (true, young),
        (false, young),
        (false, old),
        (false, older),
        (false, None),
    ]
    .map(|(watched, since)| look(watched, since, fresh));
    assert_eq!(
        looks,
        [
            Look::Read,
            Look::Read,
            Look::Read,
            Look::Leave,
            Look::Leave,
            Look::Unread,
            Look::Unread,
            Look::Unread
        ],
        "a place wasn't read, headed unread or left by who watches it and how old it is"
    );
}

// A headline kept is headed unread as data and in no word, with why,
// and loses the counts it carried, so what forgets to ask whether it is
// unread finds no count to take as now: once, since a second look finds
// it said, and never where no headline is kept. A read that failed says
// so over one gone stale, and going stale says nothing over that.
#[test]
fn a_kept_headline_is_said_unread_once_with_why_and_loses_its_counts() {
    let mut kept = Kept::default();
    let never = unread_kept(&mut kept, "stale");
    kept.take(
        vec![json!({"key": "row:spec:a"})],
        vec![json!({"key": "head:spec", "kind": "head",
            "head": {"said": "all in spec", "out": 0, "read": 3, "of": 3, "unread": false}})],
    );
    let stale = [
        unread_kept(&mut kept, "stale"),
        unread_kept(&mut kept, "stale"),
    ];
    let head = |kept: &Kept| kept.get("head:spec").expect("its headline")["head"].clone();
    let gone_stale = head(&kept);
    let failed = [
        unread_kept(&mut kept, "failed"),
        unread_kept(&mut kept, "stale"),
    ];
    assert_eq!(
        (never, stale, failed),
        (false, [true, false], [true, false]),
        "a kept headline wasn't said unread once for each why, or one never kept was"
    );
    assert_eq!(
        (gone_stale, head(&kept)),
        (
            json!({"said": "all in spec", "unread": true, "why": "stale"}),
            json!({"said": "all in spec", "unread": true, "why": "failed"})
        ),
        "a kept headline said unread lost its words, kept a count, or didn't say why"
    );
    assert_eq!(last_rows(&kept).len(), 1, "its rows didn't stay beside it");
}

// A headline said unread keeps who it is and what it says and nothing
// else, so a count cadence comes to add is taken off without being
// named here: Asked For's, which goes stale a minute after its watcher
// leaves, and one of a name nobody listed. One that arrives unread with
// counts, as cadence's own once did where none of his was read, loses
// them as it is taken, and going stale after moves nothing.
#[test]
fn a_headline_said_unread_keeps_only_who_it_is_and_what_it_says() {
    let mut kept = Kept::default();
    kept.take(
        vec![],
        vec![json!({"key": "head:asked", "kind": "head",
            "head": {"key": "head:asked", "place": "asked", "said": "1 of 3 with no one on it",
                "glyph": "failed", "hue": "warn", "open": 3, "off": 1, "late": 2,
                "unread": false}})],
    );
    let stale = unread_kept(&mut kept, "stale");
    let asked = kept.get("head:asked").expect("its headline")["head"].clone();
    let mut kept = Kept::default();
    let head = json!({"key": "head:spec", "kind": "head",
        "head": {"said": "not read yet", "out": 0, "read": 0, "of": 3, "unread": true,
            "why": "none read"}});
    let rows = Some(vec![]);
    let taken = took(&mut kept, Some(Made { rows, head }), || None, true);
    let after = unread_kept(&mut kept, "stale");
    assert_eq!(
        (
            stale,
            asked,
            taken,
            after,
            kept.get("head:spec").map(|head| head["head"].clone())
        ),
        (
            true,
            json!({"key": "head:asked", "place": "asked", "said": "1 of 3 with no one on it",
                "glyph": "failed", "hue": "warn", "unread": true, "why": "stale"}),
            true,
            false,
            Some(json!({"said": "not read yet", "unread": true, "why": "none read"}))
        ),
        "a headline said unread kept a count, or lost who it is, what it says or how \
         the launcher draws it"
    );
    // One cadence made unread with no why: cadence ran, so no read
    // failed, and it says unread only where none of his was read.
    let mut bare = Kept::default();
    let head = json!({"key": "head:spec", "kind": "head",
        "head": {"said": "not read yet", "out": 0, "unread": true}});
    let rows = Some(vec![]);
    took(&mut bare, Some(Made { rows, head }), || None, true);
    assert_eq!(
        bare.get("head:spec").map(|head| head["head"].clone()),
        Some(json!({"said": "not read yet", "unread": true, "why": "none read"})),
        "a headline cadence made unread with no why was said as a read that failed"
    );
}

// The look and the wait together, as the loop makes them, by a clock
// made up: rows nobody watches that go stale between a look and its
// wait are looked at again at once, said unread by that look, and then
// waited for no more, whether a headline is kept, none is, or the one
// kept was unread already, where a wait settled by whether the look
// moved anything would wake at once for good. So too where the clock
// goes back behind the rows' making between the two.
#[test]
fn an_unwatched_place_gone_stale_is_looked_at_once_more_and_then_left() {
    let fresh = Duration::from_mins(5);
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let turns = |mut stood: Stood, moments: [(u64, u64); 2]| {
        moments.map(|(looks, waits)| {
            let (now, ended) = ((false, at(looks)), || at(looks));
            let (did, _) = looked(&mut stood, now, fresh, |_| read_well(false), ended);
            (did, wait_of(&stood, (false, at(waits)), fresh))
        })
    };
    let made = |head: Option<Value>| {
        let mut stood = Stood {
            made: Some(at(100)),
            ..Stood::default()
        };
        if let Some(head) = head {
            stood.kept.take(
                vec![],
                vec![json!({"key": "head:spec", "kind": "head", "head": head})],
            );
        }
        stood
    };
    let read = json!({"said": "1 due", "out": 1, "unread": false});
    let failed = json!({"said": "1 due", "unread": true, "why": "failed"});
    let stale = [(399, 401), (401, 402)];
    let once = || [(Look::Leave, Some(Duration::ZERO)), (Look::Unread, None)];
    assert_eq!(
        [
            turns(made(None), stale),
            turns(made(Some(read)), stale),
            turns(made(Some(failed)), stale),
            turns(made(None), [(200, 50), (50, 51)]),
        ],
        [once(), once(), once(), once()],
        "an unwatched place gone stale wasn't looked at once more and then left"
    );
    assert_eq!(
        turns(made(None), [(500, 501), (502, 503)]).map(|(_, wait)| wait),
        [None, None],
        "a place said unread was woken for again"
    );
    // A place said unread and left, then read under a watch that ends:
    // it is waited for again as any read one is, until its rows go stale.
    let mut stood = made(None);
    let unmoved = |_: &mut Kept| read_well(false);
    let settling = looked(&mut stood, (false, at(401)), fresh, unmoved, || at(401)).0;
    let left = wait_of(&stood, (false, at(402)), fresh);
    let moved = |_: &mut Kept| read_well(true);
    let reading = looked(&mut stood, (true, at(500)), fresh, moved, || at(500)).0;
    assert_eq!(
        (
            settling,
            left,
            reading,
            wait_of(&stood, (false, at(501)), fresh)
        ),
        (
            Look::Unread,
            None,
            Look::Read,
            Some(Duration::from_secs(299))
        ),
        "a place read again after it was said unread and left stayed left, so its rows \
         would go stale with nothing said of it"
    );
}

// The loop's own look at a place, stepped through a day by a clock made
// up: read while watched, left while its rows are fresh, said unread
// once as they go stale with nobody watching, read again when a watch
// comes, and read too where the clock has gone back behind its making.
#[test]
fn a_look_reads_a_watched_place_and_says_an_unwatched_stale_one_unread_once() {
    let fresh = Duration::from_mins(5);
    let at = |seconds: u64| std::time::UNIX_EPOCH + Duration::from_secs(1_000_000 + seconds);
    let (mut stood, mut reads) = (Stood::default(), 0);
    let mut step = |watched: bool, seconds: u64| {
        let read = |kept: &mut Kept| {
            reads += 1;
            let head = json!({"key": "head:spec", "kind": "head",
                "head": {"said": "1 due", "out": 1, "unread": false}});
            let rows = Some(vec![json!({"key": "row:spec:a"})]);
            read_well(took(kept, Some(Made { rows, head }), || None, true))
        };
        let now = (watched, at(seconds));
        let did = looked(&mut stood, now, fresh, read, || at(seconds));
        let head = stood.kept.get("head:spec").expect("its headline");
        (
            did,
            head["head"]["unread"].clone(),
            head["head"]["out"].clone(),
        )
    };
    let day = [
        step(true, 0),
        step(false, 120),
        step(false, 300),
        step(false, 301),
        step(true, 302),
        step(true, 100),
    ];
    let read = |moved: bool| ((Look::Read, moved), json!(false), json!(1));
    assert_eq!(
        day,
        [
            read(true),
            ((Look::Leave, false), json!(false), json!(1)),
            ((Look::Unread, true), json!(true), Value::Null),
            ((Look::Unread, false), json!(true), Value::Null),
            read(true),
            read(false),
        ],
        "a place wasn't read, left, said unread once and read again through its day"
    );
    assert_eq!(
        reads, 3,
        "cadence was asked for its rows other than at each read"
    );
}

#[test]
fn it_sleeps_the_soonest_of_the_places_waits() {
    let brief = Duration::from_secs(10);
    let longer = Duration::from_secs(20);
    let four = Duration::from_mins(4);
    assert_eq!(soonest([Some(longer), Some(brief)]), Some(brief));
    assert_eq!(soonest([Some(brief), Some(four)]), Some(brief));
    assert_eq!(
        soonest([None, Some(longer)]),
        Some(longer),
        "a place that waits on nothing is left out"
    );
    assert_eq!(
        soonest([Some(four), None]),
        Some(NAP),
        "a wait is slept a nap at a time, since the clock it sleeps by stands still while \
         the machine does, and a night asleep would leave its rows read as now"
    );
    assert_eq!(
        soonest([None, None]),
        None,
        "no place waiting sleeps till a watch begins or ends"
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
    assert!(
        took(&mut kept, Some(made), || None, true),
        "the headline moved"
    );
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
        "head": {"said": "can't read what you asked for now", "glyph": "failed",
            "unread": true}}))
    };
    let mut cold = Kept::default();
    assert!(
        took(&mut cold, None, unread, true),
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
        took(&mut headed, None, unread, true),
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
        !took(&mut headed, None, unread, true),
        "a second stopped read moves nothing"
    );
    // A place whose headline the launcher draws a step away from its
    // rows is served the unread headline alone, and the rows a read
    // makes after come back whole (stopped_tests.rs).
    let apart = [
        took(&mut headed, None, unread, false),
        took(&mut headed, None, unread, false),
    ];
    assert_eq!(
        (apart, last_rows(&headed), headed.all().count()),
        ([true, false], vec![], 1),
        "rows a step away from their headline were left beside one said unread, or a \
         second stopped read moved something"
    );
    // Words that name no unread headline for a place serve none.
    let mut spec = Kept::default();
    assert!(
        !took(&mut spec, None, || None, false),
        "a place with no unread words and no headline yet was served one"
    );
    spec.take(
        vec![json!({"key": "row:spec:a"})],
        vec![json!({"key": "head:spec", "kind": "head",
            "head": {"said": "1 due", "out": 1, "unread": false}})],
    );
    let stopped = [
        took(&mut spec, None, || None, false),
        took(&mut spec, None, || None, false),
    ];
    assert_eq!(
        stopped,
        [true, false],
        "a place with no unread words wasn't headed unread once by a read that stopped"
    );
    assert_eq!(
        spec.get("head:spec").expect("its headline")["head"],
        json!({"said": "1 due", "unread": true, "why": "failed"}),
        "a read that stopped left the last count said as now, or took its words"
    );
    let again = json!({"key": "head:spec", "kind": "head",
        "head": {"said": "1 due", "out": 1, "unread": false}});
    let made = Made {
        rows: None,
        head: again.clone(),
    };
    assert!(
        took(&mut spec, Some(made), || None, false),
        "a read made after one that stopped moved nothing"
    );
    assert_eq!(
        spec.get("head:spec"),
        Some(&again),
        "a headline read again still said it was unread"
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
        (&head["head"]["unread"], &head["head"]["why"]),
        (&json!(true), &json!("failed")),
        "an unread headline doesn't say that it is unread, and why, as data"
    );
    assert_eq!(
        unread_head(&words, "spec"),
        None,
        "words naming no headline for a place served one"
    );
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
    let at = SystemTime::UNIX_EPOCH;
    let mut asked_kept = Kept::default();
    asked_kept.take(vec![json!({"key": "row:asked:a"})], vec![]);
    let stopped = |moved: bool| Took {
        moved,
        stopped: true,
    };
    assert_eq!(
        (
            read(&mut asked_kept, &asking, asked, at),
            last_rows(&asked_kept).len()
        ),
        (stopped(true), 1),
        "Asked For's failed read is headed unread, so it stops waiting, over the rows \
         it served, which its page draws the headline over"
    );
    assert_eq!(
        asked_kept.get("head:asked").expect("Asked For's headline")["head"],
        json!({"key": "head:asked", "place": "asked",
            "said": "can't read what you asked for now", "glyph": "failed", "unread": true,
            "why": "failed"}),
        "headed in Asked For's own words for what can't be read"
    );
    let mut spec_kept = Kept::default();
    spec_kept.take(
        vec![json!({"key": "row:spec:a"})],
        vec![json!({"key": "head:spec", "kind": "head", "head": {"said": "1 due"}})],
    );
    let reads = [(); 2].map(|()| read(&mut spec_kept, &asking, spec, at));
    assert_eq!(
        (
            reads,
            reads.map(|took| newly_unread("spec", took).is_some())
        ),
        ([stopped(true), stopped(false)], [true, false]),
        "Spec's failed read didn't head what it kept unread once, or the journal wasn't \
         told once that it did"
    );
    assert_eq!(
        newly_unread("spec", read_well(true)),
        None,
        "the journal was told a read that made something said its headline unread"
    );
    assert_eq!(
        spec_kept.get("head:spec").expect("Spec's headline")["head"],
        json!({"key": "head:spec", "place": "spec",
            "said": "can't read what's in spec now", "glyph": "failed", "unread": true,
            "why": "failed"}),
        "Spec's failed read left the last headline's words, which the launcher draws as \
         read, where its own words for what can't be read go"
    );
    let keys: Vec<Value> = spec_kept
        .all()
        .map(|record| record["key"].clone())
        .collect();
    assert_eq!(
        keys,
        ["head:spec"],
        "Spec's failed read left rows a step away from the headline that says they can't \
         be read, or headed another place, whose headline it would serve over"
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
