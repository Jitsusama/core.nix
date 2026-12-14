//! What the node's log says of the surface a sprout says asks it:
//! proved of the one program its machine declares as proving its
//! surfaces, in the unit declared for it, and dropped of any other,
//! saying why. The kernel's folder of processes, the program and
//! what the machine declares are stand-ins under a temporary folder,
//! and each sprout names a machine no link reaches, so none starts.

use std::os::unix::fs::symlink;

use super::*;

/// The process the stand-in kernel names at the connection.
const ASKER: i32 = 61;

/// When that process began, in clock ticks, as its `stat` tells.
const BEGAN: u64 = 610;

/// The unit skiff declares its surfaces are proved in.
const UNIT: &str = "background.slice/agents.service";

/// The folder the stand-in kernel tells of [`ASKER`] in, under `dir`.
fn asker(dir: &Path) -> PathBuf {
    dir.join("proc").join(ASKER.to_string())
}

/// Has the stand-in kernel under `dir` tell that [`ASKER`] runs in
/// the control group `group`.
fn grouped(dir: &Path, group: &str) {
    fs::write(asker(dir).join("cgroup"), format!("0::{group}\n")).expect("its group is written");
}

/// Has the stand-in kernel under `dir` tell that [`ASKER`] runs the
/// program `runs`, laid there as an empty file.
fn running(dir: &Path, runs: &str) -> PathBuf {
    let program = dir.join(runs);
    fs::write(&program, "").expect("the program is laid");
    let exe = asker(dir).join("exe");
    let _ = fs::remove_file(&exe);
    symlink(&program, exe).expect("its program is named");
    program
}

/// Writes what skiff declares under `dir`: nothing but `proves`,
/// what it proves a surface by, where it declares that.
fn declaring(dir: &Path, proves: Option<Value>) {
    let mut said = json!({"reach": [], "outlives": [], "costs_money": false, "taints": []});
    if let (Some(proves), Some(said)) = (proves, said.as_object_mut()) {
        said.insert("proves_surfaces".to_owned(), proves);
    }
    fs::write(dir.join("declared.json"), said.to_string()).expect("what it declares is written");
}

/// Skiff under `dir`, its asker judged `by`, answering [`ASKER`] as
/// everything a surface is proved by stands: the kernel's stand-in
/// tells it began at [`BEGAN`], runs in [`UNIT`] below the person's
/// service manager and runs the program that the link skiff
/// declares leads to.
fn skiff_proving(dir: &Path, by: By) -> Shared<Memory> {
    fs::create_dir_all(asker(dir)).expect("its folder is made");
    fs::write(asker(dir).join("status"), "Name:\tagents\nPPid:\t1\n").expect("its status");
    let stat = format!("{ASKER} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {BEGAN} 0\n");
    fs::write(asker(dir).join("stat"), stat).expect("its stat is written");
    grouped(
        dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{UNIT}"),
    );
    let program = running(dir, "agents-in-the-store");
    let link = dir.join("agents-in-the-profile");
    symlink(program, &link).expect("the profile's link is laid");
    declaring(dir, Some(json!({"unit": UNIT, "program": link})));
    let mut skiff = forking_skiff(dir, &[], by);
    skiff.processes = Arc::new(Processes::Folder(dir.join("proc")));
    skiff.client = Some(ASKER);
    skiff.client_started = Some(BEGAN);
    skiff.declared = dir.join("declared.json");
    skiff
}

/// The lines skiff's log says of a surface once it has answered a
/// sprout that says `surface` asks it, where it says one, asked for
/// tern, which no link reaches, so it is refused once its asker is
/// judged.
async fn said_of(skiff: &Shared<Memory>, dir: &Path, surface: Option<&str>) -> Vec<String> {
    let mut asked = json!({"words": ["make tea"], "folder": dir.join("harbour"), "on": "tern"});
    if let (Some(surface), Some(asked)) = (surface, asked.as_object_mut()) {
        asked.insert("surface".to_owned(), json!(surface));
    }
    let asked = serde_json::from_value::<Sprout>(asked);
    let asked = asked.expect("a sprout may say which surface asks it");
    let refused = answered(skiff, asked).await;
    assert!(
        !matches!(refused, Answer::Ok(_)),
        "wanted no start, since no link reaches tern: {refused:?}"
    );
    crate::lines::said_holding("surface")
}

// Most sprouts name no surface: a session's, the command's, a
// surface of a build from before the word. The log says nothing of
// a surface for one, though everything would prove its asker.
#[tokio::test]
async fn a_sprout_that_names_no_surface_says_nothing_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let said = said_of(&skiff, &dir, None).await;
    assert_eq!(
        said,
        Vec::<String>::new(),
        "wanted no line of a surface where none was named"
    );
}
