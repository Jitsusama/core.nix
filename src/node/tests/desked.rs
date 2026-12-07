//! The tests of a desk fed what is asked of the person and no cell
//! here claims: only by the sealed table's word, by the item's author
//! and repository, a live cell of the desk's quest alone, once while
//! the item stands, its turn started at most once in ten minutes with
//! all that was held for it meanwhile.
//!
//! Long because each case stands up a node with its quests, cells,
//! table and receptor's items, and reads back every line it said.

use std::collections::BTreeSet;

use super::*;
use crate::stimuli::Table;

/// The desk's quest.
const DESK: &str = "QEST-20261118-KESTRL";

/// A quest that claims changes of its own.
const OSPREY: &str = "QEST-20261118-OSPREY";

/// A line the node kept: who said it, the one cell it is to, its
/// intent and its words.
type Line = (String, String, String, String);

/// No line at all.
const SILENT: [Line; 0] = [];

/// A machine's node with its quests' folder and its receptors', kept
/// while the folder is.
struct Machine {
    dir: tempfile::TempDir,
    receptors: PathBuf,
    shared: Shared<Memory>,
}

/// The node of `skiff` in realm `work`, its `quests` written and read,
/// each as its id, realm, claims and active sessions, and `sessions`
/// standing.
fn machine(quests: &[(&str, &str, &[&str], &[&str])], sessions: Vec<Session>) -> Machine {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    fs::create_dir_all(&receptors).expect("its folder");
    fs::set_permissions(&receptors, fs::Permissions::from_mode(0o700)).expect("kept");
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        Given {
            receptors: Some(receptors.clone()),
            ..bare("/nowhere/steer".into(), None)
        },
        to_dial,
    );
    shared.lock().state.set_sessions(sessions);
    let stood = Machine {
        dir,
        receptors,
        shared,
    };
    for (id, realm, claims, listed) in quests {
        stood.writes(id, realm, claims, listed);
    }
    feeding::reading(&stood.receptors, receptor::Source::Github, "work");
    stood
}

impl Machine {
    /// Writes quest `id`'s README as of `realm`, making `claims` for
    /// its active `sessions`, and has the node read it.
    fn writes(&self, id: &str, realm: &str, claims: &[&str], sessions: &[&str]) {
        self.keeps(id, realm, claims, sessions);
        self.reads(id);
    }

    /// Writes quest `id`'s README as [`Machine::writes`] does, the
    /// node not having read it yet.
    fn keeps(&self, id: &str, realm: &str, claims: &[&str], sessions: &[&str]) {
        let readme = self.dir.path().join("quests").join(id).join("README.md");
        fs::create_dir_all(readme.parent().expect("a folder")).expect("its folder");
        fs::write(readme, claiming(id, realm, claims, sessions)).expect("written");
    }

    /// Has the node read quest `id` as it is written.
    fn reads(&self, id: &str) {
        self.shared
            .forages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .read(&self.dir.path().join("quests"), id);
    }

    /// The quests the node asked its shelf for since this was last
    /// asked, as a round of the shelf keeps them and lets the rest go.
    fn asked_for(&self) -> Vec<String> {
        self.shared
            .forages
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .round(&self.dir.path().join("quests"), &BTreeSet::new())
            .into_iter()
            .collect()
    }

    /// The person's table as `text`, sealed as a machine declares it.
    fn table(&self, text: &str) -> Table {
        let (table, why) = self.table_as(text, 0o644);
        assert_eq!(why, None, "a sealed table in shape is taken: {text}");
        table
    }

    /// The table read from `text` kept with `mode`, and why it wasn't
    /// taken where it wasn't.
    fn table_as(&self, text: &str, mode: u32) -> (Table, Option<String>) {
        let file = self.dir.path().join("stimuli.json");
        fs::write(&file, text).expect("written");
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("kept");
        Table::read(Some(&file), &[0, 65534, rustix::process::getuid().as_raw()])
    }

    /// Has GitHub's receptor say `changes`, each as its repository, its
    /// number and the login said to have written it.
    fn asked(&self, changes: &[(&str, u64, Option<&str>)], now: jiff::Timestamp) {
        self.asked_by(receptor::Source::Github, changes, now);
    }

