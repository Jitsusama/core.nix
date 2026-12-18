//! The tests of a run that names a folder this machine hasn't: an
//! agent's that its launcher runs as another account, as an agents' machine
//! runs one, is refused as naming a folder that isn't there, where it was
//! begun in the node's own home, which that account can't enter and
//! the run never asked for; any other still begins in that machine's
//! home, as a start begun under its asker's own home does. And of
//! the home such a run reads: the one of the account its launcher
//! runs it as, where it begins naming no folder and told no scratch,
//! and under which a folder it names from home is found. And of the
//! folder an agent's run or the person's would begin in that the
//! node's own account can't enter, or that is no folder: refused
//! before anything runs. And of a run a machine beside hands on,
//! which may name no folder: refused the scratch its launcher's
//! account can't enter in words that name no folder to ask with.
//! And of an agent's run taken strictly fenced that names no folder
//! and is told no scratch, so would begin at home, where its fence
//! lets no command write: refused before anything runs, in words
//! that name the call, unless it runs the agent's own program named
//! bare; one that names its folder begins in it.

use super::runs_beside::{QUEST, a_machine_sharing, handed_on, heard, refused};
use super::*;

mod as_its_node;
mod as_theirs;
mod named;
mod said_most;
mod waited;

/// A cell's run on skiff of `pwd -P`, asked of its own node and
/// naming `folder`.
fn a_cells_run_in(folder: &Path) -> Run {
    a_cells_run(Some(folder))
}

/// A cell's run on skiff of `pwd -P`, asked of its own node and
/// naming `folder`, or none.
fn a_cells_run(folder: Option<&Path>) -> Run {
    Run {
        folder: folder.map(Path::to_owned),
        by: Some(By::Agent(crate::declared::Kind::Fence)),
        ..run_of("skiff", "pwd -P")
    }
}

// Measured from the person's own machine on 10 December 2026: a run
// sent to a room naming a folder that room hadn't was refused as
// `can't begin this in /home/mycelium, since its launcher runs it as
// account 1001 (worker), which can't enter /home/mycelium`. The node
// had put its own home in the place of the folder named, so the words
// told an asker of a folder it never named and nothing of the one that
// was missing; where that account could enter the node's home, the run
// ran there and was answered as run.
#[tokio::test]
async fn an_agents_run_its_launcher_runs_as_another_account_is_refused_a_folder_it_lacks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    // Its own account, which no test can change, stands in for the
    // worker's.
    link.launches_as = Some(rustix::process::geteuid().as_raw());
    let gone = dir.path().join("gone");
    let why = refused(&link, a_cells_run_in(&gone)).await;
    assert_eq!(
        why,
        format!(
            "skiff has no folder {}, which the run names",
            gone.display()
        ),
        "refused as naming a folder that isn't there, and nothing run"
    );
    // One named from home is looked for under the node's own, and the
    // refusal says where.
    let within = Path::new("none-such/of-a-run");
    let why = refused(&link, a_cells_run_in(within)).await;
    let home = std::env::home_dir().expect("a home");
    assert_eq!(
        why,
        format!(
            "skiff has no folder {} under {}, which the run names",
            within.display(),
            home.display()
        ),
        "one named from home says the home it was looked for under"
    );
    // A folder that is there is run in as before.
    let there = dir.path().join("there");
    fs::create_dir(&there).expect("made");
    let (_, said) = (link.run(a_cells_run_in(&there)).await).expect("it is taken");
    let (out, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it runs to its end");
    assert!(
        String::from_utf8_lossy(&out).ends_with(&format!(
            "{}\n",
            there.canonicalize().expect("it resolves").display()
        )),
        "in the folder it named: {}",
        String::from_utf8_lossy(&out)
    );
}

