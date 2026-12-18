//! A surface proved on a Mac, whose kernel keeps no control groups:
//! of the one process launchd itself started, under the label the
//! machine declares, running the program it declares, and of no
//! other. What a Mac's kernel tells of a process is a stand-in, a
//! file by the process's number in the folder `kernel` under the
//! root its tools are found under, and what its launchd says of a
//! label is a stand-in too, a `launchctl` under that root.

use super::*;

/// The label skiff declares its surfaces are proved under.
const LABEL: &str = "org.example.agents";

/// The pid version the stand-in kernel tells of launchd.
const LAUNCHDS: u32 = 7;

/// The number the stand-in kernel gave the asker alone.
const ASKERS: u64 = 6100;

/// What an ask is refused with where its process isn't known to be
/// the one that connected.
const TAKEN: &str = "the process that asked can't be told from one that took its number since";

/// Has skiff read its processes as a Mac does, from a root under
/// `dir` whose stand-in kernel tells of launchd and tells `of_asker`
/// of [`ASKER`], a line a fact, and has it declare [`LABEL`] and the
/// link `skiff_proving` laid as what proves its surfaces. Its
/// launchd says it runs [`ASKER`] as that label. The node read of
/// the asker, as it took its connection up, what the kernel tells
/// of it now.
fn on_a_mac(dir: &Path, skiff: &mut Shared<Memory>, of_asker: Option<&str>) {
    let root = dir.join("mac");
    let kernel = root.join("kernel");
    fs::create_dir_all(&kernel).expect("the stand-in kernel's folder is made");
    fs::write(
        kernel.join("1"),
        format!("unique 1\nversion {LAUNCHDS}\nfirst 0\n"),
    )
    .expect("launchd is told of");
    if let Some(told) = of_asker {
        fs::write(kernel.join(ASKER.to_string()), told).expect("the asker is told of");
    }
    let link = dir.join("agents-in-the-profile");
    declaring(dir, Some(json!({"unit": LABEL, "program": link})));
    launchd_says(dir, &a_job_run_as(&format!("\tpid = {ASKER}")));
    skiff.processes = Arc::new(Processes::Listed(root));
    skiff.client_started = start_taken(ASKER, &skiff.processes, "client");
}

/// Has the launchd of the Mac under `dir` say `said` of
/// [`LABEL`] in the login of the account these cases run as, as a
/// `launchctl` asked to print that job does, and end as it does of
/// a label it knows none of whatever else it is asked.
fn launchd_says(dir: &Path, said: &str) {
    let bin = dir.join("mac/bin");
    fs::create_dir_all(&bin).expect("the folder of the stand-in's tools is made");
    let login = rustix::process::getuid().as_raw();
    let lines: Vec<String> = (said.lines())
        .map(|line| format!("echo '{line}'\n"))
        .collect();
    crate::stand_in::program(
        &bin.join("launchctl"),
        &format!(
            "#!/bin/sh\n[ \"$*\" = 'print gui/{login}/{LABEL}' ] || exit 113\n{}",
            lines.concat()
        ),
    );
}

/// What `launchctl` prints of a job it runs now, `runs` standing
/// where it names the process launchd runs as it ([`a_job`]).
fn a_job_run_as(runs: &str) -> String {
    a_job("running", runs)
}

/// What `launchctl` prints of a job in the state `state`, `runs`
/// standing where it names the process launchd runs as it: what the
/// program was given and what its environment holds, a tab deeper,
/// hold the same words of other numbers and another state.
fn a_job(state: &str, runs: &str) -> String {
    format!(
        "gui/501/{LABEL} = {{\n\tactive count = 1\n\tstate = {state}\n\n\tprogram = /bin/agents\n\
         \targuments = {{\n\t\t/bin/agents\n\t\tpid = 1\n\t}}\n\n\tinherited environment = {{\n\
         \t\tSSH_AUTH_SOCK => /private/tmp/listeners\n\t}}\n\n\tenvironment = {{\n\
         \t\tpid => 1\n\t\tstate => spawned\n\t\tXPC_SERVICE_NAME => {LABEL}\n\t}}\n\n\
         \tdomain = gui/501 [100015]\n\
         \truns = 1\n{runs}\n\timmediate reason = speculative\n\tforks = 0\n}}\n"
    )
}

