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

use super::{Area, CHECK, matches, parse};

/// Whether main's list, `mains`, names for a change touching `files`
/// nothing that `heards`, the list a `needs` answered from, doesn't: each
/// area main's list has a file touch is one the other has that same file
/// touch, running the same tests. It is asked file by file, since `needs`
/// sets some files aside, a source file changed only in its comments
/// among them, so one file in an area says nothing of whether the answer
/// saw the area touched by another. A list that doesn't read agrees with
/// nothing but itself. An area named by a check that moved rather than by
/// a file is touched by what an evaluation says, which the files can't
/// tell, so the two must hold the same such areas.
pub fn names_no_more(mains: &str, heards: &str, files: &[String]) -> bool {
    if mains == heards {
        return true;
    }
    let (Ok(mains), Ok(heards)) = (parse(mains), parse(heards)) else {
        return false;
    };
    if by_check(&mains) != by_check(&heards) {
        return false;
    }
    files.iter().all(|file| {
        let file = std::slice::from_ref(file);
        let heard = touched(&heards, file);
        touched(&mains, file).iter().all(|area| {
            heard.iter().any(|known| {
                known.name == area.name && known.tests == area.tests && known.there == area.there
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

/// The areas among `areas` a check that moved touches, not a file.
fn by_check(areas: &[Area]) -> Vec<&Area> {
    areas
        .iter()
        .filter(|area| area.paths.iter().any(|path| path.starts_with(CHECK)))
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
    fn a_list_that_doesnt_read_agrees_only_with_itself() {
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(names_no_more("not a list", "not a list", &sweep));
        assert!(!names_no_more("not a list", HEARD, &sweep));
        assert!(!names_no_more(HEARD, "not a list", &sweep));
    }
}
