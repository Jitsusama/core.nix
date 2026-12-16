//! Cases over what `main.rs` itself does: the flags the day and the tick
//! take, what an alarm says of its answer, each torn record of what was
//! told, core's clone as the tick keeps and reads it (swept, then the
//! prebuild told, then fetched), and the fetch tried again.

use std::cell::Cell;
use std::process::Command;

use super::*;

mod landings;

/// Each `--rank` joins Joel's order in the order given, a bad one
/// covering nothing in its own slot without stopping the day, so the
/// rank after it keeps its number; a flag the day doesn't take, or
/// one with no value, still stops it.
#[test]
fn the_day_takes_each_rank_in_order_and_a_bad_one_keeps_its_slot() {
    let flags = |all: &[&str]| day_told(all.iter().copied().map(str::to_owned));
    let told = flags(&[
        "--rank",
        "receptors=RECEPT",
        "--rank",
        "nothing covered=",
        "--owner",
        "crashes=ABC123",
        "--rank",
        "keep typing=launcher.,J181AW",
    ])
    .expect("the day's flags are read");
    let ranks: Vec<(&str, usize)> = told
        .order
        .iter()
        .map(|r| (r.name.as_str(), r.covers.len()))
        .collect();
    assert_eq!(
        (ranks, told.owners.len()),
        (
            vec![
                ("receptors", 1),
                ("nothing covered=", 0),
                ("keep typing", 2)
            ],
            1
        ),
        "a rank was dropped or reordered, or a bad one covers something or lost its slot"
    );
    assert!(
        flags(&["--nope", "x"]).is_err() && flags(&["--rank"]).is_err(),
        "a flag the day doesn't take, or one with no value, was passed over"
    );
}

/// An owner line naming no address reaches the tick and the day as
/// it was given, so each can keep its keys out of a wider line as the
/// hour does; who it names is `findings::owner_of`'s to say, and
/// that is nobody. One that names a session is split at its first
/// `=`, as the hour splits it.
#[test]
fn an_owner_line_naming_no_address_reaches_the_tick_and_the_day_as_given() {
    let flags = ["hour:apps:=", "crashes= ", "unit:a=b=ABC123"];
    let said = || {
        let each = flags.iter().flat_map(|line| ["--owner", *line]);
        each.map(str::to_owned)
    };
    let day = day_told(said()).expect("the day's flags are read");
    let Ok(tick) = ticking(said()) else {
        panic!("the tick's flags weren't read");
    };
    let named = BTreeMap::from(
        [("hour:apps:", ""), ("crashes", ""), ("unit:a", "b=ABC123")]
            .map(|(prefix, address)| (prefix.to_owned(), address.to_owned())),
    );
    assert_eq!(
        (&day.owners, &tick.owners),
        (&named, &named),
        "a line naming no address was dropped, or one naming a session was lost or \
         split elsewhere than its first `=`"
    );
    assert_eq!(
        ["hour:apps:call fps p10", "crashes:chrome", "unit:a"]
            .map(|key| findings::owner_of(key, &day.owners)),
        [None, None, Some("b=ABC123".to_owned())],
        "a line naming no address named an owner to the day"
    );
}

#[test]
fn an_alarm_says_its_answer_goes_to_cadence_s_keeper() {
    let asked = asked_to_answer("Cadence alarm: hot.");
    assert!(
        asked.starts_with("Cadence alarm: hot. Answer with re"),
        "{asked}"
    );
    assert!(
        asked.ends_with(
            "Send it to CGFUHT, cadence's keeper, with re set: cadence reads it by its re, \
             whoever it goes to."
        ),
        "{asked}"
    );
    assert!(
        ANSWERS_GO.contains(KEEPER) && !ANSWERS_GO.contains(FROM),
        "answers aren't sent to the keeper, or still to cadence: {ANSWERS_GO}"
    );
}

#[test]
fn a_tick_refuses_a_torn_record_of_reverts_told_and_leaves_it_as_it_is() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (folder, net) = (root.path().join("cadence"), root.path().join("net"));
    fs::create_dir_all(&folder).expect("cadence's folder");
    let path = folder.join("reverted.json");
    let torn = "{\"reverts\":{\"abc\":";
    fs::write(&path, torn).expect("a torn record");
    let mesh = Mesh {
        root: root.path().join("pi"),
    };
    let told = tell_reverted(&mesh, &net, &folder, "WATCHER", 1_000);
    assert!(
        told.is_err(),
        "a torn record of reverts told was read as none told"
    );
    assert_eq!(
        fs::read_to_string(&path).expect("the record is still there"),
        torn,
        "the tick wrote over a record it couldn't read"
    );
}

