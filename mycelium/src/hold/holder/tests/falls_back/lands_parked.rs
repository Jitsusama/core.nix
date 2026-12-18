//! A hold begun by an arrival that lands parked, whose next start
//! can't run: its holder parks saying what it tried, and never runs
//! the arrival a second time.
//!
//! A session carried at rest lands in a hold whose command is
//! `pi-carry arrive` alone. That program lays the session, names the
//! hold's next start, pi reopening the session, and quits to park.
//! The arrival names that very session, so a holder that fell back
//! wherever the command it held names the session the named one does
//! would run the arrival again once pi couldn't start, over a
//! session laid already.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use super::super::{Joined, WINDOW, exited, holding_in, listed, listed_parked, socket};
use crate::hold::environment::Given;
use crate::hold::outcome::unstarted::{self, Failed, Named};
use crate::hold::{wake, watch};

/// The session the arrival of these cases lands.
const SESSION: &str = "s-1";

/// Lays `file` as a program that may run, a shell's `script`.
fn runs(file: &Path, script: &str) {
    fs::write(file, format!("#!/bin/sh\n{script}\n")).expect("a program is written");
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).expect("it may run");
}

/// The start that lands [`SESSION`] parked on skiff from tern, as a
/// carry the cell 7WRKR1 ordered gives it.
fn landing() -> Vec<String> {
    let one = crate::carry::Done {
        session: SESSION.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "7WRKR1".to_owned(),
        why: "tern is short of memory".to_owned(),
    };
    crate::carry::parked_arriving("QEST-20261112-HARBOR", "tern", "skiff", &one, &ordered)
        .expect("a cell's order, with its reason, rides a parked arrival")
        .command
}

// A landed parked hold whose
// `pi --session` fails as a program does not run the arrival again,
// and says what it tried. The launcher stands for the program a
// start runs, as on a machine whose node starts each through one, so
// taking it away fails the start as a program not found; and it puts
// a stand-in for `pi-carry` first on the path, which counts its runs,
// names the hold's next start and quits to park, as the harness's
// does once the session is laid.
#[tokio::test]
async fn a_landed_parked_hold_whose_next_start_cant_run_parks_and_never_arrives_again() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (bin, arrived) = (root.path().join("bin"), root.path().join("arrived"));
    fs::create_dir(&bin).expect("a folder of programs");
    let named = r#"["sh","-c","echo woke $((6 * 7)); read -r _; exit 5","pi","--session","s-1"]"#;
    let carries = format!(
        "echo \"$@\" >> {}\nprintf '%s' '{named}' > \"$MYCELIUM_AGAIN\"\nexit 75",
        arrived.display()
    );
    runs(&bin.join("pi-carry"), &carries);
    let launcher = root.path().join("launcher");
    let through = format!("PATH=\"{}:$PATH\" exec \"$@\"", bin.display());
    runs(&launcher, &through);

    let command = landing();
    let through = vec![launcher.display().to_string()];
    let (dir, held, holder) =
        holding_in(root.path(), through, Given(Vec::new()), command, None).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    listed_parked(&dir, &mut changes, true).await;
    // The arrival parks with no key typed, so the window may join
    // after it: a parked hold asks each window to say when it comes
    // in front, and a window that read that ask is joined, so what
    // the wake below shows reaches it.
    window.sees("\u{1b}[?1004h").await;
    let arrivals = || fs::read_to_string(&arrived).unwrap_or_default();
    assert_eq!(
        arrivals(),
        "arrive QEST-20261112-HARBOR --from tern --session s-1 --by=7WRKR1 \
         --why=tern is short of memory --parked\n",
        "the arrival ran once, told what its start says, and parked its hold"
    );

    // The program its next start runs is gone as the hold wakes.
    let away = root.path().join("launcher.away");
    fs::rename(&launcher, &away).expect("the launcher is taken away");
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    let program = launcher.display();
    window
        .sees(&format!(
            "It couldn't start {program} again: No such file or directory (os error 2). What \
             it tried is kept in "
        ))
        .await;
    window.sees("A key or a message tries again.").await;
    assert!(!holder.is_finished(), "the holder keeps the session");
    let one = listed(&dir).into_iter().next().expect("it is listed");
    assert!(one.parked, "it is parked yet");
    let woken: Vec<String> = serde_json::from_str(named).expect("the command named");
    assert_eq!(
        one.command, woken,
        "its record keeps the command named, and is never put back to the arrival"
    );
    let tried = unstarted::read(&dir, &held.id).expect("what it tried is kept");
    assert_eq!(
        (tried.named, tried.failed, tried.as_held),
        (Some(Named::Again), Failed::Program, None),
        "wanted: the start its program named, and no word of a fall-back: {tried:?}"
    );

    // The program back, a wake starts what was named, and nothing
    // arrives again.
    fs::rename(&away, &launcher).expect("the launcher is back");
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written again");
    listed_parked(&dir, &mut changes, false).await;
    window.sees("woke 42").await;
    assert_eq!(
        arrivals().lines().count(),
        1,
        "the arrival ran once in all: {}",
        arrivals()
    );
    window.types("\r").await;
    assert_eq!(exited(holder).await, Some(5), "the command named ran");
}
