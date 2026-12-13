//! Whether the mycelium a process runs is still the one installed. A
//! node is restarted when its machine's configuration changes, but a
//! link's far end, started over SSH or by a provider's program, is not:
//! it would run the build it began with for as long as the link lasts,
//! and a newer build's facts or frames would never reach the other end.
//! So a far end watches what its search path names, and once that is
//! another build than the one it runs, it asks the `mycelium` named
//! there which build an end started now would run as. Where that
//! isn't this end's, or it doesn't say, the end ends, for its dialler
//! to start the new one. It keeps what it ended for, so the end
//! started next can tell where that ending changed nothing.

mod ended;

use std::env;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::future::Future;
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt as _;

use ended::Ended;
pub use ended::keep_in;

/// How often a far end looks at what is installed.
const LOOK_EVERY: Duration = Duration::from_secs(60);

/// The longest an end stays that was started as the build the end
/// before it ran as, before it ends for the same build again.
const STAYS_MOST: Duration = Duration::from_secs(3600);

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

/// Why the search path's `mycelium` named no build when it was asked
/// which it runs as ([`said_among`]), as an end's log says it.
#[derive(Debug, PartialEq, Eq)]
enum Unsaid {
    /// No search path is set, so there is none to ask.
    NoSearchPath,
    /// It couldn't be started, for what the system said of it.
    NotStarted(String),
    /// It was still running when the time it was given ended: one
    /// that said a path and stayed is as late as one that said nothing.
    Late(Duration),
    /// It wrote more than [`MOST_SAID`].
    Long,
    /// Its answer couldn't be read, or its end couldn't be waited for,
    /// for what the system said of it.
    Unread(String),
    /// It ended in failure, with this code, as a build from before the
    /// word does: one that ends a wrong ask as the shared table has
    /// it ends 64.
    Failed(i32),
    /// A signal ended it, this one where the system says which.
    Killed(Option<i32>),
    /// What it wrote is no one whole path ([`told`]).
    NoPath,
}

impl fmt::Display for Unsaid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSearchPath => f.write_str("no search path is set to find it by"),
            Self::NotStarted(why) => write!(f, "it couldn't be started: {why}"),
            Self::Late(within) => write!(f, "it was still running after {within:?}"),
            Self::Long => f.write_str("it wrote more than a path is long"),
            Self::Unread(why) => write!(f, "its answer couldn't be read: {why}"),
            Self::Failed(code) => write!(f, "it ended in failure, with {code}"),
            Self::Killed(Some(signal)) => write!(f, "signal {signal} ended it"),
            Self::Killed(None) => f.write_str("a signal ended it"),
            Self::NoPath => f.write_str("what it wrote is no one whole path"),
        }
    }
}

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
async fn said() -> Result<PathBuf, Unsaid> {
    said_among(env::vars_os(), SAID_WITHIN).await
}

/// The build the search path's `mycelium` says it runs as, or why it
/// named none: it doesn't say `within` that long, ends in failure, as a
/// build from before the word does, or no search path is set. What a
/// search path names may be a program that starts another, as a made
/// machine's is, which starts the build its node took once that take
/// has proved itself: only that program knows which, so it is asked
/// rather than read. Of `environment` it is given what a login sets
/// ([`LOGIN_SETS`]) and nothing else, since such a program may mark
/// what it starts so as to choose no second time, and this end may
/// carry that mark. One that hasn't said in time, or that writes more
/// than [`MOST_SAID`], is ended, though nothing it started is; and what
/// it writes of its trouble goes nowhere.
async fn said_among(
    environment: impl IntoIterator<Item = (OsString, OsString)>,
    within: Duration,
) -> Result<PathBuf, Unsaid> {
    let login: Vec<_> = environment
        .into_iter()
        .filter(|(name, _)| LOGIN_SETS.iter().any(|set| name == set))
        .collect();
    if !login.iter().any(|(name, _)| name == "PATH") {
        return Err(Unsaid::NoSearchPath);
    }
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
    let mut asking = asked
        .spawn()
        .map_err(|error| Unsaid::NotStarted(error.to_string()))?;
    let unread = |error: io::Error| Unsaid::Unread(error.to_string());
    let saying = asking
        .stdout
        .take()
        .ok_or_else(|| unread(io::ErrorKind::BrokenPipe.into()))?;
    let heard = async move {
        // A bound that fits no count reads nothing, rather than all.
        let most = u64::try_from(MOST_SAID).map_err(|_| Unsaid::Long)?;
        let mut answer = Vec::new();
        let mut saying = saying.take(most.saturating_add(1));
        let read = saying.read_to_end(&mut answer).await;
        read.map_err(unread)?;
        if answer.len() > MOST_SAID {
            return Err(Unsaid::Long);
        }
        let ended = asking.wait().await;
        let ended = ended.map_err(unread)?;
        if ended.success() {
            Ok(answer)
        } else {
            Err(ended
                .code()
                .map_or_else(|| Unsaid::Killed(ended.signal()), Unsaid::Failed))
        }
    };
    let answer = tokio::time::timeout(within, heard)
        .await
        .map_err(|_| Unsaid::Late(within))??;
    told(&answer).ok_or(Unsaid::NoPath)
}

