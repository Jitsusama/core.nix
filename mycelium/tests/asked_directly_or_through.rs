//! `mycelium receptors say github` as GitHub's receptor runs it with
//! how a review was asked of its person: of the person's own login,
//! or through a team, kept in the items file and told in the words a
//! cell reads, and that nothing but those two ways, and no other
//! receptor's word, is kept.

use std::fs;
use std::path::Path;
use std::process::Output;

use mycelium::feed::{self, Item};
use mycelium::receptor::Source;
use receptor_reading::{reading, refusal};

mod receptor_reading;
mod receptor_say;

/// What every refusal of a way ends on.
const WAYS: &str = "the ways it takes are `directly` and `through:ORG/SLUG`";

/// The most characters a refusal of a way says.
const LONGEST_REFUSAL: usize = 240;

/// The items file `source`'s receptor wrote in `dir`.
fn file(dir: &Path, source: &str) -> std::path::PathBuf {
    dir.join("receptors").join(format!("{source}.items.json"))
}

/// The items file `source`'s receptor wrote in `dir`, as JSON.
fn written(dir: &Path, source: &str) -> serde_json::Value {
    serde_json::from_slice(&fs::read(file(dir, source)).expect("written")).expect("JSON")
}

/// What the node reads of `source`'s items in `dir`, none where it
/// holds the file unsound.
fn read(dir: &Path, source: Source) -> Option<Vec<Item>> {
    feed::read(
        &dir.join("receptors"),
        source,
        "work",
        jiff::Timestamp::now(),
    )
}

/// GitHub's receptor saying its three changes, kestrel's asked
/// directly, skiff's through a team and heron's in no way said.
fn said_three(dir: &Path) -> Output {
    reading(
        dir,
        "github",
        &[
            "--owner",
            "jsama",
            "--item",
            "jsama/kestrel#12@osprey",
            "--asked",
            "jsama/kestrel#12=directly",
            "--item",
            "jsama/skiff#3",
            "--asked",
            "jsama/skiff#3=through:kestrel-co/infra",
            "--item",
            "jsama/heron#4",
        ],
    )
}

#[test]
fn github_says_how_each_review_was_asked_and_the_cell_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = said_three(dir.path());
    assert!(
        said.status.success(),
        "a say of how reviews were asked was refused: {}",
        String::from_utf8_lossy(&said.stderr)
    );

    let written = written(dir.path(), "github");
    let mut asked: Vec<(String, Option<serde_json::Value>)> = written["items"]
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            let change = format!(
                "{}#{}",
                item["repo"].as_str().expect("a repo"),
                item["number"]
            );
            (change, item.get("asked").cloned())
        })
        .collect();
    asked.sort_by(|one, other| one.0.cmp(&other.0));
    assert_eq!(
        asked,
        [
            ("jsama/heron#4".to_owned(), None),
            (
                "jsama/kestrel#12".to_owned(),
                Some(serde_json::json!("directly"))
            ),
            (
                "jsama/skiff#3".to_owned(),
                Some(serde_json::json!({"through": "kestrel-co/infra"}))
            ),
        ],
        "each change keeps the way said of it, and one said in no way keeps no `asked`: \
         {written}"
    );

    let items = read(dir.path(), Source::Github).expect("the node reads the file as sound");
    let mut words: Vec<String> = items
        .iter()
        .map(|item| item.words(Source::Github))
        .collect();
    words.sort();
    assert_eq!(
        words,
        [
            "github: your person's review is asked on jsama/heron#4",
            "github: your person's review is asked on jsama/kestrel#12, asked of your person \
             directly",
            "github: your person's review is asked on jsama/skiff#3, asked of your person \
             through team kestrel-co/infra",
        ],
        "each cell is told how its review was asked, and heron's words stand as they were"
    );
}

