//! The lines of holds this machine outlived, laid aside for a day.
//!
//! A line goes two minutes after its hold ended with nobody asking
//! ([`super::OUTLIVED`]). Were it to go for good, nothing on the
//! machine would say in which folder, tree and fence the session had
//! begun, and a regrow, which goes by that line alone, would be
//! refused for a session whose pi had given up at a question nobody
//! answered, the very loss a regrow is for.
//!
//! So the look that would take such a line lays it aside instead
//! ([`Shared::lay_aside`]): the same line with when its hold ended,
//! under the hold's id as `ID.past` in the folder the lines are kept
//! in, written as a line is. Nothing that reads lines reads it, since
//! each takes `ID.json` alone: no boot begins a session by it and no
//! look keeps, tells or counts it. A regrow that finds no line of
//! the session it names takes the newest one laid aside of it back
//! ([`Shared::lines_for`]): kept as a line of this boot, so no look
//! after a boot begins it either, and regrown by as any line is. A
//! regrow refused after that leaves the line to the next look, which
//! lays it aside again by the end it still says, so being asked
//! lengthens no day. Once the line is kept it is the session's line,
//! whether or not what was laid aside could then be taken away: the
//! log says one that couldn't, and the next look takes it, a line
//! naming its session again. A machine whose boot's id can't be read
//! takes none back, since a line is kept as a boot's: a regrow
//! there is refused before it reads any line.
//!
//! What is laid aside is believed as a line is, only where it and
//! its folder are this node's account's alone to write
//! ([`record_own`]). It is no store that grows: each look takes away
//! one whose hold ended a day ago or more ([`ASIDE_FOR`]), one
//! whose session a line names again, one that doesn't read, and the
//! oldest past [`ASIDE_MOST`] ([`Kept::asides_swept`]). KNOWN: a
//! look reads at most [`super::KEPT_MOST`] of them, as it does
//! lines.

use std::io;

use super::{Kept, Line, Shared, record_own};
use crate::hold;
use crate::store::Store;

/// The kind of file a line laid aside is kept as, after its hold's
/// id.
pub(super) const KIND: &str = "past";

/// How long a line stays laid aside after its hold ended: a day, so
/// a session that went in the night is still regrown by in the
/// morning. What it gives: a regrow asked within the day begins the
/// session where it began, and the folder keeps no line for good.
const ASIDE_FOR: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

/// The most lines kept laid aside, the newest ended: a quarter of
/// the lines a look reads, and more sessions than a machine ends
/// unasked in a day.
const ASIDE_MOST: usize = 256;

impl Kept {
    /// Every line kept as a file of the kind `kind` that reads, as
    /// one laid aside is, and the hold's id of each file named as
    /// one that doesn't: none where the folder isn't there yet, and
    /// at most [`super::KEPT_MOST`] files read.
    ///
    /// # Errors
    ///
    /// As [`Self::lines`].
    pub(super) fn laid_as(&self, kind: &str) -> io::Result<(Vec<Line>, Vec<String>)> {
        let Some(folder) = self.there()? else {
            return Ok((Vec::new(), Vec::new()));
        };
        let (mut lines, mut unread) = (Vec::new(), Vec::new());
        for entry in rustix::fs::Dir::read_from(&folder)? {
            if lines.len() + unread.len() == super::KEPT_MOST {
                break;
            }
            let entry = entry?;
            let name = entry.file_name().to_str().ok();
            let id = name.and_then(|name| name.strip_suffix(kind)?.strip_suffix('.'));
            let Some(id) = id.filter(|id| hold::is_an_id(id)) else {
                continue;
            };
            match Self::line_as(&folder, id, kind) {
                Ok(line) => lines.push(line),
                Err(_) => unread.push(id.to_owned()),
            }
        }
        Ok((lines, unread))
    }

    /// Whether what is laid aside of the hold `id`, and the folder
    /// it lies in, are this node's account's alone to write, as
    /// [`Self::own`] asks of a line.
    pub(super) fn aside_own(&self, id: &str) -> bool {
        record_own(&self.0.join(format!("{id}.{KIND}")))
    }