/// What the stand-in kernel tells of an asker whose first parent
/// bore the pid version `first`, which runs `program` under `dir`
/// and whose own memory holds `label` as what launchd started it
/// under.
fn told(dir: &Path, first: u32, program: &str, label: &str) -> String {
    let program = dir.join(program);
    format!(
        "unique {ASKERS}\nversion 61\nfirst {first}\nprogram {}\nlabel {label}\n",
        program.display()
    )
}

// The launcher asks through one program, which launchd starts under
// one label. Where the kernel says launchd itself started the asker,
// it runs the program the declared link leads to and holds the
// declared label, its word of the surface is taken, the log naming
// the label as the unit.
#[tokio::test]
async fn a_surface_said_by_launchds_own_job_running_the_declared_program_is_said_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout is asked by the surface launcher: its asker runs in the unit {LABEL} as \
             the program this machine declares as proving its surfaces"
        )],
        "wanted the one line of a surface proved, naming it and the label"
    );
}

// A Mac's kernel tells no start of a process, so as the node takes
// a connection up it reads the number the kernel gave that process
// alone, which no other bears while the machine runs.
#[test]
fn a_connection_taken_up_keeps_the_number_the_kernel_gave_its_process_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    assert_eq!(
        skiff.client_started,
        Some(ASKERS),
        "wanted the kernel's own number for the asker kept of its connection"
    );
    assert_eq!(
        start_taken(ASKER + 1, &skiff.processes, "client"),
        None,
        "wanted nothing kept of a process the kernel tells nothing of"
    );
}

// A process's number is taken again once it ends. Launchd may start
// the declared job anew under the number a dead asker bore, so the
// kernel's own number for the process, read as the connection was
// taken up, is read again once all else is proved, and one that
// differs is no word of the process that connected.
#[tokio::test]
async fn a_surface_said_at_a_connection_whose_number_another_process_took_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    skiff.client_started = Some(ASKERS - 1);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        TAKEN,
        "wanted the word of a process that took the asker's number dropped"
    );
}

// A process that had ended as the node took its connection up left
// no number to keep, so whatever bears its pid once it is judged
// can't be told to be the one that connected, though the kernel
// tells all else of it.
#[tokio::test]
async fn a_surface_said_at_a_connection_the_kernel_told_no_number_of_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    skiff.client_started = None;
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        TAKEN,
        "wanted the word of a process no number was kept of dropped"
    );
}

// A process whose starter ended is given to launchd, and reads by
// its forebears as launchd's own. The kernel keeps the pid version
// of its first parent through that, so what a session left behind
// is told from what launchd started, though it runs the declared
// program and holds the declared label.
#[tokio::test]
async fn a_surface_said_by_a_process_another_left_behind_is_dropped_as_not_launchds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS + 1, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker holds launchd's label {LABEL}, which this machine declares as proving \
             its surfaces, but launchd didn't start it itself"
        ),
        "wanted what another process started dropped as not launchd's own"
    );
}

// Launchd starts many programs. One it started that is not the
// declared program is dropped, the log naming the program found and
// where the declared link leads, as where a unit is named.
#[tokio::test]
async fn a_surface_said_by_another_program_launchd_started_is_dropped_naming_the_program_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "another-program", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            dir.join("another-program").display(),
            dir.join("agents-in-the-store").display(),
            dir.join("agents-in-the-profile").display()
        ),
        "wanted the program found named beside where the declared link leads"
    );
}

/// Lays `name` under `dir` as a second name of the file `of` there,
/// as a store does of files alike, and as whoever may write a
/// folder can of any file it may read.
fn named_again(dir: &Path, name: &str, of: &str) {
    let name = dir.join(name);
    let folder = name.parent().expect("a name lies in a folder");
    fs::create_dir_all(folder).expect("the second name's folder is made");
    fs::hard_link(dir.join(of), name).expect("the second name is laid");
}