// Left the fall until its caller names none: a run no launcher runs
// as another account begins under the home of the account that asked
// it, where a folder kept at the same place on each machine is found
// on either, so home may still stand in for one that is gone.
#[tokio::test]
async fn a_run_no_launcher_runs_as_another_account_still_begins_at_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    link.launches_as = None;
    let gone = dir.path().join("gone");
    let home = std::env::home_dir().filter(|home| home.is_dir());
    match (link.run(a_cells_run_in(&gone)).await, home) {
        (Ok((_, said)), Some(home)) => {
            let (out, ended) = heard(said).await;
            assert_eq!(ended, Ran::Exited(0), "it runs to its end");
            let home = home.canonicalize().expect("it resolves");
            assert!(
                String::from_utf8_lossy(&out).ends_with(&format!("{}\n", home.display())),
                "in this machine's home: {}",
                String::from_utf8_lossy(&out)
            );
        }
        // A build's home is no folder at all, so there the run is
        // refused the home it would begin in, which no run can.
        (Ok(_), None) => panic!("it was taken where its home is no folder"),
        (Err(why), None) => assert_eq!(
            why,
            no_folder_at(&std::env::home_dir().expect("a home")),
            "it is refused the home that is no folder"
        ),
        (Err(why), Some(_)) => panic!("it begins at home, which is a folder: {why}"),
    }
}

/// What skiff answers a run that would begin in `folder`, which is no
/// folder there.
fn no_folder_at(folder: &Path) -> String {
    format!(
        "skiff{}{}, which is no folder there; ask again naming a folder that is: --folder \
         /var/empty names one",
        enters::CANT_BEGIN_IN,
        folder.display()
    )
}

/// How the refusal of a start `machine` won't begin ends, where a
/// run's ends on a folder that works: `barred` stops an account the
/// start's folder must let in, the node's own `too` where it is that
/// one. Held here beside the run's, for the cases of a start.
pub(super) fn a_starts_mend(machine: &str, barred: &Path, too: &str) -> String {
    format!(
        "ask again naming a folder that account can enter{too}. Where the work lies in none, \
         or the start named none and {machine} chose this one, what mends it is {} opened to \
         that account on {machine}, which is for whoever keeps {machine} to bring about: {}",
        barred.display(),
        crate::acts::TELLS
    )
}

/// Whether `why` refuses a run that would begin in `folder`, since
/// the node's own account can't enter `barred` on its way there, and
/// ends on the call that works, whether it named a folder or none.
fn bars_its_node(why: &str, folder: &Path, barred: &Path) -> bool {
    why.starts_with(&format!(
        "skiff{}{}, since its node starts it as account ",
        enters::CANT_BEGIN_IN,
        folder.display()
    )) && why.contains(&format!(", which can't enter {}; ", barred.display()))
        && why.ends_with(
            "ask again naming a folder that account can enter too: --folder /var/empty names \
             one",
        )
}

/// Skiff as an agents' machine, whose launcher runs what an agent asks as
/// an account whose home is `theirs`, made here: its own account, which no
/// test can change, stands in for the worker's.
fn a_machine_launching_under(dir: &Path, theirs: &Path) -> Shared<Memory> {
    let mut link = a_machine_sharing(dir);
    link.launches_as = Some(rustix::process::geteuid().as_raw());
    fs::create_dir_all(theirs).expect("made");
    link.launches_home = Some(theirs.to_owned());
    link
}

/// An asker the node vouches for as an agent at the plain fence, as
/// it does a session's whose ask its worker socket took. One no
/// session claims, as a case's own is, is judged a strict agent, and
/// the cases that vouch so are of a run at the plain fence.
fn at_the_plain_fence() -> Arc<Vouched> {
    Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    })
}

