//! What a quest shares between machines through mycelium, which the
//! survey leaves to the share on every machine holding it, and a pass
//! leaves too once the quest has shared it since.

use crate::discover::{dir, file};
use crate::survey::{DAY, config, now, offers, real, surveyed_asking, written_ago};
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::plan::Class;
use disk_guard::replaced::Uses;
use disk_guard::sizes::Sizes;
use disk_guard::survey::{LedgerNote, Offer};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A home holding quests, their workspaces, and the ledgers of the home
/// realm's node and of a further realm's.
struct Home {
    _root: tempfile::TempDir,
    quests: PathBuf,
    workspaces: PathBuf,
    ledgers: PathBuf,
    further: PathBuf,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = real(root.path());
        Home {
            quests: dir(&home.join("quests")),
            workspaces: dir(&home.join("workspaces")),
            ledgers: dir(&home.join("mycelium/shared")),
            further: dir(&home.join("mycelium/other/shared")),
            _root: root,
        }
    }

    /// The workspace of a quest whose README says `status`, holding each
    /// of `folders` beside its `tmp/`, nothing in them written for a week.
    fn quest(&self, id: &str, status: &str, folders: &[&str]) -> PathBuf {
        file(
            &self.quests.join(format!("{id}/README.md")),
            &format!("---\nid: {id}\nstatus: {status}\nupdated: 2020-01-01\n---\n# A quest\n"),
        );
        let workspace = dir(&self.workspaces.join(id));
        for name in folders {
            let folder = dir(&workspace.join(name));
            file(&folder.join("run.log"), "x");
            written_ago(&folder.join("run.log"), 8.0 * DAY);
            written_ago(&folder, 8.0 * DAY);
        }
        workspace
    }

    /// Writes `text` as the home realm's ledger of the quest `id`.
    fn ledger(&self, id: &str, text: &str) {
        file(&self.ledgers.join(format!("{id}.json")), text);
    }

    /// Writes `text` as the further realm's ledger of the quest `id`.
    fn further_ledger(&self, id: &str, text: &str) {
        file(&self.further.join(format!("{id}.json")), text);
    }

    /// The workspaces as a source, its quests sharing through each folder
    /// of ledgers in `shared`.
    fn config(&self, shared: &[&Path]) -> Config {
        let shared: Vec<_> = shared
            .iter()
            .map(|folder| folder.display().to_string())
            .collect();
        config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                "shared": {shared:?} }}"#,
            self.workspaces.display(),
            self.quests.display(),
        ))
    }

    /// Every offer a survey makes of the workspaces but for what's in a
    /// `tmp/`, with no session at work on any quest.
    fn offers(&self) -> Vec<Offer> {
        let config = self.config(&[&self.ledgers, &self.further]);
        offers(&config, &[], &|_| false)
            .into_iter()
            .filter(|offer| offer.candidate.class != Class::QuestTemp)
            .collect()
    }

    /// What a survey of the workspaces, their quests sharing through each
    /// folder of ledgers in `shared`, notes of the ledgers.
    fn noted(&self, shared: &[&Path]) -> BTreeMap<PathBuf, LedgerNote> {
        let none = BTreeMap::new();
        let (.., notes) = surveyed_asking(
            &self.config(shared),
            &[],
            &|_| false,
            &|_| false,
            &none,
            &Uses::default(),
            (now(), Sizes::default(), &Awake::default(), &|| false, None),
        );
        notes
    }

    /// What a survey offers of the workspaces, as `offers` does, in the
    /// order of their paths.
    fn offered(&self) -> Vec<(PathBuf, Class)> {
        let mut offered: Vec<_> = self
            .offers()
            .into_iter()
            .map(|offer| (offer.candidate.path, offer.candidate.class))
            .collect();
        offered.sort_by(|(left, _), (right, _)| left.cmp(right));
        offered
    }
}

