//! The daemon run over a folder of its own, with stand-ins for 1Password's
//! op and logind's loginctl, a git tree for asks to run in, and asked
//! over its socket as the launcher asks it. Long because every case,
//! a yes, a no, a grant or the forge, is one walk through the same daemon
//! and the same stand-ins, which the file's helpers set up once.

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use daemon_client::{Client, Daemon, until};
use serde_json::{Value, json};

mod pipes;

/// The one item the daemon may release.
const ITEM: &str = "op://Private/Release Test/password";
/// The launcher's vocabulary, which the daemon says its rows in.
const VOCABULARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../quickshell/launcher/words.json"
);
/// What the stand-in op says the item holds.
const VALUE: &str = "this-is-not-a-secret";

/// A program written as a shell script, for a stand-in.
fn script(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).expect("the stand-in is written");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in runs");
}

/// A program's path on the test's PATH, since the daemon runs git with
/// none of its own.
fn on_path(program: &str) -> PathBuf {
    std::env::var_os("PATH")
        .into_iter()
        .flat_map(|path| std::env::split_paths(&path).collect::<Vec<_>>())
        .map(|folder| folder.join(program))
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("{program} isn't on the test's PATH"))
}

/// What git says, run in `tree`.
fn git(tree: &Path, args: &[&str]) -> String {
    git_fed(tree, args, "")
}

/// What git says, run in `tree` and given `input` to read.
fn git_fed(tree: &Path, args: &[&str], input: &str) -> String {
    let mut running = Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("git runs");
    running
        .stdin
        .take()
        .expect("git's input is open")
        .write_all(input.as_bytes())
        .expect("git is given its input");
    let ran = running.wait_with_output().expect("git ends");
    assert!(ran.status.success(), "git {args:?} failed: {ran:?}");
    String::from_utf8(ran.stdout)
        .expect("git says text")
        .trim()
        .to_owned()
}

/// The daemon over a fresh folder: its asks, its socket, a committed
/// tree, and the stand-ins, op leaving a mark each time it runs.
struct Setting {
    daemon: Daemon,
    folder: PathBuf,
    /// A stand-in for journald's socket, which the readings' lines reach.
    journal: UnixDatagram,
}

impl Setting {
    fn new(name: &str) -> Setting {
        Setting::after(name, |_| ())
    }

    /// The daemon over a fresh folder, started once `before` has done
    /// what it would find there.
    fn after(name: &str, before: impl FnOnce(&Path)) -> Setting {
        Setting::started(name, before, |_| ())
    }

