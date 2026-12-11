//! The clipboard's history, for the launcher.
//!
//! A Wayland program only sees the clipboard while it holds the keys, so the
//! shell can't keep a history by itself. This one program holds the
//! compositor's data-control connection for the whole session instead, reads
//! each new copy, and keeps the latest. Nothing is started per copy.
//!
//! It serves the shell as every daemon of the launcher does, over the shell's
//! daemon interface (../../daemon-serve), in the ready-row form
//! (../../ready-rows): each copy kept is a row of the launcher's Copies,
//! `row:copies:<N>`, newest first, worded from the launcher's vocabulary
//! (src/rows.rs), so the shell builds and words nothing. Text and pictures
//! are numbered from one count, and a copy made again keeps its number and
//! moves to the front, which sends that row alone. Beside them go
//! `summary:copies`, how many are kept, and `now:clipboard`, what the
//! clipboard holds now: the types it's offered as, and its text where it's
//! offered as text, kept or not, so the shell's acts on a copy (Copied.qml)
//! ask nothing of their own. A secret, the clipboard emptied with nothing to
//! give back, or the history forgotten holds no types and no text. With
//! `--keep 0` nothing is kept and that is all it serves, for a shell whose
//! launcher keeps no copies.
//!
//! With `--emoji`, naming the launcher's list of them (launcher/emoji.nix),
//! it serves Emoji's rows too, `row:emoji:<N>` in the list's order, each
//! inside its group's row (src/emoji.rs), since it's what pastes them, so
//! the shell reads no list of its own, and answers what's typed in Emoji
//! with the emoji it finds (src/search.rs), so the shell matches none.
//!
//! Every copy kept is a file of its own in the directory `--files` names,
//! only this account's to read, with a list of them beside it
//! (src/files.rs), so a run started again in the same session takes up
//! the copies the run before kept, their numbers and times as they were
//! and the clipboard given back what it held. It should be the runtime
//! directory, since that's memory too, and a list another session left
//! is removed with its files as a run starts, so no session is shown
//! another's copies; until that start they stand there, unless its
//! unit removes them as the session ends (src/files.rs). A run
//! that keeps none (`--keep 0`) removes what one that kept left. A
//! picture is a PNG, JPEG, WebP or GIF, read only when the copy offers no
//! text, as a spreadsheet's cells offer both. Without `--files`, text is
//! kept in memory alone, until this run ends, and no picture is kept.
//! Text on file takes no part of `--room`: it is bounded by what's kept
//! times `--largest`, as it was in memory alone.
//!
//! A copy a password manager marks as secret is never kept, nor text larger
//! than `--largest`, nor a picture larger than `--largest-picture`. The
//! pictures kept take up at most `--room`, the oldest going first, their
//! rows and files going with them.
//!
//! The shell asks it, as its own asks, `{"ask": "copy", "copy": N}` to put
//! copy N back on the clipboard (not `id`, which names the ask itself), or
//! with `"text"` in place of the number to put the shell's own text there,
//! kept as a copy is. `"paste"`, with
//! `"into": "terminal"` or `"plain"`, puts it there and then presses the
//! paste keys for the window the launcher closed over: Ctrl+Shift+V for a
//! terminal, whose Ctrl+V is a key of its own, and Ctrl+V anywhere else.
//! Without `"into"`, they're the keys of the focused workspace's active
//! window as the paste is asked, and with none, the copy
//! is only put on the clipboard, with nowhere to paste it.
//! They're pressed through the compositor's virtual keyboard, once niri
//! says the launcher's layer has let go of the keys, so they reach the
//! window and not the launcher, and nothing waits on the shell's thread:
//! the window reads the copy from here, too. A paste is answered once its
//! keys are pressed, or refused as `unpasted` once they couldn't be.
//! `"clear"` forgets everything.
//!
//! The selection a middle click pastes, the text highlighted now, is never
//! kept, but a get of `selection:primary` reads it as it's asked, so the
//! launcher spawns nothing to act on it: `{"key", "kind": "selection",
//! "text", "at"}`, its text cut at `SELECTED` bytes, and empty with
//! nothing highlighted or a secret, `at` when it was highlighted, in ms.
//!
//! A copy outlives the program that made it: when the clipboard empties
//! because that program let go of it, as one does when it closes, this one
//! offers the same copy in its place, if it kept it. A secret, or anything
//! else it didn't keep, is let go with its program, and once the history is
//! forgotten, what it offers is nothing. Offering it takes the clipboard
//! from whatever holds it, so it waits until every event already sent has
//! been read and the compositor has answered a round trip: a copy made
//! since the clipboard emptied, which the compositor has taken, is then
//! known, and kept rather than replaced.
//!
//! It takes its words as the terminal kit does: `clipboard-history --help`
//! says them (src/commands.rs), and a failure is the kit's, said once as
//! it ends.
//!
//! `--vocabulary` is the launcher's words.json. Its numbers are grouped and pointed
//! as the launcher's counts are, with the comma and the full stop.

mod commands;
mod emoji;
mod files;
mod rows;
mod search;

use std::collections::{HashMap, VecDeque};
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, BufRead, BufReader, PipeReader, PipeWriter, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, thread};

use commands::Settings;
use terminal_kit::{Exit, Failure};

use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Own, Read as Reading, Shared};
use ready_rows::kept::Kept;
use ready_rows::numbers::Numbers;
use rows::Words;
use rustix::event::{PollFd, PollFlags, poll};
use rustix::fs::{MemfdFlags, memfd_create};
use serde_json::{Value, json};
use wayland_client::backend::{ObjectId, WaylandError};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    ext_data_control_source_v1::{self, ExtDataControlSourceV1},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};

/// The type KDE's Klipper set the convention with, and 1Password follows,
/// for a copy no history should keep.
const SECRET: &str = "x-kde-passwordManagerHint";

/// Text types, in the order they're asked for: the first an offer has wins.
const TEXT: [&str; 5] = [
    "text/plain;charset=utf-8",
    "UTF8_STRING",
    "text/plain",
    "STRING",
    "TEXT",
];

/// Picture types the shell can draw, in the order they're asked for.
const PICTURE: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/gif"];

/// A type only this program's own offer has, so it knows the clipboard it
/// set from one a program copied.
const OURS: &str = "application/x-clipboard-history-kept";

/// How long a program has to hand over what it copied before it's skipped.
const PATIENCE: Duration = Duration::from_secs(2);

/// The key the highlighted text is got by.
const PRIMARY: &str = "selection:primary";

/// The most of the highlighted text a get gives, in bytes, as the
/// launcher's AI asks of it.
const SELECTED: usize = 64 << 10;

/// The layer the launcher draws on, as it names itself to niri, which
/// holds the keys while it's open.
const LAUNCHER: &str = "launcher";

/// The programs whose Ctrl+V is a key of their own, which paste with
/// Ctrl+Shift+V instead: the terminals, by the app id niri gives them, as
/// the shell's Pasting.qml names them.
const TERMINALS: [&str; 5] = [
    "kitty",
    "foot",
    "Alacritty",
    "org.wezfurlong.wezterm",
    "com.mitchellh.ghostty",
];

/// How long the launcher has to let go of the keys before a paste gives up
/// rather than press them into it. A paste given up is lost without a word
/// on screen, so it waits past a busy moment: on a loaded builder the
/// launcher took 0.9 s to close and held the keys past a second's wait
/// (2026-11-16), while a launcher still open after three is one that stays.
const LETTING_GO: Duration = Duration::from_secs(3);

/// How often niri is asked whether the launcher has let go of the keys.
const ASKING: Duration = Duration::from_millis(1);

/// How long a paste waits with no niri to ask, as the shell's own wait for
/// the keys to move was.
const UNASKED: Duration = Duration::from_millis(150);

/// The virtual keyboard's own keymap: one key, V, at evdev's code 1, with
/// the usual modifiers, so Control and Shift are the masks below
/// whatever keymap Joel types in.
const KEYMAP: &str = "xkb_keymap {
  xkb_keycodes \"paste\" { minimum = 8; maximum = 9; <V> = 9; };
  xkb_types \"paste\" { include \"complete\" };
  xkb_compatibility \"paste\" { include \"complete\" };
  xkb_symbols \"paste\" { key <V> { [ v ] }; };
};
";

/// V, in the keymap above, as evdev numbers it.
const V: u32 = 1;

/// The modifiers' masks in the keymap above.
const SHIFT: u32 = 1;
const CONTROL: u32 = 4;

/// Which paste keys a window takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Keys {
    /// Ctrl+V.
    Plain,
    /// Ctrl+Shift+V, for a terminal, whose Ctrl+V is a key of its own.
    Terminal,
}

impl Keys {
    fn modifiers(self) -> u32 {
        match self {
            Keys::Plain => CONTROL,
            Keys::Terminal => CONTROL | SHIFT,
        }
    }
}

/// The copy the shell names: one kept, by its number, or text of its own.
#[derive(Debug, PartialEq)]
enum Which {
    Kept(u64),
    Text(String),
}

/// What the shell asks for: a paste with the keys it names, or with none,
/// those of the window under the launcher.
#[derive(Debug, PartialEq)]
enum Wanted {
    Clear,
    Copy(Which),
    Paste(Which, Option<Keys>),
}

/// Where an ask's answer goes: back to the connection that asked, which
/// waits for it on a thread of its own.
type Reply = mpsc::Sender<Value>;

/// What the Wayland side is handed: an ask and where its answer goes, or a
/// paste's keys once the launcher has let go of them, with how long that
/// took after the ask and when it did, or a paste that never could be.
#[derive(Debug)]
enum Asked {
    Wanted(Wanted, Reply),
    Press(Keys, Duration, Instant, Reply),
    Unpasted(Reply),
    Selection(Reply),
}

/// How long an ask waits on the Wayland side before it's answered as
/// not answering: past a paste's whole wait for the keys.
const ANSWERING: Duration = Duration::from_secs(3);

/// An ask refused, in the interface's form, its words the launcher's.
fn refused(code: &str, message: &str, said: &str) -> Value {
    json!({ "error": { "code": code, "message": message, "said": said } })
}

/// What a paste says of its time, in the journal: how long the launcher
/// took to let go of the keys after the ask, which is the shell's frame,
/// and how long the keys took to be pressed after that, which is ours.
fn pasted(letting_go: Duration, pressing: Duration) -> String {
    let ms = |took: Duration| took.as_secs_f64() * 1000.0;
    format!(
        "Pasted: the launcher let go of the keys {:.1} ms after the ask, and they were \
         pressed {:.1} ms after that.",
        ms(letting_go),
        ms(pressing)
    )
}

/// The highlighted text as a get is answered it.
fn selection(text: &str, at: u128) -> Value {
    json!({ "key": PRIMARY, "kind": "selection", "text": text, "at": at })
}

/// The highlighted text read, cut at `SELECTED` bytes: a character cut
/// there is left out, and text that isn't UTF-8 read as near as it can be.
fn selected(mut bytes: Vec<u8>) -> String {
    bytes.truncate(SELECTED);
    match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) if e.utf8_error().error_len().is_none() => {
            let whole = e.utf8_error().valid_up_to();
            let mut bytes = e.into_bytes();
            bytes.truncate(whole);
            String::from_utf8(bytes).unwrap_or_default()
        }
        Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
    }
}

/// What one of the shell's own asks wants, or none for one it doesn't
/// know.
fn wanted(said: &Value) -> Option<Wanted> {
    match said["ask"].as_str()? {
        "clear" => Some(Wanted::Clear),
        "copy" => Some(Wanted::Copy(which(said)?)),
        "paste" => {
            let keys = match &said["into"] {
                Value::Null => None,
                Value::String(into) if into == "terminal" => Some(Keys::Terminal),
                Value::String(into) if into == "plain" => Some(Keys::Plain),
                _ => return None,
            };
            Some(Wanted::Paste(which(said)?, keys))
        }
        _ => None,
    }
}

/// The copy an ask names: one kept by its number, or text of the shell's.
fn which(said: &Value) -> Option<Which> {
    if let Some(id) = said["copy"].as_u64() {
        return Some(Which::Kept(id));
    }
    said["text"]
        .as_str()
        .map(|text| Which::Text(text.to_owned()))
}