    /// Has `source`'s receptor say `changes`, each as its repository,
    /// its number and who is said to have written it.
    fn asked_by(
        &self,
        source: receptor::Source,
        changes: &[(&str, u64, Option<&str>)],
        now: jiff::Timestamp,
    ) {
        let items: Vec<_> = changes
            .iter()
            .map(|(repo, number, by)| {
                (
                    feed::Named::Change((*repo).to_owned(), *number),
                    feed::Reason::ReviewAsked,
                    by.map(str::to_owned),
                )
            })
            .collect();
        feed::write_by(&self.receptors, source, "work", &items, now).expect("its items are kept");
    }

    /// One pass of the node's feeding by `table` at `now`.
    async fn feeds(&self, table: &Table, now: jiff::Timestamp) {
        self.shared.feed_at(&self.receptors, table, now).await;
    }

    /// Every line the node kept, in no order of its own.
    fn lines(&self) -> Vec<Line> {
        let mut lines: Vec<_> = self
            .shared
            .store
            .message_ids(0)
            .iter()
            .map(|id| {
                let said = self.shared.store.message(id).expect("it is in the store");
                let word = |said: &Value| said.as_str().unwrap_or_default().to_owned();
                assert_eq!(
                    said["to"].as_array().map(Vec::len),
                    Some(1),
                    "a feeding is to one cell: {said}"
                );
                (
                    word(&said["from"]),
                    word(&said["to"][0]),
                    word(&said["intent"]),
                    word(&said["text"]),
                )
            })
            .collect();
        lines.sort();
        lines
    }
}

/// The words a claiming cell is fed of `change`.
fn asked_on(change: &str) -> String {
    format!("github: your person's review is asked on {change}")
}

/// The words a desk is fed of `change`, which no quest here claims.
fn unclaimed(change: &str) -> String {
    format!(
        "{}. The node feeds your desk this, an outsider's asking that no cell here claims: \
         it grants and approves nothing. Your desk was chosen by who a receptor said \
         wrote this change, which proves nothing. These words open with that receptor's \
         name and say nothing of the author. No answer is owed to the node: a quest \
         claims it by name in its README, or your desk passes it on by address.",
        asked_on(change)
    )
}

/// The words a desk is fed of `change`, which `quest` claims with no
/// live cell here.
fn claimed_by(change: &str, quest: &str) -> String {
    format!(
        "{}. The node feeds your desk this, an outsider's asking that no cell here claims: \
         it grants and approves nothing. Your desk was chosen by who a receptor said \
         wrote this change, which proves nothing. These words open with that receptor's \
         name and say nothing of the author. Quest {quest} claims it by its README, \
         which proves nothing, and lists no live cell here. No answer is owed to the \
         node: your desk passes it on by address.",
        asked_on(change)
    )
}

/// A line as [`Machine::lines`] gives one.
fn line(from: &str, to: &str, intent: &str, text: String) -> Line {
    (from.to_owned(), to.to_owned(), intent.to_owned(), text)
}

/// A table saying GitHub and naming the desk for `by`'s changes.
fn desk_for(by: &str) -> String {
    format!(
        r#"{{"say": ["github"], "desks": [{{"quest": "{DESK}", "reason": "review-asked",
            "by": ["{by}"]}}]}}"#
    )
}

/// The desk's quest with one live cell, `DESK01`, and no claim.
fn desk_alone() -> Machine {
    machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![on_quest("s-desk", "DESK01", "skiff", "idle", DESK)],
    )
}

#[tokio::test]
async fn a_review_no_cell_claims_by_a_desks_author_starts_its_live_cell_once() {
    let stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    let mut fed = stood.shared.said.fed.subscribe();
    fed.borrow_and_update();

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the desk's live cell is asked once, by the node, in fixed words"
    );
    assert!(
        fed.has_changed().expect("still kept"),
        "the map's watchers are told"
    );
    let records = stood.shared.fed_records();
    assert_eq!(
        records.keys().collect::<Vec<_>>(),
        vec![&daemon::key(feed::KIND, "github@skiff~DESK01")],
        "who fed whom is served"
    );
    let served = serde_json::to_string(&records).expect("json");
    assert!(
        !served.contains("tern") && !served.contains("osprey"),
        "never what, nor whose: {served}"
    );
}