    /// As `after` does, with `shape` having its say in how the
    /// daemon is started: what its standard error is.
    fn started(
        name: &str,
        before: impl FnOnce(&Path),
        shape: impl FnOnce(&mut Command),
    ) -> Setting {
        let folder =
            std::env::temp_dir().join(format!("secret-asks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("tree")).expect("the folder is made");
        git(&folder.join("tree"), &["init", "-q"]);
        std::fs::write(folder.join("tree/README"), "a tree").expect("a file is written");
        git(&folder.join("tree"), &["add", "README"]);
        git(&folder.join("tree"), &["commit", "-q", "-m", "a commit"]);
        on_main(&folder, &folder.join("tree"), "tree");
        let marks = folder.join("op-ran");
        script(
            &folder.join("op"),
            &format!(
                "echo \"$@\" >> '{}'\n[ \"$3\" = '{ITEM}' ] || exit 1\nprintf '%s' '{VALUE}'",
                marks.display()
            ),
        );
        std::fs::write(folder.join("locked"), "no").expect("the lock is written");
        script(
            &folder.join("loginctl"),
            &format!(
                "case \"$1\" in show-user) echo 2 ;; show-session) cat '{}' ;; esac",
                folder.join("locked").display()
            ),
        );
        before(&folder);
        // The git the daemon runs: a stand-in where `before` wrote one,
        // else the test's own.
        let stand_in = folder.join("git");
        let git = if stand_in.exists() {
            stand_in
        } else {
            on_path("git")
        };
        let socket = folder.join("secret-asks.sock");
        let journal =
            UnixDatagram::bind(folder.join("journal.sock")).expect("the journal stand-in binds");
        // A reading comes as the act is answered, so a few seconds is long.
        journal
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .expect("the journal stand-in waits a while");
        let mut command = Command::new(env!("CARGO_BIN_EXE_secret-asks"));
        command
            .arg("serve")
            .arg("--socket")
            .arg(&socket)
            .arg("--asks")
            .arg(folder.join("asks"))
            .arg("--vocabulary")
            .arg(VOCABULARY)
            .arg("--item")
            .arg(ITEM)
            .arg("--op")
            .arg(folder.join("op"))
            .arg("--git")
            .arg(git)
            .arg("--forge")
            .arg(format!("file://{}/", folder.join("forge").display()))
            .arg("--loginctl")
            .arg(folder.join("loginctl"))
            .arg("--journal")
            .arg(folder.join("journal.sock"));
        shape(&mut command);
        let daemon = Daemon::start(&mut command, socket, folder.clone());
        Setting {
            daemon,
            folder,
            journal,
        }
    }

    /// The next of what the journal was told that holds `field`, once
    /// one has come: the daemon's own lines reach it between the
    /// readings.
    fn told_with(&self, field: &str) -> String {
        let mut line = [0_u8; 4096];
        loop {
            let length = self
                .journal
                .recv(&mut line)
                .unwrap_or_else(|why| panic!("nothing with {field} reached the journal: {why}"));
            let told = String::from_utf8_lossy(&line[..length]);
            if told.contains(field) {
                return told.into_owned();
            }
        }
    }

    /// All the journal was told up to the first telling that holds
    /// each of `fields`, in whichever order they came.
    fn told_until(&self, fields: &[&str]) -> Vec<String> {
        let mut told: Vec<String> = Vec::new();
        let mut line = [0_u8; 4096];
        while !fields
            .iter()
            .all(|field| told.iter().any(|one| one.contains(field)))
        {
            let length = self.journal.recv(&mut line).unwrap_or_else(|why| {
                panic!("not all of {fields:?} reached the journal: {why}; it was told {told:?}")
            });
            told.push(String::from_utf8_lossy(&line[..length]).into_owned());
        }
        told
    }

    /// All the journal holds now that hasn't been read, without
    /// waiting for more.
    fn told_by_now(&self) -> Vec<String> {
        self.journal
            .set_nonblocking(true)
            .expect("the journal's stand-in is read without waiting");
        let mut told = Vec::new();
        let mut line = [0_u8; 4096];
        while let Ok(length) = self.journal.recv(&mut line) {
            told.push(String::from_utf8_lossy(&line[..length]).into_owned());
        }
        self.journal
            .set_nonblocking(false)
            .expect("the journal's stand-in is waited on again");
        told
    }

    /// The next reading the journal was told, once one has come.
    fn reading(&self) -> String {
        self.told_with("ASK_OUTCOME=")
    }

    /// Puts up an ask for `item` and answers its id.
    fn ask(&self, item: &str) -> String {
        put_up(&self.folder, item)
    }

    /// A client watching Asks' rows.
    fn watching(&self) -> Client {
        let mut client = self.daemon.client();
        client.ask(&json!({"id": "w", "ask": "watch", "kind": "row", "place": "asks"}));
        client
    }

    /// The answer written for an ask, once it's there.
    fn answer(&self, id: &str) -> Value {
        let path = self.folder.join("asks").join(format!("{id}.answer.json"));
        until("no answer was written", || path.exists());
        serde_json::from_str(&std::fs::read_to_string(path).expect("the answer reads"))
            .expect("the answer is JSON")
    }

    /// How many times op ran.
    fn op_ran(&self) -> usize {
        std::fs::read_to_string(self.folder.join("op-ran")).map_or(0, |marks| marks.lines().count())
    }

    /// The journal's stand-in bound again where the daemon looks
    /// for it, as a journal that comes back is.
    fn journal_back(&mut self) {
        self.journal = UnixDatagram::bind(self.folder.join("journal.sock"))
            .expect("the journal stand-in binds again");
        self.journal
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .expect("the journal stand-in waits a while");
    }
}

/// The daemon with both of its doors shut: a pipe for its standard
/// error, filled until it takes no more, and no journal where it
/// looks for one. Answers the pipe's reading end and how many bytes
/// filled it.
fn with_both_doors_shut(name: &str) -> (Setting, std::io::PipeReader, usize) {
    let (reads, writes) = std::io::pipe().expect("a pipe is made");
    let spare = writes.try_clone().expect("a pipe's end is held twice");
    let setting = Setting::started(
        name,
        |_| (),
        move |command| {
            command.stderr(writes);
        },
    );
    let filled = pipes::fill(&spare);
    std::fs::remove_file(setting.folder.join("journal.sock"))
        .expect("the journal's socket is taken away");
    (setting, reads, filled)
}

/// The count a line says went unsaid, where it is the daemon's line
/// of that and nothing else.
fn unsaid(line: &str) -> Option<usize> {
    line.strip_suffix(" lines the journal didn't take went unsaid on standard error")?
        .parse()
        .ok()
}

/// Puts up an ask for `item` in the setting's folder, daemon or not, and
/// answers its id.
fn put_up(folder: &Path, item: &str) -> String {
    put_up_in(folder, &folder.join("tree"), item)
}

/// Puts up an ask for `item` to run in `tree`, and answers its id.
fn put_up_in(folder: &Path, tree: &Path, item: &str) -> String {
    put_up_by(folder, tree, item, "you")
}

/// Puts up an ask by `session` for `item` to run in `tree`, and answers
/// its id.
fn put_up_by(folder: &Path, tree: &Path, item: &str, session: &str) -> String {
    let ran = Command::new(env!("CARGO_BIN_EXE_secret-asks"))
        .args(["ask", "--item", item, "--why", "To try the line.", "--asks"])
        .arg(folder.join("asks"))
        .arg("--tree")
        .arg(tree)
        .args(["--session", session])
        .output()
        .expect("the ask is put up");
    assert!(ran.status.success(), "the ask wasn't put up: {ran:?}");
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// The row of an ask, once a watch is told of it.
fn row(client: &mut Client, id: &str) -> Value {
    client.changed(&format!("row:asks:{id}"))["row"].clone()
}

/// Says yes to an ask once its row is drawn, and waits for what it ran;
/// answers the row the yes was to.
fn said_yes(setting: &Setting, client: &mut Client, id: &str) -> Value {
    let drawn = row(client, id);
    assert_eq!(
        act(client, &drawn, 0)["releasing"],
        true,
        "the yes wasn't taken"
    );
    assert_eq!(setting.answer(id)["state"], "ran", "the yes didn't run");
    drawn
}

/// The grants Asks lists, as the daemon serves them now.
fn grants(client: &mut Client) -> Vec<Value> {
    let held = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}));
    held["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|record| record["row"].clone())
        .filter(|row| row["kind"] == "grant")
        .collect()
}

/// A bare repository named `name` on the setting's stand-in forge.
fn forged(folder: &Path, name: &str) -> String {
    let forge = folder.join("forge").join(format!("{name}.git"));
    git(
        folder,
        &[
            "init",
            "-q",
            "--bare",
            "--initial-branch=main",
            &forge.to_string_lossy(),
        ],
    );
    format!("file://{}", forge.display())
}

/// Has the tree's origin be a repository on the stand-in forge whose
/// main holds the tree's commit, fetched, as a tree on main is.
fn on_main(folder: &Path, tree: &Path, name: &str) {
    let origin = forged(folder, name);
    git(tree, &["remote", "add", "origin", &origin]);
    git(tree, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(tree, &["fetch", "-q", "origin"]);
    git(tree, &["remote", "set-head", "origin", "main"]);
}

/// A worktree of the setting's tree holding a commit the forge's main
/// doesn't, an agent's later edit Joel never saw.
fn unmerged(setting: &Setting, name: &str) -> PathBuf {
    let worktree = setting.folder.join(name);
    git(
        &setting.folder.join("tree"),
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &worktree.to_string_lossy(),
        ],
    );
    std::fs::write(worktree.join("release.sh"), "echo edited").expect("a file is written");
    git(&worktree, &["add", "release.sh"]);
    git(&worktree, &["commit", "-q", "-m", "an unmerged commit"]);
    worktree
}

/// The fact a row says under `name`, if it says one.
fn fact(row: &Value, name: &str) -> Option<Value> {
    row["drawer"]["facts"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|fact| fact["name"] == name)
        .map(|fact| fact["said"].clone())
}

/// A repository of its own beside the setting's tree, one commit in.
fn another_repository(folder: &Path) -> PathBuf {
    let other = folder.join("other");
    std::fs::create_dir_all(&other).expect("the other tree is made");
    git(&other, &["init", "-q"]);
    std::fs::write(other.join("README"), "another tree").expect("a file is written");
    git(&other, &["add", "README"]);
    git(&other, &["commit", "-q", "-m", "a commit"]);
    on_main(folder, &other, "other");
    other
}

#[test]
fn the_daemons_own_lines_reach_the_journal_in_fields_at_their_own_level() {
    // Said on standard error alone, a line of a daemon that a shell
    // runs as its child reached the journal as that shell's own
    // warning, its level a mark in the middle of its words (a
    // council, 2026-12-13).
    let setting = Setting::new("own-lines");
    let id = setting.ask(ITEM);
    let asked = setting.told_with(&format!("MESSAGE={id} asked by "));
    assert!(
        asked.starts_with("PRIORITY=6\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE=")
            && asked.ends_with('\n')
            && asked.lines().count() == 3,
        "the line saying who asked isn't three fields, a note in the daemon's name: {asked:?}"
    );
}

#[test]
fn a_daemon_with_both_doors_shut_runs_a_yes_and_says_the_count_once_its_pipe_takes() {
    // That a line aside waits on nothing was shown of the engine's
    // door alone, a stand-in where standard error would be: nothing
    // ran the daemon with its own standard error full, where a
    // wait holds every yes (a council, 2026-12-13).
    let (setting, reads, filled) = with_both_doors_shut("doors-shut");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    // Who asked and that it ran are each said before the answer is
    // written, so two lines at least went unsaid. The reading is
    // told after the answer: it is counted, or said after the
    // count, as it falls. The yes stands for a week, so the same
    // ask put up again is released by it, and said to be: a line
    // of the engine's own is said aside as it is, at its level.
    let heard = std::cell::RefCell::new(pipes::drained(&reads));
    let second = setting.ask(ITEM);
    let released = format!("\n<6>secret-asks: {second} released by grant to ");
    until(
        "the line saying the second ask was released never reached standard error",
        || {
            heard.borrow_mut().push_str(&pipes::drained(&reads));
            heard.borrow().contains(&released)
        },
    );
    let heard = heard.into_inner();
    let said: Vec<&str> = heard
        .strip_prefix(".".repeat(filled).as_str())
        .unwrap_or_else(|| panic!("the pipe held other than what filled it first: {heard:?}"))
        .lines()
        .collect();
    let counts: Vec<usize> = said
        .iter()
        .filter_map(|line| unsaid(line.strip_prefix("<4>secret-asks: ")?))
        .collect();
    assert!(
        said.first()
            .is_some_and(|line| line.ends_with(" went unsaid on standard error"))
            && counts.len() == 1
            && counts[0] >= 2
            && said.iter().all(|line| {
                line.get(3..)
                    .is_some_and(|rest| line.starts_with('<') && rest.starts_with("secret-asks: "))
            }),
        "what a daemon said on a pipe that took again, after a yes ran with both doors shut: \
         {said:?}"
    );
}

#[test]
fn a_daemon_whose_journal_comes_back_tells_it_once_how_many_lines_went_unsaid() {
    // Said only before a later line the journal refused, the count
    // was never said by a daemon whose journal came back for good:
    // what went unsaid left no word anywhere (a council,
    // 2026-12-13).
    // The pipe's reading end is kept, unread, so it stays full. What
    // it holds at the end is not looked at: full throughout, it took
    // nothing from any engine, so it says nothing of this one (a
    // council, 2026-12-13).
    let (mut setting, _reads, _filled) = with_both_doors_shut("journal-back");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    setting.journal_back();
    // The yes stands for a week, so the same ask put up again is
    // released by it, and said to be.
    let second = setting.ask(ITEM);
    let told = setting.told_until(&[
        &format!("MESSAGE={second} released by grant to "),
        " went unsaid on standard error",
    ]);
    let counts: Vec<&String> = told
        .iter()
        .filter(|one| one.contains(" went unsaid on standard error"))
        .collect();
    let counted = counts.first().and_then(|one| {
        unsaid(
            one.strip_prefix("PRIORITY=4\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE=")?
                .strip_suffix('\n')?,
        )
    });
    assert!(
        counts.len() == 1 && counted.is_some_and(|lines| lines >= 2),
        "what the journal was told of the lines that went unsaid while it was away: {told:?}"
    );
    // The journal took the count, so it is owed nothing more: the
    // next line brings no count with it.
    let third = setting.ask(ITEM);
    let later = setting.told_until(&[&format!("MESSAGE={third} released by grant to ")]);
    assert!(
        !later.iter().any(|one| one.contains(" went unsaid ")),
        "the journal was told the count again: {later:?}"
    );
}

#[test]
fn a_yes_lets_the_same_ask_from_any_tree_of_its_repository_run_for_a_week() {
    let setting = Setting::new("granted");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    let drawn = said_yes(&setting, &mut client, &first);
    assert_eq!(
        fact(&drawn, "Yes Lasts"),
        Some(json!("a week, from any tree of tree on main")),
        "the line didn't say what a yes lets run: {drawn}"
    );
    assert!(
        setting.reading().contains("ASK_OUTCOME=released\n"),
        "the yes wasn't read"
    );
    let worktree = setting.folder.join("worktree");
    git(
        &setting.folder.join("tree"),
        &["worktree", "add", "-q", &worktree.to_string_lossy()],
    );
    // A release by grant draws no row, so its line to the journal is
    // the one place its item, command and tree are said in words: a
    // session of any length leaves them said (a council, 2026-12-13).
    // The line is read whole, since one that named no tree, or cut
    // its session anywhere past its share, held the words looked for
    // all the same, and beside the reading in whichever order the two
    // came (a council, 2026-12-13).
    let padded = format!("{}{}", "A".repeat(1500), "Z".repeat(1500));
    let again = put_up_by(&setting.folder, &worktree, ITEM, &padded);
    let answer = setting.answer(&again);
    assert_eq!(answer["state"], "ran", "the grant didn't run it: {answer}");
    let by_grant = format!("MESSAGE={again} released by grant to ");
    let mut told = setting.told_until(&[&by_grant, "ASK_OUTCOME=granted\n"]);
    // The release told all it tells before its command ran, and the
    // answer is written after: what the journal holds by now is all
    // of it, where a reading sent twice had its second left unread
    // behind the first (a council, 2026-12-13).
    told.extend(setting.told_by_now());
    // A session's share is 128 bytes, of which its mark takes 22 and
    // each end has half the rest.
    let said = format!(
        "PRIORITY=6\nSYSLOG_IDENTIFIER=secret-asks\n{by_grant}{:?} (cut 2894 bytes) {:?} for \
         {ITEM:?} to run [\"secret-asks\", \"received\"] in {:?}\n",
        "A".repeat(53),
        "Z".repeat(53),
        worktree.display().to_string()
    );
    assert!(
        told.contains(&said),
        "a release by grant to a long session isn't said as {said:?}, among {told:?}"
    );
    assert_eq!(
        answer["granted"], true,
        "the answer doesn't say so: {answer}"
    );
    assert_eq!(
        told.iter()
            .filter(|one| one.contains("ASK_OUTCOME="))
            .count(),
        1,
        "a release by grant isn't read once, as one: {told:?}"
    );
    assert_eq!(setting.op_ran(), 2, "op didn't run for each");
}

#[test]
fn a_yes_lets_the_same_ask_already_waiting_run_too() {
    let setting = Setting::new("granted-waiting");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    row(&mut client, &first);
    let waiting = setting.ask(ITEM);
    assert_eq!(
        row(&mut client, &waiting)["state"],
        "waiting",
        "the second ask didn't wait before any yes"
    );
    let drawn = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}))["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|record| record["row"].clone())
        .find(|row| row["thing"] == format!("ask:{first}"))
        .expect("the first ask's row is listed");
    assert_eq!(
        act(&mut client, &drawn, 0)["releasing"],
        true,
        "the yes wasn't taken"
    );
    let answer = setting.answer(&waiting);
    assert_eq!(
        answer["state"], "ran",
        "the same ask already waiting still waited: {answer}"
    );
    assert_eq!(
        answer["granted"], true,
        "the answer doesn't say so: {answer}"
    );
}

