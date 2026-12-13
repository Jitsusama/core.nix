//! A row of the machine's own hides a place by its name, so an ask is
//! refused unseen where its command could move the place from under that
//! name: a row under a cache every command writes, for every ask, and
//! one in the tree an ask is made from, for that ask alone. So is an ask
//! whose tree a row holds, which its command would find emptied, and
//! one over a row that can't be read to its end. A row that is a link is
//! walked to where it leads, and hidden there.

use std::os::unix::fs::symlink;
use std::path::Path;

use super::{
    LISTED, answer, beside, found, holds, managers::couldnt, put_up, put_up_in, release_in,
    released, row_of, saying, stored_bash, yes,
};
use crate::common::{Manager, Running, until};

/// A manager that, asked to release, first leads the row `.own-later`
/// into a cache, as a command run meanwhile could, and then releases:
/// what stands between a yes and its command, with no clock in it.
const LEADING: &str = r#"
log=$1
home=${log%/*}/home
echo '{"state":"answering"}'
while read -r line; do
  printf '%s\n' "$line" >> "$log"
  [[ $line =~ \"id\":([0-9]+) ]] && id=${BASH_REMATCH[1]}
  case $line in
    *'"ask":"release"'*)
      ln -s "$home/.cache/tool" "$home/.own-later"
      printf '{"id":%s,"value":"%s"}\n' "$id" "$RELEASED_VALUE" ;;
    *) printf '{"id":%s,"error":{"code":"refused","message":"no"}}\n' "$id" ;;
  esac
done
"#;

/// How every refusal over a row of the machine's own opens: the row as
/// written and the setting it came from.
pub(super) fn of_row(row: &str) -> String {
    format!("this machine's own hidden row {row:?} (jitsusama.passwords.alsoHidden)")
}

/// Why every ask is refused over `row`, which lies under `cache`, to its
/// end: no ask mends it, and it names who hears of it.
pub(super) fn movable(row: &str, cache: &Path) -> String {
    format!(
        "{} lies under {}, which a released command writes, so one could move it from under \
         its name and it can't be kept hidden there; no ask mends it, so tell your \
         orchestrator, as a finding",
        of_row(row),
        cache.display()
    )
}

/// Why every ask is refused over `row`, which can't be read for `why`,
/// to its end.
pub(super) fn unread(row: &str, why: &str) -> String {
    format!(
        "{} can't be read to its end ({why}), so nothing says what it would hide, and no ask \
         mends it; tell your orchestrator, as a finding",
        of_row(row)
    )
}

/// A folder shut to every search, opened again as this is dropped, so a
/// case that gives up on its wait leaves nothing its folder can't be
/// cleared of.
struct Shut(std::path::PathBuf);

impl Shut {
    fn at(folder: &Path) -> Shut {
        let mode = std::os::unix::fs::PermissionsExt::from_mode;
        std::fs::set_permissions(folder, mode(0o000)).unwrap();
        Shut(folder.to_path_buf())
    }
}

impl Drop for Shut {
    fn drop(&mut self) {
        let mode = std::os::unix::fs::PermissionsExt::from_mode;
        let _ = std::fs::set_permissions(&self.0, mode(0o755));
    }
}

/// What an ask made from `tree` is answered, asked for a listed reference.
pub(super) fn asked_from(running: &Running, tree: &Path, id: &str) -> serde_json::Value {
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_in(running, tree, id, LISTED, &argv);
    answer(running, id)
}

#[test]
fn a_row_under_a_cache_every_command_writes_refuses_every_ask_unseen() {
    // A released command writes ~/.cache and npm's caches, so one could
    // rename a folder above such a row: the row then named nothing, the
    // journal said so in one line, and the next command read the place
    // whole under its new name. A row that isn't there is refused as one
    // that is, since that is what a moved one looks like, and so is one
    // that reaches a cache through a link.
    let cases = [
        ("asks-steered-cache", ".cache/tool/token", ".cache"),
        ("asks-steered-gone", ".cache/gone/token", ".cache"),
        ("asks-steered-npm", ".npm/_cacache/token", ".npm/_cacache"),
        ("asks-steered-linked", ".own-link/token", ".cache"),
    ];
    for (test, row, cache) in cases {
        let running = Running::releasing_hiding(test, &[LISTED], &[".own-file", row]);
        let home = running.folder.join("home");
        std::fs::create_dir_all(home.join(".cache/tool")).unwrap();
        std::fs::write(home.join(".cache/tool/token"), "a token").unwrap();
        std::fs::create_dir_all(home.join(".npm/_cacache")).unwrap();
        std::fs::write(home.join(".npm/_cacache/token"), "a token").unwrap();
        symlink(home.join(".cache/tool"), home.join(".own-link")).unwrap();
        let cache = std::fs::canonicalize(home.join(cache)).unwrap();
        let answered = asked_from(
            &running,
            &beside(&running),
            "8123456789abcdef0123456789abcdef",
        );
        assert_eq!(
            (answered["state"].as_str(), answered["why"].as_str()),
            (Some("refused"), Some(movable(row, &cache).as_str())),
            "the answer over {row:?}: {answered}"
        );
        assert!(
            !released(&running),
            "the manager was asked to release over {row:?}"
        );
    }
}

#[test]
fn a_row_led_into_a_cache_once_its_ask_is_drawn_has_its_yes_refused() {
    // The yes may come minutes after the ask was judged, and a place can
    // be led elsewhere between: the ask is judged again at the yes, and
    // the manager is asked for nothing. The ask ends there, its asker
    // told which row: said only as gone, the asker waited out its ten
    // minutes and nobody was told a row (a council, 2026-12-13).
    let row = ".own-later/token";
    let running = Running::releasing_hiding("asks-steered-later", &[LISTED], &[row]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".cache/tool")).unwrap();
    let id = "8a23456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_in(&running, &beside(&running), id, LISTED, &argv);
    let mut client = running.client();
    let drawn = row_of(&mut client, id);
    symlink(home.join(".cache/tool"), home.join(".own-later")).unwrap();
    let said = client.ask(&yes(&drawn, 812));
    let cache = std::fs::canonicalize(home.join(".cache")).unwrap();
    let why = movable(row, &cache);
    assert_eq!(
        (
            said["error"]["code"].as_str(),
            said["error"]["message"].as_str()
        ),
        (Some("refused"), Some(why.as_str())),
        "a yes to an ask whose row was led into a cache since it was drawn: {said}"
    );
    // Told as failed, as a command not made after the yes is: an asker
    // reads refused, where it isn't his own no, as refused before a
    // line reached him (a council, 2026-12-13).
    let answered = answer(&running, id);
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (Some("failed"), Some(why.as_str())),
        "the asker isn't told its ask failed at the yes, or over which row: {answered}"
    );
    assert_eq!(
        couldnt(&mut client, id),
        "couldn't: it may no longer be released, so nothing was released; the session is told \
         why",
        "his row says what a session is told of a yes refused, or another thing"
    );
    assert!(!released(&running), "the manager was asked to release");
    assert_eq!(
        running.bwrapped(),
        "",
        "a command was made for an ask whose row was led into a cache"
    );
}

#[test]
fn a_row_led_into_a_cache_once_the_yes_is_said_runs_no_command() {
    // The value is read between the yes and the command, which a slow
    // manager makes long, so the rows are judged once more as the
    // command is made. Judged no more there, the command ran with the
    // place whole (a hand fault, 2026-12-13).
    let row = ".own-later/token";
    let leading = Manager::Script(LEADING);
    let running = Running::releasing_hiding_of("asks-steered-made", &[LISTED], &leading, &[row]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".cache/tool")).unwrap();
    let id = "8d23456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_in(&running, &beside(&running), id, LISTED, &argv);
    let mut client = running.client();
    let drawn = row_of(&mut client, id);
    let said = client.ask(&yes(&drawn, 812));
    assert!(said["error"].is_null(), "the yes was refused: {said}");
    let answered = answer(&running, id);
    let cache = std::fs::canonicalize(home.join(".cache")).unwrap();
    let why = movable(row, &cache);
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (Some("failed"), Some(why.as_str())),
        "the answer over a row led into a cache once the yes was said: {answered}"
    );
    // The journal says why too: his row's words are fixed and the
    // answer is the session's, so the machine's own reader had the
    // reason nowhere (a council, 2026-12-13). At warning, its mark
    // read here as the daemon wrote it: a command that couldn't be
    // made is a fault of the machine's own. The line is on standard
    // error since this case binds no stand-in for the journal: it
    // holds the way round a journal that can't be told, with one of
    // the managers' cases.
    let logged = running.logged();
    assert!(
        logged.contains(&format!("<4>secret-asks: {id} failed after its yes: {why}")),
        "the journal doesn't say at warning why the yes came to nothing: {logged}"
    );
    // His row says what came of his yes, and never the sentence written
    // for the session, which ends on what a session does about it.
    assert_eq!(
        couldnt(&mut client, id),
        "couldn't: its command couldn't be run, so nothing was released; the session is told \
         why",
        "his row says what a session is told of a command not made, or another thing"
    );
    assert_eq!(
        running.bwrapped(),
        "",
        "a command was made for an ask whose row was led into a cache"
    );
}

#[test]
fn the_daemon_says_at_its_start_that_a_row_under_a_cache_refuses_every_ask() {
    // Such a row would first be met at an ask, by an agent, so the
    // journal says as the daemon starts what every ask will be told.
    let row = ".cache/gone/token";
    let running = Running::releasing_hiding("asks-steered-said", &[LISTED], &[row]);
    let said = format!(
        "<3>passwords: every ask made on this machine is refused, and told: {} lies under",
        of_row(row)
    );
    until("the daemon to say what its row refuses", || {
        running.logged().contains(&said)
    });
    let logged = running.logged();
    assert!(
        !logged.contains("hiding this machine's own rows"),
        "the start says it hides by rows though every ask is refused: {logged}"
    );
}

#[test]
fn a_row_in_the_tree_an_ask_is_made_from_refuses_that_ask_alone() {
    // A command writes its tree, so a row in it is its own to move; an
    // ask from a tree beside it is kept from the row as before. The
    // folder a test keeps everything in holds the home, so an ask made
    // from it is refused for the first row of all.
    let row = ".work/inner/token";
    let running = Running::releasing_hiding("asks-steered-tree", &[LISTED], &[row]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".work/inner")).unwrap();
    std::fs::write(home.join(".work/inner/token"), "a token").unwrap();
    let home = std::fs::canonicalize(home).unwrap();
    let folder = std::fs::canonicalize(&running.folder).unwrap();
    let refusal = |under: &Path| {
        format!(
            "{} lies under {}, which this ask's command would write, so it could move it from \
             under its name; ask from a tree whose command wouldn't write there",
            of_row(row),
            under.display()
        )
    };
    let within = asked_from(
        &running,
        &home.join(".work"),
        "8223456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (within["state"].as_str(), within["why"].as_str()),
        (Some("refused"), Some(refusal(&home.join(".work")).as_str())),
        "the answer to an ask made from the tree the row is in: {within}"
    );
    // A tree named through a link is written where it really is, which
    // is where a row is walked: held as it was named, the row was hidden
    // by name and the ask drawn (a hand fault, 2026-12-13).
    symlink(home.join(".work"), running.folder.join("work-link")).unwrap();
    let linked = asked_from(
        &running,
        &running.folder.join("work-link"),
        "8b23456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (linked["state"].as_str(), linked["why"].as_str()),
        (Some("refused"), Some(refusal(&home.join(".work")).as_str())),
        "the answer to an ask made from a link to the tree the row is in: {linked}"
    );
    let command = saying(&stored_bash());
    let command: Vec<&str> = command.iter().map(String::as_str).collect();
    put_up(
        &running,
        "8323456789abcdef0123456789abcdef",
        LISTED,
        &command,
    );
    let above = answer(&running, "8323456789abcdef0123456789abcdef");
    assert_eq!(
        (above["state"].as_str(), above["why"].as_str()),
        (Some("refused"), Some(refusal(&folder).as_str())),
        "the answer to an ask made from a tree that holds the home: {above}"
    );
    assert!(!released(&running), "the manager was asked to release");
    let args = release_in(
        &running,
        &beside(&running),
        "8423456789abcdef0123456789abcdef",
        &saying(&stored_bash()),
    )
    .args;
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &home.join(".work/inner/token"),
        ],
    );
}

#[test]
fn a_folder_row_that_holds_the_tree_an_ask_is_made_from_refuses_that_ask_alone() {
    // The row's emptying was laid over the tree, so the command was
    // started in a folder no longer there: after the yes, and after the
    // manager had released, in bubblewrap's words and naming no row.
    let row = ".work/";
    let running = Running::releasing_hiding("asks-steered-holds", &[LISTED], &[row]);
    let home = running.folder.join("home");
    std::fs::create_dir_all(home.join(".work/project")).unwrap();
    let home = std::fs::canonicalize(home).unwrap();
    let refusal = format!(
        "{} holds the tree this ask is made from, which its command would find emptied; ask \
         from a tree outside it",
        of_row(row)
    );
    // A tree named through a link is held where it really is: held as
    // it was named, the row held no such tree and the ask was drawn (a
    // council, 2026-12-13).
    symlink(home.join(".work"), running.folder.join("work-link")).unwrap();
    for (tree, id) in [
        (
            home.join(".work/project"),
            "8523456789abcdef0123456789abcdef",
        ),
        (home.join(".work"), "8623456789abcdef0123456789abcdef"),
        (
            running.folder.join("work-link/project"),
            "8e23456789abcdef0123456789abcdef",
        ),
    ] {
        let answered = asked_from(&running, &tree, id);
        assert_eq!(
            (answered["state"].as_str(), answered["why"].as_str()),
            (Some("refused"), Some(refusal.as_str())),
            "the answer to an ask made from {}, which the row holds: {answered}",
            tree.display()
        );
    }
    assert!(!released(&running), "the manager was asked to release");
    let args = release_in(
        &running,
        &beside(&running),
        "8723456789abcdef0123456789abcdef",
        &saying(&stored_bash()),
    )
    .args;
    let work = home.join(".work");
    holds(
        &args,
        &[
            Path::new("--tmpfs"),
            &work,
            Path::new("--remount-ro"),
            &work,
        ],
    );
}

#[test]
fn a_row_that_cant_be_read_to_its_end_refuses_every_ask() {
    // Any failure to read a row was taken as its naming nothing, and the
    // command ran with the place whole under words that named a cause
    // nothing had established. Links that never end are such a failure.
    let row = ".own-loop/token";
    let running = Running::releasing_hiding("asks-steered-unread", &[LISTED], &[row]);
    symlink(".own-loop", running.folder.join("home/.own-loop")).unwrap();
    let answered = asked_from(
        &running,
        &beside(&running),
        "8823456789abcdef0123456789abcdef",
    );
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(unread(row, "more than 40 links on the way").as_str())
        ),
        "the answer over a row whose links never end: {answered}"
    );
    assert!(!released(&running), "the manager was asked to release");
    // A folder on the way that may not be searched is another such
    // failure, and read as nothing there it ran the command with the
    // place whole (a hand fault, 2026-12-13). The build's account is not
    // root, which searches any folder.
    let row = ".own-shut/token";
    let running = Running::releasing_hiding("asks-steered-shut", &[LISTED], &[row]);
    let shut = running.folder.join("home/.own-shut");
    std::fs::create_dir_all(&shut).unwrap();
    std::fs::write(shut.join("token"), "a token").unwrap();
    let opened = Shut::at(&shut);
    let answered = asked_from(
        &running,
        &beside(&running),
        "8c23456789abcdef0123456789abcdef",
    );
    drop(opened);
    assert_eq!(
        (answered["state"].as_str(), answered["why"].as_str()),
        (
            Some("refused"),
            Some(unread(row, "Permission denied (os error 13)").as_str())
        ),
        "the answer over a row in a folder that may not be searched: {answered}"
    );
    assert!(!released(&running), "the manager was asked to release");
}

#[test]
fn a_row_that_is_a_link_is_hidden_where_it_leads() {
    // bubblewrap won't mount on a link, and the link would still lead to
    // the place: a row that is a link to a folder outside the home, said
    // from the link's own folder with a step up, one to a file there,
    // and one whose target isn't there, which names nothing and is said
    // so. With a step up passed by, the first led nowhere and hid
    // nothing (a hand fault, 2026-12-13). The file is the case's own:
    // the list hides the fixture's, whatever comes of this row.
    let running = Running::releasing_hiding(
        "asks-steered-links",
        &[LISTED],
        &[".own-linked/", ".own-linked-file", ".own-dangling"],
    );
    let home = running.folder.join("home");
    let outside = running.folder.join("outside-folder");
    std::fs::create_dir_all(&outside).unwrap();
    symlink("../outside-folder", home.join(".own-linked")).unwrap();
    std::fs::write(running.folder.join("outside-own-secret"), "a credential").unwrap();
    symlink(
        running.folder.join("outside-own-secret"),
        home.join(".own-linked-file"),
    )
    .unwrap();
    symlink(running.folder.join("no-such"), home.join(".own-dangling")).unwrap();
    let args = release_in(
        &running,
        &beside(&running),
        "8923456789abcdef0123456789abcdef",
        &saying(&stored_bash()),
    )
    .args;
    let folder = std::fs::canonicalize(&running.folder).unwrap();
    let outside = folder.join("outside-folder");
    holds(
        &args,
        &[
            Path::new("--tmpfs"),
            &outside,
            Path::new("--remount-ro"),
            &outside,
        ],
    );
    holds(
        &args,
        &[
            Path::new("--ro-bind"),
            Path::new("/dev/null"),
            &folder.join("outside-own-secret"),
        ],
    );
    let home = folder.join("home");
    for named in [".own-linked", ".own-linked-file", ".own-dangling"] {
        assert!(
            found(&args, &[&home.join(named)]).is_none(),
            "bubblewrap was told to mount on the link {named}: {args:?}"
        );
    }
    let logged = running.logged();
    assert!(
        logged
            .lines()
            .rfind(|line| line.contains("these name nothing that is there"))
            .is_some_and(|line| line.ends_with(": [\".own-dangling\"]")),
        "the journal's last line on rows that name nothing isn't of the dangling link alone: \
         {logged}"
    );
}
