//! The surface `portal`, which is proved by a second program too:
//! the one a machine declares as saying where the person's keys go.
//! A portal runs in a terminal the person opened, in no unit of its
//! own and under no label, so where it asks the node itself its
//! word of the surface is taken as its word of their keys is: of a
//! process of the person's own that runs that program and is still
//! the one that connected. No other word is proved so, and no other
//! program's `portal` is. What a Mac's kernel tells of a process is
//! a stand-in, as `on_a_mac.rs` has it, and the `ps` that lists its
//! processes is one too.

use super::*;

/// The control group of the terminal the person opened the portal
/// in, below their service manager: no unit of the portal's own.
const WINDOW: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/kitty-2830-0.scope";

/// That terminal's scope, as a log names the unit an asker runs in.
const SCOPE: &str = "app.slice/kitty-2830-0.scope";

/// What a log says of an ask whose surface is proved the portal's,
/// after the ask's own name.
pub(in crate::node::tests) const PROVED: &str = "is asked by the surface portal: its asker is a \
                                                 process of the person's own that runs the \
                                                 program this machine declares as saying where \
                                                 the person's keys go";

/// Why the word `portal` is dropped of another program than the
/// declared one, as a log says it after why no surface is proved
/// of it.
const ANOTHER: &str = ", and its asker isn't proved the portal: process 61 isn't read as \
                       running the program this machine declares as saying where the person's \
                       keys go";

/// Why the word is dropped where the surface's own proof finds its
/// asker in the terminal's scope.
pub(in crate::node::tests) fn in_the_window() -> String {
    format!(
        "its asker runs in the unit {SCOPE}, not in {UNIT}, which this machine declares as \
         proving its surfaces"
    )
}

/// Has skiff under `dir` declare the link its profile keeps to the
/// portal as what says where the person's keys go, laid there to
/// lead to the portal in the store; beside the agents' program as
/// what proves its surfaces, as `skiff_proving` declared it, where
/// it declares its `surfaces`.
fn declaring_its_portal(dir: &Path, surfaces: bool) {
    let program = dir.join("portal-in-the-store");
    fs::write(&program, "").expect("the portal's program is laid");
    let link = dir.join("portal-in-the-profile");
    if !link.is_symlink() {
        symlink(program, &link).expect("the profile's link to the portal is laid");
    }
    let mut said = json!({"reach": [], "outlives": [], "costs_money": false, "taints": [],
                          "proves_keys": {"program": link}});
    if let (true, Some(said)) = (surfaces, said.as_object_mut()) {
        let agents = dir.join("agents-in-the-profile");
        said.insert(
            "proves_surfaces".to_owned(),
            json!({"unit": UNIT, "program": agents}),
        );
    }
    fs::write(dir.join("declared.json"), said.to_string()).expect("what it declares is written");
}

/// Has the asker of a skiff that `skiff_proving` stood under `dir`
/// be the portal in a terminal the person opened: in that
/// terminal's scope, running the program the link skiff declares
/// for the person's keys leads to, beside all it declared before.
pub(in crate::node::tests) fn portal_asks(dir: &Path) {
    declaring_its_portal(dir, true);
    grouped(dir, WINDOW);
    running(dir, "portal-in-the-store");
}

/// Has the asker of a skiff whose portal asked ([`portal_asks`]) be
/// a shell in that terminal: another program, in the same scope.
pub(in crate::node::tests) fn a_shell_asks(dir: &Path) {
    running(dir, "a-shell");
}

/// The lines skiff's log says of a surface for this one sprout, as
/// [`super::said_of`] asks it: those said before it are left out,
/// since a case here asks more than once on one thread.
async fn said_of(skiff: &Shared<Memory>, dir: &Path, surface: Option<&str>) -> Vec<String> {
    let before = crate::lines::said_holding("surface").len();
    super::said_of(skiff, dir, surface).await.split_off(before)
}

/// The cause alone of the one line of `said`, where it is the line
/// of the word `portal` dropped.
fn portal_dropped_for(said: &[String]) -> &str {
    let [line] = said else {
        panic!("wanted one line of the surface: {said:?}");
    };
    line.strip_prefix("a sprout says the surface portal asks it, and the word is dropped: ")
        .and_then(|rest| rest.strip_suffix(GOES_ON))
        .unwrap_or_else(|| panic!("wanted the line of a word dropped, saying why: {line}"))
}

// A portal asks the node itself, from a terminal the person opened,
// and runs in no unit a machine could declare. Its word that the
// portal asks is taken of the program the machine declares as
// saying where the person's keys go, as that program's word of
// their keys is, on a machine that declares what proves its other
// surfaces and on one that declares none.
#[tokio::test]
async fn the_surface_portal_said_by_the_program_declared_for_the_persons_keys_is_said_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    portal_asks(&dir);
    for (surfaces, of) in [
        (true, "what proves its surfaces"),
        (false, "no such program"),
    ] {
        declaring_its_portal(&dir, surfaces);
        assert_eq!(
            said_of(&skiff, &dir, Some("portal")).await,
            [format!("a sprout {PROVED}")],
            "wanted the portal's word taken on a machine that declares {of}"
        );
    }
}