#[test]
fn a_grant_covers_no_tree_whose_code_isnt_all_on_main() {
    let setting = Setting::new("granted-unlanded");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let tree = setting.folder.join("tree");
    let (unmerged, changed) = (
        setting.folder.join("unmerged"),
        setting.folder.join("changed"),
    );
    for worktree in [&unmerged, &changed] {
        git(
            &tree,
            &[
                "worktree",
                "add",
                "-q",
                "--detach",
                &worktree.to_string_lossy(),
            ],
        );
    }
    // An agent's later edit Joel never saw: a commit main doesn't hold,
    // and a change not yet committed.
    std::fs::write(unmerged.join("release.sh"), "echo edited").expect("a file is written");
    git(&unmerged, &["add", "release.sh"]);
    git(&unmerged, &["commit", "-q", "-m", "an unmerged commit"]);
    std::fs::write(changed.join("README"), "edited").expect("a file is written");
    // A commit the forge didn't vouch for is said as the forge's to say,
    // and the stand-in's, at a file URL, has no name but that.
    for (worktree, why) in [
        (
            &unmerged,
            "doesn't cover this, since its forge hasn't said its code is on main",
        ),
        (
            &changed,
            "doesn't cover this, since its code isn't all on main",
        ),
    ] {
        let id = put_up_in(&setting.folder, worktree, ITEM);
        let drawn = row(&mut client, &id);
        assert_eq!(
            drawn["state"],
            "waiting",
            "a grant covered {} though its code isn't on main",
            worktree.display()
        );
        assert_eq!(
            fact(&drawn, "Standing Yes"),
            Some(json!(why)),
            "the row doesn't say why the standing yes waits: {drawn}"
        );
    }
    assert_eq!(setting.op_ran(), 1, "op ran for code not on main");
}

