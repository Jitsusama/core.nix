//! What the node's log says of the surface a sprout says asks it:
//! proved of the one program its machine declares as proving its
//! surfaces, in the unit declared for it, and dropped of any other,
//! saying why. The kernel's folder of processes, the program and
//! what the machine declares are stand-ins under a temporary folder,
//! and each sprout whose line is read names a machine no link
//! reaches, so none starts. And what the book of starts keeps of a
//! surface: the word beside who asked, of a sprout begun here whose
//! surface was proved, and of no other. And the one word a sprout's
//! asker is proved of by less: `command`, the person's own command's,
//! kept of any process of the person's that is still the one that
//! connected.

use std::os::unix::fs::symlink;

use super::*;

mod on_a_mac;
pub(in crate::node::tests) mod the_portals;

/// The process the stand-in kernel names at the connection.
const ASKER: i32 = 61;

/// When that process began, in clock ticks, as its `stat` tells.
const BEGAN: u64 = 610;

/// The unit skiff declares its surfaces are proved in.
pub(in crate::node::tests) const UNIT: &str = "background.slice/agents.service";

/// The folder the stand-in kernel tells of [`ASKER`] in, under `dir`.
fn asker(dir: &Path) -> PathBuf {
    dir.join("proc").join(ASKER.to_string())
}

/// Has the stand-in kernel under `dir` tell that [`ASKER`] runs in
/// the control group `group`.
pub(in crate::node::tests) fn grouped(dir: &Path, group: &str) {
    fs::write(asker(dir).join("cgroup"), format!("0::{group}\n")).expect("its group is written");
}

/// Has the stand-in kernel under `dir` tell that [`ASKER`] runs the
/// program `runs`, laid there as an empty file, in place of any it
/// told of before.
fn running(dir: &Path, runs: &str) -> PathBuf {
    let program = dir.join(runs);
    fs::write(&program, "").expect("the program is laid");
    let exe = asker(dir).join("exe");
    if exe.is_symlink() {
        fs::remove_file(&exe).expect("the program told of before is named no more");
    }
    symlink(&program, exe).expect("its program is named");
    program
}

/// Writes what skiff declares under `dir`: nothing but `proves`,
/// what it proves a surface by, where it declares that.
fn declaring(dir: &Path, proves: Option<Value>) {
    let mut said = json!({"reach": [], "outlives": [], "costs_money": false, "taints": []});
    if let (Some(proves), Some(said)) = (proves, said.as_object_mut()) {
        said.insert("proves_surfaces".to_owned(), proves);
    }
    fs::write(dir.join("declared.json"), said.to_string()).expect("what it declares is written");
}

/// Skiff under `dir`, its asker judged `by`, answering [`ASKER`] as
/// everything a surface is proved by stands: the kernel's stand-in
/// tells it began at [`BEGAN`], runs in [`UNIT`] below the person's
/// service manager and runs the program that the link skiff
/// declares leads to.
pub(in crate::node::tests) fn skiff_proving(dir: &Path, by: By) -> Shared<Memory> {
    fs::create_dir_all(asker(dir)).expect("its folder is made");
    fs::write(asker(dir).join("status"), "Name:\tagents\nPPid:\t1\n").expect("its status");
    let stat = format!("{ASKER} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {BEGAN} 0\n");
    fs::write(asker(dir).join("stat"), stat).expect("its stat is written");
    grouped(
        dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{UNIT}"),
    );
    let program = running(dir, "agents-in-the-store");
    let link = dir.join("agents-in-the-profile");
    symlink(program, &link).expect("the profile's link is laid");
    declaring(dir, Some(json!({"unit": UNIT, "program": link})));
    let mut skiff = forking_skiff(dir, &[], by);
    skiff.processes = Arc::new(Processes::Folder(dir.join("proc")));
    skiff.client = Some(ASKER);
    skiff.client_started = Some(BEGAN);
    skiff.declared = dir.join("declared.json");
    skiff
}

/// `proved`, a skiff with what its maker laid beside it, asked by its
/// own process, as a link it keeps there asks it.
pub(in crate::node::tests) fn hearing<Dir, Kept>(
    proved: (Shared<Memory>, Dir, Kept),
) -> (Shared<Memory>, Dir, Kept) {
    let (mut skiff, dir, kept) = proved;
    skiff.client = i32::try_from(std::process::id()).ok();
    (skiff, dir, kept)
}

