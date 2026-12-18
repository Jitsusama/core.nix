//! The cases of a main read on from where the hour before stopped
//! (`hour/mains.rs`): the misses and the replies are told what git says of
//! the main read whole, whether none of it is kept, it is kept to a tip
//! main still holds or to one it holds no more, and a main that won't read
//! is told unread whatever is kept of it.

use std::fs;

use super::tests::commit_at;
use super::*;
use crate::axes::landings::mirror::tests::git;

/// When each case's lines were filed, in seconds.
const FILED: i64 = 1_800_000_000;

/// A history in `root` the cases name `elsewhere`: its root, a change
/// merged the day before the lines were filed and one the day after.
fn history(root: &Path) -> PathBuf {
    let repo = root.join("elsewhere");
    fs::create_dir_all(&repo).expect("a scratch history");
    git(&repo, &["init", "-q", "-b", "main"]);
    commit_at(&repo, "the root", FILED - 2 * BEFORE);
    commit_at(&repo, "fix(x): before (#100)", FILED - DAY);
    commit_at(&repo, "fix(x): after (#200)", FILED + DAY);
    repo
}

/// How each of `changes` of `elsewhere` stands, as a reply filed at
/// [`FILED`] naming it alone is judged from the hour's folder `root`.
fn stands(root: &Path, repo: &Path, changes: &[u64]) -> BTreeMap<u64, Live> {
    let said: Vec<(String, i64)> = changes
        .iter()
        .map(|number| (format!("elsewhere #{number}"), FILED))
        .collect();
    let checkouts = [format!("elsewhere={}", repo.display())];
    let lives = live(&said, root, &checkouts, "").expect("the changes judged");
    changes
        .iter()
        .filter_map(|number| {
            let live = lives.judged.get(&(format!("elsewhere #{number}"), FILED))?;
            Some((*number, *live))
        })
        .collect()
}

/// What the hour keeps of `elsewhere`'s main in its folder `root`.
fn kept(root: &Path) -> Value {
    let text = fs::read_to_string(root.join("mains/elsewhere.json")).expect("the main kept");
    serde_json::from_str(&text).expect("the main kept as JSON")
}

/// Keeps `main` as what the hour kept of `elsewhere`'s main.
fn keep(root: &Path, main: &Value) {
    fs::write(root.join("mains/elsewhere.json"), main.to_string()).expect("the main kept");
}

#[test]
fn a_main_never_read_is_read_whole_and_kept_to_its_tip() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let repo = history(scratch.path());
    assert_eq!(
        stands(scratch.path(), &repo, &[100, 200]),
        BTreeMap::from([(100, Live::No), (200, Live::Runs)]),
        "a main with none of it kept wasn't read as git says it"
    );
    assert_eq!(
        kept(scratch.path())["tip"].as_str(),
        Some(git(&repo, &["rev-parse", "main"]).as_str()),
        "a main read whole wasn't kept to the tip it was read to"
    );
}

/// The kept line is told from git's by a change only it names: a main
/// walked again from its oldest line wouldn't find that one.
#[test]
fn a_main_kept_to_a_tip_it_holds_is_read_on_from_there() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let repo = history(scratch.path());
    stands(scratch.path(), &repo, &[200]);
    let mut main = kept(scratch.path());
    let commits = main["commits"].as_array_mut().expect("its commits kept");
    let newest = commits.first_mut().expect("its newest commit kept");
    newest["said"] = "fix(x): only the kept line says (#250)".into();
    keep(scratch.path(), &main);
    commit_at(&repo, "fix(x): since (#300)", FILED + 2 * DAY);
    assert_eq!(
        stands(scratch.path(), &repo, &[250, 300]),
        BTreeMap::from([(250, Live::Runs), (300, Live::Runs)]),
        "a main kept to its tip was walked again, or what merged since wasn't read"
    );
    assert_eq!(
        kept(scratch.path())["tip"].as_str(),
        Some(git(&repo, &["rev-parse", "main"]).as_str()),
        "a main read on wasn't kept to the tip it was read on to"
    );
}

/// A main rewritten under its kept tip, and a kept tip that names no
/// commit there: read on from either, the line kept of a merge main holds
/// no more would still count as its fix.
#[test]
fn a_main_kept_to_a_tip_it_holds_no_more_is_read_whole() {
    for gone in [false, true] {
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let repo = history(scratch.path());
        stands(scratch.path(), &repo, &[200]);
        git(&repo, &["reset", "-q", "--hard", "HEAD~1"]);
        commit_at(&repo, "fix(x): in its place (#400)", FILED + DAY);
        if gone {
            let mut main = kept(scratch.path());
            main["tip"] = "0".repeat(40).into();
            keep(scratch.path(), &main);
        }
        assert_eq!(
            stands(scratch.path(), &repo, &[200, 400]),
            BTreeMap::from([(200, Live::No), (400, Live::Runs)]),
            "a main that left its kept tip (gone from the checkout: {gone}) was read on from it"
        );
        assert_eq!(
            kept(scratch.path())["tip"].as_str(),
            Some(git(&repo, &["rev-parse", "main"]).as_str()),
            "a main read whole again wasn't kept to its new tip"
        );
    }
}

#[test]
fn a_main_that_wont_read_is_unread_whatever_is_kept_of_it() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    let repo = history(scratch.path());
    stands(scratch.path(), &repo, &[200]);
    let before = kept(scratch.path());
    fs::rename(&repo, scratch.path().join("moved")).expect("the checkout moved away");
    let said = [("elsewhere #200".to_owned(), FILED)];
    let checkouts = [format!("elsewhere={}", repo.display())];
    assert_eq!(
        live(&said, scratch.path(), &checkouts, "").expect("the changes judged"),
        Lives::default(),
        "a reply naming a change in a main that didn't read was judged by what was kept of it"
    );
    assert_eq!(
        kept(scratch.path()),
        before,
        "a main that didn't read lost what was kept of it"
    );
}
