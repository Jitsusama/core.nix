//! Pictures: one beside the page put in the world at its own size, and
//! one that can't be read, or is on the web, said in its place.
//!
//! A copy of another machine's words (web.rs) has no file read for it.
//! A path its words name was written for that machine, and read here it
//! is this machine's file its words chose: the room's picture is never
//! there, and anything else could be. Its box says why, since a page of
//! boxes with no word read as a reader that had broken; so does the box
//! of a picture that waits to be asked for, and of a file too heavy or
//! of no kind to read. Each file left unread is said in the journal too.

use std::fmt::Write;
use std::io::Read;

use markup5ever_rcdom::Handle;

use super::{Walker, attr, caption_of, literal, picture_kind, tag};
use crate::numbers::f64_of;

impl Walker<'_> {
    /// A picture: a file beside the page is put in the world and set at its
    /// own size, as GitHub shows it, no wider than the measure. One that
    /// can't be read, or is on the web, says what it shows in its place.
    pub(super) fn picture(&mut self, node: &Handle) {
        let alt = attr(node, "alt").unwrap_or_default();
        let src = attr(node, "src").unwrap_or_default();
        let given_w =
            attr(node, "width").and_then(|w| w.trim_end_matches("px").parse::<f64>().ok());
        let given_h =
            attr(node, "height").and_then(|h| h.trim_end_matches("px").parse::<f64>().ok());
        let (path, w, h) = match self.local_picture(&src) {
            Ok(put) => put,
            Err(why) => {
                self.caption = None;
                let said = why.map_or_else(|| alt.clone(), |why| unshown(&alt, why));
                self.set_picture(node, &format!("#picture({})", literal(&said)));
                return;
            }
        };
        // CSS pixels are 0.75 pt; a width the page gives wins, and a
        // height alone scales the width with it.
        let width = match (given_w, given_h, w, h) {
            (Some(gw), _, _, _) => Some(gw),
            (None, Some(gh), Some(w), Some(h)) if h > 0.0 => Some(gh * w / h),
            (None, _, w, _) => w,
        };
        let width = width.map_or("none".to_string(), |w| format!("{:.1}pt", w * 0.75));
        self.caption = Some(alt.clone());
        self.set_picture(
            node,
            &format!("#pic({}, {}, {})", literal(&path), literal(&alt), width),
        );
    }

    /// A picture in a paragraph stays in its line; one standing among the
    /// blocks, as an HTML picture does, is a paragraph of its own, so it
    /// keeps the page's edge and the space between paragraphs.
    fn set_picture(&mut self, node: &Handle, picture: &str) {
        let parent = node.parent.take();
        let among_blocks = parent
            .as_ref()
            .and_then(std::rc::Weak::upgrade)
            .and_then(|parent| tag(&parent))
            .is_none_or(|name| {
                ["body", "div", "section", "details", "blockquote"].contains(&name.as_str())
            });
        node.parent.set(parent);
        if among_blocks {
            let caption = self.caption.take().unwrap_or_default();
            let _ = write!(self.out, "\n#alone[{picture}]{}\n", caption_of(&caption));
        } else {
            self.out.push_str(picture);
        }
    }

    /// Reads a picture beside the page into the world: its path there, named
    /// for its kind as Typst reads it, and its size in pixels where its
    /// header gives one. None for a picture on the web not fetched yet, a
    /// missing file, one whose kind Typst can't set, or any file a copy
    /// names, with why its box should say, where there's a why to read.
    fn local_picture(&mut self, src: &str) -> Result<Put, Option<&'static str>> {
        // A picture on the web is set once fetched; until then it's a box,
        // and it's asked for where the page may ask (web.rs's Page).
        if crate::web::is_web(src) {
            let Some(bytes) = crate::web::cached(src) else {
                self.page.want(src);
                return Err(self.page.unasked());
            };
            return self.put_picture(bytes).ok_or(None);
        }
        if self.page.copy {
            return Err(Some(crate::web::COPY));
        }
        let src = src.strip_prefix("file://").unwrap_or(src);
        if src.is_empty() || src.contains("://") || src.starts_with("data:") {
            return Err(None);
        }
        let src = src.split(['?', '#']).next().unwrap_or(src);
        let path = std::path::Path::new(src);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.base.ok_or(None)?.join(path)
        };
        let bytes = read_whole(&path).map_err(|unread| {
            eprintln!("reader: can't show {}: {unread}", path.display());
            unread.boxed()
        })?;
        self.put_picture(bytes).ok_or(None)
    }

    /// Puts a picture's bytes into the world: its path there, named for its
    /// kind as Typst reads it, and its size in pixels where its header
    /// gives one.
    fn put_picture(&mut self, bytes: Vec<u8>) -> Option<Put> {
        let ext = picture_kind(&bytes)?;
        let (w, h) = if ext == "svg" || ext == "pdf" {
            (None, None)
        } else {
            let size = imagesize::blob_size(&bytes).ok()?;
            (Some(f64_of(size.width)), Some(f64_of(size.height)))
        };
        let name = format!("/pictures/{}.{ext}", self.pictures);
        self.pictures += 1;
        self.world.put_file(&name, bytes);
        Some((name, w, h))
    }
}

