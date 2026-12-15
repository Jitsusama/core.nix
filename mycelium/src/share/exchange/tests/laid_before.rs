//! Files an older build laid as their owner's alone to write: each
//! is given to its folder's group where it stands as a link first
//! says its quest, in a folder its group works in, and in no other.
//!
//! A build's sandbox refuses the bit that passes a folder's group
//! on, so a case that needs such a folder says there that it judged
//! nothing.

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;

use super::passed_by::FIRST;
use super::*;

/// Sets the folder at `path` to `mode`, and answers whether it
/// stands so: not where this system refuses the bit that passes a
/// folder's group on, which the case given, named as its build
/// names it, then says aloud, past what a test's run holds back,
/// that it judged nothing by.
fn stands_at<C: Fn() + Copy>(path: &Path, mode: u32, _case: C) -> bool {
    let wanted = fs::Permissions::from_mode(mode);
    match fs::set_permissions(path, wanted) {
        Err(error) if mode & 0o2000 != 0 && error.kind() == io::ErrorKind::PermissionDenied => {
            let case = std::any::type_name::<C>();
            let why = "this system refuses the setgid bit on a folder";
            let aloud = format!("{case} judged nothing: {why}\n");
            let said = io::stderr().write_all(aloud.as_bytes());
            said.expect("said aloud");
            false
        }
        set => {
            set.expect("the folder's mode set");
            true
        }
    }
}

/// The mode of the file at `path`.
fn mode_at(path: &Path) -> u32 {
    let held = fs::metadata(path).expect("read where it stands");
    held.permissions().mode() & 0o777
}

/// Skiff, where [`FIRST`] is shared and its record's folders stand at
/// `folder`, with a README its owner alone writes and a note its
/// owner alone reads, as an older build laid them; kestrel, a machine
/// it links to; and where the two files stand. None where the
/// folders can't be set so ([`stands_at`]).
fn laid_under<C: Fn() + Copy>(folder: u32, case: C) -> Option<(Machine, Machine, [PathBuf; 2])> {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    let record = skiff.places.quests.join(FIRST);
    let attachments = record.join("attachments");
    fs::create_dir_all(&attachments).expect("its attachments made");
    let files = [record.join("README.md"), attachments.join("note.md")];
    let [readme, note] = &files;
    fs::write(note, "a note\n").expect("a note laid");
    fs::set_permissions(readme, fs::Permissions::from_mode(0o644)).expect("the README's mode");
    fs::set_permissions(note, fs::Permissions::from_mode(0o600)).expect("the note's mode");
    let stand = stands_at(&attachments, folder, case) && stands_at(&record, folder, case);
    stand.then_some((skiff, kestrel, files))
}

// A folder that gives its group no write, or passes its group on to
// nothing made in it, is one whose files a look leaves as they are:
// so are the folders of the person's own machines.
#[test]
fn a_look_leaves_the_modes_of_files_in_a_folder_its_group_doesnt_work_in() {
    let case = a_look_leaves_the_modes_of_files_in_a_folder_its_group_doesnt_work_in;
    for folder in [0o755, 0o770, 0o2750] {
        let Some((skiff, kestrel, files)) = laid_under(folder, case) else {
            continue;
        };
        let mut near = skiff.exchange(&kestrel);
        near.look().expect("the look stands");
        assert_eq!(
            files.each_ref().map(|file| mode_at(file)),
            [0o644, 0o600],
            "wanted each file's mode as it was laid, in folders at {folder:o}"
        );
    }
}

// A mode changed by one name of a file is changed under every
// other, wherever those are: a file with a second name is one a
// look leaves as it is, in a folder its group works in too.
#[test]
fn a_look_leaves_the_mode_of_a_file_that_has_a_second_name() {
    let case = a_look_leaves_the_mode_of_a_file_that_has_a_second_name;
    let Some((skiff, kestrel, files)) = laid_under(0o2770, case) else {
        return;
    };
    let [_, note] = &files;
    let second = skiff.places.home.join("a-second-name.md");
    fs::create_dir_all(&skiff.places.home).expect("somewhere outside the record");
    fs::hard_link(note, &second).expect("a second name for the note");
    let mut near = skiff.exchange(&kestrel);
    near.look().expect("the look stands");
    assert_eq!(
        mode_at(&second),
        0o600,
        "wanted the note left its owner's alone, under its second name as its first"
    );
}

/// When the file at `path` was last written.
fn write_time(path: &Path) -> std::time::SystemTime {
    let held = fs::metadata(path).expect("read where it stands");
    held.modified().expect("its time of writing")
}

// A file crosses again only as it changes, so one an older build
// laid as its owner's alone to write would stay so: a session of the
// folder's group, moved here with its quest, could not write it.
#[test]
fn files_laid_before_are_given_to_their_folders_group_as_a_link_first_says_the_quest() {
    let case = files_laid_before_are_given_to_their_folders_group_as_a_link_first_says_the_quest;
    let Some((skiff, kestrel, files)) = laid_under(0o2770, case) else {
        return;
    };
    let written = files.each_ref().map(|file| write_time(file));
    let mut near = skiff.exchange(&kestrel);
    near.look().expect("the look stands");
    assert_eq!(
        files.each_ref().map(|file| mode_at(file)),
        [0o664, 0o660],
        "wanted each file's group given what its mode gives its owner"
    );
    assert_eq!(
        files.each_ref().map(|file| write_time(file)),
        written,
        "wanted no file's time moved: a change of mode alone, so nothing crosses for it"
    );
}

// The log says how many it gave, once: a look after, and a link
// made anew, find none that lacks it and say nothing.
#[test]
fn the_log_says_once_how_many_files_laid_before_were_given_to_their_group() {
    let case = the_log_says_once_how_many_files_laid_before_were_given_to_their_group;
    let Some((skiff, kestrel, _files)) = laid_under(0o2770, case) else {
        return;
    };
    let mut near = skiff.exchange(&kestrel);
    near.look().expect("the look stands");
    near.look().expect("the look after stands");
    let mut anew = skiff.exchange(&kestrel);
    anew.look().expect("the look of a link made anew stands");
    let line = format!(
        "{FIRST}: the folder's group is now given what the owner has on 2 of the files \
         laid here earlier"
    );
    assert_eq!(
        crate::lines::said_holding("files laid here earlier"),
        [line.as_str()],
        "wanted the count said once, by the look that gave them"
    );
}

// The walk is paid once a quest a link, by the look that first says
// the quest, and by no look after: a file that lacks its group's
// bits since then waits for the next link.
#[test]
fn only_the_look_that_first_says_a_quest_gives_its_files_to_their_group() {
    let case = only_the_look_that_first_says_a_quest_gives_its_files_to_their_group;
    let Some((skiff, kestrel, files)) = laid_under(0o2770, case) else {
        return;
    };
    let [readme, _] = &files;
    let mut near = skiff.exchange(&kestrel);
    near.look().expect("the look stands");
    fs::set_permissions(readme, fs::Permissions::from_mode(0o644)).expect("its mode set back");
    near.look().expect("the look after stands");
    assert_eq!(
        mode_at(readme),
        0o644,
        "wanted a look after the first to walk nothing and leave the mode as set"
    );

    let mut anew = skiff.exchange(&kestrel);
    anew.look().expect("the look of a link made anew stands");
    assert_eq!(
        mode_at(readme),
        0o664,
        "wanted the look that first says the quest on a link made anew to give the file"
    );
}