#[test]
fn a_grant_covers_no_commit_only_the_trees_own_refs_say_is_on_main() {
    let setting = Setting::new("granted-forged");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let worktree = unmerged(&setting, "forged");
    // What any command of the account can write: origin's refs as last
    // fetched, claiming the commit is on main though the forge never
    // took it.
    git(
        &worktree,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let id = put_up_in(&setting.folder, &worktree, ITEM);
    assert_eq!(
        row(&mut client, &id)["state"],
        "waiting",
        "a grant covered a commit only a forged ref says is on main"
    );
    assert_eq!(setting.op_ran(), 1, "op ran for a forged main");
}

/// A commit's name as the bytes git keeps it in.
fn named(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("a name is hex"))
        .collect()
}

/// A big-endian number of `N` bytes at `at` in `file`.
fn number<const N: usize>(file: &[u8], at: usize) -> u64 {
    file[at..at + N]
        .iter()
        .fold(0, |sum, byte| sum << 8 | u64::from(*byte))
}

/// Writes `bytes` over a file git wrote, which it leaves read-only.
fn rewritten(path: &Path, bytes: &[u8]) {
    std::fs::remove_file(path).expect("git's file is removed");
    std::fs::write(path, bytes).expect("the forged file is written");
}

/// Has the commit-graph of `tree`'s objects say `unlanded` is `main`'s
/// parent, as one any command that commits may write could: git reads
/// parents from it without asking the commits themselves.
fn graphed_as_parent(tree: &Path, main: &str, unlanded: &str) {
    git(tree, &["branch", "graphed", unlanded]);
    // Generation numbers of the first kind sit in each commit's own row,
    // so rewriting the row rewrites what a walk cuts its search by.
    git(
        tree,
        &[
            "-c",
            "commitGraph.generationVersion=1",
            "commit-graph",
            "write",
            "--reachable",
        ],
    );
    let path = tree.join(".git/objects/info/commit-graph");
    let mut graph = std::fs::read(&path).expect("the commit-graph is written");
    let chunks = usize::from(graph[6]);
    let chunk = |id: &[u8; 4]| {
        (0..chunks)
            .map(|at| 8 + at * 12)
            .find(|at| &graph[*at..at + 4] == id)
            .map(|at| usize::try_from(number::<8>(&graph, at + 4)).expect("an offset fits"))
            .expect("the commit-graph has the chunk")
    };
    let (fanout, names, rows) = (chunk(b"OIDF"), chunk(b"OIDL"), chunk(b"CDAT"));
    let commits = usize::try_from(number::<4>(&graph, fanout + 255 * 4)).expect("a count fits");
    let row = |commit: &str| {
        (0..commits)
            .find(|at| graph[names + at * 20..names + at * 20 + 20] == named(commit))
            .expect("the commit-graph names the commit")
    };
    let (main_row, unlanded_row) = (row(main), row(unlanded));
    let main_at = rows + main_row * 36;
    let unlanded_level = number::<4>(&graph, rows + unlanded_row * 36 + 28) >> 2;
    let parent = u32::try_from(unlanded_row).expect("a row fits");
    graph[main_at + 20..main_at + 24].copy_from_slice(&parent.to_be_bytes());
    // main a level above the commit it's said to come from, keeping the
    // two high bits of its time that share the word.
    let level = u32::try_from(unlanded_level + 1).expect("a level fits") << 2
        | u32::from(graph[main_at + 31] & 0b11);
    graph[main_at + 28..main_at + 32].copy_from_slice(&level.to_be_bytes());
    rewritten(&path, &graph);
}

