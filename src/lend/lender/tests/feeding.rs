//! The tokens fed beside a lend: each minted by its command when none is
//! held or the one held runs short, fed only while its own `exp` says it
//! stands, and written on a worker readable by its folder's group alone.
//! Time is the number each call is given, so nothing waits on the clock.

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use super::*;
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

/// A feeds file in a folder of its own, naming one feed, `delta`, whose
/// command counts each time it runs, then runs what it is given.
struct Feeding {
    folder: tempfile::TempDir,
    feeds: feeds::Feeds,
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
        let feeding = Self { folder, feeds };
        let counted = format!("printf . >> '{}'; {script}", feeding.mints_file().display());
        feeding.names(&json!({"delta": {"command": ["/bin/sh", "-c", counted]}}));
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
        feeds::write(&missing, &fed, NOW).is_err(),
        "a folder that isn't there is said"
    );
    feeds::Writing::to(missing.clone()).take(&fed, NOW);
    assert!(!missing.exists(), "and never made");
    let writing = feeds::Writing::to(folder.path().to_owned());
    writing.take(&fed, NOW);
    writing.take(&[], NOW);
    assert_eq!(
        fs::read_to_string(folder.path().join("delta")).expect("read"),
        "minted",
        "what is fed is written, and nothing fed leaves it"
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
    feeds::write(folder.path(), &first, NOW).expect("written");
    let file = folder.path().join("delta");
    assert_eq!(fs::read_to_string(&file).expect("read"), "first");
    let written = fs::metadata(&file).expect("there");
    assert_eq!(written.mode() & 0o777, 0o640, "its owner and group read it");
    feeds::write(folder.path(), &first, NOW).expect("written again");
    let again = fs::metadata(&file).expect("there");
    assert_eq!(
        written.ino(),
        again.ino(),
        "a token written already is left"
    );
    let said = [
        fed("delta", "second", NOW + DAY),
        fed("gone", "old", NOW),
        fed("../out", "climbs", NOW + DAY),
    ];
    feeds::write(folder.path(), &said, NOW).expect("written");
    assert_eq!(fs::read_to_string(&file).expect("read"), "second");
    let mut left: Vec<_> = fs::read_dir(folder.path())
        .expect("listed")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    left.sort();
    assert_eq!(
        left,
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
    let why = feeds::write_for(folder.path(), group ^ 1, &fed, NOW).expect_err("refused");
    assert!(why.contains("set-group bit"), "{why}");
    let left = fs::read_dir(folder.path()).expect("listed").count();
    assert_eq!(left, 0, "neither the token nor what was beside it is left");
}

#[test]
fn a_cut_machine_or_one_the_lend_doesnt_name_is_fed_nothing() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    let folder = feeding.folder.path();
    let file = folder.join("lend.json");
    let said = json!({
        "vms": [{"prefix": "tern", "budget": "models", "requests_a_day": 10}],
        "budgets": {"models": {"upstream": "relay/models.sock", "host": "models.example",
                                "paths": ["/v1/messages"], "auth_header": "authorization",
                                "key": ["/bin/sh", "-c", "printf key"]}},
    });
    fs::write(&file, said.to_string()).expect("the lend written");
    let declarers = vec![0, 65534, rustix::process::getuid().as_raw()];
    let lend = folder.join("lend");
    let unfed = Lender::new(file.clone(), declarers.clone(), lend.clone(), None);
    assert!(!unfed.feeds_to("tern-1"), "nothing is fed without feeds");
    let fed = feeds::Feeds::new(feeding.feeds.file().to_owned(), declarers.clone());
    let lender = Lender::new(file, declarers, lend.clone(), None).feeding(Some(fed));
    assert!(lender.feeds_to("tern-1"), "a machine it lends to is fed");
    assert!(!lender.feeds_to("wren-1"), "one it doesn't lend to isn't");
    cut(&lend, &Cut::Machine("tern-1".to_owned())).expect("cut");
    assert!(!lender.feeds_to("tern-1"), "nor one cut off");
}
