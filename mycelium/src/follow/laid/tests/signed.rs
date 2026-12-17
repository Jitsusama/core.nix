//! Tests of holding a branch's tip to the signers a run is given, with
//! keys these make and commits git signs with them, and of which file
//! of signers is one to go by.

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::super::{kept, moved_by_others, written_by_others};
use super::{Branch, Remote, git};

/// Makes a key named `name` in `dir`, and says where.
fn key(dir: &Path, name: &str) -> PathBuf {
    let at = dir.join(name);
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", name, "-f"])
        .arg(&at)
        .output()
        .expect("ssh-keygen runs");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    at
}

/// Sets the mode of `at`.
fn mode(at: &Path, mode: u32) {
    fs::set_permissions(at, fs::Permissions::from_mode(mode)).expect("set");
}

/// A file in `dir` naming `key` as a signer, as ssh names one allowed.
fn signers(dir: &Path, key: &Path) -> PathBuf {
    let public = fs::read_to_string(key.with_extension("pub")).expect("its public half");
    let mut words = public.split_whitespace();
    let (kind, held) = (words.next().expect("a kind"), words.next().expect("a key"));
    let at = dir.join("signers");
    fs::write(&at, format!("builder {kind} {held}\n")).expect("written");
    mode(&at, 0o644);
    at
}

/// Two folders made in `dir`, this account's alone, and a file of
/// signers naming a key made there in each: the first, the second.
fn folders(dir: &Path) -> ((PathBuf, PathBuf), (PathBuf, PathBuf)) {
    let builder = key(dir, "builder");
    let (closed, open) = (dir.join("closed"), dir.join("open"));
    for folder in [&closed, &open] {
        fs::create_dir(folder).expect("made");
        mode(folder, 0o700);
    }
    let (first, second) = (signers(&closed, &builder), signers(&open, &builder));
    ((closed, first), (open, second))
}

impl Remote {
    /// Publishes what the folder holds now as the tip of `records`,
    /// signed by `key`.
    fn publishes_signed(&self, key: &Path) {
        let key = format!("user.signingkey={}", key.display());
        let ssh = ["-c", "gpg.format=ssh", "-c", "gpg.ssh.program=ssh-keygen"];
        let commit = ["commit", "--quiet", "--gpg-sign", "--message", "published"];
        git(&self.at(), &["add", "--all"]);
        git(&self.at(), &[&ssh[..], &["-c", &key], &commit[..]].concat());
    }

    /// Makes the tip of `records` the tip it has with `header` among
    /// its headers, as no git would write one.
    fn tips_with(&self, header: &str) {
        let tip = git(&self.at(), &["cat-file", "commit", "HEAD"]);
        let (headers, said) = tip.split_once("\n\n").expect("headers, then its words");
        let made = self.dir.path().join("made");
        fs::write(&made, format!("{headers}\n{header}\n\n{said}\n")).expect("written");
        let made = made.to_str().expect("a utf-8 path");
        let tip = git(&self.at(), &["hash-object", "-t", "commit", "-w", made]);
        git(&self.at(), &["reset", "--quiet", "--soft", &tip]);
    }

    /// What a fetch held to `signers` says of the tip.
    fn held_to(&self, signers: &Path) -> Result<(), String> {
        Branch::fetched(&self.own(), &self.url(), "records", None, Some(signers)).map(drop)
    }
}

// HBZALA 28e1a0f7: the branch of records is any pusher's, and a line
// holds a record's commit, not who published it. A run given its
// builder's signers lays only what one of them signed.
#[test]
fn a_tip_is_held_to_the_signers_a_run_is_given() {
    let remote = Remote::new();
    let dir = remote.dir.path();
    let (builder, other) = (key(dir, "builder"), key(dir, "other"));
    let signers = signers(dir, &builder);
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes_signed(&builder);
    assert_eq!(remote.held_to(&signers), Ok(()), "its builder signed it");
    let named = signers.display().to_string();
    fs::write(remote.at().join("harness.json"), "another").expect("written");
    remote.publishes_signed(&other);
    let said = remote.held_to(&signers).expect_err("another signed it");
    assert!(
        said.contains("signed by no signer") && said.contains(&named),
        "{said}"
    );
    fs::write(remote.at().join("harness.json"), "nobody").expect("written");
    remote.publishes();
    let said = remote.held_to(&signers).expect_err("nobody signed it");
    assert!(
        said.contains("signed by no signer") && said.contains("nobody signed it"),
        "{said}"
    );
    // The line is fetched for no tip that isn't its builder's.
    let (own, url) = (remote.own(), remote.url());
    let lined = Branch::fetched(&own, &url, "records", Some("main"), Some(&signers));
    lined.expect_err("nobody signed it");
    assert!(!own.join("line").exists(), "no line is fetched");
}

