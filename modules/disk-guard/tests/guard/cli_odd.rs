//! The command line on a folder whose name isn't UTF-8, as one unpacked
//! from an old archive is named: `cli`'s keeps and clears reach it by the
//! name it has, and mark it in the status by its bytes. And on a journal
//! holding a byte that isn't, which costs `journal` that line alone,
//! and a pass's row of where its seconds went.

use crate::cli::{Machine, write_file};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use terminal_kit::Room;

/// Runs the words a shell would hand the guard, put as `main` puts them
/// for the kit, which takes only text.
fn run(machine: &Machine, words: &[&OsStr]) -> (i32, String, String) {
    machine.run_words(given(words), Room::Unbounded)
}

/// The words a shell would hand the guard as `main` hands them on.
fn given(words: &[&OsStr]) -> Vec<String> {
    let given = words.iter().map(|word| OsString::from(*word));
    disk_guard::cli::arguments(given)
        .into_iter()
        .map(|word| word.into_string().expect("a word the kit would refuse"))
        .collect()
}

/// A status file whose holders are `folders`, each told as the account's
/// guard tells it: by its text, and by its bytes where they aren't UTF-8.
fn holding(machine: &Machine, folders: &[&Path]) {
    let holders: Vec<serde_json::Value> = folders
        .iter()
        .map(|folder| {
            let mut holder = serde_json::json!({
                "path": folder.to_string_lossy(), "bytes": 4096,
                "owner": { "kind": "other", "name": "photos" }, "name": "~/photos",
                "clearable": true, "clears": 4096, "why": null, "kept": null,
                "says": "~/photos holds 4.0 KiB, of which 4.0 KiB can be cleared now."
            });
            if folder.to_str().is_none() {
                holder["path_raw"] = serde_json::json!(folder.as_os_str().as_bytes());
            }
            holder
        })
        .collect();
    let status = serde_json::json!({
        "version": 2, "heartbeat": 1.0, "says": "", "filesystems": [], "cleared": [],
        "last": null, "frozen": [], "writer": null, "notice": null, "holders_at": 1.0,
        "holders": holders
    });
    write_file(&machine.env.status, &status.to_string());
}

fn holders(machine: &Machine) -> Vec<serde_json::Value> {
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&machine.env.status).unwrap()).unwrap();
    status["holders"].as_array().unwrap().clone()
}

