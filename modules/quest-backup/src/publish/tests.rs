//! Publishing's tests, in a file of their own since with the code they passed
//! 800 lines. Long because every case builds a chain and a remote from the
//! helpers below, and splitting them would part the cases from the scenes
//! they share.

use crate::backup::{Outcome, PushesOver, describe};
use std::time::Duration;

use crate::chain::{CARRIER, CHAIN_RECIPIENT, Limits, PUSHED, Pace, Plugins};
use crate::held::{self, Held};
use crate::presence::{Presence, Sign, Waited, Waiting};
use crate::publish::Remote;
use crate::repository::Repository;
use crate::testing::{
    ChainScene, TAG_RECIPIENT, age_key, assert_left_to_another_machine, back_up_with, write,
};

#[test]
fn test_pushes_a_sealed_bundle_later_without_sealing_it_again() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let away = scene.root().join("away.git");
    std::fs::rename(&scene.remote_dir, &away).unwrap();
    scene.change("One, offline");
    let failed = scene.back_up(&scene.remote).unwrap();
    assert_eq!(failed.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert!(!failed.pushed, "{}", describe(&failed));
    assert!(
        failed
            .publish_error
            .as_deref()
            .unwrap_or("")
            .starts_with("pushing: "),
        "{}",
        describe(&failed)
    );
    assert!(failed.unreachable, "{failed:?}");
    std::fs::rename(&away, &scene.remote_dir).unwrap();

    let retried = scene.back_up(&scene.remote).unwrap();

    assert_eq!(retried.commit, None);
    assert_eq!(retried.sealed, None);
    assert!(retried.pushed, "{}", describe(&retried));
    assert_eq!(
        scene.published(),
        ["bundles/000001.bundle.age", "bundles/000002.bundle.age"]
    );
    assert_eq!(scene.opened().head().unwrap(), failed.commit);
}

#[test]
fn test_a_push_weighs_and_times_every_bundle_it_carries() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_every_push(&hook);
    scene.change("One, over a link that drops");
    let failed = scene.back_up(&scene.remote).unwrap();
    std::fs::remove_file(&hook).unwrap();
    scene.change("Two");

    let caught_up = scene.back_up(&scene.remote).unwrap();

    let weight = |path: &str| u64::try_from(scene.remote_file(path).len()).unwrap();
    let second = weight("bundles/000002.bundle.age");
    assert_eq!(failed.push_bytes, second, "{}", describe(&failed));
    assert!(failed.push_time.is_some(), "{}", describe(&failed));
    assert_eq!(
        caught_up.push_bytes,
        second + weight("bundles/000003.bundle.age"),
        "{}",
        describe(&caught_up)
    );
    assert!(caught_up.push_time.is_some(), "{}", describe(&caught_up));
}

/// What every bundle file on the remote weighs together.
fn published_weight(scene: &ChainScene) -> u64 {
    scene
        .remote_listing()
        .iter()
        .filter(|path| path.starts_with("bundles/"))
        .map(|path| u64::try_from(scene.remote_file(path).len()).unwrap())
        .sum()
}

#[test]
fn test_a_checkpoint_weighs_the_whole_bundle_it_starts_again_with() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");

    let restarted = scene
        .back_up(&scene.remote_with(|limits| limits.checkpoint_after = 1))
        .unwrap();

    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(
        restarted.push_bytes,
        published_weight(&scene),
        "{}",
        describe(&restarted)
    );
}

#[test]
fn test_a_push_to_a_remote_that_lost_the_chain_weighs_all_of_it() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "-d", "refs/heads/age/test"],
    );
    scene.change("Two");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(scene.published().len(), 2);
    assert_eq!(
        outcome.push_bytes,
        published_weight(&scene),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_a_run_with_nothing_to_push_neither_weighs_nor_times_a_push() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();

    let again = scene.back_up(&scene.remote).unwrap();

    assert_eq!((again.push_bytes, again.push_time), (0, None));
    assert!(!again.pushed, "{}", describe(&again));
    assert!(
        describe(&again).ends_with("nothing to push"),
        "{}",
        describe(&again)
    );
}

#[test]
fn test_every_ask_of_the_remote_gives_up_a_connection_that_stalls() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let runs = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut counted = scene.tools.clone();
    counted.runs = Some(std::sync::Arc::clone(&runs));

    scene.back_up_by(&counted, &scene.remote).unwrap();

    let runs = runs.lock().unwrap();
    let asks: Vec<_> = runs
        .iter()
        .filter(|run| run.iter().any(|word| word == "ls-remote"))
        .collect();
    assert_eq!(asks.len(), 1, "a run with nothing new asks once");
    for setting in ["http.lowSpeedLimit=1", "http.lowSpeedTime=60"] {
        assert!(
            asks[0].iter().any(|word| word == setting),
            "the ask doesn't carry {setting}: {:?}",
            asks[0]
        );
    }
}

#[test]
fn test_every_push_gives_up_a_connection_that_stalls() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    let runs = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut counted = scene.tools.clone();
    counted.runs = Some(std::sync::Arc::clone(&runs));

    scene.back_up_by(&counted, &remote).unwrap();

    let runs = runs.lock().unwrap();
    let pushes: Vec<_> = runs
        .iter()
        .filter(|run| run.iter().any(|word| word == "push"))
        .collect();
    // A piece a push, the step stood on them, the landing branch taken
    // away: every kind of push a run makes.
    let pieces = checkpoint_pieces(&scene);
    assert_eq!(pushes.len(), pieces + 2, "{pushes:?}");
    for push in pushes {
        for setting in ["http.lowSpeedLimit=1", "http.lowSpeedTime=600"] {
            assert!(
                push.iter().any(|word| word == setting),
                "a push doesn't carry {setting}: {push:?}"
            );
        }
    }
}

#[test]
fn test_a_push_whose_connection_dropped_is_tried_again_rather_than_refused() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_every_push(&hook);
    scene.change("One, over a link that drops");

    let dropped = scene.back_up(&scene.remote).unwrap();

    assert!(!dropped.pushed, "{}", describe(&dropped));
    assert!(dropped.unreachable, "{}", describe(&dropped));
    assert!(
        dropped
            .publish_error
            .as_deref()
            .unwrap_or("")
            .contains("the remote end hung up unexpectedly"),
        "{}",
        describe(&dropped)
    );
    std::fs::remove_file(&hook).unwrap();

    let retried = scene.back_up(&scene.remote).unwrap();

    assert!(retried.pushed, "{}", describe(&retried));
    assert_eq!(
        scene.published(),
        ["bundles/000001.bundle.age", "bundles/000002.bundle.age"]
    );
}

/// Make the remote hang up partway through every push, as a link that
/// drops does: its receive-pack is killed before it answers.
fn hang_up_on_every_push(hook: &std::path::Path) {
    remote_hook(hook, "kill -9 $PPID");
}

/// Make the remote take one push, then hang up partway through every push
/// after it. A hook runs in the remote's own folder, where it keeps count.
fn hang_up_after_one_push(hook: &std::path::Path) {
    remote_hook(
        hook,
        "if [ -e took-one ]; then kill -9 $PPID; fi\n: > took-one",
    );
}

/// Give the remote a hook running these lines.
///
/// A shell writes it, not this process. A file being written can't be run,
/// and a test beside this one that starts a program just then carries the
/// file, still open to write, into the program it starts, for as long as
/// that takes: twice on 7 December a stand-in written here was refused as
/// "Text file busy" when the run under test started it. Written by a
/// shell, it is open to write in no process that outlives the writing.
fn remote_hook(hook: &std::path::Path, lines: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let shell = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|directory| directory.join("sh"))
                .find(|shell| shell.is_file())
        })
        .expect("a shell on the PATH for the remote's hook");
    let mut writer = Command::new(&shell)
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(hook)
        .stdin(Stdio::piped())
        .spawn()
        .expect("a shell to write the hook");
    let script = format!("#!{}\n{lines}\n", shell.display());
    writer
        .stdin
        .take()
        .expect("the shell's input")
        .write_all(script.as_bytes())
        .unwrap();
    assert!(
        writer.wait().unwrap().success(),
        "writing {}",
        hook.display()
    );
}

/// A scene whose remote holds its first bundle, with two more sealed while
/// the remote was out of reach.
fn two_bundles_behind() -> ChainScene {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let away = scene.root().join("away.git");
    std::fs::rename(&scene.remote_dir, &away).unwrap();
    scene.change("One, offline");
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, offline");
    scene.back_up(&scene.remote).unwrap();
    std::fs::rename(&away, &scene.remote_dir).unwrap();
    scene
}

#[test]
fn test_a_catch_up_pushes_each_bundle_on_its_own() {
    let scene = two_bundles_behind();
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        "cat >> received",
    );

    let caught_up = scene.back_up(&scene.remote).unwrap();

    assert!(caught_up.pushed, "{}", describe(&caught_up));
    assert_eq!(
        scene.published(),
        [
            "bundles/000001.bundle.age",
            "bundles/000002.bundle.age",
            "bundles/000003.bundle.age"
        ]
    );
    let received = std::fs::read_to_string(scene.remote_dir.join("received")).unwrap();
    assert_eq!(received.lines().count(), 2, "{received}");
    assert_eq!((caught_up.pushes_landed, caught_up.pushes), (2, 2));
}

#[test]
fn test_a_catch_up_that_drops_partway_keeps_the_bundles_that_landed() {
    let scene = two_bundles_behind();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);

    let partway = scene.back_up(&scene.remote).unwrap();

    assert!(!partway.pushed, "{}", describe(&partway));
    assert!(partway.unreachable, "{}", describe(&partway));
    assert_eq!((partway.pushes_landed, partway.pushes), (1, 2));
    assert_eq!(
        scene.published(),
        ["bundles/000001.bundle.age", "bundles/000002.bundle.age"]
    );
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", &format!("{CARRIER}^")])
    );
    std::fs::remove_file(&hook).unwrap();

    let rest = scene.back_up(&scene.remote).unwrap();

    assert!(rest.pushed, "{}", describe(&rest));
    assert_eq!((rest.pushes_landed, rest.pushes), (1, 1));
    assert_eq!(scene.published().len(), 3);
}

/// The span the paced scenes keep their pace over: far longer than a
/// scene's pushes take together, so pushes a span apart are the pace's
/// doing. A case that waits a span says so by how long its pushes took,
/// which holds however slow the machine is, so none fails for a machine
/// that is busy.
const SPAN: Duration = Duration::from_secs(2);

/// A pace of this many bytes of bundles in any span.
fn in_a_span(bytes: u64) -> Pace {
    Pace {
        bytes,
        within: SPAN,
    }
}

/// What the bundle files a commit of the scene's repository holds weigh
/// together.
fn bundles_weight(scene: &ChainScene, commit: &str) -> u64 {
    scene
        .git(&["ls-tree", "-r", "-l", commit, "bundles/"])
        .lines()
        .map(|line| {
            let size = line
                .split('\t')
                .next()
                .and_then(|said| said.split(' ').next_back());
            size.and_then(|size| size.parse::<u64>().ok())
                .unwrap_or_else(|| panic!("git ls-tree -l said {line:?}"))
        })
        .sum()
}

/// Where the scene's repository keeps what its runs pushed, for the pace.
fn kept_pace(scene: &ChainScene) -> std::path::PathBuf {
    Repository::new(&scene.repo, &scene.tools)
        .git_dir()
        .join(super::pace::PACED)
}

/// Have no run before the next have pushed anything its pace counts, as
/// when the scene was set a span ago.
fn forget_the_pace(scene: &ChainScene) {
    std::fs::remove_file(kept_pace(scene)).unwrap();
}

