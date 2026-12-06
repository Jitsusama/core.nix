//! Whether the mycelium a process runs is still the one installed. A
//! node is restarted when its machine's configuration changes, but a
//! link's far end, started over SSH or by a provider's program, is not:
//! it would run the build it began with for as long as the link lasts,
//! and a newer build's facts or frames would never reach the other end.
//! So a far end watches what its search path names, and once that is
//! another build than the one it runs, it asks the `mycelium` named
//! there which build an end started now would run as. Where that
//! isn't this end's, or it doesn't say, the end ends, for its dialler
//! to start the new one.

use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::future::Future;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt as _;

/// How often a far end looks at what is installed.
const LOOK_EVERY: Duration = Duration::from_secs(60);

/// How long the search path's `mycelium` is given to say what it runs
/// as, each time it is asked.
const SAID_WITHIN: Duration = Duration::from_secs(10);

/// The most of its answer that is read: more than any path is long.
/// One that writes more has said no path, and is ended.
const MOST_SAID: usize = 8 * 1024;

/// What a far end asks the search path's `mycelium`, to hear which
/// build an end started now would run as ([`said`]): the program's own
/// path, printed and nothing done. A build from before the word
/// refuses it, which is heard as no answer.
pub const RUNS: [&str; 2] = ["ssh", "--runs"];

/// What of its environment a far end gives the search path's
/// `mycelium` as it asks ([`said_among`]): what a login over SSH sets.
const LOGIN_SETS: [&str; 5] = ["PATH", "HOME", "USER", "LOGNAME", "SHELL"];