// Council 000057: git checks a signature by the kind it begins as, one
// of another kind against keys the account holds, and reads it from a
// header named for how its store names commits; a tip is ssh's alone.
#[test]
fn a_tip_signed_another_way_besides_is_signed_by_no_signer() {
    let remote = Remote::new();
    let dir = remote.dir.path();
    let builder = key(dir, "builder");
    let signers = signers(dir, &builder);
    let other = |name: &str| {
        let begins = format!("{name} -----BEGIN PGP SIGNATURE-----");
        format!("{begins}\n \n iQEzBAABCAAdFiEE\n =abcd\n -----END PGP SIGNATURE-----")
    };
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes();
    remote.tips_with(&other("gpgsig"));
    let said = remote.held_to(&signers).expect_err("signed, by no ssh key");
    assert!(said.contains("by no ssh key alone"), "{said}");
    // Its builder's own signature, with another beside it that a
    // store naming commits the other way would read in its place.
    fs::write(remote.at().join("harness.json"), b"{} ").expect("written");
    remote.publishes_signed(&builder);
    assert_eq!(remote.held_to(&signers), Ok(()), "its builder's alone");
    remote.tips_with(&other("gpgsig-sha256"));
    let said = remote.held_to(&signers).expect_err("signed twice");
    assert!(said.contains("by no ssh key alone"), "{said}");
}

// A file of signers a lane could write, or put another in place of,
// names whatever signer a lane likes.
#[test]
fn signers_another_account_could_change_are_none_to_go_by() {
    let remote = Remote::new();
    let ((closed, signers), (open, loose)) = folders(remote.dir.path());
    let named = |at: &Path| at.display().to_string();
    assert_eq!(kept(&signers), Ok(named(&signers)));
    assert_eq!(kept(&loose), Ok(named(&loose)));
    let refused = |at: &Path, why: &str| {
        let said = kept(at).expect_err(why);
        let whole = format!("{} is no file of signers: {why}", at.display());
        assert!(said.starts_with(&whole), "{said}");
    };
    let moved = |at: &Path| {
        let moved = "another account may put something in place of";
        format!("{moved} {}", at.display())
    };
    mode(&signers, 0o664);
    let written = format!("another account may write {}", signers.display());
    refused(&signers, &written);
    mode(&signers, 0o644);
    mode(&open, 0o777);
    refused(&loose, &moved(&loose));
    // A folder that lets only a name's owner move it keeps ours.
    mode(&open, 0o1777);
    assert_eq!(kept(&loose), Ok(named(&loose)));
    mode(&closed, 0o777);
    refused(&signers, &moved(&signers));
    mode(&closed, 0o700);
    refused(&closed, &format!("{} is no plain file", closed.display()));
    let none = closed.join("none");
    refused(&none, &format!("{}: ", none.display()));
    // Judged before anything is fetched, and the run is given no tip.
    let said = remote.held_to(&none).expect_err("no file");
    assert!(said.contains("is no file of signers"), "{said}");
    assert!(!remote.own().exists(), "nothing is fetched");
}

// A system lays its own files as links, so one is followed, and what
// it leads to is held as the name given is.
#[test]
fn a_link_to_signers_is_followed_where_none_could_move_it_or_what_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ((closed, signers), (open, loose)) = folders(dir.path());
    let link = |name: &str, to: &Path| {
        let at = closed.join(name);
        symlink(to, &at).expect("linked");
        at
    };
    let (whole, beside) = (
        link("whole", &signers),
        link("beside", Path::new("signers")),
    );
    let (out, twice) = (
        link("out", &loose),
        link("twice", Path::new("../closed/whole")),
    );
    let (round, back) = (link("round", Path::new("round")), open.join("back"));
    symlink(&signers, &back).expect("linked");
    let named = signers.display().to_string();
    for followed in [&whole, &beside, &twice, &back] {
        assert_eq!(kept(followed).as_deref(), Ok(&*named), "{followed:?}");
    }
    assert_eq!(kept(&out), Ok(loose.display().to_string()));
    let refused = |at: &Path, why: &str| {
        let said = kept(at).expect_err(why);
        assert!(said.contains(why), "{at:?}: {said}");
    };
    refused(&round, "it goes through more than 8 links");
    mode(&open, 0o777);
    let moved = "another account may put something in place of";
    refused(&back, &format!("{moved} {}", back.display()));
    refused(&out, &format!("{moved} {}", loose.display()));
    mode(&open, 0o700);
    mode(&loose, 0o646);
    refused(
        &out,
        &format!("another account may write {}", loose.display()),
    );
}

