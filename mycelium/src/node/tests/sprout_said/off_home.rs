//! A sprout nothing names a machine for, asked on one of the person's
//! own machines outside the cloud: with a cloud machine in that
//! machine's reach it is judged as one needing the cloud, whoever
//! asks and whether or not what the machine declares is known, says
//! so in the log once it starts, and where no cloud machine takes it
//! ends its refusal on the way to begin it on that machine, its own
//! words giving way where the whole would run long. A cell's keeps
//! that refusal; the person's own is asked again naming the machine
//! and begins there. One that names the machine or a need, any on a
//! machine that costs money, and any on a machine with no cloud
//! machine in its reach, stands as asked. Each is judged on osprey
//! from a checkout that fetches from nowhere, which osprey alone
//! has; the refusal is skiff's own, at its socket, and so is each
//! start on skiff.

use super::*;
use crate::declared::{Declared, NotKnown};

/// What a sprout by `by` is judged as on osprey, where what osprey
/// declares is `known`: asked from a checkout under its home by a
/// process that sees the whole disk, naming no machine and no need
/// but what `says` lays on it, with a cloud machine in osprey's
/// reach.
fn judged_as(
    by: By,
    known: &Result<Option<Declared>, NotKnown>,
    says: impl FnOnce(&mut Sprout),
) -> sprout::Sprouted {
    let (_place, home) = a_home();
    let (rows, procs) = (home.join("src/rows"), home.join("proc"));
    fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let connected = Some(an_asker_in(&procs, &rows));
    let mut asked = sprout_here(Some(&rows));
    says(&mut asked);
    let processes = Processes::Folder(procs);
    let known = (known, &Guarded::of(&[]), true);
    sprouted::sprouted_known(&asked, by, connected, &processes, &home, "osprey", known)
        .expect("it is judged one that starts")
        .0
}

// A sprout that says where it may go is left to that word, and a
// machine that costs money is no machine of the person's own to keep
// work off: naming osprey begins it there, a need places it by that
// need alone, and on an osprey that costs money one saying neither
// is kept there for its folder's sake, as it was.
#[test]
fn a_sprout_that_says_where_it_goes_or_is_asked_on_a_machine_that_costs_money_stands_as_asked() {
    let on_osprey = [Need::Machine("osprey".to_owned())];
    let declares_nothing = Ok(None);
    let named = judged_as(By::Person, &declares_nothing, |asked| {
        asked.on = Some("osprey".to_owned());
    });
    assert_eq!(
        named.start.work.needs, on_osprey,
        "one naming osprey begins on osprey and needs nothing more"
    );
    let linux = || vec![Need::System("linux".to_owned())];
    let needing = judged_as(By::Person, &declares_nothing, |asked| asked.needs = linux());
    assert_eq!(
        needing.start.work.needs,
        linux(),
        "one saying a need is placed by that need alone"
    );
    let costs_money = Ok(Some(Declared {
        costs_money: true,
        ..Declared::default()
    }));
    let kept = judged_as(By::Person, &costs_money, |_| ());
    assert_eq!(
        kept.start.work.needs, on_osprey,
        "on a machine that costs money one saying neither is kept where its folder is"
    );
}