/// Waits until a build other than `running` is installed, says which
/// in the log and keeps that it ends for it: the search path names
/// another, and the `mycelium` it names doesn't say that an end
/// started now would run as `running`. Never, where this process
/// can't say what it runs.
///
/// A search path may name a program that starts another build, as a
/// made machine's does once its node takes one: read alone, such a path
/// names another build than any end there runs, and each end would end
/// a minute in, for good (6 December 2026). So the program is asked, at
/// each look while the path names another, and the end stands for as
/// long as it says this end's own build. One that says another names
/// the build installed; one that says nothing, as a build from before
/// the word, leaves the path's reading to stand, and the end ends for
/// what the path names, the log saying it wasn't told and why.
pub async fn replaced(running: Option<PathBuf>) {
    let Some(running) = running else {
        return std::future::pending().await;
    };
    let named = || installed(env::var_os("PATH").as_deref());
    let before = ended::kept();
    let found = replaced_as(&running, named, said, before.as_ref()).await;
    if let Err(error) = ended::keep(&Ended::after(before.as_ref(), &running, &found)) {
        said!(
            "mycelium: what this end ends for wasn't kept ({error}), so the end started \
             next can't tell whether it was started as this build again"
        );
    }
    said!(
        "{} is installed now, so this link ends for it",
        found.display()
    );
}

/// As [`replaced`], by what `named` reads of the search path at each
/// look and what `says` hears of its program, asked only at a look
/// where the path names another build than `running`, and by what
/// the end `before` this one kept as it ended. Where that one ran as
/// `running` and ended for the build this one hears installed,
/// ending changed nothing: the log says so once, with what mends it,
/// and this end stays ([`stays_after`]) for as long as each look
/// hears that same build, ending at once for any other.
async fn replaced_as<N, S, F>(
    running: &Path,
    mut named: N,
    mut says: S,
    before: Option<&Ended>,
) -> PathBuf
where
    N: FnMut() -> Option<PathBuf>,
    S: FnMut() -> F,
    F: Future<Output = Result<PathBuf, Unsaid>>,
{
    let mut looking =
        tokio::time::interval_at(tokio::time::Instant::now() + LOOK_EVERY, LOOK_EVERY);
    // A look may start a program now, so looks missed while this
    // process was held aren't made up one after another.
    looking.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let began = tokio::time::Instant::now();
    let mut said_so = false;
    loop {
        looking.tick().await;
        let Some(named) = newer(running, named()) else {
            continue;
        };
        let found = match says().await {
            Ok(said) if said == running => continue,
            Ok(said) => said,
            Err(why) => {
                said!(
                    "mycelium: the search path names {}, another build than this end \
                     runs, and its program didn't say which an end started now would run \
                     as ({why}), so it is taken as installed",
                    named.display()
                );
                named
            }
        };
        let Some(times) = before.and_then(|before| before.again(running, &found)) else {
            return found;
        };
        let stays = stays_after(times);
        if began.elapsed() >= stays {
            return found;
        }
        if !std::mem::replace(&mut said_so, true) {
            said!(
                "mycelium: this end runs {}, as the end before it did that ended for {}, \
                 so what starts an end of this link names that build itself, whatever the \
                 search path names, and ending for it again changes nothing: this end \
                 stays {} min from its start before it does. Have the link key's command, \
                 or the program that starts this end, name {}",
                running.display(),
                found.display(),
                stays.as_secs() / 60,
                found.display()
            );
        }
    }
}

/// How long an end stays from its start before it ends again for the
/// build the `times` ends before it, in a row, ran as it does and
/// ended for: two looks after one, twice that after each more, and
/// [`STAYS_MOST`] at the most. Ending sooner changes nothing, since
/// what starts the next end names this build again; staying for good
/// would keep an end from ever running what a mended key names.
fn stays_after(times: u32) -> Duration {
    let looks = 2_u32.checked_pow(times).unwrap_or(u32::MAX);
    LOOK_EVERY.saturating_mul(looks).min(STAYS_MOST)
}

#[cfg(test)]
mod tests {
    use super::*;

    mod stays;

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

    /// The program a made machine's search path names all along,
    /// which starts the build its node took.
    fn image() -> PathBuf {
        PathBuf::from("/store/image/bin/mycelium")
    }

