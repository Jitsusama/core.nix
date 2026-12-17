//! Which machines another stopped an armed node keeps to start, in
//! cases: which of those that left its records it keeps and which
//! it doesn't, when one is kept no longer, how long it waits before
//! one may be asked, in what order, which its taints file holds
//! back, and that its file outlasts the node.

use std::fs;
use std::time::Duration;

use jiff::Timestamp;
use tokio::time::Instant;

use super::acts::{line, may, osprey, skiff_beside_osprey};
use super::empties::looks;
use super::starts::{marked, names};
use crate::balance::Act;
use crate::declared::{Declared, Effect, Taint};
use crate::facts;
use crate::node::demand::{Tainted, UNREAD};
use crate::node::stops_starts::acts::ASKED_AGAIN_AFTER;
use crate::node::stops_starts::left::{LEFT, Leaving, Left, before};
use crate::node::stops_starts::starts::{By, Starting, due_start};
use crate::placement::CORDONED;
use crate::store::Store as _;

/// Osprey as it last said itself, saying `maker` made it.
fn made_by(maker: Option<&str>) -> facts::Machine {
    let mut said = osprey(Some(0), 0, 10);
    said.made_by = maker.map(str::to_owned);
    said
}

/// What a look by skiff's node, armed for osprey, finds once the
/// record `last` is among its records and then no more.
fn gone_after(last: facts::Machine) -> (Leaving, Vec<Left>) {
    let (armed, now) = (may(&["osprey"]), Instant::now());
    let mut leaving = Leaving::default();
    let held = leaving.sorts("skiff", &armed, &[last], now);
    assert_eq!(
        held,
        Vec::new(),
        "a machine among the records changes nothing"
    );
    let found = leaving.sorts("skiff", &armed, &[], now);
    (leaving, found)
}

// A machine root armed the node for that is among its records no
// more is kept to start only where its last record said this node
// made it and didn't say never to all work: one another made, one
// that said nobody made it and one a hand set aside are each kept
// by nothing, the log told why. A machine it never held a record of
// is kept by nothing and said nothing of.
#[test]
fn a_machine_gone_from_the_records_is_kept_where_its_last_record_said_this_node_made_it() {
    let osprey = || "osprey".to_owned();
    let aside = marked(made_by(Some("skiff")), CORDONED, Effect::Never);
    let prefers = marked(made_by(Some("skiff")), CORDONED, Effect::PreferNot);
    for (what, last, found, kept) in [
        (
            "made here",
            made_by(Some("skiff")),
            Left::Kept(osprey()),
            true,
        ),
        ("only preferring not", prefers, Left::Kept(osprey()), true),
        (
            "made by another",
            made_by(Some("kestrel")),
            Left::NotMade(osprey()),
            false,
        ),
        (
            "made by nobody it says",
            made_by(None),
            Left::NotMade(osprey()),
            false,
        ),
        ("set aside outright", aside, Left::Aside(osprey()), false),
    ] {
        let (leaving, said) = gone_after(last);
        assert_eq!(said, [found], "one {what}");
        assert_eq!(leaving.kept().len(), usize::from(kept), "one {what}");
    }
    let mut leaving = Leaving::default();
    let found = leaving.sorts("skiff", &may(&["osprey"]), &[], Instant::now());
    assert_eq!(found, Vec::new(), "one it never held a record of");
    assert_eq!(leaving.kept(), names(&[]), "which it keeps by nothing");
}

// A machine kept is kept no longer once it is among the records
// again, whoever started it, or once root's file names it no more;
// and the node's own machine is never kept.
#[test]
fn a_machine_kept_is_let_go_once_it_is_back_or_root_names_it_no_more() {
    let (armed, now) = (may(&["osprey"]), Instant::now());
    let (mut leaving, _) = gone_after(made_by(Some("skiff")));
    assert_eq!(
        leaving.sorts("skiff", &armed, &[], now),
        Vec::new(),
        "gone still, nothing changes"
    );
    let back = leaving.sorts("skiff", &armed, &[made_by(Some("skiff"))], now);
    assert_eq!(back, [Left::Back("osprey".to_owned())], "among them again");
    assert_eq!(leaving.kept(), names(&[]), "so it is kept no longer");

    let (mut leaving, _) = gone_after(made_by(Some("skiff")));
    let unarmed = leaving.sorts("skiff", &may(&["kestrel"]), &[], now);
    assert_eq!(
        unarmed,
        [Left::Unarmed("osprey".to_owned())],
        "named no more"
    );
    assert_eq!(leaving.kept(), names(&[]), "so it is kept no longer");

    let mut own = Leaving::holding(names(&["skiff"]));
    let found = own.sorts("skiff", &may(&["skiff"]), &[], now);
    assert_eq!(
        found,
        [Left::Unarmed("skiff".to_owned())],
        "its own machine"
    );
}

