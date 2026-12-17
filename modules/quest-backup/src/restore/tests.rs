//! A restore's tests, in a file of their own since with the code they passed 800
//! lines.

use super::*;
use crate::places::Places;
use crate::places::tests::{LINUX_TEMP, mac, places_of, readme};
use crate::publish::Remote;
use crate::testing::{Home, OTHER, PLAN, QUEST, Scene, age_key, back_up_with, files};
use serde_json::json;

/// A backup made on a Mac, published, then merged into a Linux home.
struct Fixture {
    scene: Scene,
    mac: Home,
    linux_root: PathBuf,
    linux: Home,
    identity: PathBuf,
    remote: PathBuf,
    publish: Remote,
    snapshot: PathBuf,
}

impl Fixture {
    fn new() -> Fixture {
        let scene = Scene::new();
        let root = scene.root().to_owned();
        let mac = Home::new(&root.join("mac"), mac()).create();
        let linux_root = root.join("linux");
        let linux = Home::new(&linux_root, linux_places(&linux_root)).create();
        let (identity, recipient) = age_key(&scene.tools, &root, "machine");
        let remote = root.join("remote.git");
        scene
            .tools
            .tool("git")
            .args(["init", "--quiet", "--bare"])
            .arg(&remote)
            .output()
            .unwrap();
        let publish = Remote {
            url: remote.to_string_lossy().into_owned(),
            branch: "age/mac".to_owned(),
            recipients: vec![recipient],
            identities: Vec::new(),
            limits: crate::chain::Limits::default(),
            presence: crate::presence::Presence::unknown(),
        };
        Fixture {
            snapshot: root.join("snapshot"),
            scene,
            mac,
            linux_root,
            linux,
            identity,
            remote,
            publish,
        }
    }

    /// Write a quest on the Mac, with a README and a plan holding the
    /// Mac's paths.
    fn mac_quest(&self, quest: &str, title: &str) {
        let readme = readme(quest, "/Users/someone", "/var/folders/xb/T")
            .replace("# A Quest", &format!("# {title}"));
        self.mac.quest(
            quest,
            files![
                "README.md" => readme,
                &format!("plans/{PLAN}.md") => format!("---\nid: {PLAN}\nat: /Users/someone/w\n---\nplan\n"),
            ],
        );
    }

    /// Back the Mac up, publish it, and open its chain as a restore
    /// would.
    fn backup(&self) -> Repository {
        let tools = &self.scene.tools;
        let outcome = back_up_with(
            tools,
            &self.mac.sources,
            &self.scene.root().join("mac.git"),
            Some(&self.publish),
            &crate::chain::Plugins::none(),
        )
        .unwrap();
        assert!(outcome.pushed, "{}", crate::backup::describe(&outcome));
        crate::chain::open_chain(
            tools,
            &self.remote.to_string_lossy(),
            "age/mac",
            std::slice::from_ref(&self.identity),
            &self.scene.root().join("chain.git"),
            &crate::chain::Plugins::none(),
        )
        .unwrap()
    }

    fn restore(&self, only: &[&str], replace_local: bool, dry_run: bool) -> Result<Restored> {
        let asked = Asked {
            only: only.iter().map(|quest| (*quest).to_owned()).collect(),
            replace_local,
            dry_run,
        };
        restore(&self.backup(), &self.linux.sources, &self.snapshot, &asked)
    }

    fn linux_file(&self, path: &str) -> String {
        fs::read_to_string(self.linux.sources.quests.join(path)).unwrap()
    }

    fn linux_rules(&self) -> Value {
        serde_json::from_str(&fs::read_to_string(&self.linux.sources.rules).unwrap()).unwrap()
    }
}

fn linux_places(root: &Path) -> Places {
    places_of(&[("HOME", &root.to_string_lossy()), ("TMPDIR", LINUX_TEMP)])
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn test_adds_the_quests_with_paths_for_this_machine() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");

    let restored = fixture.restore(&[], false, false).unwrap();

    assert_eq!(restored.added, [QUEST]);
    let readme = fixture.linux_file(&format!("{QUEST}/README.md"));
    let root = fixture.linux_root.display();
    assert!(
        readme.contains(&format!("value: {root}/src/core.nix")),
        "{readme}"
    );
    assert!(
        readme.contains(&format!("path: {root}/.local/state/pi/work/trees/core")),
        "{readme}"
    );
    assert!(
        readme.contains(&format!("scratchDir: /tmp/pi-quest-{QUEST}-L5JTaX")),
        "{readme}"
    );
    assert!(
        readme.contains("The clone is at /Users/someone/src/core.nix"),
        "{readme}"
    );
    assert_eq!(
        fixture.linux_file(&format!("{QUEST}/plans/{PLAN}.md")),
        format!("---\nid: {PLAN}\nat: {root}/w\n---\nplan\n")
    );
    assert_eq!(names(&fixture.linux.sources.quests), [QUEST]);
}

