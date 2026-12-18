//! Joel's mail that wants him: unread, in the inbox, and marked important
//! by Gmail, newest first, as many as the shell would list.
//!
//! Gmail lists only ids, so each one is asked for once, for who sent it,
//! who it went to, its subject, when it came and its text; what was asked
//! is kept between looks (watch.rs), so a quiet inbox costs one list a
//! minute.

use serde::Serialize;
use serde_json::Value;

use crate::calendar;
use crate::done::Done;
use crate::invitation::{self, Invitation};
use crate::sorted::Sort;

/// What mail wants Joel, as Gmail's search writes it.
pub const WANTS: &str = "in:inbox is:unread is:important";

/// How many the shell is told of, at most.
pub const SHOWN: usize = 20;

/// The mail Joel had with people lately, as Gmail's search writes it:
/// what he sent or read in the last 30 days, never what still waits on
/// him, which `WANTS` finds, and never chat, spam or the bin. A person's
/// Recent holds it (RSCH-20261030-GB56HX).
pub const LATELY: &str = "newer_than:30d (in:sent OR -is:unread) -in:chats -in:spam -in:trash";

/// How many of it are kept, at most: enough that each person Joel wrote
/// to in a month has their last few, and few enough that a first look
/// asks Gmail for each once without a wait he'd notice.
pub const LATELY_MOST: usize = 100;

/// How much of a body is kept: enough to read in the launcher's drawer,
/// never a whole thread quoted below it.
pub const BODY_MOST: usize = 4000;

/// What Joel does with a piece of mail that wants him, each taking one of
/// Gmail's labels off it, after which it wants him no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tidy {
    /// Mark it read: it stays in the inbox.
    Read,
    /// Take it out of the inbox, read or not, as Gmail's Archive does.
    Archive,
}

impl Tidy {
    /// The label Gmail takes off.
    pub fn label(self) -> &'static str {
        match self {
            Tidy::Read => "UNREAD",
            Tidy::Archive => "INBOX",
        }
    }
}

/// One piece of mail, as the shell is told it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Mail {
    /// The message's own id, which reading or archiving it names.
    pub id: String,
    /// Who sent it, by name when the sender gives one.
    pub from: String,
    /// The address it came from, which a reply goes to.
    pub address: String,
    /// Who it went to, each by name when the header gives one.
    pub to: String,
    /// Who it was copied to, the same way, empty when nobody was.
    pub cc: String,
    /// Everyone else it went to or was copied to, by address, once each:
    /// whom a reply to all copies. Joel, whom Gmail delivered it to, and
    /// its sender, whom the reply goes to, aren't among them.
    pub others: Vec<String>,
    pub subject: String,
    /// Which sort of mail its headers say it is (sorted.rs).
    pub sort: Sort,
    /// The meeting it's about, when Calendar sent it (invitation.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invitation: Option<Invitation>,
    /// Whether Joel sent it, as Gmail's own label says, so what names it
    /// names who it went to rather than him.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sent: bool,
    /// Who mail Joel sent went to, by name where the header gives one,
    /// once each, and never him; empty for mail that came to him.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub went: Vec<String>,
    /// When it came, in milliseconds since the epoch.
    pub at: i64,
    /// Its conversation in Gmail.
    pub page: String,
    /// What it says, as plain text: its plain part, or its HTML part as
    /// text when it has no plain one, at most `BODY_MOST` characters.
    pub body: String,
    /// The files it carries, in order, as Gmail lists them under it.
    pub attachments: Vec<File>,
    /// How and when it stopped wanting Joel, or none while it still does
    /// (done.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub done: Option<Done>,
}

/// A file a piece of mail carries, as the shell is told it, with where
/// its bytes are, which only this program asks for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct File {
    /// Its name, as its sender gave it.
    pub name: String,
    /// Its type, as the sender's mail program said it.
    pub kind: String,
    /// How big it is, in bytes.
    pub size: u64,
    /// Whether it's a program or a script, which is never opened here,
    /// only saved.
    pub runs: bool,
    #[serde(skip)]
    pub bytes: Bytes,
}

/// Where a file's bytes are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bytes {
    /// With Gmail, asked for by this id.
    Asked(String),
    /// In the message itself, as Gmail's base64, for one small enough.
    Held(String),
}