/// The lines skiff's log says of a surface once it has answered a
/// sprout that says `surface` asks it, where it says one, asked for
/// tern, which no link reaches, so it is refused once its asker is
/// judged.
async fn said_of(skiff: &Shared<Memory>, dir: &Path, surface: Option<&str>) -> Vec<String> {
    let mut asked = json!({"words": ["make tea"], "folder": dir.join("harbour"), "on": "tern",
                           "from": "HARBOR"});
    if let (Some(surface), Some(asked)) = (surface, asked.as_object_mut()) {
        asked.insert("surface".to_owned(), json!(surface));
    }
    let asked = serde_json::from_value::<Sprout>(asked);
    let asked = asked.expect("a sprout may say which surface asks it");
    let refused = answered(skiff, asked).await;
    assert!(
        !matches!(refused, Answer::Ok(_)),
        "wanted no start, since no link reaches tern: {refused:?}"
    );
    crate::lines::said_holding("surface")
}

// Most sprouts name no surface: a session's, one the command says
// a cell asks, a surface of a build from before the word. The log says nothing of
// a surface for one, though everything would prove its asker.
#[tokio::test]
async fn a_sprout_that_names_no_surface_says_nothing_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let said = said_of(&skiff, &dir, None).await;
    assert_eq!(
        said,
        Vec::<String>::new(),
        "wanted no line of a surface where none was named"
    );
}

/// How a line of a dropped word ends, whatever dropped it.
const GOES_ON: &str = "; it goes on as one that named no surface";

/// The one line of `said`, where it is the line of a word dropped
/// for `why`: its cause alone, the words around it taken off.
fn dropped_for(said: &[String]) -> &str {
    let [line] = said else {
        panic!("wanted one line of the surface: {said:?}");
    };
    line.strip_prefix("a sprout says the surface launcher asks it, and the word is dropped: ")
        .and_then(|rest| rest.strip_suffix(GOES_ON))
        .unwrap_or_else(|| panic!("wanted the line of a word dropped, saying why: {line}"))
}

// The launcher asks through one program, and the node takes that
// program's word of the surface only where the kernel tells it runs
// in the unit the machine declares, as the program the declared
// link leads to. The log says so in one line, naming the surface
// and the unit, though the sprout itself is refused.
#[tokio::test]
async fn a_surface_said_by_the_declared_program_in_its_unit_is_said_proved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout is asked by the surface launcher: its asker runs in the unit {UNIT} as \
             the program this machine declares as proving its surfaces"
        )],
        "wanted the one line of a surface proved, naming it and the unit"
    );
}

// Any process of the account may say the word. One in another unit
// of the person's service manager is not the declared program's,
// and the log names the unit found beside the one declared.
#[tokio::test]
async fn a_surface_said_from_another_unit_is_dropped_naming_the_unit_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let found = "app.slice/app-kitty-2830.scope";
    grouped(
        &dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{found}"),
    );
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs in the unit {found}, not in {UNIT}, which this machine declares \
             as proving its surfaces"
        ),
        "wanted the unit found named beside the one declared"
    );
}

// A login over SSH runs below no unit of the person's service
// manager, and the word said from there is dropped saying so.
#[tokio::test]
async fn a_surface_said_from_below_no_manager_is_dropped_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    grouped(&dir, "/user.slice/user-1000.slice/session-4.scope");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs in no unit of the person's service manager, not in {UNIT}, which \
             this machine declares as proving its surfaces"
        ),
        "wanted it said that its asker runs below no manager"
    );
}

// The unit alone proves nothing: a command run in it that is not
// the declared program is dropped, the log naming the program found
// and where the declared link leads.
#[tokio::test]
async fn a_surface_said_by_another_program_in_the_unit_is_dropped_naming_the_program_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let found = running(&dir, "another-program");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            found.display(),
            dir.join("agents-in-the-store").display(),
            dir.join("agents-in-the-profile").display()
        ),
        "wanted the program found named beside where the declared link leads"
    );
}

