//! A surface proved on a Mac, whose kernel keeps no control groups:
//! of the one process launchd itself started, under the label the
//! machine declares, running the program it declares, and of no
//! other. What a Mac's kernel tells of a process is a stand-in, a
//! file by the process's number in the folder `kernel` under the
//! root its tools are found under.

use super::*;

/// The label skiff declares its surfaces are proved under.
const LABEL: &str = "org.example.agents";

/// The pid version the stand-in kernel tells of launchd.
const LAUNCHDS: u32 = 7;

/// Has skiff read its processes as a Mac does, from a root under
/// `dir` whose stand-in kernel tells of launchd and tells `of_asker`
/// of [`ASKER`], a line a fact, and has it declare [`LABEL`] and the
/// link `skiff_proving` laid as what proves its surfaces.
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
    skiff.processes = Arc::new(Processes::Listed(root));
    skiff.client_started = None;
}

/// What the stand-in kernel tells of an asker whose first parent
/// bore the pid version `first`, which runs `program` under `dir`
/// and whose own memory holds `label` as what launchd started it
/// under.
fn told(dir: &Path, first: u32, program: &str, label: &str) -> String {
    let program = dir.join(program);
    format!(
        "unique 6100\nversion 61\nfirst {first}\nprogram {}\nlabel {label}\n",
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
