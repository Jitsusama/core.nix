//! The tokens fed beside a lend: each minted by its command when none is
//! held or the one held runs short, fed only while its own `exp`, or its
//! feed's `every_s`, says it stands, and written on a worker readable by
//! its folder's group alone, taken away once it is handed no more.
//! Time is the number each call is given, so nothing waits on the clock.

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::*;
use crate::lend::lender::feeds::Hand;
use crate::lend::{Fed, Key};

/// When each test begins, in seconds since the epoch.
const NOW: i64 = 1_900_000_000;

/// A token's whole life.
const DAY: i64 = 24 * 60 * 60;

/// A token claiming `claims`, shaped as a JSON web token is.
fn token(claims: &serde_json::Value) -> String {
    format!("e30.{}.signed", URL_SAFE_NO_PAD.encode(claims.to_string()))
}

/// A token that runs out at `until`.
fn lasting(until: i64) -> String {
    token(&json!({"exp": until}))
}

/// The feed `name` handed as `token`, standing until `until`.
fn handed(name: &str, token: &str, until: i64) -> Fed {
    Fed {
        name: name.to_owned(),
        token: Key(token.to_owned()),
        until,
    }
}

/// The names of what is in `folder`, in order.
fn listed(folder: &Path) -> Vec<String> {
    let mut left: Vec<String> = fs::read_dir(folder)
        .expect("listed")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    left.sort();
    left
}

/// The names of what is in `folder` but the record of what was written.
fn written(folder: &Path) -> Vec<String> {
    let mut left = listed(folder);
    left.retain(|name| name != feeds::RECORD);
    left
}

/// A feeds file in a folder of its own, naming one feed, `delta`, whose
/// command counts each time it runs, then runs what it is given.
struct Feeding {
    folder: tempfile::TempDir,
    feeds: feeds::Feeds,
    /// The command `delta` names.
    command: serde_json::Value,
}

impl Feeding {
    /// Feeds whose `delta` prints `printed` as its token.
    fn printing(printed: &str) -> Self {
        Self::running(&format!("printf '%s\\n' '{printed}'"))
    }

    /// Feeds whose `delta` runs `script` in the shell after counting.
    fn running(script: &str) -> Self {
        let folder = tempfile::tempdir().expect("a folder");
        let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
        let feeds = feeds::Feeds::new(folder.path().join("feeds.json"), declarers);
        let counted = format!(
            "printf . >> '{}'; {script}",
            folder.path().join("mints").display()
        );
        let feeding = Self {
            folder,
            feeds,
            command: json!(["/bin/sh", "-c", counted]),
        };
        feeding.names(&json!({"delta": {"command": feeding.command}}));
        feeding
    }

    /// Has the feeds file say `said`.
    fn names(&self, said: &serde_json::Value) {
        fs::write(self.feeds.file(), said.to_string()).expect("the feeds are written");
    }

    fn mints_file(&self) -> PathBuf {
        self.folder.path().join("mints")
    }

    /// How many times the command ran.
    fn mints(&self) -> usize {
        fs::read(self.mints_file()).map_or(0, |mints| mints.len())
    }

    /// What health says of the feeds at `now`, and why where it refuses.
    fn health(&self, now: i64) -> (String, String) {
        let health = self.feeds.health(now);
        let said = |field: &str| health[field].as_str().unwrap_or_default().to_owned();
        (said("state"), said("why"))
    }
}

#[tokio::test]
async fn a_token_is_minted_once_and_fed_while_it_stands() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let fed = feeding.feeds.fed(NOW).await;
    let wanted = Fed {
        name: "delta".to_owned(),
        token: Key(lasting(NOW + DAY)),
        until: NOW + DAY,
    };
    assert_eq!(
        fed,
        std::slice::from_ref(&wanted),
        "the token is fed as its exp says"
    );
    let standing = NOW + DAY - feeds::MINTED_AGAIN_WITHIN;
    assert_eq!(
        feeding.feeds.fed(standing).await,
        [wanted],
        "the one held is fed while it lasts the while"
    );
    assert_eq!(feeding.mints(), 1, "it isn't minted again while it lasts");
    feeding.feeds.fed(standing + 1).await;
    assert_eq!(feeding.mints(), 2, "it is minted again once it runs short");
    let health = feeding.feeds.health(NOW);
    assert_eq!(health["state"], "answering", "{health}");
    assert_eq!(health["feeds"]["delta"]["left_s"], DAY, "{health}");
    assert!(
        !health.to_string().contains("signed"),
        "health never says the token: {health}"
    );
}

