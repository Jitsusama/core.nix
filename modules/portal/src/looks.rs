//! What sessions point Joel at, as the finder lists it: a look is a
//! page, a pull request or a file a session wants him to see, which
//! its harness raises as the session's want at the node (`ask.look`
//! of its `wants`; a harness from before it said one in the want's
//! words alone, "Look: TITLE" and a last line "Open: TARGET").
//!
//! A harness that says them so also says every look it or its
//! quest has standing in its presence (`presence.looks`), on every
//! machine, home too, where only a room raises a want of one. Both
//! are read, and a look both say is listed once, with the words
//! its want carries.
//!
//! They're read from the node as the cells are, never from a file of
//! the machine the portal runs on, so the list is the same wherever
//! a portal is opened: a look a room laid is listed on the laptop,
//! on the Mac and through ssh alike. Each is a word from outside:
//! its title and its target are drawn on one line, and its target is
//! never run by the portal. An address on the web is opened, on his
//! Return, by the desktop's own opener (opener.rs), and so is a file
//! of words or a picture that lies on the machine the portal runs
//! on (here.rs), or a copy of one that lies on another, where its
//! look names one (whole.rs); anything else is only ever said, or
//! leads to the cell of the session that points at it.

use serde_json::Value;
use terminal_kit::layout::one_line;

use crate::cells;

pub mod answer;
mod here;
pub mod offers;
mod web;
pub mod whole;

pub use answer::Answer;
pub use offers::Offers;
use web::{on_the_web, plain};
pub use whole::Whole;

/// How the harness words a want that is a look, where it says no
/// look of its own.
const TITLED: &str = "Look: ";
const OPENS: &str = "Open: ";

/// The most letters of a file a want carries, as the harness holds
/// it: a want that says more is none the harness raised, and none of
/// it is read.
const TEXT_MOST: usize = 32_000;

/// The most looks a session says stand, as the harness holds them:
/// a presence that lists more is read no further.
const STANDING_MOST: usize = 16;

/// What a look points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A pull request, on the web.
    Pull,
    /// Any other page on the web.
    Page,
    /// A file whose words the want carries.
    File,
    /// A file on the machine the portal runs on, where its session
    /// runs too: its path names the file itself.
    Here,
    /// Something on the session's own machine that the want carries
    /// nothing of: a path, a diff or a terminal there.
    There,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Pull => "pull request",
            Self::Page => "page",
            Self::File => "file",
            Self::Here => "file on this machine",
            Self::There => "on its machine",
        }
    }
}

/// One thing a session points him at, as the node says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    /// What tells it from every other: the look's own id and what
    /// it points at where its session's presence says them
    /// (`named`), and else the node's key for the
    /// session that wants it, which wants one thing at a time.
    pub key: String,
    /// The address of that session's cell, or nothing where the node
    /// holds none for it.
    pub address: Option<String>,
    /// What that cell is called, or the session's id where the node
    /// holds no cell for it.
    pub by: String,
    /// What it is, on one line.
    pub title: String,
    pub kind: Kind,
    /// What it points at, on one line: an address on the web, or a
    /// path on the session's own machine.
    pub target: String,
    /// The file whole, where the look names a copy of it that a
    /// quest's folder holds on every machine the quest is on.
    pub whole: Option<whole::Kept>,
    /// A file's words, where the want carries them.
    pub text: Option<String>,
    /// Whether those are only the file's start.
    pub cut: bool,
    /// Whether it asks him to pick something: it offers more than
    /// having been seen, which a look that asks nothing offers alone.
    pub asks: bool,
    /// What it offers him and says of itself, kept apart so a look
    /// stays near the size of the finder's other rows.
    pub offers: Box<Offers>,
    /// What tells its session he saw it, where seeing it is all it
    /// asks and the node holds its cell: its want named, or the
    /// look itself where only a presence says it.
    pub answer: Option<Answer>,
    /// Since when the session has wanted it, as `cells::instant` puts
    /// it; none where the node wrote what that can't read.
    at: Option<String>,
    /// How long ago that was, as a wait is said.
    pub ago: String,
}

