//! Root's own copies of repositories, and what it checks of a main's head
//! before anything is built from it: that it descends from what the machine
//! last had, and that a key root trusts signed it. The machine's own
//! repository is one; each input that follows its own main is another.

use crate::config::{Config, Follow, Signers};
use crate::hosted;
use crate::run::{self, Failure};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

/// The ref main is kept at in root's copy.
const MAIN: &str = "refs/heads/main";

/// How long a failed fetch waits before each try again. A host under load
/// refuses a fetch and asks for one later: on 9 November at 12:30 one
/// answered "memory budget exhausted on this instance; retry with backoff",
/// and the whole update failed on that one answer, while merges waited for
/// a switch. Fetches change nothing until they succeed, so trying again is
/// safe, and a minute and a quarter is little beside a build.
pub const FETCH_AGAIN: [Duration; 2] = [Duration::from_secs(15), Duration::from_secs(60)];

/// The bytes a second under which a transfer over HTTP has stalled, once
/// it has stayed under them for `STALLED_FOR` seconds. On 13 November at
/// 01:06 a host whose writing server was wedged took an `ls-remote` for
/// main and never answered it, and the update waited 7.5 minutes until it
/// was stopped by hand, while the same read from elsewhere took a second.
/// Git has no time limit of its own, so a stall ends the read, and the
/// read is tried again like a refused fetch.
const STALLED_UNDER: &str = "1000";
/// How long a transfer stays under `STALLED_UNDER` before git ends it.
const STALLED_FOR: &str = "60";

/// `command`, a git, told to end a transfer over HTTP that has stalled
/// rather than wait on it for good.
pub fn ending_stalls(command: &mut Command) -> &mut Command {
    command
        .env("GIT_HTTP_LOW_SPEED_LIMIT", STALLED_UNDER)
        .env("GIT_HTTP_LOW_SPEED_TIME", STALLED_FOR)
}

/// The one signature state that counts: good, by a key trusted. For SSH
/// that's a signer in the allowed-signers file, and `U` is a good signature
/// by anyone else. For PGP it's a key in root's keyring, each of which
/// is trusted ultimately as it's imported.
const GOOD: &str = "G";

/// A repository root keeps a bare copy of, and whose signatures count.
pub struct Repo<'a> {
    config: &'a Config,
    url: &'a str,
    branch: &'a str,
    signers: &'a Signers,
    copy: PathBuf,
    keyring: PathBuf,
    /// What answers call its main: main, or an input's.
    pub called: String,
}

impl<'a> Repo<'a> {
    /// The machine's own repository.
    pub fn main(config: &'a Config) -> Repo<'a> {
        Repo {
            config,
            url: &config.repository,
            branch: &config.branch,
            signers: &config.signers,
            copy: config.repository_copy(),
            keyring: config.keyring(),
            called: "main".to_owned(),
        }
    }

    /// The repository of the input the flake calls `name`.
    pub fn followed(config: &'a Config, name: &str, follow: &'a Follow) -> Repo<'a> {
        let folder = config.follows_folder();
        // An input of an input is named by its path, core/mycelium, and its
        // copy sits at that path, in a folder named for its parent beside
        // the parent's own copy (core.git). A copy's path goes into a
        // git+file URL, which Nix decodes, so an escape such as %2F in a
        // file's name would lead Nix to a copy that isn't there.
        Repo {
            config,
            url: &follow.repository,
            branch: &follow.branch,
            signers: &follow.signers,
            copy: folder.join(format!("{name}.git")),
            keyring: folder.join(format!("{name}.gnupg")),
            called: format!("{name}'s main"),
        }
    }
}

/// Root's git, in root's copy, with nothing of anyone's configuration.
pub fn git(repo: &Repo) -> Command {
    let mut command = run::command(&repo.config.tools.git, &repo.config.state);
    ending_stalls(&mut command)
        .env("GNUPGHOME", &repo.keyring)
        .arg("-C")
        .arg(&repo.copy);
    command
}

/// Makes root's copy, empty, when there isn't one.
pub fn make_copy(repo: &Repo) -> Result<(), Failure> {
    if repo.copy.join("HEAD").exists() {
        return Ok(());
    }
    fs::create_dir_all(&repo.copy)
        .map_err(|e| Failure::new(format!("{}: {e}", repo.copy.display())))?;
    run::output(
        git(repo),
        "making root's copy",
        ["init", "--quiet", "--bare"],
    )?;
    Ok(())
}