// Any process of the account may say the word. A shell in that
// terminal runs another program, a machine may declare no program
// for the person's keys, the declared link may lead nowhere, and a
// process may have taken the portal's number since it connected:
// each is dropped, the log saying why no surface is proved of it
// and then why it isn't the portal.
#[tokio::test]
async fn the_surface_portal_is_dropped_of_any_asker_but_the_declared_program_saying_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    portal_asks(&dir);
    skiff.client_started = Some(BEGAN - 1);
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        format!(
            "{}, and its asker isn't proved the portal: the process that asked can't be told \
             from one that took its number since",
            in_the_window()
        ),
        "wanted a process that took the portal's number told from it"
    );
    skiff.client_started = Some(BEGAN);
    a_shell_asks(&dir);
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        format!("{}{ANOTHER}", in_the_window()),
        "wanted another program in the terminal named by its process"
    );
    running(&dir, "portal-in-the-store");
    fs::remove_file(dir.join("portal-in-the-profile")).expect("the link is taken away");
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        format!(
            "{}, and its asker isn't proved the portal: the program this machine declares as \
             saying where the person's keys go leads nowhere",
            in_the_window()
        ),
        "wanted the declared link said to lead nowhere"
    );
    declaring(&dir, None);
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        "this machine declares nothing as proving its surfaces, and its asker isn't proved the \
         portal: this machine declares nothing as saying where the person's keys go",
        "wanted a machine that declares neither to say so of both"
    );
}

/// Has `skiff`, stood under `dir` by `skiff_proving`, read its
/// processes as a Mac does, which declares its portal for the
/// person's keys and nothing as proving its surfaces: by a `ps`
/// that lists the asker below a terminal launchd started, under a
/// root whose stand-in kernel tells `of_asker` of it, a line a
/// fact, where it tells of any process at all.
fn on_a_mac(dir: &Path, skiff: &mut Shared<Memory>, of_asker: Option<&str>) {
    declaring_its_portal(dir, false);
    let root = dir.join("mac");
    fs::create_dir_all(root.join("bin")).expect("the folder of the stand-in's tools is made");
    crate::stand_in::program(
        &root.join("bin/ps"),
        &format!(
            "#!/bin/sh\n[ \"$*\" = '-axo pid=,ppid=,comm=' ] || exit 0\n\
             echo '60 1 /bin/terminal'\necho '{ASKER} 60 /bin/portal'\n"
        ),
    );
    if let Some(told) = of_asker {
        let kernel = root.join("kernel");
        fs::create_dir_all(&kernel).expect("the stand-in kernel's folder is made");
        fs::write(kernel.join(ASKER.to_string()), told).expect("the asker is told of");
    }
    skiff.processes = Arc::new(Processes::Listed(root));
    skiff.client_started = start_taken(ASKER, &skiff.processes, "client");
}

/// What the stand-in kernel tells of an asker that runs `program`
/// under `dir`.
fn told(dir: &Path, program: &str) -> String {
    let program = dir.join(program);
    format!(
        "unique 6100\nversion 61\nfirst 60\nprogram {}\n",
        program.display()
    )
}

// A Mac keeps no control groups, launchd starts nothing that says a
// surface there, and no Mac declares a program as proving one. Its
// portal's word is taken all the same, of the process its kernel
// tells as running the program the machine declares for the
// person's keys; and of no other program there.
#[tokio::test]
async fn a_macs_node_takes_the_surface_portal_from_the_program_it_declares_for_the_keys() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    on_a_mac(&dir, &mut skiff, Some(&told(&dir, "portal-in-the-store")));
    assert_eq!(
        said_of(&skiff, &dir, Some("portal")).await,
        [format!("a sprout {PROVED}")],
        "wanted the portal's word taken on a Mac"
    );
    fs::write(dir.join("a-shell"), "").expect("another program is laid");
    let kernels = dir.join("mac/kernel").join(ASKER.to_string());
    fs::write(kernels, told(&dir, "a-shell")).expect("the asker is told of anew");
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        format!("this machine declares nothing as proving its surfaces{ANOTHER}"),
        "wanted another program's word dropped on a Mac"
    );
}

// A Mac's kernel is read by a call no header of its own promises,
// so an update can leave it telling nothing of any process. Its
// node then proves no program of an asker, and the portal's word
// is dropped there saying so.
#[tokio::test]
async fn a_mac_whose_kernel_tells_nothing_of_a_process_drops_the_surface_portal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    on_a_mac(&dir, &mut skiff, None);
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        "this machine declares nothing as proving its surfaces, and its asker isn't proved the \
         portal: this machine's kernel names no program of a process",
        "wanted it said that a Mac's kernel names no program"
    );
}

// The portal is proved for its own word alone: the declared program
// in a terminal that says another surface asks, as the launcher, is
// dropped as any process in that scope is, and nothing is said of
// the portal.
#[tokio::test]
async fn the_portals_program_is_proved_for_no_word_but_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    portal_asks(&dir);
    assert_eq!(
        dropped_for(&said_of(&skiff, &dir, Some("launcher")).await),
        in_the_window(),
        "wanted the launcher's word dropped of the portal's program"
    );
}

// On Linux a portal asks through the agents' daemon, which proves
// it in a window of the person's and says its word to the node. That
// road stands as it was on a machine that declares its portal too:
// the word is proved of the daemon in its unit, the log naming it.
#[tokio::test]
async fn the_surface_portal_said_through_the_program_that_proves_surfaces_is_proved_by_its_unit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    declaring_its_portal(&dir, true);
    assert_eq!(
        said_of(&skiff, &dir, Some("portal")).await,
        [format!(
            "a sprout is asked by the surface portal: its asker runs in the unit {UNIT} as the \
             program this machine declares as proving its surfaces"
        )],
        "wanted the daemon's word of the portal proved by its unit, as before"
    );
}

// An agent's process is told by other marks, and its word of the
// portal is weighed no further than its word of any surface.
#[tokio::test]
async fn the_surface_portal_said_by_an_agents_process_is_dropped_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Agent(crate::declared::Kind::Fence));
    portal_asks(&dir);
    assert_eq!(
        portal_dropped_for(&said_of(&skiff, &dir, Some("portal")).await),
        "its asker is an agent's process",
        "wanted an agent's word dropped as an agent's"
    );
}