#[test]
fn a_way_no_review_is_asked_in_is_refused_and_ends_on_the_two_ways() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = said_three(dir.path());
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let stood = fs::read(file(dir.path(), "github")).expect("written");

    let long = format!("jsama/kestrel#12=through:kestrel-co/{}", "a".repeat(101));
    for (planted, why) in [
        ("jsama/kestrel#12=sideways", "a way that is neither"),
        ("jsama/kestrel#12=through:", "a team that is nothing"),
        ("jsama/kestrel#12=through:kestrel-co", "a team with no slug"),
        (
            "jsama/kestrel#12=through:kestrel-co/",
            "a team whose slug is empty",
        ),
        (
            "jsama/kestrel#12=through:-bad/infra",
            "an organisation no login could be",
        ),
        (long.as_str(), "a slug past 100 characters"),
        (
            "jsama/kestrel#12=through:kestrel-co/run the deploy",
            "a slug with spaces",
        ),
        ("jsama/kestrel#12=Directly", "a way said in another case"),
        ("jsama/kestrel#12", "a way with no ="),
        ("jsama/wren#9=directly", "a change not among the items"),
    ] {
        let said = reading(
            dir.path(),
            "github",
            &[
                "--owner",
                "jsama",
                "--item",
                "jsama/kestrel#12",
                "--asked",
                planted,
            ],
        );
        let words = refusal(&said, why);
        assert!(
            words.trim_end().ends_with(WAYS),
            "{why}, {planted:?}, wasn't refused ending on the two ways: {words}"
        );
        assert!(
            words.trim_end().chars().count() <= LONGEST_REFUSAL,
            "the refusal of {why} runs past {LONGEST_REFUSAL} characters: {words}"
        );
        assert!(
            !words.contains("run the deploy") && !words.contains("wren"),
            "the refusal of {why} says back words it was given: {words}"
        );
    }

    for twice in [
        [
            "jsama/kestrel#12=directly",
            "jsama/kestrel#12=through:kestrel-co/infra",
        ],
        [
            "jsama/kestrel#12=through:kestrel-co/infra",
            "jsama/kestrel#12=through:kestrel-co/apps",
        ],
    ] {
        let said = reading(
            dir.path(),
            "github",
            &[
                "--owner",
                "jsama",
                "--item",
                "jsama/kestrel#12",
                "--asked",
                twice[0],
                "--asked",
                twice[1],
            ],
        );
        let words = refusal(&said, "one change asked in two ways");
        assert!(
            words.contains("jsama/kestrel#12") && words.trim_end().ends_with(WAYS),
            "{twice:?} wasn't refused as one change asked in two ways: {words}"
        );
    }
    assert_eq!(
        fs::read(file(dir.path(), "github")).expect("written"),
        stood,
        "each say refused left the items as they stood"
    );
}

#[test]
fn only_githubs_receptor_says_how_a_review_was_asked() {
    for source in ["slack", "reviews"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let said = reading(
            dir.path(),
            source,
            &[
                "--owner",
                "jsama",
                "--item",
                "jsama/kestrel#12",
                "--asked",
                "jsama/kestrel#12=directly",
            ],
        );
        let words = refusal(&said, &format!("a way said by the {source} receptor"));
        assert!(
            words.contains(&format!(
                "only GitHub's receptor says how a review was asked, never the {source} \
                 receptor: leave --asked out"
            )),
            "the {source} receptor wasn't told only GitHub's says how a review was asked, \
             and to leave --asked out: {words}"
        );
        assert!(
            !dir.path().join("receptors").exists(),
            "and nothing of the {source} receptor's was written"
        );
    }
}

#[test]
fn a_file_holding_a_way_no_receptor_writes_is_read_as_unsound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let said = said_three(dir.path());
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let sound = written(dir.path(), "github");

    for (planted, why) in [
        (serde_json::json!(null), "`asked` that says nothing"),
        (serde_json::json!("sideways"), "a way that is neither"),
        (
            serde_json::json!({"through": "kestrel-co"}),
            "a team with no slug",
        ),
        (
            serde_json::json!({"through": "kestrel-co/run it"}),
            "a slug with a space",
        ),
        (
            serde_json::json!({"through": 7}),
            "a team that is no string",
        ),
        (
            serde_json::json!({"through": "kestrel-co/infra", "by": "osprey"}),
            "a team with a key besides",
        ),
    ] {
        let mut written = sound.clone();
        written["items"][0]["asked"] = planted;
        fs::write(file(dir.path(), "github"), written.to_string()).expect("written over");
        assert_eq!(
            read(dir.path(), Source::Github),
            None,
            "a file whose item holds {why} was read as sound"
        );
    }

    let said = reading(
        dir.path(),
        "slack",
        &["--owner", "jsama", "--item", "jsama/kestrel#12"],
    );
    assert!(
        said.status.success(),
        "{}",
        String::from_utf8_lossy(&said.stderr)
    );
    let mut slacks = written(dir.path(), "slack");
    slacks["items"][0]["asked"] = serde_json::json!("directly");
    fs::write(file(dir.path(), "slack"), slacks.to_string()).expect("written over");
    assert_eq!(
        read(dir.path(), Source::Slack),
        None,
        "a Slack file whose item says how its review was asked was read as sound"
    );
}
