//! What the tests share: homes laid out as pi writes them, git kept to the
//! test's own settings, and a remote for the chain. The tests run git, age,
//! age-keygen, gitleaks and ssh-keygen, which the package's check puts on
//! its PATH.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};

use rusqlite::Connection;

pub use crate::backup::back_up as back_up_with;
use crate::backup::{Outcome, describe};
use crate::chain::{BUNDLE_NAME, CHAIN_KEY, Limits, Plugins, open_chain};
use crate::error::Result;
use crate::places::Places;
use crate::presence::Presence;
use crate::publish::Remote;
use crate::records::Sources;
use crate::repository::Repository;
use crate::run::Tools;
use crate::scratch::Scratch;

pub const QUEST: &str = "QEST-20260924-AAAAAA";
pub const OTHER: &str = "QEST-20260924-BBBBBB";
pub const PLAN: &str = "PLAN-20260924-CCCCCC";
pub const RSCH: &str = "RSCH-20260924-DDDDDD";
pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0";

/// Shaped like a GitHub token so gitleaks' github-pat rule fires on it
/// where a test lays it down. It is no token, and is written in two
/// halves so that a scan of this source finds none either.
pub const TOKEN: &str = concat!("ghp_", "R8x2Lq7Vt0Nw4Kz9Pb3Hj6Mc1Yd5Fs8Ga2Ue");

/// A text gitleaks takes for an image, and reads nothing of the file
/// holding it, where the file holds it `lead` bytes in: the letters DICM
/// 128 bytes into the file. Behind a line of the run's own, as a scan
/// lays out what gitleaks passed over (secrets.rs), it reads as text.
pub fn taken_for_an_image(lead: usize) -> String {
    format!("{}DICM", "x".repeat(128 - lead))
}

/// A text gitleaks reads nothing of the file holding it, `lead` bytes in,
/// at either look a scan takes: DICM 128 bytes into the file at the
/// first, and at the second, behind the line the scan lays it out with,
/// ustar 257 bytes in, which gitleaks takes for an archive.
pub fn hidden_at_both_looks(lead: usize) -> String {
    let opening = crate::secrets::OPENING.len();
    let image = taken_for_an_image(lead);
    let between = "x".repeat(257 - opening - lead - image.len());
    format!("{image}{between}ustar")
}

/// The fixed P-256 tag recipient age's tagtest plugin answers for, the same
/// kind of recipient a laptop's TPM and a Mac's Secure Enclave give.
pub const TAG_RECIPIENT: &str =
    "age1tag1qwe0kafsjrar4txm6heqnhpfuggzr0gvznz7fvygxrlq90u5mq2pysxtw6h";

/// A piece small enough that every bundle these tests seal needs several.
pub const SMALL_PIECE: u64 = 256;

/// The harness's memory table, as the harness's memory creates it.
pub const SCHEMA: &str = "CREATE TABLE facts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    scope TEXT NOT NULL,
    text TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '[]',
    source TEXT,
    status TEXT NOT NULL DEFAULT 'active',
    created_at INTEGER NOT NULL,
    recalled_count INTEGER NOT NULL DEFAULT 0,
    last_recalled_at INTEGER
)";

/// A quest's files, by quest-relative path, each from text or bytes.
macro_rules! files {
    ($($path:expr => $content:expr),* $(,)?) => {
        vec![$(($path.to_string(), AsRef::<[u8]>::as_ref(&$content).to_vec())),*]
    };
}
pub(crate) use files;

/// rhythm's minutes of Joel at the machine, the last of them `ago` before
/// now, in a file in the folder.
pub fn seen_last(folder: &Path, ago: std::time::Duration) -> PathBuf {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let last = now - ago.as_secs();
    write(&folder.join("seen"), format!("{}\n{last}\n", last - 60))
}

/// Write a file, and the folders it's in, returning its path.
pub fn write(path: &Path, content: impl AsRef<[u8]>) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
    path.to_owned()
}

