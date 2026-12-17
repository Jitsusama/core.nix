//! The numbers the page of a link gives a link's frames, read against
//! the kinds of frame the crate reads.
//!
//! The page lists the lines a link says, a numbered section a kind of
//! frame, and only the page numbers them: the code names its kinds
//! and counts none. Two heads that each lay a frame each take the
//! next number, git joins their pages with no conflict, and the page
//! then says one number twice with every other test passing. So the
//! list is read as it stands. Its numbers run from 1, none borne
//! twice and none passed over. Each section opens on a kind of frame
//! the crate reads, or says that no end says its frame yet, and no
//! two open on one kind. Each kind the crate reads is quoted in a
//! section. What fails names the page, the number and the line of
//! each section it is about.
//!
//! It is a module of `written.rs`, which is full, and no program of
//! its own: the programs that read the pages stay those every list
//! of them names. It calls only what the crate makes public, as they
//! do. The page it reads is named in `written.rs`: the pages' own
//! cases find a page's readers by the programs' own files, and a
//! file under a folder that is no program's is one no run names.

use std::path::Path;

use mycelium::link::Frame;

// The page that lists a link's frames, under the crate's folder.
use super::LINK_PAGE as PAGE;

/// The line of the page that its list of frames follows.
const LINES_FOLLOW: &str = "The lines are:";

/// What a section says of a frame the page is written ahead of, which
/// the crate reads no kind for.
const NOT_YET: &str = "No end says this frame yet.";

/// One section of the list: what the page says of one kind of frame.
#[derive(Debug)]
struct Section {
    /// The number it bears.
    number: usize,
    /// The line of the page it opens on, the page's first being 1.
    line: usize,
    /// The kind of frame it opens on, as the page quotes it.
    kind: String,
    /// Its words. The page wraps its lines, so a run of spaces of any
    /// kind counts as one.
    words: String,
}

/// The sections of the list of frames in `page`, in its order. Each
/// opens at the margin on its number and a quoted frame, as `N.` and
/// `{"Kind": ...}` or `"Kind"`, the lines under it are indented, and
/// the first line at the margin that opens on no digit ends the list.
/// A page without the list, or a line of it that opens on a digit and
/// on no section, would leave a number unread and the list sound for
/// another reason, so the reading stops there, naming the line.
fn sections_of(page: &str) -> Result<Vec<Section>, String> {
    let mut lines = page.lines().enumerate().map(|(at, line)| (at + 1, line));
    if !lines.any(|(_, line)| line == LINES_FOLLOW) {
        return Err(format!("{PAGE} has no line «{LINES_FOLLOW}»"));
    }
    let mut sections: Vec<Section> = Vec::new();
    for (at, line) in lines {
        if line.starts_with(' ') {
            if let Some(section) = sections.last_mut() {
                section.words.push(' ');
                section.words.push_str(line);
            }
        } else if line.starts_with(|first: char| first.is_ascii_digit()) {
            let opened = line.split_once(". ").and_then(|(number, opening)| {
                let quoted = opening.strip_prefix('`')?;
                let named = quoted.strip_prefix('{').unwrap_or(quoted);
                let (kind, _) = named.strip_prefix('"')?.split_once('"')?;
                Some((number.parse::<usize>().ok()?, kind, opening))
            });
            let Some((number, kind, opening)) = opened else {
                return Err(format!(
                    "{PAGE}'s line {at} opens a section of the list on no number and frame, \
                     `N.` and `{{\"Kind\": ...}}` or `\"Kind\"`: {line}"
                ));
            };
            sections.push(Section {
                number,
                line: at,
                kind: kind.to_owned(),
                words: opening.to_owned(),
            });
        } else if !line.is_empty() {
            break;
        }
    }
    for section in &mut sections {
        let words: Vec<&str> = section.words.split_whitespace().collect();
        section.words = words.join(" ");
    }
    Ok(sections)
}