/// A pace that holds nothing back and forgets nothing while a scene
/// runs, so what the run kept says every push it made and its weight,
/// however slow the machine.
const UNPACED: Pace = Pace {
    bytes: u64::MAX,
    within: Duration::from_hours(1),
};

/// What each push the scene's last run made weighed, as kept for the
/// pace of the next, in the order they ended.
fn kept_weights(scene: &ChainScene) -> Vec<u64> {
    let kept = std::fs::read_to_string(kept_pace(scene)).unwrap();
    kept.lines()
        .map(|line| line.split_once(' ').unwrap().1.parse().unwrap())
        .collect()
}

/// What the two bundles the scene is behind by weigh together.
fn weight_behind(scene: &ChainScene) -> u64 {
    bundles_weight(scene, CARRIER) - bundles_weight(scene, PUSHED)
}

#[test]
fn test_a_catch_up_that_just_fits_its_pace_waits_for_nothing() {
    let scene = two_bundles_behind();
    forget_the_pace(&scene);
    let fits = scene.remote_with(|limits| limits.pace = in_a_span(weight_behind(&scene)));

    let caught_up = scene.back_up(&fits).unwrap();

    assert!(caught_up.pushed, "{}", describe(&caught_up));
    assert_eq!((caught_up.pushes_landed, caught_up.pushes), (2, 2));
    assert_eq!(caught_up.paced, Duration::ZERO, "{caught_up:?}");
}

#[test]
fn test_a_catch_up_a_byte_past_its_pace_waits_before_its_second_push() {
    let scene = two_bundles_behind();
    forget_the_pace(&scene);
    let short = scene.remote_with(|limits| limits.pace = in_a_span(weight_behind(&scene) - 1));

    let caught_up = scene.back_up(&short).unwrap();

    assert!(caught_up.pushed, "{}", describe(&caught_up));
    assert_eq!((caught_up.pushes_landed, caught_up.pushes), (2, 2));
    assert!(
        caught_up.push_time.is_some_and(|time| time >= SPAN),
        "the second push began before the first was a span old: {caught_up:?}"
    );
}

#[test]
fn test_a_run_waits_for_what_the_run_before_it_pushed_and_says_how_long() {
    let scene = two_bundles_behind();
    // As a run stopped in the middle of a push that filled the span
    // left it: that push counts as ended as this run's first asks, so
    // the wait is a whole span however slow the machine.
    let behind = weight_behind(&scene);
    write(&kept_pace(&scene), format!("going {behind}\n"));
    let full = scene.remote_with(|limits| limits.pace = in_a_span(behind));

    let caught_up = scene.back_up(&full).unwrap();

    assert!(caught_up.pushed, "{}", describe(&caught_up));
    assert_eq!(caught_up.paced, SPAN, "{caught_up:?}");
    assert!(
        describe(&caught_up).contains("; its pushes waited 2 s to keep their pace"),
        "{}",
        describe(&caught_up)
    );
}

#[test]
fn test_a_run_keeps_what_it_pushed_for_the_pace_of_the_next() {
    let scene = two_bundles_behind();
    forget_the_pace(&scene);
    let behind = weight_behind(&scene);
    let unpaced = scene.remote_with(|limits| limits.pace = UNPACED);

    scene.back_up(&unpaced).unwrap();

    let weights = kept_weights(&scene);
    assert_eq!(weights.len(), 2, "{weights:?}");
    assert!(weights.iter().all(|weight| *weight > 0), "{weights:?}");
    assert_eq!(weights.iter().sum::<u64>(), behind, "{weights:?}");
}

/// The most a piece holds in the landing tests: small enough that a
/// checkpoint of the scene's records is cut into several.
const SMALL_PIECE: u64 = 512;

/// A scene whose remote holds its first bundle, and whose next run starts
/// the chain again from a checkpoint cut into pieces, with the remote that
/// run publishes to.
fn a_checkpoint_in_pieces_ahead() -> (ChainScene, Remote) {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, a checkpoint");
    let remote = scene.remote_with(|limits| {
        limits.checkpoint_after = 1;
        limits.piece_size = SMALL_PIECE;
    });
    (scene, remote)
}

/// How many pieces the carrier's checkpoint is cut into.
fn checkpoint_pieces(scene: &ChainScene) -> usize {
    scene
        .git(&["ls-tree", "-r", "--name-only", CARRIER, "bundles/"])
        .lines()
        .count()
}

/// Have the remote write down every ref each push moves, one line each.
fn note_every_ref_moved(scene: &ChainScene) {
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        "cat >> received",
    );
}

/// How many times the remote's pushes moved this ref, deleting it included.
fn moves_of(scene: &ChainScene, reference: &str) -> usize {
    let received = std::fs::read_to_string(scene.remote_dir.join("received")).unwrap_or_default();
    received
        .lines()
        .filter(|line| line.split_whitespace().nth(2) == Some(reference))
        .count()
}

/// The landing branch's tip on the remote, if it has one.
fn landing_on_remote(scene: &ChainScene) -> Option<String> {
    scene
        .git_in(
            &scene.remote_dir,
            &["for-each-ref", "--format=%(objectname)", LANDING],
        )
        .lines()
        .next()
        .map(str::to_owned)
}

/// Where the scene's landing branch is.
const LANDING: &str = "refs/heads/landing/age/test";

/// What git names the commit before a ref was made.
const NO_COMMIT: &str = "0000000000000000000000000000000000000000";

/// The files each push to the landing branch added, one count a push, in
/// the order they came; a push taking the branch away adds none.
fn files_each_landing_added(scene: &ChainScene) -> Vec<usize> {
    let received = std::fs::read_to_string(scene.remote_dir.join("received")).unwrap();
    received
        .lines()
        .filter_map(
            |line| match line.split_whitespace().collect::<Vec<_>>()[..] {
                [old, new, reference] if reference == LANDING && new != NO_COMMIT => {
                    Some((old.to_owned(), new.to_owned()))
                }
                _ => None,
            },
        )
        .map(|(old, new)| {
            let added = if old == NO_COMMIT {
                scene.git_in(&scene.remote_dir, &["ls-tree", "-r", "--name-only", &new])
            } else {
                scene.git_in(
                    &scene.remote_dir,
                    &[
                        "diff-tree",
                        "-r",
                        "--name-only",
                        "--diff-filter=A",
                        &old,
                        &new,
                    ],
                )
            };
            added.lines().count()
        })
        .collect()
}

/// Have the remote keep every push's pack as it came, rather than unpack
/// the small ones, so a test can read what each push carried.
fn keep_every_pack(scene: &ChainScene) {
    scene.git_in(&scene.remote_dir, &["config", "receive.unpackLimit", "1"]);
    scene.git_in(&scene.remote_dir, &["config", "gc.auto", "0"]);
}

/// How many of `commit`'s bundle pieces came again in the push that
/// carried it to the remote; its other files, a new chain's key among
/// them, go with it.
fn pieces_pushed_with(scene: &ChainScene, commit: &str) -> usize {
    bundles_pushed_with(scene, commit, commit)
}

/// How many of the bundles `whose` holds came in the push that carried
/// `commit` to the remote.
fn bundles_pushed_with(scene: &ChainScene, commit: &str, whose: &str) -> usize {
    let pieces: Vec<String> = scene
        .git(&["ls-tree", "-r", "--format=%(objectname)", whose, "bundles/"])
        .lines()
        .map(str::to_owned)
        .collect();
    let packs = scene.remote_dir.join("objects/pack");
    let mut indexes: Vec<_> = std::fs::read_dir(&packs)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "idx"))
        .collect();
    indexes.sort();
    let objects = indexes
        .iter()
        .map(|index| {
            scene.git_in(
                &scene.remote_dir,
                &["verify-pack", "-v", index.to_str().unwrap()],
            )
        })
        .find(|listed| listed.lines().any(|line| line.starts_with(commit)))
        .unwrap_or_else(|| panic!("no pack the remote kept holds {commit}"));
    objects
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|object| pieces.iter().any(|piece| piece == object))
        .count()
}

/// Make the remote hang up partway through any push to the machine's own
/// branch, taking every other.
fn hang_up_on_the_machines_branch(hook: &std::path::Path) {
    remote_hook(
        hook,
        "if grep -q ' refs/heads/age/test$'; then kill -9 $PPID; fi",
    );
}

#[test]
fn test_a_checkpoint_heavier_than_a_piece_lands_a_piece_a_push() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    note_every_ref_moved(&scene);
    keep_every_pack(&scene);

    let outcome = scene.back_up(&remote).unwrap();

    assert_eq!(
        pieces_pushed_with(&scene, scene.git(&["rev-parse", CARRIER]).trim()),
        0,
        "the push moving the machine's branch carried pieces landed ahead again"
    );
    assert!(outcome.pushed, "{}", describe(&outcome));
    let pieces = checkpoint_pieces(&scene);
    assert!(pieces > 2, "the checkpoint is cut into {pieces} pieces");
    assert_eq!(
        moves_of(&scene, LANDING),
        pieces + 2,
        "a push for each piece, one standing the step on them, one taking the branch away"
    );
    assert_eq!(
        files_each_landing_added(&scene),
        [vec![1; pieces], vec![0]].concat(),
        "each push to the landing branch carries one piece, and the stand none"
    );
    assert_eq!(moves_of(&scene, "refs/heads/age/test"), 1);
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(
        (outcome.pieces_landed_ahead, outcome.pieces_ahead),
        (pieces, pieces)
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

/// A scene whose checkpoint is sealed and cut into pieces, none of them
/// pushed since someone was at the machine, who has now left; with the
/// remote the next run publishes to and what the pieces weigh together.
fn a_checkpoint_in_pieces_sealed_and_waiting() -> (ChainScene, Remote, u64) {
    let (scene, mark, remote) = a_checkpoint_in_pieces_with_someone_there();
    let held = scene.back_up(&remote).unwrap();
    assert!(held.waiting_for_away.is_some(), "{}", describe(&held));
    std::fs::remove_file(mark).unwrap();
    forget_the_pace(&scene);
    let weight = bundles_weight(&scene, CARRIER);
    (scene, once_sealed(&remote), weight)
}

#[test]
fn test_a_checkpoint_whose_pieces_just_fit_the_pace_waits_for_nothing() {
    let (scene, mut remote, weight) = a_checkpoint_in_pieces_sealed_and_waiting();
    remote.limits.pace = in_a_span(weight);

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    let pieces = checkpoint_pieces(&scene);
    assert!(pieces > 2, "the checkpoint is cut into {pieces} pieces");
    assert_eq!(outcome.paced, Duration::ZERO, "{outcome:?}");
}

#[test]
fn test_a_checkpoint_a_byte_past_its_pace_waits_before_its_last_piece() {
    let (scene, mut remote, weight) = a_checkpoint_in_pieces_sealed_and_waiting();
    remote.limits.pace = in_a_span(weight - 1);

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert!(
        outcome.push_time.is_some_and(|time| time >= SPAN),
        "the last piece went up before the first was a span old: {outcome:?}"
    );
}

#[test]
fn test_a_checkpoints_pieces_each_wait_their_turn_by_their_own_weight() {
    let (scene, mut remote, weight) = a_checkpoint_in_pieces_sealed_and_waiting();
    remote.limits.pace = UNPACED;

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    let pieces = checkpoint_pieces(&scene);
    let weights = kept_weights(&scene);
    // A push a piece, then the one standing the step on them, which
    // carries nothing the remote lacks.
    assert_eq!(weights.len(), pieces + 1, "{weights:?}");
    assert!(
        weights[..pieces].iter().all(|piece| *piece > 0),
        "{weights:?}"
    );
    assert_eq!(weights[pieces], 0, "{weights:?}");
    assert_eq!(weights.iter().sum::<u64>(), weight, "{weights:?}");
}

/// When a file was last written.
fn written_at(file: &std::path::Path) -> std::time::SystemTime {
    std::fs::metadata(file).unwrap().modified().unwrap()
}

#[test]
fn test_he_is_asked_after_once_a_piece_has_waited_its_turn_and_not_before() {
    let (scene, mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    std::fs::remove_file(&mark).unwrap();
    // Every piece waits for the one before it to be a span old, and the
    // first a whole span, for a push the run before was stopped in.
    remote.limits.pace = in_a_span(1);
    write(&kept_pace(&scene), "going 1\n");
    // No call is on, and each ask whether one is leaves a file.
    let asked = scene.root().join("asked");
    std::fs::create_dir(&asked).unwrap();
    remote.presence.call = ["sh", "-c", "mktemp \"$1/XXXXXX\" > /dev/null; exit 1", "sh"]
        .iter()
        .map(|word| (*word).to_owned())
        .chain([asked.to_string_lossy().into_owned()])
        .collect();
    // The first piece to land says when, and he is back as the second
    // does, so the run ends at its third ask.
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        &format!(
            "cat > /dev/null; echo >> landed\n\
             case $(($(wc -l < landed))) in 1) : > first-landed ;; 2) : > '{mark}' ;; esac",
            mark = mark.display()
        ),
    );

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.waiting_for_away.is_some(), "{}", describe(&outcome));
    assert_eq!(outcome.pieces_landed_ahead, 2, "{}", describe(&outcome));
    assert!(outcome.paced >= SPAN, "{outcome:?}");
    assert!(
        describe(&outcome).contains("; its pushes waited "),
        "{}",
        describe(&outcome)
    );
    let landed = written_at(&scene.remote_dir.join("first-landed"));
    // The second ask, whichever the first's file's time says of the
    // landing's: he is asked once a piece, before it goes.
    let mut asks: Vec<_> = std::fs::read_dir(&asked)
        .unwrap()
        .map(|ask| written_at(&ask.unwrap().path()))
        .collect();
    asks.sort();
    let next_ask = *asks.get(1).expect("an ask before the second piece");
    // Less a file's time's grain: asked before the wait, it would be
    // within moments of the landing.
    let grain = Duration::from_millis(100);
    assert!(
        next_ask.duration_since(landed).unwrap() + grain >= SPAN,
        "he was asked after {:?} after the first piece landed, before the second's turn came",
        next_ask.duration_since(landed)
    );
}

