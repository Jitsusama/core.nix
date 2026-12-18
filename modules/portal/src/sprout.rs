//! New work started from the window: `:Sprout WORDS` has `mycelium
//! sprout` asked, as Joel asks it from a terminal, and the window
//! opens the cell it starts once the node holds one (Joel, 10
//! December 2026: the portal gave him no way to sprout a cell, and
//! the command said nothing he could open one by). The command is
//! run by its own words, through no `sh`: what he typed goes as one
//! word after `--`, so nothing in it is read as an option, and the
//! command judges it as it judges a line of his, a link alone or
//! words. It is run from his home folder, whichever cell the window
//! shows, so the same words begin the same way over any cell and on
//! any machine: in a link's repository, else in the place he named,
//! else with no repository (window/finding/sprouting.rs). It was
//! run from the shown cell's folder where that cell ran on this
//! machine, until 11 December 2026: the same line then began in
//! that cell's repository over one cell and was refused for want
//! of one over the next. A zone or a folder of his home said before
//! the words names where, and so does `++in=PLACE` before them for
//! any other folder or place, as the command's `--in` does.
//!
//! The agents daemon is asked first, where one listens (agents.rs),
//! then the node itself on its socket (node.rs), and the command
//! only where neither is there to ask: the daemon tells the node
//! that the window asked and the window's own line says so, where
//! the command tells it of no surface of his, and a start says
//! which it was asked by. Work whose session pi is to draw nothing
//! of is the command's alone to ask, by its own word (draws.rs).
//!
//! The work is asked to need a cloud machine (`--need=cloud`), since
//! the window has no word for a machine: the node weighs how new a
//! room's image is only for work that needs a cloud machine, so a
//! start that named neither a machine nor a need landed on whichever
//! room had room, one of an old image among them, and failed there
//! (2026-12-10). Where no room takes it the node says each machine
//! and why, and the line says that as it says any refusal, but for
//! one: where no machine of the realm is a cloud machine that takes
//! it and none is made for it, which the node says by a code, the
//! work is asked once more with no such need, so it begins on a
//! machine that does take it and the line says which. A machine
//! with no cloud machine and no provider started nothing from the
//! window before, against Joel's word of 11 December 2026 that the
//! portal work well with his work's machines and without them, and
//! the journal is told why the cloud took none.
//!
//! The command answers one line of JSON (`-o json`): that it
//! started, with the machine and the hold it runs under, or why not,
//! in the node's words, which the line under the cell says as they
//! are. A node that says the address its session was present as is
//! taken at its word; one from before it says none, and the cell is
//! found by its session's record, which names the hold (`holder`).
//!
//! One refusal is said in the window's words: that the place he
//! named is none the node knows (`unnamed`). The node's own end on
//! a command of its own to run and read, which is an answer in a
//! terminal and none on a line of his window (Joel, 14 December
//! 2026, named a zone no checkout had and was sent to a list of
//! 2,738 places). The line says the places the node found nearest,
//! where it found any, and that Up has what he typed. A repository
//! named by a host the node doesn't know is refused by the same
//! code, in words that say how one is named, and those are kept;
//! so are the node's of work that named no place.

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::cells::Asks;
use crate::journal::{self, Journal};
use crate::shell::{self, Unanswered};

pub(crate) mod agents;
mod draws;
mod node;

use draws::Draws;
use node::Doors;

/// The node's own command, as Joel's machines have it on their path.
const MYCELIUM: &str = "mycelium";

/// How long the command has to answer. The node answers once a
/// session of the start is present, or once it knows none will be,
/// which a machine that is busy or far takes a while to say.
const ANSWERS: Duration = Duration::from_secs(180);

/// What a line that can't say whether the work started ends by: the
/// command of the window's that shows whether it did, since a cell
/// the node started is listed there once its session is present
/// (a line that says only what went wrong leaves him to guess what
/// to press next).
const LISTED: &str = ":ls lists it once it has";

/// What a refusal's code is where the work has no repository to
/// begin in (mycelium's src/flow.rs, `Code::NeedsFolder`).
const NEEDS_FOLDER: &str = "needs_folder";

/// What the line says of work that has no repository to begin in
/// though a place was named for it.
const UNPLACED: [&str; 2] = [
    "not sprouted: it needs a repository to work in",
    "a //zone or ~/folder before the words names one",
];

