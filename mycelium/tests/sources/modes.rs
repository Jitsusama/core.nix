//! A test that sets a mode holding a set-id bit takes the answer of
//! the set.
//!
//! A build's sandbox refuses a mode that holds the setuid or the
//! setgid bit, and a Mac's build folder takes the call and keeps
//! none, so a set run straight into `expect` fails its case where
//! nothing the case asks is wrong, and first at main, since the
//! writers' gate runs outside a sandbox. A case that needs the bit
//! takes the answer, as `stand_in::folder_set_to` gives it, and says
//! that it judged nothing where the bit is refused or not kept.
//!
//! What is read is text, and names alone. A plain setter is a
//! function that sets a mode it was handed and runs the answer into
//! `expect` or `unwrap`, or hands the mode on to one that does, found
//! in its own file or by a name the file's `use` lines bring. A
//! set-id mode is an octal literal with a 2 to a 7 in its fourth
//! place from the end, but for one after `&`, which is a mask, or a
//! name a `const`, a `let` or a `for` binds to one or to a list that
//! holds one. A setter brought by a `use` of everything, a closure
//! handed on and a mode worked out as the case runs are not seen.

use std::collections::BTreeSet;
use std::path::Path;

use super::{names, sources_that_run, src, uncommented, walk};

/// The files whose plain setters are handed a set-id mode all the
/// same: each with the name it holds that takes the answer of a set
/// before any of them is asked, and why that is enough. A list that
/// only shrinks: a file that hands none is taken out, and another
/// file comes in only with its own name and reason beside it.
const ASKED_FIRST: [(&str, &str, &str); 1] = [(
    "src/node/tests/runs_beside.rs",
    "a_group_is_handed_down_here",
    "each case that keeps a folder with the bit asks first whether one is kept here, \
     by a set whose answer it takes, and says why it asks nothing where none is",
)];

/// The calls that set a mode on disk, each as far as its bracket.
const SETS: [&str; 2] = ["set_permissions(", "folder_set_to("];

/// Whether `letter` may stand in a name.
fn of_a_name(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || letter == '_'
}

/// Where the bracket that `text` opens at `opens` is closed: each
/// bracket between them closed in turn, and none read inside a
/// string.
fn closes(text: &str, opens: usize) -> Option<usize> {
    let mut depth = 0_usize;
    let mut quoted = false;
    let mut escaped = false;
    for (at, one) in text[opens..].char_indices() {
        if quoted {
            quoted = escaped || one != '"';
            escaped = !escaped && one == '\\';
            continue;
        }
        match one {
            '"' => quoted = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(opens + at);
                }
            }
            _ => {}
        }
    }
    None
}