// A machine with no cloud machine in its reach has nowhere else to
// begin work nobody named a machine for. Skiff asks no provider, and
// holds the record of no machine or of tern alone, which declares no
// cost and which no link reaches now: either way its sprout that
// names no machine and no need begins on skiff, as its start's line
// says. No session of it is ever present, which its asker hears of
// skiff by name.
#[tokio::test]
async fn a_sprout_nothing_names_a_machine_for_begins_here_with_no_cloud_in_reach() {
    let mut tern = placement::tests::machine("tern", "linux", 60, &[]);
    tern.state = Readiness::Unreachable;
    for (beside, holding) in [
        (None, "skiff holds no machine's record"),
        (Some(tern), "skiff holds tern's record"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = forking_skiff(dir.path(), &[], By::Person);
        if let Some(one) = &beside {
            skiff.store.put_machine(one).expect("its record is kept");
        }
        let logged = logged_by(&mut skiff);
        let unnamed = Sprout {
            on: None,
            ..sprout_on_skiff(dir.path())
        };
        let (held, _started, answered) = never_present_of(&skiff, dir.path(), unnamed).await;
        let said = logged();
        let began = said.lines().next().unwrap_or_default();
        assert!(
            began.starts_with("sprout sprout-")
                && began.ends_with(&format!(" on skiff, held as {held}")),
            "{holding}: its start's line says it began on skiff: {said}"
        );
        let Answer::Err(why) = answered else {
            panic!("{holding}: it is refused nothing, and none of it was present: {answered:?}");
        };
        assert!(
            why.starts_with(&format!("it started on skiff as {held}, ")),
            "{holding}: its asker hears that it started on skiff: {why}"
        );
    }
}

// Work nobody named a machine for began on the machine it was asked
// on, kept there by its folder or chosen there by placement, so each
// start a cell made for itself on the person's own machine was one
// more session there. Such a sprout is judged as needing the cloud
// and naming no machine: the person's and an agent's, on a machine
// that declares nothing or no cost, and the person's where what the
// machine declares isn't known, a cloud machine being in its reach.
// The agent's is held to Linux: off it a node reads no asker's view
// of the disk, so an agent's sprout into a folder is refused there
// always and none is judged one that starts.
#[test]
fn a_sprout_nothing_names_a_machine_for_needs_the_cloud_on_the_persons_own_machine() {
    for (by, known, whose) in [
        (
            By::Person,
            Ok(None),
            "the person's, osprey declaring nothing",
        ),
        #[cfg(target_os = "linux")]
        (
            By::Agent(crate::declared::Kind::Fence),
            Ok(None),
            "an agent's, osprey declaring nothing",
        ),
        (
            By::Person,
            Ok(Some(Declared::default())),
            "the person's, osprey declaring no cost",
        ),
        (
            By::Person,
            Err(NotKnown),
            "the person's, what osprey declares not known",
        ),
    ] {
        let judged = judged_as(by, &known, |_| ());
        assert_eq!(
            judged.start.work.needs,
            [Need::Cloud],
            "{whose}: it needs the cloud and names no machine"
        );
    }
}

// Once it has started, the log says by the sprout's id that its
// machine asked it of the cloud and why, before what else its judging
// keeps for then: here that no rule moved it, what osprey declares
// not being known. The machine the lines open on is the stand-in's.
#[test]
fn a_sprout_asked_of_the_cloud_says_so_in_the_log_once_it_has_started() {
    let judged = judged_as(By::Person, &Err(NotKnown), |_| ());
    let said = said_once_started(&judged, "held-1");
    let ends: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("sprout sprout-"))
        .filter_map(|line| line.split_once(", held as held-1: "))
        .map(|(_, why)| why)
        .collect();
    assert_eq!(
        ends,
        [
            "nothing named a machine for this work, so osprey, one of the person's own \
             machines, asked it of the cloud",
            "what osprey declares wasn't known as this was judged, the reading of its file \
             having given no answer, so no rule it declares moved this work",
        ],
        "a line says osprey asked it of the cloud, and the next that no rule moved it: {said}"
    );
}

/// The way skiff ends the refusal of a sprout it asked of the cloud.
const WAY: &str = ". No machine was named for this work, which skiff, one of the person's own \
                   machines, asks of the cloud alone: name that machine to begin it there.";

/// Wren as a record of it says: a cloud machine, which declares
/// that it costs money, and one no link reaches now.
fn wren_out_of_reach() -> facts::Machine {
    let mut wren = placement::tests::machine("wren", "linux", 60, &[]);
    wren.declared.as_mut().expect("declared").costs_money = true;
    wren.state = Readiness::Unreachable;
    wren
}

/// What skiff's log says where it asks the person's sprout again.
const AGAIN: &str = "the person's own sprout, which no cloud machine took, is asked again naming \
                     skiff, where it was asked";

/// The first line of skiff's log of the person's sprout that names no
/// machine and no need, where skiff asks `providers` for a machine,
/// holds the record of each machine `beside` it, and no cloud machine
/// takes the sprout: how the cloud refused it. Fails unless the next
/// line says it is asked again naming skiff, the one after that it
/// began there, and its asker hears so once no session of it was
/// present within a second.
async fn refused_then_begun_on_skiff(providers: &[&Path], beside: &[facts::Machine]) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let named = providers
        .iter()
        .map(|program| program.display().to_string());
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    let logged = logged_by(&mut skiff);
    skiff.providers = named.collect();
    for one in beside {
        skiff.store.put_machine(one).expect("its record is kept");
    }
    let unnamed = Sprout {
        on: None,
        ..sprout_on_skiff(dir.path())
    };
    let (held, _started, answered) = never_present_of(&skiff, dir.path(), unnamed).await;
    let said = logged();
    let mut lines = said.lines();
    let refused = lines.next().unwrap_or_default().to_owned();
    assert_eq!(
        lines.next(),
        Some(AGAIN),
        "the line after the cloud's refusal says it is asked again naming skiff: {said}"
    );
    let began = lines.next().unwrap_or_default();
    assert!(
        began.starts_with("sprout sprout-")
            && began.ends_with(&format!(" on skiff, held as {held}")),
        "the line after that says it began on skiff: {said}"
    );
    let Answer::Err(why) = answered else {
        panic!("it is refused nothing, and none of it was present: {answered:?}");
    };
    assert!(
        why.starts_with(&format!("it started on skiff as {held}, ")),
        "its asker hears that it started on skiff: {why}"
    );
    refused
}

