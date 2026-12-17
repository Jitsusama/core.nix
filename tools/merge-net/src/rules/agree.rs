//! Whether the list a `needs` answered from still speaks for a change
//! once main's list has moved.
//!
//! The list is built into the program, so what a `needs` knew is what
//! its build held, not what its head's base holds. Until 4 December
//! `ready` judged it by the base: a head whose base lacked main's newest
//! change to the list was refused until it took main in and was gated
//! again. At 22:12Z that day #8095 added an area for the desktop's shell,
//! and the five heads then open, a lock bump and a sweep script's fix
//! among them, each had to take main in and run its gate again, though
//! the new area named none of their files. The same rule let through
//! what it was written against: a machine whose merge-net was built
//! before the list changed answered `no` for a head that held the new
//! list, and `ready` took the base's word for it.
//!
//! So each `needs` keeps which list it answered from, named as git names
//! the file's text, and `ready` asks whether main's list names anything
//! for the change's files that the list answered from doesn't.

use super::lock::LOCK;
use super::{Area, CHECK, LOCK_OF, matches, parse};

/// Whether main's list, `mains`, names for a change touching `files`
/// nothing that `heards`, the list a `needs` answered from, doesn't: each
/// area main's list has a file touch is one the other has that same file
/// touch, running the same tests the same way, whole or by the subtests
/// that reach the change. It is asked file by file, since `needs`
/// sets some files aside, a source file changed only in its comments
/// among them, so one file in an area says nothing of whether the answer
/// saw the area touched by another. A list that doesn't read agrees with
/// nothing but itself. An area named by a check that moved rather than by
/// a file is touched by what an evaluation says, which the files can't
/// tell, so the two must hold the same such areas. One named by an input
/// whose lock moved alone is touched by what the lock holds, which the
/// files can't tell either, so a change moving the lock needs the two to
/// hold the same of those; no other change touches one.
pub fn names_no_more(mains: &str, heards: &str, files: &[String]) -> bool {
    if mains == heards {
        return true;
    }
    let (Ok(mains), Ok(heards)) = (parse(mains), parse(heards)) else {
        return false;
    };
    if named_by(&mains, CHECK) != named_by(&heards, CHECK) {
        return false;
    }
    if files.iter().any(|file| file == LOCK)
        && named_by(&mains, LOCK_OF) != named_by(&heards, LOCK_OF)
    {
        return false;
    }
    files.iter().all(|file| {
        let file = std::slice::from_ref(file);
        let heard = touched(&heards, file);
        touched(&mains, file).iter().all(|area| {
            heard.iter().any(|known| {
                let same = (known.there, known.subtests) == (area.there, area.subtests);
                known.name == area.name && known.tests == area.tests && same
            })
        })
    })
}

/// The areas among `areas` that one of `files` touches.
fn touched<'a>(areas: &'a [Area], files: &[String]) -> Vec<&'a Area> {
    areas
        .iter()
        .filter(|area| {
            area.paths
                .iter()
                .any(|path| files.iter().any(|file| matches(path, file)))
        })
        .collect()
}