/// On 7 December main stood red 48 minutes on a check a merge of
/// cadence's own keeper broke, and no program told its writer.
#[test]
fn a_tick_asks_the_breaker_of_a_red_the_net_reverted_nothing_for_once() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (folder, net) = (root.path().join("cadence"), root.path().join("net"));
    fs::create_dir_all(&folder).expect("cadence's folder");
    fs::create_dir_all(net.join("findings")).expect("the net's findings");
    let mesh = Mesh {
        root: root.path().join("pi"),
    };
    fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
    fs::write(
        mesh.root.join("mesh-workflow/landings.json"),
        r#"{"v":1,"landings":[
            {"address":"WRITER","at":"2026-12-07T00:14:13Z","ref":"core.nix#84690"}
        ]}"#,
    )
    .expect("the landings");
    let green = "9d7ae9508d64c6808c3ceb6e6357143f12a8e4b8";
    let failed = serde_json::json!({
        "kind": "failed", "at": 900, "test": "nothing-names-its-own-look",
        "owner_pr": 84690, "since": green, "failed_at": green,
        "merged_since": [84690], "log": "/logs/look-1.log",
    });
    fs::write(net.join("findings/900-aaaa-look.json"), failed.to_string())
        .expect("the net's finding");
    tell_reverted(&mesh, &net, &folder, "WATCHER", 1_000).expect("told");
    tell_reverted(&mesh, &net, &folder, "WATCHER", 1_060).expect("not told again");
    let sent = mesh.sent_by(FROM);
    assert_eq!(
        sent.iter()
            .map(|m| (m.to.join(" "), m.intent.as_str()))
            .collect::<Vec<_>>(),
        [("@WRITER".to_owned(), "question")],
        "the breaker wasn't asked once, as a question that starts its turn"
    );
    assert!(
        sent[0]
            .text
            .contains("main red on nothing-names-its-own-look and lays it to your #84690")
            && sent[0].text.contains("fix it forward or revert it"),
        "the breaker wasn't told what is red and what to do: {}",
        sent[0].text
    );
}

#[test]
fn a_torn_record_of_prebuilds_told_still_tells_the_spell_and_keeps_each_torn_copy() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (state, folder) = (root.path().join("state"), root.path().join("cadence"));
    fs::create_dir_all(state.join("integration")).expect("the loop's folder");
    fs::create_dir_all(&folder).expect("cadence's folder");
    let failing = serde_json::json!({
        "tip": "3cea3295cac3d5bb", "rc": 1, "at": "1970-01-01T00:30:00Z",
        "failingSince": "1970-01-01T00:00:00Z", "error": "error: gone"
    });
    fs::write(state.join(prebuild::FILE), failing.to_string()).expect("a build");
    let (torn, torn_again) = ("{\"spells\": {\"1970-01-01T", "{\"spells\":");
    fs::write(folder.join(prebuild::TOLD), torn).expect("a torn record");
    let mesh = Mesh {
        root: root.path().join("pi"),
    };
    fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
    tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_900).expect("told");
    assert_eq!(
        mesh.sent_by(FROM).len(),
        1,
        "the tick that set a torn record aside didn't tell the spell"
    );
    fs::write(folder.join(prebuild::TOLD), torn_again).expect("torn again");
    tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_000).expect("told");
    tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_100)
        .expect("not told a third time");
    assert_eq!(
        mesh.sent_by(FROM).len(),
        2,
        "a second tear silenced the spell, or a whole record didn't hold it"
    );
    for (at, copy) in [(1_900, torn), (2_000, torn_again)] {
        assert_eq!(
            fs::read_to_string(folder.join(format!("{}.torn-{at}", prebuild::TOLD)))
                .expect("each torn copy"),
            copy,
            "a torn record was written over without a copy of its own"
        );
    }
}