#[tokio::test]
async fn a_token_with_no_exp_is_minted_again_as_often_as_its_feed_says() {
    let feeding = Feeding::printing("an-opaque-token");
    feeding.names(&json!({"delta": {"command": feeding.command, "every_s": 600}}));
    assert_eq!(
        feeding.feeds.fed(NOW).await,
        [handed("delta", "an-opaque-token", NOW + 1200)],
        "it is fed for twice its every_s"
    );
    feeding.feeds.fed(NOW + 599).await;
    assert_eq!(feeding.mints(), 1, "it isn't minted again sooner");
    feeding.feeds.fed(NOW + 600).await;
    assert_eq!(feeding.mints(), 2, "it is minted again after its every_s");
    assert_eq!(feeding.health(NOW + 600).0, "answering");
    let dated = Feeding::printing(&lasting(NOW + DAY));
    dated.names(&json!({"delta": {"command": dated.command, "every_s": 600}}));
    let until = dated.feeds.fed(NOW).await.first().map(|fed| fed.until);
    assert_eq!(until, Some(NOW + DAY), "a token's own exp wins");
    dated.feeds.fed(NOW + 600).await;
    assert_eq!(dated.mints(), 1, "and says when it is minted again");
}

#[tokio::test]
async fn a_token_that_runs_out_isnt_fed() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&json!({"delta": {"command": ["/bin/sh", "-c", "exit 1"]}}));
    assert!(
        feeding.feeds.fed(NOW + DAY).await.is_empty(),
        "a token is fed only while it stands"
    );
    let (state, why) = feeding.health(NOW + DAY);
    assert_eq!(state, "refused", "{why}");
    assert!(why.contains("delta has run out"), "{why}");
}

#[tokio::test]
async fn a_failed_mint_waits_before_it_is_tried_again() {
    let feeding = Feeding::running("exit 1");
    assert!(feeding.feeds.fed(NOW).await.is_empty(), "nothing is fed");
    feeding.feeds.fed(NOW + 299).await;
    assert_eq!(feeding.mints(), 1, "a failed mint isn't tried at once");
    feeding.feeds.fed(NOW + 300).await;
    assert_eq!(feeding.mints(), 2, "it is tried again five minutes on");
    let (state, why) = feeding.health(NOW + 300);
    assert_eq!(state, "refused", "{why}");
    assert!(why.contains("delta can't be minted"), "{why}");
    assert!(why.contains("its command ended"), "it says how: {why}");
}

#[tokio::test]
async fn hands_said_at_once_mint_once() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let (first, second) = tokio::join!(feeding.feeds.fed(NOW), feeding.feeds.fed(NOW));
    assert_eq!(first, second, "both are fed the one token");
    assert_eq!(feeding.mints(), 1, "it is minted once");
}

#[tokio::test]
async fn a_short_lived_token_is_minted_again_halfway() {
    let hour = 60 * 60;
    let feeding = Feeding::printing(&lasting(NOW + hour));
    feeding.feeds.fed(NOW).await;
    feeding.feeds.fed(NOW + hour / 2).await;
    assert_eq!(feeding.mints(), 1, "it isn't minted at every hand");
    assert_eq!(feeding.health(NOW + hour / 2).0, "answering");
    let (state, why) = feeding.health(NOW + hour * 3 / 4 + 1);
    assert_eq!(state, "refused", "a quarter left, health warns");
    assert!(why.contains("delta runs out within"), "{why}");
    feeding.feeds.fed(NOW + hour / 2 + 1).await;
    assert_eq!(feeding.mints(), 2, "it is minted again past halfway");
}