/// What is wrong in `sections`, the list of a link whose kinds of
/// frame are `kinds`: a sentence for each fault, in the list's order,
/// the kinds it quotes nowhere last, and none where it is sound.
fn faults_of(sections: &[Section], kinds: &[String]) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, section) in sections.iter().enumerate() {
        let Section {
            number,
            line,
            kind,
            words,
        } = section;
        let before = &sections[..at];
        let follows = before.last().map_or(1, |last| last.number + 1);
        if *number != follows {
            let borne = before.iter().find(|first| first.number == *number);
            faults.push(borne.map_or_else(
                || {
                    format!(
                        "{PAGE} numbers the section at line {line} (`{kind}`) {number}, where \
                         {follows} follows the section before it"
                    )
                },
                |first| {
                    format!(
                        "{PAGE} numbers two sections {number}: line {} (`{}`) and line {line} \
                         (`{kind}`)",
                        first.line, first.kind
                    )
                },
            ));
        }
        if let Some(first) = before.iter().find(|first| first.kind == *kind) {
            faults.push(format!(
                "{PAGE} opens two sections on `{kind}`: {} at line {} and {number} at line {line}",
                first.number, first.line
            ));
        }
        let read = kinds.contains(kind);
        let not_yet = words.contains(NOT_YET);
        if read && not_yet {
            faults.push(format!(
                "{PAGE}'s section {number}, at line {line}, says «{NOT_YET}» of `{kind}`, a kind \
                 of frame the crate reads"
            ));
        } else if !read && !not_yet {
            faults.push(format!(
                "{PAGE}'s section {number}, at line {line}, opens on `{kind}`, no kind of frame \
                 the crate reads, and doesn't say «{NOT_YET}»"
            ));
        }
    }
    let said: Vec<&str> = (sections.iter())
        .map(|section| section.words.as_str())
        .collect();
    let said = said.join(" ");
    for kind in kinds {
        if !said.contains(&format!("\"{kind}\"")) && !said.contains(&format!("`{kind}`")) {
            faults.push(format!(
                "{PAGE} quotes `{kind}`, a kind of frame the crate reads, in no section of its \
                 list"
            ));
        }
    }
    faults
}

/// The kinds of frame the crate reads off a link, by the names a line
/// says them. No call of the crate lists them, so they are read from
/// what it says of a frame of a kind it has none of, which names each
/// kind it has.
fn kinds() -> Vec<String> {
    let unread = serde_json::from_str::<Frame>("\"\"")
        .expect_err("a frame of a kind with no name is read as none")
        .to_string();
    let kinds: Vec<String> = (unread.split_once("expected one of "))
        .map(|(_, named)| named.split('`').skip(1).step_by(2))
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .collect();
    assert!(
        kinds.len() > 30
            && ["Hello", "Carries"]
                .iter()
                .all(|kind| kinds.iter().any(|read| read == kind)),
        "the crate names its kinds of frame where it reads a frame of none of them: {unread}"
    );
    kinds
}

// Two heads each laid a frame on the link and each numbered its
// section 40. Git joined their pages with no conflict, the page said
// 40 twice, and no test held a number to one section.
#[test]
fn what_is_written_of_a_links_frames_numbers_each_kind_once_as_the_crate_reads_it() {
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .unwrap_or_else(|error| panic!("{PAGE} can't be read: {error}"));
    let sections = sections_of(&page).unwrap_or_else(|unread| panic!("{unread}"));
    let faults = faults_of(&sections, &kinds());
    assert!(
        faults.is_empty(),
        "{PAGE}'s list of a link's frames, against the kinds the crate reads:\n{}",
        faults.join("\n")
    );
}

// The real list is sound, so only a list made here reaches what a
// fault says: a number two sections bear, as two heads' pages joined
// say it, a section of a frame the crate has no kind for, and a kind
// the list never quotes, since it ended a line sooner.
#[test]
fn a_number_two_sections_bear_is_named_with_the_page_and_the_line_of_each() {
    let page = [
        "The lines are:",
        "",
        r#"1. `{"Hello": {"machine"}}`: who this end is,"#,
        "   always first.",
        r#"2. `{"Regrow": {"ask"}}`: regrow a session, answered"#,
        r#"   `{"Started": {"ask"}}`."#,
        "",
        "   A second paragraph of it.",
        r#"2. `{"Got": {"ids"}}`: the lines a worker kept."#,
        r#"3. `{"Lamp": {"lit"}}`: a frame the crate has no kind for."#,
        r#"4. `{"Glimpse": {"ask"}}`: a read of a daemon. No end says"#,
        "   this frame yet.",
        r#"5. `"HandedOver"`: the machine has handed over."#,
        "",
        "The list ends at this line.",
        r#"6. `{"Have": {"messages"}}`: no section of the list."#,
    ]
    .join("\n");
    let kinds = ["Hello", "Regrow", "Started", "Got", "HandedOver", "Have"].map(str::to_owned);
    let sections = sections_of(&page).expect("a list of six sections");
    assert_eq!(
        faults_of(&sections, &kinds),
        [
            format!("{PAGE} numbers two sections 2: line 5 (`Regrow`) and line 9 (`Got`)"),
            format!(
                "{PAGE}'s section 3, at line 10, opens on `Lamp`, no kind of frame the crate \
                 reads, and doesn't say «{NOT_YET}»"
            ),
            format!(
                "{PAGE} quotes `Have`, a kind of frame the crate reads, in no section of its list"
            ),
        ],
        "wanted each fault said with the page, the number and the line of each section it is \
         about, and nothing said of a sound section"
    );
    let unopened = "The lines are:\n1. Hello, which no frame is quoted for.\n";
    assert_eq!(
        sections_of(unopened).err(),
        Some(format!(
            "{PAGE}'s line 2 opens a section of the list on no number and frame, `N.` and \
             `{{\"Kind\": ...}}` or `\"Kind\"`: 1. Hello, which no frame is quoted for."
        )),
        "wanted the reading stopped at a line of the list that opens on a digit and no section"
    );
}