/// What stands between a pair of brackets, parted at each comma that
/// no bracket within holds.
fn parted(within: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut depth, mut from) = (0_usize, 0);
    for (at, one) in within.char_indices() {
        match one {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(within[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    parts.push(within[from..].trim());
    parts
}

/// Whether what ends `before` masks what follows it, a `&` with or
/// without a `!` after it: what is masked with sets no mode.
fn masks(before: &str) -> bool {
    let before = before.trim_end().trim_end_matches('!');
    before.trim_end().ends_with('&')
}

/// Whether `text` holds a set-id mode: an octal literal of four
/// places, zeros before them aside, the first a 2 to a 7, and not
/// one a `&` stands before, which masks a mode and sets none.
fn holds_a_set_id_mode(text: &str) -> bool {
    text.match_indices("0o").any(|(at, _)| {
        let before = &text[..at];
        let places: String = text[at + 2..]
            .chars()
            .take_while(|one| one.is_digit(8) || *one == '_')
            .filter(|one| *one != '_')
            .collect();
        let places = places.trim_start_matches('0');
        !masks(before)
            && !before.ends_with(of_a_name)
            && places.len() == 4
            && places.starts_with(|first| ('2'..='7').contains(&first))
    })
}

/// Whether `written` is a mode alone, literals joined by `|` and no
/// name among them, that holds a set-id bit: bare, or handed to
/// `from_mode` and nothing more.
fn is_a_set_id_mode(written: &str) -> bool {
    let written = written.trim();
    let bare = written
        .rsplit_once("from_mode(")
        .and_then(|(_, mode)| mode.strip_suffix(')'))
        .unwrap_or(written);
    let alone = |one: char| one.is_digit(8) || "o_| ".contains(one);
    bare.chars().all(alone) && holds_a_set_id_mode(bare)
}

/// The names in `pattern`, what a `for` or a `let` binds.
fn bound(pattern: &str) -> Vec<&str> {
    pattern
        .split(|one| !of_a_name(one))
        .filter(|name| !name.is_empty() && !["mut", "ref"].contains(name))
        .filter(|name| !name.starts_with(|first: char| first.is_ascii_digit()))
        .collect()
}

/// A function of a file's tests as it is written.
struct Function {
    /// Its name.
    name: String,
    /// Its text, from the line that names it to the next function's.
    body: String,
    /// The names it was handed: what stands between its brackets, and
    /// what a `for` of its own binds over one of those.
    handed: BTreeSet<String>,
    /// The names it binds to a set-id mode.
    set_id: BTreeSet<String>,
}

/// The name a line that opens a function gives it, if `line` is one.
fn opened(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    if let Some(after) = rest.strip_prefix("pub") {
        let after = after.strip_prefix('(').map_or(after, |inside| {
            inside.split_once(')').map_or(inside, |(_, after)| after)
        });
        rest = after.strip_prefix(' ')?;
    }
    for word in ["const ", "async ", "unsafe "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    let named = rest.strip_prefix("fn ")?;
    let ends = named.find(|one| !of_a_name(one))?;
    Some(&named[..ends])
}

/// The names `signature`, a function's text from its name on, says
/// it is handed: each before its colon, between the brackets that
/// follow the name and whatever kinds it is written over.
fn handed(signature: &str) -> BTreeSet<String> {
    let mut opens = signature.find(['(', '<']).unwrap_or(0);
    if signature[opens..].starts_with('<') {
        let mut depth = 0_usize;
        for (at, one) in signature[opens..].char_indices() {
            match one {
                '<' => depth += 1,
                '>' if !signature[..opens + at].ends_with('-') => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                opens += at + 1;
                break;
            }
        }
    }
    let Some(closes) = closes(signature, opens) else {
        return BTreeSet::new();
    };
    parted(&signature[opens + 1..closes])
        .iter()
        .filter_map(|one| one.split_once(':'))
        .flat_map(|(name, _)| bound(name))
        .map(str::to_owned)
        .collect()
}

/// What a `for` at the head of `rest` binds, and what it goes over:
/// a list written out there, whole, or else as far as its `{`. And
/// what a `let` there binds to a list written out, with the list.
fn gone_over(rest: &str) -> Option<(&str, &str)> {
    let (pattern, over) = rest.strip_prefix("for ").map_or_else(
        || rest.strip_prefix("let ")?.split_once(" = "),
        |gone| gone.split_once(" in "),
    )?;
    let listed = over.trim_start_matches(['&', '(']);
    let ends = if listed.starts_with('[') {
        closes(listed, 0)? + 1
    } else if rest.starts_with("for ") {
        listed.find('{')?
    } else {
        return None;
    };
    (!pattern.contains('\n')).then_some((pattern, &listed[..ends]))
}

/// What `line` binds to a set-id mode alone, by one of `words`, a
/// `let` or a `const` with the space after it.
fn bound_to_a_set_id_mode<'a>(line: &'a str, words: &[&str]) -> Option<&'a str> {
    let line = line.trim();
    let from = words
        .iter()
        .find_map(|word| line.find(word).map(|at| at + word.len()))?;
    let (name, mode) = line[from..].strip_suffix(';')?.split_once(" = ")?;
    let name = name.split(':').next()?.trim().trim_start_matches("mut ");
    (name.chars().all(of_a_name) && is_a_set_id_mode(mode)).then_some(name)
}

/// The functions of `code`, a file's tests with no comment line: each
/// from the line that names it to the line before the next.
fn functions(code: &str) -> Vec<Function> {
    let mut starts: Vec<(usize, &str)> = Vec::new();
    let mut at = 0;
    for line in code.split_inclusive('\n') {
        if let Some(name) = opened(line) {
            starts.push((at, name));
        }
        at += line.len();
    }
    let ends = starts.iter().skip(1).map(|(at, _)| *at).chain([code.len()]);
    starts
        .iter()
        .zip(ends)
        .map(|((from, name), to)| {
            let body = &code[*from..to];
            let mut handed = handed(&body[body.find(name).unwrap_or(0)..]);
            let mut set_id = BTreeSet::new();
            for (at, _) in body.match_indices('\n') {
                let rest = body[at + 1..].trim_start();
                if let Some((pattern, over)) = gone_over(rest) {
                    let names = bound(pattern).into_iter().map(str::to_owned);
                    let carried = |name: &String| self::names(over, name);
                    if holds_a_set_id_mode(over) || set_id.iter().any(carried) {
                        set_id.extend(names);
                    } else if handed.iter().any(|name| self::names(over, name)) {
                        handed.extend(names);
                    }
                }
                let line = rest.lines().next().unwrap_or("");
                let bound = bound_to_a_set_id_mode(line, &["let ", "const "]);
                set_id.extend(bound.map(str::to_owned));
            }
            Function {
                name: (*name).to_owned(),
                body: body.to_owned(),
                handed,
                set_id,
            }
        })
        .collect()
}

/// The mode each plain set in `body` sets: a call of [`SETS`] whose
/// answer runs straight into `expect` or `unwrap`, and what it is
/// handed as the mode, the word given to `from_mode` or else its
/// last.
fn plainly_set(body: &str) -> Vec<&str> {
    SETS.iter()
        .flat_map(|set| body.match_indices(set).map(|(at, set)| at + set.len() - 1))
        .filter_map(|opens| {
            let closes = closes(body, opens)?;
            let answer = body[closes + 1..].trim_start();
            let plain = answer.starts_with(".expect(") || answer.starts_with(".unwrap()");
            let within = &body[opens + 1..closes];
            let mode = within.find("from_mode(").map_or_else(
                || parted(within).last().copied(),
                |at| {
                    let opens = at + "from_mode".len();
                    Some(&within[opens + 1..self::closes(within, opens)?])
                },
            );
            plain.then_some(mode?)
        })
        .collect()
}

/// What each call of `name` in `body` hands it, the line that opens
/// the function of that name aside.
fn handed_to<'a>(body: &'a str, name: &str) -> Vec<Vec<&'a str>> {
    body.match_indices(name)
        .filter(|(at, _)| !body[..*at].ends_with(of_a_name) && !body[..*at].ends_with("fn "))
        .filter(|(at, _)| body[at + name.len()..].starts_with('('))
        .filter_map(|(at, _)| {
            let opens = at + name.len();
            Some(parted(&body[opens + 1..closes(body, opens)?]))
        })
        .collect()
}