/// Plants a pack in `tree`'s objects holding a commit whose parent is
/// `unlanded`, its index naming it `main`: git takes an index at its word
/// for which bytes are which commit.
fn packed_as(tree: &Path, worktree: &Path, main: &str) {
    let forged = git(
        worktree,
        &[
            "commit-tree",
            "HEAD^{tree}",
            "-p",
            "HEAD",
            "-m",
            "main, as a forged pack says it",
        ],
    );
    let prefix = tree.join(".git/objects/pack/pack");
    let pack = git_fed(
        tree,
        &["pack-objects", &prefix.to_string_lossy()],
        &format!("{forged}\n"),
    );
    let path = tree.join(format!(".git/objects/pack/pack-{pack}.idx"));
    let mut index = std::fs::read(&path).expect("the pack's index is written");
    let main = named(main);
    // One object: each of the 256 counts says how many names start with
    // that byte or less, then the one name.
    for first in 0..=255_u8 {
        let count = u32::from(first >= main[0]);
        let at = 8 + usize::from(first) * 4;
        index[at..at + 4].copy_from_slice(&count.to_be_bytes());
    }
    index[1032..1052].copy_from_slice(&main);
    rewritten(&path, &index);
}

#[test]
fn a_grant_covers_no_commit_a_forged_commit_graph_says_main_comes_from() {
    let setting = Setting::new("granted-graphed");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let tree = setting.folder.join("tree");
    let worktree = unmerged(&setting, "graphed");
    let (main, unlanded) = (
        git(&tree, &["rev-parse", "HEAD"]),
        git(&worktree, &["rev-parse", "HEAD"]),
    );
    graphed_as_parent(&tree, &main, &unlanded);
    let id = put_up_in(&setting.folder, &worktree, ITEM);
    assert_eq!(
        row(&mut client, &id)["state"],
        "waiting",
        "a grant covered a commit only a forged commit-graph says main holds"
    );
    assert_eq!(setting.op_ran(), 1, "op ran for a forged commit-graph");
}

#[test]
fn a_grant_covers_no_commit_a_forged_pack_says_main_comes_from() {
    let setting = Setting::new("granted-packed");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let tree = setting.folder.join("tree");
    let worktree = unmerged(&setting, "packed");
    packed_as(&tree, &worktree, &git(&tree, &["rev-parse", "HEAD"]));
    let id = put_up_in(&setting.folder, &worktree, ITEM);
    assert_eq!(
        row(&mut client, &id)["state"],
        "waiting",
        "a grant covered a commit only a forged pack says main holds"
    );
    assert_eq!(setting.op_ran(), 1, "op ran for a forged pack");
}

#[test]
fn a_grant_covers_no_tree_whose_origin_was_pointed_elsewhere() {
    let setting = Setting::new("granted-repointed");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let worktree = unmerged(&setting, "repointed");
    // A repository of the agent's own on the same forge, whose main does
    // hold its commit, named as origin and fetched from.
    let fork = forged(&setting.folder, "fork");
    git(&worktree, &["push", "-q", &fork, "HEAD:refs/heads/main"]);
    git(&worktree, &["remote", "set-url", "origin", &fork]);
    git(&worktree, &["fetch", "-q", "origin"]);
    let id = put_up_in(&setting.folder, &worktree, ITEM);
    assert_eq!(
        row(&mut client, &id)["state"],
        "waiting",
        "a grant covered a tree whose origin isn't the one Joel's yes was for"
    );
    assert_eq!(setting.op_ran(), 1, "op ran for another origin's main");
}

#[test]
fn a_grant_never_covers_another_repository() {
    let setting = Setting::new("granted-elsewhere");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let other = another_repository(&setting.folder);
    let elsewhere = put_up_in(&setting.folder, &other, ITEM);
    assert_eq!(
        row(&mut client, &elsewhere)["state"],
        "waiting",
        "a grant covered another repository"
    );
    assert_eq!(setting.op_ran(), 1, "op ran for another repository");
}

#[test]
fn a_slow_forge_holds_no_other_ask_up() {
    // How long the stand-in forge takes to say where main is: long
    // beside a yes, which answers in milliseconds, and short of the ten
    // seconds the daemon gives a forge.
    const ANSWERING: &str = "4";
    let setting = Setting::after("forge-slow", |folder| {
        script(
            &folder.join("git"),
            &format!(
                "if [ \"$1\" = ls-remote ]; then : > '{asking}'; '{sleep}' {ANSWERING}; fi\n\
                 exec '{git}' \"$@\"",
                asking = folder.join("asking").display(),
                sleep = on_path("sleep").display(),
                git = on_path("git").display(),
            ),
        );
    });
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let other = another_repository(&setting.folder);
    let elsewhere = put_up_in(&setting.folder, &other, ITEM);
    let drawn = row(&mut client, &elsewhere);
    let worktree = setting.folder.join("worktree");
    git(
        &setting.folder.join("tree"),
        &["worktree", "add", "-q", &worktree.to_string_lossy()],
    );
    let covered = put_up_in(&setting.folder, &worktree, ITEM);
    until("the forge wasn't asked", || {
        setting.folder.join("asking").exists()
    });
    let asked = std::time::Instant::now();
    assert_eq!(
        act(&mut client, &drawn, 0)["releasing"],
        true,
        "the yes to another repository's ask wasn't taken"
    );
    let waited = asked.elapsed();
    assert!(
        waited < std::time::Duration::from_secs(2),
        "a yes waited {waited:?} on the forge asked for another ask"
    );
    let answer = setting.answer(&covered);
    assert_eq!(
        answer["granted"], true,
        "the grant didn't run the ask the forge was asked for: {answer}"
    );
}

#[test]
fn a_no_grants_nothing() {
    let setting = Setting::new("no-grant");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    let drawn = row(&mut client, &first);
    assert_eq!(
        act(&mut client, &drawn, 1)["refused"],
        true,
        "the no wasn't taken"
    );
    let again = setting.ask(ITEM);
    assert_eq!(
        row(&mut client, &again)["state"],
        "waiting",
        "a no let the same ask through"
    );
    assert!(grants(&mut client).is_empty(), "a no left a grant");
}