/// The types of what would run if it were opened: programs, scripts,
/// installers and launchers, as mail programs name them.
const RUNNING_KINDS: &[&str] = &[
    "application/java-archive",
    "application/javascript",
    "application/vnd.debian.binary-package",
    "application/vnd.microsoft.portable-executable",
    "application/x-apple-diskimage",
    "application/x-appimage",
    "application/x-bat",
    "application/x-csh",
    "application/x-desktop",
    "application/x-elf",
    "application/x-executable",
    "application/x-java-archive",
    "application/x-ms-installer",
    "application/x-msdos-program",
    "application/x-msdownload",
    "application/x-msi",
    "application/x-perl",
    "application/x-python",
    "application/x-rpm",
    "application/x-ruby",
    "application/x-sh",
    "application/x-sharedlib",
    "application/x-shellscript",
    "text/javascript",
    "text/x-perl",
    "text/x-python",
    "text/x-ruby",
    "text/x-sh",
    "text/x-shellscript",
];

/// The endings of the same, since a sender's mail program as often calls
/// one only a stream of bytes.
const RUNNING_ENDINGS: &[&str] = &[
    "app", "appimage", "bash", "bat", "bin", "cmd", "com", "command", "csh", "deb", "desktop",
    "dmg", "exe", "fish", "hta", "jar", "js", "jse", "lnk", "msi", "php", "pkg", "pl", "ps1", "py",
    "rb", "rpm", "run", "scr", "sh", "so", "vbe", "vbs", "wsf", "zsh",
];

/// Whether a file named `name` of type `kind` would run if it were
/// opened, by either.
pub fn runs(name: &str, kind: &str) -> bool {
    let ending = name
        .rsplit_once('.')
        .map(|(_, ending)| ending.to_ascii_lowercase());
    RUNNING_KINDS
        .iter()
        .any(|running| running.eq_ignore_ascii_case(kind.trim()))
        || ending.is_some_and(|ending| RUNNING_ENDINGS.contains(&ending.as_str()))
}

/// The ids of the mail a search answered with, in its order.
pub fn listed(answer: &Value) -> Vec<String> {
    answer
        .get("messages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|message| message.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// One piece of mail, from Gmail's answer with the whole message, or none
/// when the answer isn't one.
pub fn read(answer: &Value) -> Option<Mail> {
    let id = answer.get("id").and_then(Value::as_str)?;
    let thread = answer.get("threadId").and_then(Value::as_str)?;
    let header = |name: &str| {
        answer
            .pointer("/payload/headers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|header| {
                header
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|named| named.eq_ignore_ascii_case(name))
            })
            .and_then(|header| header.get("value").and_then(Value::as_str))
            .unwrap_or("")
    };
    let sent = answer
        .get("labelIds")
        .and_then(Value::as_array)
        .is_some_and(|labels| labels.iter().any(|label| label.as_str() == Some("SENT")));
    Some(Mail {
        id: id.to_owned(),
        from: sender(header("From")),
        address: address(header("From")),
        to: named(header("To")),
        cc: named(header("Cc")),
        others: others(
            &[header("To"), header("Cc")],
            &[header("Delivered-To"), header("From")],
        ),
        subject: header("Subject").trim().to_owned(),
        sort: Sort::of(header),
        invitation: invitation::read(header("Subject").trim()),
        sent,
        went: if sent {
            went(&[header("To"), header("Cc"), header("Bcc")], header("From"))
        } else {
            Vec::new()
        },
        // Gmail writes when it came as a string of milliseconds.
        at: answer
            .get("internalDate")
            .and_then(Value::as_str)
            .and_then(|at| at.parse().ok())
            .unwrap_or(0),
        page: format!("https://mail.google.com/mail/u/0/#inbox/{thread}"),
        body: answer.get("payload").map(body).unwrap_or_default(),
        attachments: answer.get("payload").map(attached).unwrap_or_default(),
        done: None,
    })
}

/// The files a message carries: every part with a filename, found depth
/// first, but for what its HTML shows inline (a signature's logo, a
/// pasted picture), which lives in a multipart/related beside the HTML
/// and which Gmail doesn't list as an attachment either.
fn attached(payload: &Value) -> Vec<File> {
    let mut files = Vec::new();
    carried(payload, &mut files);
    files
}