// A machine kept may be asked started twenty minutes after this
// node first found it gone and no sooner, and after every machine
// the node stopped itself or a record proves stopped: of those a
// look may ask, the one to ask first last, it comes first. A node
// begun again holds the names its file kept and waits the twenty
// minutes anew.
#[test]
fn a_machine_kept_is_asked_twenty_minutes_after_it_was_found_gone_and_after_the_nodes_own() {
    let (armed, began) = (may(&["osprey", "kestrel"]), Instant::now());
    let mut leaving = Leaving::default();
    let last = made_by(Some("skiff"));
    leaving.sorts("skiff", &armed, std::slice::from_ref(&last), began);
    leaving.sorts("skiff", &armed, &[], began);
    let short = began + ASKED_AGAIN_AFTER.saturating_sub(Duration::from_secs(1));
    assert_eq!(
        leaving.due(short),
        names(&[]),
        "a second short of twenty minutes"
    );
    let on = began + ASKED_AGAIN_AFTER;
    assert_eq!(leaving.due(on), names(&["osprey"]), "twenty minutes on");

    let nothing = Tainted::new();
    let own = names(&["kestrel"]);
    let all = before(leaving.due(on), (&[], &nothing), own.clone());
    assert_eq!(
        all,
        names(&["osprey", "kestrel"]),
        "the one gone comes first"
    );
    let starts = line(true, Act::Start, None);
    let asked = |all: &[String]| due_start(&starts, &armed, all, &[], |_| true);
    assert_eq!(
        asked(&all).as_deref(),
        Some("kestrel"),
        "so its own is asked first"
    );
    assert_eq!(
        asked(&before(leaving.due(on), (&[], &nothing), Vec::new())).as_deref(),
        Some("osprey"),
        "and the one gone where it has none of its own"
    );
    assert_eq!(
        before(names(&["kestrel"]), (&[], &nothing), own.clone()),
        own,
        "one among the rest already is there once"
    );
    assert_eq!(
        By::of("kestrel", &own, &[]),
        By::Look,
        "one it stopped itself"
    );
    assert_eq!(
        By::of("osprey", &own, &[last]),
        By::Provider,
        "one a record holds"
    );
    assert_eq!(By::of("osprey", &own, &[]), By::Left, "one no record holds");

    let mut again = Leaving::holding(leaving.kept().to_vec());
    assert_eq!(
        again.due(on),
        names(&[]),
        "a node begun again has found none gone"
    );
    again.sorts("skiff", &armed, &[], on);
    assert_eq!(
        again.due(on),
        names(&[]),
        "and waits from its own first look"
    );
    assert_eq!(
        again.due(on + ASKED_AGAIN_AFTER),
        names(&["osprey"]),
        "twenty minutes on"
    );
}

// None of those gone is asked that the node's taints file names
// never by the cordon's key, where a line that only prefers not
// holds none back, and none is while that file was never read.
#[test]
fn a_machine_kept_is_not_asked_while_the_taints_file_sets_it_aside_or_was_never_read() {
    let gone = || names(&["osprey"]);
    let by_file = |key: &str, effect| {
        let taint = Taint {
            key: key.to_owned(),
            effect,
            why: "a line of the taints file".to_owned(),
        };
        Tainted::from([("osprey".to_owned(), vec![taint])])
    };
    for (what, tainted, asked) in [
        (
            "never by the cordon's key",
            by_file(CORDONED, Effect::Never),
            false,
        ),
        ("preferring not", by_file(CORDONED, Effect::PreferNot), true),
        (
            "never by another key",
            by_file("world", Effect::Never),
            true,
        ),
    ] {
        let all = before(gone(), (&[], &tainted), Vec::new());
        assert_eq!(all == gone(), asked, "a line {what}");
    }
    let unread = marked(osprey(Some(0), 0, 10), UNREAD, Effect::Never);
    let all = before(gone(), (&[unread], &Tainted::new()), names(&["kestrel"]));
    assert_eq!(
        all,
        names(&["kestrel"]),
        "a file never read adds none of those gone"
    );
}

// At an armed look the node reads its file once and lays it anew as
// the names change: a machine that leaves its records is a line of
// the file, which a node begun again reads, and one among the
// records again is taken out of it.
#[tokio::test]
async fn the_machines_kept_are_a_file_of_the_looks_folder_that_outlasts_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = looks(dir.path());
    // Only a machine that declares something reads as one that left.
    let mut said = made_by(Some("skiff"));
    said.declared = Some(Declared::default());
    let skiff = skiff_beside_osprey(dir.path(), &said, "exit 0");
    let armed = may(&["osprey"]);
    let mut starting = Starting::default();
    skiff
        .keeps_left(&armed, &mut starting.leaving, &folder)
        .await;
    assert!(!folder.join(LEFT).exists(), "none gone, no file is laid");

    skiff.store.mark_left("osprey", Timestamp::now());
    skiff
        .keeps_left(&armed, &mut starting.leaving, &folder)
        .await;
    let kept = || fs::read_to_string(folder.join(LEFT)).ok();
    assert_eq!(kept().as_deref(), Some("osprey\n"), "a name a line");

    let mut again = Starting::default();
    skiff.keeps_left(&armed, &mut again.leaving, &folder).await;
    assert_eq!(
        again.leaving.kept(),
        names(&["osprey"]),
        "a node begun again reads it"
    );

    skiff.store.forget_left("osprey");
    skiff.keeps_left(&armed, &mut again.leaving, &folder).await;
    assert_eq!(
        kept().as_deref(),
        Some(""),
        "among the records again, taken out"
    );
}
