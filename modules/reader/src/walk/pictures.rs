//! Pictures: one beside the page put in the world at its own size, and
//! one that can't be read, or is on the web, said in its place.
//!
//! A copy of another machine's words (web.rs) has no file read for it.
//! A path its words name was written for that machine, and read here it
//! is this machine's file its words chose: the room's picture is never
//! there, and anything else could be. Its box says why, since a page of
//! boxes with no word read as a reader that had broken.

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
        if let Some((path, w, h)) = self.local_picture(&src) {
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
            return;
        }
        self.caption = None;
        let said = if self.copy { unshown(&alt) } else { alt };
        self.set_picture(node, &format!("#picture({})", literal(&said)));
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
    /// header gives one. None for a picture on the web, a missing file, one
    /// whose kind Typst can't set, or any file a copy names.
    fn local_picture(&mut self, src: &str) -> Option<(String, Option<f64>, Option<f64>)> {
        // A picture on the web is set once fetched; until then it's a box,
        // and it's asked for, unless the page is a copy of another
        // machine's words, which asks for none.
        if crate::web::is_web(src) {
            let bytes = crate::web::cached(src);
            if bytes.is_none() && !self.copy {
                crate::web::want(src);
            }
            return self.put_picture(bytes?);
        }
        if self.copy {
            return None;
        }
        let src = src.strip_prefix("file://").unwrap_or(src);
        if src.is_empty() || src.contains("://") || src.starts_with("data:") {
            return None;
        }
        let src = src.split(['?', '#']).next().unwrap_or(src);
        let path = std::path::Path::new(src);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.base?.join(path)
        };
        self.put_picture(read_whole(&path)?)
    }

    /// Puts a picture's bytes into the world: its path there, named for its
    /// kind as Typst reads it, and its size in pixels where its header
    /// gives one.
    fn put_picture(&mut self, bytes: Vec<u8>) -> Option<(String, Option<f64>, Option<f64>)> {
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

/// A picture's file, whole: none unless it is a regular file of at most
/// what a picture may weigh. Read by its name alone, whatever a page's
/// words named was read to its end, and a device has none.
pub(super) fn read_whole(path: &std::path::Path) -> Option<Vec<u8>> {
    let most = crate::web::AT_MOST;
    let about = std::fs::metadata(path).ok()?;
    if !about.is_file() || about.len() > most {
        return None;
    }
    // A file may grow between being asked about and read, and some say
    // they hold nothing and then give words, so the read is held to the
    // same limit.
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path).ok()?;
    file.take(most + 1).read_to_end(&mut bytes).ok()?;
    u64::try_from(bytes.len())
        .is_ok_and(|read| read <= most)
        .then_some(bytes)
}

/// What a copy's box says of a picture: what it shows, where the page
/// says so, and that it isn't shown here.
fn unshown(alt: &str) -> String {
    const WHY: &str = "not shown: this page is a copy of another machine's words";
    if alt.trim().is_empty() {
        format!("A picture, {WHY}")
    } else {
        format!("{alt} ({WHY})")
    }
}