#[test]
fn a_prebuild_failing_goes_to_who_switches_else_the_watcher_and_unsent_is_told_again() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (state, folder) = (root.path().join("state"), root.path().join("cadence"));
    fs::create_dir_all(state.join("integration")).expect("the loop's folder");
    fs::create_dir_all(&folder).expect("cadence's folder");
    let failing = serde_json::json!({
        "tip": "3cea3295cac3d5bb", "rc": 1, "at": "1970-01-01T00:30:00Z",
        "failingSince": "1970-01-01T00:00:00Z", "error": "error: gone"
    });
    fs::write(state.join(prebuild::FILE), failing.to_string()).expect("a build");
    let mesh = Mesh {
        root: root.path().join("pi"),
    };
    // The messages folder isn't there, so the send fails.
    let unsent = tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_800);
    assert!(unsent.is_err(), "a send that failed was taken as sent");
    fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
    tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 1_900).expect("told");
    tell_prebuild(&mesh, &state, &folder, None, Some("SWITCHER"), "W", 2_000)
        .expect("not told twice");
    let sent = mesh.sent_by(FROM);
    assert_eq!(
        sent.iter()
            .map(|m| (m.to.join(","), m.intent.as_str()))
            .collect::<Vec<_>>(),
        [("@SWITCHER".to_owned(), "finding")],
        "the spell unsent wasn't told again once, to who switches: {sent:?}"
    );
    fs::remove_file(folder.join(prebuild::TOLD)).expect("forget it");
    tell_prebuild(&mesh, &state, &folder, None, None, "W", 2_100).expect("told");
    let to_watcher = mesh
        .sent_by(FROM)
        .into_iter()
        .find(|m| m.to == ["@W"])
        .expect("a second tell, to the watcher");
    assert!(
        to_watcher.intent == "question" && to_watcher.text.ends_with("so pass it on."),
        "with no one switching, the watcher wasn't asked: {to_watcher:?}"
    );
    fs::remove_file(state.join(prebuild::FILE)).expect("no loop");
    fs::remove_file(folder.join(prebuild::TOLD)).expect("forget it");
    tell_prebuild(&mesh, &state, &folder, None, None, "W", 2_200).expect("no record");
    assert_eq!(
        mesh.sent_by(FROM).len(),
        2,
        "no record was told as a failure"
    );
}

#[test]
fn a_torn_record_of_units_told_is_moved_aside_and_read_as_none_told() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let path = root.path().join("units.json");
    // A second torn record joins the first set aside, never replaces it.
    let mut aside = String::new();
    for torn in ["{\"spells\":{\"a\":", "{\"spells\":5}"] {
        fs::write(&path, torn).expect("a torn record");
        let told = units_told(&path).expect("a torn record read as none told");
        assert!(told.spells.is_empty(), "a torn record was read: {torn}");
        aside.push_str(torn);
        aside.push('\n');
        assert_eq!(
            (
                path.exists(),
                fs::read_to_string(path.with_extension("json.torn")).ok()
            ),
            (false, Some(aside.clone())),
            "a torn record wasn't moved aside whole beside any set aside before, so the \
             tick would refuse it for good or one set aside was lost"
        );
    }
    fs::create_dir(&path).expect("a barred record");
    assert!(
        units_told(&path).is_err(),
        "a barred record of units told was read as none told"
    );
}

/// Runs git in `at` with nobody's config, committing at `when`. A
/// repository named by a hook's environment is unset too, since `-C`
/// doesn't override it, and this resets and merges.
fn git_at(at: &Path, when: &str, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "here")
        .env("GIT_AUTHOR_EMAIL", "here@example.org")
        .env("GIT_AUTHOR_DATE", "@1600000000 +0000")
        .env("GIT_COMMITTER_NAME", "here")
        .env("GIT_COMMITTER_EMAIL", "here@example.org")
        .env("GIT_COMMITTER_DATE", when)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// Core's clone in `folder` as the tick has it once its tells have
/// gone: kept, then fetched from `origin`.
fn fetched_from(folder: &Path, origin: &str) -> io::Result<Core> {
    let core = Core::kept_from(folder, origin)?;
    core.fetch(origin);
    Ok(core)
}