impl Look {
    /// The file's words a line at a time, each on one line whatever
    /// it holds; none for a look that carries no words.
    pub fn lines(&self) -> impl Iterator<Item = String> + '_ {
        let text = self.text.as_deref().unwrap_or_default();
        text.lines()
            .map(|line| one_line(line).trim_end().to_owned())
    }
}

/// Whether a want offers him more than having seen its look: more
/// than one choice, or one whose value isn't the harness's `seen`.
fn asking(wants: &Value) -> bool {
    let choices = wants["ask"]["choices"].as_array();
    choices.is_some_and(|choices| match choices.as_slice() {
        [] => false,
        [only] => only["value"] != "seen",
        _ => true,
    })
}

/// One look a session's presence says stands.
struct Stood {
    id: String,
    title: String,
    kind: Kind,
    target: String,
    /// Its whole file, where it names a copy of one (whole.rs).
    whole: Option<whole::Kept>,
    asks: bool,
    offers: Offers,
    at: Option<String>,
    /// What tells its session he saw it, less the session's cell.
    seen: Option<Answer>,
}

/// The looks a session's presence says it or its quest has standing
/// (`presence.looks`), as far as the most a harness says. One with
/// no id or no title is none. It carries no file's words, so a file
/// is on its machine unless a want of the session's carries them,
/// and is opened where that machine is this one (here.rs) or by
/// the copy it names (whole.rs).
fn standing(session: &Value) -> Vec<Stood> {
    let text = |field: &Value| one_line(field.as_str().unwrap_or("")).trim().to_owned();
    let stood = |given: &Value| {
        let (id, title, target) = (
            text(&given["id"]),
            text(&given["title"]),
            text(&given["target"]),
        );
        let said = text(&given["kind"]);
        let kind = on_the_web(&said, &target).unwrap_or_else(|| {
            let lies = here::lies(session, &said, &target);
            if lies { Kind::Here } else { Kind::There }
        });
        (!id.is_empty() && !title.is_empty()).then(|| Stood {
            id,
            title,
            kind,
            target,
            whole: whole::named(&given["copy"]),
            asks: given["asks"] == Value::Bool(true),
            offers: offers::stood(given),
            at: cells::instant(given["at"].as_str().unwrap_or("")),
            seen: answer::stood(given),
        })
    };
    let listed = session["presence"]["looks"].as_array();
    let listed = listed.into_iter().flatten().take(STANDING_MOST);
    listed.filter_map(stood).collect()
}

/// The key of a look its session's presence gives an id: the id
/// with what it points at, both the saying session's own words. One
/// look a quest's sessions all say has one of each, so it is one
/// row; a session that says another's id over something else is a
/// row of its own and hides nothing.
fn named(id: &str, target: &str) -> String {
    format!("look:{id} {target}")
}

/// What the want of a session says of its look: its title, its
/// kind, its target and its words, from the look the want carries
/// or else from its wording.
fn pointed(session: &Value) -> Option<(String, Kind, String, Option<String>, bool)> {
    let wants = &session["wants"];
    let text = |field: &Value| one_line(field.as_str().unwrap_or("")).trim().to_owned();
    let given = &wants["ask"]["look"];
    let (title, said, target) = if given.is_object() {
        (
            text(&given["title"]),
            text(&given["kind"]),
            text(&given["target"]),
        )
    } else {
        let said = wants["said"].as_str().unwrap_or("");
        let last = wants["asked"].as_str().unwrap_or("").lines().last();
        let title = said.strip_prefix(TITLED)?;
        let target = last.unwrap_or("").strip_prefix(OPENS)?;
        (
            one_line(title).trim().to_owned(),
            String::new(),
            one_line(target).trim().to_owned(),
        )
    };
    if title.is_empty() {
        return None;
    }
    let words = given["text"].as_str();
    let words =
        words.filter(|words| !words.trim().is_empty() && words.chars().count() <= TEXT_MOST);
    let kind = match (said.as_str(), on_the_web(&said, &target)) {
        ("file", _) if words.is_some() => Kind::File,
        (file, None) if here::lies(session, file, &target) => Kind::Here,
        (_, Some(kind)) => kind,
        // A want that only words a look names one on the web.
        ("", None) if !given.is_object() => return None,
        _ => Kind::There,
    };
    let carried = (kind == Kind::File)
        .then(|| words.map(str::to_owned))
        .flatten();
    let cut = carried.is_some() && given["cut"] == Value::Bool(true);
    Some((title, kind, target, carried, cut))
}