#[test]
fn test_brings_the_journeys_day_files_back_as_they_were_written() {
    let fixture = Fixture::new();
    let day = "attachments/journey/2026-12-04-from-a-mac.md";
    // A day's file has no frontmatter, so no path in it is this machine's
    // to rewrite, whether the backup took it as a document or, before it
    // knew the Journey's folder, as an attachment.
    let entries =
        "- **2026-12-04 18:12 -05:00**: built in /Users/someone/w, see `attachments/run.md`.\n";
    fixture.mac.quest(
        QUEST,
        files![
            "README.md" => "# One\n",
            day => entries,
            "attachments/journey.md" => "- **2026-10-20**: the first file.\n",
            "attachments/run.md" => "a run\n",
        ],
    );

    let restored = fixture.restore(&[], false, false).unwrap();

    assert_eq!(restored.added, [QUEST]);
    assert_eq!(fixture.linux_file(&format!("{QUEST}/{day}")), entries);
    assert_eq!(
        fixture.linux_file(&format!("{QUEST}/attachments/journey.md")),
        "- **2026-10-20**: the first file.\n"
    );
    assert_eq!(
        fixture.linux_file(&format!("{QUEST}/attachments/run.md")),
        "a run\n"
    );
}

#[test]
fn test_keeps_a_local_quest_and_names_it() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "From the Mac");
    fixture.mac_quest(OTHER, "A Quest");
    fixture
        .linux
        .quest(QUEST, files!["README.md" => "# Here\n"]);

    let restored = fixture.restore(&[], false, false).unwrap();

    assert_eq!(restored.added, [OTHER]);
    assert_eq!(restored.kept, [QUEST]);
    assert_eq!(
        fixture.linux_file(&format!("{QUEST}/README.md")),
        "# Here\n"
    );
    assert!(
        describe_restore(&restored, false).contains(&format!("kept the local {QUEST}")),
        "{}",
        describe_restore(&restored, false)
    );
}

#[test]
fn test_replaces_one_quest_and_keeps_the_local_copy_in_the_snapshot() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "From the Mac");
    fixture.mac_quest(OTHER, "A Quest");
    fixture.linux.quest(
        QUEST,
        files!["README.md" => "# Here\n", "notes.md" => "mine\n"],
    );

    let restored = fixture.restore(&[QUEST], true, false).unwrap();

    assert!(restored.added.is_empty(), "{:?}", restored.added);
    assert_eq!(restored.replaced, [QUEST]);
    let readme = fixture.linux_file(&format!("{QUEST}/README.md"));
    assert!(readme.contains("# From the Mac"), "{readme}");
    assert!(
        !fixture.linux.sources.quests.join(OTHER).exists(),
        "{OTHER} was restored though only {QUEST} was asked for"
    );
    assert_eq!(
        fs::read_to_string(fixture.snapshot.join("quests").join(QUEST).join("notes.md")).unwrap(),
        "mine\n"
    );
}

#[test]
fn test_refuses_a_quest_the_backup_does_not_hold() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");

    let error = fixture.restore(&[OTHER], false, false).unwrap_err();

    assert!(
        matches!(&error, Error::Refused(why) if why.contains(&format!("holds no {OTHER}"))),
        "{error}"
    );
}

#[test]
fn test_refuses_a_backup_whose_file_would_leave_its_quest_or_make_a_checkout() {
    for within in [
        "../../../.profile",
        "attachments/../../QEST-20261027-FOLDER/README.md",
        "./README.md",
        "attachments//notes.md",
        "attachments/.git/config",
        // The Mac's disk reads this as .git.
        "attachments/.GIT/config",
    ] {
        let path = format!("quests/{QUEST}/{within}");
        let blobs = BTreeMap::from([(path.clone(), "a blob".to_owned())]);

        let refused = quests_in(&blobs).map(|_| ());

        assert!(
            matches!(&refused, Err(Error::Refused(why)) if why.contains(&path)),
            "a restore would write {path}: {refused:?}"
        );
    }
}

