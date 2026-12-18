//! What the index of quests says of a store: which folders are quests
//! and which files documents, what a record says and never says, what
//! a look is held to, and when the store is looked at.

use std::fs;
use std::os::unix::fs::symlink;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use self::store::{
    KESTRL, PATIENCE, README, changed, held, holds, indexed, looked, names, parsed, write,
};
use super::{
    Hyphae, Indexed, LOOKED_EVERY, MOST, MOST_DOCUMENTS, Most, README_READ, Read, folder_in, index,
    read_readme, stamp_in,
};

mod bounds;
pub(in crate::node) mod faults;
mod headings;
mod looks;
mod quiet;
mod renamed;
mod store;
mod turns;

const PLAN: &str = "---\nid: PLAN-20261116-HOVERS\nkind: plan\nstage: build\n---\n# Hover Over the Field\n\n- [x] lift\n- [ ] the plan's own words\n";

#[test]
fn a_quest_the_store_holds_is_one_record_of_its_readme_and_its_documents_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    write(store, &format!("{KESTRL}/JOURNEY.md"), "- it lifted\n");
    write(
        store,
        &format!("{KESTRL}/plans/PLAN-20261116-HOVERS.md"),
        PLAN,
    );
    write(store, &format!("{KESTRL}/attachments/chart.md"), "a chart");
    write(store, &format!("{KESTRL}/.writing"), "rower");
    let records = indexed(store);
    assert_eq!(records.len(), 1, "one record a quest: {records:?}");
    let record = &records[&format!("hypha:{KESTRL}")];
    assert_eq!(
        (
            &record["id"],
            &record["title"],
            &record["status"],
            &record["priority"],
            &record["parent"],
            &record["kind"],
        ),
        (
            &json!(KESTRL),
            &json!("Teach Kestrel to Hover"),
            &json!("active"),
            &json!("driving"),
            &json!("QEST-20261101-OSPREY"),
            &json!("hypha"),
        ),
        "what its README says of it: {record}"
    );
    assert_eq!(
        record["documents"],
        json!([
            {"name": "JOURNEY.md", "size": 12},
            {"name": "README.md", "size": README.len()},
            {"name": "plans/PLAN-20261116-HOVERS.md", "size": PLAN.len()},
        ]),
        "each document by name and size, and nothing that is no document"
    );
    let said = record.to_string();
    for body in [
        "learns to hover",
        "it lifted",
        "the plan's own words",
        "rower",
    ] {
        assert!(
            !said.contains(body),
            "no body is said, as {body:?} is: {said}"
        );
    }
}

#[test]
fn a_hypha_is_heard_when_the_newest_of_its_documents_changed_and_never_after_now() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    let plan = format!("{KESTRL}/plans/PLAN-20261116-HOVERS.md");
    write(store, &format!("{KESTRL}/README.md"), README);
    write(store, &plan, PLAN);
    changed(store, &format!("{KESTRL}/README.md"), 1_000);
    changed(store, &plan, 2_000);
    assert_eq!(
        indexed(store)[&format!("hypha:{KESTRL}")]["heard"],
        json!(2_000_000),
        "the newest of its documents, in milliseconds"
    );
    // A time yet to come is the store's writer's word, not when it
    // was: it isn't counted until the clock reaches it, so the record
    // stands still from look to look and no watcher is told each one.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a time");
    changed(store, &plan, now.as_secs() + 10 * 365 * 24 * 3600);
    let ahead = indexed(store);
    assert_eq!(
        ahead[&format!("hypha:{KESTRL}")]["heard"],
        json!(1_000_000),
        "the newest that has come"
    );
    assert_eq!(indexed(store), ahead, "and the next look says the same");
    // One written just now is dated no later than the clock a look
    // reads once it has measured it, and where every one is dated
    // ahead the record is heard at nought.
    write(store, "QEST-FRESH/README.md", README);
    changed(
        store,
        &format!("{KESTRL}/README.md"),
        now.as_secs() + 10 * 365 * 24 * 3600,
    );
    let records = indexed(store);
    let fresh = records["hypha:QEST-FRESH"]["heard"].as_u64();
    assert!(
        fresh.is_some_and(|heard| u128::from(heard) >= now.as_millis() - 1_000),
        "heard as it was written: {fresh:?}"
    );
    assert_eq!(records[&format!("hypha:{KESTRL}")]["heard"], json!(0));
}

