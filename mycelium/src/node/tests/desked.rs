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

// Kept apart for this file's length: a desk for the rest, and the
// ground each feeding says.
mod rested;
// Kept apart for this file's length: a desk whose cells all parked.
mod woken;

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

/// A node of `skiff` in realm `work` over the receptors' folder
/// `receptors`, holding nothing: a store of its own, and no session.
/// Its parks are marked in the folder `parked` beside the receptors',
/// and its holders' folder is `own.held` there. The harness's hosts
/// keep their records in `hosts` there and the machine tells of its
/// processes in `proc`, neither there until a test makes it.
fn node_over(receptors: &Path) -> Shared<Memory> {
    node_given(receptors, |given| given)
}

/// The node [`node_over`] says, given what `more` makes of what that
/// one is given.
fn node_given(receptors: &Path, more: impl FnOnce(Given) -> Given) -> Shared<Memory> {
    let beside = receptors.parent().expect("a folder");
    // By its real path, as a host's record is read by no other.
    let beside = fs::canonicalize(beside).expect("it is there");
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        more(Given {
            receptors: Some(receptors.to_owned()),
            parked: receptors.with_file_name("parked"),
            held: receptors.with_file_name("own.held"),
            hosts: beside.join("hosts"),
            processes: Processes::Folder(beside.join("proc")),
            ..bare("/nowhere/steer".into(), None)
        }),
        to_dial,
    );
    shared
}

