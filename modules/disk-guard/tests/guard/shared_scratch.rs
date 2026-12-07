//! What a quest shares between machines through mycelium, which the
//! survey leaves to the share on every machine holding it, and a pass
//! leaves too once the quest has shared it since.

use crate::discover::{dir, file};
use crate::survey::{DAY, config, now, offers, real, surveyed_asking, written_ago};
use disk_guard::clock::Awake;
use disk_guard::config::Config;
use disk_guard::plan::Class;
use disk_guard::replaced::Uses;
use disk_guard::sizes::Sizes;
use disk_guard::survey::{LedgerNote, LedgerNotes, Offer};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A home holding quests, their workspaces, and the ledgers of the home
/// realm's node and of a further realm's.
struct Home {
    _root: tempfile::TempDir,
    quests: PathBuf,
    workspaces: PathBuf,
    ledgers: PathBuf,
    further: PathBuf,
}

impl Home {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let home = real(root.path());
        Home {
            quests: dir(&home.join("quests")),
            workspaces: dir(&home.join("workspaces")),
            ledgers: dir(&home.join("mycelium/shared")),
            further: dir(&home.join("mycelium/other/shared")),
            _root: root,
        }
    }

    /// The workspace of a quest whose README says `status`, holding each
    /// of `folders` beside its `tmp/`, nothing in them written for a week.
    fn quest(&self, id: &str, status: &str, folders: &[&str]) -> PathBuf {
        file(
            &self.quests.join(format!("{id}/README.md")),
            &format!("---\nid: {id}\nstatus: {status}\nupdated: 2020-01-01\n---\n# A quest\n"),
        );
        let workspace = dir(&self.workspaces.join(id));
        for name in folders {
            let folder = dir(&workspace.join(name));
            file(&folder.join("run.log"), "x");
            written_ago(&folder.join("run.log"), 8.0 * DAY);
            written_ago(&folder, 8.0 * DAY);
        }
        workspace
    }

    /// Writes `text` as the home realm's ledger of the quest `id`.
    fn ledger(&self, id: &str, text: &str) {
        file(&self.ledgers.join(format!("{id}.json")), text);
    }

    /// Writes `text` as the further realm's ledger of the quest `id`.
    fn further_ledger(&self, id: &str, text: &str) {
        file(&self.further.join(format!("{id}.json")), text);
    }

    /// The workspaces as a source, its quests sharing through each folder
    /// of ledgers in `shared`.
    fn config(&self, shared: &[&Path]) -> Config {
        let shared: Vec<_> = shared
            .iter()
            .map(|folder| folder.display().to_string())
            .collect();
        config(&format!(
            r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
                "shared": {shared:?} }}"#,
            self.workspaces.display(),
            self.quests.display(),
        ))
    }

    /// Every offer a survey makes of the workspaces but for what's in a
    /// `tmp/`, with no session at work on any quest.
    fn offers(&self) -> Vec<Offer> {
        let config = self.config(&[&self.ledgers, &self.further]);
        offers(&config, &[], &|_| false)
            .into_iter()
            .filter(|offer| offer.candidate.class != Class::QuestTemp)
            .collect()
    }

    /// What a survey of the workspaces, their quests sharing through each
    /// folder of ledgers in `shared`, notes of the ledgers.
    fn noted(&self, shared: &[&Path]) -> LedgerNotes {
        let none = BTreeMap::new();
        let (.., notes, _) = surveyed_asking(
            &self.config(shared),
            &[],
            &|_| false,
            &|_| false,
            &none,
            &Uses::default(),
            (now(), Sizes::default(), &Awake::default(), &|| false, None),
        );
        notes
    }

    /// What a survey offers of the workspaces, as `offers` does, in the
    /// order of their paths.
    fn offered(&self) -> Vec<(PathBuf, Class)> {
        let mut offered: Vec<_> = self
            .offers()
            .into_iter()
            .map(|offer| (offer.candidate.path, offer.candidate.class))
            .collect();
        offered.sort_by(|(left, _), (right, _)| left.cmp(right));
        offered
    }
}

