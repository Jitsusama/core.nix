//! Asking the running desktop what the launcher shows, and to do what it
//! offers, through Quickshell's `qs ipc call launcher show`, `names`,
//! `found` and `doing`, as pi-ask's tool asks it for the catalogue.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

/// How the launcher joins a path's steps (Launcher.qml's catalogueStep), a
/// letter no name holds.
pub const STEP: &str = "\u{203a}";

/// How long the desktop has to answer before it's taken as silent: a walk
/// of a place takes milliseconds, and qs itself a hundred or so.
const PATIENCE: Duration = Duration::from_secs(5);

/// How often a call still running is looked at while it's waited for.
const LOOK_AGAIN: Duration = Duration::from_millis(10);

/// What the desktop answered.
#[derive(Debug, PartialEq)]
pub enum Answer {
    /// What a place or a row shows, as launcher/Showing.js shapes it, or
    /// what came of doing it.
    Shown(Value),
    /// A step named nothing: the step, the names it might have meant, the
    /// names of the steps before it, and whether what it was looked among
    /// is still being read, as a joined network's Speed is made only once
    /// wifid has said its detail.
    Missing {
        step: String,
        near: Vec<String>,
        within: Vec<String>,
        reading: bool,
    },
}

impl Answer {
    /// Whether the desktop said what it shows, or looked among, is still
    /// being read.
    fn reading(&self) -> bool {
        match self {
            Answer::Shown(shown) => still_reading(shown),
            Answer::Missing { reading, .. } => *reading,
        }
    }
}

/// How long what a place shows may still be reading once it's first asked:
/// a provider asks its daemon only when it's seen, as Machine does, so a
/// place asked cold is read only from the terminal's first ask on. It's
/// longer than a Wi-Fi card's look across every band takes, which was 7.3 s
/// in the desktop's VM, since Wi-Fi asked cold lists only what a look it
/// starts hears; what's read sooner is said sooner, and a provider says
/// it's reading only while an answer is coming.
const SETTLING: Duration = Duration::from_secs(10);

/// How long between asking again while it settles.
const ASK_AGAIN: Duration = Duration::from_millis(150);

/// Asks as `show` does, again while the desktop says what it shows is still
/// being read (`reading`, a provider's daemon not yet answered), until it's
/// read or `SETTLING` has passed, when it says what it has. A fact that's
/// simply unknown never waits, since only the desktop knows whether it's coming,
/// and a step missed among rows still being read is asked again the same way.
pub fn settled(qs: &str, steps: &[String], drawers: bool) -> Result<Answer, String> {
    settling(|| show(qs, steps, drawers), SETTLING, ASK_AGAIN)
}

/// How long what typing finds may still be coming once it's first asked:
/// a collection searched by a daemon is answered in milliseconds, and an
/// open launcher, which is asked nothing, is seldom open longer. Shorter
/// than a place's, and asked again less often (`FOUND_AGAIN`), since each
/// ask is a whole search on the desktop's own thread, where a place's is
/// a walk of its rows.
const FOUND_SETTLING: Duration = Duration::from_secs(3);

/// How long between asking what typing finds again while it settles.
const FOUND_AGAIN: Duration = Duration::from_millis(300);

/// Asks what typing `words` at the top of the launcher finds, with the
/// launcher left shut (Launcher.qml's foundToTerminal), again while an
/// answer to a collection's search is coming, a provider of a row found
/// is still reading it, or the launcher is open, when nothing is asked
/// of it; as `settled` asks a place, within `FOUND_SETTLING`.
pub fn found(qs: &str, words: &str) -> Result<Answer, String> {
    settling(|| call(qs, "found", words), FOUND_SETTLING, FOUND_AGAIN)
}

/// Asks again, `again` apart, while the desktop says its answer is still
/// being read, until it's read or `within` has passed.
fn settling(
    ask: impl Fn() -> Result<Answer, String>,
    within: Duration,
    again: Duration,
) -> Result<Answer, String> {
    let began = Instant::now();
    loop {
        let answer = ask()?;
        if !answer.reading() || began.elapsed() >= within {
            return Ok(answer);
        }
        thread::sleep(again);
    }
}

/// Whether the desktop said what it shows is still being read.
pub fn still_reading(shown: &Value) -> bool {
    shown.get("reading").and_then(Value::as_bool) == Some(true)
}