    // A made machine's take lays a build its search path doesn't name:
    // the path names the image's program, which starts the one taken.
    // On 6 December every link dialled into such a machine ended itself
    // a minute in, for good, as its far end read the image's as a newer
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
            std::future::ready(Ok(if asked < 3 {
                taken.clone()
            } else {
                next.clone()
            }))
        };
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&taken, || Some(image()), says, None);
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(next.clone()), "the build it says now");
        assert_eq!(started.elapsed(), LOOK_EVERY * 3, "at the third look");
        assert_eq!(asked, 3, "asked at each look, as the path named another");

        // One that says this end's build for good ends no link.
        let stands = replaced_as(
            &taken,
            || Some(image()),
            || std::future::ready(Ok(taken.clone())),
            None,
        );
        let stands = tokio::time::timeout(LOOK_EVERY * 30, stands).await;
        assert!(stands.is_err(), "it ended for {stands:?}");

        // One long in saying holds the looks behind it, and they
        // aren't made up for one after another: each look after it is
        // a whole look on, so no two programs are started at once.
        let mut asks = Vec::new();
        let says = || {
            asks.push(tokio::time::Instant::now());
            let (long, said) = match asks.len() {
                1 => (LOOK_EVERY * 5 / 2, taken.clone()),
                2 => (Duration::ZERO, taken.clone()),
                _ => (Duration::ZERO, next.clone()),
            };
            async move {
                tokio::time::sleep(long).await;
                Ok(said)
            }
        };
        let ended = replaced_as(&taken, || Some(image()), says, None);
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(next.clone()), "the build it says at last");
        assert_eq!(
            (asks[1] - asks[0], asks[2] - asks[1]),
            (LOOK_EVERY * 5 / 2, LOOK_EVERY),
            "asked again as the long answer came, then a whole look on"
        );

        // One that says nothing, as a build from before the word,
        // leaves the path's reading to stand, and the log says why it
        // wasn't told.
        assert_eq!(crate::lines::said(), [""; 0], "nothing said until now");
        let started = tokio::time::Instant::now();
        let says = || std::future::ready(Err(Unsaid::Late(SAID_WITHIN)));
        let ended = replaced_as(&taken, || Some(image()), says, None);
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(image()), "the build its path names");
        assert_eq!(started.elapsed(), LOOK_EVERY, "at its first look");
        assert_eq!(
            crate::lines::said(),
            [
                "mycelium: the search path names /store/image/bin/mycelium, another \
              build than this end runs, and its program didn't say which an end \
              started now would run as (it was still running after 10s), so it \
              is taken \
              as installed"
            ],
            "said once, with why"
        );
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
            std::future::ready(Ok(if asked < 2 {
                taken.clone()
            } else {
                trial.clone()
            }))
        };
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&taken, named, says, None);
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
        // What this test's own process carries that no login sets, as
        // a far end carries what its dialler's command gave it.
        let carried = env::vars_os()
            .filter_map(|(name, _)| name.into_string().ok())
            .find(|name| {
                let plain = |byte: u8| byte.is_ascii_uppercase() || byte == b'_';
                name.starts_with("CARGO_") && name.bytes().all(plain)
            })
            .expect("cargo sets its own where it runs a test");
        // Nothing to read and nowhere to write its trouble, held
        // where a shell can tell: Linux names what each is open on.
        // Run where this process's own are open on nothing already,
        // as in a build's sandbox, it holds neither.
        let on_nothing = if cfg!(target_os = "linux") {
            "[ /proc/self/fd/0 -ef /dev/null ] && [ /proc/self/fd/2 -ef /dev/null ]"
        } else {
            ":"
        };
        // It answers the word alone, and only where it was given the
        // home a login sets, not the mark this end was given nor
        // anything this process carries.
        let asked_from = program(
            dir.path(),
            &format!(
                "[ \"$*\" = \"ssh --runs\" ] && [ \"${{HOME-}}\" = /home/far ] \
                 && [ -z \"${{MYCELIUM_AS_TAKEN_FOLLOWED-}}\" ] && [ -z \"${{{carried}+set}}\" ] \
                 && {on_nothing} && echo /store/taken/bin/mycelium"
            ),
        );
        assert_eq!(
            said_among(asked_from.clone(), HEARD_WITHIN).await,
            Ok(PathBuf::from("/store/taken/bin/mycelium")),
            "asked the word with what a login sets and nothing else"
        );
        let no_path = asked_from.into_iter().filter(|(name, _)| name != "PATH");
        assert_eq!(
            said_among(no_path, HEARD_WITHIN).await,
            Err(Unsaid::NoSearchPath),
            "no search path, none to ask"
        );

        // As much as a path is long is heard whole.
        let most = tempfile::tempdir().expect("a temporary folder");
        let asked_from = program(most.path(), "printf '/%08190d\\n' 0");
        let longest = said_among(asked_from, HEARD_WITHIN).await;
        assert_eq!(
            longest.map(|path| path.as_os_str().len() + 1),
            Ok(MOST_SAID),
            "with its line's end, as much as is read"
        );

        // One that never stops writing is read no further than that,
        // however long it is given.
        let endless = tempfile::tempdir().expect("a temporary folder");
        let asked_from = program(endless.path(), "while :; do printf aaaaaaaa; done");
        let read = said_among(asked_from, Duration::from_secs(60 * 60));
        assert_eq!(
            tokio::time::timeout(HEARD_WITHIN, read).await.ok(),
            Some(Err(Unsaid::Long)),
            "given up on at the most a path is long, not when its time ends"
        );
    }

    // The end's log says which way its program named no build, so each
    // is told from the others, in the words the log carries.

    #[tokio::test]
    async fn each_way_the_paths_program_names_no_build_is_told_from_the_others() {
        let none = tempfile::tempdir().expect("a temporary folder");
        let names_none = [(OsString::from("PATH"), none.path().into())];
        let unstarted = said_among(names_none, HEARD_WITHIN).await;
        let unstarted = unstarted.expect_err("a search path that names none");
        let missing = fs::metadata(none.path().join("mycelium")).expect_err("none there");
        assert_eq!(
            (&unstarted, unstarted.to_string()),
            (
                &Unsaid::NotStarted(missing.to_string()),
                format!("it couldn't be started: {missing}")
            ),
            "with what the system said of it, whole"
        );

        for (script, unsaid, words) in [
            (
                // As a build from before the word ends a wrong ask.
                "echo unexpected argument >&2; exit 64",
                Unsaid::Failed(64),
                "it ended in failure, with 64",
            ),
            (
                "echo /store/taken/bin/mycelium; exit 1",
                Unsaid::Failed(1),
                "it ended in failure, with 1",
            ),
            ("kill -9 $$", Unsaid::Killed(Some(9)), "signal 9 ended it"),
            (
                "echo bin/mycelium",
                Unsaid::NoPath,
                "what it wrote is no one whole path",
            ),
            (
                "printf '/%08191d\\n' 0",
                Unsaid::Long,
                "it wrote more than a path is long",
            ),
        ] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let asked_from = program(dir.path(), script);
            let said = said_among(asked_from, HEARD_WITHIN).await;
            let said = said.map_err(|unsaid| (unsaid.to_string(), unsaid));
            assert_eq!(said, Err((words.to_owned(), unsaid)), "{script}");
        }

        // One that said its path, closed what it writes to and stayed
        // is given up on as one that said nothing: the wait for its
        // end is within its time too.
        let stays = tempfile::tempdir().expect("a temporary folder");
        let said_and_stays = "echo /store/taken/bin/mycelium; exec >&-; while :; do :; done";
        let within = Duration::from_millis(250);
        let stayed = said_among(program(stays.path(), said_and_stays), within);
        assert_eq!(
            tokio::time::timeout(HEARD_WITHIN, stayed).await.ok(),
            Some(Err(Unsaid::Late(within))),
            "one that said and stayed is as late as one that said nothing"
        );
        assert_eq!(
            [
                Unsaid::Late(Duration::from_secs(10)).to_string(),
                Unsaid::Killed(None).to_string(),
                Unsaid::NoSearchPath.to_string(),
                Unsaid::Unread("broken pipe".to_owned()).to_string(),
            ],
            [
                "it was still running after 10s",
                "a signal ended it",
                "no search path is set to find it by",
                "its answer couldn't be read: broken pipe",
            ],
            "the words of those no program here is driven to"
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
            Ok(PathBuf::from("/store/taken/bin/mycelium")),
            "one that says in time is heard"
        );

        fs::write(&held, "").expect("a hold");
        // One given up on before it began leaves no number of its own
        // to look for, so it is asked again, given twice as long, until
        // the one given up on had begun.
        let mut within = Duration::from_millis(250);
        let number = loop {
            fs::remove_file(&began).expect("the number of the one before");
            fs::write(&began, "").expect("no number yet");
            // Given up on by this ask, not by the test: one that
            // waited on would hold the test for good.
            let given_up = said_among(asked_from.clone(), within);
            assert_eq!(
                tokio::time::timeout(HEARD_WITHIN, given_up).await.ok(),
                Some(Err(Unsaid::Late(within))),
                "given up on, and no answer heard"
            );
            let number = fs::read_to_string(&began).expect("its number, or none yet");
            if let Ok(number) = number.trim().parse() {
                break number;
            }
            within *= 2;
            assert!(within < HEARD_WITHIN, "it never began");
        };
        let program = rustix::process::Pid::from_raw(number).expect("a process's number");
        let gone = async {
            while rustix::process::test_kill_process(program).is_ok() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let gone = tokio::time::timeout(HEARD_WITHIN, gone).await;
        assert!(gone.is_ok(), "it was ended as it was given up on");
    }
}