/// Whether root's copy can read `commit`.
pub fn has(repo: &Repo, commit: &str) -> bool {
    git(repo)
        .args(["cat-file", "-e", &format!("{commit}^{{commit}}")])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Whether `commit`'s tree has a file at `path`, told apart from a
/// commit git can't read by asking `has` first.
pub fn holds_file(repo: &Repo, commit: &str, path: &str) -> bool {
    git(repo)
        .args(["cat-file", "-e", &format!("{commit}:{path}")])
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Fetches main into root's copy, whole, and gives its head.
pub fn fetch(repo: &Repo) -> Result<String, Failure> {
    fetched(repo, &repo.config.fetch_again)
}

/// Fetches main into root's copy as `fetch` does, but tries only once, for
/// a fetch that settles nothing the copy can't already: a host out of
/// reach would otherwise cost a minute and a quarter it needn't.
pub fn fetch_once(repo: &Repo) -> Result<String, Failure> {
    fetched(repo, &[])
}

fn fetched(repo: &Repo, waits: &[Duration]) -> Result<String, Failure> {
    make_copy(repo)?;
    let refspec = format!("+refs/heads/{}:{MAIN}", repo.branch);
    retried(waits, thread::sleep, || {
        run::output(
            git(repo),
            &format!("fetching {}", repo.called),
            ["fetch", "--quiet", "--no-tags", repo.url, &refspec],
        )
    })?;
    run::output(
        git(repo),
        &format!("reading {}", repo.called),
        ["rev-parse", "--verify", MAIN],
    )
}

/// Fetches `commit` into root's copy by its id, with its history. A lock
/// can pin an input at a commit off its main, as one taken from a branch
/// does, which fetching main never brings, and without it whether the
/// input builds a held commit can't be told. Git's protocol serves a
/// commit asked for by its whole id; anything else would be read as a
/// ref, or a refspec that writes one, so nothing else is asked for.
pub fn fetch_commit(repo: &Repo, commit: &str) -> Result<(), Failure> {
    if !hosted::is_commit(commit) {
        return Err(Failure::new(format!(
            "what the build reads of {} isn't a whole commit id, so it wasn't fetched",
            repo.called
        )));
    }
    make_copy(repo)?;
    retried(&repo.config.fetch_again, thread::sleep, || {
        run::output(
            git(repo),
            &format!("fetching {} for {}", short(commit), repo.called),
            ["fetch", "--quiet", "--no-tags", repo.url, commit],
        )
    })?;
    Ok(())
}

/// What `attempt` gives, tried again after each of `waits` while it fails,
/// with the last failure once they run out.
pub fn retried<T>(
    waits: &[Duration],
    wait: impl Fn(Duration),
    mut attempt: impl FnMut() -> Result<T, Failure>,
) -> Result<T, Failure> {
    let mut waits = waits.iter();
    loop {
        match attempt() {
            Ok(done) => return Ok(done),
            Err(failed) => match waits.next() {
                Some(each) => wait(*each),
                None => return Err(failed),
            },
        }
    }
}

/// Whether `newer` descends from `older`, so main wasn't rewritten or
/// taken back past what the machine runs. An `older` root's copy hasn't
/// got isn't in `newer`'s history, which it holds whole. Each answer is
/// read from the first parents where they give one, as they do for a
/// main that moves by merging onto itself, gone on or taken back; only
/// what they don't settle walks the whole history, which a stop ends.
pub fn descends(repo: &Repo, older: &str, newer: &str) -> Result<bool, Failure> {
    if !has(repo, older) {
        return Ok(false);
    }
    let onward = among_first_parents(repo, older, newer, 0)?;
    if onward == Some(true) {
        return Ok(true);
    }
    // A commit can't descend from one of its own first parents, history
    // having no cycles; the parents start past `older` itself, so a
    // `newer` named otherwise than `older` isn't taken as before it.
    let back = among_first_parents(repo, newer, older, 1)?;
    if back == Some(true) {
        return Ok(false);
    }
    let why = if onward.is_some() && back.is_some() {
        "neither is among the other's nearest first parents"
    } else {
        "their first parents couldn't be read"
    };
    eprintln!(
        "{} and {} in {}: {why}, so the whole history \
         between them is walked",
        short(older),
        short(newer),
        repo.called
    );
    let began = Instant::now();
    // No commit graph is read: a hosted copy borrows a checkout's objects,
    // where its account could write a graph naming parents of its own, and
    // git trusts a graph's parents without reading the commits they name.
    let mut walk = git(repo);
    walk.args(["-c", "core.commitGraph=false"])
        .args([
            "merge-base",
            "--is-ancestor",
            "--end-of-options",
            older,
            newer,
        ])
        .stderr(std::process::Stdio::null());
    let what = format!("checking {}'s history", repo.called);
    let ((), status) = run::reading(walk, &what, |_| ((), run::Hearing::All))?;
    eprintln!(
        "walking {}'s history between {} and {} took {} s",
        repo.called,
        short(older),
        short(newer),
        began.elapsed().as_secs()
    );
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(Failure::new(format!(
            "checking {}'s history failed ({status}): is {} in it?",
            repo.called,
            short(older)
        ))),
    }
}

/// How many of a commit's first parents are read for another before the
/// whole history is walked. It bounds what a miss costs: up to this many
/// commits read each way, signed ones of about a kilobyte each, so twice
/// this many at most, and then the walk.
/// It is many times the longest gap seen between two switches, 1,721
/// merges on 4 December, so an earlier main is found long before it.
const FIRST_PARENTS: &str = "100000";

/// Whether `older` is one of `newer`'s nearest first parents, past the
/// first `past` of them, which a main that moves only by merging onto
/// itself holds every earlier main as. Read from the commits themselves,
/// as `descends` reads them, line by line, and ended at the first match,
/// so a hit costs only the commits up to it. The whole walk can paint
/// back through every commit a merge brought in, dates and all: millions,
/// and gigabytes, once a repository's history is imported. A miss isn't
/// an answer, only a sign the walk must say. A match is one whatever the
/// read did after it, since each id it says was reached by reading real
/// first parents; a read that failed before one says nothing either way,
/// and is none.
fn among_first_parents(
    repo: &Repo,
    older: &str,
    newer: &str,
    past: usize,
) -> Result<Option<bool>, Failure> {
    let mut read = git(repo);
    read.args(["-c", "core.commitGraph=false"])
        .args([
            "rev-list",
            "--first-parent",
            "--max-count",
            FIRST_PARENTS,
            "--end-of-options",
            newer,
        ])
        .stderr(std::process::Stdio::null());
    let what = format!("reading {}'s first parents", repo.called);
    let (found, status) = run::reading(read, &what, |said| {
        let found = BufReader::new(said)
            .lines()
            .map_while(Result::ok)
            .skip(past)
            .any(|commit| commit == older);
        // A read with no match has been read to its end already.
        let heard = if found {
            run::Hearing::Enough
        } else {
            run::Hearing::All
        };
        (found, heard)
    })?;
    Ok((found || status.success()).then_some(found))
}

/// The file at `path` in `commit`, or none when the commit hasn't one.
pub fn show(repo: &Repo, commit: &str, path: &str) -> Option<String> {
    let out = git(repo)
        .args(["show", &format!("{commit}:{path}")])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The tree `path` is in `commit`, the commit's whole tree for an empty
/// `path`, or none when root's copy can't read the commit or it has no
/// such path.
pub fn tree(repo: &Repo, commit: &str, path: &str) -> Option<String> {
    let out = git(repo)
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{commit}}:{path}"),
        ])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Puts the PGP keys that count in root's keyring, made afresh each