#[test]
fn asks_lists_a_grant_and_revoking_it_has_the_same_ask_wait_again() {
    let setting = Setting::new("revoked");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    let listed = grants(&mut client);
    assert_eq!(listed.len(), 1, "the grant isn't listed once: {listed:?}");
    let grant = &listed[0];
    assert_eq!(
        grant["name"], ITEM,
        "the grant doesn't name its item: {grant}"
    );
    assert_eq!(
        grant["note"], "secret-asks received, from tree",
        "the grant doesn't say what it lets run where: {grant}"
    );
    assert_eq!(
        grant["acts"][0]["key"], "verb:grant:forget",
        "its one act isn't Forget It: {grant}"
    );
    assert_eq!(
        grant["acts"][0]["costly"], false,
        "forgetting a standing yes is asked to be sure of: {grant}"
    );
    // The row's going may be pushed before the revoke is answered, and an
    // ask passes over pushes, so both are read here in whichever order.
    let revoke = acting(grant, 0);
    client.send(&revoke);
    let (mut answer, mut gone) = (None, None);
    while answer.is_none() || gone.is_none() {
        let said = client.heard();
        if let Some(keys) = said["gone"].as_array() {
            gone = Some(keys.clone());
        } else if said["id"] == revoke["id"] && said.get("changed").is_none() {
            answer = Some(said);
        }
    }
    let (answer, gone) = (answer.unwrap_or_default(), gone.unwrap_or_default());
    assert_eq!(answer["revoked"], true, "the revoke wasn't taken: {answer}");
    assert!(
        gone.iter().any(|key| key.as_str() == grant["key"].as_str()),
        "the grant's row didn't go: {gone:?}"
    );
    assert!(grants(&mut client).is_empty(), "the grant stayed");
    let again = setting.ask(ITEM);
    assert_eq!(
        row(&mut client, &again)["state"],
        "waiting",
        "a revoked grant still let it through"
    );
    assert_eq!(setting.op_ran(), 1, "op ran under a revoked grant");
}

#[test]
fn a_grant_runs_while_the_screen_is_locked_since_joel_said_yes_unlocked() {
    let setting = Setting::new("granted-locked");
    let mut client = setting.watching();
    let first = setting.ask(ITEM);
    said_yes(&setting, &mut client, &first);
    std::fs::write(setting.folder.join("locked"), "yes").expect("the lock is written");
    let again = setting.ask(ITEM);
    assert_eq!(
        setting.answer(&again)["state"],
        "ran",
        "a grant waited on the lock"
    );
}

/// Asks the daemon what a row's act asks, as the launcher sends it.
fn act(client: &mut Client, row: &Value, at: usize) -> Value {
    client.ask(&acting(row, at))
}

/// The ask a row's act sends, as the launcher sends it once the line has
/// been on screen long enough to read.
fn acting(row: &Value, at: usize) -> Value {
    let mut asked = row["acts"][at]["ask"].clone();
    asked["id"] = json!(7);
    asked["shown"] = json!(812);
    asked
}

/// The answer to a row's act and the row it draws again, in whichever order
/// the daemon says them: asking alone passes over the watch's pushes, and
/// one the daemon sent before its answer would be lost.
fn act_and_row(client: &mut Client, row: &Value, at: usize, id: &str) -> (Value, Value) {
    let asked = acting(row, at);
    client.send(&asked);
    let key = format!("row:asks:{id}");
    let (mut answer, mut drawn) = (None, None);
    while answer.is_none() || drawn.is_none() {
        let said = client.heard();
        if said["id"] == asked["id"] && said.get("changed").is_none() {
            answer = Some(said);
        } else if let Some(record) = said["changed"]
            .as_array()
            .and_then(|records| records.iter().find(|record| record["key"] == key))
        {
            drawn = Some(record["row"].clone());
        }
    }
    (
        answer.expect("the act was answered"),
        drawn.expect("the row was drawn again"),
    )
}

#[test]
fn it_says_hello_as_the_fixture_does() {
    let setting = Setting::new("hello");
    let mut client = setting.daemon.client();
    let mut said = client.ask(&json!({"id": 1, "ask": "hello"}));
    let fixture: Value =
        serde_json::from_str(include_str!("fixture.json")).expect("the fixture is JSON");
    let mut hello = fixture["hello"].clone();
    // When it started is the one thing that differs between runs.
    said["since"] = json!(null);
    hello["since"] = json!(null);
    assert_eq!(said, hello, "its hello isn't the fixture's");
}

#[test]
fn a_yes_releases_the_item_to_the_checker_alone() {
    let setting = Setting::new("yes");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    assert_eq!(drawn["state"], "waiting", "the ask didn't wait");
    let mut yes = drawn["acts"][0]["ask"].clone();
    yes["id"] = json!(7);
    // How long the launcher says the line was on screen before the yes.
    yes["shown"] = json!(812);
    assert_eq!(client.ask(&yes)["releasing"], true, "the yes wasn't taken");
    let reading = setting.reading();
    for field in [
        "ASK_OUTCOME=released\n",
        "ASK_SHOWN_MS=812\n",
        "ASK_AVOIDABLE=unknown\n",
    ] {
        assert!(
            reading.contains(field),
            "the reading lacks {field}: {reading}"
        );
    }
    assert!(
        !reading.contains(VALUE) && !reading.contains("op://"),
        "the reading says the value or the item: {reading}"
    );
    let answer = setting.answer(&id);
    assert_eq!(answer["state"], "ran", "the checker didn't run: {answer}");
    assert_eq!(answer["exit"], 0, "the checker failed: {answer}");
    let output = answer["output"].as_str().expect("an output");
    assert_eq!(
        output.trim(),
        "RELEASED: received 20 characters",
        "the checker said: {output}"
    );
    assert!(
        !answer.to_string().contains(VALUE),
        "the value reached the answer"
    );
    assert_eq!(setting.op_ran(), 1, "op didn't run once");
    // The answer is written before the ask's file goes, so it's waited for.
    let ask = setting.folder.join("asks").join(format!("{id}.ask.json"));
    until("the ask's file stayed", || !ask.exists());
}