/// A file's tests, read: its path under the crate, the names its
/// `use` lines bring, and its functions, each holding as well the
/// names a `const` anywhere in the file binds to a set-id mode.
struct Read {
    /// The file, as the crate names it.
    file: String,
    /// Each name its `use` lines say.
    brought: BTreeSet<String>,
    /// Its functions.
    functions: Vec<Function>,
}

impl Read {
    /// `code`, the tests of `file`, read.
    fn of(file: &str, code: &str) -> Self {
        let code = uncommented(code);
        let brought = code
            .split(';')
            .filter(|said| said.trim_start().starts_with("use "))
            .flat_map(bound)
            .map(str::to_owned)
            .collect();
        let mut functions = functions(&code);
        let everywhere: Vec<String> = code
            .lines()
            .filter_map(|line| bound_to_a_set_id_mode(line, &["const "]))
            .map(str::to_owned)
            .collect();
        for function in &mut functions {
            function.set_id.extend(everywhere.iter().cloned());
        }
        Self {
            file: file.to_owned(),
            brought,
            functions,
        }
    }
}

/// Whether `word`, what a call is handed or a set is given as its
/// mode, holds a set-id mode as `function` reads it: one written
/// there, or a name bound to one that nothing masks.
fn is_set_id(function: &Function, word: &str) -> bool {
    let carried = |name: &String| {
        word.match_indices(name.as_str()).any(|(at, found)| {
            let (before, after) = (&word[..at], &word[at + found.len()..]);
            !before.ends_with(of_a_name) && !after.starts_with(of_a_name) && !masks(before)
        })
    };
    holds_a_set_id_mode(word) || function.set_id.iter().any(carried)
}