// A switch moves the link before the program it starts again, and
// a link may be laid that leads nowhere: the word is dropped and
// the log says the declared path leads nowhere, then why in the
// kernel's own words.
#[tokio::test]
async fn a_surface_is_dropped_where_the_declared_program_leads_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let link = dir.join("agents-in-the-profile");
    fs::remove_file(&link).expect("the link is taken away");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    let kernels = fs::canonicalize(&link).expect_err("the link leads nowhere");
    assert_eq!(
        dropped_for(&said),
        format!(
            "{}, the program this machine declares as proving its surfaces, leads nowhere: \
             {kernels}",
            link.display()
        ),
        "wanted the declared path said to lead nowhere, then why in the kernel's words"
    );
}

// A process that ended as it asked leaves nothing of itself to
// read: the word is dropped, the log saying its program couldn't be
// read, then why in the kernel's own words.
#[tokio::test]
async fn a_surface_is_dropped_where_the_askers_program_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let exe = asker(&dir).join("exe");
    fs::remove_file(&exe).expect("its program is named no more");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    let kernels = fs::read_link(&exe).expect_err("its program is named no more");
    assert_eq!(
        dropped_for(&said),
        format!("the program its asker runs couldn't be read: {kernels}"),
        "wanted the program said unread, then why in the kernel's words"
    );
}

// The unit is read ahead of the program, so of a process that left
// neither to read the log says its unit couldn't be read, then why
// in the kernel's own words, and nothing of its program.
#[tokio::test]
async fn a_surface_is_dropped_saying_the_unit_unread_where_neither_it_nor_the_program_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let cgroup = asker(&dir).join("cgroup");
    fs::remove_file(asker(&dir).join("exe")).expect("its program is named no more");
    fs::remove_file(&cgroup).expect("its group is told no more");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    let kernels = fs::read_to_string(&cgroup).expect_err("its group is told no more");
    assert_eq!(
        dropped_for(&said),
        format!("the unit its asker runs in couldn't be read: {kernels}"),
        "wanted the unit said unread ahead of the program, then why in the kernel's words"
    );
}

// An agent's process is told by other marks, and nothing it says of
// a surface is weighed further.
#[tokio::test]
async fn a_surface_said_by_an_agents_process_is_dropped_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Agent(crate::declared::Kind::Fence));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "its asker is an agent's process",
        "wanted an agent's word dropped as an agent's"
    );
}

// A machine that declares nothing as proving its surfaces proves
// none, whatever runs there.
#[tokio::test]
async fn a_surface_is_dropped_on_a_machine_that_declares_nothing_as_proving_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    declaring(&dir, None);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "this machine declares nothing as proving its surfaces",
        "wanted it said that the machine declares none"
    );
}

// A kernel that names no unit of a process and tells nothing of what
// launchd started tells the declared program from no other.
#[tokio::test]
async fn a_surface_is_dropped_where_the_kernel_names_no_unit_of_a_process() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.processes = Arc::new(Processes::Listed(dir.join("nowhere")));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "this machine's kernel names no unit of a process",
        "wanted it said that the kernel names no unit"
    );
}

// A connection the kernel names no process at has no asker to
// prove.
#[tokio::test]
async fn a_surface_is_dropped_where_nothing_names_the_process_that_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.client = None;
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "nothing names the process that asks it",
        "wanted it said that nothing names its asker"
    );
}

// A process's number is taken again once it ends. One that began at
// another time than the process that connected is not proved, though
// it runs the declared program in its unit.
#[tokio::test]
async fn a_surface_is_dropped_of_a_process_that_took_the_askers_number() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.client_started = Some(BEGAN - 1);
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        "the process that asked can't be told from one that took its number since",
        "wanted a process that began at another time left unproved"
    );
}

// What is said for a surface goes into the log only where it is a
// word of lowercase letters, so nothing an asker writes there steers
// a line or fills one: any other is dropped and never said back,
// though everything else proves its asker.
#[tokio::test]
async fn a_surface_named_in_no_lowercase_word_is_dropped_and_never_said_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let long = "a".repeat(33);
    for misnamed in [
        "",
        "Launcher",
        "the launcher",
        "launcher2",
        "launch\ner",
        &long,
    ] {
        let before = crate::lines::said_holding("surface").len();
        let said = said_of(&skiff, &dir, Some(misnamed)).await;
        assert_eq!(
            said.get(before..),
            Some(
                &[format!(
                    "a sprout names the surface that asks it in no word of lowercase letters, \
                     32 at most, and the word is dropped{GOES_ON}"
                )][..]
            ),
            "wanted one line that says none of {misnamed:?}"
        );
    }
}