/// time so a key taken out of the config stops counting.
pub fn keyring(repo: &Repo) -> Result<(), Failure> {
    let config = repo.config;
    let keyring = &repo.keyring;
    let _ = fs::remove_dir_all(keyring);
    fs::create_dir_all(keyring).map_err(|e| Failure::new(format!("{}: {e}", keyring.display())))?;
    set_private(keyring)?;
    // Nothing here needs a secret key, so no agent: one started on a
    // keyring made afresh each time would be one more left at every ask.
    let settings = keyring.join("gpg.conf");
    fs::write(&settings, "no-autostart\n")
        .map_err(|e| Failure::new(format!("{}: {e}", settings.display())))?;
    for key in &repo.signers.openpgp {
        let mut gpg = run::command(&config.tools.gpg, &config.state);
        gpg.env("GNUPGHOME", keyring);
        run::output(
            gpg,
            "reading a signer's key",
            [
                "--batch".as_ref(),
                "--quiet".as_ref(),
                "--import".as_ref(),
                key.as_os_str(),
            ],
        )?;
    }
    if repo.signers.openpgp.is_empty() {
        return Ok(());
    }
    // Every key here is one the config trusts, so each is trusted
    // ultimately, which is what makes its signatures good rather than of
    // unknown validity.
    let mut gpg = run::command(&config.tools.gpg, &config.state);
    gpg.env("GNUPGHOME", keyring);
    let listed = run::output(
        gpg,
        "listing the signers' keys",
        ["--batch", "--with-colons", "--list-keys"],
    )?;
    let trust = listed
        .lines()
        .filter_map(|l| l.strip_prefix("fpr:::::::::"))
        .filter_map(|l| l.split(':').next())
        .fold(String::new(), |mut trust, fpr| {
            trust.push_str(fpr);
            trust.push_str(":6:\n");
            trust
        });
    let trusted = keyring.join("trust");
    fs::write(&trusted, trust).map_err(|e| Failure::new(format!("{}: {e}", trusted.display())))?;
    let mut gpg = run::command(&config.tools.gpg, &config.state);
    gpg.env("GNUPGHOME", keyring);
    run::output(
        gpg,
        "trusting the signers' keys",
        [
            "--batch".as_ref(),
            "--quiet".as_ref(),
            "--import-ownertrust".as_ref(),
            trusted.as_os_str(),
        ],
    )?;
    Ok(())
}