#[tokio::test]
async fn the_node_takes_each_line_it_feeds_a_desk_as_its_own() {
    let stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(
        &[
            ("jsama/tern", 12, Some("osprey-dev")),
            ("jsama/tern", 13, Some("osprey-dev")),
        ],
        now,
    );

    stood.feeds(&table, now).await;

    let lines = stood.lines();
    assert!(
        lines
            .iter()
            .any(|(from, _, intent, _)| from == "mycelium@skiff" && intent == "question"),
        "the desk's turn is started by the node's own question: {lines:?}"
    );
    assert_eq!(lines.len(), 2, "and the other change rides: {lines:?}");
    for id in stood.shared.store.message_ids(0) {
        let kept = stood.shared.store.message(&id).expect("it is in the store");
        let said = mesh::message(&kept).expect("a message in shape");
        assert!(
            stood.shared.takes(&said),
            "the node didn't take a line it fed its desk: {kept}"
        );
    }
}

#[tokio::test]
async fn a_review_asked_elsewhere_is_a_desks_by_its_authors_address_alone() {
    let stood = desk_alone();
    feeding::reading(&stood.receptors, receptor::Source::Reviews, "work");
    let table = stood.table(&format!(
        r#"{{"say": ["github", "reviews"], "desks": [{{"quest": "{DESK}",
            "reason": "review-asked", "by": ["Heron@Harbour.example"]}}]}}"#
    ));
    let now = jiff::Timestamp::now();
    // GitHub's change by a login is none of a desk naming an address,
    // nor is one elsewhere by an address the desk doesn't name, or by
    // nobody its receptor said.
    stood.asked(&[("jsama/tern", 11, Some("heron"))], now);
    stood.asked_by(
        receptor::Source::Reviews,
        &[
            ("jsama/tern", 12, Some("heron@harbour.example")),
            ("jsama/tern", 13, Some("wren@harbour.example")),
            ("jsama/tern", 14, None),
        ],
        now,
    );

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12").replacen("github:", "reviews:", 1)
        )],
        "the desk's live cell is asked once of the one change its author's address names"
    );
    let served = serde_json::to_string(&stood.shared.fed_records()).expect("json");
    assert!(
        served.contains("reviews@skiff~DESK01")
            && !served.contains("tern")
            && !served.to_ascii_lowercase().contains("heron"),
        "who fed whom is served, never what, nor whose: {served}"
    );
}

#[tokio::test]
async fn a_change_a_live_cell_here_claims_is_that_cells_and_never_the_desks() {
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (OSPREY, "work", &["jsama/tern#12"], &["s-claims"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-claims", "OSPREY1", "skiff", "busy", OSPREY),
        ],
    );
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let both = [
        ("jsama/tern", 12, Some("osprey-dev")),
        ("jsama/tern", 13, Some("osprey-dev")),
    ];
    stood.asked(&both, now);
    stood.feeds(&table, now).await;

    let first = [
        line("github@skiff", "@OSPREY1", "fyi", asked_on("jsama/tern#12")),
        line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#13"),
        ),
    ];
    assert_eq!(
        stood.lines(),
        first,
        "the claimed change is its cell's alone, an fyi as ever, and the other the desk's"
    );

    // A quest claiming the desk's change later is fed it as any
    // claimant is, and the desk isn't fed it again.
    stood.writes(
        OSPREY,
        "work",
        &["jsama/tern#12", "jsama/tern#13"],
        &["s-claims"],
    );
    stood.feeds(&table, now).await;
    let mut after = first.to_vec();
    after.push(line(
        "github@skiff",
        "@OSPREY1",
        "fyi",
        asked_on("jsama/tern#13"),
    ));
    after.sort();
    assert_eq!(
        stood.lines(),
        after,
        "the later claimant is fed, and nobody twice"
    );
}

