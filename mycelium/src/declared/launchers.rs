//! The words a fence's runs go through, as a machine's file declares
//! them for each kind of run: read once, held to all a launcher's
//! words are, and never one kind's in another's place where those
//! declared for it are unfit; the one word a launcher is told a
//! run's cores by, where its machine declares what opens it
//! ([`Opens`]); the word that asks a launcher to spare a
//! shared tree ([`sparing`]); and a launcher with the program the
//! same reading declares for a session's tree
//! ([`launcher_and_tree`]).

use std::num::NonZeroU32;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{
    Doors, Kind, SHARED_TREE, STORE, TreeProgram, Trees, Unrunnable, kept_sealed, takes_fault_kept,
    unrunnable,
};
use crate::run::stranger::ITS_WORDS;

/// What opens the one word a launcher takes for a run's cores, as
/// `--cores=`: two hyphens, then lowercase letters and hyphens, and
/// it may end in `=`. It is an option's name and nothing a command
/// could be, so the word made of it and a number is never read as
/// what to run; anything else is no such word, which spoils the
/// fence that says it, as its other words do misshapen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Opens(String);

impl TryFrom<String> for Opens {
    type Error = &'static str;

    fn try_from(said: String) -> Result<Self, Self::Error> {
        let name = said.strip_prefix("--").unwrap_or_default();
        let name = name.strip_suffix('=').unwrap_or(name);
        let lettered = |letter: char| letter.is_ascii_lowercase() || letter == '-';
        if name.starts_with(|first: char| first.is_ascii_lowercase()) && name.chars().all(lettered)
        {
            Ok(Self(said))
        } else {
            Err(
                "what opens a launcher's word for cores is two hyphens, then lowercase letters \
                 and hyphens, and may end in `=`",
            )
        }
    }
}

impl From<Opens> for String {
    fn from(opens: Opens) -> Self {
        opens.0
    }
}

/// `launcher`, words [`super::launcher`] gave, asking the fence to spare
/// the work tree its run stands in: `--shared-tree` before the `--` that
/// ends them. The node asks it only of a run it found, itself, in a tree
/// of a hypha shared with the machine that asks. The `--` that ends them
/// is the fence's where the fence's program comes last, as every launcher
/// core declares; where another follows it, that one is told the option,
/// and either refuses it, running nothing, or spares nothing. Words with
/// no `--` are left as they are, sparing nothing, though
/// [`super::launcher`] gives none such. A word for a run's cores, which
/// follows that `--` ([`launcher_beside`]), keeps its place.
#[must_use]
pub fn sparing(mut launcher: Vec<String>) -> Vec<String> {
    if let Some(end) = launcher.iter().rposition(|word| word == "--") {
        launcher.insert(end, SHARED_TREE.to_owned());
    }
    launcher
}