/// Write a shell script running these lines, as a stand-in for a tool or a
/// remote's hook.
///
/// A shell writes it, not this process. A file being written can't be run,
/// and a test beside this one that starts a program just then carries the
/// file, still open to write, into the program it starts, for as long as
/// that takes: twice on 7 December a stand-in written here was refused as
/// "Text file busy" when the run under test started it. Written by a
/// shell, it is open to write in no process that outlives the writing.
pub fn script_written_by_a_shell(script: &Path, lines: &str) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let shell = on_the_path("sh");
    let mut writer = Command::new(&shell)
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(script)
        .stdin(Stdio::piped())
        .spawn()
        .expect("a shell to write the script");
    let written = format!("#!{}\n{lines}\n", shell.display());
    writer
        .stdin
        .take()
        .expect("the shell's input")
        .write_all(written.as_bytes())
        .unwrap();
    assert!(
        writer.wait().unwrap().success(),
        "writing {}",
        script.display()
    );
}

/// A program on the PATH the tests run with.
pub fn on_the_path(program: &str) -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH to find the tools on");
    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|found| found.is_file())
        .unwrap_or_else(|| panic!("{program} on the PATH"))
}

/// Every command some tools ran, as `Tools::runs` keeps them.
pub type Runs = std::sync::Arc<std::sync::Mutex<Vec<Vec<OsString>>>>;

/// The files git was handed to hash in the runs kept, each by its path.
pub fn hashed(runs: &Runs) -> Vec<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let runs = runs.lock().unwrap();
    runs.iter()
        .filter(|run| run.iter().any(|word| word == "--stdin-paths"))
        .filter_map(|run| run.last())
        .flat_map(|paths| paths.as_bytes().split(|byte| *byte == b'\n'))
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(std::ffi::OsStr::from_bytes(path)))
        .collect()
}

/// How many of the runs kept were git's of this subcommand.
pub fn gits(runs: &Runs, subcommand: &str) -> usize {
    let runs = runs.lock().unwrap();
    runs.iter()
        .filter(|run| run.first().is_some_and(|program| program == "git"))
        .filter(|run| run.iter().any(|word| word == subcommand))
        .count()
}

/// What each scan a stand-in for gitleaks kept was given, oldest first:
/// each record's text by its backup path, its pieces one after another
/// (secrets/pieces.rs), or by its number where a second look laid it out
/// under one.
pub fn scans(kept: &Path) -> Vec<BTreeMap<String, String>> {
    fn records(folder: &Path, within: &str, found: &mut BTreeMap<String, String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let inside = if within.is_empty() {
                name
            } else {
                format!("{within}/{name}")
            };
            if path.is_dir() {
                records(&path, &inside, found);
            } else {
                // A first look lays each piece in a folder of its number.
                let record = inside
                    .split_once('/')
                    .map_or(inside.as_str(), |(_, path)| path);
                let text: &mut String = found.entry(record.to_owned()).or_default();
                text.push_str(&String::from_utf8_lossy(&fs::read(&path).unwrap()));
            }
        }
    }
    let mut numbers: Vec<u32> = fs::read_dir(kept)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.unwrap().file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default();
    numbers.sort_unstable();
    numbers
        .into_iter()
        .map(|number| {
            let mut found = BTreeMap::new();
            records(&kept.join(number.to_string()), "", &mut found);
            found
        })
        .collect()
}

/// A home directory holding quest records laid out the way pi writes them.
pub struct Home {
    pub root: PathBuf,
    pub sources: Sources,
}

impl Home {
    /// The stores under root, their paths written against places.
    pub fn new(root: &Path, places: Places) -> Home {
        Home {
            root: root.to_owned(),
            sources: Sources {
                quests: root.join("share/quest-workflow/quests"),
                rules: root.join("share/governance/rules.json"),
                memory: root.join("state/memory/memory.db"),
                cleared: None,
                places,
            },
        }
    }