// The kit refused a word that isn't UTF-8 before the guard read it, so
// such a folder could be neither kept nor cleared by its name, and the
// keeps' file holding one to the byte was reached by nothing. And the
// status, read back by its text alone, marked the folder beside it whose
// name is that text, a replacement character where the byte was, and
// left the folder kept showing unkept, its clear still offered.
#[test]
fn a_folder_whose_name_isnt_utf8_is_kept_cleared_and_let_go_by_its_name() {
    let machine = Machine::new();
    let odd = machine.root.join(crate::odd(b"caf\xe9"));
    let beside = machine.root.join("caf\u{fffd}");
    fs::create_dir_all(&odd).unwrap();
    fs::create_dir_all(&beside).unwrap();
    holding(&machine, &[&odd, &beside]);
    let shown = odd.to_string_lossy().into_owned();
    let folder = odd.as_os_str();
    let word = OsStr::new;

    let kept = run(
        &machine,
        &[
            word("keeps"),
            folder,
            word("add"),
            word("the"),
            word("only"),
        ],
    );
    assert_eq!(
        kept,
        (0, format!("Kept {shown}: the only.\n"), String::new())
    );
    let keeps = disk_guard::keeps::load(&machine.env.state).unwrap();
    assert_eq!(
        keeps.keys().collect::<Vec<_>>(),
        [&odd],
        "the keep wasn't on the folder named"
    );
    let told = holders(&machine);
    assert_eq!(
        (&told[0]["kept"]["reason"], &told[1]["kept"]),
        (&"the only".into(), &serde_json::Value::Null),
        "the status didn't mark the folder kept, and it alone: {told:?}"
    );
    assert_eq!(
        (&told[0]["path"], &told[0]["path_raw"]),
        (&shown.as_str().into(), &odd.as_os_str().as_bytes().into()),
        "a holder read back and marked lost its text or its bytes: {told:?}"
    );
    assert!(
        told[1].get("path_raw").is_none(),
        "a holder whose path is its text was given bytes: {told:?}"
    );

    let (code, _, err) = run(&machine, &[word("clear"), folder]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("you keep it: the only"), "{err}");
    // What it says to try lets go of the folder kept, by its bytes, as
    // bash and zsh read them: said by its text, it named the folder
    // beside it, kept by nobody. And the kit draws it, as it does only
    // a line it can draw just as written.
    let (refused, ..) = machine.ended(given(&[word("clear"), folder]), Room::Unbounded);
    let then = refused.unwrap_err().then.unwrap_or_default();
    assert!(
        then.starts_with("disk-guard keeps $'/")
            && then.ends_with("/caf\\xe9' remove")
            && terminal_kit::layout::typed(&then) == Some(then.as_str()),
        "a refused clear didn't say how to let go of the folder kept: {then}"
    );

    let let_go = run(
        &machine,
        &[word("keeps"), word("--"), folder, word("remove")],
    );
    assert_eq!(
        let_go,
        (0, format!("No longer kept: {shown}.\n"), String::new())
    );
    assert_eq!(
        holders(&machine)[0]["kept"],
        serde_json::Value::Null,
        "a folder no longer kept is still told as kept"
    );

    let cleared = run(&machine, &[word("clear"), word("--json"), folder]);
    assert_eq!(
        (cleared.0, serde_json::from_str(&cleared.1).ok()),
        (
            0,
            Some(serde_json::json!({"schema": "disk-guard.clear/1", "path": shown}))
        ),
        "{}",
        cleared.2
    );
    assert_eq!(crate::cli_marks::asked(&machine.env.state), [odd]);
    let told = holders(&machine);
    assert_eq!(
        (&told[0]["clearing"], &told[1]["clearing"]),
        (&true.into(), &false.into()),
        "the status didn't mark the folder clearing, and it alone: {told:?}"
    );
}

