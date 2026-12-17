//! node-keys as a made machine runs it at boot, against a stand-in for the
//! metadata server: a program printing the file of the attribute's name in
//! a folder of the test's own, as the metadata server prints an attribute,
//! and failing as curl does for one the server doesn't hold (22)
//! or one it never answers, or answers only partway, in time (28), or
//! one it answers so the first time and stalls on after.

use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const LINK: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILinkLinkLinkLinkLinkLinkLinkLinkLinkLink home-links";
const RUN: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIRunRunRunRunRunRunRunRunRunRunRunRunRun home-runs";
const LATER: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISomeoneElse later";
const MYCELIUM: &str = "/nix/store/mycelium/bin/mycelium";
/// What node-keys starts each line saying why an ask failed with.
const FAILED: &str = "node-keys: an ask failed: ";

/// A boot's stand-ins: the metadata's folder, the program reading it and
/// the folder node-keys keeps into, in a folder of the test's own.
struct Boot {
    root: PathBuf,
}

impl Boot {
    fn new(test: &str) -> Boot {
        let root = std::env::temp_dir().join(format!("node-keys-{test}-{}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).expect("the last run's stand-ins can't be taken away");
        }
        fs::create_dir_all(root.join("metadata")).expect("the metadata's folder can't be made");
        fs::create_dir_all(root.join("hangs")).expect("the hung asks' folder can't be made");
        fs::create_dir_all(root.join("cut")).expect("the cut-off asks' folder can't be made");
        fs::create_dir_all(root.join("stalls")).expect("the stalled asks' folder can't be made");
        let attribute = root.join("attribute");
        fs::write(
            &attribute,
            format!(
                "#!/bin/sh\n[ -e \"{root}/hangs/$1\" ] && exit 28\n\
                 [ -e \"{root}/stalls/$1.asked\" ] && sleep 20\n\
                 [ -e \"{root}/stalls/$1\" ] && {{ : >\"{root}/stalls/$1.asked\"; exit 28; }}\n\
                 [ -e \"{root}/cut/$1\" ] && {{ cat \"{root}/cut/$1\"; exit 28; }}\n\
                 cat \"{root}/metadata/$1\" 2>/dev/null || exit 22\n",
                root = root.display()
            ),
        )
        .expect("the stand-in metadata server can't be written");
        fs::set_permissions(&attribute, fs::Permissions::from_mode(0o755))
            .expect("the stand-in metadata server can't be run");
        let boot = Boot { root };
        boot.said("mycelium-link-key", &format!("{LINK}\n"));
        boot.said("mycelium-run-key", &format!("{RUN}\n"));
        boot.said("mycelium-realm", "work");
        boot.said("mycelium-from", "home");
        boot
    }

    /// The metadata says `value` for `name` from now on.
    fn said(&self, name: &str, value: &str) {
        fs::write(self.root.join("metadata").join(name), value)
            .expect("the metadata can't be written");
    }

    /// The metadata says nothing for `name` from now on.
    fn unsaid(&self, name: &str) {
        fs::remove_file(self.root.join("metadata").join(name))
            .expect("the metadata can't be taken away");
    }

    /// The metadata server never answers an ask for `name` from now on.
    fn hangs(&self, name: &str) {
        fs::write(self.root.join("hangs").join(name), "").expect("the hung ask can't be written");
    }

    /// The metadata server never answers the first ask for `name` from now
    /// on, and stalls 20 s on each ask after it before failing it again.
    fn stalls(&self, name: &str) {
        fs::write(self.root.join("stalls").join(name), "")
            .expect("the stalled ask can't be written");
    }

    /// The metadata server answers an ask for `name` with `part` alone from
    /// now on, cut off as curl's time limit cuts off an answer partway.
    fn cut_off(&self, name: &str, part: &str) {
        fs::write(self.root.join("cut").join(name), part)
            .expect("the cut-off ask can't be written");
    }

    fn kept(&self) -> PathBuf {
        self.root.join("kept")
    }

    /// node-keys as a made machine runs it, asking once for the realm.
    fn keeps(&self) -> Output {
        self.keeps_trying("1")
    }

    /// node-keys as a made machine runs it, trying `tries` times.
    fn keeps_trying(&self, tries: &str) -> Output {
        self.keeps_running(MYCELIUM, tries)
    }

    /// node-keys as a system whose mycelium is `mycelium` runs it, trying
    /// `tries` times.
    fn keeps_running(&self, mycelium: &str, tries: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_node-keys"))
            .arg(self.root.join("attribute"))
            .arg(self.kept())
            .arg(mycelium)
            .arg(tries)
            .output()
            .expect("node-keys didn't run")
    }

    /// What sshd reads for `account`, or nothing where there's no file.
    fn lets_in(&self, account: &str) -> String {
        fs::read_to_string(self.kept().join(account)).unwrap_or_default()
    }
}

impl Drop for Boot {
    fn drop(&mut self) {
        // A test that took the folder's read or write away gives it back
        // here, or its stand-ins couldn't be listed to be taken away.
        let _ = fs::set_permissions(&self.root, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path)
        .expect("what it kept isn't there")
        .permissions()
        .mode()
        & 0o7777
}

#[test]
fn it_keeps_the_providers_keys_where_nobody_may_write_them() {
    let boot = Boot::new("keeps");
    let kept = boot.keeps();
    assert!(kept.status.success(), "it kept nothing at boot");
    let said = String::from_utf8_lossy(&kept.stderr);
    assert!(
        said.contains("node-keys: mycelium is let in by its key\n")
            && said.contains("node-keys: worker is let in by its key\n"),
        "it didn't say each account is let in by its key: {said}"
    );
    assert_eq!(
        mode(&boot.kept()),
        0o755,
        "what it kept is in a folder others may write"
    );
    for account in ["mycelium", "worker"] {
        assert_eq!(
            mode(&boot.kept().join(account)),
            0o444,
            "what it kept for {account} may be written"
        );
    }
    assert_eq!(
        boot.lets_in("mycelium"),
        format!(
            "restrict,pty,command=\"{MYCELIUM} --realm work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n"
        ),
        "mycelium's key isn't held to its end of the link"
    );
    assert_eq!(
        boot.lets_in("worker"),
        format!("restrict,pty {RUN}\n"),
        "worker's key isn't held to a terminal"
    );
    let accounts: Vec<_> = fs::read_dir(boot.kept())
        .expect("what it kept can't be read")
        .map(|entry| entry.expect("what it kept can't be read").file_name())
        .collect();
    assert_eq!(
        accounts.len(),
        2,
        "it kept keys for more than mycelium and worker: {accounts:?}"
    );
}

#[test]
fn what_the_metadata_says_after_boot_is_never_taken() {
    let boot = Boot::new("after-boot");
    assert!(boot.keeps().status.success(), "it kept nothing at boot");
    boot.said("mycelium-link-key", LATER);
    boot.said("mycelium-run-key", LATER);
    boot.said("mycelium-realm", "personal");
    assert!(
        boot.keeps().status.success(),
        "asked again in one boot, it failed"
    );
    assert_eq!(
        boot.lets_in("mycelium"),
        format!(
            "restrict,pty,command=\"{MYCELIUM} --realm work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n"
        ),
        "it took for mycelium what the metadata said after boot"
    );
    assert_eq!(
        boot.lets_in("worker"),
        format!("restrict,pty {RUN}\n"),
        "it took for worker what the metadata said after boot"
    );
}

#[test]
fn a_later_boot_asks_the_metadata_nothing() {
    let boot = Boot::new("later-boot");
    assert!(boot.keeps().status.success(), "it kept nothing at boot");
    for name in [
        "mycelium-link-key",
        "mycelium-run-key",
        "mycelium-realm",
        "mycelium-from",
    ] {
        boot.unsaid(name);
    }
    let later = boot.keeps();
    assert!(
        later.status.success(),
        "a boot after keys were kept asked the metadata again: {}",
        String::from_utf8_lossy(&later.stderr)
    );
    assert_eq!(
        boot.lets_in("worker"),
        format!("restrict,pty {RUN}\n"),
        "a later boot changed what worker is let in by"
    );
}

#[test]
fn with_no_realm_said_nothing_is_kept() {
    let boot = Boot::new("no-realm");
    boot.unsaid("mycelium-realm");
    let kept = boot.keeps();
    assert_eq!(
        kept.status.code(),
        Some(1),
        "it kept keys with no realm said"
    );
    assert!(!boot.kept().exists(), "it kept keys with no realm said");
    let said = String::from_utf8_lossy(&kept.stderr);
    assert!(
        said.contains("nothing is kept, so nobody is let in")
            && said.contains("didn't say the realm, the machine and both keys in 1 tries"),
        "it didn't say that nothing is kept, and why: {said}"
    );
}

#[test]
fn each_way_an_ask_fails_is_said_once() {
    let boot = Boot::new("fails-two-ways");
    boot.hangs("mycelium-realm");
    boot.unsaid("mycelium-from");
    let kept = boot.keeps_trying("3");
    assert_eq!(
        kept.status.code(),
        Some(1),
        "it kept keys with no realm or machine said"
    );
    let said = String::from_utf8_lossy(&kept.stderr);
    let told: Vec<_> = said
        .lines()
        .filter(|line| line.starts_with(FAILED))
        .collect();
    assert_eq!(
        told.len(),
        2,
        "over three tries, it didn't say each of the two ways its asks failed once: {said}"
    );
    assert!(
        told[0].ends_with(" mycelium-realm: exit status: 28"),
        "it didn't say the realm's ask timed out: {said}"
    );
    assert!(
        told[1].ends_with(" mycelium-from: exit status: 22"),
        "it didn't say the machine's ask found nothing: {said}"
    );
}

#[test]
fn a_failed_ask_is_said_before_its_run_ends() {
    let boot = Boot::new("said-at-once");
    boot.stalls("mycelium-realm");
    // The second try stalls 20 s on the realm, so a line said any later
    // than the first failure comes no sooner than that, however long
    // node-keys waits between its tries.
    let started = Instant::now();
    let mut run = Command::new(env!("CARGO_BIN_EXE_node-keys"))
        .arg(boot.root.join("attribute"))
        .arg(boot.kept())
        .arg(MYCELIUM)
        .arg("2")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node-keys didn't run");
    let said = BufReader::new(
        run.stderr
            .take()
            .expect("what node-keys says can't be read"),
    );
    let first = said
        .lines()
        .map(|line| line.expect("what node-keys says can't be read"))
        .find(|line| line.starts_with(FAILED));
    let took = started.elapsed();
    let _ = run.kill();
    let _ = run.wait();
    assert!(first.is_some(), "it never said why an ask failed");
    assert!(
        took < Duration::from_secs(9),
        "it said why an ask failed only {took:?} in, which a run its unit ends sooner never reaches"
    );
}

#[test]
fn a_later_run_syncs_the_folder_above_again() {
    let boot = Boot::new("synced-again");
    assert!(boot.keeps().status.success(), "it kept nothing at boot");
    // Search alone, so the kept folder is found but the folder above it
    // can't be opened to be synced.
    fs::set_permissions(&boot.root, fs::Permissions::from_mode(0o100))
        .expect("the folder's mode can't be set");
    if !refuses_to_open(&boot.root, 0o100) {
        return;
    }
    let later = boot.keeps();
    fs::set_permissions(&boot.root, fs::Permissions::from_mode(0o755))
        .expect("the folder's mode can't be set back");
    let said = String::from_utf8_lossy(&later.stderr);
    assert_eq!(
        later.status.code(),
        Some(1),
        "a later run didn't sync the folder above what was kept: {said}"
    );
    assert!(
        said.contains("was kept earlier, but the folder above isn't synced"),
        "a later run's failed sync wasn't said apart: {said}"
    );
}

#[test]
fn a_failed_sync_after_keeping_is_said_apart() {
    let boot = Boot::new("sync-fails");
    // Write and search alone, so the keys are kept and put in place but
    // the folder above them can't be opened to be synced.
    fs::set_permissions(&boot.root, fs::Permissions::from_mode(0o300))
        .expect("the folder's mode can't be set");
    if !refuses_to_open(&boot.root, 0o300) {
        return;
    }
    let kept = boot.keeps();
    fs::set_permissions(&boot.root, fs::Permissions::from_mode(0o755))
        .expect("the folder's mode can't be set back");
    let said = String::from_utf8_lossy(&kept.stderr);
    assert_eq!(
        kept.status.code(),
        Some(1),
        "it didn't fail when the folder above the keys wouldn't sync: {said}"
    );
    assert!(
        said.contains("the keys are in place, but the folder above isn't synced"),
        "it didn't say the keys were in place though unsynced: {said}"
    );
    assert_eq!(
        boot.lets_in("worker"),
        format!("restrict,pty {RUN}\n"),
        "the keys weren't in place"
    );
}

/// Whether `folder`, of mode `mode`, can't be opened, as the sync of the
/// folder above what node-keys keeps opens it. A builder running as root,
/// or on a file system ignoring modes, opens it anyway, so no sync there
/// can fail; such a builder says so in the build's log and the test
/// passes untried, since these tests run as node-keys builds for the made
/// machine too, whose image a failure here would stop. The line goes to
/// stderr itself, since the test harness keeps back what eprintln! says
/// in a test that passes.
fn refuses_to_open(folder: &Path, mode: u32) -> bool {
    if fs::File::open(folder).is_err() {
        return true;
    }
    let test = std::thread::current().name().unwrap_or("a test").to_owned();
    let _ = writeln!(
        io::stderr(),
        "{test}: a folder of mode {mode:#o} still opens, so this builder is root \
         or ignores modes: not tried"
    );
    false
}

#[test]
fn an_answer_cut_off_partway_keeps_nothing() {
    let part = &LINK[..40];
    assert!(
        node_keys::one_key(part),
        "the cut-off key isn't one node-keys would let in"
    );
    let boot = Boot::new("cut-off");
    boot.cut_off("mycelium-link-key", part);
    let kept = boot.keeps();
    assert_eq!(
        kept.status.code(),
        Some(1),
        "it took an answer cut off partway for what the metadata said"
    );
    assert!(
        !boot.kept().exists(),
        "it kept an answer cut off partway, for good"
    );
}

#[test]
fn a_key_of_two_lines_is_kept_as_none() {
    let boot = Boot::new("two-lines");
    boot.said("mycelium-run-key", &format!("{RUN}\n{LATER}\n"));
    let kept = boot.keeps();
    assert!(kept.status.success(), "it kept nothing at boot");
    let said = String::from_utf8_lossy(&kept.stderr);
    assert!(
        said.contains("node-keys: mycelium is let in by its key\n")
            && said.contains("node-keys: worker is let in by no key\n"),
        "it didn't say which account its key lets in and which none does: {said}"
    );
    assert_eq!(
        boot.lets_in("worker"),
        "",
        "a run key of two lines let a second key in"
    );
    assert_ne!(
        boot.lets_in("mycelium"),
        "",
        "a bad run key kept mycelium out too"
    );
}

#[test]
fn asked_otherwise_it_keeps_nothing() {
    let boot = Boot::new("asked-otherwise");
    for tries in ["0", "many"] {
        let kept = Command::new(env!("CARGO_BIN_EXE_node-keys"))
            .arg(boot.root.join("attribute"))
            .arg(boot.kept())
            .arg(MYCELIUM)
            .arg(tries)
            .output()
            .expect("node-keys didn't run");
        let said = String::from_utf8_lossy(&kept.stderr);
        assert_eq!(
            kept.status.code(),
            Some(64),
            "it took {tries} for a count of tries: {said}"
        );
        assert!(
            said.contains("the tries are a count of one or more")
                && said.contains(&format!("it was given {tries}")),
            "given {tries} tries, it didn't say the count was what was wrong: {said}"
        );
    }
    // A path sshd can't quote whole in a key's line: one that isn't whole,
    // and one holding a quote.
    for mycelium in ["bin/mycelium", "/bin/my\"celium"] {
        let kept = boot.keeps_running(mycelium, "1");
        let said = String::from_utf8_lossy(&kept.stderr);
        assert_eq!(
            kept.status.code(),
            Some(64),
            "it took {mycelium} for a program mycelium's key can run: {said}"
        );
        assert!(
            said.contains("mycelium is a whole path sshd can quote")
                && said.contains(&format!("it was given {mycelium}")),
            "given {mycelium}, it didn't say mycelium's path was what was wrong: {said}"
        );
    }
    let attribute = boot.root.join("attribute");
    let into = boot.kept();
    let words = [attribute.as_os_str(), into.as_os_str()];
    let short = Command::new(env!("CARGO_BIN_EXE_node-keys"))
        .args(words)
        .arg(MYCELIUM)
        .output()
        .expect("node-keys didn't run");
    let long = Command::new(env!("CARGO_BIN_EXE_node-keys"))
        .args(words)
        .args([MYCELIUM, "1", "more"])
        .output()
        .expect("node-keys didn't run");
    for (kept, words) in [(short, 3), (long, 5)] {
        let said = String::from_utf8_lossy(&kept.stderr);
        assert_eq!(
            kept.status.code(),
            Some(64),
            "it ran on {words} words: {said}"
        );
        // The help is named apart from the word before it, which a
        // builder that forces colour draws in another ink.
        assert!(
            said.contains(&format!("it was given {words} words, not four"))
                && said.contains("node-keys --help"),
            "asked with {words} words, it didn't say so and to read its help: {said}"
        );
    }
    assert!(!boot.kept().exists(), "asked otherwise, it kept keys");
}

/// The mycelium of the system a machine first booted, which a switch in
/// place to a newer system leaves named in mycelium's line.
const OLD: &str = "/nix/store/old/bin/mycelium";
/// A sibling's line, which its own writer keeps beside mycelium's own.
const SIBLING: &str = "from=\"10.0.0.7\",command=\"/var/lib/mycelium-end/mycelium --realm work ssh --steer /var/lib/mycelium-steer --from sibling-a\",restrict ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAISibling room-peer\n";

/// Adds `line` to what `boot` kept for mycelium, as its writer adds a
/// sibling's, the file left open to read and to nobody to write.
fn laid_beside(boot: &Boot, line: &str) {
    let file = boot.kept().join("mycelium");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
        .expect("the keys can't be opened");
    let mut kept = fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .expect("the keys can't be opened");
    kept.write_all(line.as_bytes())
        .expect("the sibling's line can't be laid");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444))
        .expect("the keys can't be closed");
}