    /// Make the three stores, empty, as a fresh harness leaves them.
    pub fn create(self) -> Home {
        fs::create_dir_all(&self.sources.quests).unwrap();
        write(&self.sources.rules, "[]\n");
        fs::create_dir_all(self.sources.memory.parent().unwrap()).unwrap();
        Connection::open(&self.sources.memory)
            .unwrap()
            .execute_batch(SCHEMA)
            .unwrap();
        self
    }

    /// Write a quest's files, returning its folder.
    pub fn quest(&self, quest: &str, files: Vec<(String, Vec<u8>)>) -> PathBuf {
        let folder = self.sources.quests.join(quest);
        for (within, content) in files {
            write(&folder.join(within), content);
        }
        folder
    }

    /// Add facts made one after another, each a millisecond after the last.
    pub fn facts(&self, texts: &[&str], scope: &str) {
        let connection = Connection::open(&self.sources.memory).unwrap();
        for text in texts {
            connection
                .execute(
                    "insert into facts (scope, text, created_at) \
                     select ?, ?, coalesce(max(created_at), 1000) + 1 from facts",
                    (scope, text),
                )
                .unwrap();
        }
    }

    /// Take from memory the facts whose text holds these words.
    pub fn forget(&self, words: &str) {
        Connection::open(&self.sources.memory)
            .unwrap()
            .execute(
                "delete from facts where instr(text, ?) > 0",
                [words.to_owned()],
            )
            .unwrap();
    }

    /// Each fact's id, scope and text, in id order.
    pub fn fact_rows(&self) -> Vec<(i64, String, String)> {
        let connection = Connection::open(&self.sources.memory).unwrap();
        let mut rows = connection
            .prepare("select id, scope, text from facts order by id")
            .unwrap();
        rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    /// Write the rules store holding these rules.
    pub fn rules(&self, rules: &serde_json::Value) {
        write(
            &self.sources.rules,
            format!("{}\n", serde_json::to_string_pretty(rules).unwrap()),
        );
    }
}

/// A temporary home, with a backup repository beside it, and git kept to
/// the test's own settings: neither the machine's nor the agent's GIT_*
/// variables leak in.
pub struct Scene {
    scratch: Scratch,
    pub home: Home,
    pub repo: PathBuf,
    pub gitconfig: PathBuf,
    pub tools: Tools,
}

impl Scene {
    pub fn new() -> Scene {
        let scratch = Scratch::new().unwrap();
        let root = scratch.path().to_owned();
        let gitconfig = write(
            &root.join("gitconfig"),
            "[user]\n\tname = Test\n\temail = test@example.com\n",
        );
        let mut environment: Vec<(OsString, Option<OsString>)> = std::env::vars_os()
            .filter(|(name, _)| name.as_encoded_bytes().starts_with(b"GIT_"))
            .map(|(name, _)| (name, None))
            .collect();
        environment.extend([
            ("HOME".into(), Some(root.clone().into_os_string())),
            (
                "GIT_CONFIG_GLOBAL".into(),
                Some(gitconfig.clone().into_os_string()),
            ),
            ("GIT_CONFIG_NOSYSTEM".into(), Some("1".into())),
        ]);
        Scene {
            home: Home::new(&root, Places::default()).create(),
            repo: root.join("backup/quests.git"),
            gitconfig,
            tools: Tools::with_environment(environment),
            scratch,
        }
    }

    pub fn root(&self) -> &Path {
        self.scratch.path()
    }

    /// Back the home up into the scene's repository, publishing nothing.
    pub fn back_up(&self) -> Result<Outcome> {
        back_up_with(
            &self.tools,
            &self.home.sources,
            &self.repo,
            None,
            &Plugins::none(),
        )
    }

    /// The scene's tools, keeping every command they run.
    pub fn counted(&self) -> (Tools, Runs) {
        let runs = Runs::default();
        let mut counted = self.tools.clone();
        counted.runs = Some(std::sync::Arc::clone(&runs));
        (counted, runs)
    }