#[test]
fn test_a_push_and_its_second_try_each_wait_their_turn_by_the_bundles_weight() {
    let (scene, weight) = a_bundle_whose_push_goes_twice();
    let unpaced = scene.remote_with(|limits| limits.pace = UNPACED);

    let outcome = scene.back_up(&unpaced).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(kept_weights(&scene), [weight, weight]);
}

/// A scene whose chain started again out of reach, over a push no run
/// recorded, so its one bundle's first push is refused and goes again
/// over what the remote holds, as chain's own tests of it do; with what that
/// bundle weighs.
fn a_bundle_whose_push_goes_twice() -> (ChainScene, u64) {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    let before = scene.git(&["rev-parse", &format!("{CARRIER}^")]);
    scene.git(&["update-ref", PUSHED, before.trim()]);
    scene.change("Three");
    let nowhere = scene.remote_out_of_reach(|limits| limits.checkpoint_after = 1);
    scene.back_up(&nowhere).unwrap();
    forget_the_pace(&scene);
    let weight = bundles_weight(&scene, CARRIER);
    (scene, weight)
}

#[test]
fn test_a_push_and_its_second_try_that_just_fit_the_pace_wait_for_nothing() {
    let (scene, weight) = a_bundle_whose_push_goes_twice();
    let fits = scene.remote_with(|limits| limits.pace = in_a_span(2 * weight));

    let outcome = scene.back_up(&fits).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes, 1, "{}", describe(&outcome));
    assert_eq!(outcome.paced, Duration::ZERO, "{outcome:?}");
}

#[test]
fn test_a_push_tried_again_a_byte_past_the_pace_waits_its_turn_as_the_first_did() {
    let (scene, weight) = a_bundle_whose_push_goes_twice();
    let short = scene.remote_with(|limits| limits.pace = in_a_span(2 * weight - 1));

    let outcome = scene.back_up(&short).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes, 1, "{}", describe(&outcome));
    assert!(
        outcome.push_time.is_some_and(|time| time >= SPAN),
        "the second try began before the first was a span old: {outcome:?}"
    );
}

#[test]
fn test_a_checkpoint_in_pieces_to_a_remote_that_lost_the_chain_carries_none_of_the_old() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    let old = scene.git(&["rev-parse", PUSHED]).trim().to_owned();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "-d", "refs/heads/age/test"],
    );
    keep_every_pack(&scene);

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    let carrier = scene.git(&["rev-parse", CARRIER]).trim().to_owned();
    assert_eq!(
        bundles_pushed_with(&scene, &carrier, &old),
        0,
        "a checkpoint, which needs nothing of the chain it starts again from, carried it"
    );
    assert_eq!(pieces_pushed_with(&scene, &carrier), 0);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_checkpoint_dropped_partway_keeps_the_old_chain_and_resumes_from_its_pieces() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    let before = scene.chain_tips()[0].clone();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);

    let partway = scene.back_up(&remote).unwrap();

    assert!(!partway.pushed, "{}", describe(&partway));
    assert!(partway.unreachable, "{}", describe(&partway));
    assert_eq!(partway.pieces_landed_ahead, 1, "{}", describe(&partway));
    assert!(
        describe(&partway).contains(&format!(
            "1 of {} pieces landed ahead",
            checkpoint_pieces(&scene)
        )),
        "{}",
        describe(&partway)
    );
    assert_eq!(scene.chain_tips()[0], before, "the old chain stays whole");
    assert!(
        landing_on_remote(&scene).is_some(),
        "a checkpoint dropped partway left no landing on the remote to resume from"
    );
    std::fs::remove_file(&hook).unwrap();
    note_every_ref_moved(&scene);
    keep_every_pack(&scene);
    // A later run has its own clock, which mustn't change what it lands.
    let later = "@2000000000 +0000";
    let tools = scene
        .tools
        .with("GIT_AUTHOR_DATE", later)
        .with("GIT_COMMITTER_DATE", later);

    let rest = scene.back_up_by(&tools, &remote).unwrap();

    assert!(rest.pushed, "{}", describe(&rest));
    let pieces = checkpoint_pieces(&scene);
    assert_eq!(
        moves_of(&scene, LANDING),
        pieces + 1,
        "every piece but the one that landed, the stand, then taking the branch away"
    );
    assert_eq!(
        files_each_landing_added(&scene),
        [vec![1; pieces - 1], vec![0]].concat(),
        "the run takes up after the piece landed, sending none of it again"
    );
    assert_eq!(
        pieces_pushed_with(&scene, scene.git(&["rev-parse", CARRIER]).trim()),
        0,
        "the push moving the machine's branch carried pieces landed ahead again"
    );
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), partway.commit);
}

#[test]
fn test_a_landing_branch_an_earlier_checkpoint_left_is_landed_over() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    let stale = scene.chain_tips()[0].clone();
    scene.git_in(&scene.remote_dir, &["update-ref", LANDING, &stale]);
    note_every_ref_moved(&scene);

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(
        moves_of(&scene, LANDING),
        checkpoint_pieces(&scene) + 2,
        "every piece landed over the stale tip, the stand, then the branch taken away"
    );
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_pieces_all_landed_before_the_branch_push_dropped_are_never_sent_again() {
    let (scene, remote) = a_checkpoint_in_pieces_ahead();
    let before = scene.chain_tips()[0].clone();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_the_machines_branch(&hook);

    let dropped = scene.back_up(&remote).unwrap();

    assert!(!dropped.pushed, "{}", describe(&dropped));
    let pieces = checkpoint_pieces(&scene);
    assert_eq!(
        dropped.pieces_landed_ahead,
        pieces,
        "{}",
        describe(&dropped)
    );
    assert_eq!(scene.chain_tips()[0], before, "the old chain stays whole");
    std::fs::remove_file(&hook).unwrap();
    note_every_ref_moved(&scene);
    keep_every_pack(&scene);

    let rest = scene.back_up(&remote).unwrap();

    assert!(rest.pushed, "{}", describe(&rest));
    assert_eq!(
        pieces_pushed_with(&scene, scene.git(&["rev-parse", CARRIER]).trim()),
        0,
        "the push moving the machine's branch carried pieces landed ahead again"
    );
    assert_eq!(
        moves_of(&scene, LANDING),
        2,
        "once to stand the step on the pieces, once taking the branch away"
    );
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), dropped.commit);
}

#[test]
fn test_a_catch_up_finding_a_later_bundle_landed_never_moves_the_remote_back() {
    let scene = two_bundles_behind();
    let carrier = scene.git(&["rev-parse", CARRIER]);
    scene.git(&[
        "push",
        "--quiet",
        &scene.remote.url,
        &format!("{}:refs/heads/age/test", carrier.trim()),
    ]);

    let caught_up = scene.back_up(&scene.remote).unwrap();

    assert!(caught_up.pushed, "{}", describe(&caught_up));
    assert_eq!(
        scene
            .git_in(&scene.remote_dir, &["rev-parse", "age/test"])
            .trim(),
        carrier.trim()
    );
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER])
    );
}

#[test]
fn test_a_first_run_waits_for_the_remote_rather_than_starting_a_second_chain() {
    let scene = ChainScene::new();

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.commit, None);
    assert!(
        outcome
            .refused
            .as_deref()
            .unwrap_or("")
            .contains("can't tell whether age/test holds a chain"),
        "{}",
        describe(&outcome)
    );
}

#[test]
fn test_leaves_the_rest_of_the_remote_alone() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let other = scene.root().join("other.git");
    scene
        .tools
        .tool("git")
        .args(["init", "--quiet", "--bare"])
        .arg(&other)
        .output()
        .unwrap();
    let empty = Repository::new(&other, &scene.tools)
        .command(["mktree"])
        .input(Vec::new())
        .text()
        .unwrap();
    let master = scene.git_in(&other, &["commit-tree", empty.trim(), "-m", "gcrypt's"]);
    let master = master.trim();
    scene.git_in(
        &other,
        &[
            "push",
            "--quiet",
            &scene.remote.url,
            &format!("{master}:refs/heads/master"),
        ],
    );

    scene.back_up(&scene.remote).unwrap();

    assert_eq!(
        scene
            .git_in(&scene.remote_dir, &["rev-parse", "master"])
            .trim(),
        master
    );
}

#[test]
fn test_records_a_push_that_landed_with_nothing_new_since() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    let before = scene.git(&["rev-parse", &format!("{CARRIER}^")]);
    scene.git(&["update-ref", PUSHED, before.trim()]);

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER])
    );
    assert_eq!(outcome.push_bytes, 0, "{}", describe(&outcome));
    assert!(!outcome.push_unsure, "{}", describe(&outcome));
}

#[test]
fn test_a_push_that_landed_but_lost_its_answer_weighs_at_most_what_it_carried() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    hang_up_on_every_push(&scene.remote_dir.join("hooks/post-receive"));
    scene.change("Two, over a link that drops once it's there");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    let second = u64::try_from(scene.remote_file("bundles/000002.bundle.age").len()).unwrap();
    assert_eq!(outcome.push_bytes, second, "{}", describe(&outcome));
    assert!(outcome.push_unsure, "{}", describe(&outcome));
}

