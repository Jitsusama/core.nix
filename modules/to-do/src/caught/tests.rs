//! What caught.rs holds of itself: a file read as the node reads it, each
//! record worded from it, what is kept when one is unsound, and where a
//! change of the reviews receptor's opens.

use super::*;

fn at(time: &str) -> Timestamp {
    time.parse().expect("a time")
}

/// The receptors' folder holding `text` as `source`'s file.
fn holding(source: Source, text: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().expect("a folder");
    fs::write(source.file(folder.path()), text).expect("written");
    folder
}

const NOW: &str = "2026-12-06T21:00:00Z";

fn github(items: &str) -> String {
    format!(r#"{{"source": "github", "realm": "home", "items": [{items}]}}"#)
}

const TERN: &str = r#"{"repo": "jsama/tern", "number": 12, "reason": "review-asked",
    "since": "2026-12-06T20:00:00Z"}"#;

#[test]
fn a_change_kept_is_a_record_worded_from_what_its_file_says_and_no_author() {
    let folder = holding(
        Source::Github,
        &github(
            r#"{"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                "since": "2026-12-06T20:00:00Z", "by": "osprey-dev"}"#,
        ),
    );
    let mut caught = Caught::default();
    caught.read(folder.path());
    assert_eq!(
        caught.records(at(NOW)),
        [json!({
            "key": "caught:github:jsama/tern#12", "kind": "caught", "source": "github",
            "item": "review", "repo": "jsama/tern", "number": 12,
            "reason": "review-asked", "since": "2026-12-06T20:00:00Z", "order": 0,
            "cell": null,
        })],
        "a change is told by its repository and number, and never by its author"
    );
    assert_eq!(caught.standing(), json!({"state": "answering"}));
}

#[test]
fn each_source_is_told_in_its_own_word_the_newest_first() {
    let folder = holding(Source::Github, &github(TERN));
    fs::write(
        Source::Slack.file(folder.path()),
        r#"{"source": "slack", "realm": "home", "items": [{"repo": "jsama/skiff",
            "number": 3, "reason": "review-asked", "since": "2026-12-06T20:30:00Z"}]}"#,
    )
    .expect("written");
    fs::write(
        Source::Calls.file(folder.path()),
        r#"{"source": "calls", "realm": "home", "items": [{"event": "evt-7f3a",
            "reason": "summary-written", "since": "2026-12-06T19:30:00Z"}]}"#,
    )
    .expect("written");
    let mut caught = Caught::default();
    caught.read(folder.path());
    let records = caught.records(at(NOW));
    let told: Vec<_> = records
        .iter()
        .map(|record| {
            (
                record["key"].as_str().expect("a key"),
                record["item"].as_str().expect("an item"),
                record["order"].as_u64().expect("an order"),
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            ("caught:slack:jsama/skiff#3", "slack-link", 0),
            ("caught:github:jsama/tern#12", "review", 1),
            ("caught:calls:evt-7f3a", "call", 2),
        ]
    );
    assert_eq!(
        (&records[2]["event"], &records[2]["reason"]),
        (&json!("evt-7f3a"), &json!("summary-written")),
        "a call is told by its event: {}",
        records[2]
    );
}

#[test]
fn an_item_thirty_days_old_or_ahead_of_the_clock_is_left_out() {
    let folder = holding(
        Source::Github,
        &github(&format!(
            r#"{TERN},
            {{"repo": "jsama/tern", "number": 13, "reason": "review-asked",
                "since": "2026-11-06T21:00:00Z"}},
            {{"repo": "jsama/tern", "number": 14, "reason": "review-asked",
                "since": "2026-11-06T21:00:01Z"}},
            {{"repo": "jsama/tern", "number": 15, "reason": "review-asked",
                "since": "2026-12-06T21:00:01Z"}}"#
        )),
    );
    let mut caught = Caught::default();
    caught.read(folder.path());
    let numbers: Vec<_> = caught
        .records(at(NOW))
        .iter()
        .map(|record| record["number"].as_u64().expect("a number"))
        .collect();
    assert_eq!(
        numbers,
        [12, 14],
        "one first read thirty whole days ago, or after now, isn't kept"
    );
}