    /// The scene's tools with `lines` as their gitleaks: a script in a
    /// folder of the scene's own, named `folder`, first on their PATH.
    pub fn gitleaks_stood_in(&self, folder: &str, lines: &str) -> Tools {
        let stand_in = self.root().join(folder);
        fs::create_dir_all(&stand_in).unwrap();
        script_written_by_a_shell(&stand_in.join("gitleaks"), lines);
        let path = std::env::var_os("PATH").expect("a PATH to find the tools on");
        let mut places = vec![stand_in];
        places.extend(std::env::split_paths(&path));
        self.tools.with(
            "PATH",
            std::env::join_paths(places).unwrap().to_str().unwrap(),
        )
    }

    /// The scene's tools with a stand-in for gitleaks that keeps a copy of
    /// what each scan is given, a numbered folder a scan in the folder
    /// returned, and the threads it was told to take in `threads` beside
    /// them, then runs gitleaks' own.
    pub fn scans_kept(&self) -> (Tools, PathBuf) {
        let kept = self.root().join("gitleaks-kept/scans");
        fs::create_dir_all(&kept).unwrap();
        let tools = self.gitleaks_stood_in(
            "gitleaks-kept",
            &format!(
                "kept='{kept}'\nif [ \"$1\" = dir ]; then\n  number=$(ls \"$kept\" | wc -l)\n  \
                 cp -R \"$2\" \"$kept/$((number + 0))\"\n  \
                 printf '%s' \"${{GOMAXPROCS-}}\" > \"$kept/../threads\"\nfi\n\
                 exec '{gitleaks}' \"$@\"",
                kept = kept.display(),
                gitleaks = on_the_path("gitleaks").display(),
            ),
        );
        (tools, kept)
    }

    /// Back the home up with these tools, publishing nothing.
    pub fn back_up_by(&self, tools: &Tools) -> Result<Outcome> {
        back_up_with(
            tools,
            &self.home.sources,
            &self.repo,
            None,
            &Plugins::none(),
        )
    }

    /// Run git on the backup repository, returning what it printed.
    pub fn git(&self, args: &[&str]) -> String {
        self.git_in(&self.repo, args)
    }

    /// Run git on a repository, returning what it printed.
    pub fn git_in(&self, repo: &Path, args: &[&str]) -> String {
        Repository::new(repo, &self.tools).git(args).unwrap()
    }

    /// The quest records a commit holds, or with everything, the rules and
    /// memory too.
    pub fn backed_up(&self, rev: &str, everything: bool) -> Vec<String> {
        self.git(&["ls-tree", "-r", "--name-only", rev])
            .lines()
            .filter(|path| everything || path.starts_with("quests/"))
            .map(str::to_owned)
            .collect()
    }
}

/// A new age identity file, and its recipient.
pub fn age_key(tools: &Tools, directory: &Path, name: &str) -> (PathBuf, String) {
    let identity = directory.join(format!("{name}.txt"));
    tools
        .tool("age-keygen")
        .arg("-o")
        .arg(&identity)
        .output()
        .unwrap();
    let recipient = tools
        .tool("age-keygen")
        .arg("-y")
        .arg(&identity)
        .text()
        .unwrap();
    (identity, recipient.trim().to_owned())
}

/// The run's own account of a publish left to another machine: it did not
/// finish, and says another machine is writing the chain's branch. What
/// the remote holds after is the case's to read.
#[track_caller]
pub fn assert_left_to_another_machine(outcome: &Outcome) {
    assert!(!outcome.pushed, "{}", describe(outcome));
    assert!(
        outcome
            .publish_error
            .as_deref()
            .unwrap_or("")
            .contains("another machine is writing it"),
        "{}",
        describe(outcome)
    );
}

/// A scene whose backups are published as a chain on a branch of its own.
pub struct ChainScene {
    scene: Scene,
    pub identity: PathBuf,
    pub remote_dir: PathBuf,
    pub remote: Remote,
}

impl Deref for ChainScene {
    type Target = Scene;