#[tokio::test]
async fn a_failed_mint_keeps_the_token_standing() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&json!({"delta": {"command": ["/bin/sh", "-c", "exit 1"]}}));
    let short = NOW + DAY - 60;
    assert_eq!(
        feeding.feeds.fed(short).await.len(),
        1,
        "the token held is fed while it stands, though no new one can be had"
    );
    let (state, why) = feeding.health(short);
    assert_eq!(state, "refused", "{why}");
    assert!(why.contains("delta runs out within 60 s"), "{why}");
    assert!(why.contains("and its mint failed"), "{why}");
}

#[tokio::test]
async fn a_token_whose_end_cant_be_read_is_never_fed() {
    for printed in [
        token(&json!({"sub": "worker"})),
        token(&json!({"exp": "tomorrow"})),
        "an-opaque-token".to_owned(),
        lasting(NOW),
    ] {
        let feeding = Feeding::printing(&printed);
        assert!(
            feeding.feeds.fed(NOW).await.is_empty(),
            "{printed} isn't fed"
        );
        let (state, why) = feeding.health(NOW);
        assert_eq!(state, "refused", "{printed}: {why}");
        assert!(!why.contains(&printed), "why never says the token: {why}");
    }
}

#[tokio::test]
async fn a_feeds_file_that_isnt_taken_feeds_nothing() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let counted = format!("printf . >> '{}'", feeding.mints_file().display());
    let program = json!(["/bin/sh", "-c", counted]);
    for said in [
        json!({"Delta": {"command": program}}),
        json!({"../delta": {"command": program}}),
        json!({"delta": {"command": ["sh", "-c", "printf token"]}}),
        json!({"delta": {"command": []}}),
        json!({"delta": {"command": program, "every": 60}}),
        json!({"delta": {"command": program, "every_s": 0}}),
        json!({"delta": {"command": program, "every_s": -60}}),
        json!({"delta": {"command": program, "every_s": 599}}),
        json!(["delta"]),
    ] {
        feeding.names(&said);
        assert!(
            feeding.feeds.fed(NOW).await.is_empty(),
            "{said} feeds nothing"
        );
        let (state, why) = feeding.health(NOW);
        assert_eq!(state, "refused", "{said}");
        assert!(why.starts_with("its file isn't taken"), "{said}: {why}");
    }
    assert_eq!(feeding.mints(), 0, "nothing it names runs");
}

#[tokio::test]
async fn a_feeds_file_others_may_change_feeds_nothing() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    fs::set_permissions(feeding.feeds.file(), fs::Permissions::from_mode(0o666))
        .expect("opened to all");
    assert!(feeding.feeds.fed(NOW).await.is_empty(), "nothing is fed");
    assert_eq!(feeding.mints(), 0, "what it names never runs");
    fs::set_permissions(feeding.feeds.file(), fs::Permissions::from_mode(0o644))
        .expect("sealed again");
    assert_eq!(
        feeding.feeds.fed(NOW).await.len(),
        1,
        "sealed again, it feeds"
    );
    assert_eq!(feeding.health(NOW).0, "answering", "and health says so");
}

#[tokio::test]
async fn a_token_whose_exp_isnt_whole_seconds_is_refused_though_its_feed_says_every_s() {
    for exp in [json!("tomorrow"), json!(1.9e9), json!(null)] {
        let feeding = Feeding::printing(&token(&json!({"exp": exp})));
        feeding.names(&json!({"delta": {"command": feeding.command, "every_s": 600}}));
        assert!(
            feeding.feeds.fed(NOW).await.is_empty(),
            "a token saying exp {exp} isn't fed for a time made up for it"
        );
        let (state, why) = feeding.health(NOW);
        assert_eq!(state, "refused", "{exp}: {why}");
        assert!(why.contains("exp"), "it says its exp: {why}");
    }
}