// What a refused clear says to try reads back in bash to the folder
// kept, byte for byte, whatever its name holds. Written as bytes, in
// `$'…'`, it holds no quote or backslash of the name's: a quote
// written `\'` closes the word in a shell with no `$'…'`, which then
// ran the rest of the name as commands. And the kit draws it, which
// it wouldn't with two blanks together, so a refused clear on such a
// folder said nothing to try. A name that is UTF-8 is written as
// bytes only when it holds what the kit won't draw, a backslash
// beside it or not; any other keeps the kit's quoting, one with a
// backslash too, which the kit writes outside its quotes so fish
// reads it as bash does, a `!` beside it or not: in `$'…'` fish
// read no folder kept. Only bash reads each back here; the kit's own
// case runs its word through dash, zsh and fish.
#[test]
fn what_a_refused_clear_says_to_try_reads_back_to_the_folder_kept() {
    let machine = Machine::new();
    let names: [&[u8]; 15] = [
        b"x';id;'\xe9",
        b"a\\b\\\xe9",
        b"wow!\xe9",
        b"two  blanks\xe9",
        b"a\tb\n\x7f\xe9",
        b"caf\xe9abc09",
        b"a   b\xe9 c ",
        b"a\\';id;#",
        b"two  blanks",
        b"a\tb",
        "caf\u{e9}  x".as_bytes(),
        b"it's",
        b"a\\b c",
        b"a\\b\tc",
        b"a\\!b",
    ];
    let (mut said, mut drawn, mut read) = (Vec::new(), Vec::new(), Vec::new());
    for name in names {
        let folder = machine.root.join(crate::odd(name));
        fs::create_dir_all(&folder).unwrap();
        disk_guard::keeps::keep(&machine.env.state, &folder, "the only", 1.0).unwrap();
        let words = given(&[OsStr::new("clear"), folder.as_os_str()]);
        let (refused, ..) = machine.ended(words, Room::Unbounded);
        let then = refused.unwrap_err().then.unwrap_or_default();
        drawn.push(terminal_kit::layout::typed(&then) == Some(then.as_str()));
        let word = then
            .strip_prefix("disk-guard keeps ")
            .and_then(|rest| rest.strip_suffix(" remove"))
            .unwrap_or_default();
        let back = std::process::Command::new(crate::garbage::bash())
            .arg("-c")
            .arg(format!("printf '%s' {word}"))
            .output()
            .unwrap();
        read.push(back.stdout == folder.as_os_str().as_bytes());
        let inner = word
            .strip_prefix("$'")
            .or_else(|| word.strip_prefix('\''))
            .and_then(|word| word.strip_suffix('\''))
            .unwrap_or_default();
        said.push(inner.rsplit('/').next().unwrap_or_default().to_owned());
    }
    assert_eq!(
        (said, drawn, read),
        (
            [
                r"x\x27;id;\x27\xe9",
                r"a\x5cb\x5c\xe9",
                r"wow\x21\xe9",
                r"two \x20blanks\xe9",
                r"a\x09b\x0a\x7f\xe9",
                r"caf\xe9abc09",
                r"a \x20\x20b\xe9 c ",
                r"a'\\''\'';id;#",
                r"two \x20blanks",
                r"a\x09b",
                r"caf\xc3\xa9 \x20x",
                r"it'\''s",
                r"a'\\'b c",
                r"a\x5cb\x09c",
                r"a'\\'!b",
            ]
            .map(str::to_owned)
            .to_vec(),
            vec![true; names.len()],
            vec![true; names.len()]
        ),
        "what a refused clear said to try wasn't written so, drawn, or read back by bash"
    );
}

// What a refused clear says to try lets go of the folder kept, which
// may hold the one asked for: said of the folder asked for, the line
// let go of nothing, and no case told the two apart.
#[test]
fn a_refused_clear_says_to_let_go_of_the_folder_kept_not_the_one_asked() {
    let machine = Machine::new();
    let asked = machine.root.join("photos/2019");
    fs::create_dir_all(&asked).unwrap();
    let kept = machine.root.join("photos").canonicalize().unwrap();
    disk_guard::keeps::keep(&machine.env.state, &kept, "the only", 1.0).unwrap();
    let words = given(&[OsStr::new("clear"), asked.as_os_str()]);
    let (refused, ..) = machine.ended(words, Room::Unbounded);
    let then = refused.unwrap_err().then.unwrap_or_default();
    assert_eq!(
        then,
        format!("disk-guard keeps {} remove", kept.display()),
        "a refused clear didn't say to let go of the folder kept"
    );
}

