//! What a quest no session here works on opened in its workspace, dated by
//! the opens the guard heard rather than by its writes alone.

use crate::discover::{dir, file};
use crate::quest_temp::aged_all;
use crate::survey::{DAY, config, now, real, surveyed, written_ago};
use disk_guard::replaced::Uses;
use disk_guard::sizes::Sizes;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const HOUR: f64 = 3_600.0;

#[test]
fn what_a_quest_at_work_opens_in_its_tmp_stays_though_long_unwritten() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, quest) = quest_at_work(&home, "QEST-20200101-HEARDB");
    let heard = quest.join("tmp/splice.sh");
    let unheard = quest.join("tmp/old.sh");
    for script in [&heard, &unheard] {
        file(script, "x");
        written_ago(script, 8.0 * DAY);
    }
    assert_eq!(
        offered(&config, &heard),
        [unheard],
        "the script heard run an hour ago was offered"
    );
}

// On 2 December a lab's scripts beside a quest's tmp/, run by every upload
// from a session on another machine but never written, went as two days
// unwritten with the disk nearly full: no session here worked on the
// quest, so all it left beside tmp/ went by its writes.
#[test]
fn what_is_opened_beside_a_quests_tmp_stays_though_long_unwritten() {
    let home = tempfile::tempdir().unwrap();
    let home = real(home.path());
    let (config, quest) = quest_at_work(&home, "QEST-20200101-HEARDC");
    let relay = quest.join("relay");
    file(&relay.join("on.sh"), "x");
    aged_all(&relay, 8.0 * DAY);
    let unheard = quest.join("old.sh");
    file(&unheard, "x");
    written_ago(&unheard, 8.0 * DAY);
    assert_eq!(
        offered(&config, &relay),
        [unheard],
        "the lab heard run an hour ago beside tmp/ was offered"
    );
}

/// A quest at work that no session here works on, its config and its
/// workspace, holding an empty `tmp/`.
fn quest_at_work(home: &Path, id: &str) -> (disk_guard::config::Config, PathBuf) {
    let quests = dir(&home.join("quests"));
    file(
        &quests.join(format!("{id}/README.md")),
        &format!("---\nid: {id}\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n"),
    );
    let workspaces = dir(&home.join("workspaces"));
    let quest = dir(&workspaces.join(id));
    dir(&quest.join("tmp"));
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}" }}"#,
        workspaces.display(),
        quests.display()
    ));
    (config, quest)
}

/// What a survey now offers, with `heard` opened an hour ago.
fn offered(config: &disk_guard::config::Config, heard: &Path) -> Vec<PathBuf> {
    let at = now();
    let mut uses = Uses::default();
    uses.opened_scratch(heard, at - HOUR);
    let ran = BTreeMap::new();
    let found = surveyed(config, &[], &|_| false, &ran, &uses, (at, Sizes::default())).0;
    found
        .into_iter()
        .map(|offer| offer.candidate.path)
        .collect()
}