#[test]
fn only_a_folder_plainly_named_whose_readme_is_a_file_is_a_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    write(&store, &format!("{KESTRL}/README.md"), README);
    // A folder with no README, a file, a name that is no plain one,
    // a README that is a link, and a link to a quest's folder.
    fs::create_dir_all(store.join("QEST-20261116-EMPTY1")).expect("a folder");
    write(&store, "QEST-20261116-AFILE1", "no folder");
    write(&store, "not a quest/README.md", README);
    write(&store, ".hidden/README.md", README);
    fs::create_dir_all(store.join("QEST-20261116-LINKED")).expect("a folder");
    symlink(
        store.join(KESTRL).join("README.md"),
        store.join("QEST-20261116-LINKED").join("README.md"),
    )
    .expect("a link");
    symlink(store.join(KESTRL), store.join("QEST-20261116-ALINK1")).expect("a link");
    // A README that is a folder, and one that is a pipe nobody writes,
    // which a look that opened it to read would wait on for good.
    let foldered = store.join("QEST-20261116-FOLDER");
    fs::create_dir_all(foldered.join("README.md")).expect("a folder");
    let piped = store.join("QEST-20261116-APIPE1");
    fs::create_dir_all(&piped).expect("a folder");
    let made = std::process::Command::new("mkfifo")
        .arg(piped.join("README.md"))
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "mkfifo made no pipe: {made}");
    let keys: Vec<String> = indexed(&store).into_keys().collect();
    assert_eq!(keys, [format!("hypha:{KESTRL}")]);
    for folder in [&foldered, &piped] {
        let opened = fs::File::open(folder).expect("the quest's folder");
        assert_eq!(
            read_readme(&opened),
            Ok(None),
            "read as no README, and waited on by nobody: {}",
            folder.display()
        );
    }
    assert!(
        indexed(&dir.path().join("nowhere")).is_empty(),
        "a store that isn't there holds none"
    );
}

#[test]
fn nothing_is_looked_at_or_opened_through_a_link_whatever_was_checked_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    write(store, "elsewhere/README.md", "# Another's\n");
    symlink(store.join("elsewhere"), store.join("QEST-20261116-ALINK1")).expect("a link");
    symlink(
        store.join("elsewhere").join("README.md"),
        store.join("elsewhere").join("LINKED.md"),
    )
    .expect("a link");
    let root = fs::File::open(store).expect("the store opens");
    // Each is asked of the folder that holds it, with no check before,
    // as it would be were the name swapped for a link since one.
    assert!(
        folder_in(&root, "QEST-20261116-ALINK1")
            .expect("looked at")
            .is_none(),
        "a folder that is a link is none"
    );
    let elsewhere = folder_in(&root, "elsewhere")
        .expect("looked at")
        .expect("a folder");
    assert_eq!(
        stamp_in(&elsewhere, "LINKED.md"),
        Ok(None),
        "a file that is a link is none"
    );
    fs::remove_file(store.join("elsewhere").join("README.md")).expect("removed");
    symlink(
        store.join(KESTRL).join("README.md"),
        store.join("elsewhere").join("README.md"),
    )
    .expect("a link");
    assert_eq!(
        read_readme(&elsewhere),
        Ok(None),
        "a README that is a link is never opened"
    );
    let quest = folder_in(&root, KESTRL)
        .expect("looked at")
        .expect("a folder");
    assert_eq!(
        read_readme(&quest)
            .expect("read")
            .and_then(|said| said.title),
        Some("Teach Kestrel to Hover".to_owned())
    );
}

