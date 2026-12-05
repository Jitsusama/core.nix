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
//!
//! No more, not the same: until 5 December the two had to hold an area
//! alike, so a change that gave an area it touched another VM test, or
//! added an area named by a check, was refused on its own build's
//! answer, which named more than main's would have, and taking main in
//! changed nothing, since main holds the area only once the change
//! merges (#8100's council, F44 and F49).

use super::lock::LOCK;
use super::{Area, CHECK, LOCK_OF, matches, parse};

/// Whether main's list, `mains`, names for a change touching `files`
/// nothing that `heards`, the list a `needs` answered from, doesn't: what
/// each area main's list has a file touch runs, the areas the other has
/// that same file touch run between them, as `needs` runs every touched
/// area's tests. It is asked file by file, since `needs` sets some files
/// aside, a source file changed only in its comments among them, so one
/// file in an area says nothing of whether the answer saw the area
/// touched by another. An area's name is only what `needs` calls it, so
/// it isn't compared. A list that doesn't read agrees with nothing but
/// itself. An area named by a check that moved rather than by a file is
/// touched by what an evaluation says, which the files can't tell, so
/// each such path of main's must be one the other holds, running what
/// main's runs. One named by an input whose lock moved alone is touched
/// by what the lock holds, which the files can't tell either, so a
/// change moving the lock needs the same of those; no other change
/// touches one.
pub fn names_no_more(mains: &str, heards: &str, files: &[String]) -> bool {
    if mains == heards {
        return true;
    }
    let (Ok(mains), Ok(heards)) = (parse(mains), parse(heards)) else {
        return false;
    };
    if !covered(&mains, &heards, CHECK) {
        return false;
    }
    if files.iter().any(|file| file == LOCK) && !covered(&mains, &heards, LOCK_OF) {
        return false;
    }
    files.iter().all(|file| {
        let file = std::slice::from_ref(file);
        let heard = touched(&heards, file);
        touched(&mains, file).iter().all(|area| runs(&heard, area))
    })
}

/// Whether the areas `heard` run between them what `area` does: each of
/// its tests, word for word, and one VM test end to end where it asks
/// for that. A pattern is held by the same pattern only: whether a wider
/// one names all a narrower does turns on the checks there are, which a
/// list can't tell.
fn runs(heard: &[&Area], area: &Area) -> bool {
    area.tests
        .iter()
        .all(|test| heard.iter().any(|known| known.tests.contains(test)))
        && (!area.there || heard.iter().any(|known| known.there))
}

/// Whether each path opening `how` in `mains`, a check that moved or an
/// input whose lock moved alone, is one `heards` holds too, in areas
/// that run what main's area runs.
fn covered(mains: &[Area], heards: &[Area], how: &str) -> bool {
    mains.iter().all(|area| {
        area.paths
            .iter()
            .filter(|path| path.starts_with(how))
            .all(|path| {
                let heard: Vec<&Area> = heards
                    .iter()
                    .filter(|known| known.paths.contains(path))
                    .collect();
                runs(&heard, area)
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
    fn an_answer_from_a_list_naming_more_than_mains_speaks() {
        // #8100's council, F44 and F49: a change that edits the list
        // answers from its own build, whose list is the newer one. Each
        // of these was refused, and told to take main in, which changed
        // nothing.
        let boot = files(&["modules/boot/loader.nix"]);
        let more = HEARD.replace("=> vm-boot-*\nan", "=> vm-boot-* vm-hibernation-*\nan");
        assert!(
            names_no_more(HEARD, &more, &boot),
            "a change giving an area it touches another test was refused on its own answer"
        );
        let renamed = HEARD.replace("boot:", "the boot:");
        assert!(
            names_no_more(HEARD, &renamed, &boot),
            "an area called another name, running the same tests, was refused"
        );
        let kernel = format!("{HEARD}a kernel: check:example-*-kernel => vm-boot-*\n");
        assert!(
            names_no_more(HEARD, &kernel, &boot),
            "a change adding an area named by a check was refused on its own answer"
        );
        let initrd = HEARD.replace("initrd => vm-boot-*", "initrd => vm-boot-* vm-disk-*");
        assert!(
            names_no_more(HEARD, &initrd, &boot),
            "a change giving a check's area another test was refused on its own answer"
        );
        let input = format!("{HEARD}a node's lock: lock:mycelium => vm-desktop-moves-*\n");
        assert!(
            names_no_more(HEARD, &input, &files(&[LOCK])),
            "a lock change adding an input's area was refused on its own answer"
        );
    }

    #[test]
    fn areas_touched_together_run_what_mains_one_area_does() {
        // `needs` runs each touched area's tests, so main's one area
        // split in two on the other side names no more.
        let mains = "boot: modules/boot/* => vm-boot-* vm-hibernation-* there\n";
        let split = "boot: modules/boot/* => vm-boot-*\n\
                     waking: modules/boot/* => vm-hibernation-* there\n";
        let boot = files(&["modules/boot/loader.nix"]);
        assert!(
            names_no_more(mains, split, &boot),
            "two areas that run main's tests between them were taken as naming less"
        );
        let fewer = split.replace(" there", "");
        assert!(
            !names_no_more(mains, &fewer, &boot),
            "an answer that sent no VM test end to end spoke for an area that asks one"
        );
        let narrower = "boot: modules/boot/* => vm-boot-*\n\
                        waking: modules/disk/* => vm-hibernation-* there\n";
        assert!(
            !names_no_more(mains, narrower, &boot),
            "an area the file doesn't touch vouched for a test main names for it"
        );
    }

    #[test]
    fn a_checks_path_is_held_by_the_same_path_only() {
        // A check's area on the other side under another pattern says
        // nothing of main's: which checks either names is an
        // evaluation's to say.
        let mains = "an initrd: check:example-*-initrd => vm-boot-*\n";
        let wider = "an initrd: check:example-* => vm-boot-*\n";
        let sweep = files(&["modules/pi/timers/sweep-room.sh"]);
        assert!(
            !names_no_more(mains, wider, &sweep),
            "a check's area under another pattern was taken as main's"
        );
        let fewer = "an initrd: check:example-*-initrd => vm-hibernation-*\n";
        assert!(
            !names_no_more(mains, fewer, &sweep),
            "a check's area running other tests was taken as running main's"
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