/// The plain setters among the tests `read`: each function's name
/// with its file, where it sets plainly a mode it was handed, or
/// hands a word it was handed to a plain setter its file sees.
fn plain_setters(read: &[Read]) -> BTreeSet<(String, String)> {
    let mut setters = BTreeSet::new();
    loop {
        let before = setters.len();
        for file in read {
            let seen = seen_by(file, &setters);
            for function in &file.functions {
                let passes = |word: &&str| function.handed.iter().any(|name| names(word, name));
                let sets = plainly_set(&function.body).iter().any(passes);
                let hands = seen.iter().any(|setter| {
                    handed_to(&function.body, setter)
                        .iter()
                        .any(|words| words.iter().any(passes))
                });
                if sets || hands {
                    setters.insert((function.name.clone(), file.file.clone()));
                }
            }
        }
        if setters.len() == before {
            return setters;
        }
    }
}

/// The plain setters `file` sees: its own, and each of another file
/// that its `use` lines name.
fn seen_by(file: &Read, setters: &BTreeSet<(String, String)>) -> BTreeSet<String> {
    setters
        .iter()
        .filter(|(name, of)| *of == file.file || file.brought.contains(name))
        .map(|(name, _)| name.clone())
        .collect()
}

/// Each place among the tests `read` that hands a set-id mode to a
/// set whose answer it doesn't take: the file, the function and what
/// it does there.
fn refused(read: &[Read]) -> Vec<(String, String)> {
    let setters = plain_setters(read);
    let mut found = Vec::new();
    for file in read {
        let seen = seen_by(file, &setters);
        for function in &file.functions {
            let mut say = |what: String| {
                found.push((file.file.clone(), format!("{}: {what}", function.name)));
            };
            for mode in plainly_set(&function.body) {
                if is_set_id(function, mode) {
                    say(format!("sets `{mode}` and runs the answer into a panic"));
                }
            }
            for setter in &seen {
                for words in handed_to(&function.body, setter) {
                    if let Some(mode) = words.iter().find(|word| is_set_id(function, word)) {
                        say(format!("hands `{mode}` to `{setter}`, which sets it so"));
                    }
                }
            }
        }
    }
    found
}

/// The tests of `text`, a source that runs: each tests module at its
/// own level, from the line that opens it to the first line after
/// that closes at the margin.
fn its_tests(text: &str) -> String {
    let mut within = false;
    let mut kept = Vec::new();
    for line in text.lines() {
        if within {
            within = line != "}";
            kept.push(line);
        } else {
            within = line.ends_with("mod tests {") && !line.starts_with(' ');
        }
    }
    kept.join("\n")
}

/// The crate's tests, each file's read: the files under `tests` but
/// for these, the files under `src` built for tests alone, whole, and
/// the tests module of each source that runs.
fn the_crates_tests() -> Vec<Read> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let runs = sources_that_run(&src());
    let mut found = Vec::new();
    walk(&src(), &[], &mut found);
    walk(&root.join("tests"), &["sources"], &mut found);
    found.sort();
    found
        .iter()
        .map(|path| {
            let text = std::fs::read_to_string(path).expect("a source");
            let file = path.strip_prefix(root).expect("a file of the crate");
            let tests = if runs.contains(path) {
                its_tests(&text)
            } else {
                text
            };
            Read::of(&file.display().to_string(), &tests)
        })
        .collect()
}