#[tokio::test]
async fn an_every_s_changed_is_heeded_at_once() {
    let feeding = Feeding::printing("an-opaque-token");
    feeding.names(&json!({"delta": {"command": feeding.command, "every_s": 1200}}));
    feeding.feeds.fed(NOW).await;
    feeding.names(&json!({"delta": {"command": feeding.command, "every_s": 600}}));
    feeding.feeds.fed(NOW + 600).await;
    assert_eq!(
        feeding.mints(),
        2,
        "a shorter every_s mints again as it says, not as the one before did"
    );
}

#[tokio::test]
async fn a_feeds_file_not_taken_for_a_while_keeps_feeding_what_stands() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let wanted = feeding.feeds.fed(NOW).await;
    assert_eq!(wanted.len(), 1, "fed first");
    fs::set_permissions(feeding.feeds.file(), fs::Permissions::from_mode(0o666))
        .expect("opened to all");
    assert_eq!(
        feeding.feeds.fed(NOW + 60).await,
        wanted,
        "a token minted while the file was taken is fed till it runs out"
    );
    assert!(
        feeding.feeds.fed(NOW + DAY).await.is_empty(),
        "and not past it"
    );
    assert_eq!(
        feeding.mints(),
        1,
        "what the file names never runs meanwhile"
    );
    assert_eq!(feeding.health(NOW + 60).0, "refused", "health says why");
}

#[tokio::test]
async fn a_feed_named_no_more_is_fed_no_more() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&json!({}));
    assert!(feeding.feeds.fed(NOW).await.is_empty(), "nothing is fed");
    let health = feeding.feeds.health(NOW);
    assert_eq!(health["feeds"], json!({}), "{health}");
}

#[test]
fn only_a_name_a_file_may_take_is_fed() {
    for fits in ["delta", "a", "forge-2"] {
        assert!(feeds::fits(fits), "{fits} fits");
    }
    let long = "a".repeat(33);
    for unfit in ["", "Delta", "2forge", ".delta", "../delta", &long] {
        assert!(!feeds::fits(unfit), "{unfit} doesn't fit");
    }
}

#[test]
fn a_worker_writes_what_it_is_fed_where_it_can() {
    let folder = tempfile::tempdir().expect("a folder");
    let fed = [Fed {
        name: "delta".to_owned(),
        token: Key("minted".to_owned()),
        until: NOW + DAY,
    }];
    let missing = folder.path().join("missing");
    assert!(
        !feeds::write(&missing, Hand::Feeds(&fed), NOW)
            .failed
            .is_empty(),
        "a folder that isn't there is said"
    );
    feeds::Writing::to(missing.clone()).take(Hand::Feeds(&fed), NOW);
    assert!(!missing.exists(), "and never made");
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(Hand::Feeds(&fed), NOW);
    assert_eq!(
        fs::read_to_string(folder.path().join("delta")).expect("read"),
        "minted",
        "what is fed is written"
    );
}

#[test]
fn a_fed_token_is_written_for_its_folders_group_alone() {
    let folder = tempfile::tempdir().expect("a folder");
    let fed = |name: &str, token: &str, until: i64| Fed {
        name: name.to_owned(),
        token: Key(token.to_owned()),
        until,
    };
    let first = [fed("delta", "first", NOW + DAY)];
    let wrote = feeds::write(folder.path(), Hand::Feeds(&first), NOW);
    assert!(wrote.failed.is_empty(), "written: {wrote:?}");
    let file = folder.path().join("delta");
    assert_eq!(fs::read_to_string(&file).expect("read"), "first");
    let made = fs::metadata(&file).expect("there");
    assert_eq!(made.mode() & 0o777, 0o640, "its owner and group read it");
    let wrote = feeds::write(folder.path(), Hand::Feeds(&first), NOW);
    assert!(wrote.failed.is_empty(), "written again: {wrote:?}");
    let again = fs::metadata(&file).expect("there");
    assert_eq!(made.ino(), again.ino(), "a token written already is left");
    let said = [
        fed("delta", "second", NOW + DAY),
        fed("gone", "old", NOW),
        fed("../out", "climbs", NOW + DAY),
    ];
    let wrote = feeds::write(folder.path(), Hand::Feeds(&said), NOW);
    assert!(wrote.failed.is_empty(), "written: {wrote:?}");
    assert_eq!(fs::read_to_string(&file).expect("read"), "second");
    assert_eq!(
        written(folder.path()),
        ["delta"],
        "nothing run out, out of place or half written"
    );
    let above = folder.path().parent().expect("a parent").join("out");
    assert!(!above.exists(), "nothing climbs out of the folder");
}