#[test]
fn test_a_failed_push_to_a_remote_that_lost_the_chain_weighs_the_step_it_tried() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "-d", "refs/heads/age/test"],
    );
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_every_push(&hook);
    scene.change("Two, over a link that drops");

    let failed = scene.back_up(&scene.remote).unwrap();
    std::fs::remove_file(&hook).unwrap();
    scene.back_up(&scene.remote).unwrap();

    assert!(!failed.pushed, "{}", describe(&failed));
    let first = u64::try_from(scene.remote_file("bundles/000001.bundle.age").len()).unwrap();
    assert_eq!(failed.push_bytes, first, "{}", describe(&failed));
}

#[test]
fn test_a_checkpoint_never_overwrites_another_machines_chain() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene
        .back_up_into(&scene.root().join("twin.git"), &scene.remote)
        .unwrap();
    let theirs = scene.chain_tips()[0].clone();
    scene.change("Three");

    let outcome = scene
        .back_up(&scene.remote_with(|limits| limits.checkpoint_after = 1))
        .unwrap();

    assert_left_to_another_machine(&outcome);
    assert_eq!(scene.chain_tips()[0], theirs);
}

#[test]
fn test_commits_without_a_signature_whatever_git_is_set_to_sign_with() {
    let scene = ChainScene::new();
    scene.bare_remote();
    write(
        &scene.gitconfig,
        "[user]\n\tname = Test\n\temail = test@example.com\n[commit]\n\tgpgSign = true\n[gpg]\n\tprogram = false\n",
    );

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    for reference in ["main", CARRIER] {
        let commit = scene.git(&["cat-file", "commit", reference]);
        assert!(!commit.contains("gpgsig"), "{commit}");
    }
}

#[test]
fn test_carries_on_from_a_push_a_run_did_not_live_to_record() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    let landed = scene.back_up(&scene.remote).unwrap();
    let before = scene.git(&["rev-parse", &format!("{CARRIER}^")]);
    scene.git(&["update-ref", PUSHED, before.trim()]);
    scene.change("Three");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
    assert_ne!(outcome.commit, landed.commit);
}

#[test]
fn test_a_new_empty_remote_is_given_the_whole_chain() {
    // As after the old remote is lost: this machine pushed to it last, so
    // it expects the branch it left there, which the new one doesn't have.
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.remote_dir = scene.root().join("new-remote.git");
    scene.bare_remote();
    scene.remote.url = scene.remote_dir.to_string_lossy().into_owned();
    scene.change("Two");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(
        scene.published(),
        ["bundles/000001.bundle.age", "bundles/000002.bundle.age"]
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

/// Point the scene at a new, empty remote that keeps each push's pack
/// apart, as after the old remote is lost.
fn a_new_empty_remote(scene: &mut ChainScene) {
    scene.remote_dir = scene.root().join("new-remote.git");
    scene.bare_remote();
    scene.remote.url = scene.remote_dir.to_string_lossy().into_owned();
    keep_every_pack(scene);
}

/// A scene with two bundles pushed, and the carrier its first went up at,
/// as git says it.
fn two_bundles_pushed() -> (ChainScene, String) {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let first = scene.git(&["rev-parse", CARRIER]);
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    (scene, first)
}

/// A scene whose chain, one bundle cut in pieces, was pushed to a remote
/// since lost, and the new empty remote the next run publishes to, cutting
/// pieces as small.
fn a_chain_in_pieces_owed_to_a_new_remote() -> (ChainScene, Remote) {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    let pieces = |scene: &ChainScene| scene.remote_with(|limits| limits.piece_size = SMALL_PIECE);
    scene.back_up(&pieces(&scene)).unwrap();
    assert!(
        checkpoint_pieces(&scene) > 1,
        "the scene's bundle is cut in pieces"
    );
    a_new_empty_remote(&mut scene);
    let remote = pieces(&scene);
    (scene, remote)
}

/// The same, with someone at the machine from now on, whom the new remote
/// reads as there.
fn a_chain_in_pieces_owed_to_a_new_remote_with_someone_there() -> (ChainScene, Remote) {
    let (scene, mut remote) = a_chain_in_pieces_owed_to_a_new_remote();
    let (_mark, presence) = scene.someone_at_the_machine();
    remote.presence = presence;
    (scene, remote)
}

/// The chain as `opened` carries on from `before`: its head is the commit
/// `after` made, whose parent is the one `before` made.
#[track_caller]
fn assert_carries_on(scene: &ChainScene, opened: &Repository, before: &Outcome, after: &Outcome) {
    assert_eq!(
        opened.head().unwrap(),
        after.commit,
        "the chain's head is not the commit the run after made"
    );
    let commit = after.commit.as_deref().unwrap();
    assert_eq!(
        scene
            .git_in(opened.git_dir(), &["rev-parse", &format!("{commit}^")])
            .trim(),
        before.commit.as_deref().unwrap(),
        "that commit's parent is not the one the run before made"
    );
}

/// The most of the carrier's bundle files any one push to the remote
/// carried.
fn most_bundles_in_one_push(scene: &ChainScene) -> usize {
    let bundles: Vec<String> = scene
        .git(&[
            "ls-tree",
            "-r",
            "--format=%(objectname)",
            CARRIER,
            "bundles/",
        ])
        .lines()
        .map(str::to_owned)
        .collect();
    std::fs::read_dir(scene.remote_dir.join("objects/pack"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "idx"))
        .map(|index| {
            scene
                .git_in(
                    &scene.remote_dir,
                    &["verify-pack", "-v", index.to_str().unwrap()],
                )
                .lines()
                .filter_map(|line| line.split_whitespace().next())
                .filter(|object| bundles.iter().any(|bundle| bundle == object))
                .count()
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn test_a_new_empty_remote_is_given_the_chain_a_bundle_a_push() {
    // A remote may refuse a push over 32 MiB, and a chain since its checkpoint
    // weighs a gigabyte, so one push of all of it never lands there.
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    scene.change("Three");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(scene.published().len(), 3);
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(
        (outcome.pushes, outcome.pushes_landed),
        (3, 3),
        "{}",
        describe(&outcome)
    );
    assert_eq!(
        outcome.push_bytes,
        published_weight(&scene),
        "{}",
        describe(&outcome)
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

/// A scene whose chain is a checkpoint in pieces, pushed to a remote since
/// lost, with the new empty remote the next run publishes to: one that
/// takes the checkpoint as too heavy for one push, and a bundle after it
/// as not.
fn a_checkpoint_in_pieces_and_a_new_empty_remote() -> (ChainScene, Remote) {
    let (mut scene, checkpointing) = a_checkpoint_in_pieces_ahead();
    scene.back_up(&checkpointing).unwrap();
    let weight: u64 = scene
        .git(&[
            "ls-tree",
            "-r",
            "--format=%(objectsize)",
            CARRIER,
            "bundles/",
        ])
        .lines()
        .map(|size| size.parse::<u64>().unwrap())
        .sum();
    a_new_empty_remote(&mut scene);
    let remote = scene.remote_with(|limits| limits.piece_size = weight - 1);
    (scene, remote)
}

#[test]
fn test_a_new_empty_remote_is_given_a_chains_checkpoint_a_piece_a_push() {
    let (scene, remote) = a_checkpoint_in_pieces_and_a_new_empty_remote();
    let pieces = checkpoint_pieces(&scene);
    scene.change("Three, after the checkpoint");

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert!(pieces > 1, "the checkpoint is cut into {pieces} pieces");
    assert_eq!(checkpoint_pieces(&scene), pieces + 1, "the bundle is whole");
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(
        (outcome.pushes, outcome.pushes_landed),
        (2, 2),
        "{}",
        describe(&outcome)
    );
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_new_empty_remotes_checkpoint_waits_while_someone_is_at_the_machine() {
    let (scene, mut remote) = a_checkpoint_in_pieces_and_a_new_empty_remote();
    let pieces = checkpoint_pieces(&scene);
    let (mark, presence) = scene.someone_at_the_machine();
    remote.presence = presence;
    scene.change("Three, after the checkpoint");

    let waiting = scene.back_up(&remote).unwrap();

    assert!(!waiting.pushed, "{}", describe(&waiting));
    assert_eq!(waiting.publish_error, None, "{}", describe(&waiting));
    assert_eq!(
        waiting.waiting_for_away.as_ref().map(|waits| waits.bundles),
        Some(2),
        "{}",
        describe(&waiting)
    );
    assert_eq!(
        (waiting.pieces_landed_ahead, waiting.pieces_ahead),
        (0, pieces),
        "{}",
        describe(&waiting)
    );
    assert!(!scene.on_remote(), "the new remote was given a branch");
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(waiting.runs_held, Some(Held { runs: 1, most: 24 }));

    // The next run finds the remote without the branch as the first did,
    // and holds the same checkpoint, so its count goes on.
    let still = scene.back_up(&remote).unwrap();

    assert_eq!(still.runs_held, Some(Held { runs: 2, most: 24 }));
    assert!(!scene.on_remote(), "the new remote was given a branch");

    std::fs::remove_file(mark).unwrap();
    let landed = scene.back_up(&remote).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!((landed.pushes_landed, landed.pushes), (2, 2));
    assert_eq!(landed.waiting_for_away, None, "{}", describe(&landed));
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), waiting.commit);
}

#[test]
fn test_a_run_says_the_remote_held_less_than_it_last_pushed() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");

    let usual = scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    scene.change("Three");
    let moved = scene.back_up(&scene.remote).unwrap();

    assert_eq!(usual.pushes_over, PushesOver::WhatWasLastPushed);
    assert!(
        !describe(&usual).contains("held less"),
        "{}",
        describe(&usual)
    );
    assert_eq!(moved.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert!(
        describe(&moved).contains("the remote held less of the chain"),
        "{}",
        describe(&moved)
    );
}

#[test]
fn test_a_chain_going_up_to_a_new_empty_remote_carries_on_where_a_drop_left_it() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);
    scene.change("Three");

    let partway = scene.back_up(&scene.remote).unwrap();

    assert!(!partway.pushed, "{}", describe(&partway));
    assert!(partway.unreachable, "{}", describe(&partway));
    assert_eq!((partway.pushes_landed, partway.pushes), (1, 3));
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", &format!("{CARRIER}~2")]),
        "the record names the one step the new remote holds"
    );
    std::fs::remove_file(&hook).unwrap();

    let rest = scene.back_up(&scene.remote).unwrap();

    assert!(rest.pushed, "{}", describe(&rest));
    assert_eq!(rest.pushes_over, PushesOver::WhatWasLastPushed);
    assert_eq!((rest.pushes_landed, rest.pushes), (2, 2));
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(scene.opened().head().unwrap(), partway.commit);

    // The run that made the chain up never saw the remote holding less,
    // and the remote is owed nothing after it all the same.
    let unasked = unable_to_ask(&scene, &scene.remote);

    assert!(!unasked.unreachable, "{}", describe(&unasked));
    assert!(unasked.remote_note.is_some(), "{}", describe(&unasked));
}

#[test]
fn test_a_heavy_bundle_sealed_since_waits_its_turn_behind_a_lost_chain() {
    // Found by a refused push, the loss came after the newest bundle's
    // pieces had landed ahead, and the chain's first then landed over them:
    // every run sent the newest again and kept none of the first's.
    let (scene, remote) = a_chain_in_pieces_owed_to_a_new_remote();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);
    scene.change("Two, heavy too");

    let partway = scene.back_up(&remote).unwrap();

    let first: Vec<String> = scene
        .git(&[
            "ls-tree",
            "-r",
            "--name-only",
            &format!("{CARRIER}^"),
            "bundles/",
        ])
        .lines()
        .map(str::to_owned)
        .collect();
    assert!(first.len() > 1, "the first bundle is cut into {first:?}");
    assert!(partway.unreachable, "{}", describe(&partway));
    assert_eq!(
        (partway.pieces_landed_ahead, partway.pieces_ahead),
        (1, first.len()),
        "{}",
        describe(&partway)
    );
    std::fs::remove_file(&hook).unwrap();
    note_every_ref_moved(&scene);

    let rest = scene.back_up(&remote).unwrap();

    assert!(rest.pushed, "{}", describe(&rest));
    assert_eq!(
        files_each_landing_added(&scene).iter().sum::<usize>(),
        checkpoint_pieces(&scene) - 1,
        "every piece of both bundles but the one that landed, each once"
    );
    assert_eq!(landing_on_remote(&scene), None);
    assert_eq!(scene.opened().head().unwrap(), partway.commit);
}

#[test]
fn test_a_remote_gone_back_along_the_chain_is_sent_what_it_lacks_a_bundle_a_push() {
    // As when a push landed that the run died before recording, on a
    // remote the chain was going up to from its start.
    let (scene, first) = two_bundles_pushed();
    scene.change("Three");
    scene.back_up(&scene.remote).unwrap();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "refs/heads/age/test", first.trim()],
    );
    keep_every_pack(&scene);
    scene.change("Four");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((outcome.pushes_landed, outcome.pushes), (3, 3));
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(scene.published().len(), 4);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_branch_that_leaves_the_remote_mid_run_ends_the_run_and_the_next_starts_over() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    let hook = scene.remote_dir.join("hooks/post-receive");
    remote_hook(&hook, "git update-ref -d refs/heads/age/test");
    scene.change("Two");

    let left = scene.back_up(&scene.remote).unwrap();

    assert!(!left.pushed, "{}", describe(&left));
    assert!(!left.unreachable, "{}", describe(&left));
    assert!(
        left.publish_error
            .as_deref()
            .unwrap_or("")
            .contains("holds less on the remote"),
        "{}",
        describe(&left)
    );
    assert_eq!((left.pushes_landed, left.pushes), (1, 2));
    assert!(!scene.on_remote(), "the hook left the branch");
    std::fs::remove_file(&hook).unwrap();

    let again = scene.back_up(&scene.remote).unwrap();

    assert!(again.pushed, "{}", describe(&again));
    assert_eq!((again.pushes_landed, again.pushes), (2, 2));
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(scene.opened().head().unwrap(), left.commit);
}