#[test]
fn test_a_read_only_file_is_copied_with_its_times() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = crate::scratch::Scratch::new().unwrap();
    let rules = crate::testing::write(&scratch.join("rules.json"), "[]\n");
    let then = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    fs::File::open(&rules)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(then))
        .unwrap();
    fs::set_permissions(&rules, fs::Permissions::from_mode(0o444)).unwrap();
    let copy = scratch.join("copy.json");

    copy_with_times(&rules, &copy).unwrap();

    let copied = fs::metadata(&copy).unwrap();
    assert_eq!(copied.modified().unwrap(), then);
    assert_eq!(copied.permissions().mode() & 0o777, 0o444);
}

#[test]
fn test_a_merge_leaves_the_local_rules_numbers_as_they_were_written() {
    let scratch = crate::scratch::Scratch::new().unwrap();
    let local = crate::testing::write(
        &scratch.join("rules.json"),
        r#"[{"id": "r1", "seen": 123456789012345678901, "weight": 1e+16}]"#,
    );

    let (merged, added) = merged_rules(&local, br#"[{"id": "r2"}]"#).unwrap();

    let merged = String::from_utf8(merged).unwrap();
    assert_eq!(added, ["r2"]);
    assert!(
        merged.contains("\"seen\": 123456789012345678901,"),
        "{merged}"
    );
    assert!(merged.contains("\"weight\": 1e+16\n"), "{merged}");
}

#[test]
fn test_joins_rules_by_id_and_appends_new_facts_after_the_local_ones() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture
        .mac
        .rules(&json!([{"id": "r1", "text": "the Mac's wording"}, {"id": "r2", "text": "two"}]));
    fixture.mac.facts(
        &["shared", "only on the Mac", "also only on the Mac"],
        "quest:QEST-1",
    );
    fixture.linux.rules(&json!([{"id": "r1", "text": "here"}]));
    fixture.linux.facts(&["mine", "shared"], "quest:QEST-1");

    let restored = fixture.restore(&[], false, false).unwrap();

    assert_eq!((restored.rules, restored.facts), (1, 2));
    assert_eq!(
        fixture.linux_rules(),
        json!([{"id": "r1", "text": "here"}, {"id": "r2", "text": "two"}])
    );
    assert_eq!(
        fixture.linux.fact_rows(),
        [
            (1, "quest:QEST-1".to_owned(), "mine".to_owned()),
            (2, "quest:QEST-1".to_owned(), "shared".to_owned()),
            (3, "quest:QEST-1".to_owned(), "only on the Mac".to_owned()),
            (
                4,
                "quest:QEST-1".to_owned(),
                "also only on the Mac".to_owned()
            ),
        ]
    );
    let snapshot_rules: Value =
        serde_json::from_str(&fs::read_to_string(fixture.snapshot.join("rules.json")).unwrap())
            .unwrap();
    assert_eq!(snapshot_rules, json!([{"id": "r1", "text": "here"}]));
    let snapshot_memory = rusqlite::Connection::open(fixture.snapshot.join("memory.db")).unwrap();
    let count: i64 = snapshot_memory
        .query_row("select count(*) from facts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn test_one_quest_brings_only_its_own_facts_and_no_rules() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture.mac_quest(OTHER, "A Quest");
    fixture
        .mac
        .rules(&json!([{"id": "r1", "text": "deleted here, kept on the Mac"}]));
    fixture
        .mac
        .facts(&["about this quest"], &format!("quest:{QUEST}"));
    fixture
        .mac
        .facts(&["about another"], &format!("quest:{OTHER}"));

    let restored = fixture.restore(&[QUEST], false, false).unwrap();

    assert_eq!(restored.added, [QUEST]);
    assert_eq!((restored.rules, restored.facts), (0, 1));
    assert_eq!(fixture.linux_rules(), json!([]));
    assert_eq!(
        fixture.linux.fact_rows(),
        [(1, format!("quest:{QUEST}"), "about this quest".to_owned())]
    );
}

#[test]
fn test_one_quest_into_a_place_with_no_memory_brings_only_its_facts() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture
        .mac
        .facts(&["about this quest"], &format!("quest:{QUEST}"));
    fixture
        .mac
        .facts(&["about another"], &format!("quest:{OTHER}"));
    fs::remove_file(&fixture.linux.sources.memory).unwrap();

    fixture.restore(&[QUEST], false, false).unwrap();

    let rows: Vec<(String, String)> = fixture
        .linux
        .fact_rows()
        .into_iter()
        .map(|(_, scope, text)| (scope, text))
        .collect();
    assert_eq!(
        rows,
        [(format!("quest:{QUEST}"), "about this quest".to_owned())]
    );
}