/// What a holder under `dir` that runs for real was handed of the
/// start `skiff` begins there for the sprout `asked`, with what lets
/// its hold go, once skiff has waited a moment for a session of it,
/// which is never present, and answered.
pub(in crate::node::tests) async fn handed(
    skiff: &Shared<Memory>,
    dir: &Path,
    asked: Sprout,
) -> (Vec<String>, LetGo) {
    let sprouting = skiff.sprouted_within(asked, Duration::from_millis(20));
    tokio::pin!(sprouting);
    let given = holder_given(dir, &mut sprouting).await;
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.join("held"), given_after(&given, "--id"));
    let_go.0.extend([holder, program]);
    let _never_present = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once its patience is spent");
    (given, let_go)
}

/// What skiff's book of starts under `dir` keeps of who asked, of
/// each line that keeps it, once skiff has begun there, by a holder
/// that runs for real, a sprout that says `surface` asks it, and has
/// waited a moment for a session of it, which is never present.
async fn kept_of(skiff: &Shared<Memory>, dir: &Path, surface: Option<&str>) -> Vec<Value> {
    let asked = Sprout {
        surface: surface.map(str::to_owned),
        ..sprout_on_skiff(dir)
    };
    let _held = handed(skiff, dir, asked).await;
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book of starts");
    book.lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("the book's line"))
        .filter_map(|line| line.get("asked").filter(|asked| !asked.is_null()).cloned())
        .collect()
}

// Who asked alone is on the line already, so the book keeps nothing
// more of the person's sprout that names no surface, nor of one
// whose word was dropped: a dropped word goes on as none.
#[tokio::test]
async fn a_sprout_that_names_no_surface_or_has_it_dropped_keeps_nothing_more_of_who_asked() {
    for (surface, unit) in [
        (None, UNIT),
        (Some("launcher"), "app.slice/app-kitty-2830.scope"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let dir = fs::canonicalize(dir.path()).expect("its whole path");
        let skiff = skiff_proving(&dir, By::Person);
        grouped(
            &dir,
            &format!("/user.slice/user-1000.slice/user@1000.service/{unit}"),
        );
        assert_eq!(
            kept_of(&skiff, &dir, surface).await,
            Vec::<Value>::new(),
            "wanted no line keeping who asked of {surface:?} said from {unit}"
        );
    }
}

// A process in the declared unit names the path its program runs
// from, and a path may hold a line break. Said as it is, what
// follows the break would be a line of that process's own in the
// node's log, one reading as a surface proved, so the break is said
// as its escape and the line, held here whole, stays one.
#[tokio::test]
async fn a_program_found_at_a_path_holding_a_line_break_is_said_on_one_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let found = running(&dir, "another\na sprout is asked by the surface launcher");
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            found.display().to_string().replace('\n', "\\n"),
            dir.join("agents-in-the-store").display(),
            dir.join("agents-in-the-profile").display()
        ),
        "wanted the program found said on one line, its line break as an escape"
    );
}

// The same of where the declared link leads, which the line says
// beside the program found.
#[tokio::test]
async fn where_the_declared_link_leads_is_said_on_one_line_though_its_path_holds_a_break() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let led = dir.join("agents\nin-the-store");
    fs::write(&led, "").expect("the program is laid");
    let link = dir.join("another-link");
    symlink(&led, &link).expect("a link to it is laid");
    declaring(&dir, Some(json!({"unit": UNIT, "program": link})));
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs the program {}, not {}, where {} leads, which this machine declares \
             as proving its surfaces",
            dir.join("agents-in-the-store").display(),
            led.display().to_string().replace('\n', "\\n"),
            link.display()
        ),
        "wanted where the link leads said on one line, its line break as an escape"
    );
}

