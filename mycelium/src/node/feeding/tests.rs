//! The tests of what a feeding pass reads and says by itself: which
//! sources a table has fed from, what a node says of its desks as it
//! starts, which source defers to which, which items are read, and
//! the draft a fed item is said by.

use super::*;

#[test]
fn only_a_source_the_table_says_is_fed_from() {
    assert_eq!(
        feeding_sources(|_| true),
        [
            Source::Github,
            Source::Reviews,
            Source::Slack,
            Source::Calls
        ]
    );
    assert_eq!(
        feeding_sources(|source| source != Source::Github),
        [Source::Reviews, Source::Slack, Source::Calls],
        "a table leaving GitHub out still fed from it"
    );
    assert!(
        feeding_sources(|source| !matches!(
            source,
            Source::Github | Source::Reviews | Source::Slack | Source::Calls
        ))
        .is_empty(),
        "a table leaving all four out feeds"
    );
    assert!(
        feeding_sources(|_| false).is_empty(),
        "a silent table feeds nothing"
    );
}

#[test]
fn a_node_says_the_desks_its_table_names_and_whether_any_is_fed() {
    for (folder, asks) in [(true, true), (true, false), (false, true), (false, false)] {
        assert_eq!(
            desks_said(0, folder, asks, 0),
            None,
            "a table naming no desk had a line said of its desks"
        );
    }
    assert_eq!(
        desks_said(1, true, true, 1).as_deref(),
        Some("desks the person's table names: 1, fed from what this node's receptors say"),
        "a desk that can be fed isn't said so as the node starts"
    );
    assert_eq!(
        desks_said(2, true, false, 0).as_deref(),
        Some(
            "desks the person's table names: 2, and none is fed, since the table says no \
             source a desk is fed from"
        ),
        "desks a table can't feed aren't said unfed, with why"
    );
    assert_eq!(
        desks_said(2, true, true, 0).as_deref(),
        Some(
            "desks the person's table names: 2, and none is fed, since no source the table \
             says can say an author a desk names"
        ),
        "desks whose authors no source the table says can say aren't said unfed, with why"
    );
    assert_eq!(
        desks_said(3, true, true, 2).as_deref(),
        Some(
            "desks the person's table names: 3, 2 of them fed from what this node's \
             receptors say, the rest naming no author a source the table says can say"
        ),
        "desks only some of which can be fed aren't said so, with how many"
    );
    for asks in [true, false] {
        assert_eq!(
            desks_said(3, false, asks, 3).as_deref(),
            Some(
                "desks the person's table names: 3, and none is fed, since this node has no \
                 receptors' folder"
            ),
            "desks of a node with no receptors' folder aren't said unfed, with why"
        );
    }
}

#[test]
fn a_later_source_defers_and_neither_host_of_changes_to_the_other() {
    use Source::{Calls, Github, Mail, Reviews, Slack};
    assert!(
        !fed_before(Github, Reviews) && !fed_before(Reviews, Github),
        "of GitHub's and the reviews receptor's, one defers to the other"
    );
    for asks in [Github, Reviews] {
        for later in [Slack, Calls] {
            assert!(fed_before(asks, later), "{later:?} defers to {asks:?}");
            assert!(!fed_before(later, asks), "{asks:?} defers to {later:?}");
        }
        assert!(!fed_before(asks, asks), "{asks:?} defers to itself");
    }
    assert!(fed_before(Slack, Calls) && !fed_before(Calls, Slack));
    assert!(
        !fed_before(Mail, Slack) && !fed_before(Github, Mail),
        "a source that is never fed from is fed before another, or after"
    );
}

#[tokio::test]
async fn only_a_running_receptors_sound_items_are_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("receptors");
    let now = Timestamp::now();
    let asked = [(
        feed::Named::Change("jsama/tern".to_owned(), 12),
        feed::Reason::ReviewAsked,
    )];
    feed::write(&folder, Source::Github, "work", &asked, now).expect("kept");
    let read = || read_items(folder.clone(), vec![Source::Github], "work".to_owned(), now);
    assert!(
        read().await.is_empty(),
        "a receptor with no record feeds nothing"
    );

    reading(&folder, Source::Github, "work");
    let items = read().await;
    assert_eq!(
        items
            .iter()
            .map(|(_, items)| items.len())
            .collect::<Vec<_>>(),
        [1],
        "a running receptor's item is read"
    );

    // The same record, its process since ended, reads off.
    let mut ended = std::process::Command::new("true")
        .spawn()
        .expect("a process runs");
    ended.wait().expect("it ended");
    let record = receptor::file(&folder, Source::Github);
    let mut gone: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&record).expect("kept")).expect("json");
    gone["pid"] = ended.id().into();
    std::fs::write(&record, gone.to_string()).expect("planted");
    assert!(
        read().await.is_empty(),
        "a receptor that reads off still fed what it last named"
    );
    reading(&folder, Source::Github, "work");

    std::fs::write(feed::file(&folder, Source::Github), b"{ not whole").expect("planted");
    assert!(
        read().await.is_empty(),
        "an unsound file is left out, not read as none"
    );
    std::fs::remove_file(feed::file(&folder, Source::Github)).expect("gone");
    assert_eq!(
        read().await,
        [(Source::Github, Vec::new())],
        "a file gone holds none"
    );
}

#[test]
fn a_fed_item_goes_to_its_one_cell_from_the_receptor_alone() {
    let item = Item::new(
        feed::Named::Change("jsama/tern".to_owned(), 12),
        feed::Reason::ReviewAsked,
        "2026-11-18T08:00:00Z".parse().expect("a time"),
    );
    let draft = fed_draft(Source::Github, "kestrel", "7M6JKG", &item).expect("a draft");
    assert_eq!(draft.from, "github@kestrel");
    assert_eq!(
        draft
            .groups
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        vec!["peer.7m6jkg".to_owned()],
        "to that one cell alone"
    );
    assert_eq!(draft.intent, Some(Intent::Fyi));
    assert_eq!(draft.text, item.words(Source::Github));
    for address in ["7M6JKG/elsewhere", "7M6JKG.x", "", "7M6 JKG"] {
        assert!(
            fed_draft(Source::Github, "kestrel", address, &item).is_none(),
            "{address:?} is no one cell, so is fed nothing"
        );
    }
}