#[test]
fn a_document_is_a_plainly_named_file_in_a_documents_folder_never_a_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    write(
        store,
        &format!("{KESTRL}/research/RSCH-20261116-WINDS1.md"),
        "winds",
    );
    write(
        store,
        &format!("{KESTRL}/briefs/BRIF-20261116-FIELD1.md"),
        "field",
    );
    write(
        store,
        &format!("{KESTRL}/reports/REPT-20261116-FLOWN1.md"),
        "flown",
    );
    write(store, &format!("{KESTRL}/plans/notes.txt"), "no document");
    write(store, &format!("{KESTRL}/plans/a plan.md"), "no plain name");
    write(
        store,
        &format!("{KESTRL}/plans/deeper/PLAN-20261116-NESTED.md"),
        "nested",
    );
    fs::create_dir_all(store.join(KESTRL).join("plans/PLAN-20261116-FOLDER.md"))
        .expect("a folder named as a document");
    write(
        store,
        &format!("{KESTRL}/memory/MEMO-20261116-KEPT01.md"),
        "memory",
    );
    write(store, &format!("{KESTRL}/sessions/rower.md"), "a session");
    write(store, "elsewhere/secret.md", "another's");
    symlink(
        store.join("elsewhere").join("secret.md"),
        store
            .join(KESTRL)
            .join("plans")
            .join("PLAN-20261116-LINKED.md"),
    )
    .expect("a link");
    fs::remove_dir_all(store.join(KESTRL).join("briefs")).expect("removed");
    symlink(store.join("elsewhere"), store.join(KESTRL).join("briefs")).expect("a link");
    let records = indexed(store);
    assert_eq!(
        names(&records[&format!("hypha:{KESTRL}")]),
        [
            "README.md",
            "reports/REPT-20261116-FLOWN1.md",
            "research/RSCH-20261116-WINDS1.md",
        ]
    );
}

#[test]
fn a_title_is_one_line_cut_and_a_word_that_isnt_plain_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    let long = "wing ".repeat(40);
    write(
        store,
        "QEST-20261116-LONG01/README.md",
        &format!(
            "---\nstatus: \"not one word\"\npriority: ~\nparent: ../QEST-20261101-OSPREY\n---\n\n# \u{1b}[31m{long}\n"
        ),
    );
    // Its hundred and twentieth character is a space, which a cut
    // would leave last.
    write(
        store,
        "QEST-20261116-SPACE1/README.md",
        &format!("# {} tail\n", "a".repeat(119)),
    );
    write(
        store,
        "QEST-20261116-BARE01/README.md",
        "# No Front Matter\n",
    );
    write(
        store,
        "QEST-20261116-NONE01/README.md",
        "---\nstatus: active\n---\nNo heading.\n",
    );
    let records = indexed(store);
    let long = &records["hypha:QEST-20261116-LONG01"];
    assert_eq!(
        long["title"],
        json!(format!("[31m{}w", "wing ".repeat(23))),
        "on one line, with nothing steering a terminal, cut to 120"
    );
    assert_eq!(
        (&long["status"], &long["priority"], &long["parent"]),
        (&Value::Null, &Value::Null, &Value::Null),
        "a word that isn't plain, or left null, says nothing: {long}"
    );
    assert_eq!(
        records["hypha:QEST-20261116-SPACE1"]["title"],
        json!("a".repeat(119)),
        "a cut ends in no blank"
    );
    assert_eq!(
        records["hypha:QEST-20261116-BARE01"]["title"],
        "No Front Matter"
    );
    let none = &records["hypha:QEST-20261116-NONE01"];
    assert_eq!(
        (&none["title"], &none["status"]),
        (&Value::Null, &json!("active"))
    );
}