/// Where a run of `pwd -P` that `link` takes says it stood.
async fn stood(link: &Shared<Memory>, asked: Run) -> PathBuf {
    let (_, said) = link.run(asked).await.expect("it is taken");
    let (out, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it runs to its end");
    PathBuf::from(String::from_utf8_lossy(&out).trim_end())
}

// An agent's run naming no folder, as the person's plain run sent
// to an agents' machine is there, was begun in the node's own home and
// refused, since the account its launcher runs it as can't enter that. The
// node reads that account's home already, and begins a start that
// names no folder there: a run that names none, and is told no
// scratch, begins there too. The run here is a cell's, asked of its
// own node: it is given its folder by the same reading as the
// person's sent from another machine, which no case here sends.
#[tokio::test]
async fn a_plain_agents_run_naming_no_folder_and_told_no_scratch_begins_in_its_launchers_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let mut link = a_machine_launching_under(dir.path(), &theirs);
    link.vouched = Some(at_the_plain_fence());
    assert_eq!(
        stood(&link, a_cells_run(None)).await,
        theirs.canonicalize().expect("it resolves"),
        "in the home of the account its launcher runs it as"
    );
}

// And a folder such a run names from home is found under that home,
// as a start's is: the node's own is closed to the account and holds
// none of its checkouts. One that isn't there is refused by the home
// it was looked for under.
#[tokio::test]
async fn an_agents_run_finds_the_folder_it_names_under_the_home_its_launcher_runs_it_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    let kept = theirs.join("kept/of-a-run");
    fs::create_dir_all(&kept).expect("made");
    assert_eq!(
        stood(&link, a_cells_run_in(Path::new("kept/of-a-run"))).await,
        kept.canonicalize().expect("it resolves"),
        "in the folder it named, under that account's home"
    );
    let within = Path::new("none-such/of-a-run");
    let why = refused(&link, a_cells_run_in(within)).await;
    assert_eq!(
        why,
        format!(
            "skiff has no folder {} under {}, which the run names",
            within.display(),
            theirs.display()
        ),
        "one that isn't there says the home it was looked for under"
    );
}

/// A cell's run on skiff of `command`, asked of its own node in the
/// strict fence, naming `folder` or none, and no quest.
fn a_strict_run(folder: Option<&Path>, command: &[&str]) -> Run {
    Run {
        command: command.iter().map(|&word| word.to_owned()).collect(),
        by: Some(By::Agent(crate::declared::Kind::Strict)),
        ..a_cells_run(folder)
    }
}

/// Skiff as [`a_machine_launching_under`] makes it, declaring the
/// shell as its realm's agent beside all it declared: a program
/// every machine holds and no machine's agent, so a case that runs
/// the agent's own program starts none whatever path it is run with.
fn a_machine_whose_agent_is_the_shell(dir: &Path, theirs: &Path) -> Shared<Memory> {
    let link = a_machine_launching_under(dir, theirs);
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["agents"][link.realm.as_str()] = json!("/bin/sh");
    fs::write(
        &link.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
    link
}

// A session's reader is asked as a run of the agent's own program,
// naming no folder and no quest. A worker machine's launcher takes a
// run of that program to the door a session begins by, which begins
// it in a home of its own, so it is begun whatever fence it is taken
// in, strict among them. The realm's agent here is the shell, so the
// program run is one the case chose: it begins in the home of the
// account its launcher runs it as and runs to its end.
#[tokio::test]
async fn a_strict_run_of_the_realms_agent_naming_no_folder_begins_in_its_launchers_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_whose_agent_is_the_shell(dir.path(), &theirs);
    let reads = a_strict_run(None, &["/bin/sh", "-c", "pwd -P"]);
    assert_eq!(
        stood(&link, reads).await,
        theirs.canonicalize().expect("it resolves"),
        "in the home of the account its launcher runs it as"
    );
}