// Council 000057: every refusal above is by a mode, since a test has
// one account; these say whose a name and a folder may be.
#[test]
fn only_this_account_and_root_are_no_other() {
    let (me, other) = (1000, 1001);
    for (held, owner, moved) in [
        ((0o755, me), me, false),
        ((0o755, 0), 0, false),
        ((0o755, 0), me, false),
        ((0o755, me), other, false),
        ((0o755, other), me, true),
        ((0o775, me), me, true),
        ((0o757, me), me, true),
        ((0o1777, 0), me, false),
        ((0o1777, 0), 0, false),
        ((0o1777, 0), other, true),
        ((0o1777, other), me, true),
    ] {
        let said = moved_by_others(held, owner, me);
        assert_eq!(said, moved, "{owner}'s name in a folder of {held:?}");
    }
    for (mode, owner, written) in [
        (0o644, me, false),
        (0o444, 0, false),
        (0o644, other, true),
        (0o664, me, true),
        (0o646, 0, true),
    ] {
        let said = written_by_others(mode, owner, me);
        assert_eq!(said, written, "{mode:o} of {owner}");
    }
}

// Council 000058: the builder's signature on one tip, put on a commit
// it never signed, is the cheapest tip a hand that only pushes makes.
#[test]
fn a_signature_lifted_onto_another_commit_signs_nothing() {
    let remote = Remote::new();
    let dir = remote.dir.path();
    let builder = key(dir, "builder");
    let signers = signers(dir, &builder);
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes_signed(&builder);
    let tip = git(&remote.at(), &["cat-file", "commit", "HEAD"]);
    let (headers, _) = tip.split_once("\n\n").expect("headers, then its words");
    let lifted = headers
        .lines()
        .skip_while(|line| !line.starts_with("gpgsig "))
        .take_while(|line| line.starts_with("gpgsig ") || line.starts_with(' '))
        .collect::<Vec<_>>();
    assert!(lifted.len() > 1, "its signature, of several lines: {tip}");
    fs::write(remote.at().join("harness.json"), "another").expect("written");
    remote.publishes();
    remote.tips_with(&lifted.join("\n"));
    let said = remote.held_to(&signers).expect_err("it signed another");
    assert!(
        said.contains("signed by no signer") && !said.contains("nobody signed it"),
        "{said}"
    );
    assert!(!said.contains("by no ssh key alone"), "{said}");
}

// Council 000058: no test held the way to the file's folder, whose
// refusal named the file and not the folder at fault, and the most
// links was held only by a link to itself.
#[test]
fn the_way_to_signers_is_held_and_its_links_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // The folder at fault is said as its way leads, past any link.
    let dir = &dir.path().canonicalize().expect("the folder");
    let builder = key(dir, "builder");
    let (loose, inner) = (dir.join("loose"), dir.join("loose/inner"));
    fs::create_dir_all(&inner).expect("made");
    mode(&loose, 0o755);
    mode(&inner, 0o700);
    let within = signers(&inner, &builder);
    let named = within.display().to_string();
    assert_eq!(kept(&within), Ok(named.clone()), "none could move it");
    mode(&loose, 0o777);
    let said = kept(&within).expect_err("anyone may move its folder");
    let at_fault = format!("in place of {}", inner.display());
    assert!(
        said.starts_with(&format!("{named} is no file of")),
        "{said}"
    );
    assert!(said.ends_with(&at_fault), "the folder at fault: {said}");
    mode(&loose, 0o755);
    let mut links = vec![within];
    for nth in 1..=9 {
        let link = inner.join(format!("link{nth}"));
        symlink(&links[nth - 1], &link).expect("linked");
        links.push(link);
    }
    assert_eq!(kept(&links[8]), Ok(named), "eight links are followed");
    let said = kept(&links[9]).expect_err("nine are one too many");
    assert!(
        said.ends_with("it goes through more than 8 links"),
        "{said}"
    );
}

// Council 000058: the file was judged by its name and read by its name
// a fetch later, by which time the name could be another file's, and
// one this account couldn't read was found out only then.
#[test]
fn signers_are_read_once_as_judged_into_the_runs_own_folder() {
    let remote = Remote::new();
    let dir = remote.dir.path();
    let builder = key(dir, "builder");
    let signers = signers(dir, &builder);
    fs::write(remote.at().join("harness.json"), b"{}").expect("written");
    remote.publishes_signed(&builder);
    let own = remote.own();
    // Root reads any file, so there is none it can't.
    if !rustix::process::geteuid().is_root() {
        mode(&signers, 0o000);
        let said = remote.held_to(&signers).expect_err("it isn't read");
        assert!(
            said.contains("is no file of signers") && said.contains("isn't read"),
            "{said}"
        );
        assert!(!own.join("tip").exists(), "and nothing is fetched");
        mode(&signers, 0o644);
    }
    assert_eq!(remote.held_to(&signers), Ok(()), "its builder signed it");
    let read = own.join("signers");
    assert_eq!(
        fs::read(&read).ok(),
        fs::read(&signers).ok(),
        "what the tip was held to is what was read as it was judged"
    );
    let its = fs::metadata(&read).expect("kept").permissions().mode();
    assert_eq!(its & 0o777, 0o600, "this account's alone");
}