// A journal's line torn inside a character, as a power cut or a full
// disk leaves one, costs that line alone, and so does a whole line
// holding a byte that isn't UTF-8, which no guard writes: read as text
// or not at all, one such byte had `journal` refuse the account's
// whole journal, and say of the machine's only that it couldn't be
// read; read with a replacement character, the whole line would tell
// of a folder that never was.
#[test]
fn a_journal_line_torn_inside_a_character_costs_that_line_alone() {
    let machine = Machine::new();
    let now = crate::daemon::wall();
    let line = |at: f64, path: &str| {
        format!(
            r#"{{"event":"action","at":{at},"band":"filling","path":"{path}","kind":"trash","size":4096,"outcome":"reclaimed"}}"#
        )
    };
    // A whole line stands before the lines that aren't text and one
    // after, so a reader that drops all up to the last bad byte fails.
    let torn = |before: String, whole: String| {
        let mut bytes = before.into_bytes();
        bytes.extend_from_slice(b"\n");
        bytes.extend_from_slice(br#"{"event":"action","at":1.0,"path":"/caf"#);
        bytes.extend_from_slice(b"\xc3\n");
        let odd = line(now - 90.0, "/cafX").into_bytes();
        bytes.extend(
            odd.iter()
                .map(|byte| if *byte == b'X' { 0xe9 } else { *byte }),
        );
        bytes.push(b'\n');
        bytes.extend_from_slice(whole.as_bytes());
        bytes.push(b'\n');
        bytes
    };
    fs::write(
        machine.env.state.join("journal.jsonl"),
        torn(
            line(now - 130.0, "/home/u/before"),
            line(now - 120.0, "/home/u/after"),
        ),
    )
    .unwrap();
    fs::create_dir_all(&machine.env.system_state).unwrap();
    fs::write(
        machine.env.system_state.join("journal.jsonl"),
        torn(
            line(now - 70.0, "/tmp/before"),
            line(now - 60.0, "/tmp/after"),
        ),
    )
    .unwrap();
    let words = [OsStr::new("journal"), OsStr::new("--json")];
    let (code, out, err) = run(&machine, &words);
    let answer: serde_json::Value = serde_json::from_str(out.trim()).unwrap_or_default();
    let paths: Vec<&str> = answer["entries"]
        .as_array()
        .map(|entries| entries.iter().filter_map(|entry| entry["path"].as_str()))
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(
        (code, paths, err.as_str()),
        (
            0,
            vec![
                "/home/u/before",
                "/home/u/after",
                "/tmp/before",
                "/tmp/after"
            ],
            ""
        ),
        "a line that isn't text cost more of the journals than itself, or said something: {out}"
    );
}

// Only a path is read by its bytes: a word that is no path and isn't
// UTF-8 is still asked wrongly, as the kit says of any, rather than
// kept as a reason nobody can read.
#[test]
fn a_word_that_isnt_utf8_and_names_no_path_is_still_refused() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    let (odd, word) = (crate::odd(b"caf\xe9"), OsStr::new);
    for words in [
        &[
            word("keeps"),
            photos.as_os_str(),
            word("add"),
            odd.as_os_str(),
        ][..],
        &[
            word("keep"),
            photos.as_os_str(),
            word("for"),
            odd.as_os_str(),
        ],
        &[word("journal"), word("--since"), odd.as_os_str()],
        &[odd.as_os_str()],
    ] {
        let (code, out, err) = run(&machine, words);
        assert_eq!((code, out.as_str()), (64, ""), "{words:?}: {err}");
        assert!(
            err.contains("isn't UTF-8 text") && err.contains("caf\u{fffd}"),
            "{words:?} wasn't refused as the kit refuses it: {err}"
        );
    }
    assert_eq!(
        disk_guard::keeps::load(&machine.env.state).unwrap().len(),
        0,
        "a keep was made for a reason nobody can read"
    );
}