// The agent's program is `pi` too, named bare, whatever the realm
// declares, as a session's reader names it: `pi --review` and what it
// reads. No case may start that program, so this one asks it where
// the home it would begin in is no folder: it is judged for that
// folder as any run begun is, and told of it, which a run refused for
// beginning at home never is.
#[tokio::test]
async fn a_strict_run_of_pi_named_bare_naming_no_folder_is_judged_for_the_home_it_begins_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_whose_agent_is_the_shell(dir.path(), &theirs);
    fs::remove_dir(&theirs).expect("gone");
    let reads = ["pi", "--review", "--repo", "/var/empty", "--commit", "0"];
    let why = refused(&link, a_strict_run(None, &reads)).await;
    assert_eq!(
        why,
        no_folder_at(&theirs),
        "it is told the home that is no folder"
    );
}

// And a strict run of any other command that names its folder begins
// in it, as the fence lets it: what a run refused for naming none is
// told to ask, asked.
#[tokio::test]
async fn a_strict_run_that_names_its_folder_begins_in_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    let work = dir.path().join("work");
    fs::create_dir(&work).expect("made");
    let asked = a_strict_run(Some(&work), &["/bin/sh", "-c", "pwd -P"]);
    assert_eq!(
        stood(&link, asked).await,
        work.canonicalize().expect("it resolves"),
        "in the folder it named"
    );
}

/// What skiff answers an agent's run it takes strictly fenced that
/// names no folder and is told no scratch.
const AT_HOME: &str = "skiff would begin this run at home, which its strict fence won't let it \
     write, so the run must name the folder of the work it's for: \
     `mycelium run --folder DIR -- COMMAND`";

// A strictly fenced run that names no folder and is told no scratch
// began at home, where the strict fence starts no command: it ended
// 126 in its launcher's words, which name no call that works. It is
// refused before anything runs, in words that name the call, whether
// its launcher runs it as another account or as the node's own, and
// the log keeps the refusal as it keeps a run refused its folder.
#[tokio::test]
async fn a_strict_run_naming_no_folder_and_told_no_scratch_is_refused_before_it_runs() {
    for another in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let theirs = dir.path().join("theirs");
        let mut link = a_machine_launching_under(dir.path(), &theirs);
        if !another {
            link.launches_as = None;
            link.launches_home = None;
        }
        let ran = dir.path().join("ran");
        let marks = format!("touch {}", ran.display());
        let kept = || crate::lines::said_holding(&format!("a run is refused: {AT_HOME}"));
        let before = kept().len();
        let why = refused(&link, a_strict_run(None, &["/bin/sh", "-c", &marks])).await;
        assert_eq!(
            why, AT_HOME,
            "launched as another account, {another}: it is told the call that names a folder"
        );
        assert!(
            !ran.exists(),
            "launched as another account, {another}: nothing ran"
        );
        assert!(
            kept().len() > before,
            "launched as another account, {another}: the log keeps the refusal"
        );
    }
}

// Only the agent's program named bare is passed over, as a worker
// machine's launcher reads it. One named by a path, behind `env` or
// inside a shell's script goes into the fence as any command does,
// so it begins at home no more than another. No case may start that
// program, and each command here would where a machine holds it,
// so the home each would begin in is no folder: a run that isn't
// refused for beginning at home is refused for that folder, and
// starts nothing.
#[tokio::test]
async fn a_strict_run_that_only_reads_as_the_agents_program_is_refused_as_any_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let link = a_machine_launching_under(dir.path(), &theirs);
    fs::remove_dir(&theirs).expect("gone");
    for command in [
        &["/usr/bin/pi", "--review"][..],
        &["env", "PI_SANDBOX=strict", "pi"],
        &["/bin/sh", "-c", "pi --review"],
    ] {
        let why = refused(&link, a_strict_run(None, command)).await;
        assert_eq!(
            why, AT_HOME,
            "{command:?}: it is told the call that names a folder"
        );
    }
}

/// An account no machine's records hold, so what a launcher running
/// as it can enter is never judged, as on a machine whose launcher's
/// account enters a folder the node's own can't.
const UNRECORDED: u32 = u32::MAX - 7;