// A fence that names the clone's place read-only makes it an empty
// folder on a machine with no clone yet. The tick clones into the
// folder as it stands: taken for a clone because it is there, every
// tick fetched into nothing and core's history was never read.
#[test]
fn core_is_cloned_into_a_folder_that_stands_empty_where_its_clone_goes() {
    use std::os::unix::fs::MetadataExt;
    let root = tempfile::tempdir().expect("a scratch folder");
    let when = "@1700000000 +0000";
    let origin = root.path().join("origin");
    fs::create_dir(&origin).expect("the origin's folder");
    git_at(&origin, when, &["init", "-q", "-b", "main"]);
    let commit = ["commit", "-q", "--allow-empty", "-m", "merge"];
    git_at(&origin, when, &commit);
    let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
    let folder = root.path().join("cadence");
    let dir = folder.join("core.git");
    fs::create_dir_all(&dir).expect("the clone's empty folder");
    let stood = fs::metadata(&dir).expect("the folder stands").ino();
    let core = fetched_from(&folder, &origin.to_string_lossy()).expect("the tick reads core");
    let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
    assert_eq!(
        main.as_deref().map(str::trim),
        Some(tip.as_str()),
        "an empty folder where the clone goes was taken for a clone, so core's main \
         was never read"
    );
    assert_eq!(
        fs::metadata(&dir).expect("the clone stands").ino(),
        stood,
        "the clone was put in place of the folder that stood, which takes a fence's \
         hold off it for the sessions running"
    );
    // A clone that fails leaves its folder standing, empty, for the
    // next tick to clone into: git takes away a folder it made.
    let other = root.path().join("other");
    let nowhere = root.path().join("nowhere");
    assert!(
        fetched_from(&other, &nowhere.to_string_lossy()).is_err(),
        "a clone of nothing was taken as made"
    );
    assert!(
        other.join("core.git").is_dir() && !other.join("core.git").join("HEAD").exists(),
        "a clone that failed took its folder away, or left what reads as a clone"
    );
    // A clone killed part way leaves files and no `HEAD`, which git
    // won't clone into: the tick makes it whole itself, as nothing
    // else would, and reads main by the origin's address.
    fs::remove_file(dir.join("HEAD")).expect("its HEAD taken");
    fs::write(dir.join("left"), "").expect("a stray file");
    git_at(&origin, when, &commit);
    let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
    let core = fetched_from(&folder, &origin.to_string_lossy())
        .expect("the tick mends a clone left part made");
    let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
    assert_eq!(
        main.as_deref().map(str::trim),
        Some(tip.as_str()),
        "a clone left part made wasn't made whole, so core's main was never read"
    );
    assert!(
        !dir.join("left").exists(),
        "what a clone left part made held was kept in the one made"
    );
    git_at(&origin, when, &commit);
    let tip = git_at(&origin, when, &["rev-parse", "HEAD"]);
    // What a session left in a clone that stands goes at the tick's
    // own start, before its fetch.
    fs::write(dir.join("left"), "").expect("a stray file");
    let core = fetched_from(&folder, &origin.to_string_lossy())
        .expect("the tick reads a clone that stands");
    let main = core.git(&["rev-parse", "refs/heads/main"]).ok();
    assert_eq!(
        main.as_deref().map(str::trim),
        Some(tip.as_str()),
        "a clone that stands wasn't fetched from its origin's address"
    );
    assert!(
        !dir.join("left").exists(),
        "the tick fetched into a clone that stands without sweeping it"
    );
}

#[test]
fn a_merge_s_time_is_read_from_the_commit_without_its_trees() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let dir = root.path();
    let early = "@1700000000 +0000";
    git_at(dir, early, &["init", "-q", "-b", "main"]);
    for (file, branch) in [("a", None), ("b", Some("side")), ("c", None)] {
        if let Some(branch) = branch {
            git_at(dir, early, &["checkout", "-q", "-b", branch]);
        }
        fs::write(dir.join(file), "one\n").expect("a file written");
        git_at(dir, early, &["add", file]);
        git_at(dir, early, &["commit", "-q", "-m", file]);
        if branch.is_some() {
            git_at(dir, early, &["checkout", "-q", "main", "--"]);
            git_at(dir, early, &["reset", "-q", "--hard", "HEAD"]);
        }
    }
    git_at(
        dir,
        "@1700000600 +0000",
        &["merge", "-q", "--no-ff", "-m", "merge", "side"],
    );
    // Only the merge holds a, b and c together, so with its tree gone
    // nothing that diffs the merge against its parents can read it.
    let tree = git_at(dir, early, &["rev-parse", "HEAD^{tree}"]);
    let (folder, file) = tree.split_at(2);
    fs::remove_file(dir.join(".git/objects").join(folder).join(file))
        .expect("the merge's tree is a loose object");
    // The clone is named as the repository itself, as cadence's own
    // bare one is.
    let core = Core {
        dir: dir.join(".git"),
    };
    assert_eq!(
        core.commit_time("HEAD"),
        Some(1_700_000_600),
        "a merge's time wasn't read from the commit alone, so on a large repository each \
         read works out the merge's whole diff first"
    );
}