// A store keeps files alike as one file, under a second name in its
// folder of links, and a Mac's kernel names a file by whichever name
// it last found it by. An asker the kernel names by the store's link
// to the declared program runs that program, and is proved.
#[tokio::test]
async fn a_surface_said_by_the_declared_program_named_by_its_stores_link_is_said_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    named_again(&dir, ".links/0f3a", "agents-in-the-store");
    let asker = told(&dir, LAUNCHDS, ".links/0f3a", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout is asked by the surface launcher: its asker runs in the unit {LABEL} as \
             the program this machine declares as proving its surfaces"
        )],
        "wanted the declared program proved by the store's other name of it"
    );
}

// Whoever may write a folder can lay there a second name of any
// file it may read, the declared program too, and lay it where its
// own program was once that began. So a second name is taken only
// in the store's folder of links: one laid elsewhere is another
// program, though it is the same file.
#[tokio::test]
async fn a_surface_said_by_a_second_name_of_the_declared_program_laid_elsewhere_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    named_again(&dir, "elsewhere/agents", "agents-in-the-store");
    let asker = told(&dir, LAUNCHDS, "elsewhere/agents", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            dir.join("elsewhere/agents").display(),
            dir.join("agents-in-the-store").display(),
            dir.join("agents-in-the-profile").display()
        ),
        "wanted a second name laid outside the store's links told as another program"
    );
}

// The store's folder of links holds a name for each file the store
// keeps, so a name there proves nothing by lying there: it must be
// the declared program's own file.
#[tokio::test]
async fn a_surface_said_by_another_file_among_the_stores_links_is_dropped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    fs::create_dir_all(dir.join(".links")).expect("the store's folder of links is made");
    fs::copy(dir.join("agents-in-the-store"), dir.join(".links/0f3a"))
        .expect("a file alike is laid as a file of its own");
    let asker = told(&dir, LAUNCHDS, ".links/0f3a", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            dir.join(".links/0f3a").display(),
            dir.join("agents-in-the-store").display(),
            dir.join("agents-in-the-profile").display()
        ),
        "wanted another file among the store's links told as another program"
    );
}

// The declared program started under another label is another job,
// as one started by hand is: the log names the label found beside
// the one declared.
#[tokio::test]
async fn a_surface_said_under_another_label_is_dropped_naming_the_label_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", "org.example.another");
    on_a_mac(&dir, &mut skiff, Some(&asker));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker holds launchd's label org.example.another, not {LABEL}, which this \
             machine declares as proving its surfaces"
        ),
        "wanted the label found named beside the one declared"
    );
}

// Whatever has launchd start a process lays what it likes in that
// process's memory before the declared program, the declared label
// too, and launchd itself started it. In launchd's own book that job
// runs under a label of its own, so launchd is asked which process
// it runs as the declared label, and a word from any other is
// dropped.
#[tokio::test]
async fn a_surface_said_by_a_process_launchd_runs_another_as_the_declared_label_is_dropped() {
    let dropped = dropped_once(|dir| {
        let another = ASKER + 1;
        launchd_says(dir, &a_job_run_as(&format!("\tpid = {another}")));
    })
    .await;
    assert_eq!(
        dropped,
        format!(
            "its asker holds launchd's label {LABEL}, which this machine declares as proving \
             its surfaces, but launchd runs another process as that label"
        ),
        "wanted the word of a process launchd doesn't run as the declared label dropped"
    );
}

/// Why skiff drops the word of launchd's own job, running the
/// declared program under the declared label, once `lays` has laid
/// what its launchd says under the folder it is given.
async fn dropped_once(lays: impl FnOnce(&Path)) -> String {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let asker = told(&dir, LAUNCHDS, "agents-in-the-store", LABEL);
    on_a_mac(&dir, &mut skiff, Some(&asker));
    lays(&dir);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    dropped_for(&said).to_owned()
}