/// The `mycelium` that the search path `path` names first, with every
/// link on the way resolved, as a shell starting `mycelium` would run it.
#[must_use]
pub fn installed(path: Option<&OsStr>) -> Option<PathBuf> {
    env::split_paths(path?)
        .map(|folder| folder.join("mycelium"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| fs::canonicalize(found).ok())
}

/// The build installed now, if it isn't `running`, the one this process
/// began as.
#[must_use]
pub fn newer(running: &Path, installed: Option<PathBuf>) -> Option<PathBuf> {
    installed.filter(|found| found != running)
}

/// The build this process began as, with every link resolved, read once
/// at its start: a link resolved later may name a newer build already.
#[must_use]
pub fn running() -> Option<PathBuf> {
    env::current_exe().and_then(fs::canonicalize).ok()
}

/// The build `answer` names, as the search path's `mycelium` printed
/// it when asked what it runs as ([`RUNS`]): one line that is a path
/// whole from the root, and nothing else. Its bytes are taken as they
/// are, since a path need be no text.
#[must_use]
pub fn told(answer: &[u8]) -> Option<PathBuf> {
    let line = answer.strip_suffix(b"\n").unwrap_or(answer);
    let path = Path::new(OsStr::from_bytes(line));
    (!line.contains(&b'\n') && path.is_absolute()).then(|| path.to_owned())
}

/// The build the search path's `mycelium` says it runs as
/// ([`said_among`]), asked from this process's environment and given
/// [`SAID_WITHIN`] to say it.
async fn said() -> Option<PathBuf> {
    said_among(env::vars_os(), SAID_WITHIN).await
}

/// The build the search path's `mycelium` says it runs as, or none
/// where it doesn't say `within` that long, ends in failure or no
/// search path is set, as a build from before the word says none. What
/// a search path names may be a program that starts another, as a
/// room's is, which starts the build its node took once that take has
/// proved itself: only that program knows which, so it is asked rather
/// than read. Of `environment` it is given what a login sets
/// ([`LOGIN_SETS`]) and nothing else, since such a program may mark
/// what it starts so as to choose no second time, and this end may
/// carry that mark. One that hasn't said in time, or that writes more
/// than [`MOST_SAID`], is ended, though nothing it started is; and
/// what it writes of its trouble goes nowhere.
async fn said_among(
    environment: impl IntoIterator<Item = (OsString, OsString)>,
    within: Duration,
) -> Option<PathBuf> {
    let login: Vec<_> = environment
        .into_iter()
        .filter(|(name, _)| LOGIN_SETS.iter().any(|set| name == set))
        .collect();
    login.iter().find(|(name, _)| name == "PATH")?;
    let mut asked = tokio::process::Command::new("mycelium");
    asked
        .args(RUNS)
        .env_clear()
        .envs(login)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    // Dropped with what it is moved into, which ends it.
    let mut asking = asked.spawn().ok()?;
    let saying = asking.stdout.take()?;
    let heard = async move {
        let most = u64::try_from(MOST_SAID).ok()?.saturating_add(1);
        let mut answer = Vec::new();
        saying.take(most).read_to_end(&mut answer).await.ok()?;
        if answer.len() > MOST_SAID {
            return None;
        }
        asking.wait().await.ok()?.success().then_some(answer)
    };
    let answer = tokio::time::timeout(within, heard).await.ok()??;
    told(&answer)
}

/// Waits until a build other than `running` is installed, and says
/// which: the search path names another, and the `mycelium` it names
/// doesn't say that an end started now would run as `running`. Never,
/// where this process can't say what it runs.
///
/// A search path may name a program that starts another build, as a
/// room's does once its node takes one: read alone, such a path names
/// another build than any end there runs, and each end would end a
/// minute in, for good (6 December 2026). So the program is asked, at
/// each look while the path names another, and the end stands for as
/// long as it says this end's own build. One that says another names
/// the build installed; one that says nothing, as a build from before
/// the word, leaves the path's reading to stand, and the end ends for
/// what the path names, the log saying it wasn't told.
pub async fn replaced(running: Option<PathBuf>) -> PathBuf {
    let Some(running) = running else {
        return std::future::pending().await;
    };
    let named = || installed(env::var_os("PATH").as_deref());
    replaced_as(&running, named, said).await
}

/// As [`replaced`], by what `named` reads of the search path at each
/// look and what `says` hears of its program, asked only at a look
/// where the path names another build than `running`.
async fn replaced_as<N, S, F>(running: &Path, mut named: N, mut says: S) -> PathBuf
where
    N: FnMut() -> Option<PathBuf>,
    S: FnMut() -> F,
    F: Future<Output = Option<PathBuf>>,
{
    let mut looking =
        tokio::time::interval_at(tokio::time::Instant::now() + LOOK_EVERY, LOOK_EVERY);
    // A look may start a program now, so looks missed while this
    // process was held aren't made up one after another.
    looking.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        looking.tick().await;
        let Some(named) = newer(running, named()) else {
            continue;
        };
        match says().await {
            Some(said) if said == running => {}
            Some(said) => return said,
            None => {
                said!(
                    "mycelium: the search path names {}, another build than this end \
                     runs, and its program didn't say which an end started now would run \
                     as, so it is taken as installed",
                    named.display()
                );
                return named;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a test gives a stand-in it wrote a moment ago to say:
    /// longer than an end gives, since a loaded machine starts one
    /// slowly.
    const HEARD_WITHIN: Duration = Duration::from_secs(30);

    /// A build named `name` in `store`, as an executable file.
    fn build(store: &Path, name: &str) -> PathBuf {
        let bin = store.join(name).join("bin");
        fs::create_dir_all(&bin).expect("a build's folder");
        let program = bin.join("mycelium");
        fs::write(&program, "#!/bin/sh\n").expect("a build");
        program
    }

    #[test]
    fn the_first_mycelium_the_search_path_names_is_the_one_installed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let empty = dir.path().join("empty");
        fs::create_dir_all(&empty).expect("a folder");
        let first = build(dir.path(), "first");
        let second = build(dir.path(), "second");
        let path: OsString = env::join_paths([
            empty,
            first.parent().expect("its bin").to_owned(),
            second.parent().expect("its bin").to_owned(),
        ])
        .expect("a search path");
        assert_eq!(
            installed(Some(&path)),
            fs::canonicalize(&first).ok(),
            "a folder without one is passed over, and the first found is taken"
        );
        assert_eq!(installed(None), None, "no search path names nothing");
    }

    #[test]
    fn a_profile_moved_to_another_build_names_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let old = build(dir.path(), "old");
        let new = build(dir.path(), "new");
        let profile = dir.path().join("profile");
        std::os::unix::fs::symlink(old.parent().expect("its bin"), &profile).expect("linked");
        let path = profile.clone().into_os_string();
        let running = installed(Some(&path)).expect("the old build");

        assert_eq!(
            newer(&running, installed(Some(&path))),
            None,
            "while the profile names it, the build running is the one installed"
        );
        fs::remove_file(&profile).expect("unlinked");
        std::os::unix::fs::symlink(new.parent().expect("its bin"), &profile).expect("relinked");
        assert_eq!(
            newer(&running, installed(Some(&path))),
            fs::canonicalize(&new).ok(),
            "once it names another, that one is newer"
        );
    }

    /// The program a room's search path names all along, which starts
    /// the build its node took.
    fn image() -> PathBuf {
        PathBuf::from("/store/image/bin/mycelium")
    }

    // A room's take lays a build its search path doesn't name: the path
    // names the image's program, which starts the one taken. On
    // 6 December every link dialled into such a room ended itself a
    // minute in, for good, as its far end read the image's as a newer
    // build installed.
    #[tokio::test(start_paused = true)]
    async fn a_far_end_stands_while_its_paths_program_runs_its_build() {
        let taken = PathBuf::from("/store/taken/bin/mycelium");
        let next = PathBuf::from("/store/next/bin/mycelium");

        // The path names the image's all along. Its program says the
        // build this end runs at two looks, then the one taken since.
        let mut asked = 0;
        let says = || {
            asked += 1;
            std::future::ready(Some(if asked < 3 {
                taken.clone()
            } else {
                next.clone()
            }))
        };
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&taken, || Some(image()), says);
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(next.clone()), "the build it says now");
        assert_eq!(started.elapsed(), LOOK_EVERY * 3, "at the third look");
        assert_eq!(asked, 3, "asked at each look, as the path named another");

        // One that says this end's build for good ends no link.
        let stands = replaced_as(
            &taken,
            || Some(image()),
            || std::future::ready(Some(taken.clone())),
        );
        let stands = tokio::time::timeout(LOOK_EVERY * 30, stands).await;
        assert!(stands.is_err(), "it ended for {stands:?}");

        // One that says nothing, as a build from before the word,
        // leaves the path's reading to stand.
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&taken, || Some(image()), || std::future::ready(None));
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(image()), "the build its path names");
        assert_eq!(started.elapsed(), LOOK_EVERY, "at its first look");
    }

    // Where the path names the build an end runs, nothing is installed
    // in its place and no program is started to say so: a machine with
    // no such program moves its path alone.
    #[tokio::test(start_paused = true)]
    async fn a_far_end_whose_path_names_its_build_asks_nothing_until_it_names_another() {
        let taken = PathBuf::from("/store/taken/bin/mycelium");
        let next = PathBuf::from("/store/next/bin/mycelium");
        let trial = PathBuf::from("/store/trial/bin/mycelium");

        // The path names this end's build at two looks and another
        // from the third, whose program says this end's build at that
        // look and a third build at the next.
        let mut looked = 0;
        let named = || {
            looked += 1;
            Some(if looked < 3 {
                taken.clone()
            } else {
                next.clone()
            })
        };
        let mut asked = 0;
        let says = || {
            asked += 1;
            std::future::ready(Some(if asked < 2 {
                taken.clone()
            } else {
                trial.clone()
            }))
        };
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&taken, named, says);
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(
            newer.ok(),
            Some(trial.clone()),
            "the build its program says, over the one its path names"
        );
        assert_eq!(started.elapsed(), LOOK_EVERY * 4, "at the fourth look");
        assert_eq!(asked, 2, "asked at no look where the path named its build");
    }

    #[test]
    fn what_the_paths_program_says_it_runs_as_is_one_whole_path() {
        assert_eq!(
            told(b"/nix/store/taken/bin/mycelium\n"),
            Some(PathBuf::from("/nix/store/taken/bin/mycelium")),
        );
        for other in [
            &b"bin/mycelium\n"[..],
            b"",
            b"\n",
            b"/nix/store/a\n/nix/store/b\n",
            b"error: unexpected argument '--runs' found\n",
        ] {
            assert_eq!(told(other), None, "{}", String::from_utf8_lossy(other));
        }
        assert_eq!(
            told(b"/nix/store/\xff/bin/mycelium\n"),
            Some(PathBuf::from(OsStr::from_bytes(
                b"/nix/store/\xff/bin/mycelium"
            ))),
            "a path that is no text is a path all the same"
        );
    }

    /// A program named `mycelium` in a folder of its own below `dir`,
    /// which runs `script`, and the environment a far end there would
    /// ask it from: a search path naming it alone, a home, and a mark
    /// such a program lays on what it starts.
    fn program(dir: &Path, script: &str) -> Vec<(OsString, OsString)> {
        let bin = dir.join("bin");
        fs::create_dir_all(&bin).expect("a folder");
        crate::stand_in::program(&bin.join("mycelium"), &format!("#!/bin/sh\n{script}\n"));
        [
            ("PATH", bin.into_os_string()),
            ("HOME", "/home/far".into()),
            ("MYCELIUM_AS_TAKEN_FOLLOWED", "1".into()),
        ]
        .map(|(name, value)| (OsString::from(name), value))
        .to_vec()
    }

    #[tokio::test]
    async fn the_paths_program_is_asked_as_a_login_starts_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        // It answers the word alone, and only where it was given the
        // home a login sets and not the mark this end carries.
        let asked_from = program(
            dir.path(),
            "[ \"$*\" = \"ssh --runs\" ] && [ \"${HOME-}\" = /home/far ] \
             && [ -z \"${MYCELIUM_AS_TAKEN_FOLLOWED-}\" ] && echo /store/taken/bin/mycelium",
        );
        assert_eq!(
            said_among(asked_from.clone(), HEARD_WITHIN).await,
            Some(PathBuf::from("/store/taken/bin/mycelium")),
            "asked the word with what a login sets and nothing else"
        );
        let no_path = asked_from.into_iter().filter(|(name, _)| name != "PATH");
        assert_eq!(
            said_among(no_path, HEARD_WITHIN).await,
            None,
            "no search path, none to ask"
        );

        let old = tempfile::tempdir().expect("a temporary folder");
        let asked_from = program(old.path(), "echo unexpected argument >&2; exit 2");
        assert_eq!(
            said_among(asked_from, HEARD_WITHIN).await,
            None,
            "a build from before the word"
        );

        let failed = tempfile::tempdir().expect("a temporary folder");
        let asked_from = program(failed.path(), "echo /store/taken/bin/mycelium; exit 1");
        assert_eq!(
            said_among(asked_from, HEARD_WITHIN).await,
            None,
            "one that said a path and failed"
        );

        let long = tempfile::tempdir().expect("a temporary folder");
        let asked_from = program(
            long.path(),
            "printf /; i=0; while [ $i -lt 9000 ]; do printf a; i=$((i+1)); done; echo",
        );
        assert_eq!(
            said_among(asked_from, HEARD_WITHIN).await,
            None,
            "one that wrote more than a path is long"
        );
    }

    // A program that doesn't answer would hold a far end's look, and
    // each one after, for as long as it stood. The clock is the
    // machine's own here, since a paused one runs past a program that
    // is still starting.
    #[tokio::test]
    async fn a_paths_program_that_says_nothing_in_time_is_given_up_on_and_ended() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (held, began) = (dir.path().join("held"), dir.path().join("began"));
        // It leaves its process's number as it begins, and says what
        // it runs as only once nothing holds it. It waits by the
        // shell's own words, since its search path names no other
        // program.
        let slow = format!(
            "echo $$ > {began}; while [ -e {held} ]; do :; done; echo /store/taken/bin/mycelium",
            began = began.display(),
            held = held.display(),
        );
        let asked_from = program(dir.path(), &slow);

        assert_eq!(
            said_among(asked_from.clone(), HEARD_WITHIN).await,
            Some(PathBuf::from("/store/taken/bin/mycelium")),
            "one that says in time is heard"
        );

        fs::write(&held, "").expect("a hold");
        let within = Duration::from_millis(500);
        assert_eq!(
            said_among(asked_from, within).await,
            None,
            "given up on, and no answer heard"
        );
        // One given up on before it began left no number of its own:
        // then the file holds none, or the number of the one before
        // it, which is gone already.
        let number = fs::read_to_string(&began).ok();
        let number = number.and_then(|number| number.trim().parse().ok());
        let program = number.and_then(rustix::process::Pid::from_raw);
        let gone = async {
            while program.is_some_and(|it| rustix::process::test_kill_process(it).is_ok()) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let gone = tokio::time::timeout(HEARD_WITHIN, gone).await;
        assert!(gone.is_ok(), "it was ended as it was given up on");
    }
}