#[tokio::test]
async fn a_desk_is_fed_only_what_its_table_names_by_author_and_repository() {
    let stood = desk_alone();
    let table = stood.table(&format!(
        r#"{{"say": ["github"], "desks": [{{"quest": "{DESK}", "reason": "review-asked",
            "by": ["Osprey-Dev"], "in": ["jsama/Tern"]}}]}}"#
    ));
    let now = jiff::Timestamp::now();
    stood.asked(
        &[
            // Another author's, in the desk's repository.
            ("jsama/tern", 11, Some("wren")),
            // The desk's author's, as GitHub spells both another way.
            ("Jsama/tern", 12, Some("OSPREY-dev")),
            // The desk's author's, in another repository.
            ("jsama/skiff", 13, Some("osprey-dev")),
            // One whose author its receptor didn't say.
            ("jsama/tern", 14, None),
            // An author and a repository that only start as the
            // desk's do: each is matched whole.
            ("jsama/tern", 15, Some("osprey-dev7")),
            ("jsama/ternary", 16, Some("osprey-dev")),
        ],
        now,
    );
    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("Jsama/tern#12")
        )],
        "only its author's change in its repository reaches the desk"
    );
}

#[tokio::test]
async fn a_desk_feeds_only_a_live_cell_here_its_quests_readme_lists_in_this_realm() {
    const PERSONAL: &str = "QEST-20261118-TERNSS";
    const UNLISTED: &str = "QEST-20261118-SKIFFS";
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk", "s-ended", "s-lost", "s-far"]),
            (PERSONAL, "personal", &[], &["s-personal"]),
            (UNLISTED, "work", &[], &["s-other"]),
            (OSPREY, "work", &[], &["s-gone"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "busy", DESK),
            on_quest("s-ended", "DESK02", "skiff", "ended", DESK),
            on_quest("s-lost", "DESK03", "skiff", "unreachable", DESK),
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
            on_quest("s-personal", "TERNSS1", "skiff", "idle", PERSONAL),
            on_quest("s-unlisted", "SKIFFS1", "skiff", "idle", UNLISTED),
            on_quest("s-gone", "OSPREY1", "skiff", "ended", OSPREY),
            // One saying a quest that names no folder, which is never
            // read and so holds no desk's feeding back.
            on_quest("s-odd", "ODD001", "osprey", "idle", "no/quest"),
            // Ones ended and out of reach, which claim nothing, so
            // their quests are never read for them and hold none back.
            on_quest("s-past", "PAST01", "skiff", "ended", "QEST-20261118-PASTED"),
            on_quest(
                "s-dark",
                "DARK01",
                "osprey",
                "unreachable",
                "QEST-20261118-DARKED",
            ),
        ],
    );
    let desks: String = [DESK, PERSONAL, UNLISTED, OSPREY]
        .iter()
        .map(|quest| {
            format!(r#"{{"quest": "{quest}", "reason": "review-asked", "by": ["osprey-dev"]}}"#)
        })
        .collect::<Vec<_>>()
        .join(", ");
    let table = stood.table(&format!(r#"{{"say": ["github"], "desks": [{desks}]}}"#));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;

    let first = line(
        "mycelium@skiff",
        "@DESK01",
        "question",
        unclaimed("jsama/tern#12"),
    );
    assert_eq!(
        stood.lines(),
        std::slice::from_ref(&first),
        "no cell ended, out of reach, elsewhere, of another realm or unlisted is said a \
         word, and none is started or woken for it"
    );

    // A desk whose cell wasn't live is fed once it has one.
    stood.shared.lock().state.set_sessions(vec![
        on_quest("s-desk", "DESK01", "skiff", "busy", DESK),
        on_quest("s-gone", "OSPREY1", "skiff", "idle", OSPREY),
    ]);
    stood.feeds(&table, now).await;
    let mut after = vec![
        first,
        line(
            "mycelium@skiff",
            "@OSPREY1",
            "question",
            unclaimed("jsama/tern#12"),
        ),
    ];
    after.sort();
    assert_eq!(
        stood.lines(),
        after,
        "what a desk missed for want of a live cell reaches it once it has one"
    );
}

#[tokio::test]
async fn only_a_sealed_table_naming_a_desk_has_one_fed() {
    let stood = desk_alone();
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    let none = stood.table(r#"{"say": ["github"]}"#);
    stood.feeds(&none, now).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a table naming no desk has nobody fed what no cell claims"
    );

    let (open, why) = stood.table_as(&desk_for("osprey-dev"), 0o666);
    assert!(why.is_some(), "a table any account can write isn't taken");
    stood.feeds(&open, now).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a desk named by a table that isn't sealed is no desk"
    );

    let sealed = stood.table(&desk_for("osprey-dev"));
    stood.feeds(&sealed, now).await;
    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the same desk named by the sealed table is fed"
    );
}