#[test]
fn test_a_branch_gone_back_along_the_chain_mid_run_ends_the_run_rather_than_send_the_gap() {
    let scene = two_bundles_behind();
    let first = scene.chain_tips()[0].clone();
    let hook = scene.remote_dir.join("hooks/post-receive");
    remote_hook(
        &hook,
        &format!("git update-ref refs/heads/age/test {first}"),
    );
    keep_every_pack(&scene);
    scene.change("Three");

    let back = scene.back_up(&scene.remote).unwrap();

    assert!(!back.pushed, "{}", describe(&back));
    assert!(
        back.publish_error
            .as_deref()
            .unwrap_or("")
            .contains("holds less on the remote"),
        "{}",
        describe(&back)
    );
    assert_eq!((back.pushes_landed, back.pushes), (1, 3));
    assert_eq!(scene.chain_tips()[0], first, "the hook put the branch back");
    std::fs::remove_file(&hook).unwrap();

    let again = scene.back_up(&scene.remote).unwrap();

    assert!(again.pushed, "{}", describe(&again));
    assert_eq!(again.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((again.pushes_landed, again.pushes), (3, 3));
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(scene.opened().head().unwrap(), back.commit);
}

#[test]
fn test_a_checkpoint_goes_up_over_a_remote_gone_back_along_the_chain_it_replaces() {
    let (scene, first) = two_bundles_pushed();
    let old = scene.git(&["rev-parse", CARRIER]).trim().to_owned();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "refs/heads/age/test", first.trim()],
    );
    keep_every_pack(&scene);
    scene.change("Three, a checkpoint");

    let outcome = scene
        .back_up(&scene.remote_with(|limits| limits.checkpoint_after = 1))
        .unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((outcome.pushes_landed, outcome.pushes), (1, 1));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    let carrier = scene.git(&["rev-parse", CARRIER]).trim().to_owned();
    assert_eq!(
        bundles_pushed_with(&scene, &carrier, &old),
        0,
        "the checkpoint carried the chain it starts again from"
    );
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_machine_with_nothing_new_sends_its_chain_to_a_remote_that_lost_it() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    let before = scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert_eq!(outcome.commit, None);
    assert_eq!(outcome.sealed, None);
    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((outcome.pushes_landed, outcome.pushes), (2, 2));
    assert_eq!(most_bundles_in_one_push(&scene), 1);
    assert_eq!(scene.opened().head().unwrap(), before.commit);
}

#[test]
fn test_a_branch_named_to_end_in_the_machines_does_not_answer_for_it() {
    // On a repository others can push to: git lists every ref whose name
    // ends in the one asked for, and this one sorts ahead of the machine's.
    let (scene, first) = two_bundles_pushed();
    scene.git_in(
        &scene.remote_dir,
        &[
            "update-ref",
            "refs/heads/0/refs/heads/age/test",
            first.trim(),
        ],
    );
    scene.change("Three");
    let listed = scene.git(&["ls-remote", &scene.remote.url, "refs/heads/age/test"]);
    assert!(
        listed.lines().count() == 2 && listed.lines().next().unwrap().contains("/0/"),
        "git lists the look-alike first: {listed}"
    );

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes_over, PushesOver::WhatWasLastPushed);
    assert_eq!((outcome.pushes_landed, outcome.pushes), (1, 1));
    assert_eq!(scene.published().len(), 3);
}

#[test]
fn test_a_look_alike_branch_alone_on_a_new_remote_reads_as_no_branch() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let first = scene.git(&["rev-parse", CARRIER]);
    a_new_empty_remote(&mut scene);
    let look_alike = "refs/heads/0/refs/heads/age/test";
    let theirs = scene.git_in(
        &scene.remote_dir,
        &["commit-tree", "-m", "Someone else's", EMPTY_TREE],
    );
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", look_alike, theirs.trim()],
    );
    scene.change("Two");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((outcome.pushes_landed, outcome.pushes), (2, 2));
    assert_eq!(scene.chain_tips().last(), Some(&first.trim().to_owned()));
    assert_eq!(
        scene.git_in(&scene.remote_dir, &["rev-parse", look_alike]),
        theirs,
        "the look-alike was moved"
    );
}

/// The tree git knows without being given it, which holds nothing.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

#[test]
fn test_a_run_with_nothing_new_and_a_remote_out_of_reach_fails_at_nothing_and_says_so() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let away = scene.root().join("away.git");
    std::fs::rename(&scene.remote_dir, &away).unwrap();

    let quiet = scene.back_up(&scene.remote).unwrap();

    assert_eq!(quiet.publish_error, None, "{}", describe(&quiet));
    assert!(!quiet.unreachable, "{}", describe(&quiet));
    assert!(!quiet.pushed, "{}", describe(&quiet));
    assert_eq!((quiet.pushes, quiet.push_time), (0, None));
    assert!(
        describe(&quiet).contains("nothing to push; couldn't ask the remote what it holds: "),
        "{}",
        describe(&quiet)
    );
}

#[test]
fn test_a_run_with_nothing_new_says_the_branch_holds_a_commit_it_did_not_push() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let theirs = scene.git_in(
        &scene.remote_dir,
        &["commit-tree", "-m", "Another machine's", EMPTY_TREE],
    );
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "refs/heads/age/test", theirs.trim()],
    );

    let quiet = scene.back_up(&scene.remote).unwrap();

    assert_eq!(quiet.publish_error, None, "{}", describe(&quiet));
    assert!(!quiet.pushed, "{}", describe(&quiet));
    assert_eq!(quiet.pushes, 0);
    assert!(
        describe(&quiet).contains("age/test on the remote holds a commit this machine didn't push"),
        "{}",
        describe(&quiet)
    );
    assert_eq!(scene.chain_tips()[0], theirs.trim(), "the branch was moved");
}

/// The scene's tools with a git whose first ls-remote fails and does
/// nothing, as a machine only just woken asks before its network is back.
fn a_git_whose_first_ask_fails(scene: &ChainScene) -> crate::run::Tools {
    a_git_off_the_network(scene, "asks-once-in-vain", "[ ! -e \"$asked\" ]", "false")
}

/// The scene's tools with a git whose first ls-remote answers and which
/// reaches nothing after it, as when Wi-Fi drops between a run's ask and
/// its push.
fn a_git_that_loses_the_network_once_asked(scene: &ChainScene) -> crate::run::Tools {
    a_git_off_the_network(scene, "asks-then-nothing", "[ -e \"$asked\" ]", "true")
}

/// The scene's tools with a stand-in for git that is off the network for
/// some calls: an ls-remote while `ask_fails` holds, a shell test that may
/// read `$asked`, the file the first ls-remote leaves, and a push while
/// `push_fails` does. A call off the network says what git says of a host
/// it can't find, and every other call is git's own.
fn a_git_off_the_network(
    scene: &ChainScene,
    name: &str,
    ask_fails: &str,
    push_fails: &str,
) -> crate::run::Tools {
    a_git_failing(
        scene,
        name,
        "echo 'fatal: unable to access the remote: Could not resolve host' >&2\n  exit 128",
        ask_fails,
        push_fails,
    )
}

/// What a git that hangs does, and how it fails should nothing end it.
const HANGS: &str = "sleep 600\n  exit 1";

/// The scene's tools with a git whose every ls-remote hangs, when `asks`
/// says so, or whose every push does, saying nothing, with a process of
/// its own running under it as git's helpers run under a push.
fn a_git_that_hangs(scene: &ChainScene, name: &str, asks: bool) -> crate::run::Tools {
    let (ask_fails, push_fails) = if asks {
        ("true", "false")
    } else {
        ("false", "true")
    };
    a_git_failing(scene, name, HANGS, ask_fails, push_fails)
}

/// The scene's tools with a git whose every push goes through and then
/// hangs before it says so, as one whose answer the remote cut short
/// after taking the push.
fn a_git_whose_push_lands_and_hangs(scene: &ChainScene) -> crate::run::Tools {
    a_git_failing(
        scene,
        "push-lands-and-hangs",
        &format!("\"$git\" \"$@\" > /dev/null 2>&1\n  {HANGS}"),
        "false",
        "true",
    )
}

/// The scene's tools with a stand-in for git that fails some calls by
/// running `fails`, shell lines that may run git's own as `"$git" "$@"`:
/// an ls-remote while `ask_fails` holds and a push while `push_fails`
/// does, as `a_git_off_the_network` says of them. Every other call is
/// git's own.
fn a_git_failing(
    scene: &ChainScene,
    name: &str,
    fails: &str,
    ask_fails: &str,
    push_fails: &str,
) -> crate::run::Tools {
    let path = std::env::var_os("PATH").expect("a PATH to find git on");
    let git = std::env::split_paths(&path)
        .map(|directory| directory.join("git"))
        .find(|git| git.is_file())
        .expect("git on the PATH");
    let stand_in = scene.root().join(name);
    std::fs::create_dir_all(&stand_in).unwrap();
    // Each stand-in made counts its asks from none, so a scene's second
    // run off the network is off the network too.
    let _ = std::fs::remove_file(stand_in.join("asked"));
    remote_hook(
        &stand_in.join("git"),
        &format!(
            "asked='{asked}'\ngit='{git}'\noff() {{\n  {fails}\n}}\nfor word; do\n  case \
             $word in\n    ls-remote)\n      if {ask_fails}; then : > \"$asked\"; off \"$@\"; \
             fi\n      : > \"$asked\"\n      ;;\n    push) if {push_fails}; then off \"$@\"; \
             fi ;;\n  esac\ndone\nexec \"$git\" \"$@\"",
            asked = stand_in.join("asked").display(),
            git = git.display(),
        ),
    );
    let mut places = vec![stand_in];
    places.extend(std::env::split_paths(&path));
    scene.tools.with(
        "PATH",
        std::env::join_paths(places).unwrap().to_str().unwrap(),
    )
}