// The node starts a run's process itself, as its own account,
// standing in the folder the run begins in. Only the account its
// launcher runs the run as was judged for that folder, so where the
// node's own couldn't enter it the run was answered as taken and
// then failed `it didn't start: Permission denied (os error 13)`,
// which tells its asker nothing to do. It is refused first, naming
// the folder it would begin in and the one that stops the node's
// account on its way there, as a start is: an agent's naming none,
// an agent's held to the folder it names, and the person's alike.
#[tokio::test]
async fn a_run_in_a_folder_the_nodes_own_account_cant_enter_is_refused_first() {
    use std::os::unix::fs::PermissionsExt;
    // An account that enters every folder is stopped by none.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let within = theirs.join("within");
    let mut link = a_machine_launching_under(dir.path(), &within);
    link.launches_as = Some(UNRECORDED);
    fs::set_permissions(&theirs, fs::Permissions::from_mode(0o600)).expect("closed");
    link.vouched = Some(at_the_plain_fence());
    let why = refused(&link, a_cells_run(None)).await;
    assert!(
        bars_its_node(&why, &within, &theirs),
        "naming the folder, the account and what stops it: {why}"
    );
    link.vouched = None;
    let why = refused(&link, a_cells_run_in(&theirs)).await;
    assert!(
        bars_its_node(&why, &theirs, &theirs),
        "an agent's that names the closed folder: {why}"
    );
    let persons = Run {
        folder: Some(theirs.clone()),
        by: Some(By::Person),
        ..run_of("skiff", "pwd -P")
    };
    let why = refused(&link, persons).await;
    assert!(
        bars_its_node(&why, &theirs, &theirs),
        "the person's that names the closed folder: {why}"
    );
    // Opened again, so the folder made here can be cleared away.
    fs::set_permissions(&theirs, fs::Permissions::from_mode(0o700)).expect("opened");
    // One it names that the node's account enters runs as ever.
    assert_eq!(
        stood(&link, a_cells_run_in(dir.path())).await,
        dir.path().canonicalize().expect("it resolves"),
        "in the folder it named"
    );
}

// And where the home the machine's records give that account is no
// folder here, the run was answered as taken and then failed `it
// didn't start: No such file or directory (os error 2)`. It is
// refused first, naming the folder that isn't one.
#[tokio::test]
async fn a_run_that_would_begin_in_no_folder_is_refused_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let theirs = dir.path().join("theirs");
    let mut link = a_machine_launching_under(dir.path(), &theirs);
    link.vouched = Some(at_the_plain_fence());
    fs::remove_dir(&theirs).expect("gone");
    let why = refused(&link, a_cells_run(None)).await;
    assert_eq!(why, no_folder_at(&theirs), "naming the folder that is none");
    // A file standing there is no folder either.
    fs::write(&theirs, "").expect("a file");
    let why = refused(&link, a_cells_run(None)).await;
    assert_eq!(why, no_folder_at(&theirs), "naming the file that is none");
    // One it names that is there runs as ever.
    assert_eq!(
        stood(&link, a_cells_run_in(dir.path())).await,
        dir.path().canonicalize().expect("it resolves"),
        "in the folder it named"
    );
}

/// An account this machine's records hold that is neither this
/// process's nor the system's, as the refusal names it: it enters no
/// folder this account made for itself alone, as a worker's doesn't.
fn another_account() -> (u32, String) {
    let own = rustix::process::geteuid().as_raw();
    let accounts = fs::read_to_string("/etc/passwd").expect("the machine's accounts");
    let another = accounts.lines().find_map(|line| {
        let mut fields = line.split(':');
        let name = fields.next()?;
        let uid = fields.nth(1)?.parse::<u32>().ok()?;
        (uid != own && uid != 0).then(|| (uid, format!("{uid} ({name})")))
    });
    another.expect("an account recorded here beside this one and the system's")
}