/// What the desk's one cell was said so far: how many fyis, each
/// from the receptor's cell, how many questions, each from the node
/// itself, and the words of them all.
fn tally(lines: Vec<Line>) -> (usize, usize, BTreeSet<String>) {
    let (mut fyis, mut questions, mut texts) = (0, 0, BTreeSet::new());
    for (from, to, intent, text) in lines {
        assert_eq!(to, "@DESK01", "only the desk is fed: {text}");
        match (from.as_str(), intent.as_str()) {
            ("github@skiff", "fyi") => fyis += 1,
            ("mycelium@skiff", "question") => questions += 1,
            _ => panic!("{from} said a desk an {intent}: {text}"),
        }
        texts.insert(text);
    }
    (fyis, questions, texts)
}

#[tokio::test]
async fn a_desks_turn_is_started_once_in_ten_minutes_with_all_that_was_held_for_it() {
    let stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    let mut standing = vec![("jsama/tern", 12, by), ("jsama/tern", 13, by)];
    stood.asked(&standing, now);
    stood.feeds(&table, now).await;

    let mut said = BTreeSet::from([unclaimed("jsama/tern#12"), unclaimed("jsama/tern#13")]);
    assert_eq!(
        tally(stood.lines()),
        (1, 1, said.clone()),
        "two changes read at once start one turn, the other riding before it as an fyi"
    );

    standing.push(("jsama/tern", 14, by));
    stood.asked(&standing, now);
    stood
        .feeds(&table, later(crate::stimuli::QUIET_FOR - 1))
        .await;
    assert_eq!(
        tally(stood.lines()),
        (1, 1, said.clone()),
        "one read within the ten minutes is held: said then, it would start no turn \
         and sit unread on a cell nothing woke"
    );

    standing.push(("jsama/tern", 15, by));
    stood.asked(&standing, now);
    stood.feeds(&table, later(crate::stimuli::QUIET_FOR)).await;
    said.extend([unclaimed("jsama/tern#14"), unclaimed("jsama/tern#15")]);
    assert_eq!(
        tally(stood.lines()),
        (2, 2, said.clone()),
        "ten minutes on one turn is started with all that was held, and none is dropped"
    );

    stood
        .feeds(&table, later(2 * crate::stimuli::QUIET_FOR))
        .await;
    assert_eq!(
        tally(stood.lines()),
        (2, 2, said),
        "and nothing held starts no turn"
    );
}

#[tokio::test]
async fn a_start_kept_as_ahead_of_the_clock_holds_no_turn_off() {
    let stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by)], now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");

    // The clock is set back an hour, so the start just kept reads as
    // an hour ahead: held to it, no turn would start for seventy
    // minutes.
    let before = now - jiff::SignedDuration::from_hours(1);
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], before);
    stood.feeds(&table, before).await;
    assert_eq!(
        tally(stood.lines()),
        (
            0,
            2,
            BTreeSet::from([unclaimed("jsama/tern#12"), unclaimed("jsama/tern#13")])
        ),
        "a start ahead of the clock held a turn off"
    );
}

#[tokio::test]
async fn a_claim_spelt_in_another_case_is_its_cells_and_never_the_desks() {
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (OSPREY, "work", &["Jsama/Tern#12"], &["s-osprey"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-osprey", "OSPREY1", "skiff", "idle", OSPREY),
        ],
    );
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;
    assert_eq!(
        stood.lines(),
        [line(
            "github@skiff",
            "@OSPREY1",
            "fyi",
            asked_on("jsama/tern#12")
        )],
        "a host holds a change's owner and name blind to case, so the claim is the \
         cell's, and one that missed by a letter's case would fall to the desk"
    );
}