fn carried(part: &Value, into: &mut Vec<File>) {
    let text = |field: &str| part.get(field).and_then(Value::as_str).unwrap_or("");
    let name = text("filename").trim();
    if !name.is_empty() {
        let body = |field: &str| part.pointer(&format!("/body/{field}"));
        let kind = text("mimeType").trim();
        into.push(File {
            name: name.to_owned(),
            kind: kind.to_owned(),
            size: body("size").and_then(Value::as_u64).unwrap_or(0),
            runs: runs(name, kind),
            bytes: match body("attachmentId").and_then(Value::as_str) {
                Some(id) => Bytes::Asked(id.to_owned()),
                None => Bytes::Held(
                    body("data")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                ),
            },
        });
        return;
    }
    if text("mimeType").eq_ignore_ascii_case("multipart/related") {
        // Its first part is what it relates the rest to, which may itself
        // hold attachments, as an alternative's parts never do.
        if let Some(first) = part.pointer("/parts/0") {
            carried(first, into);
        }
        return;
    }
    for inner in part
        .get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        carried(inner, into);
    }
}

/// The address a From header names, or nothing when it names none.
pub fn address(from: &str) -> String {
    let from = from.trim();
    match from.rsplit_once('<') {
        Some((_, address)) => address.trim_end_matches('>').trim().to_owned(),
        None if from.contains('@') => from.to_owned(),
        None => String::new(),
    }
}

/// Everyone an address header names, each by name when it gives one.
fn named(header: &str) -> String {
    split(header)
        .iter()
        .map(|one| sender(one))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The addresses these headers name, in order and once each, but those
/// the others name, matched as mail matches them, whatever their case.
fn others(headers: &[&str], but: &[&str]) -> Vec<String> {
    let mut seen: Vec<String> = but
        .iter()
        .map(|header| address(header).to_ascii_lowercase())
        .collect();
    let mut others = Vec::new();
    for one in headers.iter().flat_map(|header| split(header)) {
        let address = address(&one);
        let known = address.to_ascii_lowercase();
        if !address.is_empty() && !seen.contains(&known) {
            seen.push(known);
            others.push(address);
        }
    }
    others
}

/// Who mail went to, by name where its headers give one, in their order
/// and once each by address, but whoever sent it: To, then Cc, then Bcc,
/// which only the sender's own copy keeps, so mail Joel sent to nobody
/// but a blind copy still names who it went to. A list's name with no
/// address, "Undisclosed recipients:;", names nobody.
fn went(headers: &[&str], from: &str) -> Vec<String> {
    let mut seen = vec![address(from).to_ascii_lowercase()];
    let mut went = Vec::new();
    for one in headers.iter().flat_map(|header| split(header)) {
        let known = address(&one).to_ascii_lowercase();
        if !known.is_empty() && !seen.contains(&known) {
            seen.push(known);
            went.push(sender(&one));
        }
    }
    went
}

/// The people a header lists, split at its commas but not those inside a
/// quoted name, as "Lovelace, Ada" is.
fn split(header: &str) -> Vec<String> {
    let mut people = Vec::new();
    let (mut one, mut quoted) = (String::new(), false);
    for c in header.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                one.push(c);
            }
            ',' if !quoted => people.push(std::mem::take(&mut one)),
            _ => one.push(c),
        }
    }
    people.push(one);
    people
        .into_iter()
        .map(|one| one.trim().to_owned())
        .filter(|one| !one.is_empty())
        .collect()
}

/// A message's text: its first plain part, found depth first, or else its
/// first HTML part as text; never an attachment's.
fn body(payload: &Value) -> String {
    let mut parts = Vec::new();
    gather(payload, &mut parts);
    let of = |kind: &str| {
        parts
            .iter()
            .find(|(mime, _)| mime.eq_ignore_ascii_case(kind))
            .map(|(_, text)| text.as_str())
    };
    if let Some(text) = of("text/plain") {
        return calendar::clipped(folded(text), BODY_MOST);
    }
    of("text/html")
        .map(calendar::plain)
        .map_or_else(String::new, |text| calendar::clipped(text, BODY_MOST))
}

/// Each part that holds text of its own, in order, with its kind.
fn gather(part: &Value, into: &mut Vec<(String, String)>) {
    let text = |field: &str| part.get(field).and_then(Value::as_str).unwrap_or("");
    if !text("filename").is_empty() {
        return;
    }
    if let Some(data) = part.pointer("/body/data").and_then(Value::as_str) {
        into.push((text("mimeType").to_owned(), decoded(data)));
    }
    for inner in part
        .get("parts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        gather(inner, into);
    }
}