    fn deref(&self) -> &Scene {
        &self.scene
    }
}

impl DerefMut for ChainScene {
    fn deref_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

impl ChainScene {
    pub fn new() -> ChainScene {
        let scene = Scene::new();
        let (identity, recipient) = age_key(&scene.tools, scene.root(), "machine");
        let remote_dir = scene.root().join("remote.git");
        let remote = Remote {
            url: remote_dir.to_string_lossy().into_owned(),
            branch: "age/test".to_owned(),
            recipients: vec![recipient],
            identities: vec![identity.clone()],
            limits: Limits::default(),
            // No sign of Joel at the machine, as on a machine that keeps
            // none, so a scene sends whatever it has.
            presence: Presence::unknown(),
        };
        scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);
        ChainScene {
            scene,
            identity,
            remote_dir,
            remote,
        }
    }

    /// The scene's remote with its limits changed.
    pub fn remote_with(&self, change: impl FnOnce(&mut Limits)) -> Remote {
        let mut remote = self.remote.clone();
        change(&mut remote.limits);
        remote
    }

    /// The scene's remote with its limits changed, at a place no push
    /// reaches.
    pub fn remote_out_of_reach(&self, change: impl FnOnce(&mut Limits)) -> Remote {
        let mut remote = self.remote_with(change);
        remote.url = self
            .root()
            .join("nowhere.git")
            .to_string_lossy()
            .into_owned();
        remote
    }

    /// A scene whose chain counts as long at two bundles and holds two,
    /// both pushed, with someone at the machine all the while, so it's
    /// long enough to start again once they're away: the scene, the mark
    /// that says they're there, the remote that reads it and what the
    /// second backup made.
    pub fn long_at_two_bundles_with_someone_at_the_machine()
    -> (ChainScene, PathBuf, Remote, Outcome) {
        let scene = ChainScene::new();
        scene.bare_remote();
        let (mark, presence) = scene.someone_at_the_machine();
        let mut remote = scene.remote_with(|limits| limits.checkpoint_after = 2);
        remote.presence = presence;
        scene.back_up(&remote).unwrap();
        scene.change("Two");
        let last = scene.back_up(&remote).unwrap();
        assert_eq!(scene.published().len(), 2, "the scene's backups went up");
        (scene, mark, remote, last)
    }

    /// A mark of someone at the machine, there from now on, and the signs
    /// that read it.
    pub fn someone_at_the_machine(&self) -> (PathBuf, Presence) {
        let mark = self.root().join("someone-at-the-machine");
        fs::write(&mark, "").unwrap();
        let presence = Presence {
            mark: Some(mark.clone()),
            ..Presence::unknown()
        };
        (mark, presence)
    }

    /// Have a run have found him away this long ago, the machine awake
    /// ever since, so the next that finds him away counts from there.
    pub fn watched_away(&self, ago: std::time::Duration) {
        crate::away::found_away(&Repository::new(&self.repo, &self.tools), ago, ago);
    }

    /// Have a run have found him away this long ago, with the machine
    /// awake this much of the time since and asleep the rest.
    pub fn found_away(&self, ago: std::time::Duration, awake_of_it: std::time::Duration) {
        crate::away::found_away(&Repository::new(&self.repo, &self.tools), ago, awake_of_it);
    }

    /// Make the remote repository, empty.
    pub fn bare_remote(&self) {
        self.tools
            .tool("git")
            .args(["init", "--quiet", "--bare"])
            .arg(&self.remote_dir)
            .output()
            .unwrap();
    }

    /// Back up into the scene's repository and publish to the remote.
    pub fn back_up(&self, remote: &Remote) -> Result<Outcome> {
        self.back_up_into(&self.repo, remote)
    }

    /// Back up into another repository, as another or a rebuilt machine
    /// would, and publish to the remote.
    pub fn back_up_into(&self, repo: &Path, remote: &Remote) -> Result<Outcome> {
        back_up_with(
            &self.tools,
            &self.home.sources,
            repo,
            Some(remote),
            &Plugins::none(),
        )
    }