/// The areas among `areas` with a path opening `how`: those a check that
/// moved touches, or an input whose lock moved alone, not a file.
fn named_by<'a>(areas: &'a [Area], how: &str) -> Vec<&'a Area> {
    areas
        .iter()
        .filter(|area| area.paths.iter().any(|path| path.starts_with(how)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEARD: &str = "boot: modules/boot/* => vm-boot-*\n\
                         an initrd: check:example-*-initrd => vm-boot-*\n";

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn a_list_grown_by_an_area_the_change_doesnt_touch_still_speaks_for_it() {
        // #8095 added the desktop's pace area; #8098, open then, touched
        // a sweep script, and was made to take main in and gate again.
        let mains = format!("{HEARD}desktop pace: modules/quickshell/* => vm-desktop-keeps-pace\n");
        assert!(
            names_no_more(&mains, HEARD, &files(&["modules/pi/timers/sweep-room.sh"])),
            "a change the new area doesn't name was held to main's list"
        );
        assert!(
            names_no_more(&mains, HEARD, &files(&["modules/boot/loader.nix"])),
            "a change touching only an area both lists hold alike was held to main's list"
        );
    }

    #[test]
    fn a_list_that_names_the_change_anew_doesnt() {
        let mains = format!("{HEARD}desktop pace: modules/quickshell/* => vm-desktop-keeps-pace\n");
        let launcher = files(&["modules/quickshell/Launcher.qml"]);
        assert!(
            !names_no_more(&mains, HEARD, &launcher),
            "an answer from a list without the shell's area spoke for a shell change"
        );
        // An area the change already touched, given another test to run.
        let more = HEARD.replace("=> vm-boot-*\nan", "=> vm-boot-* vm-hibernation-*\nan");
        assert!(
            !names_no_more(&more, HEARD, &files(&["modules/boot/loader.nix"])),
            "an area's new test wasn't asked of a change that touches it"
        );
        // An area widened to a path of the change.
        let wider = HEARD.replace("modules/boot/*", "modules/boot/* modules/disk/*");
        assert!(
            !names_no_more(&wider, HEARD, &files(&["modules/disk/layout.nix"])),
            "an area widened onto the change's file wasn't asked of it"
        );
    }

    #[test]
    fn an_area_widened_onto_one_file_isnt_vouched_for_by_another() {
        // `needs` sets some files aside, a source file whose change is
        // only comments among them, so a file in the area's old paths
        // says nothing of whether the answer saw the area touched.
        let wider = HEARD.replace("modules/boot/*", "modules/boot/* modules/disk/*");
        let both = files(&["modules/boot/loader.nix", "modules/disk/layout.nix"]);
        assert!(
            !names_no_more(&wider, HEARD, &both),
            "a file in the area's old paths vouched for one the area was widened onto"
        );
    }

    #[test]
    fn a_modules_source_owed_another_way_is_asked_again() {
        // An answer that owed a source's tests by their subtests doesn't
        // speak for a list that runs them whole. Nor the other way, as an
        // area given other tests doesn't: the line `ready` holds a pass
        // against keeps each test under the way it was owed, and what
        // main's list would keep is then another line.
        let line = "agents' rows: modules/agents/src/* => vm-finds-sessions vm-looks";
        let by_subtests = format!("{HEARD}{line} subtests\n");
        let whole = format!("{HEARD}{line}\n");
        let source = files(&["modules/agents/src/networks_place.rs"]);
        assert!(
            !names_no_more(&whole, &by_subtests, &source),
            "an answer that owed the tests by their subtests spoke for a list running them whole"
        );
        assert!(
            !names_no_more(&by_subtests, &whole, &source),
            "an answer that ran the tests whole spoke for a list owing them by their subtests"
        );
        let grown = format!("{by_subtests}a pager: modules/pager/* => vm-pages\n");
        assert!(
            names_no_more(&grown, &by_subtests, &source),
            "an answer that owed the tests as main's list does was asked again"
        );
    }

    #[test]
    fn areas_named_by_a_check_must_be_the_same_in_both() {
        // Which checks moved is an evaluation's to say, so the files
        // can't show whether such an area's change reaches this one.
        let mains = HEARD.replace("vm-boot-*\n", "vm-boot-* vm-hibernation-*\n");
        assert_ne!(mains, HEARD);
        let wider = format!("{HEARD}a kernel: check:example-*-kernel => vm-boot-*\n");
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(
            !names_no_more(&wider, HEARD, &sweep),
            "a new area named by a check was taken as not reaching the change"
        );
        assert!(
            !names_no_more(&mains, HEARD, &sweep),
            "a changed area named by a check was taken as not reaching the change"
        );
    }

    #[test]
    fn areas_named_by_an_input_must_be_the_same_for_a_change_moving_the_lock() {
        // On 4 December a mycelium lock merged on an answer that named no
        // VM test, and redrew the window a person types in. An answer
        // from a list without the input's area can't have named its test.
        let mains = format!("{HEARD}a node's lock: lock:mycelium => vm-desktop-moves-*\n");
        assert!(
            !names_no_more(&mains, HEARD, &files(&[LOCK])),
            "an answer from before an input's area spoke for a change moving the lock"
        );
        let other = mains.replace("vm-desktop-moves-*", "vm-desktop-*");
        assert!(
            !names_no_more(&other, &mains, &files(&[LOCK])),
            "an input's area given other tests wasn't asked of a change moving the lock"
        );
        assert!(
            names_no_more(&mains, HEARD, &files(&["modules/pi/timers/sweep-room.sh"])),
            "a change leaving the lock was held to an area only a lock touches"
        );
    }

    #[test]
    fn a_list_that_doesnt_read_agrees_only_with_itself() {
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert_eq!(
            [
                names_no_more("not a list", "not a list", &sweep),
                names_no_more("not a list", HEARD, &sweep),
                names_no_more(HEARD, "not a list", &sweep),
            ],
            [true, false, false],
            "with itself, as main's against a list that reads, as the one that answered"
        );
    }
}