/// What a refusal's code is where the place named is none the node
/// knows (mycelium's src/flow.rs, `Code::NoSuchPlace`).
const NO_SUCH_PLACE: &str = "no_such_place";

/// What the line says of a place that names none, before and after
/// the places nearest it: the second is what the line that asks for
/// a place ends by too (modes/placing.rs), the line he typed being
/// in its history.
const UNNAMED: [&str; 2] = [
    "not sprouted: no place here has that name",
    ": and Up has it as typed",
];

/// The most places said to be nearest one that names none: more is
/// a list to read through and no answer.
const NEAREST: usize = 3;

/// What a refusal's code is where no machine of the realm takes the
/// work and none is made for it (mycelium's src/flow.rs,
/// `Code::NoMachine`): the cloud machine the window asked for is
/// what it wants.
const NO_MACHINE: &str = "no_machine";

/// What the parts of such a refusal open by, the node's words
/// after: work so refused is asked once more with no such need, so
/// the line says this only of work refused so twice.
const CLOUDLESS: &str = "not sprouted: no cloud machine takes it";

/// Whether `why` nothing started is that the work has no repository
/// to begin in: where it named no place the window asks for it
/// again with none, rather than have him type the work again.
pub fn unplaced(why: &[String]) -> bool {
    why == UNPLACED.as_slice()
}

/// New work, as he typed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprout {
    /// The work: a link alone, or words, whole as he typed them.
    pub words: String,
    /// The folder or the place `++in=` named, where he named one.
    pub place: Option<String>,
}

/// A session started, held in no window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// The machine it runs on.
    pub machine: String,
    /// The hold it runs under there.
    pub held: String,
    /// The address its session was present as when the node saw it
    /// start, where the node said one.
    pub address: Option<String>,
    /// Which road it was asked by.
    pub by: Road,
}

/// The road new work is asked by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    /// The agents daemon, which tells the node the window asked.
    Agents,
    /// The node itself, on its socket, told that the window asks.
    Node,
    /// The node's own command, which tells it of no surface of his.
    Command,
}

/// What has the node start the work on a cloud machine, one word
/// with its `=` as the place is.
const NEEDS: &str = "--need=cloud";

/// Whether work is asked to need a cloud machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cloud {
    /// It is, as the window first asks all work.
    Needed,
    /// It isn't: the node said no cloud machine takes it.
    Unasked,
}

/// The words after the command's name that ask for `sprout`, of the
/// node the window reads its cells from, on a cloud machine where
/// `cloud` says so, its session one pi draws or draws nothing of
/// as `draws` says.
fn words(asks: Asks, sprout: &Sprout, (cloud, draws): (Cloud, Draws)) -> Vec<String> {
    let socket = asks.socket.map(|socket| ["--socket", socket]);
    let realm = asks.realm.map(|realm| ["--realm", realm]);
    // One word with its `=`, so a place that opens with a dash is
    // the option's value and never an option.
    let place = sprout.place.as_ref().map(|place| format!("--in={place}"));
    let named = socket.into_iter().chain(realm).flatten();
    let needs = (cloud == Cloud::Needed).then_some(NEEDS);
    let asked = named.chain(["sprout", "-o", "json"]).chain(needs);
    let asked = asked.chain(draws.word()).map(str::to_owned);
    let work = ["--".to_owned(), sprout.words.clone()];
    asked.chain(place).chain(work).collect()
}

/// Has the node, which listens at `node`, start new work, held in
/// no window, asked from his home folder, which the command reads
/// as no repository.
///
/// # Errors
///
/// Why nothing is known to have started, in parts for the line under
/// the cell: the node's refusal in its own words, or the window's
/// for a place that names none (`unnamed`), that the command
/// didn't run, or that it hadn't answered in time, which isn't that
/// nothing started.
pub fn start(asks: Asks, node: &Path, sprout: &Sprout) -> Result<Started, Vec<String>> {
    let set = |name: &str| std::env::var_os(name);
    started(asks, Some(node), sprout, Command::new(MYCELIUM), set)
}

