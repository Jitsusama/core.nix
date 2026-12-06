//! A rider's file that can't be read turns merging beside off, said.

use std::os::unix::fs::PermissionsExt;

use super::super::super::manager::stand_ins::{StandIns, nothing};
use super::super::super::{Rider, Unread, board, rider_at, riders_read};
use super::*;

// A file among the train's riders that doesn't read as one closes
// its run to every change beside it, and nothing takes such a file
// away.
// Said nowhere, every change apart then waited each run out, told
// only that the train runs, which is the wait merging beside was
// written to end, back with no word why. So the change is told
// which file, each time it boards for it, and the train's log is
// told as each run begins. Beside no run nothing is said of it.
#[test]
fn a_riders_file_that_cant_be_read_is_named_to_the_change_and_the_trains_log() {
    let (repo, main) = repository("beside-unread-said");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let root = root("beside-unread-said-state");
    fs::create_dir_all(folder(&root)).unwrap();
    aboard(&root, &rider);
    let half = folder(&root).join("riders/bbb.json");
    fs::write(&half, "{\"head\": \"bb").unwrap();
    let decided = |held: Option<&str>| {
        let mut told = Vec::new();
        let boards = || held.map(str::to_owned);
        let here = (repo.as_path(), main.as_str());
        let said = decided(&root, 160, here, &own, &mut |line| told.push(line), boards);
        (said, told.join("\n"))
    };
    assert_eq!(
        decided(Some("it boards")),
        (Some("it boards".to_owned()), String::new()),
        "a change beside no run was told of a rider's file"
    );
    let begun = begins(&root, 100).join("\n");
    assert!(
        begun.contains("bbb.json") && begun.contains("doesn't read as a rider"),
        "the train's log wasn't told, as its run began, which rider's file closes it to \
         every change beside it: {begun:?}"
    );
    fs::write(folder(&root).join("runs"), "100\n").unwrap();
    let (said, told) = decided(Some("it boards"));
    assert!(
        said.as_deref() == Some("it boards")
            && told.contains("bbb.json")
            && told.contains("doesn't read as a rider"),
        "a change that boards for a rider's file that can't be read wasn't told which: \
         {said:?}, {told:?}"
    );
    assert_eq!(
        decided(None),
        (None, String::new()),
        "a change that merges alone was told of a rider's file"
    );
    fs::remove_file(&half).unwrap();
    assert_eq!(
        begins(&root, 100),
        Vec::<String>::new(),
        "the train's log was told something of a run whose riders all read"
    );
    let (said, told) = decided(Some("it boards"));
    assert!(
        said.is_none() && told.contains("merges beside"),
        "a change apart didn't merge beside a run whose riders all read: {said:?}, {told:?}"
    );
    // A mark that can't be written is said too, as every change
    // then boards the run with no other word why.
    let mark = folder(&root).join("beside");
    fs::remove_file(&mark).unwrap();
    fs::create_dir(&mark).unwrap();
    let begun = begins(&root, 200).join("\n");
    assert!(
        begun.contains("couldn't say that a change may merge beside its run"),
        "the train's log wasn't told that its mark couldn't be written: {begun:?}"
    );
    for folder in [repo, root] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A boarding wrote its rider's file in place. A write a full disk
// stopped left it there empty, which closes every clear run to a
// change beside it, and taking away what a failed write left took
// away whatever stood there: where the open itself failed, a rider
// another `ready` of the same head had just written whole, whose
// asker was told it rides. So a boarding writes whole, by a rename.
// A write that fails changes nothing under the rider's name, here
// in a folder that takes no new file. One that can't open what
// stands there replaces it whole. And what a killed write leaves is
// named apart, and is no rider's file to close a run. No reader
// sees a file half written, which named a healthy rider's file as
// one to take away.
#[test]
fn a_boarding_writes_whole_so_one_that_fails_leaves_the_rider_aboard_and_no_run_closed() {
    let root = root("beside-unread-boarding");
    let head = "a".repeat(40);
    let asked_by = |tell: &str| Rider {
        head: head.clone(),
        branch: "its-branch".to_owned(),
        at: 100,
        shares: false,
        tell: Some(tell.to_owned()),
    };
    assert_eq!(
        riders_read(&root),
        (Vec::new(), Unread::default()),
        "a train nothing ever boarded was read as one whose riders can't be listed"
    );
    board(&root, &asked_by("first")).unwrap();
    let riders_in = folder(&root).join("riders");
    let file = riders_in.join(format!("{head}.json"));
    let mode = |path: &Path, mode| fs::set_permissions(path, fs::Permissions::from_mode(mode));
    mode(&file, 0o444).unwrap();
    let boarded = board(&root, &asked_by("second"));
    let (aboard, unread) = riders_read(&root);
    let tells: Vec<_> = aboard.iter().map(|rider| rider.tell.as_deref()).collect();
    assert!(
        tells == [Some("second")] && !unread.any(),
        "a boarding beside a rider's file it can't open didn't put its rider there whole \
         in its place, or left a file that closes every run: {boarded:?}, aboard \
         {aboard:?}, unread {unread:?}"
    );
    let before = fs::read_to_string(&file).unwrap();
    mode(&riders_in, 0o555).unwrap();
    let boarded = board(&root, &asked_by("third"));
    mode(&riders_in, 0o755).unwrap();
    assert!(
        boarded.is_err(),
        "a boarding into a folder that takes no new file was taken as written: it wrote \
         the rider's file in place, or, run by a user no file mode binds, the case showed \
         nothing"
    );
    let (aboard, unread) = riders_read(&root);
    assert!(
        fs::read_to_string(&file).unwrap() == before && aboard.len() == 1 && !unread.any(),
        "a boarding that failed changed the rider aboard, or left a file that closes \
         every run: aboard {aboard:?}, unread {unread:?}"
    );
    fs::write(
        riders_in.join(format!("{head}.123-0.partial")),
        "{\"head\": \"aa",
    )
    .unwrap();
    let (aboard, unread) = riders_read(&root);
    assert!(
        aboard.len() == 1 && !unread.any(),
        "what a killed write left beside a rider's file was read as a rider's file: \
         aboard {aboard:?}, unread {unread:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}

// A run was closed by a file that didn't read only where some other
// rider did. With its one rider's file damaged the train read no
// rider at all, which is no run to merge beside, so the change did
// as beside no train: the worse state got the laxer answer, and no
// word of the file. Riders that can't be listed at all read the
// same. Each closes the run now and is said. Of several files the
// lesser name is the one said, so each ask names the same one.
// The change then does as `ready` has it do beside a run, and that
// counted the riders by the same reading: none read was none
// aboard, a run that holds no change, so it merged alone, told
// nothing. A stand-in for that reckoning held this case and
// nothing else, so the reckoning itself is asked here, down to the
// manager's answer. Riders that can't be read may well ride the
// run: the change boards it, or, where they can't be listed, waits,
// told what the listing said and not to take that folder away.
#[test]
fn a_run_none_of_whose_riders_can_be_read_or_listed_takes_no_change_beside_it() {
    let (repo, main) = repository("beside-unread-none");
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let root = root("beside-unread-none-state");
    let riders_in = folder(&root).join("riders");
    fs::create_dir_all(&riders_in).unwrap();
    // A folder lists its files in whatever order it keeps them.
    let listed = Unread {
        files: ["ccc.json", "bbb.json"].map(PathBuf::from).to_vec(),
        unlisted: None,
    };
    let said = unread_said(&listed).unwrap_or_default();
    assert!(
        said.contains("bbb.json and 1 more") && !said.contains("ccc.json"),
        "of two files that don't read, the one named was the first listed and not the \
         lesser, so each ask may name another: {said:?}"
    );
    for half in ["ccc.json", "bbb.json"] {
        fs::write(riders_in.join(half), "{\"head\": \"").unwrap();
    }
    begins(&root, 100);
    fs::write(folder(&root).join("runs"), "100\n").unwrap();
    let stand_ins = StandIns::new("beside-unread-none", "plain");
    stand_ins.shows(&format!(
        "ActiveState=active\nWorkingDirectory={}\n",
        folder(&root).display()
    ));
    let decided = || asked_beside(&stand_ins, &root, (repo.as_path(), main.as_str()), &own);
    let unread = "the merge train runs with riders aboard that can't be read";
    let (said, told) = decided();
    assert!(
        said.starts_with(unread)
            && said.contains("rides it rather than merge alone")
            && rider_at(&root, &own).is_some()
            && told.contains("bbb.json and 1 more among the merge train's riders")
            && !told.contains("ccc.json"),
        "a change beside a run whose every rider's file is damaged didn't board it, told \
         the lesser of them and how many more: {said:?}, {told:?}"
    );
    fs::remove_dir_all(&riders_in).unwrap();
    fs::write(&riders_in, "").unwrap();
    let (said, told) = decided();
    let listed = riders_in.display().to_string();
    assert!(
        said.starts_with(unread)
            && said.contains("neither merges alone")
            && told.contains(&listed)
            && told.contains("os error")
            && !told.contains("taken away"),
        "a change beside a run whose riders can't be listed wasn't held, told where they \
         are kept and what the listing said, and not to take that folder away: {said:?}, \
         {told:?}"
    );
    // Where a rider reads, the run is said by the riders that do.
    fs::remove_file(&riders_in).unwrap();
    aboard(&root, &"a".repeat(40));
    fs::write(riders_in.join("bbb.json"), "{\"head\": \"").unwrap();
    let (said, told) = decided();
    assert!(
        said.starts_with("the merge train runs with 1 rider aboard, so")
            && told.contains("bbb.json among the merge train's riders"),
        "a change beside a run one of whose two riders reads wasn't told of the one that \
         does and the file that doesn't: {said:?}, {told:?}"
    );
    for folder in [repo, root] {
        let _ = fs::remove_dir_all(folder);
    }
}

/// What the change at `own` does beside the train under `root` at
/// 160, and what it is told, judged in the checkout `here`: as
/// `gives_way` has it, but for the state folder and the manager,
/// which are `root` and the one `stand_ins` reach.
fn asked_beside(
    stand_ins: &StandIns,
    root: &Path,
    here: (&Path, &str),
    own: &str,
) -> (String, String) {
    let mut told = Vec::new();
    let said = stand_ins.with(nothing, |manager| {
        let asked = right_of_way::Asked {
            now: 160,
            kit_held: || false,
            branch: || "its-branch".to_owned(),
        };
        let ready = || right_of_way::gives_way_as(root, manager, own, asked);
        decided(root, 160, here, own, &mut |line| told.push(line), ready)
    });
    (said.unwrap_or_default(), told.join("\n"))
}