#[test]
fn test_a_run_that_cannot_ask_the_remote_sends_it_nothing_and_counts_as_out_of_reach() {
    // With a heavy bundle to send, whose pieces would otherwise land ahead
    // on a remote that must take the chain before it first.
    let (scene, remote) = a_chain_in_pieces_owed_to_a_new_remote();
    note_every_ref_moved(&scene);
    scene.change("Two, heavy too");

    let unasked = unable_to_ask(&scene, &remote);

    assert!(!unasked.pushed, "{}", describe(&unasked));
    assert!(unasked.unreachable, "{}", describe(&unasked));
    assert!(
        unasked
            .publish_error
            .as_deref()
            .unwrap_or("")
            .starts_with("pushing: couldn't ask the remote what it holds: "),
        "{}",
        describe(&unasked)
    );
    assert_eq!(unasked.pieces_ahead, 0, "{}", describe(&unasked));
    assert_eq!(moves_of(&scene, LANDING), 0, "a piece landed unasked");
    assert!(!scene.on_remote(), "a push went up over a record unasked");

    let asked = scene.back_up(&remote).unwrap();

    assert!(asked.pushed, "{}", describe(&asked));
    assert_eq!((asked.pushes_landed, asked.pushes), (2, 2));
}

#[test]
fn test_a_push_that_loses_the_network_after_the_ask_counts_as_out_of_reach() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, as the network goes");

    let cut_off = scene
        .back_up_by(
            &a_git_that_loses_the_network_once_asked(&scene),
            &scene.remote,
        )
        .unwrap();

    assert!(!cut_off.pushed, "{}", describe(&cut_off));
    assert!(cut_off.unreachable, "{}", describe(&cut_off));
    assert!(
        cut_off
            .publish_error
            .as_deref()
            .unwrap_or("")
            .starts_with("pushing: fatal: unable to access the remote"),
        "{}",
        describe(&cut_off)
    );
    assert_eq!(cut_off.pushes_over, PushesOver::WhatWasLastPushed);
}

#[test]
fn test_a_push_that_hangs_is_ended_at_its_time_and_counts_as_out_of_reach() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, into a push that never ends");
    let remote = scene.remote_with(|limits| limits.push_ends_by = Duration::from_millis(100));

    let hung = scene
        .back_up_by(&a_git_that_hangs(&scene, "push-hangs", false), &remote)
        .unwrap();

    assert!(!hung.pushed, "{}", describe(&hung));
    assert!(hung.unreachable, "{}", describe(&hung));
    assert_eq!(
        hung.publish_error.as_deref(),
        Some("pushing: ended, still running after 0 s"),
        "{}",
        describe(&hung)
    );

    let after = scene.back_up(&scene.remote).unwrap();

    assert!(after.pushed, "{}", describe(&after));
    assert_eq!((after.pushes_landed, after.pushes), (1, 1));
}

#[test]
fn test_a_push_that_lands_and_then_hangs_is_found_landed_once_ended() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, into a push whose answer never comes");
    // Long enough for the push itself to land on a busy builder, and
    // what the test then waits out.
    let remote = scene.remote_with(|limits| limits.push_ends_by = Duration::from_secs(30));

    let hung = scene
        .back_up_by(&a_git_whose_push_lands_and_hangs(&scene), &remote)
        .unwrap();

    assert!(hung.pushed, "{}", describe(&hung));
    assert_eq!((hung.pushes_landed, hung.pushes), (1, 1));
    assert!(
        hung.push_unsure,
        "a push ended late was sure of what it carried: {}",
        describe(&hung)
    );
    assert_eq!(scene.opened().head().unwrap(), hung.commit);

    let after = scene.back_up(&scene.remote).unwrap();

    assert!(
        describe(&after).ends_with("nothing to push"),
        "{}",
        describe(&after)
    );
}

#[test]
fn test_an_ask_and_a_push_are_told_never_to_ask_at_the_terminal() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, with what git is told of asking");
    let says = "echo \"fatal: may ask: ${GIT_TERMINAL_PROMPT-yes}\" >&2\n  exit 128";

    for (name, ask_fails, push_fails, said) in [
        (
            "ask-says",
            "true",
            "false",
            "pushing: couldn't ask the remote what it holds: fatal: may ask: 0",
        ),
        ("push-says", "false", "true", "pushing: fatal: may ask: 0"),
    ] {
        let told = scene
            .back_up_by(
                &a_git_failing(&scene, name, says, ask_fails, push_fails),
                &scene.remote,
            )
            .unwrap();

        assert_eq!(
            told.publish_error.as_deref(),
            Some(said),
            "{}",
            describe(&told)
        );
    }
}

#[test]
fn test_an_ask_that_hangs_is_ended_at_its_time_and_counts_as_out_of_reach() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, into an ask that never ends");
    let remote = scene.remote_with(|limits| limits.ask_ends_by = Duration::from_millis(100));

    let hung = scene
        .back_up_by(&a_git_that_hangs(&scene, "ask-hangs", true), &remote)
        .unwrap();

    assert!(!hung.pushed, "{}", describe(&hung));
    assert!(hung.unreachable, "{}", describe(&hung));
    assert_eq!(
        hung.publish_error.as_deref(),
        Some("pushing: couldn't ask the remote what it holds: ended, still running after 0 s"),
        "{}",
        describe(&hung)
    );
}

#[test]
fn test_a_chain_still_owed_to_a_new_remote_is_not_nothing_new_to_a_run_that_cannot_ask() {
    // The record said the old remote held it all, so a run that couldn't
    // ask read nothing new to send and ended as a success, though the run
    // before it had found the new remote holding none of the chain.
    let (scene, remote) = a_chain_in_pieces_owed_to_a_new_remote_with_someone_there();

    let waits = scene.back_up(&remote).unwrap();

    assert_eq!(waits.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert!(waits.waiting_for_away.is_some(), "{}", describe(&waits));
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER]),
        "what was pushed moves only as a push lands"
    );

    let unasked = unable_to_ask(&scene, &remote);

    assert!(unasked.unreachable, "{}", describe(&unasked));
    assert_could_not_ask(&unasked);
    assert_eq!(unasked.remote_note, None, "{}", describe(&unasked));
}

/// A run whose first ask of the remote fails, as on a machine off the
/// network.
fn unable_to_ask(scene: &ChainScene, remote: &Remote) -> Outcome {
    scene
        .back_up_by(&a_git_whose_first_ask_fails(scene), remote)
        .unwrap()
}

/// The run failed for the one reason that it couldn't ask the remote what
/// it holds of the chain, and not at a push or at a landing branch.
fn assert_could_not_ask(outcome: &Outcome) {
    assert!(
        outcome
            .publish_error
            .as_deref()
            .unwrap_or("")
            .starts_with("pushing: couldn't ask the remote what it holds"),
        "{}",
        describe(outcome)
    );
}

#[test]
fn test_a_chain_whose_first_push_failed_is_still_owed_to_a_run_that_cannot_ask() {
    // No heavy step, so nothing but the ask stands between the second run
    // and a push: it must fail at the ask.
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_every_push(&hook);

    let dropped = scene.back_up(&scene.remote).unwrap();

    assert_eq!(dropped.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((dropped.pushes_landed, dropped.pushes), (0, 1));
    std::fs::remove_file(&hook).unwrap();

    // Two hours off the network in a row: the first leaves the chain owed.
    for _hour in 0..2 {
        let unasked = unable_to_ask(&scene, &scene.remote);

        assert!(unasked.unreachable, "{}", describe(&unasked));
        assert_could_not_ask(&unasked);
        assert!(
            describe(&unasked).contains("it was last found holding less of the chain"),
            "{}",
            describe(&unasked)
        );
    }
    assert_eq!(
        scene.git_in(&scene.remote_dir, &["for-each-ref"]),
        "",
        "nothing went up"
    );
}

#[test]
fn test_a_remote_gone_back_along_the_chain_leaves_what_was_pushed_until_a_push_lands() {
    // What was pushed moved back to what the remote held, which the
    // notice read as bundles landing in the hour the remote lost them.
    let (scene, first) = two_bundles_pushed();
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "refs/heads/age/test", first.trim()],
    );
    hang_up_on_every_push(&scene.remote_dir.join("hooks/pre-receive"));

    let dropped = scene.back_up(&scene.remote).unwrap();

    assert_eq!(dropped.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert_eq!((dropped.pushes_landed, dropped.pushes), (0, 1));
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER]),
        "what was pushed moves only as a push lands"
    );

    let unasked = unable_to_ask(&scene, &scene.remote);

    assert!(unasked.unreachable, "{}", describe(&unasked));
    assert_could_not_ask(&unasked);
}

#[test]
fn test_a_branch_holding_anothers_commit_while_the_chain_is_owed_is_refused() {
    // With nothing new this read as nothing to push, though the remote
    // held none of the chain.
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_on_every_push(&hook);
    scene.back_up(&scene.remote).unwrap();
    std::fs::remove_file(&hook).unwrap();
    let theirs = scene.git_in(
        &scene.remote_dir,
        &["commit-tree", "-m", "Another machine's", EMPTY_TREE],
    );
    scene.git_in(
        &scene.remote_dir,
        &["update-ref", "refs/heads/age/test", theirs.trim()],
    );

    let refused = scene.back_up(&scene.remote).unwrap();

    assert!(!refused.pushed, "{}", describe(&refused));
    assert!(!refused.unreachable, "{}", describe(&refused));
    assert_eq!(refused.remote_note, None, "{}", describe(&refused));
    assert!(
        refused.publish_error.as_deref().unwrap_or("").ends_with(
            "holds a commit this machine didn't push, and it was last found holding less of \
             the chain"
        ),
        "{}",
        describe(&refused)
    );
    assert_eq!(scene.chain_tips()[0], theirs.trim(), "the branch was moved");
}