/// Has it started as `start` does, by the command `mycelium` runs,
/// what the login's variables hold read through `set`.
fn started(
    asks: Asks,
    node: Option<&Path>,
    sprout: &Sprout,
    mycelium: Command,
    set: impl Fn(&str) -> Option<OsString>,
) -> Result<Started, Vec<String>> {
    let home = std::env::home_dir();
    let door = agents::listens(set("XDG_RUNTIME_DIR"));
    let journal = Journal::login(set(journal::ELSEWHERE));
    let from = home.as_deref();
    let drawn = (sprout, Draws::said(set(draws::SCREEN)));
    let doors = Doors {
        agents: door.as_deref(),
        node,
    };
    by_either(doors, mycelium, &journal, asks, drawn, from)
}

/// Asks for the work on a cloud machine, as `start` does, and once
/// more with no such need where the node says no cloud machine
/// takes it and none is made for it, telling `journal` why.
fn by_either(
    doors: Doors,
    mycelium: Command,
    journal: &Journal,
    asks: Asks,
    (sprout, draws): (&Sprout, Draws),
    from: Option<&Path>,
) -> Result<Started, Vec<String>> {
    let again = twin(&mycelium);
    let needing = (sprout, Cloud::Needed, draws);
    match by_road(doors, mycelium, journal, asks, needing, from) {
        Err(why) if cloudless(&why) => {
            journal.sprouted_with_no_cloud(&why[1..].join(" "));
            let unasked = (sprout, Cloud::Unasked, draws);
            by_road(doors, again, journal, asks, unasked, from)
        }
        answered => answered,
    }
}

/// A command of the program `command` runs and the words it has so
/// far, to ask a second time by.
fn twin(command: &Command) -> Command {
    let mut twin = Command::new(command.get_program());
    twin.args(command.get_args());
    twin
}

/// Whether `why` nothing started is that no cloud machine takes the
/// work and none is made for it.
fn cloudless(why: &[String]) -> bool {
    why.first().is_some_and(|said| said == CLOUDLESS)
}

/// Asks the agents daemon behind `doors` for the work; where it
/// isn't there to ask, the node itself (node.rs); and where that
/// isn't either, or the work's session is one pi draws nothing
/// of, the command `mycelium` runs, telling `journal` which was
/// asked and why.
fn by_road(
    doors: Doors,
    mycelium: Command,
    journal: &Journal,
    asks: Asks,
    sprout: (&Sprout, Cloud, Draws),
    from: Option<&Path>,
) -> Result<Started, Vec<String>> {
    let (work, cloud, draws) = sprout;
    let daemon = match draws {
        Draws::Pi => agents::ask(doors.agents, asks, (work, cloud), agents::ANSWERS),
        Draws::Nothing => agents::Asked::Absent(draws::UNASKED.to_owned()),
    };
    match daemon {
        agents::Asked::Answered(answered) => answered,
        agents::Asked::Absent(why) => match node::asked(doors.node, sprout, journal, why) {
            Ok(answered) => answered,
            Err(why) => {
                journal.sprouted_by_command(&why);
                asked(mycelium, asks, sprout, from, ANSWERS)
            }
        },
    }
}

/// Asks as `start` does of the command `mycelium` runs, which has
/// `within` to answer, for the work on a cloud machine or with no
/// such need.
fn asked(
    mut mycelium: Command,
    asks: Asks,
    (sprout, cloud, draws): (&Sprout, Cloud, Draws),
    from: Option<&Path>,
    within: Duration,
) -> Result<Started, Vec<String>> {
    mycelium.args(words(asks, sprout, (cloud, draws)));
    // A folder that has gone since the node said it would stop the
    // command running at all, and say nothing of why.
    if let Some(folder) = from.filter(|folder| folder.is_dir()) {
        mycelium.current_dir(folder);
    }
    let said = shell::answered(mycelium, within).map_err(|unanswered| match unanswered {
        Unanswered::Unrun(why) => unsprouted(&format!("{MYCELIUM} didn't run: {why}")),
        Unanswered::Late => vec![
            format!("{MYCELIUM} hasn't answered in {} s", within.as_secs()),
            "the sprout may have started all the same".to_owned(),
            LISTED.to_owned(),
        ],
    })?;
    let (answered, erred) = (
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr),
    );
    answer(&answered, &erred, sprout.place.as_deref())
}

/// The line's parts for a sprout that didn't start, and why.
fn unsprouted(why: &str) -> Vec<String> {
    vec!["not sprouted".to_owned(), one_line(why).into_owned()]
}

/// Whether `place` names a repository by its host, as
/// `github:owner/name` does and no zone or folder of his: the node
/// reads one so by its colon (mycelium's src/sprout.rs).
fn hosted(place: &str) -> bool {
    place.contains(':')
}