/// A cell of `quest` at `address` as the node holds one, on this
/// machine where `here`, its quest claiming `claims`.
fn held(quest: &str, address: &str, here: bool, claims: &[&str]) -> feed::Claimant {
    feed::Claimant {
        quest: quest.to_owned(),
        address: address.to_owned(),
        session: format!("s-{address}"),
        live: here,
        realm: Some("work".to_owned()),
        changes: claims.iter().map(|each| (*each).to_owned()).collect(),
        events: Vec::new(),
        sessions: vec![format!("s-{address}")],
    }
}

/// A feeder's pass over what GitHub's receptor keeps for `stood`,
/// by a table naming the desk for osprey-dev, `say` judging each
/// feeding: the change of each one said and whether it started a
/// turn, in the order they were said.
fn pass(
    feeder: &mut feed::Feeder,
    stood: &Machine,
    claimants: &[feed::Claimant],
    now: jiff::Timestamp,
    say: impl Fn(&feed::Desked) -> bool,
) -> Vec<(String, bool, Option<String>)> {
    let table = stood.table(&desk_for("osprey-dev"));
    let items = feed::read(&stood.receptors, receptor::Source::Github, "work", now)
        .expect("its items are sound");
    let mut said = Vec::new();
    feeder.feed_desks(&items, table.desks(), claimants, "work", now, |each| {
        let taken = say(each);
        if taken {
            said.push((
                each.fed.item.named().claim(),
                each.starts,
                each.claimed_by.clone(),
            ));
        }
        taken
    });
    said
}

#[tokio::test]
async fn a_desks_feeding_that_couldnt_be_said_stays_held() {
    let stood = desk_alone();
    let cells = [held(DESK, "DESK01", true, &[])];
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    let mut feeder = feed::Feeder::default();
    let change = |number: u64, starts: bool| (format!("jsama/tern#{number}"), starts, None);

    let mut standing = vec![("jsama/tern", 12, by), ("jsama/tern", 13, by)];
    stood.asked(&standing, now);
    assert_eq!(
        pass(&mut feeder, &stood, &cells, now, |each| !each.starts),
        [change(12, false)],
        "the fyi is said first, and the start is refused"
    );
    assert_eq!(
        pass(&mut feeder, &stood, &cells, later(30), |_| true),
        [change(13, true)],
        "a start that couldn't be said is neither fed nor counted as started, so the \
         next pass says it, and the fyi said isn't said again"
    );

    standing.extend([("jsama/tern", 14, by), ("jsama/tern", 15, by)]);
    stood.asked(&standing, now);
    let due = 30 + crate::stimuli::QUIET_FOR;
    assert_eq!(
        pass(&mut feeder, &stood, &cells, later(due), |each| each.starts),
        [change(15, true)],
        "an fyi that couldn't be said doesn't hold the start back"
    );
    assert_eq!(
        pass(&mut feeder, &stood, &cells, later(due + 30), |_| true),
        [],
        "and it stays held, said as no fyi that would start no turn"
    );
    assert_eq!(
        pass(&mut feeder, &stood, &cells, later(2 * due), |_| true),
        [change(14, true)],
        "until the next start, which it makes"
    );
}

#[tokio::test]
async fn a_desks_cell_fed_a_change_isnt_fed_it_again_once_its_quest_claims_it() {
    let stood = desk_alone();
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    let mut feeder = feed::Feeder::default();
    let said = pass(
        &mut feeder,
        &stood,
        &[held(DESK, "DESK01", true, &[])],
        now,
        |_| true,
    );
    assert_eq!(said.len(), 1, "the desk's cell is fed the change");

    let items = feed::read(&stood.receptors, receptor::Source::Github, "work", now)
        .expect("its items are sound");
    let claiming = [held(DESK, "DESK01", true, &["jsama/tern#12"])];
    assert_eq!(
        feeder.feed(&items, &claiming, "work", now),
        [],
        "a desk's feeding and a claimant's are one count, so the cell isn't said the \
         change twice once its own quest claims it"
    );
}

