//! A take of mycelium never goes back: a build older than the one the
//! node runs, or one that says no revision, is refused before any link
//! moves and before anything of it runs. Nor is one timed more than a
//! day ahead taken, which would raise the floor past every build made
//! before then. A node that can't say the revision it runs takes none
//! at all, and says by its machine's name what would mend that.
//!
//! A harness is held to the same floor by the file it says its own
//! revision in, against the harness its profile names, once nix found
//! it signed and before its unit is asked anything. A worker machine
//! may run a harness from before any said one, so one that says none
//! is refused only where the harness the profile names says one.

use std::time::Duration;

use super::*;

/// A machine whose node runs a build of its store at `revision`.
fn running_at(revision: &str) -> Stood {
    let mut tern = stood();
    let ran = tern.build_at("aaa-running", true, Some(revision));
    tern.given.runs = ran.join("bin/mycelium");
    tern
}

/// Takes `take` on `given`'s machine, and says how what it answered
/// differs from a take that restarts on it, timed as it said it
/// ended where that is a second from before it was asked to after
/// it answered. A take says the second it ended in, so one made
/// here to weigh it by, a moment before it or after, may say
/// another: weighed whole against one made after, a case failed
/// where the second turned between the two.
pub(super) async fn taken_restarting(given: &Given, take: &Take) -> Result<(), String> {
    let began = Taken::now(take, RESTARTING, None).at;
    let said = here(given, take).await?;
    let now = Taken::now(take, RESTARTING, None);
    let at = (said["at"].as_str()).filter(|at| (began.as_str()..=now.at.as_str()).contains(at));
    let due = Taken {
        at: at.map_or_else(|| now.at.clone(), str::to_owned),
        ..now
    }
    .value();
    if said == due {
        return Ok(());
    }
    Err(format!("it answered {said}, where {due} was due"))
}