/// The node's GitHub receptor says how a review was asked since 15 Dec
/// 2026, and the reader refused its file whole for the word it didn't
/// know, every read: on Joel's laptop 331 journal lines in 80 minutes
/// said github's items weren't read, and after the daemon's next start
/// nothing was last read, so no review asked of him on GitHub was found
/// (17 Dec 2026). An author's word did the same on 7 Dec.
#[test]
fn a_word_the_reader_does_not_know_is_passed_over_and_the_rest_is_read() {
    let tern = |more: &str| TERN.replace('}', &format!(", {more}}}"));
    for (said, text) in [
        (
            "a change saying its review was asked of him directly",
            github(&tern(r#""by": "osprey-dev", "asked": "directly""#)),
        ),
        (
            "a change saying its review was asked through a team",
            github(&tern(r#""asked": {"through": "jsama/harbour"}"#)),
        ),
        (
            "an item saying a word no reader knows",
            github(&tern(r#""loud": 1"#)),
        ),
        (
            "a file saying a word of its own",
            format!(r#"{{"source": "github", "realm": "home", "items": [{TERN}], "loud": 1}}"#),
        ),
    ] {
        let folder = holding(Source::Github, &text);
        let mut caught = Caught::default();
        caught.read(folder.path());
        let records = caught.records(at(NOW));
        assert_eq!(
            caught.standing(),
            json!({"state": "answering"}),
            "{said} was said to fail"
        );
        assert_eq!(records.len(), 1, "{said} wasn't read");
        let told = records[0].to_string();
        assert!(
            ![r#""asked""#, "directly", "harbour", "osprey", "loud"]
                .iter()
                .any(|word| told.contains(word)),
            "{said} was told on: {told}"
        );
    }
}

#[test]
fn a_file_out_of_shape_keeps_what_was_last_read_and_says_it_is_failing() {
    let many = vec![TERN; MOST_ITEMS + 1].join(",");
    let large = format!("{}{}", github(TERN), " ".repeat(64 * 1024));
    for (text, why) in [
        ("{", "it isn't shaped as an items file is"),
        (
            &github(&format!(r#"{TERN}, {{"loud": 1}}"#)),
            "it isn't shaped as an items file is",
        ),
        (
            r#"{"source": "slack", "realm": "home", "items": []}"#,
            "it says it is another source's",
        ),
        (&github(&many), "it keeps more items than a file may"),
        (&large, "it is larger than an items file may be"),
        (
            &github(
                r#"{"event": "evt-7f3a", "reason": "summary-written",
                    "since": "2026-12-06T19:30:00Z"}"#,
            ),
            "it holds an item its source doesn't keep",
        ),
        (
            &github(
                r#"{"repo": "jsama/tern", "number": 12, "reason": "summary-written",
                    "since": "2026-12-06T20:00:00Z"}"#,
            ),
            "it holds an item kept for a reason its source doesn't keep one for",
        ),
        (
            &github(
                r#"{"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                    "since": "yesterday"}"#,
            ),
            "it holds an item first read at what is no time",
        ),
        (
            &github(
                r#"{"repo": "tern", "number": 12, "reason": "review-asked",
                    "since": "2026-12-06T20:00:00Z"}"#,
            ),
            "it names a change that isn't owner/name and a number",
        ),
        (
            &github(
                r#"{"repo": "jsama/tern?x", "number": 12, "reason": "review-asked",
                    "since": "2026-12-06T20:00:00Z"}"#,
            ),
            "it names a change that isn't owner/name and a number",
        ),
        (
            &github(
                r#"{"repo": "jsama/tern", "number": 0, "reason": "review-asked",
                    "since": "2026-12-06T20:00:00Z"}"#,
            ),
            "it names a change that isn't owner/name and a number",
        ),
    ] {
        let folder = holding(Source::Github, &github(TERN));
        let mut caught = Caught::default();
        caught.read(folder.path());
        fs::write(Source::Github.file(folder.path()), text).expect("written");
        caught.read(folder.path());
        assert_eq!(
            caught.records(at(NOW)).len(),
            1,
            "what was last read is kept past a file unsound, since {why}"
        );
        assert_eq!(
            caught.standing(),
            json!({"state": "failing",
                "reason": format!("github's items aren't read: {why}")}),
            "an unsound file is said, in words that say nothing it holds"
        );
    }
}

#[test]
fn a_file_that_is_a_link_or_no_plain_file_is_never_read() {
    let folder = holding(Source::Slack, &github(TERN));
    std::os::unix::fs::symlink(
        Source::Slack.file(folder.path()),
        Source::Github.file(folder.path()),
    )
    .expect("a link");
    fs::create_dir(Source::Calls.file(folder.path())).expect("a folder");
    let mut caught = Caught::default();
    caught.read(folder.path());
    assert_eq!(caught.records(at(NOW)), [] as [Value; 0]);
    assert_eq!(caught.standing()["state"], "failing", "{caught:?}");
}

#[test]
fn a_folder_not_there_keeps_nothing_and_one_that_is_a_link_keeps_what_was_read() {
    let folder = holding(Source::Github, &github(TERN));
    let mut caught = Caught::default();
    caught.read(&folder.path().join("receptors"));
    assert_eq!(caught.standing(), json!({"state": "absent"}));
    caught.read(folder.path());
    assert_eq!(caught.records(at(NOW)).len(), 1, "read");
    let link = folder.path().join("link");
    std::os::unix::fs::symlink(folder.path(), &link).expect("a link");
    caught.read(&link);
    assert_eq!(caught.records(at(NOW)).len(), 1, "kept past a link");
    assert_eq!(caught.standing()["state"], "failing");
    caught.read(&folder.path().join("receptors"));
    assert_eq!(
        caught.records(at(NOW)),
        [] as [Value; 0],
        "a folder gone keeps nothing"
    );
}

#[test]
fn a_say_naming_none_and_a_file_gone_each_keep_nothing() {
    let folder = holding(Source::Github, &github(TERN));
    let mut caught = Caught::default();
    caught.read(folder.path());
    fs::write(Source::Github.file(folder.path()), github("")).expect("written");
    caught.read(folder.path());
    assert_eq!(caught.records(at(NOW)), [] as [Value; 0], "named none");
    fs::write(Source::Github.file(folder.path()), github(TERN)).expect("written");
    caught.read(folder.path());
    fs::remove_file(Source::Github.file(folder.path())).expect("removed");
    caught.read(folder.path());
    assert_eq!(caught.records(at(NOW)), [] as [Value; 0], "its file gone");
    assert_eq!(caught.standing(), json!({"state": "answering"}));
}

/// The reviews receptor's file, keeping `items`.
fn reviews(items: &str) -> String {
    format!(r#"{{"source": "reviews", "realm": "work", "items": [{items}]}}"#)
}

#[test]
fn a_review_asked_elsewhere_opens_where_the_machine_says_and_nowhere_without() {
    let folder = holding(Source::Reviews, &reviews(TERN));
    fs::write(Source::Github.file(folder.path()), github(TERN)).expect("written");
    let place = place("https://changes.example");
    assert_eq!(place.as_deref(), Some("https://changes.example"));
    let mut caught = Caught::default().opening_reviews_at(place);
    caught.read(folder.path());
    let told: Vec<[Value; 3]> = caught
        .records(at(NOW))
        .into_iter()
        .map(|record| ["key", "item", "at"].map(|field| record[field].clone()))
        .collect();
    assert_eq!(
        told,
        [
            [
                json!("caught:github:jsama/tern#12"),
                json!("review"),
                Value::Null
            ],
            [
                json!("caught:reviews:jsama/tern#12"),
                json!("review-elsewhere"),
                json!("https://changes.example")
            ],
        ],
        "the same name in two files is two changes, the reviews one in a word of its own, \
         which a reader from before it takes for nothing, and alone in saying a place"
    );
    let mut placeless = Caught::default();
    placeless.read(folder.path());
    let records = placeless.records(at(NOW));
    assert_eq!(records.len(), 2, "told all the same");
    assert!(
        records.iter().all(|record| record.get("at").is_none()),
        "with no place said, none is told: {records:?}"
    );
}

#[test]
fn a_change_the_reviews_receptor_says_an_author_of_is_told_without_one() {
    let folder = holding(
        Source::Reviews,
        &reviews(
            r#"{"repo": "jsama/tern", "number": 12, "reason": "review-asked",
                "since": "2026-12-06T20:00:00Z", "by": "heron@harbour.example"}"#,
        ),
    );
    let mut caught = Caught::default();
    caught.read(folder.path());
    assert_eq!(
        caught.standing(),
        json!({"state": "answering"}),
        "a reviews file saying who wrote a change is its receptor's all the same"
    );
    assert_eq!(
        caught.records(at(NOW)),
        [json!({
            "key": "caught:reviews:jsama/tern#12", "kind": "caught", "source": "reviews",
            "item": "review-elsewhere", "repo": "jsama/tern", "number": 12,
            "reason": "review-asked", "since": "2026-12-06T20:00:00Z", "order": 0,
            "cell": null,
        })],
        "its change is told by its repository and number, and never by its author"
    );
}

#[test]
fn the_reviews_receptor_keeps_a_change_and_never_a_call() {
    for (unsound, why) in [
        (
            r#"{"event": "evt-7f3a", "reason": "summary-written",
                "since": "2026-12-06T20:00:00Z"}"#,
            "it holds an item its source doesn't keep",
        ),
        (
            r#"{"repo": "jsama/tern", "number": 12, "reason": "summary-written",
                "since": "2026-12-06T20:00:00Z"}"#,
            "it holds an item kept for a reason its source doesn't keep one for",
        ),
        (
            r#"{"repo": "https://x.example/jsama/tern", "number": 12,
                "reason": "review-asked", "since": "2026-12-06T20:00:00Z"}"#,
            "it names a change that isn't owner/name and a number",
        ),
    ] {
        let folder = holding(Source::Reviews, &reviews(unsound));
        let mut caught = Caught::default();
        caught.read(folder.path());
        assert_eq!(
            caught.standing(),
            json!({"state": "failing",
                "reason": format!("reviews' items aren't read: {why}")}),
            "{unsound}"
        );
        assert_eq!(caught.records(at(NOW)), [] as [Value; 0], "{unsound}");
    }
}

#[test]
fn a_reviews_file_is_read_as_mycelium_writes_one_and_never_with_a_place_of_its_own() {
    // As `mycelium receptors say reviews --owner jsama --item jsama/tern#7`
    // wrote it, byte for byte but for its names and its time.
    let written = concat!(
        r#"{"source":"reviews","realm":"work","items":[{"repo":"jsama/tern","number":7,"#,
        r#""reason":"review-asked","since":"2026-12-06T20:27:57.368449355Z"}]}"#
    );
    let folder = holding(Source::Reviews, written);
    let mut caught = Caught::default().opening_reviews_at(place("https://changes.example"));
    caught.read(folder.path());
    assert_eq!(caught.standing(), json!({"state": "answering"}));
    assert_eq!(
        caught.records(at(NOW)),
        [json!({
            "key": "caught:reviews:jsama/tern#7", "kind": "caught", "source": "reviews",
            "item": "review-elsewhere", "repo": "jsama/tern", "number": 7,
            "reason": "review-asked", "since": "2026-12-06T20:27:57.368449355Z",
            "order": 0, "cell": null, "at": "https://changes.example",
        })],
        "what mycelium wrote is one change, opening where this machine says"
    );
    // Where a change opens is this machine's to say: an item saying a
    // place, a host or a link of its own has that word passed over, as
    // any word the reader doesn't know is, so nothing a file's writer
    // says picks the page.
    for said in [
        r#""at": "https://elsewhere.example""#,
        r#""host": "elsewhere.example""#,
        r#""url": "https://elsewhere.example/jsama/tern/pull/7""#,
    ] {
        let item = format!(
            r#"{{"repo": "jsama/tern", "number": 7, "reason": "review-asked",
                "since": "2026-12-06T20:00:00Z", {said}}}"#
        );
        let folder = holding(Source::Reviews, &reviews(&item));
        let mut caught = Caught::default().opening_reviews_at(place("https://changes.example"));
        caught.read(folder.path());
        assert_eq!(
            caught.standing(),
            json!({"state": "answering"}),
            "an item saying {said} was said to fail"
        );
        let records = caught.records(at(NOW));
        assert_eq!(records.len(), 1, "an item saying {said} wasn't read");
        assert_eq!(
            records[0]["at"], "https://changes.example",
            "an item saying {said} opened where its writer said"
        );
        assert!(
            !records[0].to_string().contains("elsewhere.example"),
            "an item saying {said} had its writer's place told: {}",
            records[0]
        );
    }
}