/// What `disk-guard journal` says in `room`, from the first of `words`
/// on, of a row for each of `more`: a pass that `ended` so, with those
/// fields beside. With them, all it said.
fn rows_of_passes(ended: &str, more: &[&str], words: &[&str], room: Room) -> (Vec<String>, String) {
    let machine = Machine::new();
    let now = crate::daemon::wall();
    let rows: Vec<String> = (1_u32..)
        .zip(more)
        .map(|(row, more)| {
            let at = now - 100.0 + f64::from(row);
            format!(r#"{{"event":"pass","at":{at},{ended}{more}}}"#)
        })
        .collect();
    fs::write(
        machine.env.state.join("journal.jsonl"),
        rows.join("\n") + "\n",
    )
    .unwrap();
    let (code, said, _) = machine.run_in("journal", room);
    assert_eq!(code, 0, "the journal wasn't read: {said}");
    let from = |row: &str| {
        let at = words.iter().filter_map(|word| row.find(word)).min()?;
        Some(row[at..].trim_end().to_owned())
    };
    (said.lines().filter_map(from).collect(), said)
}

// A pass that left builds or store roots only for sessions says so in
// its row; one that left none, one with nothing to say of it and a row
// from before passes said so read as they did.
#[test]
fn a_pass_s_row_says_what_it_left_only_for_sessions_where_it_left_any() {
    let (ends, said) = rows_of_passes(
        r#""band":"nearly-full","end":"exhausted","freed":0,"seconds":2.0,"why":"reach""#,
        &[
            "",
            r#","left_for_sessions":null"#,
            r#","left_for_sessions":{"builds":0,"bytes":0,"roots":0}"#,
            r#","left_for_sessions":{"builds":3,"bytes":5368709120,"roots":1}"#,
            r#","left_for_sessions":{"builds":1,"bytes":1048576,"roots":0}"#,
            r#","left_for_sessions":{"builds":0,"bytes":0,"roots":2}"#,
            r#","left_for_sessions":{"builds":18446744073709551615,"bytes":0,"roots":1}"#,
        ],
        &["exhausted in"],
        Room::Unbounded,
    );
    assert_eq!(
        ends,
        [
            "exhausted in 2 s",
            "exhausted in 2 s",
            "exhausted in 2 s",
            "exhausted in 2 s, left 3 builds of 5.0 GiB and 1 store root only for sessions",
            "exhausted in 2 s, left 1 build of 1.0 MiB and 0 store roots only for sessions",
            "exhausted in 2 s, left 0 builds of 0 B and 2 store roots only for sessions",
            "exhausted in 2 s, left 18446744073709551615 builds of 0 B and 1 store root only for \
             sessions",
        ],
        "a pass's row said other than what it left only for sessions: {said}"
    );
}

// On 13 December a laptop's upkeep was offered 12,832 dead folders and
// ended unfinished having judged 434, and nothing said how many of the
// rest were due. What it was offered is no measure: a row from before
// passes said what was due says nothing of what is left.
#[test]
fn a_pass_cut_by_its_length_says_in_its_row_how_many_due_are_left() {
    let offers = [
        r#","offered":12832,"judged":434"#,
        r#","offered":12832,"judged":434,"due":9000"#,
        r#","offered":7,"judged":5,"due":3"#,
    ];
    let (ends, said) = rows_of_passes(
        r#""band":"healthy","end":"unfinished","freed":0,"seconds":1244.0,"why":"upkeep""#,
        &offers,
        &["unfinished"],
        Room::Unbounded,
    );
    assert_eq!(
        ends,
        [
            "unfinished in 20 m 44 s",
            "unfinished with 8566 of the 9000 due left in 20 m 44 s",
            "unfinished with 0 of the 3 due left in 20 m 44 s",
        ],
        "a row from before, one with some due left and one that judged more than was \
         due read otherwise: {said}"
    );
    for end in ["exhausted", "stalled", "stopped", "reached"] {
        let (ends, said) = rows_of_passes(
            &format!(r#""band":"healthy","end":"{end}","freed":0,"seconds":2.0,"why":"upkeep""#),
            &offers[1..2],
            &[end],
            Room::Unbounded,
        );
        assert_eq!(
            ends,
            [format!("{end} in 2 s")],
            "a pass that ended {end} said what its length left: {said}"
        );
    }
}

/// The row a pass stopped as it settles ends with, as the guard writes
/// it: on 11 December a healthy laptop's pass took one install in 568
/// seconds and was stopped so.
const STOPPED_SETTLING: &str = concat!(
    r#""band":"healthy","freed":0,"seconds":568.0,"why":"upkeep","#,
    r#""end":"failed: settling what went: it was stopped with the guard""#,
);

// That pass's row said it freed 0 B and failed in 9 m 28 s, and nothing
// of what it had taken or where the time went.
#[test]
fn a_pass_s_row_says_where_its_seconds_went_and_what_it_never_measured() {
    let (ends, said) = rows_of_passes(
        STOPPED_SETTLING,
        &[
            "",
            r#","rested":0.2,"settled":0.3,"batches":1,"unmeasured":0"#,
            r#","rested":0.2,"settled":0.3,"batches":1,"unmeasured":1048576"#,
            r#","rested":2.0,"settled":1.0,"batches":1,"unmeasured":0"#,
            r#","rested":480.0,"settled":61.0,"batches":3,"unmeasured":681914368"#,
            r#","rested":600.0,"settled":0.0,"batches":0,"unmeasured":0"#,
        ],
        &["failed: settling", "B unmeasured"],
        Room::Unbounded,
    );
    let failed = "failed: settling what went: it was stopped with the guard in 9 m 28 s";
    assert_eq!(
        ends,
        [
            failed.to_owned(),
            failed.to_owned(),
            format!("B unmeasured; {failed}"),
            format!("{failed}, 2 s resting and 1 s settling once"),
            format!("B unmeasured; {failed}, 8 m resting and 1 m 1 s settling 3 times"),
            format!("{failed}, 10 m resting"),
        ],
        "a row from before, two of a pass in a hurry, one of one batch, one that waited and \
         one that never settled read otherwise: {said}"
    );
    assert!(
        said.contains("  1.0 MiB unmeasured; ") && said.contains("  650.3 MiB unmeasured; "),
        "a row said other than the size it took and never measured: {said}"
    );
}

// On 13 December an upkeep's row read «19 m 2 s resting and 28 s
// settling once», and a pace could not be judged from it. A row says
// what its pacer did in the words its line does, after the settling,
// which a terminal would else cut; one no sync answered says no strain,
// and one from before pacers said so reads as it did.
#[test]
fn a_pass_s_row_says_what_its_pacer_did_while_it_rested() {
    let rested = r#","rested":1142.5,"rests":38,"unlinks":76112"#;
    let settled = r#","settled":28.0,"batches":1,"unmeasured":0"#;
    let probed = r#","strained":12.0,"sync_middle":0.0042,"sync_worst":0.35"#;
    let unprobed = r#","strained":null,"sync_middle":null,"sync_worst":null"#;
    let unrested = r#","rested":0.0,"rests":0,"unlinks":512"#;
    let (ends, said) = rows_of_passes(
        STOPPED_SETTLING,
        &[
            &format!("{rested}{probed}{settled}"),
            &format!("{rested}{unprobed}{settled}"),
            &format!("{unrested}{unprobed}{settled}"),
            &format!(r#","rested":1142.5{settled}"#),
        ],
        &[" resting"],
        Room::Unbounded,
    );
    assert_eq!(
        ends,
        [
            " resting and 28 s settling once, resting in 38 rests over 76112 unlinks (12 s of \
             it waiting out strain, a sync taking 4.2 ms at the middle and 350.0 ms at worst)",
            " resting and 28 s settling once, resting in 38 rests over 76112 unlinks",
            " resting and 28 s settling once, resting in 0 rests over 512 unlinks",
            " resting and 28 s settling once",
        ],
        "a pass that probed the disk, one that didn't, one that never rested and a row from \
         before read otherwise of their pacers: {said}"
    );
}

// A pacer's words are long, and before the settling they pushed it past
// where a terminal cuts a row: how long a pass settled, which a row
// said before it said its pacer, is still said in 120 cells, with the
// pass's disk named before it as without.
#[test]
fn a_pass_s_row_cut_by_a_terminal_still_says_how_long_it_settled() {
    let paced = concat!(
        r#","rested":1142.5,"rests":38,"unlinks":76112,"strained":12.0"#,
        r#","sync_middle":0.0042,"sync_worst":0.35,"settled":28.0,"batches":1"#,
    );
    let on_root = format!(r#"{paced},"disk":"/""#);
    let (ends, said) = rows_of_passes(
        r#""band":"healthy","end":"exhausted","freed":0,"seconds":1251.8,"why":"upkeep""#,
        &[paced, &on_root],
        &["exhausted in"],
        Room::Cells(120),
    );
    let settled = |end: &String| end.contains("19 m 3 s resting and 28 s settling once");
    assert!(
        ends.len() == 2 && ends.iter().all(settled),
        "a terminal 120 cells wide cut how long a pass settled: {said}"
    );
    assert!(said.contains("/: exhausted in"), "no disk named: {said}");
}

// A terminal cuts a row at its end, and that row's end runs past most:
// what the pass took and never measured is said first, ahead of the
// disk the pass ran on, so a terminal eighty cells wide still says the
// figure that corrects `0 B`: said after the disk, a row naming `/`
// read `650.3 MiB taken` and no more. The disk follows it where the
// row has room.
#[test]
fn a_pass_s_row_cut_by_a_terminal_still_says_what_it_never_measured() {
    let waited = r#","rested":480.0,"settled":61.0,"batches":3,"unmeasured":681914368"#;
    let on_root = format!(r#"{waited},"disk":"/""#);
    for cells in [80, 120] {
        let words = ["650.3 MiB"];
        let rows = [waited, &on_root];
        let (ends, said) = rows_of_passes(STOPPED_SETTLING, &rows, &words, Room::Cells(cells));
        let unmeasured = |end: &String| end.starts_with("650.3 MiB unmeasured;");
        assert!(
            ends.len() == 2 && ends.iter().all(unmeasured),
            "a terminal {cells} cells wide cut what a pass took and never measured: {said}"
        );
    }
    let rows = [on_root.as_str()];
    let (_, said) = rows_of_passes(STOPPED_SETTLING, &rows, &["650.3"], Room::Unbounded);
    assert!(
        said.contains("650.3 MiB unmeasured; /: failed: settling"),
        "no disk named after it: {said}"
    );
}

// A row's band and what set its pass going take cells from what it
// says last, and a nearly full disk's rows are the ones read: said as
// «650.3 MiB taken unmeasured;», the figure was cut again there at
// eighty cells. In two words it fits what a table leaves its last
// column in any band, and the disk follows while there is room.
#[test]
fn a_pass_s_row_cut_by_a_terminal_says_what_it_never_measured_in_any_band() {
    let waited = concat!(
        r#","rested":480.0,"settled":61.0,"batches":3,"unmeasured":681914368"#,
        r#","disk":"/""#,
    );
    let ends = [
        ("healthy", "upkeep"),
        ("nearly-full", "reach"),
        ("critically-full", "reach"),
    ]
    .map(|(band, why)| {
        let ended = format!(
            concat!(
                r#""band":"{band}","freed":0,"seconds":568.0,"why":"{why}","#,
                r#""end":"failed: settling what went: it was stopped with the guard""#,
            ),
            band = band,
            why = why,
        );
        let (ends, said) = rows_of_passes(&ended, &[waited], &["650.3 MiB"], Room::Cells(80));
        assert_eq!(ends.len(), 1, "no row said what it never measured: {said}");
        ends.concat()
    });
    assert_eq!(
        ends,
        [
            "650.3 MiB unmeasured; /:\u{2026}",
            "650.3 MiB unmeasured; /:\u{2026}",
            "650.3 MiB unmeasured; /: failed:\u{2026}"
        ],
        "a terminal eighty cells wide cut what a pass took and never measured in some band"
    );
}

// A pass that gave way ended `stopped`, as one the guard's own stop cut
// does, and the journal's row told neither from the other: it says
// what the pass gave way to after how it ended. One that ended for
// none, and a row from before passes said so, read as they did.
#[test]
fn a_pass_s_row_says_what_the_pass_gave_way_to() {
    let stopped = r#""band":"healthy","freed":0,"seconds":7.0,"why":"upkeep","end":"stopped""#;
    let (ends, said) = rows_of_passes(
        stopped,
        &[
            "",
            r#","gave_way":null"#,
            r#","gave_way":"/other grown short of room""#,
        ],
        &["stopped"],
        Room::Unbounded,
    );
    assert_eq!(
        ends,
        [
            "stopped in 7 s",
            "stopped in 7 s",
            "stopped, giving way to /other grown short of room in 7 s"
        ],
        "a row from before, one of a pass that gave way to nothing and one of a pass that \
         gave way read otherwise: {said}"
    );
}

// A writer names itself, and its freeze's row carries the name: one
// holding a line break and an escape is drawn as one row, the break a
// space and the escape gone, since the kit keeps a control from the
// terminal. Drawn as written it was a second row that read as the
// guard's own, and cleared the screen.
#[test]
fn a_freeze_s_row_keeps_its_writer_s_line_break_and_escape_from_the_terminal() {
    let machine = Machine::new();
    let at = crate::daemon::wall() - 50.0;
    let forged = r"/#dd\n9 s ago  yours  healthy  pass\u001b[2J:700";
    let row = format!(
        concat!(
            r#"{{"event":"action","at":{at},"band":"healthy","path":"{forged}","#,
            r#""kind":"freeze","size":0,"outcome":"reclaimed"}}"#,
        ),
        at = at,
        forged = forged,
    );
    fs::write(machine.env.state.join("journal.jsonl"), row + "\n").unwrap();
    // Into a pipe, where nothing gives way, and in a terminal eighty
    // cells wide, where the table weighs and cuts its columns.
    for (room, drawn) in [
        (Room::Unbounded, "/#dd 9 s ago  yours  healthy  pass[2J:700"),
        (Room::Cells(80), "/#dd 9 s ago  yours \u{2026}"),
    ] {
        let (code, said, _) = machine.run_in("journal", room);
        assert_eq!(code, 0, "the journal wasn't read: {said}");
        let rows = said.lines().filter(|line| line.contains(" ago")).count();
        assert_eq!(
            (rows, said.contains('\u{1b}'), said.contains(drawn)),
            (1, false, true),
            "a writer's name drew a row of its own, or drove the terminal: {said:?}"
        );
    }
}

// What a carry's marks hold shows as a row of its own, with no band,
// its size what they hold beside each quest's `tmp/`; and the survey's
// row says how many marks are over fourteen days old and how many
// handovers it couldn't read, since each holds a quest's scratch until
// somebody takes it away.
#[test]
fn the_journal_says_what_a_carrys_marks_hold_and_how_many_are_old_or_unread() {
    let machine = Machine::new();
    let at = crate::daemon::wall() - 60.0;
    let lines = [
        serde_json::json!({
            "event": "survey", "at": at, "walked": 0, "spared": 0, "walk_read": 0,
            "reads": {}, "carried_old": 2, "carried_untold": 1,
        }),
        serde_json::json!({
            "event": "carried", "at": at, "quests": 3, "bytes": 3_221_225_472_u64, "unsized": 2,
            "oldest_seconds": 1_728_000.0, "any_folder": true,
        }),
        serde_json::json!({ "event": "carried", "at": at, "quests": 1, "bytes": 1024 }),
    ];
    let text = lines.map(|line| format!("{line}\n")).concat();
    fs::write(machine.env.state.join("journal.jsonl"), text).unwrap();
    let (code, out, _) = machine.run("journal");
    let rows: Vec<&str> = out.lines().collect();
    let row = |said: &str| {
        rows.iter()
            .any(|row| row.ends_with(said) && !row.contains('?'))
    };
    let all = "3 hyphae, 2 not yet sized, the oldest mark written 20 d ago, by a mark in any \
               machine's folder";
    let counted = "2 of a carry's marks over fourteen days old, 1 unread of a carry's handovers";
    assert!(
        code == 0
            && row(counted)
            && row(all)
            && row("1 hypha")
            && rows
                .iter()
                .any(|row| row.contains("carried") && row.contains("3.0 GiB")),
        "the survey's row should count the old marks and the unread handovers, and the \
         rows of what marks hold their quests, bytes, oldest mark and any folder, each \
         with no band: {out}"
    );
}