// On 6 December a laptop's guard, critically full, took three folders a
// quest at work on another machine shared: idle on the laptop, they kept
// the times they were written where they were made. The share then took
// them from the machine at work on them, 2,560 files nothing could
// rebuild. A folder the quest's ledger names is never offered, however
// long unwritten, while one it doesn't name still is.
#[test]
fn a_folder_a_quest_shares_through_mycelium_is_never_offered() {
    let home = Home::new();
    let id = "QEST-20200101-SHARED";
    let workspace = home.quest(id, "active", &["staging", "d0e7-logs", "lab"]);
    home.ledger(
        id,
        r#"{"files":{"staging/run.log":{"version":{"a":1}}},"scratch":["d0e7-logs","staging"]}"#,
    );
    assert_eq!(
        home.offered(),
        [(workspace.join("lab"), Class::QuestScratch)],
        "a shared folder was offered, or the folder not shared wasn't"
    );
}

// A machine joining a further realm runs a node for it, keeping that
// realm's ledgers in its own state: a quest shared there is as shared as
// one the home realm shares, a folder either realm names is shared, and
// one either realm's ledger can't be read for keeps all it left, whichever
// realm is read first.
#[test]
fn a_quest_a_further_realm_shares_keeps_what_it_shares() {
    let home = Home::new();
    let id = "QEST-20200101-FURTHR";
    let workspace = home.quest(id, "active", &["evidence", "lab"]);
    home.further_ledger(id, r#"{"files":{},"scratch":["evidence"]}"#);
    let both = "QEST-20200101-BOTHRL";
    let either = home.quest(both, "active", &["staging", "evidence", "lab"]);
    home.ledger(both, r#"{"files":{},"scratch":["staging"]}"#);
    home.further_ledger(both, r#"{"files":{},"scratch":["evidence"]}"#);
    let torn = "QEST-20200101-TORNFR";
    home.quest(torn, "active", &["staging", "lab"]);
    home.ledger(torn, r#"{"files":{},"scratch":["staging"]}"#);
    home.further_ledger(torn, "{");
    let torn_home = "QEST-20200101-TORNHM";
    home.quest(torn_home, "active", &["staging", "lab"]);
    home.ledger(torn_home, "{");
    home.further_ledger(torn_home, r#"{"files":{},"scratch":["staging"]}"#);
    assert_eq!(
        home.offered(),
        [
            (either.join("lab"), Class::QuestScratch),
            (workspace.join("lab"), Class::QuestScratch),
        ],
        "a further realm's shared folder was offered, or a torn ledger let one go"
    );
}

// Mycelium writes a ledger beside and renames it into place, so one torn
// or of another shape isn't one it wrote: a mycelium whose ledgers
// changed shape, or something else under a ledger's name. A name other
// than a folder's bare name is one mycelium refuses to share. Not knowing
// what the quest shares, the guard keeps all it left, while a quest with
// no ledger, or a ledger naming no folder, shares nothing and goes by its
// age.
#[test]
fn a_ledger_that_cant_be_read_keeps_every_folder_its_quest_left() {
    let home = Home::new();
    let torn = "QEST-20200101-TORNLG";
    home.quest(torn, "active", &["staging", "lab"]);
    home.ledger(torn, r#"{"files":{},"scratch":["sta"#);
    let folder = "QEST-20200101-DIRLGR";
    home.quest(folder, "active", &["lab"]);
    dir(&home.ledgers.join(format!("{folder}.json")));
    let fileless = "QEST-20200101-NOFILE";
    home.quest(fileless, "active", &["staging", "lab"]);
    home.ledger(fileless, r#"{"scratch":["staging"]}"#);
    let pathed = "QEST-20200101-PATHED";
    home.quest(pathed, "active", &["staging", "lab"]);
    home.ledger(pathed, r#"{"files":{},"scratch":["staging/"]}"#);
    let nested = "QEST-20200101-NESTED";
    home.quest(nested, "active", &["staging", "lab"]);
    home.ledger(nested, r#"{"files":{},"scratch":["staging/run"]}"#);
    let mixed = "QEST-20200101-MIXEDN";
    home.quest(mixed, "active", &["staging", "lab"]);
    // A bare name read before the nested one, as the set sorts them, so a
    // reader asking only the first name of a ledger lets `staging` go.
    home.ledger(mixed, r#"{"files":{},"scratch":["lab","staging/run"]}"#);
    // A key met twice isn't a ledger mycelium wrote: read last-wins, it
    // would share nothing.
    let twice = "QEST-20200101-DUPKEY";
    home.quest(twice, "active", &["staging", "lab"]);
    home.ledger(twice, r#"{"files":{},"scratch":["staging"],"scratch":[]}"#);
    // A list reads as a ledger by place to a derived reader: `[{}]` as
    // files and no scratch, sharing nothing.
    let listed = "QEST-20200101-LISTED";
    home.quest(listed, "active", &["staging", "lab"]);
    home.ledger(listed, "[{}]");
    let unshared = home.quest("QEST-20200101-UNSHAR", "active", &["lab"]);
    let empty = "QEST-20200101-EMPTYS";
    let nothing = home.quest(empty, "active", &["lab"]);
    home.ledger(empty, r#"{"files":{}}"#);
    assert_eq!(
        home.offered(),
        [
            (nothing.join("lab"), Class::QuestScratch),
            (unshared.join("lab"), Class::QuestScratch),
        ],
        "a ledger the guard can't read gave something up, or one sharing nothing kept it"
    );
}

// A quest kept whole for a ledger the guard can't read stays until someone
// mends it, and a node keeping its ledgers elsewhere than the guard reads
// lets what it shares go by age: neither shows on the disk, so the survey
// notes each, with why, for the daemon to say.
#[test]
fn a_ledger_that_cant_be_read_and_a_folder_of_them_not_there_are_noted() {
    let home = Home::new();
    let torn = "QEST-20200101-NOTETN";
    home.quest(torn, "active", &["lab"]);
    home.ledger(torn, "[{}]");
    let shared = "QEST-20200101-NOTESH";
    home.quest(shared, "active", &["lab"]);
    home.further_ledger(shared, r#"{"files":{},"scratch":["lab"]}"#);
    // A name from another machine is said quoted, so a line break in it
    // can't start a journal line of its own.
    let named = "QEST-20200101-NOTENM";
    home.quest(named, "active", &["lab"]);
    home.ledger(named, r#"{"files":{},"scratch":["a\n<0>b/c"]}"#);
    let gone = home.ledgers.with_file_name("gone");
    let notes = home.noted(&[&home.ledgers, &home.further, &gone]);
    let kept = |why: &str| LedgerNote {
        keeps: true,
        tail: format!("can't be read ({why}), so all its quest left is kept until it can"),
    };
    assert_eq!(
        notes[&home.ledgers.join(format!("{torn}.json"))],
        kept("it isn't a JSON object"),
        "the list wasn't noted as one"
    );
    assert_eq!(
        notes[&home.ledgers.join(format!("{named}.json"))],
        kept(r#"it names "a\n<0>b/c", not a folder's bare name"#),
        "the name that isn't bare wasn't noted quoted"
    );
    let missing = LedgerNote {
        keeps: false,
        tail: "isn't there, so no quest is read as shared through it".to_owned(),
    };
    assert_eq!(notes[&gone], missing, "the folder not there wasn't noted");
    assert_eq!(notes.len(), 3, "a ledger read whole was noted: {notes:?}");
}

// A quest that's over and still shares its scratch is the share's to take
// away, which it does on each machine once the quest has ended at both
// ends: taking the workspace whole would take what it shares with it. One
// whose ledger can't be read may share anything, and one whose ledger
// names nothing goes whole.
#[test]
fn a_quest_over_that_shares_its_scratch_is_left_to_the_share() {
    let home = Home::new();
    let ended = "QEST-20200101-ENDSHR";
    home.quest(ended, "concluded", &["staging"]);
    home.ledger(ended, r#"{"files":{},"scratch":["staging"]}"#);
    let torn = "QEST-20200101-ENDTRN";
    home.quest(torn, "concluded", &["staging"]);
    home.ledger(torn, r#"{"files":"#);
    let named_none = "QEST-20200101-ENDNON";
    let nothing = home.quest(named_none, "concluded", &["lab"]);
    home.ledger(named_none, r#"{"files":{}}"#);
    let own = home.quest("QEST-20200101-ENDOWN", "concluded", &["lab"]);
    assert_eq!(
        home.offered(),
        [(nothing, Class::Workspace), (own, Class::Workspace)],
        "a workspace that may share its scratch was offered whole, or one not sharing wasn't"
    );
}

// A pass can come hours after its survey, and a quest can start sharing a
// folder meanwhile, or its ledger land after files that keep the times
// they were written elsewhere. What the survey offered is asked of the
// ledgers again just before it goes, and kept once they name it or can't
// be read, while what they still don't name goes.
// A pass reads who uses what through a `/proc`, a stand-in here as in
// every test of one, so this runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn what_a_quest_shared_since_its_survey_is_kept_at_the_pass() {
    use crate::host::empty_scan;
    use disk_guard::host::Reclaim;
    use disk_guard::pass::{Outcome, Reclaimer};
    use std::path::Path;
    let home = Home::new();
    let working = "QEST-20200101-NOWSHR";
    let workspace = home.quest(working, "active", &["lab", "runs"]);
    let (lab, runs) = (workspace.join("lab"), workspace.join("runs"));
    let ended = "QEST-20200101-NOWEND";
    let over = home.quest(ended, "concluded", &["staging"]);
    let own = home.quest("QEST-20200101-NOWOWN", "concluded", &["notes"]);
    let torn = "QEST-20200101-NOWTRN";
    let torn_lab = home.quest(torn, "active", &["lab"]).join("lab");
    let torn_over = "QEST-20200101-NOWTRO";
    let torn_whole = home.quest(torn_over, "concluded", &["staging"]);
    let offers = home.offers();
    home.ledger(working, r#"{"files":{},"scratch":["lab"]}"#);
    home.further_ledger(ended, r#"{"files":{},"scratch":["staging"]}"#);
    home.ledger(torn, "{");
    home.further_ledger(torn_over, "{");
    let proc = tempfile::tempdir().unwrap();
    let mut scan = empty_scan(proc.path());
    let mut reclaim = Reclaim::new(&offers, &mut scan);
    let mut outcome = |path: &Path| {
        let offer = offers
            .iter()
            .find(|offer| offer.candidate.path == path)
            .unwrap_or_else(|| panic!("{} wasn't offered", path.display()));
        reclaim.reclaim(&offer.candidate)
    };
    let shared = Outcome::Kept("its ledgers share it now or can't be read".to_owned());
    assert_eq!(outcome(&lab), shared, "a folder shared since was taken");
    assert_eq!(
        outcome(&over),
        shared,
        "a workspace sharing since was taken"
    );
    assert_eq!(
        outcome(&torn_lab),
        shared,
        "a folder whose ledger tore was taken"
    );
    assert_eq!(
        outcome(&torn_whole),
        shared,
        "a workspace whose ledger tore was taken"
    );
    assert_eq!(
        outcome(&runs),
        Outcome::Reclaimed,
        "a folder its ledger doesn't name stayed"
    );
    assert_eq!(
        outcome(&own),
        Outcome::Reclaimed,
        "a workspace sharing nothing stayed"
    );
    assert!(
        [&lab, &over, &torn_lab, &torn_whole]
            .iter()
            .all(|kept| kept.exists()),
        "what was kept went anyway"
    );
    assert!(!runs.exists() && !own.exists(), "what went is still there");
}