#[test]
fn a_title_is_a_heading_never_a_line_of_a_fence_or_of_the_front_matter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(
        store,
        "QEST-20261116-FENCED/README.md",
        "---\nstatus: active\n---\n## Summary\n\n```sh\n# export the key, then run the sync\n```\n\n~~~\n# another comment\n~~~\n\n    # indented as code\n",
    );
    write(
        store,
        "QEST-20261116-AFTER1/README.md",
        "```sh\n# not this\n```\n   # This One\n",
    );
    // A mark of byte order and a blank line come before its front
    // matter, whose comment is no heading.
    write(
        store,
        "QEST-20261116-MARKED/README.md",
        "\u{feff}\n---\n# a comment on what follows\nstatus: paused\n---\n# Marked\n",
    );
    let records = indexed(store);
    assert_eq!(
        records["hypha:QEST-20261116-FENCED"]["title"],
        Value::Null,
        "a comment in a fence is the README's body"
    );
    assert_eq!(records["hypha:QEST-20261116-AFTER1"]["title"], "This One");
    let marked = &records["hypha:QEST-20261116-MARKED"];
    assert_eq!(
        (&marked["title"], &marked["status"]),
        (&json!("Marked"), &json!("paused")),
        "front matter is front matter after a mark and a blank line"
    );
}

#[test]
fn a_readme_is_read_no_further_than_its_first_mebibyte() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    let far = usize::try_from(README_READ).expect("a length");
    // Front matter that runs past what is read, and its heading after.
    let filler = "note: wing\n".repeat(far / 11 + 1);
    write(
        store,
        "QEST-20261116-LONG01/README.md",
        &format!("---\nstatus: active\n{filler}---\n# Past the End\n"),
    );
    write(
        store,
        "QEST-20261116-LINE01/README.md",
        &format!("{}\n# Past the End\n", "a".repeat(far)),
    );
    let records = indexed(store);
    let long = &records["hypha:QEST-20261116-LONG01"];
    assert_eq!(
        (&long["title"], &long["status"]),
        (&Value::Null, &json!("active")),
        "what is past the first mebibyte is never read"
    );
    assert_eq!(records["hypha:QEST-20261116-LINE01"]["title"], Value::Null);
}

#[test]
fn a_readme_is_read_again_only_once_its_length_or_time_changes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    let readme = format!("{KESTRL}/README.md");
    let status = |found: Indexed| parsed(found)[&format!("hypha:{KESTRL}")]["status"].clone();
    write(store, &readme, README);
    changed(store, &readme, 1_000);
    let mut read = Read::new();
    assert_eq!(status(looked(store, &mut read)), "active");
    // As long as it was and changed when it was, it isn't read again.
    write(store, &readme, &README.replace("active", "paused"));
    changed(store, &readme, 1_000);
    assert_eq!(status(looked(store, &mut read)), "active");
    // Its time alone tells a change that leaves its length as it was.
    changed(store, &readme, 1_001);
    assert_eq!(status(looked(store, &mut read)), "paused");
    write(store, &readme, &README.replace("Hover", "Hover Longer"));
    changed(store, &readme, 1_001);
    assert_eq!(
        parsed(looked(store, &mut read))[&format!("hypha:{KESTRL}")]["title"],
        "Teach Kestrel to Hover Longer",
        "and its length alone one that leaves its time"
    );
    fs::remove_dir_all(store.join(KESTRL)).expect("removed");
    let found = looked(store, &mut read);
    assert!(
        found.records.is_empty() && read.is_empty(),
        "a quest gone is let go"
    );
}

#[test]
fn documents_past_the_most_named_are_counted_not_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, &format!("{KESTRL}/README.md"), README);
    for at in 0..MOST_DOCUMENTS + 2 {
        write(store, &format!("{KESTRL}/plans/PLAN-{at:04}.md"), "a plan");
    }
    let records = indexed(store);
    let record = &records[&format!("hypha:{KESTRL}")];
    let first: Vec<String> = std::iter::once("README.md".to_owned())
        .chain((0..MOST_DOCUMENTS - 1).map(|at| format!("plans/PLAN-{at:04}.md")))
        .collect();
    assert_eq!(
        (names(record), &record["more"]),
        (first.iter().map(String::as_str).collect(), &json!(3)),
        "the first by name, whatever order the folder lists them in, the rest counted"
    );
    fs::remove_dir_all(store.join(KESTRL).join("plans")).expect("removed");
    let few = &indexed(store)[&format!("hypha:{KESTRL}")];
    assert!(few.get("more").is_none(), "none where all are named: {few}");
}