/// Every look among the sessions the node lists, the newest first,
/// and after them any whose instant can't be read; `cell` says the
/// address and the name of the cell of a session, by its id, and
/// `now` is in seconds since 1970.
///
/// Each session's want that is a look comes first, under the id
/// its own presence gives what it points at, and then every look
/// a presence says stands that isn't listed by then: one a quest's
/// sessions all say is listed once, by the first that says it.
pub fn among(
    sessions: &[Value],
    now: i64,
    cell: impl Fn(&str) -> Option<(String, String)>,
) -> Vec<Look> {
    let whose = |session: &Value| {
        let key = session["key"].as_str()?;
        let id = key.strip_prefix("session:")?;
        let key = key.to_owned();
        Some(match cell(id) {
            Some((address, name)) => (key, Some(address), name),
            None => (key, None, one_line(id).trim().to_owned()),
        })
    };
    let ago = |at: &Option<String>| {
        let waited = at.as_deref().and_then(|at| cells::waited(at, now));
        waited.unwrap_or_default()
    };
    let wanted = |session: &Value| {
        let (key, address, by) = whose(session)?;
        let wants = &session["wants"];
        let (title, kind, target, text, cut) = pointed(session)?;
        let at = cells::instant(wants["since"].as_str().unwrap_or(""));
        let mut stood = standing(session).into_iter();
        let said = stood.find(|stood| stood.target == target);
        let copy = whole::named(&wants["ask"]["look"]["copy"]);
        Some(Look {
            whole: copy.or_else(|| said.as_ref()?.whole.clone()),
            key: said.map_or(key, |stood| named(&stood.id, &stood.target)),
            answer: address
                .as_deref()
                .and_then(|cell| answer::seen(wants, cell)),
            address,
            by,
            title,
            kind,
            target,
            text,
            cut,
            asks: asking(wants),
            offers: Box::new(offers::wanted(wants)),
            ago: ago(&at),
            at,
        })
    };
    let mut all: Vec<Look> = sessions.iter().filter_map(wanted).collect();
    for session in sessions {
        let Some((_, address, by)) = whose(session) else {
            continue;
        };
        for stood in standing(session) {
            let key = named(&stood.id, &stood.target);
            if all.iter().any(|look| look.key == key) {
                continue;
            }
            all.push(Look {
                key,
                address: address.clone(),
                by: by.clone(),
                title: stood.title,
                kind: stood.kind,
                target: stood.target,
                whole: stood.whole,
                text: None,
                cut: false,
                asks: stood.asks,
                offers: Box::new(stood.offers),
                answer: (address.clone().zip(stood.seen))
                    .map(|(address, seen)| Answer { address, ..seen }),
                ago: ago(&stood.at),
                at: stood.at,
            });
        }
    }
    all.sort_by(|one, other| (&other.at, &one.key).cmp(&(&one.at, &other.key)));
    all
}