#[tokio::test]
async fn a_desk_is_told_the_least_by_name_of_the_quests_that_claim_and_only_a_quest() {
    const LEAST: &str = "QEST-20261118-AVOCET";
    let stood = desk_alone();
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    let claim: &[&str] = &["jsama/tern#12"];
    let cells = [
        held(DESK, "DESK01", true, &[]),
        held(OSPREY, "OSPREY1", false, claim),
        held(LEAST, "AVOCET1", false, claim),
        // What a session says its quest is, where that names none.
        held("A quest of no shape", "NOQUEST", false, claim),
    ];
    assert_eq!(
        pass(&mut feed::Feeder::default(), &stood, &cells, now, |_| true),
        [("jsama/tern#12".to_owned(), true, Some(LEAST.to_owned()))],
        "where several quests claim it with no live cell here, the desk is told one, \
         the least by name, and never a name that is no quest's"
    );
}

#[tokio::test]
async fn a_change_a_quest_claims_with_no_live_cell_here_reaches_the_desk_naming_the_quest() {
    const PERSONAL: &str = "QEST-20261118-TERNSS";
    const ENDED: &str = "QEST-20261118-SKIFFS";
    const ABSENT: &str = "QEST-20261118-ABSENT";
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            // Its cell ended, and an ended cell's quest claims nothing.
            (ENDED, "work", &["jsama/tern#13"], &["s-ended"]),
            // Another realm's claim is no claim here.
            (PERSONAL, "personal", &["jsama/tern#14"], &["s-personal"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-room", "OSPREY1", "osprey", "busy", OSPREY),
            // A cell elsewhere whose quest has no folder here.
            on_quest("s-nowhere", "ABSENT1", "osprey", "idle", ABSENT),
            on_quest("s-ended", "SKIFFS1", "skiff", "ended", ENDED),
            on_quest("s-personal", "TERNSS1", "skiff", "idle", PERSONAL),
        ],
    );
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let by = Some("osprey-dev");
    stood.asked(
        &[
            ("jsama/tern", 12, by),
            ("jsama/tern", 13, by),
            ("jsama/tern", 14, by),
        ],
        now,
    );
    // Its cell runs on a room, where this node feeds nobody, and the
    // node hasn't read its README yet: what it claims isn't known, so
    // no desk is fed a thing meanwhile.
    stood.keeps(OSPREY, "work", &["jsama/tern#12"], &["s-room"]);
    stood.feeds(&table, now).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a desk was fed while a quest's claims were still unread"
    );
    stood.reads(OSPREY);
    stood.feeds(&table, now).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a desk was fed before the node read for every running cell's quest"
    );
    // The wait ends once the node read for the quest, which it finds
    // no folder of here: it claims nothing.
    stood.reads(ABSENT);
    stood.feeds(&table, now).await;

    let texts: BTreeSet<String> = stood
        .lines()
        .into_iter()
        .map(|(_, to, _, text)| {
            assert_eq!(to, "@DESK01", "only the desk is fed: {text}");
            text
        })
        .collect();
    assert_eq!(
        texts,
        BTreeSet::from([
            claimed_by("jsama/tern#12", OSPREY),
            unclaimed("jsama/tern#13"),
            unclaimed("jsama/tern#14"),
        ]),
        "the desk is told which running cell's quest claims a change by its README, and \
         no other's"
    );
}

#[tokio::test]
async fn only_a_table_naming_a_desk_has_the_quests_of_cells_elsewhere_read() {
    const ENDED: &str = "QEST-20261118-SKIFFS";
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (OSPREY, "work", &[], &["s-room"]),
            (ENDED, "work", &[], &["s-ended"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-room", "OSPREY1", "osprey", "busy", OSPREY),
            on_quest("s-ended", "SKIFFS1", "skiff", "ended", ENDED),
        ],
    );
    let now = jiff::Timestamp::now();

    let desked = stood.table(&desk_for("osprey-dev"));
    stood.feeds(&desked, now).await;
    assert_eq!(
        stood.asked_for(),
        [DESK, OSPREY],
        "a desk is fed by what every running cell's quest claims, here and elsewhere, \
         and by no ended cell's"
    );

    let none = stood.table(r#"{"say": ["github"]}"#);
    stood.feeds(&none, now).await;
    assert_eq!(
        stood.asked_for(),
        [DESK],
        "with no desk named, only this machine's running cells' quests are read"
    );
}