fn set_private(dir: &Path) -> Result<(), Failure> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| Failure::new(format!("{}: {e}", dir.display())))
}

/// Whether a key that counts signed `commit`, by what git says of it.
pub fn signed(repo: &Repo, commit: &str) -> Result<Result<(), String>, Failure> {
    let tools = &repo.config.tools;
    let mut command = git(repo);
    command
        .arg("-c")
        .arg(format!("gpg.program={}", tools.gpg.display()))
        .arg("-c")
        .arg(format!("gpg.ssh.program={}", tools.ssh_keygen.display()));
    let signers = repo
        .signers
        .ssh
        .clone()
        .unwrap_or_else(|| "/dev/null".into());
    command
        .arg("-c")
        .arg(format!("gpg.ssh.allowedSignersFile={}", signers.display()));
    let said = run::output(
        command,
        &format!("checking {}'s signature", repo.called),
        ["log", "-1", "--format=%G?", commit],
    )?;
    if said == GOOD {
        Ok(Ok(()))
    } else {
        Ok(Err(format!(
            "{} isn't signed by a key this machine trusts (git says {said})",
            short(commit)
        )))
    }
}

/// The flake reference of `commit` in root's copy, without an output.
pub fn reference(repo: &Repo, commit: &str) -> String {
    format!("git+file://{}?ref={MAIN}&rev={commit}", repo.copy.display())
}

/// The flake reference of the machine's system at `commit` in root's copy.
pub fn flake(config: &Config, commit: &str) -> String {
    format!(
        "{}#{}",
        reference(&Repo::main(config), commit),
        config.output
    )
}

/// A commit's first twelve characters, as answers name one to a person.
pub fn short(commit: &str) -> &str {
    &commit[..commit.len().min(12)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Tries `retried` with answers given in turn, and gives what it
    /// answered, how many tries it made and the waits between them.
    fn tried(answers: &[Result<&str, &str>]) -> (Result<String, Failure>, usize, Vec<u64>) {
        let waited = RefCell::new(Vec::new());
        let mut tries = 0;
        let said = retried(
            &FETCH_AGAIN,
            |each| waited.borrow_mut().push(each.as_secs()),
            || {
                let answer = answers[tries.min(answers.len() - 1)];
                tries += 1;
                answer.map(str::to_owned).map_err(Failure::new)
            },
        );
        (said, tries, waited.into_inner())
    }

    #[test]
    fn a_fetch_the_host_refuses_once_is_tried_again() {
        let refused = "fetching main failed: retry with backoff";
        assert_eq!(
            tried(&[Err(refused), Ok("abc")]),
            (Ok("abc".to_owned()), 2, vec![15])
        );
        assert_eq!(
            tried(&[Err(refused), Err(refused), Ok("abc")]),
            (Ok("abc".to_owned()), 3, vec![15, 60])
        );
    }

    #[test]
    fn a_fetch_refused_every_time_fails_with_its_last_answer() {
        assert_eq!(
            tried(&[Err("first"), Err("second"), Err("third")]),
            (Err(Failure::new("third")), 3, vec![15, 60])
        );
    }

    #[test]
    fn a_transfer_that_stalls_a_minute_is_ended() {
        let mut command = Command::new("git");
        ending_stalls(&mut command);
        let envs: Vec<_> = command.get_envs().collect();
        for (key, value) in [
            ("GIT_HTTP_LOW_SPEED_LIMIT", "1000"),
            ("GIT_HTTP_LOW_SPEED_TIME", "60"),
        ] {
            assert!(
                envs.contains(&(key.as_ref(), Some(value.as_ref()))),
                "{key} isn't {value}: {envs:?}"
            );
        }
    }

    #[test]
    fn a_fetch_that_succeeds_waits_for_nothing() {
        assert_eq!(tried(&[Ok("abc")]), (Ok("abc".to_owned()), 1, vec![]));
    }
}