/// The words a command a machine beside asked is put after to run in the
/// `kind` fence here: its `runs_beside` where `file` declares any,
/// read and held as [`super::launcher`] holds `runs`, and never `runs` in
/// their place where they are unfit, since they tell the launcher what
/// it is to refuse; `runs` where it declares none, as a machine from
/// before a launcher took the word does. Where the run said the
/// `cores` it needs and the fence says `runs_beside_cores` beside its
/// `runs_beside`, one word more follows them, what that opens and
/// their number, as `--cores=4`: after the `--` that ends them, so
/// the launcher reads it first of what it is handed. A run that
/// said none is told as no word, never as a number it didn't say,
/// and a fence that says no `runs_beside` has the other left unread,
/// since the launcher every run goes through was never said to take
/// it.
///
/// # Errors
///
/// As [`super::launcher`], of the words it reads, naming `runs_beside` where
/// those were the ones.
pub fn launcher_beside(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    cores: Option<NonZeroU32>,
) -> Result<Vec<String>, String> {
    let mut beside = false;
    let mut told = None;
    let words = launcher_of(file, kind, declarers, |doors| {
        beside = doors.runs_beside.is_some();
        let opens = doors.runs_beside_cores.filter(|_| beside);
        told = opens
            .zip(cores)
            .map(|(Opens(opens), cores)| format!("{opens}{cores}"));
        doors.runs_beside.unwrap_or(doors.runs)
    });
    let words = words.map(|mut words| {
        words.extend(told);
        words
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

/// The words a stranger's run is put after to run in the strict
/// fence here ([`crate::run::stranger`]): its `runs_stranger` where
/// `file` declares any, read and held as [`super::launcher`] holds
/// `runs`, and none where it declares none, since a machine that
/// says no words for a stranger's code runs none of it: never `runs`
/// in their place, which run a command with the person's own grants.
///
/// # Errors
///
/// As [`super::launcher`], of a file that can't be read as of the
/// words it reads, ending on which words those were
/// ([`ITS_WORDS`]) where they were these.
pub fn launcher_stranger(file: &Path, declarers: &[u32]) -> Result<Option<Vec<String>>, String> {
    // Whether the fence was read, and whether it says these words.
    let mut said = None;
    let words = launcher_of(file, Kind::Strict, declarers, |doors| {
        said = Some(doors.runs_stranger.is_some());
        doors.runs_stranger.unwrap_or_default()
    });
    match (words, said) {
        (Ok(words), _) => Ok(Some(words)),
        (Err(why), Some(true)) => Err(format!("{why}{ITS_WORDS}")),
        (Err(_), Some(false)) => Ok(None),
        // No strict fence is declared, which declares no such words.
        (Err(why), None) if why == declares_none(Kind::Strict) => Ok(None),
        // Nothing could be read, so what it declares isn't known.
        (Err(why), None) => Err(why),
    }
}

/// The launcher [`super::launcher`] gives for the `kind` fence, and
/// beside it the program `file` declares under `key` of its `trees`,
/// both of the one reading of the file: a launcher takes the words
/// that cut a session's tree only where they name the program it
/// declares itself, so the two are said as the pair one laying of
/// the machine declared. The program is the path as the file says it.
///
/// # Errors
///
/// As [`super::launcher`], where no launcher is read. Beside a
/// launcher that is, the program's own: that the file's `trees` name
/// none under `key` by a whole path.
pub fn launcher_and_tree(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    key: TreeProgram,
) -> Result<(Vec<String>, Result<String, String>), String> {
    let runs = |doors: Doors| doors.runs;
    launcher_with(file, kind, declarers, runs, |trees| {
        let program = trees.and_then(|trees| trees.program(key)?.to_str());
        let none = || format!("its `trees.{key}` names no program by a whole path");
        program.map(str::to_owned).ok_or_else(none)
    })
}

/// What refuses a run where the `kind` fence declares no words.
fn declares_none(kind: Kind) -> String {
    format!("this machine declares no way to run a command as its {kind} sessions run")
}

/// The words `of` picks of what the `kind` fence declares in `file`,
/// held as [`super::launcher`] says.
pub(super) fn launcher_of(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    of: impl FnOnce(Doors) -> Vec<String>,
) -> Result<Vec<String>, String> {
    launcher_with(file, kind, declarers, of, |_| ()).map(|(runs, ())| runs)
}

/// As [`launcher_of`], and with the words what `beside` makes of the
/// trees the same reading declares, or of none where it declares
/// none: made whether or not the words are fit, and answered only
/// where they are.
fn launcher_with<Beside>(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    of: impl FnOnce(Doors) -> Vec<String>,
    beside: impl FnOnce(Option<&Trees>) -> Beside,
) -> Result<(Vec<String>, Beside), String> {
    // The words and where their program leads, of the one reading.
    let taken = kept_sealed(file, declarers, |raw| {
        let declared = takes_fault_kept(|fault| raw.declared(file, fault));
        let trees = declared.as_ref().and_then(|said| said.trees.as_ref());
        let beside = beside(trees);
        let runs = declared
            .and_then(|declared| declared.fence)
            .and_then(|mut fences| fences.remove(&kind))
            .map(of)
            .unwrap_or_default();
        let led = runs.first().map(|program| raw.led(program));
        (runs, led, beside)
    });
    let (runs, led, beside) = taken.map_err(|why| {
        format!(
            "what {} declares can't say how a {kind} command runs: {why}",
            file.display()
        )
    })?;
    let (Some(program), Some(led)) = (runs.first(), led) else {
        return Err(declares_none(kind));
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
        Some(Unrunnable::Nothing) => Err(declares_none(kind)),
        None => Ok((runs, beside)),
    }
}
