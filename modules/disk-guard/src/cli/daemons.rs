//! The two daemons: the account's guard and the machine's, each run until
//! it's told to stop, holding its state so a second can't share it.

use super::reads::running;
use super::{Env, failed, read_config};
use crate::config::{Config, Scope};
use crate::daemon::{Guard, Places};
use crate::serve::{answering, hold, leave_when_held_up, steps, stopping};
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;
use terminal_kit::{Exit, Failure};

/// The signals that stop a daemon.
const STOPS: &[i32] = &[libc::SIGTERM, libc::SIGINT, libc::SIGHUP];

/// How often a daemon steps.
const STEP_EVERY: Duration = Duration::from_secs(5);

/// The config at `path`, refused where it's the other daemon's than
/// the `scope` this one runs as, which `name` says.
fn config_of(path: &Path, scope: Scope, name: &str) -> Result<Config, Failure> {
    let config = read_config(path)?;
    if config.scope != scope {
        return Err(Failure::new(
            Exit::Config,
            format!(
                "{} is a config for the other daemon, not the {name} daemon",
                path.display()
            ),
        ));
    }
    Ok(config)
}

/// Runs a daemon until it's told to stop.
pub(super) fn daemon(
    env: &Env,
    scope: Scope,
    config: Option<PathBuf>,
    state: Option<PathBuf>,
    err: &mut dyn Write,
) -> Result<(), Failure> {
    // Before any thread starts, so every thread blocks them too.
    let mut wait = stopping(STOPS).map_err(failed)?;
    let (default_config, name) = match scope {
        Scope::User => (&env.config, "user"),
        Scope::System => (&env.system_config, "system"),
    };
    let config_path = config.unwrap_or_else(|| default_config.clone());
    let config = config_of(&config_path, scope, name)?;
    let (state, boot) = env.kept_by(scope, state);
    make_state(&state, scope).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("{} can't hold the daemon's state", state.display()),
        )
        .because(error.to_string())
    })?;
    let Some(_held) = hold(&state).map_err(failed)? else {
        return Err(Failure::new(
            Exit::TryAgain,
            format!("a {name} daemon already runs with {}", state.display()),
        ));
    };
    let mut hearing = None;
    let places = match scope {
        Scope::User => Places {
            state: state.clone(),
            status: Some(env.status.clone()),
            boot,
            processes: env.processes.clone(),
            system: Some(env.system_socket.clone()),
            running: running(),
        },
        Scope::System => {
            if let Some(dir) = env.system_socket.parent() {
                fs::create_dir_all(dir).map_err(failed)?;
            }
            let store = crate::pool::pool(&config.nix.store).ok();
            hearing = Some(
                answering(
                    &env.system_socket,
                    &env.processes,
                    crate::socket::ASK_EVERY,
                    store,
                )
                .map_err(failed)?,
            );
            Places {
                state: state.clone(),
                status: Some(env.system_status.clone()),
                boot,
                processes: env.processes.clone(),
                system: None,
                running: running(),
            }
        }
    };
    // Only the user daemon has a session to show a notice in.
    let mut desk = crate::desktop::desk(config.notify && scope == Scope::User);
    let builds = config
        .sources
        .values()
        .any(|source| matches!(source, crate::config::Source::Cargo { .. }));
    let freezes = config.freeze;
    // Written before the first survey, so nothing the configuration keeps
    // is ever offered, and under the daemon's hold on its state.
    crate::keeps::declare(&places.state, &config.keep, super::wall()).map_err(failed)?;
    clear_what_was_left(scope, &places);
    let mut guard = Guard::new(config, &places).map_err(failed)?;
    guard.beat_always().map_err(failed)?;
    // A stop waits, blocked, until a step ends, and a survey's walks once
    // held one for 35 s; the survey asks as it goes and ends early.
    guard.stop_when(Box::new(crate::commands::stop_waiting));
    // A step that doesn't ask, as some walks don't, is left mid-way.
    leave_when_held_up(STOPS, io::stderr()).map_err(failed)?;
    if let Some(hearing) = hearing {
        guard.hear(hearing);
    }
    // Only the account's guard freezes, in its own manager, unless its
    // config says never. A Mac has no manager to freeze in yet.
    #[cfg(target_os = "linux")]
    if scope == Scope::User && freezes {
        guard.freeze_with(Box::new(crate::freezer::Session::default()));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = freezes;
    // Only the machine's guard says the disks' writes and wear: only root
    // may ask a disk its health. A Mac's disks aren't read yet.
    #[cfg(target_os = "linux")]
    if scope == Scope::System {
        guard.watch_disks(Box::new(crate::disks::Sysfs::machine()));
    }
    // Without a watch nothing dates an older build, so it stays.
    if builds {
        match crate::opens::Watch::new() {
            Ok(watch) => guard.listen(std::sync::Arc::new(watch)),
            Err(error) => {
                guard.hears_nothing();
                let _ = writeln!(
                    err,
                    "disk-guard: no watch on builds, so older ones stay: {error}"
                );
            }
        }
    }
    steps(&mut guard, STEP_EVERY, &mut wait, &mut desk, err);
    Ok(())
}