#[test]
fn test_a_remote_sent_the_chain_it_lacked_is_owed_nothing_by_a_run_that_cannot_ask() {
    let mut scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    a_new_empty_remote(&mut scene);
    let made_up = scene.back_up(&scene.remote).unwrap();
    assert_eq!(made_up.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert!(made_up.pushed, "{}", describe(&made_up));

    let unasked = unable_to_ask(&scene, &scene.remote);

    assert!(!unasked.unreachable, "{}", describe(&unasked));
    assert_eq!(unasked.publish_error, None, "{}", describe(&unasked));
    assert!(unasked.remote_note.is_some(), "{}", describe(&unasked));
}

#[test]
fn test_a_machine_pointed_back_at_the_remote_that_holds_its_chain_owes_it_nothing() {
    // As when a move to a new remote is undone before the chain went up:
    // the old remote holds all of it, and is asked rather than sent it.
    let mut scene = ChainScene::new();
    scene.bare_remote();
    let pieces = |scene: &ChainScene| scene.remote_with(|limits| limits.piece_size = SMALL_PIECE);
    scene.back_up(&pieces(&scene)).unwrap();
    let old = (scene.remote_dir.clone(), scene.remote.url.clone());
    a_new_empty_remote(&mut scene);
    let mut new = pieces(&scene);
    let (_mark, presence) = scene.someone_at_the_machine();
    new.presence = presence.clone();
    let waits = scene.back_up(&new).unwrap();
    assert_eq!(waits.pushes_over, PushesOver::WhatTheRemoteHeld);
    assert!(waits.waiting_for_away.is_some(), "{}", describe(&waits));
    (scene.remote_dir, scene.remote.url) = old;
    let mut back = pieces(&scene);
    back.presence = presence;

    let asked = scene.back_up(&back).unwrap();

    assert_eq!(asked.pushes, 0, "{}", describe(&asked));
    assert_eq!(asked.waiting_for_away, None, "{}", describe(&asked));
    assert!(
        describe(&asked).ends_with("nothing to push"),
        "{}",
        describe(&asked)
    );

    let unasked = unable_to_ask(&scene, &back);

    assert!(!unasked.unreachable, "{}", describe(&unasked));
    assert!(unasked.remote_note.is_some(), "{}", describe(&unasked));
}

#[test]
fn test_a_lost_chains_first_bundle_keeps_its_count_of_runs_held_behind_a_heavy_newer_one() {
    // Found by a refused push, the loss came after the newer bundle's own
    // turn at the landing branch, which forgot the first's count each run.
    let (scene, remote) = a_chain_in_pieces_owed_to_a_new_remote_with_someone_there();
    scene.change("Two, heavy too");

    let once = scene.back_up(&remote).unwrap();
    let twice = scene.back_up(&remote).unwrap();

    assert_eq!(once.runs_held, Some(Held { runs: 1, most: 24 }));
    assert_eq!(twice.runs_held, Some(Held { runs: 2, most: 24 }));
    let first = scene.git(&["rev-parse", &format!("{CARRIER}^")]);
    assert_eq!(
        held::runs(&Repository::new(&scene.repo, &scene.tools), first.trim()),
        2,
        "the count is of the chain's first bundle, which goes up first"
    );
    assert_eq!(twice.sent_after_waiting, None, "{}", describe(&twice));
    assert_eq!(landing_on_remote(&scene), None);
}

#[test]
fn test_a_rebuilt_machine_carries_on_its_chain() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let before = scene.back_up(&scene.remote).unwrap();
    scene.change("One, after the rebuild");
    let rebuilt = scene.root().join("rebuilt.git");

    let after = scene.back_up_into(&rebuilt, &scene.remote).unwrap();

    assert!(after.pushed, "{}", describe(&after));
    assert_eq!(after.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_carries_on(&scene, &scene.opened(), &before, &after);
}

#[test]
fn test_a_carried_on_chain_is_sealed_to_a_key_the_machine_makes_itself() {
    // Whoever can write the remote could leave a key.pub of their own
    // there, so a key taken from it never seals what comes after.
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let planted = scene.remote_file(CHAIN_RECIPIENT);
    scene.change("Two");

    scene
        .back_up_into(&scene.root().join("rebuilt.git"), &scene.remote)
        .unwrap();

    assert_ne!(scene.remote_file(CHAIN_RECIPIENT), planted);
    assert_eq!(scene.published().len(), 1);
}

#[test]
fn test_a_machine_with_a_new_key_carries_on_its_chain_through_a_yubikey() {
    // tagtest stands in for the YubiKey; the new machine's own key was
    // never one the chain was sealed to.
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut both = scene.remote.clone();
    both.recipients.push(TAG_RECIPIENT.to_owned());
    let before = scene.back_up(&both).unwrap();
    let (new, new_recipient) = age_key(&scene.tools, scene.root(), "new");
    let mut replaced = scene.remote.clone();
    replaced.recipients = vec![new_recipient, TAG_RECIPIENT.to_owned()];
    replaced.identities = vec![new.clone()];
    scene.change("Two");
    let rebuilt = scene.root().join("rebuilt.git");

    let refused = scene.back_up_into(&rebuilt, &replaced).unwrap();
    let after = back_up_with(
        &scene.tools,
        &scene.home.sources,
        &rebuilt,
        Some(&replaced),
        &Plugins::quiet(&["tagtest"]),
    )
    .unwrap();

    assert!(
        refused
            .refused
            .as_deref()
            .unwrap_or("")
            .contains("back-up --yubikey"),
        "{}",
        describe(&refused)
    );
    assert!(after.pushed, "{}", describe(&after));
    let opened = scene.open(&[&new], "n.git", &Plugins::none()).unwrap();
    assert_carries_on(&scene, &opened, &before, &after);
}

#[test]
fn test_a_rebuilt_machine_without_an_identity_refuses_rather_than_forking() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let (stranger, _) = age_key(&scene.tools, scene.root(), "stranger");
    let mut remote = scene.remote.clone();
    remote.identities = vec![stranger];

    let outcome = scene
        .back_up_into(&scene.root().join("rebuilt.git"), &remote)
        .unwrap();

    assert_eq!(outcome.commit, None);
    assert!(
        outcome
            .refused
            .as_deref()
            .unwrap_or("")
            .contains("can't carry on age/test"),
        "{}",
        describe(&outcome)
    );
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
}

#[test]
fn test_a_carry_on_that_fails_leaves_nothing_for_the_next_run_to_build_on() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let before = scene.back_up(&scene.remote).unwrap();
    let (stranger, _) = age_key(&scene.tools, scene.root(), "stranger");
    let rebuilt = scene.root().join("rebuilt.git");
    let mut strange = scene.remote.clone();
    strange.identities = vec![stranger];
    scene.back_up_into(&rebuilt, &strange).unwrap();

    let refs = scene.git_in(&rebuilt, &["for-each-ref", "--format=%(refname)"]);
    scene.change("One, after the rebuild");
    let after = scene.back_up_into(&rebuilt, &scene.remote).unwrap();

    assert_eq!(refs, "");
    assert!(after.pushed, "{}", describe(&after));
    assert_eq!(after.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    let opened = scene.opened();
    let head = opened.head().unwrap().unwrap();
    assert_eq!(
        scene
            .git_in(opened.git_dir(), &["rev-parse", &format!("{head}^")])
            .trim(),
        before.commit.unwrap()
    );
}

#[test]
fn test_refuses_a_history_of_its_own_when_the_branch_holds_another() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let elsewhere = scene.root().join("elsewhere.git");
    back_up_with(
        &scene.tools,
        &scene.home.sources,
        &elsewhere,
        None,
        &Plugins::none(),
    )
    .unwrap();

    let outcome = scene.back_up_into(&elsewhere, &scene.remote).unwrap();

    assert!(
        outcome
            .refused
            .as_deref()
            .unwrap_or("")
            .contains("age/test holds a chain this repository didn't seal"),
        "{}",
        describe(&outcome)
    );
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
}

#[test]
fn test_names_another_machine_writing_the_same_branch() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene
        .back_up_into(&scene.root().join("twin.git"), &scene.remote)
        .unwrap();
    scene.change("Three");

    let outcome = scene.back_up(&scene.remote).unwrap();

    assert!(!outcome.pushed, "{}", describe(&outcome));
    assert_eq!(
        outcome.publish_error.as_deref(),
        Some(
            "pushing: age/test has moved since this machine last pushed it, \
             so another machine is writing it"
        )
    );
    assert!(!outcome.unreachable, "{outcome:?}");
}

/// A scene whose next run starts the chain again from a checkpoint cut
/// into pieces though someone is at the machine, as a chain at its
/// longest does, with that someone's mark and the remote the run
/// publishes to.
fn a_checkpoint_in_pieces_with_someone_there() -> (ChainScene, std::path::PathBuf, Remote) {
    let (scene, mut remote) = a_checkpoint_in_pieces_ahead();
    remote.limits.checkpoint_by = 1;
    let (mark, presence) = scene.someone_at_the_machine();
    remote.presence = presence;
    (scene, mark, remote)
}

/// The remote a later run publishes to, once the checkpoint is sealed and
/// the chain is short again, so no run after it starts another.
fn once_sealed(remote: &Remote) -> Remote {
    Remote {
        limits: Limits {
            piece_size: remote.limits.piece_size,
            heavy_waits_runs: remote.limits.heavy_waits_runs,
            ..Limits::default()
        },
        ..remote.clone()
    }
}

/// How many runs have held the carrier's last step for him to be away.
fn runs_held(scene: &ChainScene) -> u32 {
    held::runs(
        &Repository::new(&scene.repo, &scene.tools),
        scene.git(&["rev-parse", CARRIER]).trim(),
    )
}

/// One bundle waiting, held by swayidle-away's mark.
const ONE_WAITS_FOR_THE_MARK: Option<Waiting> = Some(Waiting {
    bundles: 1,
    sign: Sign::Mark,
});

#[test]
fn test_no_piece_of_a_checkpoint_goes_up_while_someone_is_at_the_machine() {
    let (scene, mark, remote) = a_checkpoint_in_pieces_with_someone_there();
    note_every_ref_moved(&scene);
    let before = scene.git(&["rev-parse", PUSHED]);

    let waiting = scene.back_up(&remote).unwrap();

    assert_eq!(
        waiting.waiting_for_away,
        ONE_WAITS_FOR_THE_MARK,
        "{}",
        describe(&waiting)
    );
    assert_eq!(waiting.chain_at_longest, Some(1));
    assert!(!waiting.pushed, "{}", describe(&waiting));
    assert_eq!(waiting.publish_error, None);
    assert!(!waiting.unreachable, "{waiting:?}");
    let pieces = checkpoint_pieces(&scene);
    assert!(pieces > 2, "the checkpoint is cut into {pieces} pieces");
    assert_eq!(
        (waiting.pieces_landed_ahead, waiting.pieces_ahead),
        (0, pieces)
    );
    assert_eq!(moves_of(&scene, LANDING), 0);
    assert_eq!(moves_of(&scene, "refs/heads/age/test"), 0);
    assert_eq!(scene.git(&["rev-parse", PUSHED]), before);
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);

    std::fs::remove_file(mark).unwrap();
    let landed = scene.back_up(&once_sealed(&remote)).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.sealed, None);
    assert_eq!(landed.waiting_for_away, None, "{}", describe(&landed));
    assert_eq!(landed.sent_after_waiting, None);
    assert_eq!(runs_held(&scene), 0);
    assert_eq!(scene.opened().head().unwrap(), waiting.commit);
}

#[test]
fn test_bundles_sealed_behind_a_waiting_checkpoint_wait_with_it_and_follow_it_up() {
    let (scene, mark, remote) = a_checkpoint_in_pieces_with_someone_there();
    note_every_ref_moved(&scene);
    scene.back_up(&remote).unwrap();
    let later = once_sealed(&remote);
    scene.change("Three, behind the checkpoint");

    let behind = scene.back_up(&later).unwrap();

    assert_eq!(behind.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        behind.waiting_for_away,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Mark
        }),
        "{}",
        describe(&behind)
    );
    assert_eq!((behind.pushes_landed, behind.pushes), (0, 2));
    assert_eq!(moves_of(&scene, "refs/heads/age/test"), 0);
    // Counted against the checkpoint that waits, not the carrier's tip,
    // which every hour's bundle behind it moves.
    let checkpoint = scene.git(&["rev-parse", &format!("{CARRIER}~1")]);
    assert_eq!(
        held::runs(
            &Repository::new(&scene.repo, &scene.tools),
            checkpoint.trim()
        ),
        2
    );
    assert_eq!(behind.runs_held, Some(Held { runs: 2, most: 24 }));

    std::fs::remove_file(mark).unwrap();
    let landed = scene.back_up(&later).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!((landed.pushes_landed, landed.pushes), (2, 2));
    assert_eq!(scene.opened().head().unwrap(), behind.commit);
}