#[test]
fn a_token_another_group_would_take_is_never_put_in_place() {
    let folder = tempfile::tempdir().expect("a folder");
    let group = fs::metadata(folder.path()).expect("there").gid();
    let fed = [Fed {
        name: "delta".to_owned(),
        token: Key("minted".to_owned()),
        until: NOW + DAY,
    }];
    let why = feeds::write_for(folder.path(), group ^ 1, &fed, NOW)
        .failed
        .join("; ");
    assert!(why.contains("set-group bit"), "{why}");
    let left = fs::read_dir(folder.path()).expect("listed").count();
    assert_eq!(left, 0, "neither the token nor what was beside it is left");
}

#[test]
fn each_feed_is_written_into_the_folder_named_for_it_else_the_one_for_all() {
    let all = tempfile::tempdir().expect("a folder");
    let own = tempfile::tempdir().expect("a folder");
    let all_given = all.path().display().to_string();
    let own_given = format!("gateway={}", own.path().display());
    let folders = feeds::Folders::parse(&[all_given.clone(), own_given.clone()])
        .expect("a folder for all and one for gateway are taken");
    let fed = [
        handed("delta", "d", NOW + DAY),
        handed("gateway", "g", NOW + DAY),
    ];
    let wrote = folders.write(Hand::Feeds(&fed), NOW);
    assert!(wrote.failed.is_empty(), "{wrote:?}");
    assert_eq!(written(all.path()), ["delta"], "delta goes in the shared");
    assert_eq!(written(own.path()), ["gateway"], "gateway in its own alone");
    let only = feeds::Folders::parse(std::slice::from_ref(&own_given)).expect("taken");
    let why = only.write(Hand::Feeds(&fed), NOW).failed.join("; ");
    assert!(why.contains("delta"), "a feed no folder takes: {why}");
}

#[test]
fn folders_given_so_one_feed_could_read_another_are_refused() {
    let all = tempfile::tempdir().expect("a folder");
    let own = tempfile::tempdir().expect("a folder");
    let all_given = all.path().display().to_string();
    let own_given = format!("gateway={}", own.path().display());
    let given = |name: &str, folder: &Path| format!("{name}={}", folder.display());
    for refused in [
        vec![all_given.clone(), own.path().display().to_string()],
        vec![own_given.clone(), given("gateway", all.path())],
        vec![own_given.clone(), given("delta", own.path())],
        vec![all_given.clone(), given("gateway", all.path())],
        vec!["gateway=".to_owned()],
        vec![String::new()],
        vec![given("Gateway", own.path())],
    ] {
        assert!(
            feeds::Folders::parse(&refused).is_err(),
            "{refused:?} is refused"
        );
    }
    assert!(
        feeds::Folders::parse(&[all_given, own_given]).is_ok(),
        "a folder for all and one of its own are taken"
    );
}