/// What the line says of a look he asked to open that nothing here
/// opens: an address on the web whole, which his terminal opens
/// under the mouse, the path of a file on this machine, and of
/// anything else where it is to be read.
pub fn said(look: &Look) -> String {
    match look.kind {
        Kind::Pull | Kind::Page | Kind::Here => look.target.clone(),
        Kind::File if look.cut => {
            "nothing opens a file's words whole yet: its start is beside the list".to_owned()
        }
        // Words carried to their end are opened on a desk
        // (whole.rs): this is said where the portal runs on none.
        Kind::File => {
            "nothing here opens a file's words: they are whole beside the list".to_owned()
        }
        Kind::There => "nothing to open here: it's on its cell's machine".to_owned(),
    }
}

/// What of a look the desktop's opener is handed, where it is no
/// longer than an opener takes: the address of a page on the web,
/// or the path of a file on this machine that is words or a
/// picture, by its name and by what it opens with, and stands
/// there now, a plain file (here.rs). Nothing
/// else of a look's names the same thing on the machine he is at.
/// A page whose host isn't plainly named is said and not opened.
pub fn opens(look: &Look) -> Option<&str> {
    let target = look.target.as_str();
    let opens = match look.kind {
        Kind::Pull | Kind::Page => plain(target),
        Kind::Here => here::holds(target),
        Kind::File | Kind::There => false,
    };
    let fits = target.chars().count() <= crate::opener::MOST;
    (opens && fits).then_some(target)
}

/// What a look being opened is called on the line: a page by its
/// address, and a file here by its name alone, since its path is
/// whole beside the list and a line has no room for most. Where
/// it is `copy` that opens, a file's copy out of its quest's
/// folder, the name is the copy's own: the look's target is its
/// session's word as the copy is, and the two need not agree.
/// Words its want carried are the target's own, called by its name.
pub fn called<'look>(look: &'look Look, copy: Option<&'look Whole>) -> &'look str {
    fn name(path: &str) -> Option<&str> {
        std::path::Path::new(path).file_name()?.to_str()
    }
    let named = match copy {
        Some(Whole::Copy(kept) | Whole::Either(kept, _)) => name(&kept.path),
        Some(Whole::Words(_)) => name(&look.target),
        None if look.kind == Kind::Here => name(&look.target),
        None => None,
    };
    named.unwrap_or(&look.target)
}