// A run a machine beside hands on names no folder: one that names
// any is refused whole. Where the account its launcher runs it as
// couldn't enter the scratch this machine chose for it, it was told
// to `ask again naming a folder that account can enter: --folder
// /tmp`, a call that is refused. It is told what mends it, on which
// machine, and what a session that meets it does.
#[tokio::test]
async fn a_run_handed_on_that_its_launchers_account_cant_enter_is_told_no_call_that_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    let (uid, account) = another_account();
    link.launches_as = Some(uid);
    let why = refused(&link, handed_on("wren", "pwd -P")).await;
    let scratch = dir.path().join("scratch").join(QUEST).join("tmp");
    let opens = format!(
        "skiff{}{}, since its launcher runs it as account {account}, which can't enter ",
        enters::CANT_BEGIN_IN,
        scratch.display()
    );
    let barred = (why.strip_prefix(&opens))
        .and_then(|rest| rest.split_once("; "))
        .map(|(barred, _)| PathBuf::from(barred));
    let Some(barred) = barred else {
        panic!("it names the scratch, the account and what stops it: {why}");
    };
    let real = scratch.canonicalize().expect("its scratch was made");
    assert!(
        real.starts_with(&barred),
        "what stops the account is on the way to the scratch: {why}"
    );
    assert_eq!(
        why,
        format!(
            "{opens}{}; a run handed on from a machine beside names no folder, so asking again \
             mends nothing: what does is {} opened to that account on skiff, which is for \
             whoever keeps skiff to bring about: {}",
            barred.display(),
            barred.display(),
            crate::acts::TELLS
        ),
        "it ends on what mends it and whose that is, and names no call that is refused"
    );
    // An agent's own run there may name its folder, so one that
    // account can't enter is refused on the call that works. The case
    // closes the folder itself, and names it with a line break and
    // quotes: the refusal says it as it was asked, and the log keeps
    // the refusal in those words on one line, its break alone escaped.
    let closed = dir.path().canonicalize().expect("the folder's own path");
    let closed = closed.join("closed \"so\"\nhere");
    fs::create_dir(&closed).expect("made");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).expect("closed");
    let why = refused(&link, a_cells_run_in(&closed)).await;
    let opens = format!(
        "skiff{}{}, since its launcher runs it as account {account}, which can't enter ",
        enters::CANT_BEGIN_IN,
        closed.display()
    );
    assert!(
        why.starts_with(&opens)
            && why.ends_with(
                "; ask again naming a folder that account can enter: --folder /var/empty names \
                 one"
            ),
        "a run that may name its folder is told one that works: {why}"
    );
    let logged = crate::lines::said_holding("a run is refused");
    assert!(
        logged.contains(&format!("a run is refused: {}", why.replace('\n', "\\n"))),
        "and the log keeps it as its asker heard it, on one line: {logged:?}"
    );
}

// What a refusal says back may hold a line break, a quote or a
// backslash, as a folder's name may. The node's log keeps a refusal
// as one line, in the words its asker heard: a break in it is
// escaped, so it splits no line, and its quotes and backslashes are
// as asked. So a break and a backslash before an n that was asked
// read alike there. The refusal here is made by hand. That what
// builds one escapes nothing is held where a builder's case names
// such a folder: the opening's, beside its own, and the launcher's
// account's, above.
#[test]
fn a_refusal_naming_a_folder_with_a_line_break_is_one_line_of_the_log() {
    let why = "skiff has no folder /srv/two\nlines \"so\" \\n, which the run names";
    let kept = || crate::lines::said_holding("a run is refused");
    let before = kept().len();
    crate::node::refused(why);
    let logged = kept().split_off(before);
    let whole = r#"skiff has no folder /srv/two\nlines "so" \n, which the run names"#;
    assert_eq!(
        logged,
        [format!("a run is refused: {whole}")],
        "the log keeps it once, as one line, its break escaped and the rest as asked"
    );
}