/// Makes a daemon's state folder. The system daemon's lets any account
/// through to its journal, but not list it: every other file there is
/// saved as root's alone, and what an earlier guard saved readable is made
/// so first. It's set on a folder that's there too, as a Mac's earlier
/// guard left it root's alone. On NixOS systemd opens the folder as the
/// unit starts, so what an earlier guard left is closed a moment after.
/// Clears, as a guard of `scope` starts over `places`, what one
/// before it left that nothing reads. What a guard killed part way
/// through a write left is nobody's now, wherever it writes: in its
/// state, in its folder for the boot, and beside its status, which is
/// another folder for the machine's guard, for an account's on a Mac
/// and for one whose state is named by hand. The machine's guard
/// keeps no survey, which no plan reads, so what a guard before it
/// kept goes too: from beside its memory, and from beside its status,
/// where one was kept for the boot and held in memory until the next.
fn clear_what_was_left(scope: Scope, places: &Places) {
    let beside_status = places.status.as_deref().and_then(Path::parent);
    let written = [
        Some(places.state.as_path()),
        places.boot.as_deref(),
        beside_status,
    ];
    for folder in written.into_iter().flatten() {
        crate::state::forget_part_written(folder);
    }
    if scope == Scope::System {
        crate::surveyed::forget(std::iter::once(places.state.as_path()).chain(beside_status));
    }
}

fn make_state(state: &Path, scope: Scope) -> io::Result<()> {
    let mode = match scope {
        Scope::User => 0o700,
        Scope::System => 0o711,
    };
    fs::DirBuilder::new()
        .recursive(true)
        .mode(mode)
        .create(state)?;
    match scope {
        Scope::User => Ok(()),
        Scope::System => {
            crate::state::private(state)?;
            fs::set_permissions(state, fs::Permissions::from_mode(mode))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Places, Scope, clear_what_was_left};
    use std::fs;
    use std::path::Path;

    /// Whether what was seeded in `folder` is there still: the part a
    /// writer that ended left, the survey kept, and the status.
    fn left(folder: &Path, part: &str) -> [bool; 3] {
        let part = folder.join(".writing").join(part);
        ["survey.json", "status.json"]
            .map(|name| folder.join(name).exists())
            .into_iter()
            .chain([part.exists()])
            .collect::<Vec<_>>()
            .try_into()
            .unwrap_or_default()
    }

    // The choices are made where a guard starts and nowhere else: an
    // account's guard that forgot its own survey there would have
    // each first plan after a restart survey for itself, and the
    // machine's left the part of the survey it no longer keeps
    // beside its status, held in memory until the next boot.
    #[test]
    fn a_guard_starting_clears_each_part_left_and_only_the_machines_its_surveys() {
        let mut ended = std::process::Command::new("true").spawn().unwrap();
        let part = format!("survey.json.{}.new", ended.id());
        ended.wait().unwrap();
        for (scope, boot, surveys) in [
            (Scope::User, Some("run"), [true, true, true]),
            (Scope::User, None, [true, true, true]),
            (Scope::System, None, [false, true, false]),
        ] {
            let home = tempfile::tempdir().unwrap();
            let folders = ["state", "run", "shown"].map(|name| home.path().join(name));
            for folder in &folders {
                fs::create_dir_all(folder.join(".writing")).unwrap();
                for name in ["survey.json", "status.json"] {
                    fs::write(folder.join(name), "{}").unwrap();
                }
                fs::write(folder.join(".writing").join(&part), "part").unwrap();
            }
            let [state, run, shown] = folders;
            let places = Places {
                state: state.clone(),
                status: Some(shown.join("status.json")),
                boot: boot.map(|_| run.clone()),
                processes: home.path().join("proc"),
                system: None,
                running: Vec::new(),
            };
            clear_what_was_left(scope, &places);
            let found = [&state, &run, &shown].map(|folder| left(folder, &part));
            let meant = [
                [surveys[0], true, false],
                [surveys[1], true, boot.is_none()],
                [surveys[2], true, false],
            ];
            assert_eq!(
                found, meant,
                "survey, status and part, in the state, the folder for the boot and \
                 beside the status, as a guard of {scope:?} starts with {boot:?} for the boot"
            );
        }
    }
}