// On 6 December a laptop's guard, critically full, took three folders a
// quest at work on another machine shared: idle on the laptop, they kept
// the times they were written where they were made. The share then took
// them from the machine at work on them, 2,560 files nothing could
// rebuild. A folder the quest's ledger names is never offered, however
// long unwritten, while one it doesn't name still is.
#[test]
fn a_folder_a_quest_shares_through_mycelium_is_never_offered() {
    let home = Home::new();
    let id = "QEST-20200101-SHARED";
    let workspace = home.quest(id, "active", &["staging", "d0e7-logs", "lab"]);
    home.ledger(
        id,
        r#"{"files":{"staging/run.log":{"version":{"a":1}}},"scratch":["d0e7-logs","staging"]}"#,
    );
    assert_eq!(
        home.offered(),
        [(workspace.join("lab"), Class::QuestScratch)],
        "a shared folder was offered, or the folder not shared wasn't"
    );
}

// A machine joining a further realm runs a node for it, keeping that
// realm's ledgers in its own state: a quest shared there is as shared as
// one the home realm shares, a folder either realm names is shared, and
// one either realm's ledger can't be read for keeps all it left, whichever
// realm is read first.
#[test]
fn a_quest_a_further_realm_shares_keeps_what_it_shares() {
    let home = Home::new();
    let id = "QEST-20200101-FURTHR";
    let workspace = home.quest(id, "active", &["evidence", "lab"]);
    home.further_ledger(id, r#"{"files":{},"scratch":["evidence"]}"#);
    let both = "QEST-20200101-BOTHRL";
    let either = home.quest(both, "active", &["staging", "evidence", "lab"]);
    home.ledger(both, r#"{"files":{},"scratch":["staging"]}"#);
    home.further_ledger(both, r#"{"files":{},"scratch":["evidence"]}"#);
    let torn = "QEST-20200101-TORNFR";
    home.quest(torn, "active", &["staging", "lab"]);
    home.ledger(torn, r#"{"files":{},"scratch":["staging"]}"#);
    home.further_ledger(torn, "{");
    let torn_home = "QEST-20200101-TORNHM";
    home.quest(torn_home, "active", &["staging", "lab"]);
    home.ledger(torn_home, "{");
    home.further_ledger(torn_home, r#"{"files":{},"scratch":["staging"]}"#);
    assert_eq!(
        home.offered(),
        [
            (either.join("lab"), Class::QuestScratch),
            (workspace.join("lab"), Class::QuestScratch),
        ],
        "a further realm's shared folder was offered, or a torn ledger let one go"
    );
}

// Mycelium writes a ledger beside and renames it into place, so one torn
// or of another shape isn't one it wrote: a mycelium whose ledgers
// changed shape, or something else under a ledger's name. A name other
// than a folder's bare name is one mycelium refuses to share. Not knowing
// what the quest shares, the guard keeps all it left, while a quest with
// no ledger, or a ledger naming no folder, shares nothing and goes by its
// age.
#[test]
fn a_ledger_that_cant_be_read_keeps_every_folder_its_quest_left() {
    let home = Home::new();
    let torn = "QEST-20200101-TORNLG";
    home.quest(torn, "active", &["staging", "lab"]);
    home.ledger(torn, r#"{"files":{},"scratch":["sta"#);
    let folder = "QEST-20200101-DIRLGR";
    home.quest(folder, "active", &["lab"]);
    dir(&home.ledgers.join(format!("{folder}.json")));
    let fileless = "QEST-20200101-NOFILE";
    home.quest(fileless, "active", &["staging", "lab"]);
    home.ledger(fileless, r#"{"scratch":["staging"]}"#);
    let pathed = "QEST-20200101-PATHED";
    home.quest(pathed, "active", &["staging", "lab"]);
    home.ledger(pathed, r#"{"files":{},"scratch":["staging/"]}"#);
    let nested = "QEST-20200101-NESTED";
    home.quest(nested, "active", &["staging", "lab"]);
    home.ledger(nested, r#"{"files":{},"scratch":["staging/run"]}"#);
    let mixed = "QEST-20200101-MIXEDN";
    home.quest(mixed, "active", &["staging", "lab"]);
    // A bare name read before the nested one, as the set sorts them, so a
    // reader asking only the first name of a ledger lets `staging` go.
    home.ledger(mixed, r#"{"files":{},"scratch":["lab","staging/run"]}"#);
    // A key met twice isn't a ledger mycelium wrote: read last-wins, it
    // would share nothing.
    let twice = "QEST-20200101-DUPKEY";
    home.quest(twice, "active", &["staging", "lab"]);
    home.ledger(twice, r#"{"files":{},"scratch":["staging"],"scratch":[]}"#);
    // A list reads as a ledger by place to a derived reader: `[{}]` as
    // files and no scratch, sharing nothing.
    let listed = "QEST-20200101-LISTED";
    home.quest(listed, "active", &["staging", "lab"]);
    home.ledger(listed, "[{}]");
    let unshared = home.quest("QEST-20200101-UNSHAR", "active", &["lab"]);
    let empty = "QEST-20200101-EMPTYS";
    let nothing = home.quest(empty, "active", &["lab"]);
    home.ledger(empty, r#"{"files":{}}"#);
    assert_eq!(
        home.offered(),
        [
            (nothing.join("lab"), Class::QuestScratch),
            (unshared.join("lab"), Class::QuestScratch),
        ],
        "a ledger the guard can't read gave something up, or one sharing nothing kept it"
    );
}

// A quest kept whole for a ledger the guard can't read stays until someone
// mends it, and a node keeping its ledgers elsewhere than the guard reads
// lets what it shares go by age: neither shows on the disk, so the survey
// notes each, with why, for the daemon to say.
#[test]
fn a_ledger_that_cant_be_read_and_a_folder_of_them_not_there_are_noted() {
    let home = Home::new();
    let torn = "QEST-20200101-NOTETN";
    home.quest(torn, "active", &["lab"]);
    home.ledger(torn, "[{}]");
    let shared = "QEST-20200101-NOTESH";
    home.quest(shared, "active", &["lab"]);
    home.further_ledger(shared, r#"{"files":{},"scratch":["lab"]}"#);
    // A name from another machine is said quoted, so a line break in it
    // can't start a journal line of its own.
    let named = "QEST-20200101-NOTENM";
    home.quest(named, "active", &["lab"]);
    home.ledger(named, r#"{"files":{},"scratch":["a\n<0>b/c"]}"#);
    // A long one is said with its middle cut, counted in characters, so
    // the line keeps what's wrong with it, at its end.
    let long = "QEST-20200101-NOTELG";
    home.quest(long, "active", &["lab"]);
    let name = format!("{}/y", "é".repeat(300));
    home.ledger(long, &format!(r#"{{"files":{{}},"scratch":["{name}"]}}"#));
    // Each realm's ledger is said, not only the first a quest's reading
    // meets, and so is a finished quest's, which keeps its whole folder.
    let both = "QEST-20200101-NOTEBT";
    home.quest(both, "active", &["lab"]);
    home.ledger(both, "[{}]");
    home.further_ledger(both, "[{}]");
    let ended = "QEST-20200101-NOTEND";
    home.quest(ended, "concluded", &["lab"]);
    home.ledger(ended, "[{}]");
    let gone = home.ledgers.with_file_name("gone");
    let notes = home.noted(&[&home.ledgers, &home.further, &gone]);
    let kept = |why: &str| LedgerNote {
        keeps: true,
        tail: format!("can't be read ({why}), so all its quest left is kept until it can"),
        place: String::new(),
    };
    let list = kept("it isn't a JSON object");
    let said =
        |folder: &PathBuf, quest: &str| notes.noted.get(&folder.join(format!("{quest}.json")));
    for (folder, quest) in [
        (&home.ledgers, torn),
        (&home.ledgers, both),
        (&home.further, both),
        (&home.ledgers, ended),
    ] {
        let why = format!("{quest} in {folder:?}: {notes:?}");
        assert_eq!(said(folder, quest), Some(&list), "{why}");
    }
    assert_eq!(
        said(&home.ledgers, named),
        Some(&kept(r#"it names "a\n<0>b/c", not a folder's bare name"#)),
        "the name that isn't bare wasn't noted quoted: {notes:?}"
    );
    let (head, tail) = ("é".repeat(90), "é".repeat(71));
    let cut = format!("it names \"{head}...{tail}/y\", not a folder's bare name");
    assert_eq!(said(&home.ledgers, long), Some(&kept(&cut)), "{notes:?}");
    let missing = LedgerNote {
        keeps: false,
        tail: "isn't there, so no quest is read as shared through it".to_owned(),
        place: String::new(),
    };
    assert_eq!(notes.noted.get(&gone), Some(&missing), "{notes:?}");
    let why = format!("a ledger read whole was noted: {notes:?}");
    assert_eq!(notes.noted.len(), 7, "{why}");
    let whole = [
        home.further.join(format!("{shared}.json")),
        home.ledgers.join(format!("{shared}.json")),
        home.ledgers.clone(),
        home.further.clone(),
    ];
    for path in whole {
        let why = format!("{path:?} wasn't read whole: {notes:?}");
        assert!(notes.mended.contains(&path), "{why}");
    }
    let at_once: Vec<_> = notes
        .noted
        .keys()
        .filter(|path| notes.mended.contains(*path))
        .collect();
    assert!(at_once.is_empty(), "noted and read whole: {at_once:?}");
}

// What a survey notes, given to the daemon's rule each survey, is said
// once; a ledger mended on the disk and then torn in the same words again
// is said again, while a folder of ledgers still not there isn't.
#[test]
fn a_survey_says_a_ledger_again_only_once_it_was_seen_mended() {
    let home = Home::new();
    let torn = "QEST-20200101-AGAINT";
    home.quest(torn, "active", &["lab"]);
    home.ledger(torn, "[{}]");
    let gone = home.ledgers.with_file_name("gone");
    let folders = [&home.ledgers, &home.further, &gone].map(PathBuf::as_path);
    let mut said = BTreeMap::new();
    let first = home.noted(&folders).anew(&mut said);
    assert_eq!(first.len(), 2, "both weren't said: {first:?}");
    let again = home.noted(&folders).anew(&mut said);
    assert!(again.is_empty(), "a second survey said again: {again:?}");
    home.ledger(torn, r#"{"files":{}}"#);
    let mended = home.noted(&folders).anew(&mut said);
    assert!(mended.is_empty(), "a mend was said: {mended:?}");
    home.ledger(torn, "[{}]");
    let retorn = home.noted(&folders).anew(&mut said);
    let paths: Vec<_> = retorn.iter().map(|(path, _)| path).collect();
    let ledger = home.ledgers.join(format!("{torn}.json"));
    assert_eq!(paths, [&ledger], "not only the torn one was said");
}

// A ledger another machine rewrites at a new length is met in the same
// words, so where in its text the fault now lies doesn't say it again,
// while the line a person reads says where its reader stopped, on
// whichever line of the text that is.
#[test]
fn a_ledger_torn_at_another_length_is_noted_in_the_same_words() {
    let home = Home::new();
    let (short, long) = ("QEST-20200101-PLACES", "QEST-20200101-PLACEL");
    let padded = format!(r#"{{"other":"{}"}}"#, "z".repeat(50));
    let below = "QEST-20200101-PLACE2";
    let torn = "{\n\"files\":{},\"scratch\":[\"sta";
    let texts = [
        (short, r#"{"other":1}"#),
        (long, padded.as_str()),
        (below, torn),
    ];
    for (quest, text) in texts {
        home.quest(quest, "active", &["lab"]);
        home.ledger(quest, text);
    }
    let notes = home.noted(&[&home.ledgers]);
    let tail = |quest: &str| {
        let ledger = home.ledgers.join(format!("{quest}.json"));
        notes.noted.get(&ledger).map(|note| note.tail.clone())
    };
    let short_tail = tail(short).unwrap_or_default();
    let says = short_tail.contains("(missing field `files`)");
    assert!(says, "it doesn't say what's wrong: {notes:?}");
    let place = short_tail.contains(" at line ");
    assert!(!place, "it says where: {short_tail}");
    let long_tail = tail(long).unwrap_or_default();
    assert_eq!(short_tail, long_tail, "the place was said: {notes:?}");
    let where_in = |quest: &str| {
        let ledger = home.ledgers.join(format!("{quest}.json"));
        notes.noted.get(&ledger).map(|note| note.place.clone())
    };
    let (short_place, long_place) = (where_in(short), where_in(long));
    assert_ne!(short_place, long_place, "both said one place: {notes:?}");
    let stopped = "; its reader stopped at line 2 column 26";
    let at = where_in(below);
    assert_eq!(at.as_deref(), Some(stopped), "a fault below line 1");
}

// The line made for a ledger that can't be read is whole, with a
// warning's mark on Linux, since it keeps a quest's folders and `journalctl
// -p warning` should find it; a folder of them not there keeps nothing, so
// its line carries no mark. It holds the line's making: the guard says
// what `line` makes, and no test reads what it says.
#[test]
fn a_ledger_that_keeps_a_quest_is_said_whole_as_a_warning() {
    let home = Home::new();
    let quest = "QEST-20200101-WARNED";
    home.quest(quest, "active", &["lab"]);
    home.ledger(quest, r#"{"other":1}"#);
    let gone = home.ledgers.with_file_name("gone");
    let notes = home.noted(&[&home.ledgers, &gone]);
    let ledger = home.ledgers.join(format!("{quest}.json"));
    let line = notes.noted.get(&ledger).map(|note| note.line(&ledger));
    let level = if cfg!(target_os = "linux") { "<4>" } else { "" };
    let said = format!(
        "{level}disk-guard: {} can't be read (missing field `files`), so \
         all its quest left is kept until it can; its reader stopped at \
         line 1 column 11",
        ledger.display()
    );
    assert_eq!(line, Some(said), "the line said wasn't whole");
    let missing = notes.noted.get(&gone).map(|note| note.line(&gone));
    let said = format!(
        "disk-guard: {} isn't there, so no quest is read as shared through it",
        gone.display()
    );
    assert_eq!(missing, Some(said), "a folder not there was marked");
}

// A reason is cut only where that shortens it, so one no longer than both
// ends and the mark is said whole, and a long value of the wrong type is
// cut as a long name is, keeping what serde says is wrong at its end.
#[test]
fn a_reason_is_cut_only_where_that_makes_it_shorter() {
    let home = Home::new();
    let name = |long: usize| format!("{}/y", "x".repeat(long));
    let ledger = |scratch: String| format!(r#"{{"files":{{}},"scratch":{scratch}}}"#);
    let named = |long: usize| ledger(format!("[\"{}\"]", name(long)));
    let typed = ledger(format!("\"{}\"", "é".repeat(300)));
    let quests = [
        ("QEST-20200101-EDGE03", named(164)),
        ("QEST-20200101-EDGE04", named(165)),
        ("QEST-20200101-EDGETY", typed),
    ];
    for (quest, text) in &quests {
        home.quest(quest, "active", &["lab"]);
        home.ledger(quest, text);
    }
    let notes = home.noted(&[&home.ledgers]);
    let why = |quest: &str| {
        let ledger = home.ledgers.join(format!("{quest}.json"));
        let tail = notes.noted.get(&ledger).map(|note| note.tail.clone());
        let tail = tail.unwrap_or_default();
        let why = tail.strip_prefix("can't be read (").unwrap_or_default();
        let end = "), so all its quest left is kept until it can";
        why.strip_suffix(end).unwrap_or_default().to_owned()
    };
    let whole = why(quests[0].0);
    let said = format!("it names \"{}\", not a folder's bare name", name(164));
    assert_eq!(whole, said, "one of 203 characters wasn't said whole");
    let cut = why(quests[1].0);
    let length = cut.chars().count();
    assert_eq!(length, 203, "one of 204 wasn't cut to 203: {cut}");
    let value = why(quests[2].0);
    let ends = value.ends_with("é\", expected a sequence");
    let marked = value.contains("...");
    assert!(ends && marked, "the value wasn't cut: {value}");
}

// A note is said once, and said again only once its ledger is seen mended
// and then fails again, or fails in other words. A survey that doesn't
// read a ledger, as when a session works on its quest, leaves it said.
#[test]
fn a_ledger_note_is_said_once_until_it_is_mended() {
    let ledger = PathBuf::from("/ledgers/QEST-20200101-ONCEAA.json");
    let note = |tail: &str| LedgerNote {
        keeps: true,
        tail: tail.to_owned(),
        place: String::new(),
    };
    let survey = |noted: &[(&Path, &str)], mended: &[&Path]| LedgerNotes {
        noted: noted
            .iter()
            .map(|(path, tail)| (path.to_path_buf(), note(tail)))
            .collect(),
        mended: mended.iter().copied().map(Path::to_path_buf).collect(),
    };
    let mut said = BTreeMap::new();
    let torn = [(ledger.as_path(), "torn")];
    let first = survey(&torn, &[]).anew(&mut said);
    let torn_note = [(ledger.clone(), note("torn"))];
    assert_eq!(first, torn_note, "a new note wasn't said");
    let twice = survey(&torn, &[]).anew(&mut said);
    assert!(twice.is_empty(), "a note was said twice");
    let mut moved = survey(&torn, &[]);
    for note in moved.noted.values_mut() {
        note.place = "; its reader stopped at line 9 column 9".to_owned();
    }
    let moved = moved.anew(&mut said);
    assert!(moved.is_empty(), "a note at a new place was said again");
    let unread = survey(&[], &[]).anew(&mut said);
    assert!(unread.is_empty(), "a survey not reading it said it");
    let read_again = survey(&torn, &[]).anew(&mut said);
    assert!(read_again.is_empty(), "one unread then read was said again");
    let folder = survey(&torn, &[Path::new("/ledgers")]).anew(&mut said);
    assert!(folder.is_empty(), "its folder read whole said it again");
    let other = [(ledger.as_path(), "torn otherwise")];
    let changed = survey(&other, &[]).anew(&mut said);
    assert_eq!(changed.len(), 1, "a note in other words wasn't said");
    let mended = survey(&[], &[ledger.as_path()]).anew(&mut said);
    assert!(mended.is_empty(), "a mend was said");
    let again = survey(&other, &[]).anew(&mut said);
    assert_eq!(again.len(), 1, "a ledger mended and torn again wasn't said");
}

// A quest that's over and still shares its scratch is the share's to take
// away, which it does on each machine once the quest has ended at both
// ends: taking the workspace whole would take what it shares with it. One
// whose ledger can't be read may share anything, and one whose ledger
// names nothing goes whole.
#[test]
fn a_quest_over_that_shares_its_scratch_is_left_to_the_share() {
    let home = Home::new();
    let ended = "QEST-20200101-ENDSHR";
    home.quest(ended, "concluded", &["staging"]);
    home.ledger(ended, r#"{"files":{},"scratch":["staging"]}"#);
    let torn = "QEST-20200101-ENDTRN";
    home.quest(torn, "concluded", &["staging"]);
    home.ledger(torn, r#"{"files":"#);
    let named_none = "QEST-20200101-ENDNON";
    let nothing = home.quest(named_none, "concluded", &["lab"]);
    home.ledger(named_none, r#"{"files":{}}"#);
    let own = home.quest("QEST-20200101-ENDOWN", "concluded", &["lab"]);
    assert_eq!(
        home.offered(),
        [(nothing, Class::Workspace), (own, Class::Workspace)],
        "a workspace that may share its scratch was offered whole, or one not sharing wasn't"
    );
}

// A pass can come hours after its survey, and a quest can start sharing a
// folder meanwhile, or its ledger land after files that keep the times
// they were written elsewhere. What the survey offered is asked of the
// ledgers again just before it goes, and kept once they name it or can't
// be read, while what they still don't name goes.
// A pass reads who uses what through a `/proc`, a stand-in here as in
// every test of one, so this runs on Linux alone.
#[cfg(target_os = "linux")]
#[test]
fn what_a_quest_shared_since_its_survey_is_kept_at_the_pass() {
    use crate::host::empty_scan;
    use disk_guard::host::Reclaim;
    use disk_guard::pass::{Outcome, Reclaimer};
    use std::path::Path;
    let home = Home::new();
    let working = "QEST-20200101-NOWSHR";
    let workspace = home.quest(working, "active", &["lab", "runs"]);
    let (lab, runs) = (workspace.join("lab"), workspace.join("runs"));
    let ended = "QEST-20200101-NOWEND";
    let over = home.quest(ended, "concluded", &["staging"]);
    let own = home.quest("QEST-20200101-NOWOWN", "concluded", &["notes"]);
    let torn = "QEST-20200101-NOWTRN";
    let torn_lab = home.quest(torn, "active", &["lab"]).join("lab");
    let torn_over = "QEST-20200101-NOWTRO";
    let torn_whole = home.quest(torn_over, "concluded", &["staging"]);
    let offers = home.offers();
    home.ledger(working, r#"{"files":{},"scratch":["lab"]}"#);
    home.further_ledger(ended, r#"{"files":{},"scratch":["staging"]}"#);
    home.ledger(torn, "{");
    home.further_ledger(torn_over, "{");
    let proc = tempfile::tempdir().unwrap();
    let mut scan = empty_scan(proc.path());
    let mut reclaim = Reclaim::new(&offers, &mut scan);
    let mut outcome = |path: &Path| {
        let offer = offers
            .iter()
            .find(|offer| offer.candidate.path == path)
            .unwrap_or_else(|| panic!("{} wasn't offered", path.display()));
        reclaim.reclaim(&offer.candidate)
    };
    let shared = Outcome::Kept("its ledgers share it now or can't be read".to_owned());
    assert_eq!(outcome(&lab), shared, "a folder shared since was taken");
    assert_eq!(
        outcome(&over),
        shared,
        "a workspace sharing since was taken"
    );
    assert_eq!(
        outcome(&torn_lab),
        shared,
        "a folder whose ledger tore was taken"
    );
    assert_eq!(
        outcome(&torn_whole),
        shared,
        "a workspace whose ledger tore was taken"
    );
    assert_eq!(
        outcome(&runs),
        Outcome::Reclaimed,
        "a folder its ledger doesn't name stayed"
    );
    assert_eq!(
        outcome(&own),
        Outcome::Reclaimed,
        "a workspace sharing nothing stayed"
    );
    assert!(
        [&lab, &over, &torn_lab, &torn_whole]
            .iter()
            .all(|kept| kept.exists()),
        "what was kept went anyway"
    );
    assert!(!runs.exists() && !own.exists(), "what went is still there");
}
