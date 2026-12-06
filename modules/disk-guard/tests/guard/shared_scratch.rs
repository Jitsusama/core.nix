//! What a quest shares between machines through mycelium, which the
//! survey leaves to the share on every machine holding it.

use crate::discover::{dir, file};
use crate::survey::{DAY, config, offers, real, written_ago};
use disk_guard::plan::Class;
use std::path::PathBuf;

/// A home holding quests, their workspaces and mycelium's ledgers.
struct Home {
    _root: tempfile::TempDir,
    quests: PathBuf,
    workspaces: PathBuf,
    ledgers: PathBuf,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = real(root.path());
        Home {
            quests: dir(&home.join("quests")),
            workspaces: dir(&home.join("workspaces")),
            ledgers: dir(&home.join("shared")),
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

    /// Writes `text` as the share's ledger of the quest `id`.
    fn ledger(&self, id: &str, text: &str) {
        file(&self.ledgers.join(format!("{id}.json")), text);
    }

    /// What a survey offers of the workspaces, but for what's in a `tmp/`,
    /// with no session at work on any quest.
    fn offered(&self) -> Vec<(PathBuf, Class)> {
        let config = config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                "shared": "{}" }}"#,
            self.workspaces.display(),
            self.quests.display(),
            self.ledgers.display()
        ));
        offers(&config, &[], &|_| false)
            .into_iter()
            .filter(|offer| offer.candidate.class != Class::QuestTemp)
            .map(|offer| (offer.candidate.path, offer.candidate.class))
            .collect()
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

// The share writes its ledgers as it goes, so one can be read half
// written, or be something else under a ledger's name. Not knowing what
// the quest shares, the guard keeps all it left, while a quest with no
// ledger at all shares nothing and goes by its age.
#[test]
fn a_ledger_that_cant_be_read_keeps_every_folder_its_quest_left() {
    let home = Home::new();
    let torn = "QEST-20200101-TORNLG";
    home.quest(torn, "active", &["staging", "lab"]);
    home.ledger(torn, r#"{"files":{},"scratch":["sta"#);
    let unshared = home.quest("QEST-20200101-UNSHAR", "active", &["lab"]);
    assert_eq!(
        home.offered(),
        [(unshared.join("lab"), Class::QuestScratch)],
        "a torn ledger's quest gave something up, or one with none kept it"
    );
}

// A quest that's over and still shares its scratch is the share's to take
// away, which it does on each machine once the quest has ended at both
// ends: taking the workspace whole would take what it shares with it.
#[test]
fn a_quest_over_that_shares_its_scratch_is_left_to_the_share() {
    let home = Home::new();
    let ended = "QEST-20200101-ENDSHR";
    home.quest(ended, "concluded", &["staging"]);
    home.ledger(ended, r#"{"scratch":["staging"]}"#);
    let own = home.quest("QEST-20200101-ENDOWN", "concluded", &["lab"]);
    assert_eq!(
        home.offered(),
        [(own, Class::Workspace)],
        "a workspace sharing its scratch was offered whole, or one not sharing wasn't"
    );
}