// A rig of the share's set a folder to 2770 and ran the answer into
// `expect`, so its cases failed in the build's sandbox at main, which
// refuses the bit, where the writers' gate, run outside one, had
// passed them. Held in the source, since no run before a merge
// refuses the bit.
#[test]
fn no_test_hands_a_set_id_mode_to_a_set_whose_answer_it_does_not_take() {
    let read = the_crates_tests();
    assert!(read.len() > 100, "the crate's tests are found");
    let (asked_first, refused): (Vec<_>, Vec<_>) = refused(&read)
        .into_iter()
        .partition(|(file, _)| ASKED_FIRST.iter().any(|(asked, ..)| asked == file));
    for (file, asks, why) in ASKED_FIRST {
        assert!(
            asked_first.iter().any(|(found, _)| found == file),
            "{file} hands no set-id mode to a plain setter now, so its line in \
             ASKED_FIRST is taken out"
        );
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file));
        assert!(
            names(&text.expect("a source"), asks),
            "{file} holds no `{asks}`, which its line in ASKED_FIRST says takes the \
             answer first ({why})"
        );
    }
    assert!(
        refused.is_empty(),
        "each of these sets a mode that holds a set-id bit and runs the answer \
         into `expect` or `unwrap`, which fails the case wherever the bit is \
         refused, as a build's sandbox refuses it: set the folder with \
         `stand_in::folder_set_to`, and where it answers with why, say that the \
         case judged nothing by it and end: {refused:#?}"
    );
}

/// What [`refused`] finds in one file of tests, `code`.
fn refused_in(code: &str) -> Vec<String> {
    let found = refused(&[Read::of("tests/planted.rs", code)]);
    found.into_iter().map(|(_, what)| what).collect()
}