#[test]
fn a_feed_moved_into_a_folder_of_its_own_leaves_the_shared_one_at_once() {
    let all = tempfile::tempdir().expect("a folder");
    let own = tempfile::tempdir().expect("a folder");
    let fed = [handed("gateway", "g", NOW + DAY)];
    let shared = feeds::Folders::from(all.path().to_owned());
    let wrote = shared.write(Hand::Feeds(&fed), NOW);
    assert!(wrote.failed.is_empty(), "written: {wrote:?}");
    assert_eq!(written(all.path()), ["gateway"], "first in the shared");
    let given = [
        all.path().display().to_string(),
        format!("gateway={}", own.path().display()),
    ];
    let apart = feeds::Folders::parse(&given).expect("taken");
    let wrote = apart.write(Hand::Feeds(&fed), NOW);
    assert!(wrote.failed.is_empty(), "{wrote:?}");
    assert_eq!(written(own.path()), ["gateway"], "then in its own");
    assert!(
        written(all.path()).is_empty(),
        "and gone from the shared at once, so the shared folder's readers read it no more"
    );
}

#[test]
fn a_taken_back_hand_takes_away_each_token_written_in_each_folder() {
    let all = tempfile::tempdir().expect("a folder");
    let own = tempfile::tempdir().expect("a folder");
    let given = [
        all.path().display().to_string(),
        format!("gateway={}", own.path().display()),
    ];
    let folders = feeds::Folders::parse(&given).expect("taken");
    let fed = [
        handed("delta", "d", NOW + DAY),
        handed("gateway", "g", NOW + DAY),
    ];
    let wrote = folders.write(Hand::Feeds(&fed), NOW);
    assert!(wrote.failed.is_empty(), "written: {wrote:?}");
    // As a node killed while it wrote leaves one, holding a whole token.
    fs::write(all.path().join(".delta.new"), "d").expect("one left beside");
    let wrote = folders.write(Hand::TakenBack, NOW);
    assert!(wrote.failed.is_empty(), "{wrote:?}");
    assert!(written(all.path()).is_empty(), "the shared folder's go");
    assert!(
        written(own.path()).is_empty(),
        "and the one in its own folder"
    );
    assert!(
        !all.path().join(".delta.new").exists(),
        "and what a write left beside it"
    );
}

#[test]
fn a_hand_lacking_a_feed_leaves_its_token_till_it_runs_out() {
    let folder = tempfile::tempdir().expect("a folder");
    let both = [
        handed("delta", "d", NOW + DAY),
        handed("gateway", "g", NOW + 2 * DAY),
    ];
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(Hand::Feeds(&both), NOW);
    writing.take(Hand::Feeds(&both[1..]), NOW);
    assert_eq!(
        written(folder.path()),
        ["delta", "gateway"],
        "a hand without delta, as one from a lender whose file or mint failed, takes none away"
    );
    writing.take(Hand::Feeds(&[]), NOW + 60);
    assert_eq!(
        written(folder.path()).len(),
        2,
        "nor does one feeding nothing"
    );
    writing.take(Hand::Feeds(&both[1..]), NOW + DAY);
    assert_eq!(
        written(folder.path()),
        ["gateway"],
        "delta goes once it runs out"
    );
}

#[test]
fn a_worker_its_lender_no_longer_reaches_keeps_no_token_past_its_end() {
    let folder = tempfile::tempdir().expect("a folder");
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(Hand::Feeds(&[handed("delta", "d", NOW + DAY)]), NOW);
    writing.lapse(NOW + DAY - 1);
    assert_eq!(written(folder.path()), ["delta"], "kept while it stands");
    writing.lapse(NOW + DAY);
    assert!(
        written(folder.path()).is_empty(),
        "and taken away as it runs out, with no hand to say so"
    );
}

#[test]
fn only_what_this_node_wrote_is_ever_taken_away() {
    let folder = tempfile::tempdir().expect("a folder");
    // As a folder held before this node fed it, or another's beside it.
    fs::write(folder.path().join("delta"), "another's").expect("a file of another's");
    fs::write(folder.path().join("notes"), "mine").expect("named as a feed may be");
    fs::write(folder.path().join(".hidden"), "mine").expect("a hidden one");
    fs::create_dir(folder.path().join("kept")).expect("a folder");
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(Hand::TakenBack, NOW);
    writing.lapse(NOW + 2 * DAY);
    assert_eq!(
        listed(folder.path()),
        [".hidden", "delta", "kept", "notes"],
        "nothing it didn't write is taken away"
    );
}