#[test]
fn test_a_checkpoint_that_meets_him_back_stops_at_its_pieces_landed_and_carries_on_from_them() {
    let (scene, mark, remote) = a_checkpoint_in_pieces_with_someone_there();
    std::fs::remove_file(&mark).unwrap();
    // He is back as the first piece lands.
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        &format!("cat >> received; : > '{}'", mark.display()),
    );

    let met = scene.back_up(&remote).unwrap();

    assert_eq!(
        met.waiting_for_away,
        ONE_WAITS_FOR_THE_MARK,
        "{}",
        describe(&met)
    );
    assert_eq!(met.publish_error, None);
    let pieces = checkpoint_pieces(&scene);
    assert_eq!((met.pieces_landed_ahead, met.pieces_ahead), (1, pieces));
    assert_eq!(runs_held(&scene), 1);
    assert_eq!(moves_of(&scene, LANDING), 1);
    assert_eq!(moves_of(&scene, "refs/heads/age/test"), 0);

    note_every_ref_moved(&scene);
    std::fs::remove_file(&mark).unwrap();
    let landed = scene.back_up(&once_sealed(&remote)).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(
        moves_of(&scene, LANDING),
        pieces + 2,
        "the piece landed before he was back came again"
    );
    assert_eq!(scene.opened().head().unwrap(), met.commit);
}

#[test]
fn test_a_checkpoint_as_many_runs_have_held_as_it_waits_goes_up_with_him_there_and_says_so() {
    let (scene, _mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 2;
    note_every_ref_moved(&scene);

    let first = scene.back_up(&remote).unwrap();
    let later = once_sealed(&remote);
    let second = scene.back_up(&later).unwrap();

    assert_eq!(first.waiting_for_away, ONE_WAITS_FOR_THE_MARK);
    assert_eq!(second.waiting_for_away, ONE_WAITS_FOR_THE_MARK);
    assert_eq!(second.sent_after_waiting, None);
    assert_eq!(second.runs_held, Some(Held { runs: 2, most: 2 }));
    assert_eq!(moves_of(&scene, LANDING), 0);
    assert_eq!(runs_held(&scene), 2);

    let third = scene.back_up(&later).unwrap();

    assert!(third.pushed, "{}", describe(&third));
    assert_eq!(third.waiting_for_away, None, "{}", describe(&third));
    assert_eq!(
        third.sent_after_waiting,
        Some(Waited {
            runs: 2,
            sign: Sign::Mark
        })
    );
    assert_eq!(runs_held(&scene), 0);
    assert_eq!(scene.opened().head().unwrap(), first.commit);
}

#[test]
fn test_a_checkpoint_past_its_runs_whose_piece_drops_is_still_past_them_the_next_run() {
    let (scene, _mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 1;
    scene.back_up(&remote).unwrap();
    let later = once_sealed(&remote);
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);

    let dropped = scene.back_up(&later).unwrap();

    assert!(dropped.unreachable, "{}", describe(&dropped));
    assert_eq!(dropped.pieces_landed_ahead, 1, "{}", describe(&dropped));
    assert_eq!(runs_held(&scene), 1);

    std::fs::remove_file(&hook).unwrap();
    let landed = scene.back_up(&later).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.waiting_for_away, None, "{}", describe(&landed));
    assert_eq!(runs_held(&scene), 0);
}

#[test]
fn test_a_checkpoint_past_its_runs_that_finds_him_away_goes_up_without_saying_it_waited() {
    let (scene, mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 1;
    scene.back_up(&remote).unwrap();
    std::fs::remove_file(mark).unwrap();

    let landed = scene.back_up(&once_sealed(&remote)).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.sent_after_waiting, None, "{}", describe(&landed));
}

#[test]
fn test_a_checkpoint_past_its_runs_that_finds_him_away_and_drops_waits_for_him_again() {
    let (scene, mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 1;
    scene.back_up(&remote).unwrap();
    let later = once_sealed(&remote);
    // Away, and the uplink drops after a piece.
    std::fs::remove_file(&mark).unwrap();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);

    let dropped = scene.back_up(&later).unwrap();

    assert!(dropped.unreachable, "{}", describe(&dropped));
    assert_eq!(runs_held(&scene), 0);

    std::fs::remove_file(&hook).unwrap();
    std::fs::write(&mark, "").unwrap();
    let back = scene.back_up(&later).unwrap();

    // Not sent in his day as one that waited its runs in a row: the run
    // between found him away.
    assert_eq!(back.waiting_for_away, ONE_WAITS_FOR_THE_MARK);
    assert_eq!(back.sent_after_waiting, None, "{}", describe(&back));
    assert_eq!(back.runs_held, Some(Held { runs: 1, most: 1 }));
}

#[test]
fn test_a_checkpoint_past_its_runs_that_finds_him_away_and_then_back_waits_for_him_again() {
    let (scene, mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 1;
    scene.back_up(&remote).unwrap();
    // Away as the run begins, and back as its first piece lands.
    std::fs::remove_file(&mark).unwrap();
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        &format!("cat > /dev/null; : > '{}'", mark.display()),
    );

    let met = scene.back_up(&once_sealed(&remote)).unwrap();

    // The other pieces would have gone up in his day with nothing said:
    // the run found him away, so it is no longer one that waited its runs.
    assert_eq!(
        met.waiting_for_away,
        ONE_WAITS_FOR_THE_MARK,
        "{}",
        describe(&met)
    );
    assert_eq!(met.pieces_landed_ahead, 1, "{}", describe(&met));
    assert_eq!(met.sent_after_waiting, None, "{}", describe(&met));
    assert_eq!(met.runs_held, Some(Held { runs: 1, most: 1 }));
}

#[test]
fn test_a_checkpoint_going_up_past_its_runs_with_him_there_goes_on_though_he_leaves_and_is_back() {
    let (scene, mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 1;
    scene.back_up(&remote).unwrap();
    assert!(
        checkpoint_pieces(&scene) >= 3,
        "too few pieces to leave between"
    );
    // He leaves as the first piece lands and is back as the second does.
    remote_hook(
        &scene.remote_dir.join("hooks/post-receive"),
        &format!(
            "cat > /dev/null; echo >> landed\n\
             case $(($(wc -l < landed))) in 1) rm -f '{mark}' ;; 2) : > '{mark}' ;; esac",
            mark = mark.display()
        ),
    );

    let landed = scene.back_up(&once_sealed(&remote)).unwrap();

    // One line never says both that it goes up with him there and that
    // it waits for him to be away.
    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.waiting_for_away, None, "{}", describe(&landed));
    assert_eq!(
        landed.sent_after_waiting,
        Some(Waited {
            runs: 1,
            sign: Sign::Mark
        })
    );
    assert_eq!(runs_held(&scene), 0);
}

#[test]
fn test_no_piece_goes_up_on_the_first_run_after_the_machine_slept() {
    let (scene, mut remote) = a_checkpoint_in_pieces_ahead();
    remote.limits.checkpoint_by = 1;
    // As he sits down: no mark yet and rhythm's minutes a night old,
    // which the machine was asleep for.
    remote.presence = Presence {
        seen: Some(crate::testing::seen_last(
            scene.root(),
            std::time::Duration::from_hours(9),
        )),
        within: std::time::Duration::from_mins(10),
        woke: true,
        ..Presence::unknown()
    };
    note_every_ref_moved(&scene);

    let woken = scene.back_up(&remote).unwrap();

    assert_eq!(
        woken.waiting_for_away,
        Some(Waiting {
            bundles: 1,
            sign: Sign::Woke
        }),
        "{}",
        describe(&woken)
    );
    assert_eq!(moves_of(&scene, LANDING), 0);
    assert_eq!(runs_held(&scene), 1);

    // Nobody an hour on, the machine awake since.
    remote.presence.woke = false;
    let landed = scene.back_up(&once_sealed(&remote)).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
}

#[test]
fn test_a_run_that_finds_him_away_starts_the_count_of_runs_that_held_again() {
    let (scene, mark, remote) = a_checkpoint_in_pieces_with_someone_there();
    scene.back_up(&remote).unwrap();
    let later = once_sealed(&remote);
    assert_eq!(runs_held(&scene), 1);
    // Away, and the uplink drops after a piece.
    std::fs::remove_file(&mark).unwrap();
    let hook = scene.remote_dir.join("hooks/pre-receive");
    hang_up_after_one_push(&hook);

    let dropped = scene.back_up(&later).unwrap();

    assert!(dropped.unreachable, "{}", describe(&dropped));
    assert_eq!(dropped.waiting_for_away, None, "{}", describe(&dropped));
    assert_eq!(
        runs_held(&scene),
        0,
        "a run that failed counted as one that held"
    );

    std::fs::remove_file(&hook).unwrap();
    std::fs::write(&mark, "").unwrap();
    let back = scene.back_up(&later).unwrap();

    assert_eq!(back.waiting_for_away, ONE_WAITS_FOR_THE_MARK);
    assert_eq!(back.runs_held, Some(Held { runs: 1, most: 24 }));
}

#[test]
fn test_pieces_go_up_once_he_is_away_now_though_not_yet_an_hour() {
    let (scene, mut remote) = a_checkpoint_in_pieces_ahead();
    remote.limits.checkpoint_by = 1;
    remote.presence = Presence {
        seen: Some(crate::testing::seen_last(
            scene.root(),
            std::time::Duration::from_mins(30),
        )),
        within: std::time::Duration::from_mins(10),
        ..Presence::unknown()
    };

    let landed = scene.back_up(&remote).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.chain_at_longest, Some(1));

    let (scene, mut remote) = a_checkpoint_in_pieces_ahead();
    remote.limits.checkpoint_by = 1;
    remote.presence = Presence {
        seen: Some(crate::testing::seen_last(
            scene.root(),
            std::time::Duration::from_mins(3),
        )),
        within: std::time::Duration::from_mins(10),
        ..Presence::unknown()
    };

    let held = scene.back_up(&remote).unwrap();

    assert_eq!(
        held.waiting_for_away,
        Some(Waiting {
            bundles: 1,
            sign: Sign::Seen
        }),
        "{}",
        describe(&held)
    );
}

#[test]
fn test_a_checkpoint_asked_for_now_goes_up_with_him_there_having_waited_no_run() {
    let (scene, _mark, mut remote) = a_checkpoint_in_pieces_with_someone_there();
    remote.limits.heavy_waits_runs = 0;

    let outcome = scene.back_up(&remote).unwrap();

    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.waiting_for_away, None, "{}", describe(&outcome));
    assert_eq!(outcome.sent_after_waiting, None);
    assert_eq!(scene.opened().head().unwrap(), outcome.commit);
}

#[test]
fn test_a_new_recipients_checkpoint_is_sealed_at_once_and_its_pieces_wait_for_him_to_be_away() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let (mark, presence) = scene.someone_at_the_machine();
    let mut remote = scene.remote_with(|limits| limits.piece_size = SMALL_PIECE);
    remote.presence = presence;
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two, for a new recipient too");
    let (_spare, spare_recipient) = age_key(&scene.tools, scene.root(), "spare");
    remote.recipients.push(spare_recipient);

    let rekeyed = scene.back_up(&remote).unwrap();

    assert_eq!(rekeyed.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(
        rekeyed.waiting_for_away,
        ONE_WAITS_FOR_THE_MARK,
        "{}",
        describe(&rekeyed)
    );
    assert_ne!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER])
    );

    std::fs::remove_file(mark).unwrap();
    let landed = scene.back_up(&remote).unwrap();

    assert!(landed.pushed, "{}", describe(&landed));
    assert_eq!(landed.sealed, None);
    assert_eq!(
        scene.git(&["rev-parse", PUSHED]),
        scene.git(&["rev-parse", CARRIER])
    );
}

#[test]
fn test_a_bundle_light_enough_for_one_push_goes_up_with_him_there() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let (_mark, presence) = scene.someone_at_the_machine();
    let remote = Remote {
        presence,
        ..scene.remote.clone()
    };
    scene.back_up(&remote).unwrap();
    scene.change("Two");

    let outcome = scene.back_up(&remote).unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(outcome.waiting_for_away, None, "{}", describe(&outcome));
}