/// The line's parts for a place that names none the node knows:
/// that, the places the node says are `nearest` it where it says
/// any, each on one line, and that the line he typed is kept.
fn unnamed(nearest: &Value) -> Vec<String> {
    // A node from before it said which are near says none, and a
    // name that is no words names nothing.
    let said = nearest.as_array().map(Vec::as_slice).unwrap_or_default();
    let named = said.iter().filter_map(Value::as_str);
    let named = named.map(|name| one_line(name).trim().to_owned());
    let named = named.filter(|name| !name.is_empty()).take(NEAREST);
    let named: Vec<String> = named.collect();
    let [unnamed, kept] = UNNAMED.map(str::to_owned);
    if named.is_empty() {
        return vec![unnamed, kept];
    }
    vec![unnamed, format!("the nearest: {}", named.join(", ")), kept]
}

/// What the command's answer says: the last line it wrote that is
/// JSON, as the node answers a sprout, else the first thing it wrote
/// of what went wrong. A refusal is said in the node's words, but
/// for one that wants a place and one of the zone or folder `place`
/// that names none.
fn answer(answered: &str, erred: &str, place: Option<&str>) -> Result<Started, Vec<String>> {
    let read = |line: &str| serde_json::from_str::<Value>(line).ok();
    let Some(said) = answered.lines().rev().find_map(read) else {
        let wrote = erred.lines().map(str::trim).find(|line| !line.is_empty());
        return Err(unsprouted(wrote.unwrap_or("mycelium said nothing")));
    };
    if let Some(begun) = begun(&said["Ok"]["Started"], Road::Command) {
        return Ok(begun);
    }
    let plainly = || said["Err"].as_str().map(unsprouted);
    let why = judged(&said["Refused"], place).or_else(plainly);
    Err(why.unwrap_or_else(|| unsprouted("the node answered no start")))
}

/// The start a node's `Started` says, asked `by` that road, which
/// is one only where it names the hold it runs under.
fn begun(started: &Value, by: Road) -> Option<Started> {
    let text = |field: &str| {
        let said = started[field].as_str().map(one_line)?;
        Some(said.trim().to_owned()).filter(|said| !said.is_empty())
    };
    // An address is letters and figures, and is read as one only
    // where it is: it's typed back at a command line.
    let lettered = |word: &String| word.bytes().all(|byte| byte.is_ascii_alphanumeric());
    Some(Started {
        held: text("held")?,
        machine: text("machine").unwrap_or_default(),
        address: text("address").filter(lettered),
        by,
    })
}

/// The line's parts for what a node's `Refused` says of work asked
/// into `place`: the window's words for one that wants a place and
/// for a zone or folder that names none, else the node's own, and
/// none where it says no why. One for want of a cloud machine is
/// the node's own after the words work is asked again by.
fn judged(refused: &Value, place: Option<&str>) -> Option<Vec<String>> {
    if refused["code"].as_str() == Some(NEEDS_FOLDER) {
        return Some(UNPLACED.map(str::to_owned).to_vec());
    }
    if refused["code"].as_str() == Some(NO_MACHINE) {
        let why = refused["why"].as_str().unwrap_or_default();
        return Some(vec![CLOUDLESS.to_owned(), one_line(why).into_owned()]);
    }
    let named = place.is_some_and(|place| !hosted(place));
    if named && refused["code"].as_str() == Some(NO_SUCH_PLACE) {
        return Some(unnamed(&refused["nearest"]));
    }
    refused["why"].as_str().map(unsprouted)
}