/// The rig that failed at main, as it was written: a folder set to
/// the mode handed and the answer run into `expect`.
const RIG: &str = "
fn quest_in(dir: &Path, mode: u32) -> Quest {
    let folder = dir.join(\"record\");
    fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).expect(\"its mode set\");
    Quest::new(folder)
}
";

// The fault the rule is for, held as it stood: the rig handed 2770
// outright, and 2750 as one of a list a `for` goes over, written
// out there or bound to a name first.
#[test]
fn the_rig_that_failed_at_main_is_refused_by_each_case_that_hands_it_the_bit() {
    let cases = "
fn a_file_lands_at_the_mode_given() {
    for folder in [0o770, 0o2750, 0o755] {
        let quest = quest_in(dir.path(), folder);
    }
}

fn a_file_is_given_its_groups() {
    let quest = quest_in(dir.path(), 0o2770);
}

fn a_folders_mode_alone_says() {
    let folders = [
        (0o2770, true),
        (0o755, false),
    ];
    for (folder, worked) in folders {
        let quest = quest_in(dir.path(), folder);
    }
}

fn a_file_is_left_whole() {
    let quest = quest_in(dir.path(), 0o750);
}
";
    assert_eq!(
        refused_in(&format!("{RIG}{cases}")),
        [
            "a_file_lands_at_the_mode_given: hands `folder` to `quest_in`, which sets it so",
            "a_file_is_given_its_groups: hands `0o2770` to `quest_in`, which sets it so",
            "a_folders_mode_alone_says: hands `folder` to `quest_in`, which sets it so",
        ],
        "each case that hands the bit, and not the one that hands none"
    );
}

// The same rig as it stands now, and the two other ways the tree
// takes the answer: bound and judged, and tried again without the
// bit where refused. A plain setter handed a mode with the bit
// masked out of it is handed none.
#[test]
fn a_set_whose_answer_is_taken_is_handed_any_mode() {
    let taken = "
const PASSED_ON: u32 = 0o2000;

fn keep(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect(\"kept so\");
}

fn quest_in<C: Fn() + Copy>(dir: &Path, mode: u32, _case: C) -> Option<Quest> {
    let folder = dir.join(\"record\");
    if let Err(why) = folder_set_to(&folder, mode) {
        return None;
    }
    Some(Quest::new(folder))
}

fn a_group_is_handed_down_here() -> bool {
    let asked = fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o2770));
    handed_down(&asked, open_to(dir.path()))
}

fn moded(folder: &Path, mode: u32) {
    let set = |mode| fs::set_permissions(folder, fs::Permissions::from_mode(mode));
    match set(mode) {
        Err(error) if refused(&error) => set(mode & !0o2000).expect(\"made so\"),
        other => other.expect(\"made so\"),
    }
}

fn a_file_is_given_its_groups() {
    let Some(quest) = quest_in(dir.path(), 0o2770, case) else {
        return;
    };
    moded(&told, 0o2750);
    keep(&told, asked & !PASSED_ON);
    assert_eq!(gave(&file, 0o2750), Gave::Whole);
}
";
    assert_eq!(refused_in(taken), Vec::<String>::new());
}

// A set-id mode reaches a plain set through a setter that hands it
// on, by a name bound to it, from a file that brings the setter in,
// and written in the set itself, the stand-in's answer run into a
// panic among them.
#[test]
fn a_set_id_mode_is_followed_to_the_set_by_the_names_that_carry_it() {
    let rig = "
const WORKED: u32 = 0o2770;

fn keep(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect(\"kept so\");
}

fn a_scratch_kept(dir: &Path, mode: u32) -> PathBuf {
    keep(&dir.join(\"scratch\"), mode);
    dir.join(\"scratch\")
}

async fn nothing_is_shared_under(unshared: &[u32]) {
    for &kept in unshared {
        let scratch = a_scratch_kept(dir.path(), kept);
    }
}
";
    let cases = "
fn a_scratch_is_shared() {
    let scratch = a_scratch_kept(dir.path(), WORKED);
}

fn nothing_is_shared() {
    nothing_is_shared_under(&[0o2750, 0o2700]).await;
}

fn a_mode_of_its_own() {
    let passed_on = fs::Permissions::from_mode(0o770 | 0o2000);
    fs::set_permissions(path, passed_on).unwrap();
    folder_set_to(path, 0o4755).expect(\"set\");
}
";
    assert_eq!(
        refused_in(&format!("{rig}{cases}")),
        [
            "a_scratch_is_shared: hands `WORKED` to `a_scratch_kept`, which sets it so",
            "nothing_is_shared: hands `&[0o2750, 0o2700]` to `nothing_is_shared_under`, \
             which sets it so",
            "a_mode_of_its_own: sets `passed_on` and runs the answer into a panic",
            "a_mode_of_its_own: sets `0o4755` and runs the answer into a panic",
        ]
    );
    let other = "
use super::rig::{a_scratch_kept, record};

fn a_scratch_is_shared_elsewhere() {
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let kept = keep(&scratch, 0o2770);
}
";
    let found = refused(&[Read::of("src/rig.rs", rig), Read::of("src/other.rs", other)]);
    assert_eq!(
        found,
        [(
            "src/other.rs".to_owned(),
            "a_scratch_is_shared_elsewhere: hands `0o2770` to `a_scratch_kept`, which sets it so"
                .to_owned()
        )],
        "by the name its `use` brings, and not by one it doesn't bring"
    );
}

// A reading that took every mode for a set-id one would refuse the
// tree, and one that took none would pass it: held to modes it must
// take and words it must not.
#[test]
fn a_set_id_mode_is_told_from_a_mask_and_from_a_mode_that_holds_no_such_bit() {
    for held in [
        "0o2770",
        "0o4755",
        "0o6755",
        "0o3770",
        "0o02750",
        "0o770 | 0o2000",
    ] {
        assert!(holds_a_set_id_mode(held), "{held} holds a set-id bit");
    }
    for none in [
        "0o770",
        "0o1777",
        "0o100644",
        "mode & 0o7777",
        "mode & !0o2000",
        "kept & 0o7111 == 0",
        "0x2770",
        "2770",
    ] {
        assert!(!holds_a_set_id_mode(none), "{none} sets no set-id bit");
    }
    assert!(
        is_a_set_id_mode("fs::Permissions::from_mode(0o2770)"),
        "a mode made of a set-id literal is one"
    );
    assert!(
        !is_a_set_id_mode("a_scratch_kept(dir.path(), 0o2770)"),
        "a call that is handed one among other words is none itself"
    );
}

#[test]
fn the_tests_of_a_source_that_runs_are_its_tests_module_alone() {
    let source = "const SET: u32 = 0o2770;\nfn a() {}\n#[cfg(test)]\nmod tests {\n    \
                  fn b() {}\n}\nfn c() {}\n";
    assert_eq!(its_tests(source), "    fn b() {}\n}");
}