/// A picture put in the world: its path there, and its width and height
/// in pixels where its header gives them.
type Put = (String, Option<f64>, Option<f64>);

/// Why a picture's file wasn't read.
#[derive(Debug)]
pub(super) enum Unread {
    /// It couldn't be asked about, opened or read.
    Failed(std::io::Error),
    /// What its name leads to is no regular file: a folder, a device, a
    /// pipe.
    NoFile,
    /// It weighs more than a picture may.
    Heavy,
}

impl Unread {
    /// What the picture's box says of it, where the page's reader can
    /// mend it: a file that isn't there says only what it shows, as ever.
    fn boxed(&self) -> Option<&'static str> {
        match self {
            Self::Failed(_) => None,
            Self::NoFile => Some("not shown: what it names is no file"),
            Self::Heavy => Some("not shown: its file weighs more than 20 MiB"),
        }
    }
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Failed(error) => write!(f, "{error}"),
            Self::NoFile => f.write_str("it is no regular file"),
            Self::Heavy => f.write_str("it weighs more than a picture may, 20 MiB"),
        }
    }
}

/// A picture's file, whole: only a regular file of at most what a picture
/// may weigh. Read by its name alone, whatever a page's words named was
/// read to its end, and a device has none. It is asked about by name
/// first, since opening a pipe waits for its writer, and again once open,
/// so what is read is what was judged.
pub(super) fn read_whole(path: &std::path::Path) -> Result<Vec<u8>, Unread> {
    let most = crate::web::AT_MOST;
    let judged = |about: std::fs::Metadata| match (about.is_file(), about.len() > most) {
        (false, _) => Err(Unread::NoFile),
        (true, true) => Err(Unread::Heavy),
        (true, false) => Ok(()),
    };
    judged(std::fs::metadata(path).map_err(Unread::Failed)?)?;
    let file = std::fs::File::open(path).map_err(Unread::Failed)?;
    judged(file.metadata().map_err(Unread::Failed)?)?;
    held_to(file, most)
}

/// What `file` gives, to its end, where that is at most `most` bytes. A
/// file may grow between being asked about and read, and some say they
/// hold nothing and then give words, so the read is held to the limit
/// its weight was.
pub(super) fn held_to(file: impl Read, most: u64) -> Result<Vec<u8>, Unread> {
    let mut bytes = Vec::new();
    file.take(most.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(Unread::Failed)?;
    if u64::try_from(bytes.len()).is_ok_and(|read| read <= most) {
        Ok(bytes)
    } else {
        Err(Unread::Heavy)
    }
}

/// What the box of a picture not shown says: what it shows, where the
/// page says so, and why it isn't shown here.
fn unshown(alt: &str, why: &str) -> String {
    if alt.trim().is_empty() {
        format!("A picture, {why}")
    } else {
        format!("{alt} ({why})")
    }
}
