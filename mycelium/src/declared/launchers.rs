//! The words a fence's runs go through, as a machine's file declares
//! them for each kind of run: read once, held to all a launcher's
//! words are, and never one kind's in another's place where those
//! declared for it are unfit.

use std::path::Path;

use super::{Doors, Kind, STORE, Unrunnable, kept_sealed, takes_fault_kept, unrunnable};

/// The words a command a room beside asked is put after to run in the
/// `kind` fence here: its `runs_beside` where `file` declares any,
/// read and held as [`super::launcher`] holds `runs`, and never `runs` in
/// their place where they are unfit, since they tell the launcher what
/// it is to refuse; `runs` where it declares none, as a machine from
/// before a launcher took the word does.
///
/// # Errors
///
/// As [`super::launcher`], of the words it reads, naming `runs_beside` where
/// those were the ones.
pub fn launcher_beside(file: &Path, kind: Kind, declarers: &[u32]) -> Result<Vec<String>, String> {
    let mut beside = false;
    let words = launcher_of(file, kind, declarers, |doors| {
        beside = doors.runs_beside.is_some();
        doors.runs_beside.unwrap_or(doors.runs)
    });
    words.map_err(|why| {
        if beside {
            format!(
                "{why} (these are its `runs_beside`, the words a room beside's run goes through)"
            )
        } else {
            why
        }
    })
}

/// The words `of` picks of what the `kind` fence declares in `file`,
/// held as [`super::launcher`] says.
pub(super) fn launcher_of(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    of: impl FnOnce(Doors) -> Vec<String>,
) -> Result<Vec<String>, String> {
    // The words and where their program leads, of the one reading.
    let taken = kept_sealed(file, declarers, |raw| {
        let runs = takes_fault_kept(|fault| raw.declared(file, fault))
            .and_then(|declared| declared.fence)
            .and_then(|mut fences| fences.remove(&kind))
            .map(of)
            .unwrap_or_default();
        let led = runs.first().map(|program| raw.led(program));
        (runs, led)
    });
    let (runs, led) = taken.map_err(|why| {
        format!(
            "what {} declares can't say how a {kind} command runs: {why}",
            file.display()
        )
    })?;
    let declares_none =
        || format!("this machine declares no way to run a command as its {kind} sessions run");
    let (Some(program), Some(led)) = (runs.first(), led) else {
        return Err(declares_none());
    };
    let found = led
        .map_err(|error| format!("its {kind} sessions' launcher {program} isn't there: {error}"))?;
    if !found.starts_with(STORE) {
        return Err(format!(
            "its {kind} sessions' launcher {program} isn't in the Nix store, so it isn't \
             trusted to fence"
        ));
    }
    match unrunnable(&runs) {
        Some(Unrunnable::SparesATree(spare)) => Err(format!(
            "its {kind} sessions' launcher in {} says {spare}, which spares a tree shared \
             to the asker; only the node asks that, of a run it found in such a tree: take \
             it out of the declaration",
            file.display()
        )),
        Some(Unrunnable::Unended) => Err(format!(
            "its {kind} sessions' launcher in {} doesn't end with --, so what an ask says \
             after it could be read as the launcher's own options",
            file.display()
        )),
        // Words that run nothing never pass, though the guard above
        // already refuses them, since an empty launcher runs a command
        // unfenced.
        Some(Unrunnable::Nothing) => Err(declares_none()),
        None => Ok(runs),
    }
}