/// A tip no clone holds.
const UNKNOWN: &str = "ffffffffffffffffffffffffffffffffffffffff";

/// Cadence's clone in `folder`, bare as its own is, made from an
/// origin laid beside it under `root`, with the three tips a case
/// asks of: the one built, at 0, which main moved past at 600 and
/// again at 1200; a side branch's, which main never took; and main's.
fn core_past_a_build(root: &Path, folder: &Path) -> (Core, [String; 3]) {
    let dir = root.join("origin");
    fs::create_dir_all(&dir).expect("the origin's folder");
    git_at(&dir, "@1700000000 +0000", &["init", "-q", "-b", "main"]);
    let commit = ["commit", "-q", "--allow-empty", "-m", "merge"];
    git_at(&dir, "@1700000000 +0000", &commit);
    let built = git_at(&dir, "@1700000000 +0000", &["rev-parse", "HEAD"]);
    git_at(&dir, "@1700000300 +0000", &["checkout", "-q", "-b", "side"]);
    git_at(&dir, "@1700000300 +0000", &commit);
    let side = git_at(&dir, "@1700000300 +0000", &["rev-parse", "HEAD"]);
    git_at(&dir, "@1700000300 +0000", &["checkout", "-q", "main"]);
    // A change made at 100 and merged to main at 600: main moved past
    // the build at its merge, never at the change's own time.
    git_at(
        &dir,
        "@1700000100 +0000",
        &["checkout", "-q", "-b", "change"],
    );
    git_at(&dir, "@1700000100 +0000", &commit);
    git_at(&dir, "@1700000100 +0000", &["checkout", "-q", "main"]);
    git_at(
        &dir,
        "@1700000600 +0000",
        &["merge", "-q", "--no-ff", "-m", "merge", "change"],
    );
    git_at(&dir, "@1700001200 +0000", &commit);
    let tip = git_at(&dir, "@1700001200 +0000", &["rev-parse", "HEAD"]);
    fs::create_dir_all(folder).expect("cadence's folder");
    git_at(
        folder,
        "@1700001200 +0000",
        &["clone", "-q", "--bare", &dir.to_string_lossy(), "core.git"],
    );
    let core = Core {
        dir: folder.join("core.git"),
    };
    (core, [built, side, tip])
}

#[test]
fn core_s_main_is_known_from_cadence_s_clone_only_once_it_stands_past_the_build() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let folder = root.path().join("cadence");
    let none = Core {
        dir: folder.join("core.git"),
    };
    assert_eq!(
        core_main(&none, UNKNOWN),
        None,
        "a main was made up with no clone"
    );
    let (core, [built, side, tip]) = core_past_a_build(root.path(), &folder);
    let past = Some(prebuild::Main {
        tip: tip.clone(),
        at: 1_700_000_600,
    });
    assert_eq!(
        core_main(&core, &built),
        past,
        "main's tip, and when it first moved past the build, weren't read from the clone"
    );
    assert_eq!(
        core_main(&core, &built[..12]),
        past,
        "a short tip of an older build wasn't known"
    );
    for (given, why) in [
        (tip.as_str(), "main built"),
        (&tip[..12], "main built, its tip short"),
        (UNKNOWN, "a build newer than the clone has fetched"),
        (side.as_str(), "a build of a branch main never took"),
    ] {
        assert_eq!(core_main(&core, given), None, "{why} read as main past it");
    }
}