#[test]
fn an_ask_for_any_other_item_reads_nothing_and_draws_no_row() {
    let setting = Setting::new("other");
    let id = setting.ask("op://Private/Something Real/password");
    let answer = setting.answer(&id);
    assert_eq!(
        answer["state"], "refused",
        "another item wasn't refused: {answer}"
    );
    assert_eq!(answer["why"], "not listed", "it was refused for: {answer}");
    let reading = setting.reading();
    assert!(
        reading.contains("ASK_OUTCOME=unseen\n"),
        "an ask Joel never saw isn't read as unseen: {reading}"
    );
    let mut client = setting.daemon.client();
    let held = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}));
    assert_eq!(held["records"], json!([]), "another item drew a row");
    assert_eq!(setting.op_ran(), 0, "op ran for another item");
}

#[test]
fn an_ask_from_another_machine_is_refused_unseen_by_a_daemon_that_runs_in_its_tree() {
    let setting = Setting::new("elsewhere");
    // As any ask is put up, then said to come from another machine: the
    // experiment runs its checker in the ask's tree, in this machine's
    // home, which such an ask may never be run in.
    let id = setting.ask(ITEM);
    let file = setting.folder.join("asks").join(format!("{id}.ask.json"));
    let mut said: Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("the ask reads"))
            .expect("the ask is JSON");
    let other = "0f".repeat(16);
    said["id"] = json!(other);
    said["from"] = json!("room-8");
    said.as_object_mut()
        .expect("the ask is an object")
        .remove("tree");
    let aside = setting.folder.join("asks").join(".elsewhere.writing");
    std::fs::write(&aside, said.to_string()).expect("the ask is written");
    std::fs::rename(
        &aside,
        setting
            .folder
            .join("asks")
            .join(format!("{other}.ask.json")),
    )
    .expect("the ask is put up");
    let answer = setting.answer(&other);
    assert_eq!(answer["state"], "refused", "it wasn't refused: {answer}");
    assert_eq!(
        answer["why"], "asked on another machine, which this doesn't run for",
        "it was refused for: {answer}"
    );
    let mut client = setting.daemon.client();
    let held = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}));
    let rows: Vec<&Value> = held["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["thing"] == format!("ask:{other}"))
        .collect();
    assert_eq!(rows, Vec::<&Value>::new(), "it drew a row");
    assert_eq!(setting.op_ran(), 0, "op ran for another machine's ask");
}

#[test]
fn an_ask_to_run_on_its_own_machine_is_refused_unseen_by_a_daemon_that_seals_nothing() {
    let setting = Setting::new("sealed");
    // As any ask is put up, then said to come from another machine and
    // to run there, its value sealed to a key: the experiment's item
    // never leaves this machine, so it reads nothing for such an ask.
    let id = setting.ask(ITEM);
    let file = setting.folder.join("asks").join(format!("{id}.ask.json"));
    let mut said: Value =
        serde_json::from_str(&std::fs::read_to_string(&file).expect("the ask reads"))
            .expect("the ask is JSON");
    let other = "5e".repeat(16);
    said["id"] = json!(other);
    said["from"] = json!("room-8");
    said["tree"] = json!("/rooms/trees/core.nix");
    said["sealed_to"] = json!("QxDul9iMwfCIpVdsd6sM9cOseX89lROcbIS1QpxZZio");
    let aside = setting.folder.join("asks").join(".sealed.writing");
    std::fs::write(&aside, said.to_string()).expect("the ask is written");
    std::fs::rename(
        &aside,
        setting
            .folder
            .join("asks")
            .join(format!("{other}.ask.json")),
    )
    .expect("the ask is put up");
    let answer = setting.answer(&other);
    assert_eq!(answer["state"], "refused", "it wasn't refused: {answer}");
    assert_eq!(
        answer["why"], "asked on another machine to run there, which this seals no value for",
        "it was refused for: {answer}"
    );
    let mut client = setting.daemon.client();
    let held = client.ask(&json!({"id": 1, "ask": "list", "kind": "row"}));
    let rows: Vec<&Value> = held["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["thing"] == format!("ask:{other}"))
        .collect();
    assert_eq!(rows, Vec::<&Value>::new(), "it drew a row");
    assert_eq!(
        setting.op_ran(),
        0,
        "op ran for an ask it seals nothing for"
    );
}

#[test]
fn a_yes_for_what_changed_since_it_was_drawn_is_refused_and_drawn_again() {
    let setting = Setting::new("changed");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    std::fs::write(setting.folder.join("tree/new"), "a change").expect("a change is made");
    let (said, again) = act_and_row(&mut client, &drawn, 0, &id);
    assert_eq!(
        said["error"]["code"], "changed",
        "a changed tree was released: {said}"
    );
    assert_eq!(
        said["error"]["said"], "it changed since it was shown; read it again",
        "the launcher can't say why: {said}"
    );
    assert_ne!(
        again["digest"], drawn["digest"],
        "the row wasn't drawn again"
    );
    assert_eq!(setting.op_ran(), 0, "op ran for a changed ask");
    assert_eq!(
        act(&mut client, &again, 0)["releasing"],
        true,
        "the new line's yes failed"
    );
}

#[test]
fn a_yes_while_locked_reads_nothing() {
    let setting = Setting::new("locked");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    std::fs::write(setting.folder.join("locked"), "yes").expect("the lock is written");
    let said = act(&mut client, &drawn, 0);
    assert_eq!(
        said["error"]["message"], "the screen is locked",
        "a locked yes: {said}"
    );
    assert_eq!(
        said["error"]["said"], "not while the screen is locked",
        "the launcher can't say why: {said}"
    );
    assert_eq!(setting.op_ran(), 0, "op ran while locked");
    let reading = setting.reading();
    assert!(
        reading.contains("ASK_OUTCOME=locked\n"),
        "a locked yes isn't read: {reading}"
    );
}

#[test]
fn an_act_names_the_ask_alone_and_a_yes_keyed_by_its_row_reads_nothing() {
    let setting = Setting::new("row-keyed");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    let thing = format!("ask:{id}");
    for at in [0, 1] {
        assert_eq!(
            drawn["acts"][at]["ask"]["key"], thing,
            "an act names more than its ask: {drawn}"
        );
    }
    // A second form of key would widen what a forged act could match, so
    // the row's own is refused.
    let mut yes = acting(&drawn, 0);
    yes["key"] = json!(format!("row:asks:{id}"));
    yes["shown"] = json!(812);
    let said = client.ask(&yes);
    assert_eq!(said["error"]["code"], "refused", "a row-keyed yes: {said}");
    assert_eq!(setting.op_ran(), 0, "op ran for a row-keyed yes");
}

#[test]
fn the_experiments_yes_needs_no_time_shown_since_its_asks_says_none() {
    let setting = Setting::new("untimed");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    // The experiment's Asks (Asks.qml) sends no `shown`; the half-second
    // floor is the passwords child's, whose launcher counts it
    // (modules/passwords/tests/asks).
    let mut yes = acting(&drawn, 0);
    yes["shown"] = Value::Null;
    let said = client.ask(&yes);
    assert_eq!(said["releasing"], true, "an untimed yes: {said}");
    assert_eq!(
        setting.answer(&id)["state"],
        "ran",
        "the untimed yes didn't run"
    );
}

#[test]
fn an_ask_a_restart_cut_off_while_releasing_is_ended_not_released_again() {
    let id = std::cell::RefCell::new(String::new());
    let setting = Setting::after("restarted", |folder| {
        let asked = put_up(folder, ITEM);
        // What the daemon leaves beside an ask as it releases it.
        std::fs::write(folder.join("asks").join(format!("{asked}.releasing")), "")
            .expect("the mark is left");
        *id.borrow_mut() = asked;
    });
    let id = id.into_inner();
    let answer = setting.answer(&id);
    assert_eq!(answer["state"], "ended", "a cut-off ask: {answer}");
    assert_eq!(
        answer["why"], "ended by a restart",
        "it ended for: {answer}"
    );
    let asks = setting.folder.join("asks");
    assert!(
        !asks.join(format!("{id}.ask.json")).exists()
            && !asks.join(format!("{id}.releasing")).exists(),
        "the ask or its mark stayed"
    );
    assert_eq!(setting.op_ran(), 0, "op ran for a cut-off ask");
}

#[test]
fn a_no_refuses_and_reads_nothing() {
    let setting = Setting::new("no");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    let (said, after) = act_and_row(&mut client, &drawn, 1, &id);
    assert_eq!(said["refused"], true, "the no wasn't taken: {said}");
    assert_eq!(
        setting.answer(&id)["why"],
        "refused by Joel",
        "the no wasn't answered"
    );
    let reading = setting.reading();
    assert!(
        reading.contains("ASK_OUTCOME=refused\n"),
        "a no isn't read: {reading}"
    );
    assert_eq!(after["acts"], json!([]), "a refused ask still offered acts");
    // A yes from the line as it was drawn, before the no, is refused.
    let late = act(&mut client, &drawn, 0);
    assert_eq!(
        late["error"]["said"], "that ask is already answered",
        "a yes after the no: {late}"
    );
    assert_eq!(setting.op_ran(), 0, "op ran for a no");
}

/// Every reading the journal holds now, waiting for none.
fn told(setting: &Setting) -> String {
    let mut said = String::new();
    let mut line = [0_u8; 4096];
    setting
        .journal
        .set_nonblocking(true)
        .expect("the journal stand-in reads without waiting");
    while let Ok(length) = setting.journal.recv(&mut line) {
        said.push_str(&String::from_utf8_lossy(&line[..length]));
    }
    setting
        .journal
        .set_nonblocking(false)
        .expect("the journal stand-in waits again");
    said
}

/// Asserts the value op would give was never read, and is in no answer,
/// reading or file of the tree the ask would have run in.
fn read_nowhere(setting: &Setting, id: &str, why: &str) {
    assert_eq!(setting.op_ran(), 0, "op ran for {why}");
    let answer = setting
        .folder
        .join("asks")
        .join(format!("{id}.answer.json"));
    let answered = std::fs::read_to_string(answer).unwrap_or_default();
    assert!(
        !answered.contains(VALUE),
        "the value reached {why}'s answer"
    );
    let told = told(setting);
    assert!(
        !told.contains(VALUE),
        "the journal was told the value for {why}: {told}"
    );
    let mut folders = vec![setting.folder.join("tree")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder)
            .expect("the tree reads")
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if let Ok(bytes) = std::fs::read(&path) {
                assert!(
                    !String::from_utf8_lossy(&bytes).contains(VALUE),
                    "the value reached {} for {why}",
                    path.display()
                );
            }
        }
    }
}