#[tokio::test]
async fn a_build_older_than_the_one_running_isnt_taken() {
    let tern = running_at("2000\n");
    let path = tern.build_at("bbb-older", true, Some("1999\n"));
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(format!(
            "{} is revision 1999, older than the 2000 this node runs, so it isn't taken: \
             a take never goes back to an older build; take one of revision 2000 or later",
            path.display()
        ))
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
    assert_eq!(pointed::read(&tern.given.links), None);
    assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_build_the_floor_refuses_is_never_run_to_ask_what_it_knows() {
    let tern = running_at("2000\n");
    let path = tern.build_at("fff-older", true, Some("1999\n"));
    let ran = tern.dir.path().join("ran");
    crate::stand_in::program(
        &path.join("bin/mycelium"),
        &format!("#!/bin/sh\n: > '{}'\necho 'frame Take'\n", ran.display()),
    );
    assert!(
        here(&tern.given, &mycelium_at(&path))
            .await
            .is_err_and(|why| why.contains("older than the 2000 this node runs")),
        "the floor refuses it"
    );
    assert!(
        !ran.exists(),
        "and its own program, which the node would run as itself, never ran"
    );
}

/// A day, in the seconds a revision counts.
const DAY: u64 = 24 * 60 * 60;

#[test]
fn a_build_timed_more_than_a_day_ahead_isnt_taken() {
    let tern = stood();
    let now = 1_800_000_000;
    let ahead = now + DAY + 1;
    let path = tern.build_at("ggg-ahead", true, Some(&format!("{ahead}\n")));
    assert_eq!(
        floored::MYCELIUM.passes(&path, None, now),
        Err(format!(
            "{} is revision {ahead}, more than a day after {now}, the time by this machine's \
             clock, so it isn't taken: once it was, no build timed before it could be; \
             take one timed no more than a day after this machine's clock",
            path.display()
        ))
    );
    let soon = tern.build_at("hhh-soon", true, Some(&format!("{}\n", now + DAY)));
    assert_eq!(
        floored::MYCELIUM.passes(&soon, None, now),
        Ok(()),
        "a clock a little behind the builder's refuses nothing"
    );
}

#[tokio::test]
async fn a_take_times_a_build_by_the_machines_own_clock() {
    let tern = stood();
    // Some three thousand years on.
    let path = tern.build_at("iii-ahead", true, Some("99999999999\n"));
    assert!(
        here(&tern.given, &mycelium_at(&path))
            .await
            .is_err_and(|why| why.contains("is revision 99999999999, more than a day after")),
        "a build timed far ahead is refused"
    );
    assert_eq!(tern.linked(), None, "no link is pointed");
}

#[tokio::test]
async fn a_build_as_new_as_the_one_running_or_newer_is_taken() {
    for revision in ["2000\n", "2001\n", "2000"] {
        let tern = running_at("2000\n");
        let path = tern.build_at("ccc-newer", true, Some(revision));
        assert_eq!(
            taken_restarting(&tern.given, &mycelium_at(&path)).await,
            Ok(()),
            "{revision:?}"
        );
        assert_eq!(tern.linked(), Some(path), "{revision:?}");
    }
}

#[tokio::test]
async fn a_build_that_says_no_revision_isnt_taken_even_where_the_node_says_none() {
    for running in [Some("2000\n"), None] {
        // A build from a tree with no commit to time says 0.
        for said in [None, Some("soon\n"), Some(""), Some("-1\n"), Some("0\n")] {
            let mut tern = stood();
            let ran = tern.build_at("aaa-running", true, running);
            tern.given.runs = ran.join("bin/mycelium");
            let path = tern.build_at("ddd-unsaid", true, said);
            // A node that says none is asked no further than itself.
            let refused = if running.is_some() {
                format!(
                    "{} says no revision in share/mycelium/revision, as every build that \
                     keeps take's floor does, so it isn't taken: one that says none could \
                     be any build, of any age; take one that says its revision there",
                    path.display()
                )
            } else {
                refused_unsaid(&runs_unsaid(&ran), &path)
            };
            assert_eq!(
                here(&tern.given, &mycelium_at(&path)).await,
                Err(refused),
                "{running:?} {said:?}"
            );
            assert_eq!(tern.linked(), None, "{running:?} {said:?}");
            assert_eq!(tern.restarts.load(Ordering::SeqCst), 0);
        }
    }
}

/// What tern's node, which `runs` what can't say its revision, refuses
/// a take of the build at `path` with: what it runs, then what mends
/// that, which is no take and nothing its asker does.
pub(super) fn refused_unsaid(runs: &str, path: &Path) -> String {
    format!(
        "tern's node {runs} {} isn't taken: a switch that names a build for its nodes that \
         says its commit mends it, as does making a cloud machine anew from an image that \
         holds one; no call of mycelium's does: {}",
        path.display(),
        crate::acts::TELLS
    )
}

/// How a node says it runs the build `ran`, which says no revision.
fn runs_unsaid(ran: &Path) -> String {
    format!(
        "runs {}, which says no revision in share/mycelium/revision, so nothing says which \
         builds would take it back and",
        ran.display()
    )
}

/// How a node says it runs a program of no build.
pub(super) const RUNS_NO_BUILD: &str =
    "runs a program that lies in no build of its store, so it says no revision and";

#[tokio::test]
async fn a_node_whose_build_says_no_revision_takes_no_build_and_fetches_none() {
    for said in [None, Some("soon\n"), Some("0\n")] {
        let mut tern = stood();
        let ran = tern.build_at("aaa-running", true, said);
        tern.given.runs = ran.join("bin/mycelium");
        let path = tern.build_at("eee-first", true, Some("5\n"));
        assert_eq!(
            here(&tern.given, &mycelium_at(&path)).await,
            Err(refused_unsaid(&runs_unsaid(&ran), &path)),
            "a node whose build says {said:?} is told whole why it takes none"
        );
        assert_eq!(
            tern.asked_of_nix(),
            [""; 0],
            "nix is asked nothing: {said:?}"
        );
        assert_eq!(tern.linked(), None, "no link is pointed: {said:?}");
    }
}

#[tokio::test]
async fn a_node_whose_program_lies_in_no_build_of_its_store_takes_no_build() {
    let mut tern = stood();
    // An image's own mycelium, as a node from before the floor runs.
    tern.given.runs = tern.dir.path().join("mycelium");
    std::fs::write(&tern.given.runs, "").expect("the program its node is");
    let path = tern.build_at("eee-first", true, Some("5\n"));
    assert_eq!(
        here(&tern.given, &mycelium_at(&path)).await,
        Err(refused_unsaid(RUNS_NO_BUILD, &path)),
        "it is told whole why it takes none"
    );
    assert_eq!(tern.asked_of_nix(), [""; 0], "nix is asked nothing");
    assert_eq!(tern.linked(), None, "no link is pointed");
}

#[tokio::test]
async fn a_node_that_cant_say_its_revision_still_answers_a_take_of_the_build_it_runs() {
    let mut tern = stood();
    let ran = tern.build_at("aaa-running", true, None);
    std::os::unix::fs::symlink(&ran, tern.links().join(pointed::LINK)).expect("its link");
    tern.given.runs = ran.join("bin/mycelium");
    let said = here(&tern.given, &mycelium_at(&ran))
        .await
        .expect("a take of the build it runs by its link changes nothing, so it is answered");
    assert_eq!(said["ended"], "took");
}

/// A harness in `tern`'s store named `name`, which says `revision` as a
/// harness says its own, or says none.
fn harness_at(tern: &Stood, name: &str, revision: Option<&str>) -> PathBuf {
    let path = tern.path(name);
    let file = path.join("share/agentic-harness/revision");
    std::fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
    if let Some(revision) = revision {
        std::fs::write(&file, revision).expect("its revision is written");
    }
    path
}

/// A machine whose harness's profile names a harness that says
/// `revision`, or says none, as nix keeps a profile: a link to the
/// generation beside it, which links to the harness.
fn linked_at(revision: Option<&str>) -> Stood {
    let tern = stood();
    let linked = harness_at(&tern, "aaa-linked", revision);
    let profiles = &tern.given.harness.profiles;
    std::os::unix::fs::symlink(&linked, profiles.join("node-harness-1-link"))
        .expect("its generation");
    std::os::unix::fs::symlink("node-harness-1-link", profiles.join(harness::NAME))
        .expect("its profile");
    tern
}

/// Whether `tern`'s nix was asked to fetch a build.
fn fetched(tern: &Stood) -> bool {
    tern.asked_of_nix()
        .iter()
        .any(|asked| asked.starts_with("nix-store --") && asked.contains("--realise "))
}

/// A take of the harness at `path`.
pub(super) fn harness_take(path: &Path) -> Take {
    Take {
        kind: Kind::Harness,
        path: path.to_owned(),
        onward: Onward::No,
        named: false,
    }
}

/// How a take of the harness at `path` ended on `tern`, given half a
/// minute: one left waiting on a unit that isn't there didn't end.
async fn ended(tern: &Stood, path: &Path) -> Option<Result<Value, String>> {
    tokio::time::timeout(
        Duration::from_secs(30),
        here(&tern.given, &harness_take(path)),
    )
    .await
    .ok()
}

/// Nothing was asked of `tern`'s unit, and no take is kept.
fn unasked(tern: &Stood, of: &str) {
    assert!(
        !tern.given.harness.asks.join(harness::NAME).exists(),
        "its unit is asked nothing: {of}"
    );
    assert_eq!(tern.fact(), None, "and no take is kept: {of}");
}

#[tokio::test]
async fn a_harness_older_than_the_one_its_profile_names_isnt_taken() {
    let tern = linked_at(Some("2000\n"));
    let path = harness_at(&tern, "bbb-older", Some("1999\n"));
    assert_eq!(
        ended(&tern, &path).await,
        Some(Err(format!(
            "{} is revision 1999, older than the 2000 the harness's profile names, so it \
             isn't taken: a take never goes back to an older build; take one of revision \
             2000 or later",
            path.display()
        )))
    );
    unasked(&tern, "an older harness");
    assert!(
        fetched(&tern),
        "nothing of it is read before nix found it signed, though the store holds it"
    );

    for revision in ["2000\n", "2001\n", "2000"] {
        let tern = linked_at(Some("2000\n"));
        let path = harness_at(&tern, "ccc-newer", Some(revision));
        assert_eq!(
            asking::asked_of_its_unit(&tern, &harness_take(&path)).await,
            format!("{} sha256-AAAA\n", path.display()),
            "one as new or newer is asked of its unit: {revision:?}"
        );
    }
}

#[tokio::test]
async fn a_harness_that_says_no_revision_is_refused_only_where_the_one_linked_says_one() {
    // A harness built from a tree with no commit to time says 0.
    for said in [None, Some("soon\n"), Some(""), Some("-1\n"), Some("0\n")] {
        let tern = linked_at(Some("2000\n"));
        let path = harness_at(&tern, "ddd-unsaid", said);
        assert_eq!(
            ended(&tern, &path).await,
            Some(Err(format!(
                "{} says no revision in share/agentic-harness/revision, and the harness's \
                 profile names one that says 2000, so it isn't taken: one that says none \
                 could be any build, of any age; take one that says its revision there",
                path.display()
            ))),
            "{said:?}"
        );
        unasked(&tern, "a harness that says no revision");
    }

    // A machine on a harness from before any said its time takes another
    // such, as it did before, and the first that says one.
    for said in [None, Some("2000\n")] {
        let tern = linked_at(None);
        let path = harness_at(&tern, "eee-first", said);
        assert_eq!(
            asking::asked_of_its_unit(&tern, &harness_take(&path)).await,
            format!("{} sha256-AAAA\n", path.display()),
            "{said:?}"
        );
    }
}

#[tokio::test]
async fn a_harness_timed_more_than_a_day_ahead_isnt_taken() {
    for linked in [None, Some("2000\n")] {
        let tern = linked_at(linked);
        // Some three thousand years on.
        let path = harness_at(&tern, "fff-ahead", Some("99999999999\n"));
        assert!(
            ended(&tern, &path).await.is_some_and(|ended| ended
                .is_err_and(|why| why.contains("is revision 99999999999, more than a day after"))),
            "a harness timed far ahead is refused: {linked:?}"
        );
        unasked(&tern, "a harness timed far ahead");
    }
}

#[tokio::test]
async fn a_harness_the_store_lacks_is_held_to_the_floor_once_nix_fetched_it() {
    let mut tern = linked_at(Some("2000\n"));
    let path = tern.path("ggg-fetched");
    // Its nix fetches the harness as it is asked to: an older one.
    let fetches = tern.dir.path().join("fetches");
    crate::stand_in::program(
        &fetches,
        &format!(
            "#!/bin/sh\nmkdir -p '{0}/share/agentic-harness'\n\
             echo 1999 > '{0}/share/agentic-harness/revision'\nexec '{1}' \"$@\"\n",
            path.display(),
            tern.given.realise.display()
        ),
    );
    tern.given.realise = fetches;
    assert_eq!(
        ended(&tern, &path).await,
        Some(Err(format!(
            "{} is revision 1999, older than the 2000 the harness's profile names, so it \
             isn't taken: a take never goes back to an older build; take one of revision \
             2000 or later",
            path.display()
        )))
    );
    unasked(&tern, "an older harness fetched");
    assert!(
        fetched(&tern),
        "it was fetched first, since only then does it say its revision"
    );
}

#[tokio::test]
async fn a_harness_isnt_taken_where_what_its_profile_names_cant_be_found() {
    // A profile that leads round to itself, and one whose harness is gone.
    for names in [harness::NAME, "node-harness-1-link"] {
        let tern = stood();
        let profile = tern.given.harness.profiles.join(harness::NAME);
        std::os::unix::fs::symlink(names, &profile).expect("its profile");
        let path = harness_at(&tern, "hhh-unheld", Some("2000\n"));
        let refused = ended(&tern, &path)
            .await
            .expect("it ends")
            .expect_err("it is refused");
        assert!(
            refused.starts_with(&format!(
                "{} names a harness that can't be found (",
                profile.display()
            )) && refused.ends_with(&format!(
                "), so {} can't be held against it and isn't taken",
                path.display()
            )),
            "{names}: {refused}"
        );
        unasked(&tern, "a harness with nothing found to hold it against");
    }

    // A machine that never took a harness has no profile, and takes its
    // first, held to its clock alone.
    let tern = stood();
    let path = harness_at(&tern, "iii-first", Some("2000\n"));
    assert_eq!(
        asking::asked_of_its_unit(&tern, &harness_take(&path)).await,
        format!("{} sha256-AAAA\n", path.display())
    );
}

// On a worker machine a harness was swept from the store minutes after
// its unit took it. Its profile then named a build that was there no
// more, and the node refused every later harness, for want of one to
// hold it against, until a hand had the store fetch the lost build
// back.
#[tokio::test]
async fn a_harness_is_taken_where_the_build_its_profile_names_is_gone_from_the_store() {
    let tern = stood();
    let profiles = &tern.given.harness.profiles;
    let (profile, swept) = (profiles.join(harness::NAME), tern.path("jjj-swept"));
    std::os::unix::fs::symlink(&swept, profiles.join("node-harness-7-link"))
        .expect("its generation");
    std::os::unix::fs::symlink("node-harness-7-link", &profile).expect("its profile");
    let path = harness_at(&tern, "kkk-next", Some("2000\n"));
    assert_eq!(
        asking::asked_of_its_unit(&tern, &harness_take(&path)).await,
        format!("{} sha256-AAAA\n", path.display()),
        "it is asked of its unit, held to the machine's clock alone"
    );
    assert_eq!(
        crate::lines::said_holding("the store holds no more"),
        [format!(
            "mycelium: {} names {}, a build the store holds no more, so {} is held against \
             no harness before it",
            profile.display(),
            swept.display(),
            path.display()
        )],
        "and the log says what the profile named"
    );
}