#[test]
fn a_link_where_a_token_was_written_is_never_taken_away_nor_followed() {
    let folder = tempfile::tempdir().expect("a folder");
    let outside = tempfile::tempdir().expect("a folder");
    let target = outside.path().join("target");
    fs::write(&target, "kept").expect("a file elsewhere");
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(Hand::Feeds(&[handed("delta", "d", NOW + DAY)]), NOW);
    fs::remove_file(folder.path().join("delta")).expect("taken");
    std::os::unix::fs::symlink(&target, folder.path().join("delta")).expect("linked");
    writing.take(Hand::TakenBack, NOW);
    assert!(
        fs::symlink_metadata(folder.path().join("delta")).is_ok_and(|link| link.is_symlink()),
        "the link stays"
    );
    assert_eq!(fs::read_to_string(&target).expect("read"), "kept");
}

#[test]
fn each_feed_written_or_taken_away_is_said_by_name_and_never_its_token() {
    let folder = tempfile::tempdir().expect("a folder");
    let shown = folder.path().display().to_string();
    let fed = [handed("delta", "secret-token", NOW + DAY)];
    let mut lines = feeds::write(folder.path(), Hand::Feeds(&fed), NOW).lines();
    assert!(
        lines.len() == 1 && lines[0].contains("delta") && lines[0].contains(&shown),
        "one line says the feed written and where: {lines:?}"
    );
    assert!(
        feeds::write(folder.path(), Hand::Feeds(&fed), NOW)
            .lines()
            .is_empty(),
        "a token left as it was says nothing"
    );
    let taken = feeds::write(folder.path(), Hand::TakenBack, NOW).lines();
    assert!(
        taken.len() == 1 && taken[0].contains("delta") && taken[0].contains("taken away"),
        "one says it taken away: {taken:?}"
    );
    lines.extend(taken);
    assert!(
        !lines.iter().any(|line| line.contains("secret-token")),
        "none says the token: {lines:?}"
    );
}

#[test]
fn a_cut_machine_or_one_the_lend_doesnt_name_is_fed_nothing() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let folder = feeding.folder.path();
    let file = folder.join("lend.json");
    let said = json!({
        "vms": [{"prefix": "tern", "budget": "models", "requests_a_day": 10},
                 {"prefix": "tern-2", "budget": "models", "requests_a_day": 10},
                 {"prefix": "kestrel", "budget": "models", "requests_a_day": 10},
                 {"prefix": "kestrel", "budget": "models", "requests_a_day": 10},
                 {"name": "osprey-1", "budget": "models", "requests_a_day": 10}],
        "budgets": {"models": {"upstream": "relay/models.sock", "host": "models.example",
                                "paths": ["/v1/messages"], "auth_header": "authorization",
                                "key": ["/bin/sh", "-c", "printf key"]}},
    });
    fs::write(&file, said.to_string()).expect("the lend written");
    let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
    let lend = folder.join("lend");
    let unfed = Lender::new(file.clone(), declarers.clone(), lend.clone(), None);
    assert!(
        !unfed.looks_at("tern-1").is_fed(),
        "nothing is fed without feeds"
    );
    let fed = feeds::Feeds::new(feeding.feeds.file().to_owned(), declarers.clone());
    let lender = Lender::new(file, declarers, lend.clone(), None).feeding(Some(fed));
    assert!(
        lender.looks_at("tern-1").is_fed(),
        "a machine it lends to is fed"
    );
    assert!(
        !lender.looks_at("wren-1").is_fed(),
        "one it doesn't lend to isn't"
    );
    assert!(
        lender.looks_at("tern-2").is_fed(),
        "one a longer prefix starts is fed, that lend being its own"
    );
    assert!(
        !lender.looks_at("kestrel-1").is_fed(),
        "and one whose longest prefix two lends say is lent by none, so fed nothing"
    );
    assert!(
        lender.looks_at("osprey-1").is_fed() && !lender.looks_at("osprey-10").is_fed(),
        "one a lend names whole is fed, and no other its name starts"
    );
    cut(&lend, &Cut::Machine("tern-1".to_owned())).expect("cut");
    assert!(!lender.looks_at("tern-1").is_fed(), "nor one cut off");
    // Cuts that can't be read cut every machine off, so none is fed:
    // asked of a lender that feeds, and of a machine it fed until now.
    fs::write(lend.join("cuts.json"), "{").expect("the cuts broken");
    assert!(
        !lender.looks_at("tern-2").is_fed(),
        "nor any while its cuts can't be read"
    );
}

