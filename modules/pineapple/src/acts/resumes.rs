//! The presses that resume: a stop's own row, and an approval of what
//! someone else's resume reaches. Each says in the journal what its
//! answer has no room for, and names in a failure what it had ended.

use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::{BY, Refused, journalled, may_stand, unread_stop};
use crate::pause::{self, typed::first_unread};
use crate::resume;

/// Resumes what a resume asked for reaches: each reach its row names, and
/// every stop where that's everything. Each reach reads the stops anew,
/// and what those reads left unread is said once for them all, of the
/// first that left something ([`ended`]). A reach that fails ends the
/// approval there, and what the reaches before it ended is named
/// after why ([`before`]).
pub(super) fn approve(stops: &Path, row: &Value, now: u64) -> io::Result<Vec<String>> {
    let mut resumed = Vec::new();
    let mut told = false;
    for reach in row["reaches"].as_array().into_iter().flatten() {
        let scope = match reach.as_str().unwrap_or_default() {
            "everything" => "all",
            reach => reach,
        };
        let one = resume::resume(stops, scope, now, BY).map_err(|why| before(why, &resumed))?;
        resumed.extend(ended(stops, one, &mut told));
    }
    Ok(resumed)
}

/// Why one reach of an approval failed, `error`, with the stops the
/// reaches before it `ended` named after it, where they ended any:
/// those stay ended, the press is answered only why it failed and is
/// kept as no act, so its row stays offered, and nothing else would
/// name them. What the failing reach itself ended is in `error`
/// already (src/resume.rs). Each id is said as a journal line says
/// names ([`pause::named`]).
fn before(error: io::Error, ended: &[String]) -> io::Error {
    if ended.is_empty() {
        return error;
    }
    let ended = pause::named(ended);
    io::Error::new(
        error.kind(),
        format!("{error}; the reaches before it ended, and left so: {ended}"),
    )
}

/// Resumes the stop `id` of the row `key`, and answers what it ended.
/// Its row was made of a record that read; where this resume's
/// listing of the stops ends none and leaves that record unread the
/// stop may stand, so the press is refused as a widen's is
/// ([`super::widen`]): it isn't answered as done, which would be kept
/// as acted on. The resume is kept all the same (src/resume.rs), as
/// Joel asked it: a stop of that id said before it and heard late is
/// kept as resumed, and where it couldn't be kept the journal says
/// so, after its warning. A record that listed and can't be read once
/// the folder is held fails the press with why, as any step does.
pub(super) fn resume_row(stops: &Path, key: &str, id: &str, now: u64) -> Result<Value, Refused> {
    let failed = |error: io::Error| Refused::new("failed", error.to_string());
    let resumed = resume::resume(stops, id, now, BY).map_err(failed)?;
    let unread = resumed.ended.is_empty().then_some(&resumed.unread);
    let refused = unread.and_then(|unread| unread_stop(stops, unread, "resumes", key, id));
    let ended = ended(stops, resumed, &mut refused.is_some());
    refused.map_or_else(|| Ok(json!({"resumed": ended})), Err)
}

/// The stops a press resumed, its journal saying when the resume couldn't
/// be kept for a stop heard late, and what of `stops` its read left
/// unread first, by its path with why: a stop there that couldn't be
/// read is resumed by no press, and may stand whatever the press
/// answers. That is said where `told` isn't yet so, which it then is,
/// so a press that reads the stops for each of its reaches says it
/// once.
pub(super) fn ended(stops: &Path, resumed: resume::Resumed, told: &mut bool) -> Vec<String> {
    if let Some(why) = &resumed.unkept {
        journalled(&format!("<3>{why}"));
    }
    if let Some(what) = first_unread(stops, &resumed.unread).filter(|_| !*told) {
        journalled(&may_stand(&what, "resumes"));
        *told = true;
    }
    resumed.ended
}