#[test]
fn a_look_walks_and_names_no_more_than_its_mosts_whatever_a_store_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    for id in ["QEST-A", "QEST-B", "QEST-C"] {
        write(store, &format!("{id}/README.md"), "# A Quest\n");
        for at in 0..3 {
            write(store, &format!("{id}/plans/PLAN-{at}.md"), "a plan");
        }
    }
    let within = |most: Most| {
        let found = index(store, &mut Read::new(), &most).expect("the store is read");
        let (past, cut) = (found.past, found.cut);
        (parsed(found), past, cut)
    };
    // A quest whose folders hold more than are walked names its own.
    let (records, ..) = within(Most { walked: 2, ..MOST });
    assert_eq!(
        (
            names(&records["hypha:QEST-A"]),
            &records["hypha:QEST-A"]["more"]
        ),
        (vec!["README.md"], &json!(2)),
        "past the most walked, which are first can't be known"
    );
    // Names run out across the index, the first quests' kept.
    let (records, ..) = within(Most { named: 5, ..MOST });
    assert_eq!(
        (
            names(&records["hypha:QEST-A"]).len(),
            names(&records["hypha:QEST-B"]),
            &records["hypha:QEST-B"]["more"],
            names(&records["hypha:QEST-C"]).len(),
            &records["hypha:QEST-C"]["more"],
        ),
        (4, vec!["README.md"], &json!(3), 0, &json!(4)),
        "five names in all, by the quests' ids"
    );
    // The store's entries past those walked are left, and said.
    let (records, _, cut) = within(Most { seen: 2, ..MOST });
    assert!(
        cut && records.len() == 2,
        "the entries walked, each a quest, and no more: {records:?}"
    );
    let (.., cut) = within(MOST);
    assert!(!cut, "a store within its most is walked whole");
}

#[test]
fn only_quests_count_toward_the_most_held_and_those_past_it_are_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    // Plain names that are no quests, before every quest by id and
    // after, so none counts as held or as past wherever it sorts.
    for name in ["0000", "ZZZ0"] {
        write(store, name, "a file");
    }
    for name in ["0001", "ZZZ1"] {
        fs::create_dir_all(store.join(name)).expect("a folder with no README");
    }
    for name in ["0002", "ZZZ2"] {
        fs::create_dir_all(store.join(name).join("README.md")).expect("a README that is a folder");
    }
    for id in ["QEST-A", "QEST-B", "QEST-C", "QEST-D"] {
        write(store, &format!("{id}/README.md"), "# A Quest\n");
    }
    let found = index(store, &mut Read::new(), &Most { held: 2, ..MOST }).expect("read");
    let past = found.past;
    let keys: Vec<String> = parsed(found).into_keys().collect();
    assert_eq!(
        (keys, past),
        (
            vec!["hypha:QEST-A".to_owned(), "hypha:QEST-B".to_owned()],
            2
        ),
        "the first two quests by id, and two past them"
    );
}

#[test]
fn a_look_reads_no_more_of_readmes_than_its_most_and_the_rest_at_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    let readme = |title: &str| format!("# {title}\n");
    write(store, "QEST-A/README.md", &readme("Alder"));
    write(store, "QEST-B/README.md", &readme("Birch"));
    for quest in ["QEST-A", "QEST-B"] {
        changed(store, &format!("{quest}/README.md"), 1_000);
    }
    let most = Most {
        reads: u64::try_from(readme("Alder").len()).expect("a length"),
        ..MOST
    };
    let mut read = Read::new();
    let titles = |read: &mut Read| -> Vec<Value> {
        parsed(index(store, read, &most).expect("the store is read"))
            .into_values()
            .map(|record| record["title"].clone())
            .collect()
    };
    assert_eq!(
        titles(&mut read),
        [json!("Alder")],
        "one never read waits for the next look"
    );
    assert_eq!(titles(&mut read), [json!("Alder"), json!("Birch")]);
    // Both change, and the look reads one: the other says what it did.
    // One is as long as it was, so its time is set here and not left
    // to how finely the file system tells one write from the next.
    write(store, "QEST-A/README.md", &readme("Ash"));
    write(store, "QEST-B/README.md", &readme("Beech"));
    for quest in ["QEST-A", "QEST-B"] {
        changed(store, &format!("{quest}/README.md"), 2_000);
    }
    assert_eq!(titles(&mut read), [json!("Ash"), json!("Birch")]);
    assert_eq!(titles(&mut read), [json!("Ash"), json!("Beech")]);
}