#[test]
fn a_later_run_makes_mycelium_s_line_run_the_systems_mycelium() {
    let boot = Boot::new("follows");
    assert!(
        boot.keeps_running(OLD, "1").status.success(),
        "it kept nothing at boot"
    );
    laid_beside(&boot, SIBLING);
    let later = boot.keeps();
    let said = String::from_utf8_lossy(&later.stderr);
    assert!(
        later.status.success(),
        "a run after a switch failed: {said}"
    );
    assert_eq!(
        boot.lets_in("mycelium"),
        format!(
            "restrict,pty,command=\"{MYCELIUM} --realm work ssh --steer /var/lib/mycelium-steer --from home\" {LINK}\n{SIBLING}"
        ),
        "mycelium's line still runs the first boot's program, or the sibling's moved"
    );
    assert_eq!(
        mode(&boot.kept().join("mycelium")),
        0o444,
        "mycelium's file, written again, may be written"
    );
    assert!(
        said.contains(&format!(
            "mycelium's line ran {OLD}, and now runs {MYCELIUM}"
        )),
        "the change went unsaid: {said}"
    );
    let again = boot.keeps();
    let said = String::from_utf8_lossy(&again.stderr);
    assert!(
        again.status.success() && !said.contains("now runs"),
        "a run with nothing to change said a change: {said}"
    );
}