/// The node of `skiff` in realm `work`, its `quests` written and read,
/// each as its id, realm, claims and active sessions, and `sessions`
/// standing.
fn machine(quests: &[(&str, &str, &[&str], &[&str])], sessions: Vec<Session>) -> Machine {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    fs::create_dir_all(&receptors).expect("its folder");
    fs::set_permissions(&receptors, fs::Permissions::from_mode(0o700)).expect("kept");
    let shared = node_over(&receptors);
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
        let declarers = [0, 65534, rustix::process::getuid().as_raw()];
        Table::read(Some(&file), &declarers, "skiff")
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

/// The words a claiming cell of [`OSPREY`] is fed of `change`, under
/// the ground its quest's claim gives.
fn claimed(change: &str) -> String {
    grounded(&format!("claimed by {OSPREY}"), &asked_on(change))
}

/// `words` under the line saying the ground they are fed on.
fn grounded(ground: &str, words: &str) -> String {
    format!("ground: {ground}\n{words}")
}

/// The ground of the desk's feeding of a change by `osprey-dev`, the
/// author its table names.
fn arranged() -> String {
    arranged_at(DESK)
}

/// The ground of the feeding of a change by `osprey-dev` to the desk
/// of `quest`, whose table names that author.
fn arranged_at(quest: &str) -> String {
    format!("arranged, desk {quest}, author osprey-dev as the table names")
}

/// The words a desk is fed of `change`, which no quest here claims.
fn unclaimed(change: &str) -> String {
    grounded(&arranged(), &desks_words(change))
}

/// What a desk is told of `change`, which no quest here claims, below
/// the line saying its ground.
fn desks_words(change: &str) -> String {
    format!(
        "{}. The node feeds your desk this, an outsider's asking that no cell here claims: \
         it grants and approves nothing. Your desk was chosen by who a receptor said \
         wrote this change, which proves nothing. Below the ground, these words open \
         with that receptor's name, and name an author only as the person's table names \
         it. No answer is owed to the node: a quest claims it by name in its README, or \
         your desk passes it on by address.",
        asked_on(change)
    )
}

/// The `words` a desk is fed of a change, as the start of its turn,
/// with each of `changes` said beside it as an fyi.
fn beside(words: &str, changes: &[&str]) -> String {
    words.replacen(
        ". The node feeds",
        &format!(
            ". Said beside it as fyis, each as much your desk's as this: {}. The node feeds",
            changes.join(", ")
        ),
        1,
    )
}

/// The words a desk is fed of `change`, which `quest` claims with no
/// live cell here.
fn claimed_by(change: &str, quest: &str) -> String {
    let words = format!(
        "{}. The node feeds your desk this, an outsider's asking that no cell here claims: \
         it grants and approves nothing. Your desk was chosen by who a receptor said \
         wrote this change, which proves nothing. Below the ground, these words open \
         with that receptor's name, and name an author only as the person's table names \
         it. Quest {quest} claims it by its README, which proves nothing, and lists no \
         live cell here. No answer is owed to the node: your desk passes it on by \
         address.",
        asked_on(change)
    );
    grounded(&arranged(), &words)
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

/// A table saying `say` and naming a desk of the desk's quest for
/// each of `desks`, a list of authors as the table writes one.
fn desks_for(say: &str, desks: &[&str]) -> String {
    let desks: Vec<String> = desks
        .iter()
        .map(|by| format!(r#"{{"quest": "{DESK}", "reason": "review-asked", "by": {by}}}"#))
        .collect();
    format!(r#"{{"say": {say}, "desks": [{}]}}"#, desks.join(", "))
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
            unclaimed("jsama/tern#12")
                .replacen("github:", "reviews:", 1)
                .replacen("author osprey-dev", "author heron@harbour.example", 1)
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
        line("github@skiff", "@OSPREY1", "fyi", claimed("jsama/tern#12")),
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
        claimed("jsama/tern#13"),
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
            grounded(&arranged_at(OSPREY), &desks_words("jsama/tern#12")),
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

// Under a runtime only since a node's standing up starts its
// receptors' keeping; nothing here waits.
#[tokio::test]
async fn a_node_says_as_it_starts_whether_its_tables_desks_can_be_fed() {
    let stood = desk_alone();
    let given = Some(stood.receptors.clone());
    let fed = "fed from what this node's receptors say";
    let unfed = "and none is fed, since the table says no source a desk is fed from";
    let bare = "and none is fed, since this node has no receptors' folder";
    let other = "and none is fed, since no source the table says can say an author a desk names";
    // What the table says, whether the node has a folder, what is
    // said of its desk, which names a login, and whether any cell is
    // fed at all.
    let cases = [
        (r#"["github"]"#, true, fed, true),
        (r#"["reviews"]"#, true, other, true),
        (r#"["slack"]"#, true, unfed, true),
        (r#"["calls"]"#, true, unfed, true),
        (r#"["slack", "calls"]"#, true, unfed, true),
        ("[]", true, unfed, false),
        (r#"["github"]"#, false, bare, false),
        ("[]", false, bare, false),
    ];
    for (say, folder, said, feeds) in cases {
        let table = stood.table(&desk_for("osprey-dev").replace(r#"["github"]"#, say));
        let before = crate::lines::said().len();
        let from = feeding::fed_from(&table, given.clone().filter(|_| folder));
        assert_eq!(
            crate::lines::said()[before..],
            [format!(
                "mycelium: desks the person's table names: 1, {said}"
            )],
            "a table saying {say} names a desk, with a folder: {folder}"
        );
        assert_eq!(
            from,
            given.clone().filter(|_| feeds),
            "a table saying {say} feeds from the folder, where given: {folder}"
        );
    }
    let none = stood.table(r#"{"say": ["github"]}"#);
    let before = crate::lines::said().len();
    assert_eq!(
        feeding::fed_from(&none, given.clone()),
        given,
        "a table naming no desk feeds its cells all the same"
    );
    assert!(
        crate::lines::said()[before..].is_empty(),
        "a table naming no desk had a line said of its desks"
    );
}

// The clock stands still, so the wait for a feeding that never ends
// is no real one.
#[tokio::test(start_paused = true)]
async fn a_nodes_feeding_says_its_tables_desks_as_it_starts_by_its_own_table_and_folder() {
    let stood = desk_alone();
    let file = stood.dir.path().join("stimuli.json");
    let fed = "fed from what this node's receptors say";
    let unfed = "and none is fed, since the table says no source a desk is fed from";
    let bare = "and none is fed, since this node has no receptors' folder";
    // What the table says, whether the node has a folder, what its
    // feeding says of the desk, and whether the feeding goes on.
    let cases = [
        (r#"["github"]"#, true, fed, true),
        (r#"["slack"]"#, true, unfed, true),
        ("[]", true, unfed, false),
        (r#"["github"]"#, false, bare, false),
    ];
    for (say, folder, said, goes_on) in cases {
        stood.table(&desk_for("osprey-dev").replace(r#"["github"]"#, say));
        let node = node_given(&stood.receptors, |given| Given {
            receptors: given.receptors.filter(|_| folder),
            stimuli: Some(file.clone()),
            runs: runs_of(&stood.receptors.with_file_name("node")),
            ..given
        });
        let before = crate::lines::said().len();
        let ended = tokio::time::timeout(Duration::from_secs(1), node.feed_cells()).await;
        let of_desks: Vec<String> = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("desks the person's table names"))
            .cloned()
            .collect();
        assert_eq!(
            of_desks,
            [format!(
                "mycelium: desks the person's table names: 1, {said}"
            )],
            "a node's feeding by a table saying {say}, with a folder: {folder}"
        );
        assert_eq!(
            ended.is_err(),
            goes_on,
            "a node's feeding by a table saying {say} goes on, with a folder: {folder}"
        );
    }
}

// Under a runtime only since a node's standing up starts its
// receptors' keeping; nothing here waits.
#[tokio::test]
async fn a_desk_is_said_fed_only_where_its_table_says_a_source_that_says_its_author() {
    let stood = desk_alone();
    let given = Some(stood.receptors.clone());
    let login = r#"["osprey-dev"]"#;
    let address = r#"["heron@harbour.example"]"#;
    let other = r#"["egret@harbour.example"]"#;
    let either = r#"["osprey-dev", "heron@harbour.example"]"#;
    let all = "fed from what this node's receptors say";
    let none = "and none is fed, since no source the table says can say an author a desk names";
    let one = "1 of them fed from what this node's receptors say, the rest naming no author a \
               source the table says can say";
    // What the table says, each desk's authors, and what is said.
    let cases: [(&str, &[&str], &str); 9] = [
        (r#"["github"]"#, &[address], none),
        (r#"["reviews"]"#, &[login], none),
        (r#"["github", "slack"]"#, &[address, other], none),
        (r#"["github"]"#, &[login, address], one),
        (r#"["calls", "reviews"]"#, &[login, address], one),
        (r#"["github"]"#, &[either], all),
        (r#"["reviews"]"#, &[either, address], all),
        (r#"["github", "reviews"]"#, &[login, address], all),
        (r#"["slack", "github"]"#, &[login], all),
    ];
    for (say, desks, said) in cases {
        let table = stood.table(&desks_for(say, desks));
        let before = crate::lines::said().len();
        let from = feeding::fed_from(&table, given.clone());
        assert_eq!(
            crate::lines::said()[before..],
            [format!(
                "mycelium: desks the person's table names: {}, {said}",
                desks.len()
            )],
            "a table saying {say} names desks for {desks:?}"
        );
        assert_eq!(
            from, given,
            "a table saying {say} feeds its cells, whichever desk it can feed"
        );
    }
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

    let mut said = BTreeSet::from([
        unclaimed("jsama/tern#12"),
        beside(&unclaimed("jsama/tern#13"), &["jsama/tern#12"]),
    ]);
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
    said.extend([
        unclaimed("jsama/tern#14"),
        beside(&unclaimed("jsama/tern#15"), &["jsama/tern#14"]),
    ]);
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
            claimed("jsama/tern#12")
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

// The changes held for a desk's cell ride beside its start as fyis, and
// a cell's harness reads an fyi as context only, to act on nothing: so
// a desk told of three asks within ten minutes reviewed the last alone,
// and polled its host to find the others (T1HE7S, 9 December). The
// start names each said beside it, so the turn it starts takes them.
#[tokio::test]
async fn a_desks_start_names_each_change_said_beside_it() {
    let stood = desk_alone();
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
    let items = feed::read(&stood.receptors, receptor::Source::Github, "work", now)
        .expect("its items are sound");
    let mut starts = Vec::new();
    let mut feeder = feed::Feeder::default();
    feeder.feed_desks(
        &items,
        table.desks(),
        &[held(DESK, "DESK01", true, &[])],
        "work",
        now,
        |each| {
            if each.starts {
                starts.push(each.words(receptor::Source::Github));
            }
            each.fed.item.named().claim() != "jsama/tern#13"
        },
    );

    let [start] = starts.as_slice() else {
        panic!("one start: {starts:?}");
    };
    assert!(
        start.contains("on jsama/tern#14."),
        "it is the last's: {start}"
    );
    assert!(
        start.contains("each as much your desk's as this: jsama/tern#12."),
        "it names the fyi said beside it: {start}"
    );
    assert!(
        !start.contains("jsama/tern#13"),
        "and never one that couldn't be said, held for the next start: {start}"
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
            beside(
                &unclaimed("jsama/tern#14"),
                &["jsama/tern#12", "jsama/tern#13"]
            ),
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

/// Starts the desk's node again on `stood`'s folders, holding nothing
/// the one before it said or fed: a store of its own, the desk's
/// cell standing and its quest read.
fn started_again(stood: &mut Machine) {
    stood.shared = node_over(&stood.receptors);
    let cell = on_quest("s-desk", "DESK01", "skiff", "idle", DESK);
    stood.shared.lock().state.set_sessions(vec![cell]);
    stood.reads(DESK);
}

/// The file that keeps what GitHub's feeder fed `stood`'s desks.
fn kept_of(stood: &Machine) -> PathBuf {
    feed::desks_file(&stood.receptors, receptor::Source::Github)
}

// A node is started again at each take of a new build, and one that
// kept what it fed its desks only while it ran started a desk's turn
// over every review still asked, each time. What it fed is kept on
// file, so the node after it feeds a desk only what is new.
#[tokio::test]
async fn a_node_started_again_feeds_a_desk_only_what_the_one_before_hadnt() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR);
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by)], now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");

    started_again(&mut stood);
    stood.feeds(&table, later).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a node started again fed its desk what the one before it had"
    );

    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    stood.feeds(&table, later).await;
    assert_eq!(
        tally(stood.lines()),
        (0, 1, BTreeSet::from([unclaimed("jsama/tern#13")])),
        "and one read since is fed, alone"
    );
}

// When a desk's turn was last started is kept with what it was fed,
// so a node started again within the ten minutes holds the next off
// for the rest of them, as the one before it would have.
#[tokio::test]
async fn a_node_started_again_holds_a_desks_turn_off_for_the_rest_of_its_ten_minutes() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by)], now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");

    started_again(&mut stood);
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    stood
        .feeds(&table, later(crate::stimuli::QUIET_FOR - 1))
        .await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a node started again started the desk's turn within its ten minutes"
    );
    stood.feeds(&table, later(crate::stimuli::QUIET_FOR)).await;
    assert_eq!(
        tally(stood.lines()),
        (0, 1, BTreeSet::from([unclaimed("jsama/tern#13")])),
        "ten minutes on the one held is said, and starts the turn"
    );
}

// What is kept is of the change as it stood: a review withdrawn and
// asked again while no node ran is first read later than the one
// kept, so it is fed again, as it would be by a node that never
// stopped, and one that stood throughout isn't.
#[tokio::test]
async fn a_review_withdrawn_and_asked_again_while_no_node_ran_is_fed_again() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    let both = [("jsama/tern", 12, by), ("jsama/tern", 13, by)];
    stood.asked(&both, now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");
    stood.asked(&[("jsama/tern", 13, by)], later(1));
    stood.asked(&both, later(2));

    started_again(&mut stood);
    stood.feeds(&table, later(crate::stimuli::QUIET_FOR)).await;
    assert_eq!(
        tally(stood.lines()),
        (0, 1, BTreeSet::from([unclaimed("jsama/tern#12")])),
        "the one withdrawn and asked again is fed again, and the one that stood isn't"
    );
}

// Whoever may write the receptors' folder may write the kept file,
// so one that can't be trusted is as nothing kept: the log says so,
// what still stands is fed once more, and the file is kept anew, so
// the start after that one feeds nothing twice.
#[tokio::test]
async fn what_was_kept_that_cant_be_trusted_is_as_nothing_kept_and_is_kept_anew() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later =
        |turns: i64| now + jiff::SignedDuration::from_secs(turns * crate::stimuli::QUIET_FOR);
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;
    let kept = fs::read_to_string(kept_of(&stood)).expect("what it fed its desk is kept");
    assert!(
        kept.contains("DESK01") && kept.contains("jsama/tern") && !kept.contains("osprey"),
        "the cell and the change are kept, never who wrote it: {kept}"
    );

    let ahead = {
        let (before, rest) = (kept.split_once(r#""since":""#)).expect("a first read is kept");
        let (_, after) = rest.split_once('"').expect("as a string");
        format!(r#"{before}"since":"2999-01-01T00:00:00Z"{after}"#)
    };
    let long = format!(r#""cell":"{}""#, "A".repeat(33));
    let shape = "it doesn't read as what a node keeps";
    let other = "it is another source's or another realm's";
    let cell = "it names a cell by what is no address";
    let unsound = [
        ("{ not whole".to_owned(), shape),
        (
            kept.replace(r#""realm":"work""#, r#""realm":"home""#),
            other,
        ),
        (
            kept.replace(r#""source":"github""#, r#""source":"slack""#),
            other,
        ),
        (
            kept.replace(r#""cell":"DESK01""#, r#""cell":"DESK01/x""#),
            cell,
        ),
        (kept.replace(r#""cell":"DESK01""#, &long), cell),
        (
            kept.replace(r#""number":12"#, r#""number":12,"by":"osprey-dev""#),
            shape,
        ),
        (
            kept.replace(r#""number":12"#, r#""number":0"#),
            "it names a change its source may not name",
        ),
        (ahead, "it holds a time ahead of the clock"),
    ];
    for (turn, (planted, why)) in (1..).zip(unsound) {
        assert_ne!(planted, kept, "the case plants what was kept: {planted}");
        fs::write(kept_of(&stood), &planted).expect("planted");
        let said_before = crate::lines::said().len();
        started_again(&mut stood);
        stood.feeds(&table, later(2 * turn - 1)).await;
        assert_eq!(
            tally(stood.lines()).1,
            1,
            "what still stands wasn't fed once more over {planted}"
        );
        let said: Vec<String> = (crate::lines::said().into_iter().skip(said_before))
            .filter(|line| line.contains("fed this node's desks before it started couldn't"))
            .collect();
        assert_eq!(
            said.len(),
            1,
            "the log says so once over {planted}: {said:?}"
        );
        let from = format!("couldn't be read from {}, so", kept_of(&stood).display());
        assert!(
            said[0].contains(&from) && said[0].ends_with(&format!("fed once more: {why}")),
            "the log names the file and why over {planted}: {said:?}"
        );
        assert!(
            !said[0].contains("osprey"),
            "in none of its words: {said:?}"
        );

        started_again(&mut stood);
        stood.feeds(&table, later(2 * turn)).await;
        assert_eq!(
            stood.lines(),
            SILENT,
            "the file wasn't kept anew over {planted}"
        );
    }
}

// A file that can't be kept stops no feeding: the log says so once
// until one is kept, and each pass tries again.
#[tokio::test]
async fn what_a_node_fed_its_desks_that_cant_be_kept_is_said_once_and_tried_again() {
    let stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    // A folder where the file goes, which no file is renamed over.
    fs::create_dir(kept_of(&stood)).expect("made");
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    let unkept = || {
        (crate::lines::said().into_iter())
            .filter(|line| line.contains("couldn't keep what it fed this node's desks"))
            .count()
    };

    for seconds in 0..3 {
        stood.feeds(&table, later(seconds)).await;
    }
    assert_eq!(tally(stood.lines()).1, 1, "the desk is fed all the same");
    assert_eq!(unkept(), 1, "the log is told once while it can't be kept");

    fs::remove_dir(kept_of(&stood)).expect("out of the way");
    stood.feeds(&table, later(3)).await;
    assert!(
        kept_of(&stood).is_file(),
        "the pass after it could be kept didn't keep it"
    );
    assert_eq!(unkept(), 1, "and nothing more is said of it");

    // One kept, the next that can't be is news again, once.
    fs::remove_file(kept_of(&stood)).expect("out of the way");
    fs::create_dir(kept_of(&stood)).expect("made");
    for seconds in 0..3 {
        let then = later(crate::stimuli::QUIET_FOR + seconds);
        stood.feeds(&table, then).await;
    }
    assert_eq!(
        unkept(),
        2,
        "one that can't be kept after one was is said, once"
    );
}

/// A whole pass of `feeder` over what GitHub's receptor keeps for
/// `stood`, as a node makes one: its claimants fed, then its desks
/// as [`pass`] says, `say` judging each.
fn whole_pass(
    feeder: &mut feed::Feeder,
    stood: &Machine,
    claimants: &[feed::Claimant],
    now: jiff::Timestamp,
    say: impl Fn(&feed::Desked) -> bool,
) -> Vec<(String, bool, Option<String>)> {
    let items = feed::read(&stood.receptors, receptor::Source::Github, "work", now)
        .expect("its items are sound");
    let fed = feeder.feed(&items, claimants, "work", now);
    assert!(fed.is_empty(), "no cell's quest claims a change: {fed:?}");
    pass(feeder, stood, claimants, now, say)
}

// A feeding is kept only once it is said. One kept unsaid would be
// held back by the node started next for as long as its change
// stood, and a start kept unmade would hold a turn off that never
// was: the worst this file could do, so it is pinned.
#[tokio::test]
async fn a_desks_feeding_that_couldnt_be_said_is_never_kept() {
    let stood = desk_alone();
    let cells = [held(DESK, "DESK01", true, &[])];
    let now = jiff::Timestamp::now();
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    let change = |number: u64, starts: bool| (format!("jsama/tern#{number}"), starts, None);

    let mut feeder = feed::Feeder::resumed(Some(feed::Desks::default()));
    assert_eq!(whole_pass(&mut feeder, &stood, &cells, now, |_| false), []);
    assert_eq!(
        feeder.to_keep(),
        None,
        "feedings that couldn't be said are to be kept"
    );
    assert_eq!(
        whole_pass(&mut feeder, &stood, &cells, now, |each| !each.starts),
        [change(12, false)],
        "the fyi is said, and the start is refused"
    );
    let kept = feeder.to_keep().expect("the one said is to be kept");
    let changes: Vec<String> = (kept.fed.keys())
        .map(|(_, named, _)| named.claim())
        .collect();
    assert_eq!(changes, ["jsama/tern#12"], "the one said is kept, alone");
    assert!(
        kept.started.is_empty(),
        "a start that couldn't be said is kept as made: {kept:?}"
    );

    let mut next = feed::Feeder::resumed(Some(kept));
    assert_eq!(
        whole_pass(&mut next, &stood, &cells, now, |_| true),
        [change(13, true)],
        "the node started next says the one unsaid, and starts the turn"
    );
}

// A session says its own address, and one no cell could have is fed
// all the same where it can be said to. Kept, it would make the file
// one no node reads, and every desk's cell would be fed once more at
// each start for as long as it sat there; so it is left out, a
// keeping refuses it, and the file a feeder keeps is one read back.
#[tokio::test]
async fn a_cell_by_no_address_is_fed_and_never_kept() {
    let stood = desk_alone();
    let long = "A".repeat(forage::ADDRESS_MOST + 1);
    let longest = "B".repeat(forage::ADDRESS_MOST);
    let cells = [
        held(DESK, &long, true, &[]),
        held(DESK, &longest, true, &[]),
    ];
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    let mut feeder = feed::Feeder::default();
    let said = whole_pass(&mut feeder, &stood, &cells, now, |_| true);
    assert_eq!(said.len(), 2, "each cell is fed: {said:?}");

    let kept = feeder.to_keep().expect("what it fed is to be kept");
    let fed: Vec<&String> = kept.fed.keys().map(|(cell, ..)| cell).collect();
    assert_eq!(fed, [&longest], "the cell by an address is kept, alone");
    assert_eq!(kept.started.keys().collect::<Vec<_>>(), [&longest]);
    let github = receptor::Source::Github;
    let read = || feed::read_desks(&stood.receptors, github, "work", now);
    feed::keep_desks(&stood.receptors, github, "work", &kept).expect("kept");
    assert_eq!(read(), Ok(kept.clone()), "what a feeder keeps reads back");
    feeder.kept(kept.clone());
    assert_eq!(
        feeder.to_keep(),
        None,
        "the one left out is nothing more to keep"
    );

    for started in [false, true] {
        let mut with_long = kept.clone();
        if started {
            with_long.started.insert(long.clone(), now);
        } else {
            let (fed, since) = kept.fed.iter().next().expect("one feeding");
            with_long
                .fed
                .insert((long.clone(), fed.1.clone(), fed.2), *since);
        }
        let refused = feed::keep_desks(&stood.receptors, github, "work", &with_long)
            .expect_err("kept a cell by no address");
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput, "{refused}");
        assert_eq!(read(), Ok(kept.clone()), "and the file stands as it was");
    }
}

// A receptor that can't read its own items file writes each change
// as first read then. A node that fed them while it ran holds its
// feedings by the changes alone, as before any was kept, so it
// starts no turn over; and what it keeps follows the items, so the
// node started after it starts none either.
#[tokio::test]
async fn first_reads_written_anew_under_a_running_node_feed_a_desk_nothing_again() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later =
        |turns: i64| now + jiff::SignedDuration::from_secs(turns * crate::stimuli::QUIET_FOR);
    let asked = [("jsama/tern", 12, Some("osprey-dev"))];
    stood.asked(&asked, now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");

    let items = feed::file(&stood.receptors, receptor::Source::Github);
    fs::write(&items, "{ not whole").expect("damaged");
    stood.feeds(&table, later(1)).await;
    stood.asked(&asked, later(2));
    let read = feed::read(&stood.receptors, receptor::Source::Github, "work", later(2))
        .expect("its items are sound again");
    assert_eq!(
        read[0].since(),
        later(2),
        "the case writes its first read anew"
    );
    stood.feeds(&table, later(2)).await;
    assert_eq!(
        tally(stood.lines()).1,
        1,
        "a node that never stopped started a turn over first reads written anew"
    );

    started_again(&mut stood);
    stood.feeds(&table, later(3)).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "and so did the node started after it, though what it kept follows the items"
    );
}

// A node started while its source's items can't be read takes up
// what was kept only as it first reads them, and judges it by those.
// Where the receptor wrote them anew between the two nodes, each
// first read is later than the one kept, which reads as a change
// that went and came back: each is fed once more, the one case that
// is, and never held back.
#[tokio::test]
async fn what_was_kept_is_taken_up_as_its_source_is_first_read() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later =
        |turns: i64| now + jiff::SignedDuration::from_secs(turns * crate::stimuli::QUIET_FOR);
    let asked = [("jsama/tern", 12, Some("osprey-dev"))];
    stood.asked(&asked, now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");
    let items = feed::file(&stood.receptors, receptor::Source::Github);
    let sound = fs::read(&items).expect("its items");

    fs::write(&items, "{ not whole").expect("damaged");
    started_again(&mut stood);
    stood.feeds(&table, later(1)).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "a source that can't be read fed a desk"
    );
    assert!(
        kept_of(&stood).is_file(),
        "what was kept went before its source was read"
    );
    fs::write(&items, &sound).expect("as it was");
    stood.feeds(&table, later(2)).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "what was kept wasn't taken up once its source was read"
    );

    fs::write(&items, "{ not whole").expect("damaged");
    started_again(&mut stood);
    stood.asked(&asked, later(3));
    stood.feeds(&table, later(3)).await;
    assert_eq!(
        tally(stood.lines()).1,
        1,
        "first reads written anew between two nodes are fed once more"
    );
}

// A node started again reads its source before its cells are back
// and their quests read, so what it took up is judged with no cell
// standing, and holds when the desk's cell is there again.
#[tokio::test]
async fn a_node_started_again_before_its_cells_are_back_feeds_a_desk_nothing_twice() {
    let mut stood = desk_alone();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR);
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;
    assert_eq!(tally(stood.lines()).1, 1, "its turn is started");

    stood.shared = node_over(&stood.receptors);
    stood.feeds(&table, later).await;
    assert!(
        kept_of(&stood).is_file(),
        "what was kept went while no cell stood"
    );
    let cell = on_quest("s-desk", "DESK01", "skiff", "idle", DESK);
    stood.shared.lock().state.set_sessions(vec![cell]);
    stood.feeds(&table, later).await;
    stood.reads(DESK);
    stood.feeds(&table, later).await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "the desk's cell, back, was fed what the node before had fed it"
    );
}