// A unit's name is its maker's to choose too, and may hold a letter
// that draws nothing, as one that clears a terminal's line does. The
// log says the unit found with that letter as its escape.
#[tokio::test]
async fn a_unit_found_whose_name_holds_a_letter_that_draws_nothing_is_said_with_it_escaped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    grouped(
        &dir,
        "/user.slice/user-1000.slice/user@1000.service/app.slice/shell\u{1b}[2K.scope",
    );
    let said = said_of(&skiff, &dir, Some("launcher")).await;
    assert_eq!(
        dropped_for(&said),
        format!(
            "its asker runs in the unit app.slice/shell\\u{{1b}}[2K.scope, not in {UNIT}, \
             which this machine declares as proving its surfaces"
        ),
        "wanted the letter that draws nothing said as its escape"
    );
}

// The session a launcher's sprout begins asks its node who asked its
// start, and is answered from the book. So the node that proved the
// launcher asked keeps the word on the start's line, beside who
// asked and the hash of the seed the session is handed.
#[tokio::test]
async fn a_sprout_whose_surface_is_proved_keeps_the_word_on_its_starts_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    let kept = kept_of(&skiff, &dir, Some("launcher")).await;
    let [asked] = &kept[..] else {
        panic!("wanted one line keeping who asked: {kept:?}");
    };
    assert_eq!(
        asked.get("surface"),
        Some(&json!("launcher")),
        "wanted the surface proved kept on the line: {asked}"
    );
    assert_eq!(
        asked.get("by"),
        Some(&json!("person")),
        "wanted who asked beside it: {asked}"
    );
    let hashed = asked.get("words").and_then(Value::as_str).map(str::len);
    assert_eq!(
        hashed,
        Some(64),
        "wanted the hash of its seed beside it: {asked}"
    );
}

/// The unit a terminal's shell runs in, which skiff declares nothing
/// of.
const TERMINAL: &str = "app.slice/app-kitty-2830.scope";

/// The one line the log says of the word `command` proved.
const COMMANDED: &str = "a sprout is asked by the surface command: its asker is a process of \
                         the person's own, which is all the word says of it";

/// Has the stand-in kernel under `dir` tell that [`ASKER`] is the
/// command typed at a terminal: in [`TERMINAL`], running a program
/// skiff declares nothing of.
fn typed_at_a_terminal(dir: &Path) {
    grouped(
        dir,
        &format!("/user.slice/user-1000.slice/user@1000.service/{TERMINAL}"),
    );
    running(dir, "mycelium-in-the-store");
}

// `mycelium sprout` typed at a terminal says the one word `command`.
// Whatever program of the person's says it to the node's own socket
// is a command of theirs, so the node proves it of the person's own
// process alone, in whatever unit that runs and whatever program it
// is, and says so in one line.
#[tokio::test]
async fn the_word_command_is_said_proved_of_the_persons_own_process_in_any_unit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    typed_at_a_terminal(&dir);
    let said = said_of(&skiff, &dir, Some("command")).await;
    assert_eq!(
        said,
        [COMMANDED],
        "wanted the one line of the command's word proved"
    );
}

// One rule on every machine: the word is proved the same where the
// machine declares nothing as proving its surfaces.
#[tokio::test]
async fn the_word_command_is_proved_on_a_machine_that_declares_nothing_as_proving_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    typed_at_a_terminal(&dir);
    declaring(&dir, None);
    assert_eq!(
        said_of(&skiff, &dir, Some("command")).await,
        [COMMANDED],
        "wanted the word proved on a machine that declares nothing"
    );
}

// And where the kernel names no unit of a process, as on a Mac,
// whose node proves no other surface.
#[tokio::test]
async fn the_word_command_is_proved_where_the_kernel_names_no_unit_of_a_process() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.processes = Arc::new(Processes::Listed(dir.join("nowhere")));
    assert_eq!(
        said_of(&skiff, &dir, Some("command")).await,
        [COMMANDED],
        "wanted the word proved where the kernel names no unit"
    );
}

// The process that connected is the one proved. One that began at
// another time took a dead asker's number, and its word is dropped
// for that, not for the unit it runs in, which this word asks
// nothing of.
#[tokio::test]
async fn the_word_command_is_dropped_of_a_process_that_took_the_askers_number() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    typed_at_a_terminal(&dir);
    skiff.client_started = Some(BEGAN - 1);
    let said = said_of(&skiff, &dir, Some("command")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout says the surface command asks it, and the word is dropped: the process \
             that asked can't be told from one that took its number since{GOES_ON}"
        )],
        "wanted a process that began at another time left unproved, saying so"
    );
}