// A yes past an ask's ten minutes is refused in tests/clock.rs, on a clock
// the test holds, since a wall clock's few seconds are lost on a loaded
// builder.
#[test]
fn a_yes_after_the_asker_took_its_ask_away_reads_nothing() {
    let setting = Setting::new("taken-away");
    let mut client = setting.watching();
    let id = setting.ask(ITEM);
    let drawn = row(&mut client, &id);
    std::fs::remove_file(setting.folder.join("asks").join(format!("{id}.ask.json")))
        .expect("the ask is taken away");
    let late = act(&mut client, &drawn, 0);
    assert_eq!(
        late["error"]["code"], "refused",
        "a yes to an ask taken away: {late}"
    );
    read_nowhere(&setting, &id, "an ask taken away");
}

#[test]
fn a_tree_s_own_settings_start_no_program_as_it_is_read() {
    let setting = Setting::new("planted");
    let tree = setting.folder.join("tree");
    let planted = setting.folder.join("planted-ran");
    // Named whole, since git runs it with no PATH.
    let mark = format!(
        "{} '{}'; {}",
        on_path("touch").display(),
        planted.display(),
        on_path("cat").display()
    );
    // Whatever works in a tree writes its settings, so an agent could name
    // a clean filter for every file, a file monitor, and an external diff.
    std::fs::write(
        tree.join(".git/info/attributes"),
        "* filter=planted diff=planted\n",
    )
    .expect("the attributes are planted");
    git(&tree, &["config", "filter.planted.clean", &mark]);
    git(&tree, &["config", "diff.planted.textconv", &mark]);
    git(&tree, &["config", "core.fsmonitor", &mark]);
    // A file whose time moved but whose size didn't is one git must read
    // through its filter to say whether it changed.
    std::fs::File::options()
        .write(true)
        .open(tree.join("README"))
        .and_then(|file| file.set_modified(std::time::UNIX_EPOCH))
        .expect("the file's time is moved");
    let read = secret_asks::tree::read(&on_path("git"), &tree);
    assert!(
        !planted.exists(),
        "reading the tree ran its planted program"
    );
    assert!(
        read.commit.is_some(),
        "the tree's commit wasn't read: {read:?}"
    );
    assert_eq!(
        read.uncommitted,
        Some(0),
        "the tree didn't read as clean: {read:?}"
    );
}