#[test]
fn a_repository_is_an_owner_and_a_name_as_the_node_holds_each() {
    let longest = "a".repeat(100);
    for sound in [
        "jsama/tern",
        "a_b/c.d",
        "A-1/_x",
        "jsama/.github",
        "-jsama/tern",
        &format!("{longest}/{longest}"),
    ] {
        assert!(is_repo(sound), "{sound} is a repository's name");
    }
    for unsound in [
        "tern",
        "/tern",
        "jsama/",
        "jsama/tern/pull",
        "jsama/..",
        "../tern",
        "./.",
        "jsama/te rn",
        "jsama/tern?x",
        &format!("{longest}a/tern"),
        &format!("jsama/{longest}a"),
    ] {
        assert!(
            !is_repo(unsound),
            "{unsound} was taken as a repository's name"
        );
    }
}

#[test]
fn a_place_is_https_and_a_hosts_name_and_nothing_after() {
    let longest = format!("https://{}", "a".repeat(LONGEST_HOST));
    for sound in [
        "https://changes.example",
        "https://a",
        "https://a-1.b",
        &longest,
    ] {
        assert_eq!(place(sound).as_deref(), Some(sound), "{sound}");
    }
    let longer = format!("{longest}a");
    for unsound in [
        "",
        "https://",
        "http://changes.example",
        "changes.example",
        "https://changes.example/",
        "https://changes.example/pull",
        "https://someone@changes.example",
        "https://changes.example:8443",
        "https://changes.example?x=1",
        "https://changes.example#x",
        "https://Changes.example",
        "https://-changes.example",
        "https://changes.example.",
        "https://changes.example\n",
        "https://chang\u{e9}s.example",
        &longer,
    ] {
        assert_eq!(place(unsound), None, "{unsound:?}");
    }
}