/// Asks the desktop through `qs` what the steps show, with each row's drawer
/// where `drawers` asks, since the desktop builds them only then. An error is
/// the desktop not answering, with what qs said where it said anything.
pub fn show(qs: &str, steps: &[String], drawers: bool) -> Result<Answer, String> {
    call(qs, if drawers { "drawers" } else { "show" }, &path(steps))
}

/// Asks the desktop what the steps hold for their names alone, as completion
/// wants them, so nothing is read for figures a Tab never shows.
pub fn names(qs: &str, steps: &[String]) -> Result<Answer, String> {
    call(qs, "names", &path(steps))
}

/// Asks the desktop through `qs` to do what the steps name, with the words
/// an act asks for, and past its question once the terminal's sure. It
/// answers with what it asks first (`asks`, with the steady ids of the
/// rows it asked about, `path`), the words an act takes (`takes`), or that
/// it's done. Given a `path`, the desktop walks those ids rather than the
/// names, so a y does the row it was asked about even where rows moved
/// since, or nothing.
pub fn doing(
    qs: &str,
    steps: &[String],
    path: &[String],
    words: &str,
    sure: bool,
) -> Result<Answer, String> {
    call(qs, "doing", &asked(steps, path, words, sure))
}

/// What `doing` is given, as JSON, which is never empty as qs needs.
pub fn asked(steps: &[String], path: &[String], words: &str, sure: bool) -> String {
    serde_json::json!({ "steps": steps, "path": path, "words": words, "sure": sure }).to_string()
}

fn call(qs: &str, function: &str, argument: &str) -> Result<Answer, String> {
    let mut child = Command::new(qs)
        // After `--`, since `show` is also qs ipc's own command, which
        // takes no argument, and qs reads the call as it otherwise.
        .args(["ipc", "call", "--", "launcher", function, argument])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let began = Instant::now();
    // The answer and qs's own words are each read as they come, so one
    // longer than a pipe holds never stops qs writing it.
    let stdout = child.stdout.take().ok_or_else(String::new)?;
    let stderr = child.stderr.take().ok_or_else(String::new)?;
    let reading = read_apart(stdout);
    let hearing = read_apart(stderr);
    loop {
        if child
            .try_wait()
            .map_err(|error| error.to_string())?
            .is_some()
        {
            break;
        }
        if began.elapsed() > PATIENCE {
            let _ = child.kill();
            let _ = child.wait();
            return Err(String::new());
        }
        thread::sleep(LOOK_AGAIN);
    }
    let printed = reading.join().unwrap_or_default();
    let said = hearing.join().unwrap_or_default();
    answer_of(&printed).ok_or_else(|| {
        plain(if said.trim().is_empty() {
            &printed
        } else {
            &said
        })
    })
}

/// Reads all a pipe says, on a thread of its own.
fn read_apart(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut said = String::new();
        let _ = pipe.read_to_string(&mut said);
        said
    })
}

/// The path the desktop is asked, each step after the mark that joins them:
/// qs takes no empty argument, so home is the mark alone.
pub fn path(steps: &[String]) -> String {
    if steps.is_empty() {
        return STEP.to_string();
    }
    let mut path = String::new();
    for step in steps {
        path.push_str(STEP);
        path.push_str(step);
    }
    path
}

/// What the desktop's printed answer says, or None where it isn't one:
/// Quickshell's qs prints a failed call's error on stdout, in colour, and
/// still exits 0, so anything that isn't a JSON object is the desktop not
/// answering.
pub fn answer_of(printed: &str) -> Option<Answer> {
    let value: Value = serde_json::from_str(printed.trim()).ok()?;
    if !value.is_object() {
        return None;
    }
    if let Some(step) = value.get("missing").and_then(Value::as_str) {
        return Some(Answer::Missing {
            step: step.to_string(),
            near: strings(value.get("near")),
            within: strings(value.get("in")),
            reading: value.get("reading").and_then(Value::as_bool) == Some(true),
        });
    }
    Some(Answer::Shown(value))
}

