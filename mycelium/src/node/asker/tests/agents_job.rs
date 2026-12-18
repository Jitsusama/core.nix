//! Whose job an asker runs in on a Mac, whose kernel keeps no
//! control groups: what a hosted or held session left behind is
//! still an agent's, though launchd is its parent now and no pi
//! stands above it, and a shell that outlived its terminal program
//! is refused in words that say so. The Mac is a stand-in: a `ps`
//! that lists each process and, in the folder `kernel` beside its
//! tools, a file for each that says what a Mac's kernel tells of it.

use super::*;

/// The pid version the stand-in kernel tells of launchd.
const LAUNCHDS: u32 = 7;

/// The job the stand-in kernel tells this node's own process runs in.
const NODES_JOB: u64 = 13_829;

/// A process of the stand-in Mac: its number, its parent's, the
/// program it runs, whether launchd itself started it and the job it
/// runs in.
type Process<'mac> = (i32, i32, &'mac str, bool, u64);

/// This node's own process number, which the stand-in lists as a
/// node launchd started.
fn node() -> i32 {
    i32::try_from(std::process::id()).expect("a process's number is an int")
}

/// A stand-in Mac where this node runs as launchd started it, in
/// [`NODES_JOB`], beside `others`: its `ps` lists each, and its
/// kernel tells of launchd and of each but those of `untold`.
fn mac_but(others: &[Process<'_>], untold: &[i32]) -> (tempfile::TempDir, Processes) {
    let root = tempfile::tempdir().expect("a stand-in for a Mac's root");
    let kernel = root.path().join("kernel");
    fs::create_dir_all(root.path().join("bin")).expect("its tools' folder is made");
    fs::create_dir_all(&kernel).expect("its kernel's folder is made");
    fs::write(
        kernel.join("1"),
        format!("unique 1\nversion {LAUNCHDS}\nfirst 0\njob 1\n"),
    )
    .expect("launchd is told of");
    let own: Process<'_> = (node(), 1, "/nix/store/built/bin/mycelium", true, NODES_JOB);
    let all = || [own].into_iter().chain(others.iter().copied());
    let listed = all()
        .map(|(pid, parent, program, ..)| format!("echo '{pid} {parent} {program}'"))
        .collect::<Vec<_>>()
        .join("\n");
    for (pid, _, _, launchds_own, job) in all().filter(|(pid, ..)| !untold.contains(pid)) {
        let first = if launchds_own { LAUNCHDS } else { LAUNCHDS + 1 };
        let told = format!("unique {pid}00\nversion {pid}\nfirst {first}\njob {job}\n");
        fs::write(kernel.join(pid.to_string()), told).expect("the process is told of");
    }
    let ps = format!("#!/bin/sh\necho '    1     0 /sbin/launchd'\n{listed}\n");
    crate::stand_in::program(&root.path().join("bin/ps"), &ps);
    let processes = Processes::Listed(root.path().into());
    (root, processes)
}

/// [`mac_but`], its kernel telling of every process.
fn mac(others: &[Process<'_>]) -> (tempfile::TempDir, Processes) {
    mac_but(others, &[])
}

/// What speaks as the person.
fn as_the_person() -> Value {
    json!({"act": "pause", "from": "person"})
}

/// What an ask as the person is refused with from the agent's job
/// `job`.
fn an_agents(job: &str) -> String {
    format!(
        "this asks from {job}, an agent's, and an agent can't speak as the person: only the \
         person's own login says what they say"
    )
}

/// How a refusal begins of a shell in a job its first process left.
const OUTLIVED: &str = "this asks from a shell that outlived the program that started it, so \
                        it isn't read as the person's";

/// How such a refusal ends.
const A_NEW_WINDOW: &str = "a new terminal window is read as the person's own";

// A pi host is launchd's own start, in a job of its own. A command of
// a session it hosts that puts a process in the background and ends
// leaves that process to launchd, with no pi host above it, in the
// host's job still: so it is an agent's, whatever else launchd put in
// that job since, and under either name a pi host's program goes by.
#[test]
fn what_a_hosted_session_left_behind_on_a_mac_is_still_an_agents() {
    for host in [
        "/nix/store/built/bin/pi-host",
        "/nix/store/kept/pi-host/node",
    ] {
        let (_root, mac) = mac(&[
            (40, 1, host, true, 631),
            (41, 1, "/usr/libexec/a-helper", true, 631),
            (70, 1, "/bin/sh", false, 631),
        ]);
        assert_eq!(
            may_say(Some(70), &mac, &as_the_person()),
            Err(an_agents("the job of a pi host, process 40")),
            "wanted what {host} left behind refused the person's voice"
        );
        assert_eq!(
            judge(Some(70), &mac, &[]),
            By::Agent(Kind::Strict),
            "wanted a command it asks to run judged an agent's"
        );
        assert_eq!(
            persons_own(Some(70), &mac, "carry a hypha"),
            Err(
                "this asks from the job of a pi host, process 40, an agent's, so it can't \
                 carry a hypha: only the person's own login does"
                    .to_owned()
            ),
            "wanted it refused what only the person's own login does"
        );
        assert_eq!(
            unclaimed_because(Some(70), &mac),
            "an agent's unit, or pi or a pi host above it, runs it",
            "wanted the step that judged it named"
        );
    }
}

// A store that links equal files gives a pi host's program a second
// name, a hash, and a Mac's kernel names a program by whichever of
// its file's names it last found it by. The host is told by the name
// the listing gives it, as a forebear is, so its job is an agent's
// whichever name the kernel says.
#[test]
fn a_pi_host_the_kernel_names_by_a_links_hash_still_begins_an_agents_job() {
    let (root, mac) = mac(&[
        (40, 1, "/nix/store/built/bin/pi-host", true, 631),
        (70, 1, "/bin/sh", false, 631),
    ]);
    let told = format!(
        "unique 4000\nversion 40\nfirst {LAUNCHDS}\njob 631\nprogram /nix/store/.links/1w2cdg58\n"
    );
    fs::write(root.path().join("kernel/40"), told).expect("the host is told of by a hash");
    assert_eq!(
        may_say(Some(70), &mac, &as_the_person()),
        Err(an_agents("the job of a pi host, process 40")),
        "wanted the host told by the name its listing gives it"
    );
}

// The node starts each session it holds as its own child, so they
// run in the node's job. What such a session leaves behind is in
// that job still, with no forebear left that reaches the node.
#[test]
fn what_a_held_session_left_behind_on_a_mac_is_still_an_agents() {
    let (_root, mac) = mac(&[(71, 1, "/bin/sh", false, NODES_JOB)]);
    assert_eq!(
        may_say(Some(71), &mac, &as_the_person()),
        Err(an_agents(
            "this node's own job, with the node among none of its forebears"
        )),
        "wanted what a held session left behind refused the person's voice"
    );
    assert_eq!(
        judge(Some(71), &mac, &[]),
        By::Agent(Kind::Strict),
        "wanted a command it asks to run judged an agent's"
    );
}

// A machine may run a node for each realm it joins, each launchd's
// own start in a job of its own, holding its own sessions. What
// asks this node from another node's job is one of those, on that
// node's line or off it.
#[test]
fn what_runs_in_another_nodes_job_on_a_mac_is_an_agents() {
    let (_root, mac) = mac(&[
        (45, 1, "/nix/store/built/bin/mycelium", true, 900),
        (72, 45, "/bin/sh", false, 900),
        (73, 1, "/bin/sh", false, 900),
    ]);
    for asker in [72, 73] {
        assert_eq!(
            may_say(Some(asker), &mac, &as_the_person()),
            Err(an_agents("the job of another node, process 45")),
            "wanted process {asker} in another node's job refused the person's voice"
        );
    }
}

// The person's shell under a server that outlives its terminal
// program is left, once that program quits, in a job whose first
// process is gone: nothing then tells it from what a session left
// behind, so it is refused, in plain words that say what happened
// and what is read as the person's, and name no command to type.
#[test]
fn a_shell_that_outlived_its_terminal_program_is_refused_saying_so() {
    let (_root, mac) = mac(&[
        (79, 1, "/Applications/Terminal.app/mux-server", false, 2000),
        (80, 79, "/bin/zsh", false, 2000),
    ]);
    assert_eq!(
        may_say(Some(80), &mac, &as_the_person()),
        Err(format!(
            "{OUTLIVED} and can't speak as the person: {A_NEW_WINDOW}"
        )),
        "wanted the cause and what is read as the person's said"
    );
    let longest = "stops, resumes and lists agents' starts asked of it by name";
    for does in ["carry a hypha", longest] {
        let refused = persons_own(Some(80), &mac, does).expect_err("a refusal");
        assert_eq!(
            refused,
            format!("{OUTLIVED} and can't {does}: {A_NEW_WINDOW}"),
            "wanted the cause and what is read as the person's said"
        );
        assert!(
            refused.len() < 240,
            "wanted the refusal under 240 bytes, and it is {}",
            refused.len()
        );
    }
    assert_eq!(
        judge(Some(80), &mac, &[]),
        By::Agent(Kind::Strict),
        "wanted a command it asks to run judged an agent's, strictly fenced"
    );
    assert_eq!(
        unclaimed_because(Some(80), &mac),
        "it outlived the program that started its job, as a shell does whose terminal \
         program quit: a new terminal window is read as the person's own",
        "wanted the step that judged it said in the same plain words"
    );
}

// What refuses such a shell is said only where it asked, so the
// node's log says each asker once, with the program it runs: that
// line is how the person's own asks refused so are counted.
#[test]
fn an_asker_that_outlived_its_job_is_said_once_with_the_program_it_runs() {
    let (_root, mac) = mac(&[(80, 1, "/bin/zsh", false, 2000)]);
    for _ in 0..3 {
        let _ = may_say(Some(80), &mac, &as_the_person());
    }
    assert_eq!(
        crate::lines::said_holding("outlived"),
        [
            "an ask isn't read as the person's: process 80, running zsh, outlived the \
             program that started its job, as a shell does whose terminal program quit; a new \
             terminal window is read as the person's own"
        ],
        "wanted one line of the asker, naming its program"
    );
}

// A process may end between the listing and the kernel's word of
// it. One the kernel tells no job of, where it tells this node's,
// can't be told the person's: nothing is seen of it.
#[test]
fn an_asker_the_kernel_tells_no_job_of_is_not_seen_as_the_persons() {
    let (_root, mac) = mac_but(&[(81, 1, "/bin/zsh", false, 2000)], &[81]);
    assert_eq!(
        may_say(Some(81), &mac, &as_the_person()),
        Ok(false),
        "wanted its say taken unseen, so it crosses no link as the person's"
    );
    assert_eq!(
        judge(Some(81), &mac, &[]),
        By::Agent(Kind::Strict),
        "wanted a command it asks to run judged an agent's, strictly fenced"
    );
}

// What this node starts and still stands above runs in its job on a
// line of forebears that reaches it, and is read by those forebears
// as it was: an agent's below a pi, and the person's where none
// stands between, as the holder of a run the person laid is.
#[test]
fn a_process_on_a_line_below_this_node_on_a_mac_is_read_by_its_forebears() {
    let (_root, mac) = mac(&[
        (
            60,
            node(),
            "/nix/store/built/bin/mycelium",
            false,
            NODES_JOB,
        ),
        (61, 60, "/bin/zsh", false, NODES_JOB),
        (62, 60, "/nix/store/built/bin/pi", false, NODES_JOB),
        (63, 62, "/bin/sh", false, NODES_JOB),
    ]);
    assert_eq!(
        may_say(Some(61), &mac, &as_the_person()),
        Ok(true),
        "wanted a shell below a holder this node stands above seen as the person's"
    );
    assert_eq!(
        may_say(Some(63), &mac, &as_the_person()),
        Err(an_agents("pi's process 62")),
        "wanted a command below a held pi refused as that pi's"
    );
}

// A terminal program launchd started that still runs began a job
// that is the person's: a shell in it speaks as them. So does what
// a pi they ran there left behind, which stays in the terminal's
// job as on Linux it stays in the terminal's unit.
#[test]
fn a_shell_in_a_terminal_that_still_runs_on_a_mac_is_the_persons() {
    let (_root, mac) = mac(&[
        (90, 1, "/Applications/Terminal.app/terminal", true, 3000),
        (91, 90, "/bin/zsh", false, 3000),
        (92, 1, "/bin/sh", false, 3000),
    ]);
    for asker in [91, 92] {
        assert_eq!(
            may_say(Some(asker), &mac, &as_the_person()),
            Ok(true),
            "wanted process {asker} in a running terminal's job seen as the person's"
        );
        assert_eq!(
            judge(Some(asker), &mac, &[]),
            By::Person,
            "wanted a command process {asker} asks to run judged the person's"
        );
    }
}

// A kernel that tells no job of the node's own process, as a Mac's
// might once an update moves what it writes, would have every asker
// told as outliving its job. So the node judges by forebears alone
// there, as it did before it read a job.
#[test]
fn a_mac_whose_kernel_tells_no_job_of_its_node_judges_by_forebears_alone() {
    let (_root, mac) = mac_but(
        &[
            (40, 1, "/nix/store/built/bin/pi-host", true, 631),
            (70, 1, "/bin/sh", false, 631),
            (74, 40, "/bin/sh", false, 631),
        ],
        &[node()],
    );
    assert_eq!(
        may_say(Some(70), &mac, &as_the_person()),
        Ok(true),
        "wanted what its forebears tell as the person's taken so"
    );
    assert_eq!(
        may_say(Some(74), &mac, &as_the_person()),
        Err(an_agents("pi's host 40")),
        "wanted a command below a pi host refused as before"
    );
}

// On a Mac itself the kernel is asked, of this very process: it
// tells the job it runs in, the same job of the process that
// started it and of one it starts, since a job is kept through each
// start but launchd's own. So what that job is read from is held
// at every build there. Elsewhere no kernel tells it and the case
// asks nothing, which it says past what a run holds back of a case
// that passes.
#[test]
fn on_a_mac_itself_a_process_is_told_in_the_job_of_the_one_that_started_it() {
    #[cfg(not(target_os = "macos"))]
    {
        use std::io::Write as _;
        let case = "on_a_mac_itself_a_process_is_told_in_the_job_of_the_one_that_started_it";
        let why = "it asks a Mac's own kernel, and this is no Mac";
        let said = format!("{case} judged nothing: {why}\n");
        std::io::stderr()
            .write_all(said.as_bytes())
            .expect("said aloud");
    }
    #[cfg(target_os = "macos")]
    {
        let root = Path::new("/");
        let mine = unit::job::job(root, node());
        assert!(
            mine.is_some(),
            "wanted the job the kernel tells this process runs in"
        );
        let starter = i32::try_from(std::os::unix::process::parent_id()).expect("its number");
        assert_eq!(
            unit::job::job(root, starter),
            mine,
            "wanted the process that started this one told in the same job"
        );
        let mut child = Command::new("/bin/sleep")
            .arg("60")
            .spawn()
            .expect("a process this one starts");
        let its = i32::try_from(child.id()).expect("its number");
        let childs = unit::job::job(root, its);
        child.kill().expect("it is ended");
        child.wait().expect("it is waited for");
        assert_eq!(
            childs, mine,
            "wanted a process this one started told in its job"
        );
    }
}