#[test]
fn test_names_the_rules_a_whole_restore_adds() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture
        .mac
        .rules(&json!([{"id": "r1", "text": "one"}, {"id": "r2", "text": "two"}]));
    fixture.linux.rules(&json!([{"id": "r1", "text": "one"}]));

    let restored = fixture.restore(&[], false, true).unwrap();

    assert_eq!(restored.rule_ids, ["r2"]);
    assert!(
        describe_restore(&restored, true).contains("1 rules (r2)"),
        "{}",
        describe_restore(&restored, true)
    );
}

#[test]
fn test_a_dry_run_changes_nothing() {
    let fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture.mac.facts(&["only on the Mac"], "quest:QEST-1");

    let restored = fixture.restore(&[], false, true).unwrap();

    assert_eq!(restored.added, [QUEST]);
    assert_eq!(restored.facts, 1);
    assert_eq!(restored.snapshot, None);
    assert!(
        names(&fixture.linux.sources.quests).is_empty(),
        "{:?}",
        names(&fixture.linux.sources.quests)
    );
    let rows = fixture.linux.fact_rows();
    assert!(rows.is_empty(), "{rows:?}");
    assert!(!fixture.snapshot.exists(), "a dry run took a snapshot");
    assert!(
        describe_restore(&restored, true).contains("would restore 1 new quests"),
        "{}",
        describe_restore(&restored, true)
    );
}

#[test]
fn test_fills_a_place_with_no_stores_yet() {
    let mut fixture = Fixture::new();
    fixture.mac_quest(QUEST, "A Quest");
    fixture.mac.rules(&json!([{"id": "r1", "text": "one"}]));
    fixture.mac.facts(&["first", "second"], "quest:QEST-1");
    fixture.linux_root = fixture.scene.root().join("scratch");
    fixture.linux = Home::new(&fixture.linux_root, linux_places(&fixture.linux_root));

    let restored = fixture.restore(&[], false, false).unwrap();

    assert_eq!(restored.added, [QUEST]);
    assert_eq!((restored.rules, restored.facts), (1, 2));
    assert_eq!(fixture.linux_rules(), json!([{"id": "r1", "text": "one"}]));
    assert_eq!(
        fixture.linux.fact_rows(),
        [
            (1, "quest:QEST-1".to_owned(), "first".to_owned()),
            (2, "quest:QEST-1".to_owned(), "second".to_owned()),
        ]
    );
    assert!(
        names(&fixture.snapshot).is_empty(),
        "{:?}",
        names(&fixture.snapshot)
    );
}

#[test]
fn a_chain_the_python_version_sealed_restores() {
    // Sealed by the Python quest backup to age's tagtest recipient, two
    // bundles, the second in pieces, so it opens with no secret kept
    // here: tests/python-chain.md says how it was made.
    let fixture = Fixture::new();
    let tools = &fixture.scene.tools;
    let remote = Repository::new(&fixture.remote, tools);
    remote
        .command(["fetch", "--quiet"])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/python-chain.bundle"
        ))
        .arg("+refs/heads/age/mac:refs/heads/age/mac")
        .output()
        .unwrap();
    let backup = crate::chain::open_chain(
        tools,
        &fixture.remote.to_string_lossy(),
        "age/mac",
        &[],
        &fixture.scene.root().join("chain.git"),
        &crate::chain::Plugins::quiet(&["tagtest"]),
    )
    .unwrap();
    fixture.linux.rules(&json!([{"id": "r1", "text": "here"}]));
    fixture.linux.facts(&["mine"], "quest:QEST-1");

    let restored = restore(
        &backup,
        &fixture.linux.sources,
        &fixture.snapshot,
        &Asked::default(),
    )
    .unwrap();

    assert_eq!(restored.added, [QUEST]);
    let root = fixture.linux_root.display();
    let readme = fixture.linux_file(&format!("{QUEST}/README.md"));
    assert!(
        readme.contains(&format!("value: {root}/src/core.nix")),
        "{readme}"
    );
    assert!(readme.contains("# Changed on the Mac"), "{readme}");
    assert_eq!(
        fixture.linux_rules(),
        json!([{"id": "r1", "text": "here"}, {"id": "r2", "text": "it's \"two\", café"}])
    );
    assert_eq!(
        fixture.linux.fact_rows(),
        [
            (1, "quest:QEST-1".to_owned(), "mine".to_owned()),
            (2, "quest:QEST-1".to_owned(), "it's \"quoted\"".to_owned()),
            (
                3,
                "global".to_owned(),
                "line one\nline two, café ✓".to_owned()
            ),
        ]
    );
}