/// A JSON list's strings, or none.
pub fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|all| {
            all.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// What qs said, its colours taken away and its lines joined.
fn plain(said: &str) -> String {
    let mut out = String::new();
    let mut escaped = false;
    for letter in said.chars() {
        if escaped {
            escaped = !letter.is_ascii_alphabetic();
        } else if letter == '\u{1b}' {
            escaped = true;
        } else {
            out.push(letter);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a stand-in's process takes to start and answer, at most.
    const LEEWAY: Duration = Duration::from_millis(500);

    #[test]
    fn a_place_still_reading_is_asked_again_only_until_its_time_is_up() {
        let began = Instant::now();
        let answer = settled(&stand_in::qs("reading"), &[], false).expect("the stand-in answers");
        let took = began.elapsed();
        assert!(matches!(&answer, Answer::Shown(shown) if still_reading(shown)));
        assert!(took >= SETTLING, "it gave up after {took:?}");
        assert!(
            took < SETTLING + ASK_AGAIN + LEEWAY,
            "it asked for {took:?}"
        );
    }

    #[test]
    fn a_step_missed_among_rows_still_reading_is_asked_again_until_its_time_is_up() {
        let began = Instant::now();
        let answer =
            settled(&stand_in::qs("missed-reading"), &[], false).expect("the stand-in answers");
        let took = began.elapsed();
        assert!(matches!(answer, Answer::Missing { reading: true, .. }));
        assert!(took >= SETTLING, "it gave up after {took:?}");
        assert!(
            took < SETTLING + ASK_AGAIN + LEEWAY,
            "it asked for {took:?}"
        );
    }

    #[test]
    fn a_step_missed_among_rows_read_is_said_at_once() {
        let began = Instant::now();
        let answer = settled(&stand_in::qs("missed"), &[], false).expect("the stand-in answers");
        assert!(matches!(answer, Answer::Missing { reading: false, .. }));
        assert!(
            began.elapsed() < ASK_AGAIN + LEEWAY,
            "it waited {:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_place_read_is_said_from_its_first_answer() {
        let began = Instant::now();
        let answer = settled(&stand_in::qs("read"), &[], false).expect("the stand-in answers");
        assert!(matches!(&answer, Answer::Shown(shown) if !still_reading(shown)));
        assert!(
            began.elapsed() < ASK_AGAIN + LEEWAY,
            "it waited {:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_find_whose_answer_is_coming_is_asked_again_at_its_own_pace_until_its_time_is_up() {
        let began = Instant::now();
        let answer = found(&stand_in::qs("found-reading"), "tada").expect("the stand-in answers");
        let took = began.elapsed();
        assert!(
            matches!(&answer, Answer::Shown(shown) if still_reading(shown)),
            "its time up, it gave something other than the answer still coming"
        );
        assert!(took >= FOUND_SETTLING, "it gave up after {took:?}");
        assert!(
            took < FOUND_SETTLING + FOUND_AGAIN + LEEWAY,
            "it asked for {took:?}"
        );
        // Each ask is a whole search on the desktop's own thread, so it's
        // asked again, and no oftener than its own pace allows.
        let asks = stand_in::times("found-reading");
        let most = usize::try_from(FOUND_SETTLING.as_millis() / FOUND_AGAIN.as_millis())
            .map_or(usize::MAX, |whole| whole + 2);
        assert!((2..=most).contains(&asks), "it asked {asks} times");
    }

    #[test]
    fn a_find_is_said_from_the_first_answer_that_has_come() {
        let began = Instant::now();
        let answer = found(&stand_in::qs(stand_in::COMING), "tada").expect("the stand-in answers");
        let Answer::Shown(shown) = &answer else {
            panic!("a find answered with no rows to show");
        };
        assert!(
            !still_reading(shown),
            "it stopped at an answer still coming"
        );
        assert_eq!(shown["rows"].as_array().map(Vec::len), Some(1));
        assert!(
            began.elapsed() < FOUND_AGAIN + LEEWAY + LEEWAY,
            "it waited {:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_place_is_still_reading_only_where_the_desktop_says_so() {
        let read = serde_json::json!({"reading": false,
            "rows": [{"name": "Disk", "side": null}]});
        assert!(!still_reading(&read));
        assert!(!still_reading(&serde_json::json!({"rows": []})));
        assert!(still_reading(
            &serde_json::json!({"reading": true, "rows": []})
        ));
    }

    #[test]
    fn home_is_asked_as_the_mark_alone_and_a_place_after_it() {
        assert_eq!(path(&[]), "\u{203a}");
        assert_eq!(
            path(&["machine".to_string(), "disk".to_string()]),
            "\u{203a}machine\u{203a}disk"
        );
    }

    #[test]
    fn what_to_do_is_asked_as_json() {
        let steps = ["machine".to_string(), "power".to_string()];
        assert_eq!(
            asked(&steps, &[], "", false),
            r#"{"path":[],"steps":["machine","power"],"sure":false,"words":""}"#
        );
        let path = [
            "category:computer".to_string(),
            "category:power".to_string(),
        ];
        assert_eq!(
            asked(&steps, &path, "", true),
            concat!(
                r#"{"path":["category:computer","category:power"],"#,
                r#""steps":["machine","power"],"sure":true,"words":""}"#
            )
        );
    }

    #[test]
    fn a_place_is_shown() {
        let answer = answer_of(r#"{"in":["Machine"],"path":["category:computer"],"rows":[]}"#);
        assert!(matches!(answer, Some(Answer::Shown(_))));
    }

    #[test]
    fn a_step_naming_nothing_says_what_it_might_have_meant() {
        let answer = answer_of(r#"{"missing":"mahcine","near":["Machine"],"in":[]}"#);
        assert_eq!(
            answer,
            Some(Answer::Missing {
                step: "mahcine".to_string(),
                near: vec!["Machine".to_string()],
                within: vec![],
                reading: false,
            })
        );
    }

    #[test]
    fn qs_saying_it_failed_is_no_answer() {
        assert_eq!(
            answer_of("\u{1b}[31mERROR\u{1b}[0m: no running instance"),
            None
        );
        assert_eq!(answer_of("[]"), None);
        assert_eq!(answer_of(""), None);
    }

    #[test]
    fn what_qs_said_is_said_plainly() {
        assert_eq!(
            plain("\u{1b}[31mERROR\u{1b}[0m:  no\n running"),
            "ERROR: no running"
        );
    }
}

/// Stand-ins for qs, each a script giving one answer whatever it's asked,
/// so what the program does with an answer is tested without a desktop.
#[cfg(test)]
pub mod stand_in {
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;
    use std::{env, fs, process};

    /// Each stand-in's name and the answer it prints.
    const ANSWERS: [(&str, &str); 16] = [
        (
            "missed-reading",
            r#"{"missing":"speed","near":[],"in":["Network","Office"],"reading":true}"#,
        ),
        (
            "missed",
            r#"{"missing":"speed","near":[],"in":["Network","Office"],"reading":false}"#,
        ),
        (
            "reading",
            r#"{"reading":true,"in":[],"path":[],"row":null,"rows":[]}"#,
        ),
        (
            "read",
            r#"{"reading":false,"in":[],"path":[],"row":null,"rows":[]}"#,
        ),
        (
            "found",
            r#"{"reading":false,"found":"reviews","in":[],"path":[],"row":null,"acts":[],
                "rows":[{"id":"caught:jsama/tern#12","name":"Review asked on jsama/tern#12",
                "kind":"thing","holds":false,"side":"asked on GitHub"}]}"#,
        ),
        // What it says of a launcher that's open, asked what typing finds.
        (
            "found-open",
            r#"{"reading":false,"open":true,"found":"reviews","in":[],"path":[],"row":null,
                "rows":[],"acts":[]}"#,
        ),
        // What it says once it's waited for and a collection's answer
        // still hasn't come, with nothing else found and with a row.
        (
            "found-awaiting",
            r#"{"reading":false,"awaits":["Emoji","Quests"],"found":"tada","in":[],
                "path":[],"row":null,"rows":[],"acts":[]}"#,
        ),
        (
            "found-short",
            r#"{"reading":false,"awaits":["Emoji"],"found":"tada","in":[],"path":[],
                "row":null,"acts":[],"rows":[{"id":"a","name":"A","kind":"thing",
                "holds":false}]}"#,
        ),
        // What it says of a find while an answer is coming, however often
        // it's asked: only the case counting those asks runs it.
        (
            "found-reading",
            r#"{"reading":true,"awaits":["Notices"],"found":"tada","in":[],"path":[],
                "row":null,"rows":[],"acts":[]}"#,
        ),
        // One only the case of what qs is asked runs, so no other case's
        // asking is read for its own.
        (
            "found-asked",
            r#"{"reading":false,"found":"review tern","in":[],"path":[],"row":null,"acts":[],
                "rows":[{"id":"a","name":"A","kind":"thing","holds":false}]}"#,
        ),
        ("failed", r#"{"failed":true}"#),
        ("unopened", r#"{"unopened":true,"in":["Passwords"]}"#),
        (
            "refused",
            r#"{"refused":"not without your own key press","in":["Asks","Kiln","Yes"]}"#,
        ),
        (
            "unavailable",
            r#"{"unavailable":"no answer","in":["Network","Whimbrel","Join"]}"#,
        ),
        ("done", r#"{"done":true,"in":["Programs","Godwit"]}"#),
        (
            "strange",
            r#"{"withheld":"a word from a newer desktop","in":["Asks"]}"#,
        ),
    ];

    /// The stand-in giving the answer `name` names, to run as qs.
    pub fn qs(name: &str) -> String {
        written().join(name).to_string_lossy().into_owned()
    }

    /// What the stand-in `name` was last run with, a bar after each
    /// argument: each writes it beside itself, so a case can hold what
    /// was asked of qs, and which words were one argument.
    pub fn asked(name: &str) -> String {
        fs::read_to_string(written().join(format!("{name}.asked")))
            .unwrap_or_default()
            .trim_end()
            .to_string()
    }

    /// How many times the stand-in `name` has been run: each adds a mark
    /// to a file beside itself.
    pub fn times(name: &str) -> usize {
        fs::read_to_string(written().join(format!("{name}.times")))
            .unwrap_or_default()
            .len()
    }

    /// A find's answer still coming the first time it's asked, and come
    /// with a row from then on: the one stand-in whose answer changes, by
    /// a file it leaves beside itself, so one case alone runs it.
    pub const COMING: &str = "found-coming";

    /// Where the stand-ins are, every one written and closed before the
    /// first runs: a script still open for writing in one test while
    /// another starts a process can't be run (ETXTBSY).
    fn written() -> &'static Path {
        static FOLDER: OnceLock<PathBuf> = OnceLock::new();
        FOLDER.get_or_init(|| {
            let folder = env::temp_dir().join(format!("launcher-qs-{}", process::id()));
            // Emptied first: two stand-ins count their asks in files beside
            // them, and a folder an earlier run left under the same pid
            // would hand this run its counts (council 000010 over #8548).
            // One that is there and can't be emptied would too, so it fails.
            if let Err(why) = fs::remove_dir_all(&folder) {
                assert_eq!(
                    why.kind(),
                    std::io::ErrorKind::NotFound,
                    "the stand-ins' folder {} couldn't be emptied: {why}",
                    folder.display()
                );
            }
            // Made, never taken as found: one that appeared since the emptying
            // isn't this run's (council 000015 over #8612).
            if let Err(why) = fs::create_dir(&folder) {
                panic!(
                    "the stand-ins' folder {} couldn't be made new: {why}",
                    folder.display()
                );
            }
            let shell = shell();
            for (name, answer) in ANSWERS {
                let script = folder.join(name);
                let run = format!(
                    "#!{shell}\nprintf '%s|' \"$@\" > \"$0.asked\"\nprintf x >> \"$0.times\"\n\
                     echo '{answer}'\n"
                );
                runnable(&script, &run);
            }
            let (reading, read) = (answer("found-reading"), answer("found-short"));
            let coming = format!(
                "#!{shell}\nif [ -e \"$0.came\" ]; then echo '{read}'\n\
                 else : > \"$0.came\"; echo '{reading}'; fi\n"
            );
            runnable(&folder.join(COMING), &coming);
            folder
        })
    }

    /// The answer the stand-in `name` prints.
    fn answer(name: &str) -> &'static str {
        ANSWERS
            .iter()
            .find(|(named, _)| *named == name)
            .map_or("", |(_, answer)| answer)
    }

    /// Writes a stand-in's script and lets it be run.
    fn runnable(script: &Path, run: &str) {
        fs::write(script, run).expect("a stand-in written");
        fs::set_permissions(script, fs::Permissions::from_mode(0o755))
            .expect("a stand-in made runnable");
    }

    /// The shell running the tests, as the build sandbox has no /bin/sh.
    fn shell() -> String {
        env::var("SHELL")
            .ok()
            .filter(|shell| Path::new(shell).is_file())
            .or_else(|| {
                env::split_paths(&env::var_os("PATH")?)
                    .map(|folder| folder.join("sh"))
                    .find(|sh| sh.is_file())
                    .map(|sh| sh.to_string_lossy().into_owned())
            })
            .expect("a shell to run the stand-ins")
    }
}