// A feed follows being named, whatever the entry lends: a forge's
// token is no model call, so an entry of no requests a day shuts out
// a machine's calls and leaves its feed, and only a cut stops both.
#[test]
fn a_machine_lent_no_requests_a_day_is_fed_all_the_same() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let folder = feeding.folder.path();
    let file = folder.join("lend.json");
    let said = json!({
        "vms": [{"prefix": "skiff", "budget": "models", "requests_a_day": 0}],
        "budgets": {"models": {"upstream": "relay/models.sock", "host": "models.example",
                                "paths": ["/v1/messages"], "auth_header": "authorization",
                                "key": ["/bin/sh", "-c", "printf key"]}},
    });
    fs::write(&file, said.to_string()).expect("the lend written");
    let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
    let lend = folder.join("lend");
    let fed = feeds::Feeds::new(feeding.feeds.file().to_owned(), declarers.clone());
    let lender = Lender::new(file, declarers, lend.clone(), None).feeding(Some(fed));
    assert!(
        lender.looks_at("skiff-1").is_fed(),
        "a machine its entry lends nothing a day is named, so fed"
    );
    cut(&lend, &Cut::Machine("skiff-1".to_owned())).expect("cut");
    assert!(!lender.looks_at("skiff-1").is_fed(), "until it is cut off");
}

// What reads a feed may ask once whether its file is there and take
// that as whether the node feeds at all (a room's taking of an account,
// 7 December 2026). Every test above looks only once a write is done,
// so none held that the next token is moved onto the name whole.
#[cfg(target_os = "linux")]
#[test]
fn a_feeds_file_is_only_ever_moved_onto_as_its_next_token_comes() {
    use notify::event::{EventKind, ModifyKind};
    use notify::{Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};

    let folder = tempfile::tempdir().expect("a folder");
    let (tell, heard) = std::sync::mpsc::channel();
    let mut watch = RecommendedWatcher::new(
        move |event: notify::Result<notify::Event>| {
            let _ = tell.send(event.expect("an event"));
        },
        Config::default().with_event_kinds(EventKindMask::CORE),
    )
    .expect("a watcher");
    watch
        .watch(folder.path(), RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    let file = folder.path().join("delta");
    for token in ["first", "second", "third"] {
        let fed = [handed("delta", token, NOW + DAY)];
        let wrote = feeds::write(folder.path(), Hand::Feeds(&fed), NOW);
        assert!(wrote.failed.is_empty(), "written: {wrote:?}");
        assert_eq!(fs::read_to_string(&file).expect("read"), token);
    }
    // Made after them, so once it is heard all they did was heard.
    let last = folder.path().join("heard-last");
    fs::write(&last, "").expect("a last file");
    let mut of_the_feed = Vec::new();
    loop {
        let event = heard
            .recv_timeout(Duration::from_secs(30))
            .expect("the last file is heard");
        if event.paths.contains(&last) {
            break;
        }
        if event.paths.contains(&file) {
            of_the_feed.push(event.kind);
        }
    }
    let moved = |kind: &EventKind| matches!(kind, EventKind::Modify(ModifyKind::Name(_)));
    assert!(
        of_the_feed.len() >= 3 && of_the_feed.iter().all(moved),
        "moved onto, never taken away, made, written or given a mode there: {of_the_feed:?}"
    );
}