/// Whether niri's answer to `Layers` says the launcher holds no keys: none
/// when it isn't an answer to that.
fn let_go(answer: &str) -> Option<bool> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let layers = answer.get("Ok")?.get("Layers")?.as_array()?;
    Some(!layers.iter().any(|layer| {
        layer.get("namespace").and_then(Value::as_str) == Some(LAUNCHER)
            && layer.get("keyboard_interactivity").and_then(Value::as_str) != Some("None")
    }))
}

/// What the keys go back to as the launcher lets go of them: a window, by
/// its id, or nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Focus {
    Window(u64),
    Nowhere,
}

/// What niri's answer to `Workspaces` says the keys go back to: the
/// focused workspace's active window. niri says no window is focused
/// while the launcher holds the keys, so its focused window can't say.
/// None when it isn't an answer to that.
fn active(answer: &str) -> Option<Focus> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let workspaces = answer.get("Ok")?.get("Workspaces")?.as_array()?;
    let focused = workspaces
        .iter()
        .find(|workspace| workspace.get("is_focused").and_then(Value::as_bool) == Some(true));
    Some(
        match focused.and_then(|workspace| workspace.get("active_window_id")?.as_u64()) {
            Some(id) => Focus::Window(id),
            None => Focus::Nowhere,
        },
    )
}

/// The keys window `id` takes, from niri's answer to `Windows`: none when
/// it isn't an answer to that or doesn't hold the window.
fn keys_of(answer: &str, id: u64) -> Option<Keys> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let windows = answer.get("Ok")?.get("Windows")?.as_array()?;
    let window = windows
        .iter()
        .find(|window| window.get("id").and_then(Value::as_u64) == Some(id))?;
    let app = window.get("app_id").and_then(Value::as_str).unwrap_or("");
    Some(if TERMINALS.contains(&app) {
        Keys::Terminal
    } else {
        Keys::Plain
    })
}

/// Asks niri one question, `ask` as its socket takes it, and reads its
/// answer with `read`.
fn asked_niri<T>(socket: &Path, ask: &[u8], read: impl FnOnce(&str) -> Option<T>) -> Option<T> {
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(LETTING_GO)).ok()?;
    stream.write_all(ask).ok()?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).ok()?;
    read(&answer)
}

/// The keys the window under the launcher takes, as niri says, or none
/// with no window focused to paste into. With no niri to ask, or no answer
/// from it, Ctrl+V, as most windows take.
fn under(niri: Option<&Path>) -> Option<Keys> {
    let Some(niri) = niri else {
        return Some(Keys::Plain);
    };
    match asked_niri(niri, b"\"Workspaces\"\n", active) {
        Some(Focus::Window(id)) => Some(
            asked_niri(niri, b"\"Windows\"\n", |answer| keys_of(answer, id)).unwrap_or(Keys::Plain),
        ),
        Some(Focus::Nowhere) => None,
        None => Some(Keys::Plain),
    }
}

/// Waits until niri says the launcher has let go of the keys, or with no
/// niri to ask, a moment. Answers whether they're free to press. niri is
/// asked afresh each millisecond, a connection each time, since it answers
/// one question a connection, and the keys are pressed on the first answer
/// that says they're free rather than on a second confirming it: niri
/// gives the keys to the window as it ends the turn that answered, before
/// it reads the keys pressed after the answer, and a second ask waited
/// behind niri drawing, 89 ms on a builder (2026-11-10).
fn keys_let_go(niri: Option<&Path>) -> bool {
    let Some(niri) = niri else {
        thread::sleep(UNASKED);
        return true;
    };
    let deadline = Instant::now() + LETTING_GO;
    while Instant::now() < deadline {
        if asked_niri(niri, b"\"Layers\"\n", let_go) == Some(true) {
            return true;
        }
        thread::sleep(ASKING);
    }
    false
}

/// What an offer is read as.
#[derive(Debug, PartialEq)]
enum Readable {
    Text(&'static str),
    Picture(&'static str),
}

/// The type to read an offer as: text when it has any, a picture when it
/// has only that and pictures are kept, or none for one that's secret.
fn readable(types: &[String], pictures: bool) -> Option<Readable> {
    if types.iter().any(|t| t == SECRET || t == OURS) {
        return None;
    }
    let has = |wanted: &&str| types.iter().any(|t| t == wanted);
    if let Some(kind) = TEXT.into_iter().find(has) {
        return Some(Readable::Text(kind));
    }
    PICTURE
        .into_iter()
        .find(has)
        .filter(|_| pictures)
        .map(Readable::Picture)
}

/// A picture kept: its number, its type, the file holding it, its size in
/// bytes, what tells it from another, and its width and height when its
/// type says them.
#[derive(Clone, Debug, PartialEq)]
struct Picture {
    id: u64,
    kind: &'static str,
    path: PathBuf,
    bytes: usize,
    hash: u64,
    size: Option<(u32, u32)>,
}

/// What a copy holds.
#[derive(Clone, Debug, PartialEq)]
enum Content {
    Text(String),
    Picture(Picture),
}

impl Content {
    /// Whether two copies are the same one made again.
    fn same(&self, other: &Content) -> bool {
        match (self, other) {
            (Content::Text(a), Content::Text(b)) => a == b,
            (Content::Picture(a), Content::Picture(b)) => a.id == b.id,
            _ => false,
        }
    }

    /// The types it's offered as.
    fn types(&self) -> Vec<&'static str> {
        match self {
            Content::Text(_) => TEXT.to_vec(),
            Content::Picture(picture) => vec![picture.kind],
        }
    }
}

/// What was read from an offer, before it's kept.
#[derive(Debug)]
enum Heard {
    Text(String),
    Picture { kind: &'static str, bytes: Vec<u8> },
}

/// One kept copy, and its number.
#[derive(Clone, Debug, PartialEq)]
struct Copy {
    at: u128,
    id: u64,
    content: Content,
}

impl Copy {
    /// Its row in the launcher's Copies.
    fn row(&self, words: &Words) -> Value {
        match &self.content {
            Content::Text(text) => rows::text(self.id, self.at, text, words),
            Content::Picture(picture) => rows::picture(
                &rows::Picture {
                    id: picture.id,
                    at: self.at,
                    kind: picture.kind,
                    path: &picture.path.to_string_lossy(),
                    bytes: picture.bytes,
                    size: picture.size,
                },
                words,
            ),
        }
    }
}

fn be16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?).into())
}

fn le16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?).into())
}