/// The prebuild loop's state folder under `root`, and a mesh to tell.
fn a_loop_and_a_mesh(root: &Path) -> (PathBuf, Mesh) {
    let state = root.join("state");
    fs::create_dir_all(state.join("integration")).expect("the loop's folder");
    let mesh = Mesh {
        root: root.join("pi"),
    };
    fs::create_dir_all(mesh.root.join("mesh-workflow/messages")).expect("the mesh");
    (state, mesh)
}

/// Writes the loop's record in `state` of a build of `tip` that passed
/// at `at`.
fn a_build_passed(state: &Path, tip: &str, at: &str) {
    let record = serde_json::json!({"tip": tip, "rc": 0, "at": at, "failingSince": null});
    fs::write(state.join(prebuild::FILE), record.to_string()).expect("a build");
}

/// When main in [`core_past_a_build`] has stood past the build for 90
/// minutes, long enough to be told.
const STALE: i64 = 1_700_000_600 + 90 * 60;

// Through the tell: a build the clone lags is no news, and one main
// has stood past for 90 minutes is told to who switches, though a
// merge landed since. The clone it reads is the one it is handed,
// which the tick kept: it once read whichever stood in cadence's
// folder, whatever the sweep had done.
#[test]
fn the_prebuild_s_tell_reads_main_from_the_clone_it_is_handed_and_no_other() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (bare, holding) = (root.path().join("cadence"), root.path().join("holding"));
    fs::create_dir_all(&bare).expect("cadence's folder, no clone in it");
    let (core, [built, ..]) = core_past_a_build(root.path(), &holding);
    let (state, mesh) = a_loop_and_a_mesh(root.path());
    for (at, of, folder, handed, why) in [
        (
            "2023-11-14T22:00:00Z",
            UNKNOWN,
            &bare,
            Some(&core),
            "a build the clone lags was news",
        ),
        (
            "2023-11-14T22:13:20Z",
            built.as_str(),
            &holding,
            None,
            "handed no clone, the tell read the one in the folder, which nothing swept",
        ),
    ] {
        a_build_passed(&state, of, at);
        tell_prebuild(&mesh, &state, folder, handed, Some("SWITCHER"), "W", STALE).expect("read");
        let sent = mesh.sent_by(FROM);
        assert!(sent.is_empty(), "{why}: {sent:?}");
    }
    tell_prebuild(
        &mesh,
        &state,
        &bare,
        Some(&core),
        Some("SWITCHER"),
        "W",
        STALE,
    )
    .expect("read");
    let sent = mesh.sent_by(FROM);
    assert!(
        sent.len() == 1
            && sent[0].text.contains("its loop looks stopped")
            && sent[0]
                .text
                .contains(&format!("is of core {}", &built[..12])),
        "the build main stood past in the clone handed wasn't told alone, as when the \
         tell reads the folder's own clone, of which there is none here: {sent:?}"
    );
}

// The tick's own step. A session can write into the clone between
// ticks, and the tell read main there before the tick swept it. Here
// the clone holds a config git refuses the whole repository under: a
// read ahead of the sweep knows no main and tells nothing, and so does
// a tell handed no clone. And the origin has moved on since the last
// fetch: the tell says main as the last tick fetched it, as a fetch
// ahead of it is one a stalled link holds the tell behind, and the
// clone given back holds the origin's main, which the card reads.
#[test]
fn the_tick_sweeps_core_s_clone_then_tells_of_the_prebuild_then_fetches() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let folder = root.path().join("cadence");
    let (core, [built, _, tip]) = core_past_a_build(root.path(), &folder);
    let laid = "[core]\n\trepositoryformatversion = 99\n";
    fs::write(core.dir.join("config"), laid).expect("a config laid in the clone");
    assert_eq!(
        core_main(&core, &built),
        None,
        "git still reads the clone under the config laid in it, so the case shows nothing"
    );
    let (state, mesh) = a_loop_and_a_mesh(root.path());
    a_build_passed(&state, &built, "2023-11-14T22:13:20Z");
    let origin = root.path().join("origin");
    let landed = ["commit", "-q", "--allow-empty", "-m", "landed since"];
    git_at(&origin, "@1700001800 +0000", &landed);
    let newer = git_at(&origin, "@1700001800 +0000", &["rev-parse", "HEAD"]);
    let kept = kept_told_then_fetched(
        &mesh,
        &state,
        &folder,
        &origin.to_string_lossy(),
        Some("SWITCHER"),
        Some("W"),
        STALE,
    )
    .expect("the clone is kept");
    let sent = mesh.sent_by(FROM);
    assert!(
        sent.len() == 1 && sent[0].text.contains("its loop looks stopped"),
        "the tell read the clone ahead of its sweep, or wasn't handed the clone kept: {sent:?}"
    );
    assert!(
        sent[0]
            .text
            .contains(&format!("core's main {} in", &tip[..12])),
        "the tell said a main other than the last tick's, as when the fetch goes ahead \
         of it: {sent:?}"
    );
    assert_eq!(
        kept.git(&["rev-parse", "refs/heads/main"])
            .expect("main in the clone given back")
            .trim(),
        newer,
        "the clone given back for the tick's reads wasn't fetched once the tell had gone"
    );
}