// A session may run the command too, and its process is an agent's
// by the node's own marks: the word says the person asked, so it is
// dropped of it, as any surface's is.
#[tokio::test]
async fn the_word_command_said_by_an_agents_process_is_dropped_as_an_agents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Agent(crate::declared::Kind::Fence));
    typed_at_a_terminal(&dir);
    let said = said_of(&skiff, &dir, Some("command")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout says the surface command asks it, and the word is dropped: its asker is \
             an agent's process{GOES_ON}"
        )],
        "wanted a session's word of the command dropped as an agent's"
    );
}

// A connection the kernel names no process at has no asker the word
// could be proved of.
#[tokio::test]
async fn the_word_command_is_dropped_where_nothing_names_the_process_that_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_proving(&dir, By::Person);
    skiff.client = None;
    let said = said_of(&skiff, &dir, Some("command")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout says the surface command asks it, and the word is dropped: nothing \
             names the process that asks it{GOES_ON}"
        )],
        "wanted it said that nothing names its asker"
    );
}

// The session the command's sprout begins asks its node who asked
// its start, and is answered from the book: the word is kept on the
// start's line beside who asked, as a launcher's is.
#[tokio::test]
async fn a_sprout_the_command_asks_keeps_the_word_on_its_starts_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    typed_at_a_terminal(&dir);
    let kept = kept_of(&skiff, &dir, Some("command")).await;
    let [asked] = &kept[..] else {
        panic!("wanted one line keeping who asked: {kept:?}");
    };
    assert_eq!(
        (asked.get("surface"), asked.get("by")),
        (Some(&json!("command")), Some(&json!("person"))),
        "wanted the command's word kept beside who asked: {asked}"
    );
}

/// Has the stand-in kernel under `dir` tell that [`ASKER`] runs the
/// command in `unit`, a service of the person's manager, which
/// keeps it among what a command had it start where `commanded`.
fn in_a_service(dir: &Path, unit: &str, commanded: bool) {
    let manager = "/user.slice/user-1000.slice/user@1000.service";
    grouped(dir, &format!("{manager}/app.slice/{unit}"));
    running(dir, "mycelium-in-the-store");
    let kept = dir.join("run/user/1000/systemd/transient");
    fs::create_dir_all(&kept).expect("the manager's folder is made");
    if commanded {
        fs::write(kept.join(unit), "").expect("the unit is kept");
    }
}

// A session starts a run that must outlive it as a service of the
// person's manager, which that manager starts itself, so no pi
// stands above its processes and the node judges them the person's.
// The command run from one is asked by a session all the same: the
// word is dropped of it, the log naming the unit.
#[tokio::test]
async fn the_word_command_is_dropped_of_a_service_a_command_started_naming_its_unit() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    in_a_service(&dir, "lane-run.service", true);
    let said = said_of(&skiff, &dir, Some("command")).await;
    assert_eq!(
        said,
        [format!(
            "a sprout says the surface command asks it, and the word is dropped: its asker \
             runs in lane-run.service, a unit a command started{GOES_ON}"
        )],
        "wanted the word dropped of a service a command started, naming the unit"
    );
}

// So the session that sprout begins is told of no surface: its
// start's line keeps nothing more of who asked.
#[tokio::test]
async fn a_sprout_the_command_asks_from_a_service_a_command_started_keeps_no_word_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    in_a_service(&dir, "lane-run.service", true);
    assert_eq!(
        kept_of(&skiff, &dir, Some("command")).await,
        Vec::<Value>::new(),
        "wanted no line keeping who asked of a service a command started"
    );
}

// A service the machine declares is the person's to run the command
// from, as a timer of theirs does: their manager keeps it among
// nothing a command had it start, and the word stays proved of it.
#[tokio::test]
async fn the_word_command_stays_proved_of_a_service_the_machine_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_proving(&dir, By::Person);
    in_a_service(&dir, "tidy.service", false);
    assert_eq!(
        said_of(&skiff, &dir, Some("command")).await,
        [COMMANDED],
        "wanted the word proved of a service the machine declares"
    );
}