#[test]
fn the_store_is_looked_at_once_for_those_asking_within_a_second_and_tells_a_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().to_owned();
    write(&store, &format!("{KESTRL}/README.md"), README);
    let hyphae = Hyphae::at(Some(store.clone()));
    let told = hyphae.told();
    assert!(hyphae.records().is_empty(), "nothing is read until asked");
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None, "it looked");
    assert_eq!(hyphae.records().len(), 1);
    assert!(
        told.has_changed().expect("the node stands"),
        "a change is told"
    );
    let mut told = hyphae.told();
    write(&store, "QEST-20261116-OSPREY/README.md", README);
    let wait = hyphae
        .ready(began + Duration::from_millis(900))
        .expect("a look within the second is shared");
    assert!(
        wait >= Duration::from_millis(100) && wait <= LOOKED_EVERY,
        "and says when the next may be, a second after it ended: {wait:?}"
    );
    assert_eq!(hyphae.records().len(), 1);
    assert_eq!(hyphae.ready(began + Duration::from_secs(3)), None);
    assert_eq!(hyphae.records().len(), 2, "and one past it looks again");
    assert!(told.has_changed().expect("the node stands"));
    told.mark_unchanged();
    assert_eq!(hyphae.ready(began + Duration::from_secs(6)), None);
    assert!(
        !told.has_changed().expect("the node stands"),
        "a look that finds nothing moved tells nobody"
    );
    let none = Hyphae::at(None);
    none.ready(began);
    assert!(none.records().is_empty(), "a node with no store holds none");
}

#[test]
fn a_reader_that_finds_a_look_under_way_takes_what_the_look_before_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().to_owned();
    write(&store, &format!("{KESTRL}/README.md"), README);
    // A look held open, and readers that wait on one far longer than
    // this test waits on them.
    let (hyphae, looks) = looks::held(&store, Duration::from_secs(600));
    let hyphae = Arc::new(hyphae);
    let began = Instant::now();
    let (answered, answers) = std::sync::mpsc::channel();
    let reader = || {
        let (hyphae, answered) = (Arc::clone(&hyphae), answered.clone());
        std::thread::spawn(move || {
            hyphae.ready(began);
            // The test may have ended; then nobody hears it.
            let _ = answered.send(held(&hyphae));
        });
    };
    // Before any look has ended, readers asking at once wait on the
    // one look made: the one whose ask began it is waiting by the
    // time the look is under way, and the rest find it so.
    reader();
    looks.under_way();
    for _ in 0..3 {
        reader();
    }
    assert!(
        answers.try_recv().is_err(),
        "nobody is answered while the first look is under way"
    );
    looks.end_walked();
    for _ in 0..4 {
        assert_eq!(
            answers.recv_timeout(PATIENCE).expect("woken as it ends"),
            [KESTRL],
            "each is answered as the look ends, with what it found"
        );
    }
    // Once one has, a reader that finds a look under way, which this
    // stands in for, takes what the one before found and waits on
    // nothing.
    write(&store, "QEST-20261116-OSPREY/README.md", README);
    hyphae.looking().under_way = Some(Instant::now());
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None);
    assert_eq!(held(&hyphae), [KESTRL], "what the look before found");
    hyphae.looking().under_way = None;
    looks.end_walked();
    assert_eq!(hyphae.ready(began + Duration::from_secs(60)), None);
    assert_eq!(held(&hyphae).len(), 2);
}