/// Why a word is dropped where launchd's word of the declared label
/// can't be had.
fn launchd_untold() -> String {
    format!(
        "launchd names no process that it runs as {LABEL}, which this machine declares as \
         proving its surfaces"
    )
}

// Launchd's word is had by its own tool. Where none is under the
// folder the machine's tools are found under, launchd tells nothing
// and no surface is proved.
#[tokio::test]
async fn a_surface_is_dropped_where_no_tool_asks_launchd() {
    let dropped = dropped_once(|dir| {
        fs::remove_file(dir.join("mac/bin/launchctl")).expect("the tool is taken away");
    })
    .await;
    assert_eq!(dropped, launchd_untold(), "wanted no tool told as no word");
}

// The tool ends badly of a label launchd knows no job of in the
// login, and what it wrote by then is no word of launchd's.
#[tokio::test]
async fn a_surface_is_dropped_where_launchd_knows_no_job_of_the_declared_label() {
    let dropped = dropped_once(|dir| {
        let own = format!("echo '\tpid = {ASKER}'");
        let tool = dir.join("mac/bin/launchctl");
        crate::stand_in::program(&tool, &format!("#!/bin/sh\n{own}\nexit 113\n"));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted a tool that ends badly told as no word"
    );
}

// A job launchd knows and isn't running has no line that names a
// process.
#[tokio::test]
async fn a_surface_is_dropped_where_launchd_runs_no_process_as_the_declared_label() {
    let dropped = dropped_once(|dir| {
        launchd_says(dir, &a_job("not running", ""));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted a job that isn't running told as no word"
    );
}

// What a job's environment holds is written a tab deeper than the
// line that names its process, so only a line break in it can begin
// a line as that one begins. Then two lines name a process and
// nothing tells which is launchd's, though one names the asker.
#[tokio::test]
async fn a_surface_is_dropped_where_launchds_word_names_a_process_twice() {
    let dropped = dropped_once(|dir| {
        let other = ASKER + 1;
        let twice = format!("\tpid = {ASKER}\n\tpid = {other}\n\tpid = {ASKER}");
        launchd_says(dir, &a_job_run_as(&twice));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted lines that name more than one process told as no word"
    );
}

// A job launchd holds and doesn't run has no line of launchd's that
// names a process, so a line break in what its environment holds
// would begin the only one. The number is taken only of a job
// launchd says it runs now, so such a line names nothing, though it
// names the asker.
#[tokio::test]
async fn a_surface_is_dropped_where_a_job_launchd_doesnt_run_holds_a_line_naming_the_asker() {
    let dropped = dropped_once(|dir| {
        launchd_says(dir, &a_job("not running", &format!("\tpid = {ASKER}")));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted no process named of a job launchd doesn't run"
    );
}

// The line of a job's state is held to being the one of its kind as
// the line that names its process is: where two say a state, nothing
// tells which is launchd's, though both say it runs.
#[tokio::test]
async fn a_surface_is_dropped_where_launchds_word_says_a_jobs_state_twice() {
    let dropped = dropped_once(|dir| {
        let twice = format!("\tpid = {ASKER}\n\tstate = running");
        launchd_says(dir, &a_job_run_as(&twice));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted lines that say a job's state more than once told as no word"
    );
}

// The line is read whole: one that goes on past the asker's number
// names no process.
#[tokio::test]
async fn a_surface_is_dropped_where_launchds_word_names_no_number() {
    let dropped = dropped_once(|dir| {
        launchd_says(dir, &a_job_run_as(&format!("\tpid = {ASKER} or so")));
    })
    .await;
    assert_eq!(
        dropped,
        launchd_untold(),
        "wanted a line that names no number told as no word"
    );
}

// On a Mac itself the kernel is asked, of this very process. It runs
// the program the declared link leads to, and its memory holds the
// label its environment had as it began, or none; and no launchd
// started it, a test's runner did. So its word is dropped for that,
// or for its label where it began with none, which shows each of a
// Mac's readings answering where one runs. A sandbox that hides
// launchd from it has the kernel tell nothing of launchd. Elsewhere
// no kernel tells these and the case asks nothing, which it says
// past what a run holds back of a case that passes.
#[tokio::test]
async fn on_a_mac_itself_this_process_is_told_as_not_launchds_own() {
    if !cfg!(target_os = "macos") {
        use std::io::Write as _;
        let case = "on_a_mac_itself_this_process_is_told_as_not_launchds_own";
        let why = "it asks a Mac's own kernel, and this is no Mac";
        let said = format!("{case} judged nothing: {why}\n");
        io::stderr().write_all(said.as_bytes()).expect("said aloud");
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    let program = std::env::current_exe().expect("this program's path");
    let link = dir.join("this-program");
    symlink(fs::canonicalize(program).expect("its whole path"), &link).expect("a link to it");
    let began_with = std::env::var("XPC_SERVICE_NAME").ok();
    let began_with = began_with.filter(|label| !label.is_empty());
    let label = began_with.as_deref().unwrap_or(LABEL);
    declaring(&dir, Some(json!({"unit": label, "program": link})));
    skiff.processes = Arc::new(Processes::Listed("/".into()));
    skiff.client = i32::try_from(std::process::id()).ok();
    skiff.client_started = None;
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    let declared = "which this machine declares as proving its surfaces";
    let wanted = match began_with {
        Some(_) => vec![
            format!(
                "its asker holds launchd's label {label}, {declared}, but launchd didn't start \
                 it itself"
            ),
            "this machine's kernel tells nothing of launchd, which would have started its \
             asker"
                .to_owned(),
        ],
        None => vec![format!(
            "its asker holds no label of launchd's, not {label}, {declared}"
        )],
    };
    assert!(
        wanted.iter().any(|cause| cause == dropped_for(&said)),
        "wanted this process dropped for one of {wanted:?}: {said:?}"
    );
}

// On a Mac itself the kernel is asked, of this very process: it gave
// it a number of its own, the same at each ask, by which the node
// holds an asker to the process that connected, and it gave the
// process that started this one another. So what that number is
// read from is held at every build there. Elsewhere no kernel tells
// it and the case asks nothing, which it says past what a run holds
// back of a case that passes.
#[test]
fn on_a_mac_itself_this_process_is_held_to_the_number_the_kernel_gave_it_alone() {
    if !cfg!(target_os = "macos") {
        use std::io::Write as _;
        let case = "on_a_mac_itself_this_process_is_held_to_the_number_the_kernel_gave_it_alone";
        let why = "it asks a Mac's own kernel, and this is no Mac";
        let said = format!("{case} judged nothing: {why}\n");
        io::stderr().write_all(said.as_bytes()).expect("said aloud");
        return;
    }
    let here = Processes::Listed("/".into());
    let own = i32::try_from(std::process::id()).expect("this process's number");
    let mine = start_taken(own, &here, "client");
    assert!(
        mine.is_some(),
        "wanted the number the kernel gave this process alone"
    );
    assert_eq!(
        worker::still_the_asker((own, mine), &here),
        Ok(()),
        "wanted this process told as the one whose number was read"
    );
    assert_eq!(
        worker::still_the_asker((own, mine.map(|given| given + 1)), &here),
        Err(TAKEN.to_owned()),
        "wanted a process given another number told as not the one that connected"
    );
    assert_eq!(
        worker::still_the_asker((own, None), &here),
        Err(TAKEN.to_owned()),
        "wanted a process no number was read of told as not the one that connected"
    );
    let starter = i32::try_from(std::os::unix::process::parent_id()).expect("its starter's number");
    assert_ne!(
        start_taken(starter, &here, "client"),
        mine,
        "wanted another number of the process that started this one"
    );
}

// A process that ended as it asked leaves nothing for the kernel to
// tell, and its word is dropped saying so, where the kernel tells of
// others.
#[tokio::test]
async fn a_surface_is_dropped_where_the_kernel_tells_nothing_of_its_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    on_a_mac(&dir, &mut skiff, None);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "this machine's kernel tells nothing of its asker, as it tells nothing of a process \
         that has ended",
        "wanted it said that the kernel tells nothing of the asker"
    );
}