/// Whether a look answers what's typed: its title, what it points
/// at, its kind or the cell that wants it holds every word of it,
/// whatever the case.
pub fn answers(look: &Look, typed: &str) -> bool {
    let (title, target, by) = (&look.title, &look.target, &look.by);
    let said = format!("{title} {target} {by} {}", look.kind.word()).to_lowercase();
    let mut typed = typed.split_whitespace();
    typed.all(|word| said.contains(&word.to_lowercase()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The instant the looks are read at: noon on the eighth of
    /// December 2026, in seconds since 1970.
    const NOON: i64 = 1_796_731_200;

    /// The looks among some sessions, with the one cell this node
    /// holds for a session called by its name.
    fn pointed_at(sessions: &Value) -> Vec<Look> {
        let sessions = sessions.as_array().cloned().unwrap_or_default();
        among(&sessions, NOON, |id| {
            (id == "s1").then(|| ("MIRROR".to_owned(), "The Mirror Builds".to_owned()))
        })
    }

    fn wanting(id: &str, since: &str, look: &Value) -> Value {
        json!({"key": format!("session:{id}"), "kind": "session",
            "wants": {"since": since, "said": "Look: worded", "ask": {"look": look}}})
    }

    #[test]
    fn the_looks_are_read_newest_first_each_with_what_it_points_at() {
        let pull = "https://git.example/tern/nest/pull/12";
        let page = json!({"title": "The tracker", "target": "https://tern.example/plan"});
        let opened = json!({"title": "Mirror rebuilt", "kind": "pr", "target": pull});
        let file = json!({"title": "The plan", "kind": "file", "target": "/work/plan.md",
            "text": "# Plan\n\nfirst\u{1b}[31m step\n", "cut": true});
        let there = json!({"title": "Its window", "kind": "terminal", "target": "s4"});
        let all = pointed_at(&json!([
            wanting("s1", "2026-12-08T11:00:00Z", &opened),
            wanting("s2", "2026-12-08T11:58:00Z", &page),
            wanting("s3", "2026-12-07T09:00:00Z", &file),
            wanting("s4", "last week", &there),
            // A want that points at nothing is no look, nor is a
            // session that wants nothing.
            {"key": "session:s5", "wants": {"since": "2026-12-08T11:59:00Z",
                "said": "Which rooms?", "asked": "Which rooms?"}},
            {"key": "session:s6"},
        ]));
        let read: Vec<_> = all
            .iter()
            .map(|one| (&*one.title, one.kind, &*one.ago, &*one.by))
            .collect();
        assert_eq!(
            read,
            [
                ("The tracker", Kind::Page, "2 min", "s2"),
                ("Mirror rebuilt", Kind::Pull, "1 h", "The Mirror Builds"),
                ("The plan", Kind::File, "1 d", "s3"),
                ("Its window", Kind::There, "", "s4"),
            ],
            "the newest is first, and one with no instant read is last"
        );
        assert_eq!(all[1].address.as_deref(), Some("MIRROR"), "its cell's");
        assert_eq!(all[0].address, None, "a session with no cell held");
        assert_eq!(all[1].target, pull);
        assert_eq!(all[1].key, "session:s1");
        // Asked to open one, the line says an address on the web
        // whole, and of the others that nothing opens them here.
        let said: Vec<String> = all.iter().map(said).collect();
        assert_eq!(said[0], "https://tern.example/plan");
        assert_eq!(said[1], pull);
        assert!(
            said[2].starts_with("nothing opens a file's words"),
            "{}",
            said[2]
        );
        // Words carried to their end are said to be whole there.
        let whole = Look {
            cut: false,
            ..all[2].clone()
        };
        let unopened = "nothing here opens a file's words: they are whole beside the list";
        assert_eq!(super::said(&whole), unopened);
        assert!(said[3].starts_with("nothing to open here"), "{}", said[3]);
        // Only a page on the web is opened where he is, and one
        // whose address an opener is handed whole.
        let opened: Vec<_> = all.iter().map(opens).collect();
        let page = "https://tern.example/plan";
        assert_eq!(opened, [Some(page), Some(pull), None, None]);
        let mut long = all[0].clone();
        long.target = format!("https://tern.example/{}", "a".repeat(crate::opener::MOST));
        assert_eq!(opens(&long), None, "an address past the most");
        long.target.truncate(crate::opener::MOST);
        assert_eq!(opens(&long), Some(long.target.as_str()), "one at the most");
        // A host that reads as one and opens another is only said.
        let mut sly = all[0].clone();
        for (target, opened) in [
            ("https://tern.example@nest.example/plan", false),
            ("https://tern.example\\nest.example/plan", false),
            ("https://tern.example/plan\\2", false),
            ("https://tern.example/plan@2", true),
            ("https://tern.example?by=a@b", true),
            ("https://tern.example#a@b", true),
        ] {
            target.clone_into(&mut sly.target);
            assert_eq!(opens(&sly).is_some(), opened, "{target}");
        }
        // A file's words are its own a line at a time, each drawn
        // on one line whatever it holds, and said to be cut short.
        let lines: Vec<String> = all[2].lines().collect();
        assert_eq!(lines, ["# Plan", "", "first[31m step"]);
        assert!(all[2].cut, "a file cut at its end wasn't said to be");
        assert_eq!(all[0].lines().count(), 0, "a page carried words");
    }

    /// A session that says what stands in its presence, and wants
    /// nothing.
    fn saying(id: &str, looks: &Value) -> Value {
        json!({"key": format!("session:{id}"), "kind": "session",
            "presence": {"looks": looks}})
    }

    #[test]
    fn a_look_a_presence_says_stands_is_listed_once_with_its_want_s_words() {
        let pull = "https://git.example/tern/nest/pull/12";
        let plan = json!({"id": "L1", "title": "The plan", "kind": "file",
            "target": "/work/plan.md", "at": "2026-12-08T11:00:00Z", "state": "waiting"});
        let rebuilt = json!({"id": "L2", "title": "Mirror rebuilt", "kind": "pr",
            "target": pull, "at": "2026-12-08T11:30:00Z", "state": "opened", "asks": true});
        let tracker = json!({"id": "L3", "title": "The tracker", "kind": "page",
            "target": "https://tern.example/plan", "at": "2026-12-08T11:58:00Z"});
        // The session with a cell wants its file seen and carries
        // its words; it and another of its quest both say the pull
        // request stands.
        let file = json!({"title": "The plan", "kind": "file", "target": "/work/plan.md",
            "text": "# Plan\n"});
        let mut wants = wanting("s1", "2026-12-08T11:00:00Z", &file);
        wants["presence"] = json!({"looks": [plan, rebuilt]});
        // One more says the pull request's id over a page of its
        // own, and before the others: it is a row of its own.
        let other = json!({"id": "L2", "title": "Not the mirror", "kind": "page",
            "target": "https://tern.example/other", "at": "2026-12-08T10:00:00Z"});
        let all = pointed_at(&json!([
            saying("s5", &json!([other])),
            saying("s2", &json!([rebuilt, tracker])),
            wants,
            // What says no id, no title or nothing read is none,
            // as is what stands where no list does.
            saying(
                "s3",
                &json!([
                    {"title": "No id", "kind": "page", "target": pull},
                    {"id": "L4", "title": " ", "kind": "page", "target": pull},
                    {"id": 5, "title": "A number", "kind": "page", "target": pull},
                    "L6",
                    null,
                ])
            ),
            saying("s4", &json!({"id": "L7", "title": "No list"})),
        ]));
        let read: Vec<_> = all
            .iter()
            .map(|one| {
                (
                    &*one.key,
                    &*one.title,
                    one.kind,
                    &*one.ago,
                    &*one.by,
                    one.asks,
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                (
                    "look:L3 https://tern.example/plan",
                    "The tracker",
                    Kind::Page,
                    "2 min",
                    "s2",
                    false
                ),
                (
                    "look:L2 https://git.example/tern/nest/pull/12",
                    "Mirror rebuilt",
                    Kind::Pull,
                    "30 min",
                    "s2",
                    true
                ),
                (
                    "look:L1 /work/plan.md",
                    "The plan",
                    Kind::File,
                    "1 h",
                    "The Mirror Builds",
                    false
                ),
                (
                    "look:L2 https://tern.example/other",
                    "Not the mirror",
                    Kind::Page,
                    "2 h",
                    "s5",
                    false
                ),
            ],
            "each once, by the first that says it, a want's under its look's id"
        );
        assert_eq!(all[2].text.as_deref(), Some("# Plan\n"), "its want's words");
        assert_eq!(all[1].target, pull);
        assert_eq!(all[1].address, None, "a session with no cell held");
        // A file only a presence says carries no words here, so it
        // is on its machine; and a presence is read no further than
        // the most a harness says.
        let alone = pointed_at(&json!([saying("s1", &json!([plan]))]));
        let said: Vec<_> = alone.iter().map(|one| (one.kind, &one.text)).collect();
        assert_eq!(said, [(Kind::There, &None)]);
        assert_eq!(alone[0].address.as_deref(), Some("MIRROR"), "its cell's");
        let many: Vec<Value> = (0..=STANDING_MOST)
            .map(|count| json!({"id": format!("M{count}"), "title": "One of many"}))
            .collect();
        let most = pointed_at(&json!([saying("s1", &Value::Array(many))]));
        assert_eq!(most.len(), STANDING_MOST);
        assert!(
            most.iter()
                .all(|one| one.key != named(&format!("M{STANDING_MOST}"), "")),
            "the one past the most was read"
        );
    }

    /// A session's record cut to some fields as the node cuts one:
    /// its key and its kind, and what stands at each path of
    /// dotted steps, whole.
    fn cut_to(record: &Value, fields: &[&str]) -> Value {
        let mut kept = json!({"key": record["key"], "kind": record["kind"]});
        for field in fields {
            let held = field.split('.').fold(record, |held, step| &held[step]);
            if held.is_null() {
                continue;
            }
            let mut into = &mut kept;
            for step in field.split('.') {
                into = &mut into[step];
            }
            *into = held.clone();
        }
        kept
    }

    #[test]
    fn a_look_is_read_whole_from_the_fields_the_node_is_asked_for() {
        let file = json!({"title": "The plan", "kind": "file", "target": "/work/plan.md",
            "text": "# Plan\n", "cut": true});
        let mut carried = wanting("s1", "2026-12-08T11:00:00Z", &file);
        carried["here"] = json!(true);
        carried["wants"]["ask"]["choices"] = json!([{"value": "keep"}, {"value": "drop"}]);
        carried["presence"] = json!({"fence": "strict", "looks": [{"id": "L9",
            "title": "Mirror rebuilt", "kind": "pr", "at": "2026-12-08T11:45:00Z",
            "target": "https://git.example/tern/nest/pull/12"},
            {"id": "L8", "title": "Its notes", "kind": "file",
            "at": "2026-12-08T10:00:00Z", "target": "/work/notes.md"}]});
        let worded = json!({"key": "session:s2", "kind": "session", "wants": {
            "since": "2026-12-08T11:30:00Z", "said": "Look: The tracker",
            "asked": "Open: https://tern.example/plan"}});
        let whole = json!([carried, worded]);
        let asked: Vec<Value> = [&whole[0], &whole[1]]
            .into_iter()
            .map(|record| cut_to(record, &crate::node::LINES))
            .collect();
        let read = pointed_at(&Value::Array(asked));
        assert_eq!(
            read,
            pointed_at(&whole),
            "the ask left out what a look holds"
        );
        let said: Vec<_> = read
            .iter()
            .map(|one| (&*one.title, one.kind, &*one.ago, one.asks, one.cut))
            .collect();
        assert_eq!(
            said,
            [
                ("Mirror rebuilt", Kind::Pull, "15 min", false, false),
                ("The tracker", Kind::Page, "30 min", false, false),
                ("The plan", Kind::File, "1 h", true, true),
                ("Its notes", Kind::Here, "2 h", false, false),
            ]
        );
    }

    #[test]
    fn a_look_asks_where_its_want_offers_more_than_having_been_seen() {
        let look = json!({"title": "The tracker", "target": "https://tern.example/plan"});
        let asks = |choices: Value| {
            let mut session = wanting("s1", "2026-12-08T11:00:00Z", &look);
            session["wants"]["ask"]["choices"] = choices;
            pointed_at(&json!([session]))[0].asks
        };
        let (seen, kept) = (json!({"value": "seen"}), json!({"value": "keep"}));
        assert!(!asks(Value::Null), "a look that offers nothing asked");
        assert!(!asks(json!([])), "a look that offers nothing asked");
        assert!(!asks(json!([seen])), "having been seen was a pick");
        assert!(asks(json!([kept])), "one pick that isn't seeing it");
        assert!(asks(json!([seen, kept])), "two picks");
    }

    #[test]
    fn a_want_that_only_words_a_look_is_one_where_it_opens_something_on_the_web() {
        let worded = |said: &str, asked: &str| {
            json!({"key": "session:s1", "kind": "session",
                "wants": {"since": "2026-12-08T11:00:00Z", "said": said, "asked": asked}})
        };
        let pull = "https://git.example/tern/nest/pull/12";
        let all = pointed_at(&json!([worded(
            "Look: Mirror\u{7} rebuilt\n",
            &format!("It builds again.\nOpen: {pull}")
        )]));
        let read: Vec<_> = all
            .iter()
            .map(|one| (&*one.title, one.kind, &*one.target))
            .collect();
        assert_eq!(read, [("Mirror rebuilt", Kind::Pull, pull)]);
        // Neither words alone, nor a last line that opens something
        // of the session's own machine or nothing, make a look.
        for (said, asked) in [
            ("Look: Mirror rebuilt", "It builds again."),
            ("Mirror rebuilt", "Open: https://git.example/"),
            ("Look: Mirror rebuilt", "Open: /work/plan.md"),
            ("Look: Mirror rebuilt", "Open: https://"),
            ("Look: Mirror rebuilt", "Open: https://git.example/a b"),
            ("Look: ", "Open: https://git.example/"),
        ] {
            let none = pointed_at(&json!([worded(said, asked)]));
            assert_eq!(none, [], "{said:?} and {asked:?} were read as a look");
        }
    }

    #[test]
    fn what_a_look_says_it_is_holds_only_where_what_it_carries_bears_it_out() {
        let kind = |look: &Value| {
            let all = pointed_at(&json!([wanting("s1", "2026-12-08T11:00:00Z", look)]));
            all.first()
                .map(|one| (one.kind, one.text.is_some(), one.cut))
        };
        let page = "https://tern.example/plan";
        // A page said to be a pull request is one; a pull request's
        // address said to be nothing is one too.
        let said = json!({"title": "t", "kind": "pr", "target": page});
        assert_eq!(kind(&said), Some((Kind::Pull, false, false)));
        let shaped = json!({"title": "t", "target": "https://git.example/a/b/pull/7/files"});
        assert_eq!(kind(&shaped), Some((Kind::Pull, false, false)));
        let numbered = json!({"title": "t", "target": "https://git.example/a/b/pull/new"});
        assert_eq!(kind(&numbered), Some((Kind::Page, false, false)));
        // A page that isn't on the web is on the session's machine,
        // as is a file that carries no words, or more than a want
        // holds, and neither is said to be cut.
        let local = json!({"title": "t", "kind": "page", "target": "file:///work/plan.md",
            "text": "its words", "cut": true});
        assert_eq!(kind(&local), Some((Kind::There, false, false)));
        let bare = json!({"title": "t", "kind": "file", "target": "/work/plan.md", "text": " \n"});
        assert_eq!(kind(&bare), Some((Kind::There, false, false)));
        let long = json!({"title": "t", "kind": "file", "target": "/work/plan.md",
            "text": "x".repeat(TEXT_MOST + 1), "cut": true});
        assert_eq!(kind(&long), Some((Kind::There, false, false)));
        let most = json!({"title": "t", "kind": "file", "target": "/work/plan.md",
            "text": "é".repeat(TEXT_MOST)});
        assert_eq!(kind(&most), Some((Kind::File, true, false)));
        // A look with no title is none.
        assert_eq!(
            kind(&json!({"title": " ", "kind": "pr", "target": page})),
            None
        );
    }

    #[test]
    fn a_look_answers_by_its_title_its_target_its_kind_or_its_cell() {
        let look = json!({"title": "Mirror rebuilt", "kind": "pr",
            "target": "https://git.example/tern/nest/pull/12"});
        let all = pointed_at(&json!([wanting("s1", "2026-12-08T11:00:00Z", &look)]));
        for typed in [
            "",
            "mirror",
            "REBUILT mir",
            "nest/pull",
            "pull request",
            "builds",
        ] {
            assert!(answers(&all[0], typed), "{typed:?} didn't find it");
        }
        for typed in ["gate", "mirror gate", "page"] {
            assert!(!answers(&all[0], typed), "{typed:?} found it");
        }
    }
}