// A clone that can't be kept, as on a machine with no clone yet and
// no link to core: a prebuild failing is told all the same, with no
// main, and only then does the tick end on the clone's own error.
#[test]
fn a_prebuild_failing_is_told_though_core_s_clone_can_t_be_kept() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let folder = root.path().join("cadence");
    let (state, mesh) = a_loop_and_a_mesh(root.path());
    let record = serde_json::json!({
        "tip": UNKNOWN, "rc": 1, "at": "2023-11-14T23:40:00Z",
        "failingSince": "2023-11-14T22:13:20Z", "error": "error: it broke"
    });
    fs::write(state.join(prebuild::FILE), record.to_string()).expect("a build failing");
    let nowhere = root.path().join("nowhere");
    let kept = kept_told_then_fetched(
        &mesh,
        &state,
        &folder,
        &nowhere.to_string_lossy(),
        Some("SWITCHER"),
        Some("W"),
        STALE,
    );
    assert!(kept.is_err(), "a clone of nothing was taken as kept");
    let sent = mesh.sent_by(FROM);
    assert!(
        sent.len() == 1
            && sent[0]
                .text
                .contains("has failed since 2023-11-14T22:13:20Z"),
        "a prebuild failing wasn't told once where the clone couldn't be kept: {sent:?}"
    );
}

// NILMP2's finding of 16 December: an agent fence makes the clone's
// place first as an empty folder, and cadence's folder above it stays
// writable inside the fence. The prebuild's tell ran git in the
// clone's folder, and git in a folder that holds no repository takes
// the first one above: a `.git` laid in cadence's folder was core.
#[test]
fn core_s_main_is_never_read_from_a_repository_above_where_its_clone_goes() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let folder = root.path().join("cadence");
    let dir = folder.join("core.git");
    fs::create_dir_all(&dir).expect("the clone's empty folder");
    git_at(&folder, "@1700000000 +0000", &["init", "-q", "-b", "main"]);
    let commit = ["commit", "-q", "--allow-empty", "-m", "laid"];
    git_at(&folder, "@1700000000 +0000", &commit);
    let built = git_at(&folder, "@1700000000 +0000", &["rev-parse", "HEAD"]);
    git_at(&folder, "@1700000600 +0000", &commit);
    assert_eq!(
        core_main(&Core { dir }, &built),
        None,
        "a repository laid above the clone's empty folder was read as core's history"
    );
}

#[test]
fn a_fetch_that_fails_once_is_tried_again() {
    let tries = Cell::new(0);
    let fetched = fetch_or_keep(|| {
        tries.set(tries.get() + 1);
        if tries.get() == 1 {
            Err(io::Error::other("Error in the HTTP2 framing layer"))
        } else {
            Ok(String::new())
        }
    });
    assert!(fetched, "a fetch that failed once wasn't tried again");
    assert_eq!(tries.get(), 2, "the fetch wasn't tried exactly twice");
}

#[test]
fn a_fetch_that_keeps_failing_leaves_the_tick_to_go_on() {
    let tries = Cell::new(0);
    let fetched = fetch_or_keep(|| {
        tries.set(tries.get() + 1);
        Err(io::Error::other("Error in the HTTP2 framing layer"))
    });
    assert!(
        !fetched,
        "a fetch that failed twice was said to have fetched"
    );
    assert_eq!(
        tries.get(),
        2,
        "a failing fetch wasn't given up after two tries"
    );
}