/// Plain text as it reads: each line's trailing space gone, and blank
/// lines run to one.
fn folded(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut gap = false;
    for line in text.lines().map(str::trim_end) {
        if line.is_empty() {
            gap = !kept.is_empty();
            continue;
        }
        if !kept.is_empty() {
            kept.push_str(if gap { "\n\n" } else { "\n" });
        }
        kept.push_str(line);
        gap = false;
    }
    kept
}

/// What Gmail's URL-safe base64 holds, as text, with anything not UTF-8
/// replaced.
fn decoded(data: &str) -> String {
    String::from_utf8_lossy(&bytes(data)).into_owned()
}

/// What Gmail's URL-safe base64 holds, the padding Gmail sometimes leaves
/// off not needed.
pub fn bytes(data: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'-' | b'+' => Some(62),
        b'_' | b'/' => Some(63),
        _ => None,
    };
    let mut bytes = Vec::with_capacity(data.len() / 4 * 3);
    let (mut held, mut bits) = (0u32, 0u32);
    for six in data.bytes().filter_map(value) {
        held = (held << 6) | u32::from(six);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from((held >> bits) & 0xff).unwrap_or(0));
        }
    }
    bytes
}

/// Who a From header names: the name before the address, unquoted, or the
/// address alone when there's no name.
pub fn sender(from: &str) -> String {
    let from = from.trim();
    let Some((name, address)) = from.rsplit_once('<') else {
        return from.to_owned();
    };
    let name = name.trim().trim_matches('"').trim();
    if name.is_empty() {
        address.trim_end_matches('>').trim().to_owned()
    } else {
        name.to_owned()
    }
}