    /// Takes away each line laid aside here that stays no longer,
    /// as the look at `now` finds them beside `kept`, the lines
    /// read here: as this file opens by saying. The log says each.
    /// Nothing goes at a look that can't list them.
    pub(super) fn asides_swept(&self, kept: &[Line], now: jiff::Timestamp) {
        let Ok((asides, unread)) = self.laid_as(KIND) else {
            return;
        };
        let mut stay = Vec::new();
        let goes = |id: &str, why: &str| {
            if self.take_as(id, KIND).is_ok() {
                said!("the line laid aside of the hold {id} is taken away: {why}");
            }
        };
        for id in &unread {
            goes(id, "it doesn't read as a line of that hold");
        }
        for aside in asides {
            let at = ended(&aside);
            if kept.iter().any(|line| line.session == aside.session) {
                goes(&aside.id, "a line names its session again");
            } else if at.is_none_or(|at| now.duration_since(at) >= ASIDE_FOR) {
                goes(&aside.id, "its hold ended a day ago or more");
            } else {
                stay.push((at, aside.id));
            }
        }
        stay.sort_unstable_by(|one, other| other.cmp(one));
        for (_, id) in stay.iter().skip(ASIDE_MOST) {
            goes(
                id,
                "more are laid aside than are kept, and its hold ended first",
            );
        }
    }
}

/// When the hold of `line` ended, as the line says it.
fn ended(line: &Line) -> Option<jiff::Timestamp> {
    line.ended.as_deref()?.parse().ok()
}

impl<S: Store> Shared<S> {
    /// Lays `line` aside among `lines`, its hold ended at `ended`
    /// with nobody asking and outlived by this machine, and takes it
    /// from the lines, which the log says as it always did. Where it
    /// can't be laid aside the log says so once and the line goes
    /// all the same: a line left standing would be begun by the next
    /// boot, which is what outliving its end rules out.
    pub(super) fn lay_aside(&self, lines: &Kept, line: &Line, ended: jiff::Timestamp) {
        let aside = Line {
            ended: Some(ended.to_string()),
            ..line.clone()
        };
        if let Err(error) = lines.keep_as(&aside, KIND) {
            self.holds_unkept(&format!(
                "the line of the hold {} can't be laid aside, so no regrow finds where {} \
                 began: {error}",
                line.id,
                line.session.escape_debug()
            ));
        }
        self.forget(lines, line, "it ended, and this machine outlived it");
    }

    /// The lines kept among `lines`, a regrow's reading of them:
    /// where none names `named`, by a session's id or the address it
    /// went by, the newest line laid aside that does is taken back
    /// first, kept as a line of this boot so that no look after a
    /// boot begins it, and the log says so. One that isn't this
    /// node's account's alone to write is taken back by nothing,
    /// which the log says once, and none is where this boot's id
    /// can't be read. What was laid aside is taken away once the
    /// line is kept, and where it can't be the line stands all the
    /// same and the log says so.
    ///
    /// # Errors
    ///
    /// As [`Kept::lines`].
    pub(in crate::node) fn lines_for(&self, lines: &Kept, named: &str) -> io::Result<Vec<Line>> {
        let its = |line: &Line| line.session == named || line.address.eq_ignore_ascii_case(named);
        let kept = lines.lines()?;
        let Some(boot) = crate::store::folders::boot_id().filter(|_| !kept.iter().any(its)) else {
            return Ok(kept);
        };
        // One keeps lines at a time, a look, a judgement or this.
        let _keeping = self.kept_sessions.keeping();
        let (asides, _) = lines.laid_as(KIND)?;
        let newest = (asides.into_iter().filter(its)).max_by_key(ended);
        let Some(aside) = newest.filter(|aside| !kept.iter().any(|line| line.id == aside.id))
        else {
            return Ok(kept);
        };
        if !lines.aside_own(&aside.id) {
            let why = format!(
                "the line laid aside of the hold {} isn't this node's account's alone to \
                 write, so no session is regrown by it",
                aside.id
            );
            if self.unreadable.first(&why) {
                said!("{why}");
            }
            return Ok(kept);
        }
        let (id, session) = (aside.id.clone(), aside.session.escape_debug().to_string());
        lines.keep(&Line { boot, ..aside })?;
        let left = (lines.take_as(&id, KIND).err()).map_or_else(String::new, |error| {
            format!("; what was laid aside stays: {error}")
        });
        said!(
            "the line laid aside of the hold {id} of {session} is taken back, for a regrow{left}"
        );
        lines.lines()
    }
}