    /// Back up into the scene's repository by other tools than its own, as
    /// by a git standing in for one that fails or hangs, and publish to
    /// the remote.
    pub fn back_up_by(&self, tools: &Tools, remote: &Remote) -> Result<Outcome> {
        back_up_with(
            tools,
            &self.home.sources,
            &self.repo,
            Some(remote),
            &Plugins::none(),
        )
    }

    /// Give the quest's README a new title.
    pub fn change(&self, text: &str) {
        self.home
            .quest("QEST-1", files!["README.md" => format!("# {text}\n")]);
    }

    /// Whether the remote has the chain's branch yet.
    pub fn on_remote(&self) -> bool {
        self.git_in(&self.remote_dir, &["for-each-ref", "--format=%(refname)"])
            .lines()
            .any(|head| head == "refs/heads/age/test")
    }

    /// The files on the remote branch.
    pub fn remote_listing(&self) -> Vec<String> {
        self.git_in(
            &self.remote_dir,
            &["ls-tree", "-r", "--name-only", "age/test"],
        )
        .lines()
        .map(str::to_owned)
        .collect()
    }

    /// The bundles on the remote branch.
    pub fn published(&self) -> Vec<String> {
        if !self.on_remote() {
            return Vec::new();
        }
        self.remote_listing()
            .into_iter()
            .filter(|name| BUNDLE_NAME.is_match(name))
            .collect()
    }

    /// A file on the remote branch.
    pub fn remote_file(&self, path: &str) -> Vec<u8> {
        Repository::new(&self.remote_dir, &self.tools)
            .command(["show", &format!("age/test:{path}")])
            .output()
            .unwrap()
    }

    /// The remote chain's own key, opened with the machine's identity or
    /// the options given.
    pub fn chain_key(&self, opening: &[&str]) -> Vec<u8> {
        let age = self.tools.tool("age").arg("-d");
        let age = if opening.is_empty() {
            age.arg("-i").arg(&self.identity)
        } else {
            age.args(opening)
        };
        age.input(self.remote_file(CHAIN_KEY)).output().unwrap()
    }

    /// The remote branch's commits, newest first.
    pub fn chain_tips(&self) -> Vec<String> {
        self.git_in(&self.remote_dir, &["log", "--format=%H", "age/test"])
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// What git says of one bundle in an empty repository. A bundle that
    /// builds on the last says what it lacks.
    pub fn verified_alone(&self, number: &str) -> String {
        let sealed = write(
            &self.root().join(format!("{number}.bundle.age")),
            self.remote_file(&format!("bundles/{number}.bundle.age")),
        );
        let plain = self.root().join(format!("{number}.bundle"));
        self.tools
            .tool("age")
            .args(["-d", "-i", "-", "-o"])
            .arg(&plain)
            .arg(&sealed)
            .input(self.chain_key(&[]))
            .output()
            .unwrap();
        let empty = self.root().join(format!("empty-{number}.git"));
        self.tools
            .tool("git")
            .args(["init", "--quiet", "--bare"])
            .arg(&empty)
            .output()
            .unwrap();
        let verified = Repository::new(&empty, &self.tools)
            .command(["bundle", "verify"])
            .arg(&plain)
            .finish()
            .unwrap();
        String::from_utf8_lossy(&verified.stderr).into_owned()
    }

    /// The remote chain, opened with the machine's identity.
    pub fn opened(&self) -> Repository {
        self.open(&[&self.identity], "opened.git", &Plugins::none())
            .unwrap()
    }

    /// The remote chain, opened into a repository of this name with these
    /// identities and plugins.
    pub fn open(&self, identities: &[&Path], name: &str, plugins: &Plugins) -> Result<Repository> {
        let identities: Vec<PathBuf> = identities
            .iter()
            .map(|identity| identity.to_path_buf())
            .collect();
        open_chain(
            &self.tools,
            &self.remote.url,
            "age/test",
            &identities,
            &self.root().join(name),
            plugins,
        )
    }
}