#[test]
fn a_store_that_cant_be_read_leaves_the_index_as_it_stood_and_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path().join("quests");
    write(&store, &format!("{KESTRL}/README.md"), README);
    let hyphae = Hyphae::at(Some(store.clone()));
    let began = Instant::now();
    let after = |seconds: u64| began + Duration::from_secs(seconds);
    hyphae.ready(began);
    let mut told = hyphae.told();
    told.mark_unchanged();
    // The store is there and is no folder, so nothing says what it holds.
    let aside = dir.path().join("aside");
    fs::rename(&store, &aside).expect("moved aside");
    fs::write(&store, "no folder").expect("a file in its place");
    hyphae.ready(after(2));
    hyphae.ready(after(4));
    assert_eq!(held(&hyphae), [KESTRL], "what it held stands");
    assert!(
        !told.has_changed().expect("the node stands"),
        "and nobody is told a quest went"
    );
    let cant: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("the store of hyphae can't be read"))
        .collect();
    assert_eq!(cant.len(), 1, "said once while it stays so: {cant:?}");
    fs::remove_file(&store).expect("the file goes");
    fs::rename(&aside, &store).expect("moved back");
    write(&store, "QEST-20261116-OSPREY/README.md", README);
    hyphae.ready(after(6));
    assert_eq!(held(&hyphae).len(), 2, "a store read again is indexed");
    // One that is gone holds no quest, which is a word on what it holds.
    fs::remove_dir_all(&store).expect("removed");
    hyphae.ready(after(8));
    assert!(held(&hyphae).is_empty(), "a store gone holds none");
}

#[tokio::test]
async fn a_watch_beginning_is_told_what_the_store_holds_with_no_round_passing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), README);
    let hyphae = Arc::new(Hyphae::at(Some(dir.path().to_owned())));
    let keeping = tokio::spawn(Arc::clone(&hyphae).keep(Duration::from_secs(3600)));
    let mut told = hyphae.told();
    assert!(
        held(&hyphae).is_empty(),
        "its first answer is what was held"
    );
    holds(&hyphae, &mut told, KESTRL).await;
    keeping.abort();
}

#[tokio::test]
async fn a_watch_begun_on_a_look_made_for_another_is_owed_one_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), README);
    let hyphae = Arc::new(Hyphae::at(Some(dir.path().to_owned())));
    // A list looks, and a quest is made within the second after it.
    hyphae.ready(Instant::now());
    write(dir.path(), "QEST-20261116-OSPREY/README.md", README);
    let keeping = tokio::spawn(Arc::clone(&hyphae).keep(Duration::from_secs(3600)));
    let mut told = hyphae.told();
    holds(&hyphae, &mut told, "QEST-20261116-OSPREY").await;
    keeping.abort();
}

#[tokio::test]
async fn the_store_is_looked_at_each_round_while_a_watch_stands_and_never_for_nobody() {
    let round = Duration::from_millis(10);
    let watched_in = tempfile::tempdir().expect("a temporary folder");
    let unasked_in = tempfile::tempdir().expect("a temporary folder");
    write(watched_in.path(), &format!("{KESTRL}/README.md"), README);
    write(unasked_in.path(), &format!("{KESTRL}/README.md"), README);
    let watched = Arc::new(Hyphae::at(Some(watched_in.path().to_owned())));
    let unasked = Arc::new(Hyphae::at(Some(unasked_in.path().to_owned())));
    let keeping = [
        tokio::spawn(Arc::clone(&watched).keep(round)),
        tokio::spawn(Arc::clone(&unasked).keep(round)),
    ];
    let mut told = watched.told();
    holds(&watched, &mut told, KESTRL).await;
    // Nothing asks again, so only a round finds a quest made now; and
    // by then as many rounds have passed for the one nobody asked.
    write(watched_in.path(), "QEST-20261116-OSPREY/README.md", README);
    holds(&watched, &mut told, "QEST-20261116-OSPREY").await;
    let never = unasked.looking().at.is_none();
    assert!(
        never && unasked.records().is_empty(),
        "a node nobody asks reads no quest"
    );
    for kept in keeping {
        kept.abort();
    }
}