fn le24(bytes: &[u8], at: usize) -> Option<u32> {
    let three = bytes.get(at..at + 3)?;
    Some(u32::from_le_bytes([three[0], three[1], three[2], 0]))
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// A picture's width and height, read from its header, or none when its
/// header doesn't say them where its type puts them.
fn dimensions(kind: &str, bytes: &[u8]) -> Option<(u32, u32)> {
    match kind {
        "image/png" if bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.get(12..16)? == b"IHDR" => {
            Some((be32(bytes, 16)?, be32(bytes, 20)?))
        }
        "image/gif" if bytes.starts_with(b"GIF8") => Some((le16(bytes, 6)?, le16(bytes, 8)?)),
        "image/jpeg" if bytes.starts_with(&[0xff, 0xd8]) => jpeg_dimensions(bytes),
        "image/webp" if bytes.starts_with(b"RIFF") && bytes.get(8..12)? == b"WEBP" => {
            match bytes.get(12..16)? {
                b"VP8X" => Some((1 + le24(bytes, 24)?, 1 + le24(bytes, 27)?)),
                b"VP8L" if *bytes.get(20)? == 0x2f => {
                    let bits = le32(bytes, 21)?;
                    Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
                }
                b"VP8 " if bytes.get(23..26)? == [0x9d, 0x01, 0x2a] => {
                    Some((le16(bytes, 26)? & 0x3fff, le16(bytes, 28)? & 0x3fff))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// A JPEG's width and height, from its first start-of-frame segment.
fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let marker = *bytes.get(at + 1)?;
        match marker {
            // Padding before a marker.
            0xff => at += 1,
            // Markers that stand alone, with no length.
            0x01 | 0xd0..=0xd8 => at += 2,
            // Every start of frame but the Huffman, arithmetic and
            // restart tables that share their range.
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                return Some((be16(bytes, at + 7)?, be16(bytes, at + 5)?));
            }
            _ => at += 2 + usize::try_from(be16(bytes, at + 2)?).ok()?,
        }
    }
}

/// What a picture's file ends in, by its type.
fn extension(kind: &str) -> &'static str {
    match kind {
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "png",
    }
}

fn hashed(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

/// The copies kept, newest first, what the clipboard holds now when it's a
/// copy kept, where their files go and the session their list is kept
/// for, how much room pictures have, what the clipboard holds as the
/// shell is told it, and how many times what's served has changed. Then
/// whether the copies are a run before's and nothing has been heard
/// since, whether the list couldn't be written and that was said, and
/// the same of a text copy's file.
struct History {
    copies: VecDeque<Copy>,
    keep: usize,
    current: Option<Content>,
    files: Option<PathBuf>,
    session: Option<String>,
    room: usize,
    next: u64,
    now: Value,
    changes: u64,
    taken_up: bool,
    unlisted: bool,
    unkept: bool,
}

/// How a start found what a run before it kept: with no directory to
/// keep copies in, with no session to name, with no list of this
/// session's, or with one, of whose copies it kept so many.
#[derive(Debug, PartialEq)]
enum Found {
    Nowhere,
    Unnamed,
    Unlisted,
    Listed { kept: usize, of: usize },
}

impl Found {
    /// What a start says of it in the journal, so Copies found empty
    /// after a restart says why (a council, 2026-12-11). Nothing where
    /// no copy is on file.
    fn said(&self, dir: &Path) -> Option<String> {
        let dir = dir.display();
        match self {
            Found::Nowhere => None,
            Found::Unnamed => Some(format!(
                "No copies are taken up or kept in {dir}: there is no compositor's socket \
                 to name this session by."
            )),
            Found::Unlisted => Some(format!(
                "No copies are taken up: {dir} lists none for this session."
            )),
            Found::Listed { kept, of } => Some(format!(
                "Took up {kept} of the {of} copies {dir} lists for this session."
            )),
        }
    }
}

/// What the clipboard holds once a program copies: nothing of a secret,
/// and text only where it was read as text.
fn offered(types: &[String], heard: Option<&Heard>) -> Value {
    if types.iter().any(|kind| kind == SECRET) {
        return rows::now::<&str>(&[], "");
    }
    let text = match heard {
        Some(Heard::Text(text)) => text.as_str(),
        _ => "",
    };
    rows::now(types, text)
}

impl History {
    fn new(keep: usize, files: Option<PathBuf>, room: usize) -> History {
        History {
            copies: VecDeque::new(),
            keep,
            current: None,
            files,
            session: None,
            room,
            next: 1,
            now: rows::now::<&str>(&[], ""),
            changes: 0,
            taken_up: false,
            unlisted: false,
            unkept: false,
        }
    }

    /// Makes its directory and takes up the copies a run before this one
    /// kept there for the same session, oldest first as they were
    /// copied, so what it keeps and the room pictures have bound them as
    /// they bound any copy. One whose file is gone or can't be read is
    /// left out, and every file it then doesn't keep is removed, another
    /// session's list and copies among them. With no session to name it
    /// starts empty and writes no list. Answers how it found them.
    fn take_up(&mut self, session: Option<String>) -> io::Result<Found> {
        let Some(dir) = self.files.clone() else {
            return Ok(Found::Nowhere);
        };
        files::prepared(&dir)?;
        let list = session
            .as_deref()
            .and_then(|session| files::listed(&dir, session));
        let mut found = match (&session, &list) {
            (None, _) => Found::Unnamed,
            (Some(_), None) => Found::Unlisted,
            (Some(_), Some(list)) => Found::Listed {
                kept: 0,
                of: list.copies.len(),
            },
        };
        self.session = session;
        if let Some(list) = list {
            self.next = self.next.max(list.next);
            for listed in list.copies.iter().rev() {
                if let Some(content) = taken_up(&dir, listed) {
                    self.next = self.next.max(listed.id.saturating_add(1));
                    self.add(Copy {
                        at: listed.at,
                        id: listed.id,
                        content,
                    });
                }
            }
            self.current = list
                .holds
                .and_then(|id| self.copies.iter().find(|kept| kept.id == id))
                .map(|kept| kept.content.clone());
            self.taken_up = !self.copies.is_empty();
            if let Found::Listed { kept, .. } = &mut found {
                *kept = self.copies.len();
            }
        }
        // A list taken up is left where it is, and written over whole
        // just after, so no stop between the two leaves copies with no
        // list. Any other is another session's, or names nothing kept.
        let mut kept: Vec<String> = self.copies.iter().map(file_of).collect();
        if self.taken_up {
            kept.push(files::LIST.to_owned());
        }
        files::cleared(&dir, &kept)?;
        self.list();
        Ok(found)
    }

    /// Writes the list of what it keeps beside the copies, where it has a
    /// directory and a session to keep it for, and takes the list away
    /// where it keeps none, so the directory of one that forgot
    /// everything is empty. A list that can't be written is said once,
    /// and once again should one fail after one that was: the copies
    /// stand in this run, and a restart takes up the last list written,
    /// or none.
    fn list(&mut self) {
        let (Some(dir), Some(session)) = (&self.files, &self.session) else {
            return;
        };
        if self.copies.is_empty() {
            let _ = fs::remove_file(dir.join(files::LIST));
            return;
        }
        let copies = self
            .copies
            .iter()
            .map(|copy| files::Listed {
                id: copy.id,
                at: copy.at,
                file: file_of(copy),
                kind: match &copy.content {
                    Content::Text(_) => None,
                    Content::Picture(picture) => Some(picture.kind.to_owned()),
                },
            })
            .collect();
        let holds = self.current.as_ref().and_then(|current| {
            self.copies
                .iter()
                .find(|kept| kept.content.same(current))
                .map(|kept| kept.id)
        });
        let list = files::List {
            next: self.next,
            holds,
            copies,
        };
        let saved = files::save(dir, session, &list);
        if let Err(error) = &saved
            && !self.unlisted
        {
            eprintln!(
                "The list of copies can't be written in {}: {error}. A restart won't find \
                 the copies made from here on.",
                dir.display()
            );
        }
        self.unlisted = saved.is_err();
    }

    /// Keeps a text copy's file, where copies have files. One already
    /// there is the same text under the same number, copied again. One
    /// that can't be written is said once, and once again should one
    /// fail after one that was: its copy stands in this run, and a
    /// restart leaves it out.
    fn keep_text(&mut self, copy: &Copy) {
        let (Some(dir), Some(_), Content::Text(text)) = (&self.files, &self.session, &copy.content)
        else {
            return;
        };
        let file = dir.join(files::text_file(copy.id));
        if file.exists() {
            return;
        }
        let kept = files::replaced(&file, text.as_bytes());
        if let Err(error) = &kept
            && !self.unkept
        {
            eprintln!(
                "A copy can't be written in {}: {error}. A restart won't find it.",
                dir.display()
            );
        }
        self.unkept = kept.is_err();
    }

    /// Removes the file of a copy no longer kept.
    fn gone(&self, copy: &Copy) {
        match (&copy.content, &self.files) {
            (Content::Picture(picture), _) => {
                let _ = fs::remove_file(&picture.path);
            }
            (Content::Text(_), Some(dir)) => {
                let _ = fs::remove_file(dir.join(files::text_file(copy.id)));
            }
            (Content::Text(_), None) => {}
        }
    }

    /// What the clipboard holds now.
    fn holds(&mut self, now: Value) {
        if now != self.now {
            self.now = now;
            self.changes += 1;
        }
    }

    /// What the clipboard holds once it offers the copy this offers, or
    /// nothing while it offers none.
    fn holds_current(&mut self) {
        // Emptied, chosen or forgotten: what's heard next is a copy made
        // now, not the clipboard as a restart found it.
        self.taken_up = false;
        let now = match &self.current {
            Some(Content::Text(text)) => rows::now(&TEXT, text),
            Some(content @ Content::Picture(_)) => rows::now(&content.types(), ""),
            None => rows::now::<&str>(&[], ""),
        };
        self.holds(now);
    }

    /// Everything it serves: a row for each copy, newest first, and beside
    /// them how many there are and what the clipboard holds.
    fn records(&self, words: &Words) -> (Vec<Value>, Vec<Value>) {
        let rows = self.copies.iter().map(|copy| copy.row(words)).collect();
        let beside = vec![rows::summary(self.copies.len(), words), self.now.clone()];
        (rows, beside)
    }

    /// Keeps a copy, unless it's blank text. One copied again moves to the
    /// front rather than being kept twice. The oldest go once there are more
    /// than it keeps, and the oldest pictures once they take more room than
    /// they have, never the one just kept. Answers whether it was kept.
    fn add(&mut self, copy: Copy) -> bool {
        if let Content::Text(text) = &copy.content
            && text.trim().is_empty()
        {
            return false;
        }
        self.keep_text(&copy);
        self.copies.retain(|kept| !kept.content.same(&copy.content));
        self.copies.push_front(copy);
        let mut gone = Vec::new();
        while self.copies.len() > self.keep {
            gone.extend(self.copies.pop_back());
        }
        while self.picture_bytes() > self.room {
            let Some(oldest) = self
                .copies
                .iter()
                .skip(1)
                .rposition(|kept| matches!(kept.content, Content::Picture(_)))
            else {
                break;
            };
            gone.extend(self.copies.remove(oldest + 1));
        }
        for copy in gone {
            self.gone(&copy);
        }
        self.changes += 1;
        true
    }

    fn picture_bytes(&self) -> usize {
        self.copies
            .iter()
            .map(|kept| match &kept.content {
                Content::Picture(picture) => picture.bytes,
                Content::Text(_) => 0,
            })
            .sum()
    }

    /// A picture as it's kept: the one kept already when it's the same
    /// picture, or else a new one in its own file. None when it's empty, as
    /// one is whose program closed before handing it over, when pictures
    /// aren't kept, or when its file can't be written, which is said as
    /// a text copy's is (`keep_text`): unsaid, a picture copied was
    /// listed nowhere with no word why (a council, 2026-12-11).
    fn picture(&mut self, kind: &'static str, bytes: &[u8]) -> Option<Content> {
        if bytes.is_empty() {
            return None;
        }
        let hash = hashed(bytes);
        let known = self.copies.iter().find_map(|kept| match &kept.content {
            Content::Picture(picture) if picture.hash == hash && picture.bytes == bytes.len() => {
                Some(picture.clone())
            }
            _ => None,
        });
        if let Some(picture) = known {
            return Some(Content::Picture(picture));
        }
        let id = self.next;
        let path = self
            .files
            .as_ref()?
            .join(format!("{id}.{}", extension(kind)));
        let kept = files::written(&path, bytes);
        if let Err(error) = &kept
            && !self.unkept
        {
            eprintln!(
                "A picture copied can't be kept as {}: {error}. It isn't listed.",
                path.display()
            );
        }
        self.unkept = kept.is_err();
        kept.ok()?;
        self.next += 1;
        Some(Content::Picture(Picture {
            id,
            kind,
            path,
            bytes: bytes.len(),
            hash,
            size: dimensions(kind, bytes),
        }))
    }

    /// A copy's number: a picture's own, the number text kept already had
    /// when it's copied again, or else the next.
    fn number(&mut self, content: &Content) -> u64 {
        let known = match content {
            Content::Picture(picture) => Some(picture.id),
            Content::Text(_) => self
                .copies
                .iter()
                .find(|kept| kept.content.same(content))
                .map(|kept| kept.id),
        };
        known.unwrap_or_else(|| {
            self.next += 1;
            self.next - 1
        })
    }

    /// What the clipboard now holds: a copy, kept if it can be, or for one
    /// that can't, nothing to give back once its program lets go. Answers
    /// the copy when it was kept. The list is written after either, so a
    /// restart gives back no copy the clipboard has since let go of.
    fn copied(&mut self, heard: Option<Heard>) -> Option<Copy> {
        let first = std::mem::take(&mut self.taken_up);
        let copy = self.heard(heard, first);
        self.list();
        copy
    }

    /// `copied`, but for the list. What a run that took copies up hears
    /// `first` is the clipboard as it stood through the restart: where
    /// that is the newest copy kept it is no copy made again, and keeps
    /// when it came.
    fn heard(&mut self, heard: Option<Heard>, first: bool) -> Option<Copy> {
        self.current = None;
        if self.keep == 0 {
            return None;
        }
        let content = match heard? {
            Heard::Text(text) => Content::Text(text),
            Heard::Picture { kind, bytes } => self.picture(kind, &bytes)?,
        };
        if first
            && let Some(newest) = self.copies.front()
            && newest.content.same(&content)
        {
            self.current = Some(content);
            return Some(newest.clone());
        }
        let id = self.number(&content);
        let copy = Copy {
            at: now(),
            id,
            content,
        };
        if !self.add(copy.clone()) {
            return None;
        }
        self.current = Some(copy.content.clone());
        Some(copy)
    }

    /// Copy N, moved to the front as what the clipboard holds, as the shell
    /// asks when it's chosen.
    fn choose(&mut self, id: u64) -> Option<Copy> {
        let at = self.copies.iter().position(|kept| kept.id == id)?;
        let mut copy = self.copies.remove(at)?;
        copy.at = now();
        self.copies.push_front(copy.clone());
        self.current = Some(copy.content.clone());
        self.changes += 1;
        self.list();
        Some(copy)
    }

    /// Forgets every copy, and what the clipboard holds with them, which is
    /// nothing now, since it gives nothing.
    fn forget(&mut self) {
        let forgotten: Vec<Copy> = self.copies.drain(..).collect();
        for copy in &forgotten {
            self.gone(copy);
        }
        self.current = None;
        self.changes += 1;
        self.holds_current();
        self.list();
    }
}

/// What's served to the shell: the interface's watches, the rows as they
/// were last sent, the words they're said in, and how many changes of the
/// history they hold.
struct Served {
    shared: Arc<Shared>,
    kept: Kept,
    words: Words,
    // Emoji's rows, made once, since the list doesn't change.
    emoji: Vec<Value>,
    changes: Option<u64>,
}

impl Served {
    /// Sends the shell what changed in the history since it was last sent,
    /// unless nothing has.
    fn send(&mut self, history: &History) {
        if self.changes == Some(history.changes) {
            return;
        }
        self.changes = Some(history.changes);
        let (rows, beside) = history.records(&self.words);
        let moved = self.kept.take(rows, beside);
        if !moved.changed.is_empty() || !moved.gone.is_empty() {
            let records = self.kept.all().chain(&self.emoji).cloned().collect();
            self.shared.change(records, json!({}));
        }
    }
}

/// The name of a kept copy's file in the directory copies are kept in.
fn file_of(copy: &Copy) -> String {
    match &copy.content {
        Content::Text(_) => files::text_file(copy.id),
        Content::Picture(picture) => picture
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

/// A copy a list names, read back from its file: text from the file its
/// number names, a picture of a type it reads, sized and told apart
/// again from its bytes. None for a copy the list names any other way.
fn taken_up(dir: &Path, listed: &files::Listed) -> Option<Content> {
    let path = dir.join(&listed.file);
    let Some(kind) = &listed.kind else {
        if listed.file != files::text_file(listed.id) {
            return None;
        }
        // A copy whose file is gone or torn is left out of what's taken
        // up, the rest standing: it was his copy, never the list's word.
        let text = String::from_utf8(files::read(&path)?).ok()?;
        return Some(Content::Text(text));
    };
    let kind = PICTURE.iter().copied().find(|known| known == kind)?;
    if listed.file != format!("{}.{}", listed.id, extension(kind)) {
        return None;
    }
    // As for text: a picture whose file is gone is left out, alone.
    let bytes = files::read(&path).filter(|bytes| !bytes.is_empty())?;
    Some(Content::Picture(Picture {
        id: listed.id,
        kind,
        path,
        bytes: bytes.len(),
        hash: hashed(&bytes),
        size: dimensions(kind, &bytes),
    }))
}

/// What the Wayland side needs: the history and what's served of it, the
/// types each offer has said it can be read as until its selection
/// arrives, the largest copies it reads, while a copy is offered in its
/// program's place, that offer, the keyboard a paste's keys are pressed
/// through, and how a paste waiting on the launcher to let go of the keys
/// says it may press them, and the highlighted text's offer, read only as
/// a get asks for it, and since when.
struct State {
    connection: Connection,
    primary: Option<(ExtDataControlOfferV1, Vec<String>)>,
    primary_at: u128,
    history: History,
    served: Served,
    offers: HashMap<ObjectId, Vec<String>>,
    largest: usize,
    largest_picture: usize,
    pictures: bool,
    manager: ExtDataControlManagerV1,
    device: ExtDataControlDeviceV1,
    held: Option<ExtDataControlSourceV1>,
    // The clipboard emptied, and nothing has been copied since.
    emptied: bool,
    // The compositor took the clipboard away, which ends the program.
    taken: bool,
    keyboard: Option<ZwpVirtualKeyboardV1>,
    niri: Option<PathBuf>,
    pressing: mpsc::Sender<Asked>,
    waking: PipeWriter,
    started: Instant,
}

impl State {
    /// Offers the copy the clipboard holds, in place of the program that
    /// let go of it, or as the shell chose it.
    fn hold(&mut self, handle: &QueueHandle<Self>) {
        let Some(types) = self.history.current.as_ref().map(Content::types) else {
            return;
        };
        let source = self.manager.create_data_source(handle, ());
        for kind in types {
            source.offer(kind.to_string());
        }
        source.offer(OURS.to_string());
        self.device.set_selection(Some(&source));
        if let Some(before) = self.held.replace(source) {
            before.destroy();
        }
    }

    /// Puts a copy on the clipboard, as the shell asked: one kept, or the
    /// shell's own text, kept as a copy is. Answers whether it's there.
    fn offer(&mut self, which: Which, handle: &QueueHandle<Self>) -> bool {
        let offered = match which {
            Which::Kept(id) => self.history.choose(id),
            Which::Text(text) => self.history.copied(Some(Heard::Text(text))),
        };
        if offered.is_none() {
            return false;
        }
        self.history.holds_current();
        self.hold(handle);
        true
    }

    /// Puts a copy on the clipboard, then waits, away from the Wayland
    /// side, for the launcher to let go of the keys, and asks for the paste
    /// keys to be pressed once it has: those named, or those of the window
    /// under it. The paste is answered then, or with no window to paste
    /// into, as a copy.
    fn paste(
        &mut self,
        which: Which,
        keys: Option<Keys>,
        reply: Reply,
        handle: &QueueHandle<Self>,
    ) {
        let asked = Instant::now();
        if !self.offer(which, handle) {
            eprintln!("That copy isn't kept, so nothing was pasted.");
            let _ = reply.send(self.unkept());
            return;
        }
        let (Ok(mut waking), niri) = (self.waking.try_clone(), self.niri.clone()) else {
            let _ = reply.send(self.unpasted());
            return;
        };
        let pressing = self.pressing.clone();
        thread::spawn(move || {
            // Asked before the launcher lets go, since an ask after waits
            // behind niri drawing, which held a paste's keys 119 ms on a
            // builder (2026-11-11). The workspace's active window is asked,
            // since niri says no window is focused while the launcher holds
            // the keys, which left a paste into kitty with nowhere to go.
            let Some(keys) = keys.or_else(|| under(niri.as_deref())) else {
                let _ = reply.send(json!({ "copied": true }));
                return;
            };
            let said = if keys_let_go(niri.as_deref()) {
                let let_go = Instant::now();
                Asked::Press(keys, let_go - asked, let_go, reply)
            } else {
                eprintln!("The launcher never let go of the keys, so nothing was pasted.");
                Asked::Unpasted(reply)
            };
            if pressing.send(said).is_ok() {
                let _ = waking.write_all(b"!");
            }
        });
    }

    /// Does what the shell asked, answering it then, or for a paste, once
    /// its keys are pressed.
    fn wanted(&mut self, wanted: Wanted, reply: Reply, handle: &QueueHandle<Self>) {
        let answer = match wanted {
            Wanted::Copy(which) => {
                if self.offer(which, handle) {
                    json!({ "copied": true })
                } else {
                    self.unkept()
                }
            }
            Wanted::Paste(which, keys) => return self.paste(which, keys, reply, handle),
            Wanted::Clear => {
                self.history.forget();
                json!({ "cleared": true })
            }
        };
        let _ = reply.send(answer);
    }

    /// Does what was asked of the clipboard's thread: what the shell
    /// wanted, or a paste's keys pressed once the launcher let go of them.
    fn asked(&mut self, asked: Asked, handle: &QueueHandle<Self>) {
        match asked {
            Asked::Wanted(wanted, reply) => self.wanted(wanted, reply, handle),
            Asked::Press(keys, letting_go, let_go, reply) => {
                let answer = if self.press(keys) {
                    eprintln!("{}", pasted(letting_go, let_go.elapsed()));
                    json!({ "pasted": true })
                } else {
                    self.unpasted()
                };
                let _ = reply.send(answer);
            }
            Asked::Unpasted(reply) => {
                let _ = reply.send(self.unpasted());
            }
            Asked::Selection(reply) => self.selection(reply),
        }
    }

    /// Reads the highlighted text from its program, away from the Wayland
    /// side, and answers it: empty with none, or none as text, or a secret.
    fn selection(&self, reply: Reply) {
        let at = self.primary_at;
        let asked = self.primary.as_ref().and_then(|(offer, types)| {
            let Some(Readable::Text(kind)) = readable(types, false) else {
                return None;
            };
            asked_for(&self.connection, offer, kind)
        });
        let Some(reader) = asked else {
            let _ = reply.send(selection("", at));
            return;
        };
        thread::spawn(move || {
            let text = read_in_time(reader, SELECTED).map_or_else(String::new, selected);
            let _ = reply.send(selection(&text, at));
        });
    }

    /// The answer to a paste that never landed.
    fn unpasted(&self) -> Value {
        let said = self.served.words.said("unpasted");
        refused("unpasted", "the paste keys were never pressed", &said)
    }

    /// The answer to an ask for a copy that's no longer kept.
    fn unkept(&self) -> Value {
        let said = self.served.words.said("unkept");
        refused("unkept", "that copy is no longer kept", &said)
    }

    /// Presses the paste keys through the virtual keyboard: its modifiers
    /// held, V pressed and let go, then the modifiers let go. Answers
    /// whether there was a keyboard to press them on.
    fn press(&self, keys: Keys) -> bool {
        let Some(keyboard) = &self.keyboard else {
            eprintln!("The compositor has no virtual keyboard, so nothing was pasted.");
            return false;
        };
        let time = u32::try_from(self.started.elapsed().as_millis()).unwrap_or(u32::MAX);
        keyboard.modifiers(keys.modifiers(), 0, 0, 0);
        keyboard.key(time, V, 1);
        keyboard.key(time, V, 0);
        keyboard.modifiers(0, 0, 0, 0);
        true
    }
}

/// A virtual keyboard on the seat, given its own keymap, or none when the
/// compositor has none to give.
fn virtual_keyboard(
    manager: Option<&ZwpVirtualKeyboardManagerV1>,
    seat: &wl_seat::WlSeat,
    handle: &QueueHandle<State>,
) -> Option<ZwpVirtualKeyboardV1> {
    let keyboard = manager?.create_virtual_keyboard(seat, handle, ());
    let mut keymap = File::from(memfd_create("paste-keymap", MemfdFlags::CLOEXEC).ok()?);
    // The keymap's size counts the NUL that ends it, as XKB reads it.
    keymap.write_all(KEYMAP.as_bytes()).ok()?;
    keymap.write_all(&[0]).ok()?;
    let size = u32::try_from(KEYMAP.len() + 1).ok()?;
    // XKB's text format, the only one the protocol knows.
    keyboard.keymap(1, keymap.as_fd(), size);
    Some(keyboard)
}

impl Dispatch<ZwpVirtualKeyboardManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardManagerV1,
        _: <ZwpVirtualKeyboardManagerV1 as Proxy>::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwpVirtualKeyboardV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpVirtualKeyboardV1,
        _: <ZwpVirtualKeyboardV1 as Proxy>::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtDataControlSourceV1, ()> for State {
    fn event(
        state: &mut Self,
        source: &ExtDataControlSourceV1,
        event: ext_data_control_source_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            // Read when asked, so a history forgotten since gives nothing.
            ext_data_control_source_v1::Event::Send { fd, .. } => {
                let content = state.history.current.clone();
                thread::spawn(move || {
                    let mut file = File::from(fd);
                    match content {
                        Some(Content::Text(text)) => {
                            let _ = file.write_all(text.as_bytes());
                        }
                        // One whose file went from under this run,
                        // as its directory removed does, gives
                        // nothing, and says so.
                        Some(Content::Picture(picture)) => match File::open(&picture.path) {
                            Ok(mut kept) => {
                                let _ = io::copy(&mut kept, &mut file);
                            }
                            Err(error) => eprintln!(
                                "A kept picture can't be given back from {}: {error}.",
                                picture.path.display()
                            ),
                        },
                        None => {}
                    }
                });
            }
            // Something else was copied, which holds the clipboard now.
            ext_data_control_source_v1::Event::Cancelled => {
                source.destroy();
                if state.held.as_ref() == Some(source) {
                    state.held = None;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_seat::WlSeat,
        _: wl_seat::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtDataControlManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ExtDataControlManagerV1,
        _: <ExtDataControlManagerV1 as Proxy>::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtDataControlOfferV1, ()> for State {
    fn event(
        state: &mut Self,
        offer: &ExtDataControlOfferV1,
        event: ext_data_control_offer_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_data_control_offer_v1::Event::Offer { mime_type } = event {
            state.offers.entry(offer.id()).or_default().push(mime_type);
        }
    }
}

impl Dispatch<ExtDataControlDeviceV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtDataControlDeviceV1,
        event: ext_data_control_device_v1::Event,
        (): &(),
        connection: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_data_control_device_v1::Event::DataOffer { id } => {
                state.offers.insert(id.id(), Vec::new());
            }
            ext_data_control_device_v1::Event::Selection { id: Some(offer) } => {
                state.emptied = false;
                let types = state.offers.remove(&offer.id()).unwrap_or_default();
                // Its own offer, heard back: the clipboard holds what it did.
                if types.iter().any(|kind| kind == OURS) {
                    offer.destroy();
                    return;
                }
                let heard = match readable(&types, state.pictures) {
                    Some(Readable::Text(kind)) => receive(connection, &offer, kind, state.largest)
                        .and_then(|bytes| String::from_utf8(bytes).ok())
                        .map(Heard::Text),
                    Some(Readable::Picture(kind)) => {
                        receive(connection, &offer, kind, state.largest_picture)
                            .map(|bytes| Heard::Picture { kind, bytes })
                    }
                    None => None,
                };
                offer.destroy();
                let now = offered(&types, heard.as_ref());
                state.history.copied(heard);
                state.history.holds(now);
            }
            // The program holding the clipboard let go of it: what it held
            // is offered once the events after this are read (run).
            ext_data_control_device_v1::Event::Selection { id: None } => {
                state.emptied = true;
            }
            // The selection a middle click pastes isn't kept, only held to
            // be read as a get asks for it.
            ext_data_control_device_v1::Event::PrimarySelection { id } => {
                let held = id.map(|offer| {
                    let types = state.offers.remove(&offer.id()).unwrap_or_default();
                    (offer, types)
                });
                if let Some((before, _)) = std::mem::replace(&mut state.primary, held) {
                    before.destroy();
                }
                state.primary_at = now();
            }
            ext_data_control_device_v1::Event::Finished => {
                state.taken = true;
            }
            _ => {}
        }
    }

    event_created_child!(State, ExtDataControlDeviceV1, [
        ext_data_control_device_v1::EVT_DATA_OFFER_OPCODE => (ExtDataControlOfferV1, ()),
    ]);
}

/// Reads an offer as a type, or nothing when it's larger than `largest` or
/// its program doesn't hand it over in time.
fn receive(
    connection: &Connection,
    offer: &ExtDataControlOfferV1,
    kind: &str,
    largest: usize,
) -> Option<Vec<u8>> {
    let bytes = read_in_time(asked_for(connection, offer, kind)?, largest)?;
    (bytes.len() <= largest).then_some(bytes)
}

/// Asks an offer's program for it as a type, and gives where it's read.
fn asked_for(
    connection: &Connection,
    offer: &ExtDataControlOfferV1,
    kind: &str,
) -> Option<PipeReader> {
    let (reader, writer) = io::pipe().ok()?;
    offer.receive(kind.to_string(), writer.as_fd());
    connection.flush().ok()?;
    // The program writes into its own copy of the pipe; once it closes that,
    // the read ends.
    drop(writer);
    Some(reader)
}

/// What a program hands over, up to a byte past `largest`, or nothing when
/// it doesn't in time.
fn read_in_time(reader: PipeReader, largest: usize) -> Option<Vec<u8>> {
    let (sent, heard) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let read = reader.take(largest as u64 + 1).read_to_end(&mut bytes);
        let _ = sent.send(read.map(|_| bytes));
    });
    heard.recv_timeout(PATIENCE).ok()?.ok()
}

fn now() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis())
}

/// What the interface names this daemon, and the kinds of record it holds.
const DOMAIN: Domain = Domain {
    name: "clipboard",
    kinds: &["row", "summary", "now", "selection"],
    sole: &[],
    named_only: &["selection"],
};

/// The highlighted text, read on the Wayland side as a get asks for it,
/// and answered as it answers, on the asking connection's thread.
fn read(asked: mpsc::Sender<Asked>, wake: PipeWriter) -> Reading {
    let wake = Mutex::new(wake);
    Box::new(move |key| {
        if key != PRIMARY {
            return None;
        }
        let (reply, answer) = mpsc::channel();
        let handed = asked.send(Asked::Selection(reply)).is_ok()
            && wake
                .lock()
                .is_ok_and(|mut wake| wake.write_all(b"!").is_ok());
        if !handed {
            return None;
        }
        answer.recv_timeout(ANSWERING).ok()
    })
}

/// The shell's own asks, handed to the Wayland side, which is woken to do
/// them, and answered as it answers, on the asking connection's thread. A
/// search needs nothing of Wayland's, so it's answered on that thread
/// from the emoji's `index`, at once.
fn own(asked: mpsc::Sender<Asked>, wake: PipeWriter, index: search::Index) -> Own {
    let wake = Mutex::new(wake);
    Box::new(move |said| {
        if said["ask"] == "search" {
            return Some(index.answer(said));
        }
        let wanted = wanted(said)?;
        let (reply, answer) = mpsc::channel();
        let handed = asked.send(Asked::Wanted(wanted, reply)).is_ok()
            && wake
                .lock()
                .is_ok_and(|mut wake| wake.write_all(b"!").is_ok());
        let silent = || refused("not-answering", "the clipboard isn't answering", "");
        if !handed {
            return Some(silent());
        }
        Some(answer.recv_timeout(ANSWERING).unwrap_or_else(|_| silent()))
    })
}

/// The clipboard's words, from the launcher's vocabulary.
fn worded(vocabulary: &Path) -> Result<Words, String> {
    let text = fs::read_to_string(vocabulary)
        .map_err(|e| format!("can't read {}: {e}", vocabulary.display()))?;
    Words::from_vocabulary(&text, Numbers::default())
        .map_err(|e| format!("{} isn't JSON: {e}", vocabulary.display()))
}

/// Emoji's rows, from the list `--emoji` names, or none without one,
/// their groups' counts grouped with the comma (`Words::figure` over
/// `Numbers::default()`), since this daemon is given no account's number marks.
fn emoji_rows(list: Option<&Path>, words: &Words) -> Result<Vec<Value>, String> {
    list.map_or_else(
        || Ok(Vec::new()),
        |list| {
            fs::read_to_string(list)
                .map(|text| emoji::records(&text, words))
                .map_err(|e| format!("can't read {}: {e}", list.display()))
        },
    )
}

fn lost(error: impl std::fmt::Display) -> String {
    format!("lost Wayland: {error}")
}

/// The copies a run starts with: what a run before it left on file for
/// this session, the journal told what was found.
fn begun(settings: &Settings) -> Result<History, String> {
    let mut history = History::new(settings.keep, settings.files.clone(), settings.room);
    let dir = settings.files.as_deref().unwrap_or(Path::new(""));
    let found = history
        .take_up(files::session())
        .map_err(|e| format!("can't keep copies in {}: {e}", dir.display()))?;
    if let Some(said) = found.said(dir) {
        eprintln!("{said}");
    }
    Ok(history)
}

fn run(settings: &Settings, words: Words, emoji: Vec<Value>) -> Result<(), String> {
    let history = begun(settings)?;
    let connection = Connection::connect_to_env().map_err(|e| format!("no Wayland: {e}"))?;
    let (globals, mut queue) =
        registry_queue_init::<State>(&connection).map_err(|e| format!("no registry: {e}"))?;
    let handle = queue.handle();
    let manager: ExtDataControlManagerV1 = globals
        .bind(&handle, 1..=1, ())
        .map_err(|_| "the compositor has no ext_data_control_manager_v1")?;
    let seat: wl_seat::WlSeat = globals
        .bind(&handle, 1..=9, ())
        .map_err(|_| "the compositor has no seat")?;
    let device = manager.get_data_device(&seat, &handle, ());
    let keyboards: Option<ZwpVirtualKeyboardManagerV1> = globals.bind(&handle, 1..=1, ()).ok();
    let keyboard = virtual_keyboard(keyboards.as_ref(), &seat, &handle);

    let listener = serve::listen(&settings.socket)
        .map_err(|e| format!("can't listen at {}: {e}", settings.socket.display()))?;
    let (asked, wanted) = mpsc::channel();
    let (mut woken, wake) = io::pipe().map_err(|e| format!("no pipe: {e}"))?;
    let (pressing, waking) = (
        asked.clone(),
        wake.try_clone().map_err(|e| format!("no pipe: {e}"))?,
    );
    let (selecting, waking_to_read) = (
        asked.clone(),
        wake.try_clone().map_err(|e| format!("no pipe: {e}"))?,
    );
    let shared = Shared::new(DOMAIN, own(asked, wake, search::Index::of(&emoji)));
    shared.read_on_get(&["selection"], read(selecting, waking_to_read));
    let mut served = Served {
        shared: Arc::clone(&shared),
        kept: Kept::default(),
        words,
        emoji,
        changes: None,
    };
    served.send(&history);
    serve::accept(shared, listener);

    let mut state = State {
        connection: connection.clone(),
        primary: None,
        primary_at: 0,
        history,
        served,
        offers: HashMap::new(),
        largest: settings.largest,
        largest_picture: settings.largest_picture,
        // One that keeps none has a directory only to clear it.
        pictures: settings.files.is_some() && settings.keep > 0,
        manager,
        device,
        held: None,
        emptied: false,
        taken: false,
        keyboard,
        niri: env::var_os("NIRI_SOCKET").map(PathBuf::from),
        pressing,
        waking,
        started: Instant::now(),
    };
    loop {
        queue.dispatch_pending(&mut state).map_err(lost)?;
        if state.emptied {
            queue.roundtrip(&mut state).map_err(lost)?;
        }
        if state.taken {
            return Err("the compositor took the clipboard away".to_owned());
        }
        // Emptied, the clipboard holds the copy given back, or nothing.
        if std::mem::take(&mut state.emptied) {
            state.history.holds_current();
            if state.history.current.is_some() {
                state.hold(&handle);
            }
        }
        for asked in wanted.try_iter() {
            state.asked(asked, &handle);
        }
        queue.flush().map_err(lost)?;
        state.served.send(&state.history);
        let Some(guard) = queue.prepare_read() else {
            continue;
        };
        let (wayland, asked) = waited(&guard.connection_fd(), &woken)?;
        if wayland {
            match guard.read() {
                Ok(_) => {}
                Err(WaylandError::Io(e)) if e.kind() == io::ErrorKind::WouldBlock => {}
                Err(e) => return Err(lost(e)),
            }
        } else {
            drop(guard);
        }
        if asked {
            let _ = woken.read(&mut [0; 64]);
        }
    }
}

/// Waits until the compositor or the shell has something to say, and says
/// which.
fn waited(wayland: &impl AsFd, woken: &PipeReader) -> Result<(bool, bool), String> {
    let mut fds = [
        PollFd::new(wayland, PollFlags::IN),
        PollFd::new(woken, PollFlags::IN),
    ];
    loop {
        match poll(&mut fds, None) {
            Ok(_) => break,
            Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(format!("can't wait: {e}")),
        }
    }
    Ok((!fds[0].revents().is_empty(), !fds[1].revents().is_empty()))
}

fn main() -> ExitCode {
    terminal_kit::main(&commands::help(), env!("CARGO_PKG_VERSION"), |context| {
        let settings = commands::settings(&context.args)?;
        let unread = |why: String| {
            Failure::new(Exit::Config, "clipboard-history can't read what it says").because(why)
        };
        let words = worded(&settings.vocabulary).map_err(unread)?;
        let emoji = emoji_rows(settings.emoji.as_deref(), &words).map_err(unread)?;
        run(&settings, words, emoji).map_err(|why| {
            Failure::new(
                Exit::Failed,
                "clipboard-history stopped hearing the clipboard",
            )
            .because(why)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::words;
    use std::os::unix::fs::PermissionsExt;

    fn types(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_secret_is_never_read() {
        let offered = types(&["text/plain;charset=utf-8", SECRET]);
        assert_eq!(readable(&offered, true), None);
        assert_eq!(readable(&types(&["image/png", SECRET]), true), None);
    }

    #[test]
    fn text_is_read_as_utf8_first() {
        let offered = types(&["TEXT", "text/plain", "text/plain;charset=utf-8"]);
        assert_eq!(
            readable(&offered, true),
            Some(Readable::Text("text/plain;charset=utf-8"))
        );
    }

    #[test]
    fn text_is_read_before_a_picture_offered_beside_it() {
        let offered = types(&["image/png", "text/plain"]);
        assert_eq!(readable(&offered, true), Some(Readable::Text("text/plain")));
    }

    #[test]
    fn a_picture_is_read_as_png_first() {
        let offered = types(&["image/gif", "image/jpeg", "image/png"]);
        assert_eq!(
            readable(&offered, true),
            Some(Readable::Picture("image/png"))
        );
    }

    #[test]
    fn a_picture_is_not_read_when_pictures_arent_kept() {
        assert_eq!(readable(&types(&["image/png"]), false), None);
    }

    #[test]
    fn highlighted_text_is_given_whole_up_to_its_limit() {
        assert_eq!(selected(b"highlighted words".to_vec()), "highlighted words");
        let long = "a".repeat(SELECTED + 10);
        assert_eq!(selected(long.into_bytes()).len(), SELECTED);
    }

    #[test]
    fn a_character_cut_at_the_limit_is_left_out() {
        let mut text = "a".repeat(SELECTED - 1);
        text.push('é');
        let given = selected(text.into_bytes());
        assert_eq!(given, "a".repeat(SELECTED - 1), "no half of a character");
    }

    #[test]
    fn highlighted_text_not_utf8_is_read_as_near_as_it_can_be() {
        assert_eq!(selected(vec![b'o', 0xff, b'k']), "o\u{fffd}k");
    }

    #[test]
    fn highlighted_text_is_answered_as_a_selection_record() {
        assert_eq!(
            selection("words", 7),
            json!({"key": "selection:primary", "kind": "selection", "text": "words", "at": 7})
        );
    }

    #[test]
    fn a_picture_the_shell_cant_draw_is_not_read() {
        assert_eq!(readable(&types(&["image/tiff"]), true), None);
    }

    #[test]
    fn its_own_offer_is_never_read() {
        assert_eq!(readable(&types(&["text/plain", OURS]), true), None);
    }

    use files::directory;

    /// A history as a run starts one: its copies in `dir`, kept for
    /// `session`, those a run before it left there taken up.
    fn run_in(dir: &Path, session: &str, keep: usize) -> History {
        let mut kept = History::new(keep, Some(dir.to_path_buf()), 100);
        kept.take_up(Some(session.to_owned())).unwrap();
        kept
    }

    /// The names of the files in a directory, in order.
    fn names(dir: &Path) -> Vec<String> {
        let named: std::collections::BTreeSet<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        named.into_iter().collect()
    }

    fn history(keep: usize) -> History {
        History::new(keep, None, 0)
    }

    /// The keys of the rows it serves, in their order.
    fn keys(history: &History) -> Vec<String> {
        let (rows, _) = history.records(&words());
        rows.iter()
            .map(|row| row["key"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "it's what copied takes, as Wayland gives it"
    )]
    fn picture(bytes: &[u8]) -> Option<Heard> {
        Some(Heard::Picture {
            kind: "image/png",
            bytes: bytes.to_vec(),
        })
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "it's what copied takes, as Wayland gives it"
    )]
    fn text(said: &str) -> Option<Heard> {
        Some(Heard::Text(said.to_string()))
    }

    #[test]
    fn a_kept_copy_is_what_the_clipboard_holds() {
        let mut kept = history(10);
        kept.copied(text("one"));
        assert_eq!(kept.current, Some(Content::Text("one".to_string())));
    }

    #[test]
    fn a_copy_not_kept_leaves_nothing_to_give_back() {
        let mut kept = history(10);
        kept.copied(text("one"));
        // A secret or something too large reads as none.
        assert_eq!(kept.copied(None), None);
        assert_eq!(kept.current, None);
        kept.copied(text("two"));
        kept.copied(text("  "));
        assert_eq!(kept.current, None);
    }

    #[test]
    fn a_picture_is_kept_in_a_file_of_its_own() {
        let dir = directory("kept");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        let copy = kept.copied(picture(b"a picture")).unwrap();
        let Content::Picture(made) = &copy.content else {
            panic!("not a picture: {copy:?}");
        };
        assert_eq!(fs::read(&made.path).unwrap(), b"a picture");
        assert_eq!(made.path.parent(), Some(dir.as_path()));
        let permissions = fs::metadata(&made.path).unwrap().permissions().mode();
        assert_eq!(permissions & 0o777, 0o600);
        assert_eq!(kept.current, Some(copy.content.clone()));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_never_handed_over_is_not_kept() {
        let dir = directory("empty");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        kept.copied(text("one"));
        assert_eq!(kept.copied(picture(b"")), None);
        assert_eq!(kept.current, None);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_is_not_kept_without_a_directory() {
        let mut kept = history(10);
        assert_eq!(kept.copied(picture(b"a picture")), None);
        assert_eq!(kept.current, None);
    }

    #[test]
    fn a_picture_copied_again_is_the_one_kept() {
        let dir = directory("again");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        let first = kept.copied(picture(b"a picture")).unwrap();
        kept.copied(text("between"));
        let again = kept.copied(picture(b"a picture")).unwrap();
        assert_eq!(first.content, again.content);
        assert_eq!(kept.copies.len(), 2);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_oldest_pictures_go_once_they_take_too_much_room() {
        let dir = directory("room");
        let mut kept = History::new(10, Some(dir.clone()), 10);
        let oldest = kept.copied(picture(b"aaaa")).unwrap();
        kept.copied(text("words take no room"));
        kept.copied(picture(b"bbbb"));
        kept.copied(picture(b"cccc"));
        assert_eq!(kept.copies.len(), 3);
        let Content::Picture(oldest) = oldest.content else {
            unreachable!()
        };
        assert!(!oldest.path.exists(), "the oldest picture's file is kept");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        // Its row goes with it.
        assert_eq!(
            keys(&kept),
            ["row:copies:4", "row:copies:3", "row:copies:2"]
        );
        assert_eq!(oldest.id, 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_past_what_it_keeps_leaves_its_row() {
        let dir = directory("told");
        let mut kept = History::new(1, Some(dir.clone()), 100);
        kept.copied(picture(b"a picture"));
        assert_eq!(keys(&kept), ["row:copies:1"]);
        kept.copied(text("one"));
        assert_eq!(keys(&kept), ["row:copies:2"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_past_what_it_keeps_goes_with_its_file() {
        let dir = directory("keep");
        let mut kept = History::new(1, Some(dir.clone()), 100);
        kept.copied(picture(b"a picture"));
        kept.copied(text("one"));
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_picture_chosen_moves_to_the_front_as_what_the_clipboard_holds() {
        let dir = directory("chosen");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        let made = kept.copied(picture(b"a picture")).unwrap();
        kept.copied(text("since"));
        let Content::Picture(picture) = &made.content else {
            unreachable!()
        };
        let chosen = kept.choose(picture.id).unwrap();
        assert_eq!(chosen.content, made.content);
        assert_eq!(kept.copies[0].content, made.content);
        assert_eq!(kept.current, Some(made.content.clone()));
        // A number no copy has, text and pictures sharing one count.
        assert_eq!(kept.choose(99), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn forgetting_forgets_what_the_clipboard_holds_too() {
        let dir = directory("forget");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        kept.copied(text("one"));
        kept.copied(picture(b"a picture"));
        kept.forget();
        assert!(kept.copies.is_empty());
        assert_eq!(kept.current, None);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_run_started_again_takes_up_what_the_one_before_kept() {
        let dir = directory("taken-up");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("one"));
        before.copied(picture(b"a picture"));
        before.copied(text("two\nlines"));
        let (kept, held, next) = (before.copies.clone(), before.current.clone(), before.next);
        drop(before);
        let after = run_in(&dir, "s", 10);
        assert_eq!(
            after.copies, kept,
            "its copies, their numbers or their times changed over a restart"
        );
        assert_eq!(
            after.current, held,
            "the clipboard isn't given back what it held"
        );
        assert_eq!(after.next, next, "a number could be given to two copies");
        assert!(held.is_some(), "nothing was held, so nothing was shown");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn another_sessions_copies_are_removed_and_none_taken_up() {
        let dir = directory("other");
        let mut before = run_in(&dir, "one session", 10);
        before.copied(text("one"));
        before.copied(picture(b"a picture"));
        let after = run_in(&dir, "the next", 10);
        assert!(
            after.copies.is_empty() && after.current.is_none(),
            "a copy outlived its session: {:?}",
            after.copies
        );
        assert_eq!(
            names(&dir),
            Vec::<String>::new(),
            "another session's copies or its list were left on file"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_run_with_no_session_to_name_starts_empty_and_lists_nothing() {
        let dir = directory("unnamed");
        run_in(&dir, "s", 10).copied(text("one"));
        let mut kept = History::new(10, Some(dir.clone()), 100);
        kept.take_up(None).unwrap();
        kept.copied(text("two"));
        assert_eq!(keys(&kept), ["row:copies:1"], "it took up or lost a copy");
        assert_eq!(
            names(&dir),
            Vec::<String>::new(),
            "copies of no session it can name were put on file"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copy_not_kept_is_never_written_nor_given_back_after_a_restart() {
        let dir = directory("unkept");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("one"));
        // A secret, or a copy it couldn't read, comes as nothing heard.
        assert_eq!(before.copied(None), None);
        assert_eq!(
            names(&dir),
            ["1.txt", files::LIST],
            "a copy not kept left a file"
        );
        let after = run_in(&dir, "s", 10);
        assert_eq!(keys(&after), ["row:copies:1"]);
        assert_eq!(
            after.current, None,
            "a restart gave back a copy the clipboard had let go of"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_text_copy_is_a_file_of_its_own_that_goes_when_it_does() {
        let dir = directory("text");
        let mut kept = run_in(&dir, "s", 2);
        for said in ["one", "two", "three"] {
            kept.copied(text(said));
        }
        assert_eq!(
            names(&dir),
            ["2.txt", "3.txt", files::LIST],
            "the copy past what it keeps kept its file, or one kept lost its own"
        );
        assert_eq!(fs::read_to_string(dir.join("3.txt")).unwrap(), "three");
        let mode = fs::metadata(dir.join("3.txt"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600, "a copy is another account's to read");
        kept.forget();
        assert_eq!(
            names(&dir),
            Vec::<String>::new(),
            "forgetting left a copy or its list on file"
        );
        assert!(
            run_in(&dir, "s", 2).copies.is_empty(),
            "a restart took up copies that were forgotten"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn what_the_clipboard_held_through_a_restart_keeps_when_it_came() {
        let dir = directory("came");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("older"));
        before.copied(text("held"));
        before.copies[0].at = 5;
        before.list();
        let mut after = run_in(&dir, "s", 10);
        let found = after.copied(text("held")).unwrap();
        assert_eq!(
            found.at, 5,
            "the clipboard as a restart found it reads as copied just now"
        );
        assert_eq!(keys(&after), ["row:copies:2", "row:copies:1"]);
        let again = after.copied(text("held")).unwrap();
        assert!(
            again.at > 5,
            "a copy made again kept its old time: {again:?}"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copy_made_once_the_clipboard_emptied_after_a_restart_is_a_new_one() {
        let dir = directory("emptied");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("held"));
        before.copies[0].at = 5;
        before.list();
        let mut after = run_in(&dir, "s", 10);
        after.holds_current();
        let again = after.copied(text("held")).unwrap();
        assert!(
            again.at > 5,
            "a copy made anew kept its old time: {again:?}"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_copy_whose_file_is_gone_is_left_out_alone_and_strays_are_cleared() {
        let dir = directory("gone");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("one"));
        before.copied(picture(b"a picture"));
        before.copied(text("three"));
        fs::remove_file(dir.join("1.txt")).unwrap();
        fs::write(dir.join("9.png"), b"left behind").unwrap();
        let after = run_in(&dir, "s", 10);
        assert_eq!(
            keys(&after),
            ["row:copies:3", "row:copies:2"],
            "one copy's lost file took others with it, or it was kept without one"
        );
        assert_eq!(
            names(&dir),
            ["2.png", "3.txt", files::LIST],
            "a file no copy kept is left in the directory"
        );
        let mode = fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o777,
            0o700,
            "the directory is another account's to read"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// A start says how it found what a run before kept, so Copies
    /// found empty after one says why: so many of those listed, none
    /// listed for this session, or no session to name.
    #[test]
    fn a_start_says_how_many_copies_it_took_up_or_why_none() {
        let dir = directory("found");
        let mut before = run_in(&dir, "s", 10);
        for said in ["one", "two", "three"] {
            before.copied(text(said));
        }
        fs::remove_file(dir.join("2.txt")).unwrap();
        let start = |session: Option<&str>| {
            History::new(10, Some(dir.clone()), 100)
                .take_up(session.map(str::to_owned))
                .unwrap()
        };
        let found = start(Some("s"));
        assert_eq!(found, Found::Listed { kept: 2, of: 3 });
        assert_eq!(
            found.said(Path::new("/run/copies")).as_deref(),
            Some("Took up 2 of the 3 copies /run/copies lists for this session.")
        );
        assert_eq!(start(Some("another")), Found::Unlisted);
        assert_eq!(start(None), Found::Unnamed);
        let nowhere = history(10).take_up(Some("s".to_owned())).unwrap();
        assert_eq!(nowhere, Found::Nowhere);
        assert_eq!(
            nowhere.said(&dir),
            None,
            "a run with no copies on file said it found some"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// A run that keeps none has the directory only to clear it: what
    /// a run that kept left there is removed, and nothing is put there.
    /// With the collection turned off its unit named no directory, so
    /// every text copy stood on file where nothing could forget it (a
    /// council, 2026-12-11).
    #[test]
    fn a_run_that_keeps_none_removes_what_one_that_kept_left() {
        let dir = directory("keeps-none");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("one"));
        before.copied(picture(b"a picture"));
        let mut none = run_in(&dir, "s", 0);
        assert_eq!(
            names(&dir),
            Vec::<String>::new(),
            "a run that keeps none left copies on file"
        );
        assert_eq!(none.copied(text("two")), None, "it kept a copy");
        assert_eq!(
            names(&dir),
            Vec::<String>::new(),
            "a run that keeps none put a copy on file"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// A run with less room for pictures, or that keeps fewer, takes up
    /// no more than it has room for and keeps, the newest, and the rest
    /// leave their files.
    #[test]
    fn a_run_that_keeps_fewer_takes_up_the_newest_alone() {
        let dir = directory("fewer");
        let mut before = run_in(&dir, "s", 10);
        before.copied(picture(b"aaaa"));
        before.copied(text("two"));
        before.copied(picture(b"bbbb"));
        before.copied(text("four"));
        let mut tight = History::new(10, Some(dir.clone()), 4);
        tight.take_up(Some("s".to_owned())).unwrap();
        assert_eq!(
            names(&dir),
            ["2.txt", "3.png", "4.txt", files::LIST],
            "the newer picture went for room, or the older one stayed"
        );
        let after = run_in(&dir, "s", 2);
        assert_eq!(
            keys(&after),
            ["row:copies:4", "row:copies:3"],
            "it took up more than it keeps, or not the newest"
        );
        assert_eq!(names(&dir), ["3.png", "4.txt", files::LIST]);
        fs::remove_dir_all(dir).unwrap();
    }

    /// A text copy whose file can't be written is said and left with
    /// nothing under its name, so no restart takes up a copy cut short;
    /// the next that can be is kept, and a failure after it is said
    /// anew. A directory where its making goes refuses the file.
    #[test]
    fn a_text_copy_that_cant_be_written_leaves_no_file_and_the_next_is_kept() {
        let dir = directory("unwritten");
        let mut kept = run_in(&dir, "s", 10);
        fs::create_dir(dir.join("1.txt.making")).unwrap();
        kept.copied(text("one"));
        assert!(kept.unkept, "a copy that couldn't be written wasn't said");
        assert!(!dir.join("1.txt").exists(), "a copy not written has a file");
        fs::remove_dir(dir.join("1.txt.making")).unwrap();
        kept.copied(text("two"));
        assert!(!kept.unkept, "a failure after this one would go unsaid");
        assert_eq!(names(&dir), ["2.txt", files::LIST]);
        assert_eq!(keys(&kept), ["row:copies:2", "row:copies:1"]);
        let mut after = History::new(10, Some(dir.clone()), 100);
        let found = after.take_up(Some("s".to_owned())).unwrap();
        assert_eq!(
            found,
            Found::Listed { kept: 1, of: 2 },
            "a restart didn't leave out just the copy with no file"
        );
        assert_eq!(keys(&after), ["row:copies:2"]);
        fs::remove_dir_all(dir).unwrap();
    }

    /// The copies' directory removed under a run, as the unit that
    /// removes it at the session's end does where it is stopped by
    /// itself: the copies kept go once, and each copy after is kept and
    /// listed again, so a restart takes those up.
    #[test]
    fn a_directory_removed_under_a_run_is_made_again_at_the_next_copy() {
        let dir = directory("removed-under");
        let mut kept = run_in(&dir, "s", 10);
        kept.copied(text("one"));
        fs::remove_dir_all(&dir).unwrap();
        kept.copied(picture(b"two"));
        kept.copied(text("three"));
        assert!(
            !kept.unkept && !kept.unlisted,
            "a copy after its directory went wasn't kept, or its list not written"
        );
        assert_eq!(names(&dir), ["2.png", "3.txt", files::LIST]);
        assert_eq!(
            keys(&kept),
            ["row:copies:3", "row:copies:2", "row:copies:1"],
            "this run lost a row it holds in memory"
        );
        assert_eq!(
            keys(&run_in(&dir, "s", 10)),
            ["row:copies:3", "row:copies:2"],
            "a restart didn't take up the copies kept since the directory went"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// A picture whose file can't be written is said, as a text copy's
    /// is, and isn't listed. A directory under its name refuses the file.
    #[test]
    fn a_picture_that_cant_be_written_is_said_and_not_listed() {
        let dir = directory("unwritten-picture");
        let mut kept = run_in(&dir, "s", 10);
        fs::create_dir(dir.join("1.png")).unwrap();
        assert_eq!(
            kept.copied(picture(b"one")),
            None,
            "a picture not kept was a copy"
        );
        assert!(
            kept.unkept,
            "a picture that couldn't be written wasn't said"
        );
        assert!(keys(&kept).is_empty(), "a picture not kept is listed");
        fs::remove_dir_all(dir).unwrap();
    }

    /// A text copy on file already is left as it is when a start takes
    /// it up: written anew each time, a full disk would say a copy lost
    /// that stands whole. A directory where its making goes would
    /// refuse the write.
    #[test]
    fn a_text_copy_on_file_is_not_written_again() {
        let dir = directory("on-file");
        run_in(&dir, "s", 10).copied(text("one"));
        fs::create_dir(dir.join("1.txt.making")).unwrap();
        let after = run_in(&dir, "s", 10);
        assert_eq!(keys(&after), ["row:copies:1"]);
        assert!(
            !after.unkept,
            "a copy on file was written again as it was taken up"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// A list that can't be written is said, and one written after it
    /// lets the next failure be said anew.
    #[test]
    fn a_list_that_cant_be_written_is_said_again_after_one_that_was() {
        let dir = directory("unlisted");
        let mut kept = run_in(&dir, "s", 10);
        let making = dir.join(format!("{}.making", files::LIST));
        fs::create_dir(&making).unwrap();
        kept.copied(text("one"));
        assert!(kept.unlisted, "a list that couldn't be written wasn't said");
        assert!(!dir.join(files::LIST).exists(), "a list was written");
        fs::remove_dir(&making).unwrap();
        kept.copied(text("two"));
        assert!(!kept.unlisted, "a failure after this one would go unsaid");
        assert_eq!(
            keys(&run_in(&dir, "s", 10)),
            ["row:copies:2", "row:copies:1"]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    /// What a run that took copies up hears first is a copy made again
    /// unless it is the newest kept: an older one heard first comes to
    /// the front as copied now.
    #[test]
    fn an_older_copy_heard_first_after_a_restart_is_made_again() {
        let dir = directory("older-first");
        let mut before = run_in(&dir, "s", 10);
        before.copied(text("older"));
        before.copied(text("newest"));
        before.copies[1].at = 5;
        before.list();
        let mut after = run_in(&dir, "s", 10);
        let again = after.copied(text("older")).unwrap();
        assert!(again.at > 5, "an older copy heard first kept its time");
        assert_eq!(keys(&after), ["row:copies:1", "row:copies:2"]);
        fs::remove_dir_all(dir).unwrap();
    }

    /// A list is taken at its word only for what this program would
    /// have written: text under its number's own name, a picture of a
    /// type it reads under its number and that type's ending, each a
    /// file. Anything else it names is left out and removed.
    #[test]
    fn a_copy_listed_as_no_run_would_have_written_it_is_left_out() {
        let dir = directory("refused");
        let named = |id: u64, file: &str, kind: Option<&str>| files::Listed {
            id,
            at: 1,
            file: file.to_owned(),
            kind: kind.map(str::to_owned),
        };
        let copies = vec![
            named(1, "2.txt", None),
            named(3, "3.tiff", Some("image/tiff")),
            named(4, "4.jpg", Some("image/png")),
            named(5, "5.txt", None),
            named(6, "6.png", Some("image/png")),
            named(7, "7.txt", None),
        ];
        for name in ["2.txt", "3.tiff", "4.jpg", "8.txt", "7.txt"] {
            files::written(&dir.join(name), b"kept").unwrap();
        }
        std::os::unix::fs::symlink(dir.join("8.txt"), dir.join("5.txt")).unwrap();
        files::written(&dir.join("6.png"), b"").unwrap();
        let list = files::List {
            next: 9,
            holds: Some(1),
            copies,
        };
        files::save(&dir, "s", &list).unwrap();
        let after = run_in(&dir, "s", 10);
        assert_eq!(
            keys(&after),
            ["row:copies:7"],
            "a copy was taken up that no run would have written so"
        );
        assert_eq!(after.current, None, "it gives back a copy it left out");
        assert_eq!(names(&dir), ["7.txt", files::LIST]);
        fs::remove_dir_all(dir).unwrap();
    }

    fn copy(at: u128, text: &str) -> Copy {
        Copy {
            at,
            id: 0,
            content: Content::Text(text.to_string()),
        }
    }

    #[test]
    fn text_is_numbered_from_the_count_pictures_take_theirs_from() {
        let dir = directory("numbered");
        let mut kept = History::new(10, Some(dir.clone()), 100);
        let one = kept.copied(text("one")).unwrap();
        let picture = kept.copied(picture(b"a picture")).unwrap();
        let two = kept.copied(text("two")).unwrap();
        assert_eq!((one.id, picture.id, two.id), (1, 2, 3));
        let Content::Picture(made) = &picture.content else {
            unreachable!()
        };
        assert_eq!(made.id, picture.id);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn text_copied_again_keeps_its_number() {
        let mut kept = history(10);
        let first = kept.copied(text("one")).unwrap();
        kept.copied(text("two"));
        let again = kept.copied(text("one")).unwrap();
        assert_eq!(again.id, first.id);
        assert_eq!(kept.copied(text("three")).unwrap().id, 3);
    }

    #[test]
    fn text_chosen_moves_to_the_front_as_what_the_clipboard_holds() {
        let mut kept = history(10);
        let one = kept.copied(text("one")).unwrap();
        kept.copied(text("two"));
        let chosen = kept.choose(one.id).unwrap();
        assert_eq!(chosen.content, one.content);
        assert_eq!(kept.copies[0].content, one.content);
        assert_eq!(kept.current, Some(one.content));
    }

    #[test]
    fn the_shell_asks_for_a_copy_by_its_number_or_its_text() {
        assert_eq!(
            wanted(&json!({ "ask": "copy", "copy": 12, "id": "ask-1" })),
            Some(Wanted::Copy(Which::Kept(12)))
        );
        assert_eq!(
            wanted(&json!({ "ask": "copy", "text": "\u{1f600} \"hi\"\n" })),
            Some(Wanted::Copy(Which::Text("\u{1f600} \"hi\"\n".to_string())))
        );
        assert_eq!(wanted(&json!({ "ask": "clear" })), Some(Wanted::Clear));
    }

    #[test]
    fn the_shell_asks_for_a_paste_with_the_keys_its_window_takes() {
        assert_eq!(
            wanted(&json!({ "ask": "paste", "copy": 3, "into": "terminal" })),
            Some(Wanted::Paste(Which::Kept(3), Some(Keys::Terminal)))
        );
        assert_eq!(
            wanted(&json!({ "ask": "paste", "text": "a b", "into": "plain" })),
            Some(Wanted::Paste(
                Which::Text("a b".to_string()),
                Some(Keys::Plain)
            ))
        );
    }

    #[test]
    fn a_paste_that_names_no_keys_takes_its_windows() {
        assert_eq!(
            wanted(&json!({ "ask": "paste", "copy": 3 })),
            Some(Wanted::Paste(Which::Kept(3), None))
        );
    }

    #[test]
    fn the_keys_go_back_to_the_focused_workspaces_active_window() {
        let workspaces = json!({ "Ok": { "Workspaces": [
            { "id": 1, "is_focused": false, "active_window_id": 3 },
            { "id": 2, "is_focused": true, "active_window_id": 7 }
        ] } });
        assert_eq!(active(&workspaces.to_string()), Some(Focus::Window(7)));
        let empty = json!({ "Ok": { "Workspaces": [
            { "id": 1, "is_focused": false, "active_window_id": 3 },
            { "id": 2, "is_focused": true, "active_window_id": null }
        ] } });
        assert_eq!(active(&empty.to_string()), Some(Focus::Nowhere));
        assert_eq!(active("{\"Ok\":{\"Layers\":[]}}"), None);
        assert_eq!(under(None), Some(Keys::Plain));
    }

    #[test]
    fn a_window_says_its_keys_by_its_program() {
        let windows = json!({ "Ok": { "Windows": [
            { "id": 3, "app_id": "firefox" },
            { "id": 7, "app_id": "foot" },
            { "id": 8, "app_id": "com.mitchellh.ghostty" }
        ] } })
        .to_string();
        assert_eq!(keys_of(&windows, 7), Some(Keys::Terminal));
        assert_eq!(keys_of(&windows, 8), Some(Keys::Terminal));
        assert_eq!(keys_of(&windows, 3), Some(Keys::Plain));
        assert_eq!(keys_of(&windows, 9), None, "a window niri doesn't list");
    }

    #[test]
    fn an_ask_the_shell_never_sends_wants_nothing() {
        for said in [
            json!({ "ask": "copy" }),
            json!({ "ask": "copy", "copy": "x" }),
            json!({ "ask": "copy", "id": 3 }),
            json!({ "ask": "paste", "copy": 3, "into": "loud" }),
            json!({ "ask": "paste", "copy": 3, "into": 1 }),
            json!({ "ask": "press" }),
            json!({}),
        ] {
            assert_eq!(wanted(&said), None, "{said}");
        }
    }

    #[test]
    fn an_ask_is_handed_to_the_wayland_side_and_answered_as_it_answers() {
        let (asked, handed) = mpsc::channel();
        let (mut woken, wake) = io::pipe().unwrap();
        let own = own(asked, wake, search::Index::of(&[]));
        let answering = thread::spawn(move || {
            let Ok(Asked::Wanted(wanted, reply)) = handed.recv() else {
                panic!("nothing was handed over");
            };
            assert_eq!(wanted, Wanted::Copy(Which::Kept(3)));
            reply.send(json!({ "copied": true })).unwrap();
        });
        let answer = own(&json!({ "ask": "copy", "copy": 3 }));
        answering.join().unwrap();
        assert_eq!(answer, Some(json!({ "copied": true })));
        let mut wakes = [0; 1];
        woken.read_exact(&mut wakes).unwrap();
        assert_eq!(&wakes, b"!");
        // One it doesn't know is the interface's to refuse.
        assert_eq!(own(&json!({ "ask": "press" })), None);
    }

    #[test]
    fn an_ask_with_no_wayland_side_is_refused_as_not_answering() {
        let (asked, handed) = mpsc::channel();
        let (_woken, wake) = io::pipe().unwrap();
        drop(handed);
        let answer = own(asked, wake, search::Index::of(&[]))(&json!({ "ask": "clear" })).unwrap();
        assert_eq!(answer["error"]["code"], "not-answering");
    }

    #[test]
    fn a_search_is_answered_at_once_with_no_wayland_side() {
        let (asked, handed) = mpsc::channel();
        let (_woken, wake) = io::pipe().unwrap();
        drop(handed);
        let list = "[\"🎉\", \"party popper\", \"tada\", \"Activities\"]";
        let index = search::Index::of(&emoji::records(list, &rows::words()));
        let answer =
            own(asked, wake, index)(&json!({ "ask": "search", "place": "emoji", "words": "tada" }))
                .unwrap();
        assert_eq!(answer["keys"], json!(["row:emoji:0"]), "{answer}");
    }

    #[test]
    fn a_paste_says_how_long_the_launcher_and_the_keys_took() {
        assert_eq!(
            pasted(Duration::from_micros(114_040), Duration::from_micros(8_060)),
            "Pasted: the launcher let go of the keys 114.0 ms after the ask, and they were \
             pressed 8.1 ms after that."
        );
    }

    #[test]
    fn the_keys_are_let_go_once_the_launchers_layer_takes_none() {
        let layers = |keys: &str| {
            format!(
                "{{\"Ok\":{{\"Layers\":[{{\"namespace\":\"launcher\",\"output\":\"DP-4\",\
                 \"layer\":\"Overlay\",\"keyboard_interactivity\":\"{keys}\"}},\
                 {{\"namespace\":\"notices\",\"keyboard_interactivity\":\"OnDemand\"}}]}}}}"
            )
        };
        assert_eq!(let_go(&layers("None")), Some(true));
        assert_eq!(let_go(&layers("OnDemand")), Some(false));
        assert_eq!(let_go(&layers("Exclusive")), Some(false));
        assert_eq!(let_go("{\"Ok\":{\"Layers\":[]}}"), Some(true));
        assert_eq!(let_go("{\"Err\":\"no\"}"), None);
    }

    #[test]
    fn a_terminal_takes_shift_besides() {
        assert_eq!(Keys::Plain.modifiers(), CONTROL);
        assert_eq!(Keys::Terminal.modifiers(), CONTROL | SHIFT);
    }

    #[test]
    fn a_copy_made_again_moves_to_the_front() {
        let mut kept = history(10);
        kept.add(copy(1, "one"));
        kept.add(copy(2, "two"));
        kept.add(copy(3, "one"));
        assert_eq!(kept.copies, [copy(3, "one"), copy(2, "two")]);
    }

    #[test]
    fn the_oldest_goes_first() {
        let mut kept = history(2);
        for (at, text) in ["one", "two", "three"].into_iter().enumerate() {
            kept.add(copy(at as u128, text));
        }
        assert_eq!(kept.copies, [copy(2, "three"), copy(1, "two")]);
    }

    #[test]
    fn a_blank_copy_is_not_kept() {
        let mut kept = history(10);
        assert!(!kept.add(copy(1, " \n\t")));
        assert!(kept.copies.is_empty());
    }

    /// What the clipboard holds, as it's served.
    fn holding(types: &[&str], text: &str) -> Value {
        json!({ "key": "now:clipboard", "kind": "now", "now": { "types": types, "text": text } })
    }

    #[test]
    fn a_copy_is_said_by_its_types_and_its_text() {
        let said = offered(&types(&["text/plain", "image/png"]), text("a\nb").as_ref());
        assert_eq!(said, holding(&["text/plain", "image/png"], "a\nb"));
    }

    #[test]
    fn a_copy_read_as_no_text_says_none() {
        let said = offered(&types(&["image/png"]), picture(b"a picture").as_ref());
        assert_eq!(said, holding(&["image/png"], ""));
        // Text too large to read, or a program that never handed it over.
        assert_eq!(
            offered(&types(&["text/plain"]), None),
            holding(&["text/plain"], "")
        );
    }

    #[test]
    fn a_secret_is_said_as_nothing() {
        let said = offered(&types(&["text/plain", SECRET]), text("hunter2").as_ref());
        assert_eq!(said, holding(&[], ""));
    }

    #[test]
    fn what_the_clipboard_holds_changes_once_each_time_it_changes() {
        let mut history = history(5);
        let one = offered(&types(&["text/plain"]), text("one").as_ref());
        history.holds(one.clone());
        history.holds(one);
        assert_eq!(history.changes, 1);
        history.holds(offered(&types(&["text/plain"]), text("two").as_ref()));
        assert_eq!(history.changes, 2);
        assert_eq!(history.now, holding(&["text/plain"], "two"));
    }

    #[test]
    fn the_copy_it_gives_back_is_said_as_it_offers_it() {
        let mut history = history(5);
        history.copied(text("one"));
        history.holds_current();
        assert_eq!(history.now, holding(&TEXT, "one"));
    }

    #[test]
    fn forgetting_leaves_the_clipboard_holding_nothing() {
        let mut history = history(5);
        history.copied(text("one"));
        history.holds_current();
        history.forget();
        assert_eq!(history.now, holding(&[], ""));
        assert_eq!(keys(&history), Vec::<String>::new());
    }

    fn served() -> Served {
        Served {
            shared: Shared::new(DOMAIN, Box::new(|_| None)),
            kept: Kept::default(),
            words: words(),
            emoji: Vec::new(),
            changes: None,
        }
    }

    #[test]
    fn the_copies_are_served_newest_first_beside_their_count_and_the_clipboard() {
        let mut served = served();
        let mut history = history(5);
        served.send(&history);
        assert_eq!(
            served.kept.get("summary:copies").unwrap()["summary"]["said"],
            "empty"
        );
        assert_eq!(
            served.kept.get("now:clipboard").unwrap()["now"]["types"],
            json!([])
        );
        history.copied(text("one"));
        history.copied(text("two"));
        history.holds_current();
        served.send(&history);
        let order = |key: &str| served.kept.get(key).unwrap()["row"]["order"].as_i64();
        assert!(
            order("row:copies:2") < order("row:copies:1"),
            "the newest copy is served first"
        );
        assert_eq!(
            served.kept.get("summary:copies").unwrap()["summary"]["said"],
            "2 copies"
        );
        assert_eq!(
            served.kept.get("now:clipboard").unwrap()["now"]["text"],
            "two"
        );
    }

    #[test]
    fn nothing_is_made_again_while_the_history_stands() {
        let mut served = served();
        let mut history = history(5);
        history.copied(text("one"));
        served.send(&history);
        // Made again only as the history changes, which these rows outlast.
        served.kept = Kept::default();
        served.send(&history);
        assert_eq!(served.kept.all().count(), 0);
    }

    #[test]
    fn keeping_none_keeps_nothing_to_give_back() {
        let mut history = history(0);
        assert_eq!(history.copied(text("one")), None);
        assert_eq!(history.copies.len(), 0);
        assert_eq!(history.current, None);
    }

    #[test]
    fn a_texts_row_holds_it_as_it_was_copied() {
        let row = copy(5, "say \"hi\"\n\\").row(&words());
        assert_eq!(row["key"], "row:copies:0");
        assert_eq!(row["held"]["text"], "say \"hi\"\n\\");
        assert_eq!(row["side"][1], json!({ "at": 5, "as": "came" }));
    }

    #[test]
    fn a_pictures_row_holds_where_it_is_and_its_size() {
        let row = Copy {
            at: 5,
            id: 3,
            content: Content::Picture(Picture {
                id: 3,
                kind: "image/png",
                path: PathBuf::from("/run/user/1000/pictures/3.png"),
                bytes: 42,
                hash: 0,
                size: Some((640, 480)),
            }),
        }
        .row(&words());
        assert_eq!(row["key"], "row:copies:3");
        assert_eq!(
            row["held"],
            json!({ "id": 3, "picture": "/run/user/1000/pictures/3.png",
                    "across": 640, "down": 480 })
        );
        assert_eq!(row["side"][1]["said"], "42 B");
    }

    #[test]
    fn a_png_says_its_size() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend(640u32.to_be_bytes());
        png.extend(480u32.to_be_bytes());
        assert_eq!(dimensions("image/png", &png), Some((640, 480)));
        assert_eq!(dimensions("image/png", &png[..20]), None);
    }

    #[test]
    fn a_gif_says_its_size() {
        let gif = [b"GIF89a".as_slice(), &[0x80, 0x02, 0xe0, 0x01]].concat();
        assert_eq!(dimensions("image/gif", &gif), Some((640, 480)));
    }

    #[test]
    fn a_jpeg_says_its_size_past_its_other_segments() {
        let jpeg = [
            [0xff, 0xd8].as_slice(),
            // An application segment of four bytes, then a Huffman table,
            // which shares the start of frame's range.
            &[0xff, 0xe0, 0x00, 0x04, 0x00, 0x00],
            &[0xff, 0xc4, 0x00, 0x03, 0x00],
            &[0xff, 0xc0, 0x00, 0x11, 0x08, 0x01, 0xe0, 0x02, 0x80],
        ]
        .concat();
        assert_eq!(dimensions("image/jpeg", &jpeg), Some((640, 480)));
        assert_eq!(dimensions("image/jpeg", &jpeg[..12]), None);
    }

    fn webp(chunk: &[u8], body: &[u8]) -> Vec<u8> {
        [b"RIFF\0\0\0\0WEBP".as_slice(), chunk, &[0; 4], body].concat()
    }

    #[test]
    fn a_webp_says_its_size_whichever_way_it_was_made() {
        let extended = webp(b"VP8X", &[0, 0, 0, 0, 0x7f, 0x02, 0x00, 0xdf, 0x01, 0x00]);
        assert_eq!(dimensions("image/webp", &extended), Some((640, 480)));
        // The width and height less one, as WebP keeps them.
        let bits: u32 = (640 - 1) | ((480 - 1) << 14);
        let lossless = webp(b"VP8L", &[[0x2f].as_slice(), &bits.to_le_bytes()].concat());
        assert_eq!(dimensions("image/webp", &lossless), Some((640, 480)));
        let lossy = webp(
            b"VP8 ",
            &[0, 0, 0, 0x9d, 0x01, 0x2a, 0x80, 0x02, 0xe0, 0x01],
        );
        assert_eq!(dimensions("image/webp", &lossy), Some((640, 480)));
    }

    #[test]
    fn a_picture_whose_header_says_nothing_has_no_size() {
        assert_eq!(dimensions("image/png", b"not a picture"), None);
        assert_eq!(dimensions("image/tiff", b"II*\0"), None);
    }
}