// No rule that keeps work off the machine the person asked at turns
// a start of their own away. Skiff has a provider to ask, which
// offers nothing, so no cloud machine takes the person's sprout: the
// log's first line says it began nowhere in the refusal's own words
// and the way, and the sprout begins on skiff all the same.
#[tokio::test]
async fn the_persons_sprout_no_cloud_machine_takes_begins_where_it_was_asked() {
    let place = tempfile::tempdir().expect("a place for the provider");
    let offers_none = place.path().join("offers-none");
    crate::stand_in::program(&offers_none, "#!/bin/sh\nexit 0\n");
    let refused = refused_then_begun_on_skiff(&[&offers_none], &[]).await;
    let why = "nowhere: skiff hasn't said a cloud machine; and no provider offers a machine";
    assert!(
        refused.ends_with(&format!(" began nowhere: {why}{WAY}")),
        "the log's first line says it began nowhere, in the refusal's words and the way: {refused}"
    );
}

// A node that asks no provider has a cloud machine in its reach all
// the same where it holds the record of one: wren declares that it
// costs money, and no link reaches it now. The person's sprout is
// asked as one needing the cloud there too, which the log's first
// line says, and then begins on skiff.
#[tokio::test]
async fn a_cloud_machine_on_record_is_in_reach_where_no_provider_is_asked() {
    let refused = refused_then_begun_on_skiff(&[], &[wren_out_of_reach()]).await;
    assert!(
        refused.contains(" began nowhere: ") && refused.ends_with(WAY),
        "the log's first line says it began nowhere, and the way: {refused}"
    );
}

// A refusal whose own words run long ends on the way all the same,
// so the person's sprout so refused is told from any other and
// begins on skiff; the log's first line keeps every word. The
// provider's name alone is past what an asker would be told.
#[tokio::test]
async fn a_long_refusal_is_whole_in_the_log_and_its_sprout_begins_where_it_was_asked() {
    let place = tempfile::tempdir().expect("a place for the provider");
    let absent = place.path().join("a-provider".repeat(12));
    let refused = refused_then_begun_on_skiff(&[&absent], &[]).await;
    let whole = format!("; {} couldn't say what it offers: ", absent.display());
    assert!(
        refused.contains(&whole) && refused.ends_with(WAY),
        "the log's first line keeps the refusal's own words whole, then the way: {refused}"
    );
}

// A cell's sprout that no cloud machine takes keeps its refusal. An
// agent asks skiff for HARBOR, naming no machine and no repository,
// and skiff holds the record of wren alone: the sprout is refused in
// words that end on the way, the log says it began nowhere, and
// nothing of it is asked again.
#[tokio::test]
async fn a_cells_sprout_no_cloud_machine_takes_keeps_its_refusal_and_the_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = its_cell::agents_skiff(dir.path());
    let logged = logged_by(&mut skiff);
    let wren = wren_out_of_reach();
    skiff.store.put_machine(&wren).expect("its record is kept");
    let asked = Sprout {
        on: None,
        folder: Some(sprout::NONE.into()),
        from: Some("HARBOR".to_owned()),
        ..sprout_on_skiff(dir.path())
    };
    let refused = serde_json::to_value(answered(&skiff, asked).await).expect("its answer");
    let why = refused["Refused"]["why"]
        .as_str()
        .or_else(|| refused["Err"].as_str())
        .unwrap_or_default();
    assert!(
        why.ends_with(WAY),
        "a cell's sprout is refused, in words that end on the way: {refused}"
    );
    let said = logged();
    assert!(
        said.contains(" began nowhere: ") && !said.contains("asked again"),
        "the log says it began nowhere, and that nothing of it is asked again: {said}"
    );
}

// Told its asker, a refusal that ends on the way runs to 240 letters
// at most: its own words give way at the last of their clauses that
// fits, and the way is whole. One that fits keeps every word of its
// own but the stop it ended on.
#[test]
fn a_refusal_gives_way_to_the_way_at_the_last_of_its_clauses_that_fits() {
    let fits = sprout::LeftOut::begun_where_named("nowhere: no link reaches tern.", "skiff");
    assert_eq!(
        fits,
        format!("nowhere: no link reaches tern{WAY}"),
        "a refusal that fits keeps its own words, then says the way"
    );
    let long = format!(
        "nowhere: skiff hasn't said a cloud machine; {} couldn't say what it offers",
        "a-provider".repeat(12)
    );
    let told = sprout::LeftOut::begun_where_named(&long, "skiff");
    assert_eq!(
        told,
        format!("nowhere: skiff hasn't said a cloud machine{WAY}"),
        "a long refusal keeps the clause that fits, then says the way whole"
    );
    assert!(
        told.chars().count() <= 240,
        "and runs to 240 letters at most: {told}"
    );
}