#[test]
fn a_line_that_cant_be_made_to_follow_still_lets_mycelium_in() {
    let boot = Boot::new("follows-unwritable");
    assert!(
        boot.keeps_running(OLD, "1").status.success(),
        "it kept nothing at boot"
    );
    // Read and search alone, so nothing new can be written in the folder.
    fs::set_permissions(boot.kept(), fs::Permissions::from_mode(0o555))
        .expect("the folder's mode can't be set");
    let probe = boot.kept().join("probe");
    if fs::write(&probe, "").is_ok() {
        let _ = fs::remove_file(&probe);
        fs::set_permissions(boot.kept(), fs::Permissions::from_mode(0o755))
            .expect("the folder's mode can't be set back");
        let test = std::thread::current().name().unwrap_or("a test").to_owned();
        let _ = writeln!(
            io::stderr(),
            "{test}: a folder of mode 0o555 is still written, so this builder is root \
             or ignores modes: not tried"
        );
        return;
    }
    let later = boot.keeps();
    let said = String::from_utf8_lossy(&later.stderr);
    fs::set_permissions(boot.kept(), fs::Permissions::from_mode(0o755))
        .expect("the folder's mode can't be set back");
    assert!(
        later.status.success(),
        "a run that couldn't follow failed: {said}"
    );
    assert!(
        said.contains("mycelium's line could not be made to run"),
        "the line left as it was went unsaid: {said}"
    );
    assert!(
        boot.lets_in("mycelium").contains(OLD),
        "mycelium's line was lost"
    );
}