/// The session that holds what was started, by the id the node keys
/// it by, among its sessions as it lists them with each one's hold
/// and machine (`node::holds`). A hold's name is its machine's own,
/// so it is the session that says that hold on the machine the
/// start named: one that says it on another machine is another's,
/// and the window's keys are never given to it.
pub fn holder(sessions: &[Value], started: &Started) -> Option<String> {
    let said = |session: &Value, field: &str| {
        let said = session.get(field).and_then(Value::as_str);
        said.unwrap_or_default().to_owned()
    };
    let holds = |session: &&Value| {
        said(session, "held") == started.held && said(session, "machine") == started.machine
    };
    // A start that names no hold is held by no session that says none.
    let named = !started.held.is_empty();
    let one = sessions.iter().find(holds).filter(|_| named)?;
    let key = said(one, "key");
    let id = key.strip_prefix("session:").filter(|id| !id.is_empty());
    id.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use test_pace::Timed;

    use super::*;
    use crate::cells::tests::work;
    use crate::shell::tests::stand_in;

    /// Work asked with no place said, for the cases here and
    /// those of asking the agents daemon.
    pub(super) fn mend() -> Sprout {
        Sprout {
            words: "mend the gate's hinge".to_owned(),
            place: None,
        }
    }

    /// The words that ask for work as the window first asks all
    /// work: on a cloud machine.
    fn words(asks: Asks, sprout: &Sprout) -> Vec<String> {
        super::words(asks, sprout, (Cloud::Needed, Draws::Pi))
    }

    /// Asks either road for work so, its session one pi draws.
    pub(super) fn by_either(
        door: Option<&Path>,
        mycelium: Command,
        journal: &Journal,
        asks: Asks,
        sprout: &Sprout,
        from: Option<&Path>,
    ) -> Result<Started, Vec<String>> {
        let doors = Doors::daemon(door);
        super::by_either(doors, mycelium, journal, asks, (sprout, Draws::Pi), from)
    }

    /// Asks the command for work so.
    fn asked(
        mycelium: Command,
        asks: Asks,
        sprout: &Sprout,
        from: Option<&Path>,
        within: Duration,
    ) -> Result<Started, Vec<String>> {
        super::asked(
            mycelium,
            asks,
            (sprout, Cloud::Needed, Draws::Pi),
            from,
            within,
        )
    }

    /// What an answer says of work asked into a zone.
    fn answer(answered: &str, erred: &str) -> Result<Started, Vec<String>> {
        super::answer(answered, erred, Some("//strait/scm/modreef"))
    }

    fn gate() -> Started {
        Started {
            machine: "kestrel".to_owned(),
            held: "fc4a5671".to_owned(),
            address: None,
            by: Road::Command,
        }
    }

    #[test]
    fn what_he_typed_goes_as_one_word_after_the_options_end() {
        assert_eq!(
            words(work(), &mend()),
            [
                "--realm",
                "work",
                "sprout",
                "-o",
                "json",
                "--need=cloud",
                "--",
                "mend the gate's hinge"
            ]
        );
        // Words that open with a dash are the work all the same, and
        // a place that does is the option's value.
        let asks = Asks {
            realm: None,
            socket: Some("/run/user/1000/mycelium/work.sock"),
        };
        let dashed = Sprout {
            words: "--join the two halves".to_owned(),
            place: Some("-odd".to_owned()),
        };
        assert_eq!(
            words(asks, &dashed),
            [
                "--socket",
                "/run/user/1000/mycelium/work.sock",
                "sprout",
                "-o",
                "json",
                "--need=cloud",
                "--in=-odd",
                "--",
                "--join the two halves"
            ]
        );
    }

    #[test]
    fn the_command_is_run_with_those_words_from_the_cell_s_folder() {
        // It answers that it started only where every word reached it
        // as its own and it stands in the folder named.
        let folder = std::env::temp_dir();
        let stands = folder.canonicalize().expect("the folder is there");
        let reads = format!(
            "[ \"$0 $1 $2 $3 $4 $5 $6\" = '--realm work sprout -o json --need=cloud --' ] \
             && [ \"$7\" = \"mend the gate's hinge\" ] && [ \"$(pwd -P)\" = '{}' ] \
             && echo '{{\"Ok\":{{\"Started\":{{\"machine\":\"kestrel\",\
             \"held\":\"fc4a5671\"}}}}}}'",
            stands.display()
        );
        let brief = Duration::from_secs(20);
        let started = asked(stand_in(&reads), work(), &mend(), Some(&folder), brief);
        assert_eq!(started, Ok(gate()));
        // Asked from nowhere it stands where the portal does, and
        // from a folder that has gone too, which stops nothing.
        let elsewhere = asked(stand_in(&reads), work(), &mend(), None, brief);
        let gone = Path::new("/no/such/folder/as/this");
        let lost = asked(stand_in(&reads), work(), &mend(), Some(gone), brief);
        let nothing = Err(unsprouted("mycelium said nothing"));
        if std::env::current_dir().ok() == Some(stands) {
            assert_eq!((elsewhere, lost), (Ok(gate()), Ok(gate())));
        } else {
            assert_eq!((elsewhere, lost), (nothing.clone(), nothing));
        }
    }

    #[test]
    fn a_command_that_is_absent_or_silent_is_said_and_never_waited_on() {
        let absent = Command::new("no-such-program-as-this");
        let brief = Duration::from_secs(20);
        let unrun = asked(absent, work(), &mend(), None, brief).expect_err("nothing ran");
        assert_eq!(unrun[0], "not sprouted");
        assert!(
            unrun[1].starts_with("mycelium didn't run: "),
            "not why: {unrun:?}"
        );
        let never = Duration::from_secs(30);
        let begun = Timed::start().short_of(never);
        let short = Duration::from_millis(60);
        let silent = asked(stand_in("exec sleep 30"), work(), &mend(), None, short);
        let soon = Duration::from_secs(5);
        assert!(
            begun.within(soon),
            "a command that never answered was waited on: it {}",
            begun.said(soon)
        );
        assert_eq!(
            silent,
            Err(vec![
                "mycelium hasn't answered in 0 s".to_owned(),
                "the sprout may have started all the same".to_owned(),
                ":ls lists it once it has".to_owned(),
            ]),
            "a line that says the work may have started ends by naming what shows \
             whether it did, from where he sits"
        );
    }

    #[test]
    fn a_start_is_read_from_the_last_line_of_json_with_its_address_where_said() {
        let said = "{\"Ok\":{\"Started\":{\"machine\":\"kestrel\",\"held\":\"fc4a5671\",\
                    \"folder\":\"/home/joel/src/core.nix\",\"attach\":[\"mycelium\"]}}}\n";
        assert_eq!(answer(said, ""), Ok(gate()));
        // What it wrote aside is no part of the answer.
        assert_eq!(
            answer(said, "mycelium sprout: began it there\n"),
            Ok(gate())
        );
        let present = said.replace("\"held\"", "\"address\":\"GATE02\",\"held\"");
        let named = Started {
            address: Some("GATE02".to_owned()),
            ..gate()
        };
        // Nor is a line before it, though it be JSON: the last is.
        let before = format!("{{\"note\":\"it began\"}}\nnot json\n{present}");
        assert_eq!(answer(&before, ""), Ok(named));
        // An address that isn't one is no name to open a cell by.
        let odd = said.replace("\"held\"", "\"address\":\"--realm x\",\"held\"");
        assert_eq!(answer(&odd, ""), Ok(gate()));
        // Nor is a start with no hold a start.
        let unheld = said.replace("fc4a5671", " ");
        assert_eq!(
            answer(&unheld, ""),
            Err(unsprouted("the node answered no start"))
        );
    }

    #[test]
    fn a_refusal_is_said_in_the_node_s_words_and_a_folder_wanted_in_the_portal_s() {
        let refused = "{\"Refused\":{\"code\":\"not_here\",\
                       \"why\":\"/home/joel/gone isn't a folder here\"}}";
        assert_eq!(
            answer(refused, ""),
            Err(unsprouted("/home/joel/gone isn't a folder here"))
        );
        let erred = "{\"Err\":\"kestrel is over its room\\nfor now\"}";
        assert_eq!(
            answer(erred, ""),
            Err(unsprouted("kestrel is over its room for now"))
        );
        let unplaced = "{\"Refused\":{\"code\":\"needs_folder\",\"why\":\"it needs a \
                        repository to work in: say which, as `mycelium sprout --in`\"}}";
        let why = answer(unplaced, "").expect_err("it has nowhere to begin");
        assert_eq!(
            why,
            [
                "not sprouted: it needs a repository to work in",
                "a //zone or ~/folder before the words names one"
            ]
        );
        // That one alone is mended by naming a place.
        assert!(super::unplaced(&why), "{why:?} isn't for want of a place");
        let over = unsprouted("kestrel is over its room for now");
        assert!(!super::unplaced(&over), "{over:?} is for want of a place");
        // With no line of JSON, the first thing it wrote aside is why.
        let wrote = "\n  error: no node answers at /run/x.sock\nmore\n";
        assert_eq!(
            answer("not json\n", wrote),
            Err(unsprouted("error: no node answers at /run/x.sock"))
        );
        assert_eq!(answer("", ""), Err(unsprouted("mycelium said nothing")));
    }

    #[test]
    fn a_place_that_names_none_is_said_with_the_nearest_and_no_command_to_type() {
        let refusal = |nearest: &[&str]| {
            let why = "no checkout or zone here is named //strait/scm/modreef: `mycelium places` \
                       lists them";
            json!({"Refused": {"code": "no_such_place", "why": why, "nearest": nearest}})
                .to_string()
        };
        let none = answer(&refusal(&[]), "").expect_err("no place is named so");
        let unnamed = "not sprouted: no place here has that name";
        let kept = ": and Up has it as typed";
        assert_eq!(none, [unnamed, kept], "with none near it");
        // One refused by a node from before it said which are near.
        let older = "{\"Refused\":{\"code\":\"no_such_place\",\"why\":\"none is named so\"}}";
        let older = answer(older, "").expect_err("no place is named so");
        assert_eq!(older, [unnamed, kept], "with no word of what is near");
        let near = [
            "//strait/reef",
            " //atoll/reef\nflat ",
            "",
            "//deep/reef",
            "//x/reef",
        ];
        let near = answer(&refusal(&near), "").expect_err("no place is named so");
        let nearest = "the nearest: //strait/reef, //atoll/reef flat, //deep/reef";
        assert_eq!(
            near,
            [unnamed, nearest, kept],
            "three at most, each on a line"
        );
        let typed = |why: &[String]| why.iter().any(|part| part.contains("mycelium"));
        assert!(!typed(&none) && !typed(&near), "a command he is to type");
        // It is no want of a place, which the window asks him for.
        assert!(!super::unplaced(&none), "{none:?} is for want of a place");
    }

    #[test]
    fn a_host_no_node_knows_and_work_that_named_no_place_are_told_in_the_node_s_words() {
        // The same code refuses a repository named by a host no
        // node knows, in words that say how one is named.
        let why = "gh in gh:joel/reef is no host and no forge this node knows: name the \
                   repository by its host, as `<host>:<owner>/<repo>`, or its folder";
        let refused = json!({"Refused": {"code": "no_such_place", "why": why}});
        let script = format!("echo '{refused}'");
        let into = |place: Option<&str>| {
            let place = place.map(str::to_owned);
            let sprout = Sprout { place, ..mend() };
            let brief = Duration::from_secs(20);
            asked(stand_in(&script), work(), &sprout, None, brief).expect_err("it was refused")
        };
        let hosted = into(Some("gh:joel/reef"));
        assert_eq!(hosted, unsprouted(why), "how a repository is named");
        assert_eq!(into(None), unsprouted(why), "of work that named no place");
        let zone = into(Some("//strait/scm/modreef"));
        assert_eq!(zone[0], UNNAMED[0], "of a zone that names none");
    }

    #[test]
    fn the_session_that_holds_a_start_is_the_one_whose_record_names_its_hold() {
        let sessions = [
            json!({"key": "session:s1", "held": "0a0a0a0a", "machine": "kestrel"}),
            json!({"key": "session:s2", "held": "fc4a5671", "machine": "kestrel"}),
            json!({"key": "session:s3", "machine": "kestrel"}),
        ];
        assert_eq!(holder(&sessions, &gate()), Some("s2".to_owned()));
        assert_eq!(holder(&sessions[..1], &gate()), None);
        // A hold's name is its machine's own: of two that say it, the
        // one on the machine the start named, and with none there,
        // none, though one alone says it.
        let twice = [
            json!({"key": "session:r1", "held": "fc4a5671", "machine": "room-1"}),
            json!({"key": "session:s2", "held": "fc4a5671", "machine": "kestrel"}),
        ];
        assert_eq!(holder(&twice, &gate()), Some("s2".to_owned()));
        let far = Started {
            machine: "room-2".to_owned(),
            ..gate()
        };
        assert_eq!(holder(&twice, &far), None);
        assert_eq!(holder(&twice[..1], &gate()), None);
        // A session that says no hold holds no start that names none.
        let unheld = Started {
            held: String::new(),
            ..gate()
        };
        assert_eq!(holder(&sessions, &unheld), None);
        // Nor is a record with no session's key one to open.
        let unkeyed = [json!({"key": "cell:GATE01", "held": "fc4a5671", "machine": "kestrel"})];
        assert_eq!(holder(&unkeyed, &gate()), None);
        let unnamed = [json!({"key": "session:", "held": "fc4a5671", "machine": "kestrel"})];
        assert_eq!(holder(&unnamed, &gate()), None);
    }
}