/// How many in the inbox are unread, from Gmail's answer about the inbox.
pub fn unread(answer: &Value) -> Option<u64> {
    answer.get("messagesUnread").and_then(Value::as_u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_search_lists_its_ids_in_order() {
        let answer = json!({"messages": [{"id": "b", "threadId": "t"}, {"id": "a", "threadId": "t"}],
            "resultSizeEstimate": 2});
        assert_eq!(listed(&answer), ["b", "a"]);
        assert_eq!(
            listed(&json!({"resultSizeEstimate": 0})),
            [] as [std::string::String; 0]
        );
    }

    #[test]
    fn mail_says_who_sent_it_its_subject_when_and_its_page() {
        let answer = json!({"id": "m1", "threadId": "t1", "internalDate": "1793044800000",
        "payload": {"headers": [
            {"name": "Subject", "value": " Lunch? "},
            {"name": "from", "value": "\"Lovelace, Ada\" <ada@example.com>"}
        ]}});
        assert_eq!(
            read(&answer),
            Some(Mail {
                id: "m1".into(),
                from: "Lovelace, Ada".into(),
                address: "ada@example.com".into(),
                to: String::new(),
                cc: String::new(),
                others: Vec::new(),
                subject: "Lunch?".into(),
                sort: Sort::Direct,
                invitation: None,
                sent: false,
                went: Vec::new(),
                at: 1_793_044_800_000,
                page: "https://mail.google.com/mail/u/0/#inbox/t1".into(),
                body: String::new(),
                attachments: Vec::new(),
                done: None,
            })
        );
    }

    /// Gmail's URL-safe base64 of some text, unpadded as it often is.
    fn encoded(text: &str) -> String {
        const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for chunk in text.as_bytes().chunks(3) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (at, byte)| n | u32::from(*byte) << (16 - 8 * at));
            for at in 0..=chunk.len() {
                out.push(char::from(LETTERS[(n >> (18 - 6 * at) & 63) as usize]));
            }
        }
        out
    }

    #[test]
    fn mail_says_joel_sent_it_by_gmails_label() {
        let mail = |labels: Value| {
            read(&json!({"id": "m", "threadId": "t", "labelIds": labels, "payload": {}}))
                .unwrap()
                .sent
        };
        assert!(
            mail(json!(["SENT", "IMPORTANT"])),
            "mail Joel sent isn't his"
        );
        assert!(
            !mail(json!(["INBOX", "UNREAD"])),
            "mail that came is said to be his"
        );
    }

    #[test]
    fn mail_joel_sent_names_who_it_went_to_once_each_but_him() {
        let headers = |to: &str, cc: &str, bcc: &str| {
            json!({"id": "m", "threadId": "t", "labelIds": ["SENT"], "payload": {"headers": [
                {"name": "From", "value": "Sam Rivers <sam@example.com>"},
                {"name": "To", "value": to},
                {"name": "Cc", "value": cc},
                {"name": "Bcc", "value": bcc}
            ]}})
        };
        let went = |answer: Value| read(&answer).unwrap().went;
        assert_eq!(
            went(headers(
                "Sam <SAM@example.com>, \"Lovelace, Ada\" <ada@example.com>",
                "Grace Hopper <grace@example.com>, ada@example.com",
                "Alan Turing <alan@example.com>"
            )),
            ["Lovelace, Ada", "Grace Hopper", "Alan Turing"]
        );
        assert_eq!(
            went(headers("Undisclosed recipients:;", "", "alan@example.com")),
            ["alan@example.com"]
        );
        assert_eq!(went(headers("sam@example.com", "", "")), [] as [String; 0]);
        let came = json!({"id": "m", "threadId": "t", "labelIds": ["INBOX"], "payload": {
            "headers": [{"name": "To", "value": "Grace Hopper <grace@example.com>"}]}});
        assert!(
            read(&came).unwrap().went.is_empty(),
            "mail that came says who it went to"
        );
    }

    #[test]
    fn mail_says_who_it_went_to_each_by_name() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {"headers": [
            {"name": "To", "value": "\"Gerber, Joel\" <joel@example.com>, grace@example.com"}
        ]}});
        assert_eq!(read(&answer).unwrap().to, "Gerber, Joel, grace@example.com");
    }

    #[test]
    fn mail_says_who_it_was_copied_to_each_by_name() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {"headers": [
            {"name": "CC", "value": "Grace Hopper <grace@example.com>, ada@example.com"}
        ]}});
        assert_eq!(read(&answer).unwrap().cc, "Grace Hopper, ada@example.com");
    }

    #[test]
    fn mail_says_whom_a_reply_to_all_copies_but_joel_and_its_sender() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {"headers": [
            {"name": "Delivered-To", "value": "joel@example.com"},
            {"name": "From", "value": "Ada Lovelace <ada@example.com>"},
            {"name": "To", "value": "\"Gerber, Joel\" <Joel@Example.com>, grace@example.com"},
            {"name": "Cc", "value": "Ada <ADA@example.com>, Alan Turing <alan@example.com>, \
                grace@example.com, Undisclosed recipients:;"}
        ]}});
        assert_eq!(
            read(&answer).unwrap().others,
            ["grace@example.com", "alan@example.com"]
        );
        let alone = json!({"id": "m", "threadId": "t", "payload": {"headers": [
            {"name": "Delivered-To", "value": "joel@example.com"},
            {"name": "From", "value": "ada@example.com"},
            {"name": "To", "value": "Joel <joel@example.com>"}
        ]}});
        assert!(
            read(&alone).unwrap().others.is_empty(),
            "a mail to Joel alone has others"
        );
    }

    #[test]
    fn mail_reads_as_its_plain_part_before_its_html_and_never_an_attachment() {
        let part = |mime: &str, text: &str| {
            json!({"mimeType": mime,
            "body": {"data": encoded(text)}})
        };
        let answer = json!({"id": "m", "threadId": "t", "payload": {
        "mimeType": "multipart/mixed", "parts": [
            {"mimeType": "text/plain", "filename": "notes.txt",
                "body": {"data": encoded("an attachment")}},
            {"mimeType": "multipart/alternative", "parts": [
                part("text/html", "<p>Lunch?</p>"),
                part("text/plain", "Lunch on Friday?  \r\n\r\n\r\nAda <ada@example.com>\r\n")
            ]}
        ]}});
        assert_eq!(
            read(&answer).unwrap().body,
            "Lunch on Friday?\n\nAda <ada@example.com>"
        );
    }

    #[test]
    fn mail_lists_the_files_it_carries_but_not_what_its_html_shows_inline() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {
        "mimeType": "multipart/mixed", "parts": [
            {"mimeType": "multipart/related", "parts": [
                {"mimeType": "multipart/alternative", "parts": [
                    {"mimeType": "text/plain", "body": {"data": encoded("Menu attached")}},
                    {"mimeType": "text/html", "body": {"data": encoded("<p>Menu</p>")}}
                ]},
                {"mimeType": "image/png", "filename": "logo.png", "body": {}}
            ]},
            {"mimeType": "application/pdf", "filename": "menu.pdf",
                "body": {"attachmentId": "ANGjdJ-8_x", "size": 48213}},
            {"mimeType": "image/jpeg", "filename": " patio.jpg ",
                "body": {"data": encoded("jpeg"), "size": 4}}
        ]}});
        let mail = read(&answer).unwrap();
        assert_eq!(
            mail.attachments,
            [
                File {
                    name: "menu.pdf".into(),
                    kind: "application/pdf".into(),
                    size: 48213,
                    runs: false,
                    bytes: Bytes::Asked("ANGjdJ-8_x".into()),
                },
                File {
                    name: "patio.jpg".into(),
                    kind: "image/jpeg".into(),
                    size: 4,
                    runs: false,
                    bytes: Bytes::Held(encoded("jpeg")),
                }
            ]
        );
        assert_eq!(mail.body, "Menu attached");
        // Only what Joel sees of a file is told; where its bytes are isn't.
        let told = serde_json::to_value(&mail.attachments[0]).unwrap();
        assert_eq!(
            told,
            json!({"name": "menu.pdf", "kind": "application/pdf", "size": 48213, "runs": false})
        );
    }

    #[test]
    fn a_program_or_a_script_runs_by_its_type_or_its_ending() {
        assert!(
            runs("setup.exe", "application/octet-stream"),
            "a .exe didn't run"
        );
        assert!(
            runs("Install.SH", "application/octet-stream"),
            "a .SH in capitals didn't run"
        );
        assert!(
            runs("tool", "application/x-executable"),
            "an executable type didn't run"
        );
        assert!(
            runs("launch", " Application/X-Desktop "),
            "a padded desktop type didn't run"
        );
        assert!(!runs("menu.pdf", "application/pdf"), "a PDF ran");
        assert!(!runs("notes", "text/plain"), "plain text ran");
        assert!(
            !runs("archive.tar.gz", "application/gzip"),
            "an archive ran"
        );
    }

    #[test]
    fn gmails_base64_reads_back_as_its_bytes() {
        assert_eq!(bytes(&encoded("jpeg")), b"jpeg");
        assert_eq!(bytes("_-8"), [0xff, 0xef]);
    }

    #[test]
    fn mail_with_no_files_carries_none() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {
            "mimeType": "text/plain", "body": {"data": encoded("Hi")}}});
        assert_eq!(
            read(&answer).unwrap().attachments,
            [] as [crate::mail::File; 0]
        );
    }

    #[test]
    fn mail_with_only_html_reads_as_its_text() {
        let answer = json!({"id": "m", "threadId": "t", "payload": {
            "mimeType": "text/html",
            "body": {"data": encoded("<p>Caf\u{e9} at <b>noon</b>?</p>")}}});
        assert_eq!(read(&answer).unwrap().body, "Caf\u{e9} at noon?");
    }

    #[test]
    fn a_long_body_is_cut_at_a_word() {
        let long = "word ".repeat(BODY_MOST);
        let answer = json!({"id": "m", "threadId": "t", "payload": {
            "mimeType": "text/plain", "body": {"data": encoded(&long)}}});
        let body = read(&answer).unwrap().body;
        assert!(
            body.chars().count() <= BODY_MOST,
            "a body of {} characters passed the most",
            body.chars().count()
        );
        assert!(body.ends_with("word"), "{}", &body[body.len() - 10..]);
    }

    #[test]
    fn a_from_header_gives_its_address() {
        assert_eq!(address("Ada Lovelace <ada@example.com>"), "ada@example.com");
        assert_eq!(address("ada@example.com"), "ada@example.com");
        assert_eq!(address("Ada"), "");
    }

    #[test]
    fn mail_without_headers_is_still_mail() {
        let found = read(&json!({"id": "m", "threadId": "t"})).unwrap();
        assert_eq!((found.from.as_str(), found.subject.as_str()), ("", ""));
        assert_eq!(read(&json!({"error": {"code": 404}})), None);
    }

    #[test]
    fn a_sender_is_named_by_name_or_else_address() {
        assert_eq!(sender("Ada Lovelace <ada@example.com>"), "Ada Lovelace");
        assert_eq!(sender("<ada@example.com>"), "ada@example.com");
        assert_eq!(sender("ada@example.com"), "ada@example.com");
    }

    #[test]
    fn the_inbox_says_how_many_are_unread() {
        assert_eq!(
            unread(&json!({"id": "INBOX", "messagesUnread": 12})),
            Some(12)
        );
        assert_eq!(unread(&json!({})), None);
    }
}
