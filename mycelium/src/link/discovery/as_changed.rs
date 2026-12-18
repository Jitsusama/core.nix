//! Cases of a links file read as it changes, ahead of the next of
//! the reads its node makes by the clock, and of what such a read
//! leaves to those.

use std::path::Path;
use std::time::Duration;

use tokio::sync::mpsc;

use super::{Dial as _, Discovery as _, Filed, Found, Named, SshFile, Way};

/// How long a case waits on what it needs before failing: a watch's
/// word of a change and the read it wakes come by the machine's own
/// clock, late on a crowded one.
const PATIENCE: Duration = Duration::from_secs(30);

/// So long between two reads by the clock that only the first, made
/// as the file is first followed, falls within a case.
const AN_HOUR: Duration = Duration::from_secs(3600);

/// Writes `said` aside and moves it in whole as the links file in
/// `dir`, so no read finds half of it.
fn written(dir: &Path, said: &str) {
    let aside = dir.join("vias.new");
    std::fs::write(&aside, said).expect("written");
    std::fs::rename(&aside, dir.join("vias")).expect("moved in");
}

/// The links file of `dir` followed, read by the clock once in an
/// hour.
fn followed(dir: &Path) -> mpsc::UnboundedReceiver<Found<Way>> {
    Filed {
        listed: Vec::new(),
        file: vec![dir.join("vias")],
        ssh_file: None,
        every: AN_HOUR,
    }
    .found()
}

/// The next machine `found` says to dial, described, with what names
/// it, failing past [`PATIENCE`] in words that say what was waited
/// on, `awaited`.
async fn next(found: &mut mpsc::UnboundedReceiver<Found<Way>>, awaited: &str) -> (String, Named) {
    let found = tokio::time::timeout(PATIENCE, found.recv())
        .await
        .unwrap_or_else(|_| panic!("nothing was dialled in {PATIENCE:?}: {awaited}"))
        .expect("the file is followed still");
    (found.dial.describe(), found.named)
}

#[tokio::test]
async fn a_machine_added_to_the_file_is_dialled_ahead_of_the_next_read_by_the_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (first, _) = next(&mut found, "the file's one line, as it is first read").await;

    written(dir.path(), "moorage-link:tern\nmoorage-link:osprey\n");
    let awaited = "a line added to the file an hour ahead of its next read by the clock";
    let (added, _) = next(&mut found, awaited).await;

    assert_eq!(
        (first.as_str(), added.as_str()),
        ("moorage-link tern", "moorage-link osprey"),
        "the line added is dialled as the file changes, and only it"
    );
}

#[tokio::test]
async fn a_machine_the_changed_file_still_names_is_named_afresh_ahead_of_the_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "the file's one line, as it is first read").await;
    let write = tern.write();

    written(dir.path(), "# started again\nmoorage-link:tern\n");
    let afresh = tokio::time::timeout(PATIENCE, tern.afresh(write)).await;

    assert!(
        afresh.is_ok(),
        "tern's line stands in a file whose text changed, and no read in {PATIENCE:?} named \
         it afresh: a machine its provider said is stopped waits on the clock to be dialled"
    );
}

// A note laid under a line, or taken from under it, is a change of
// that line's own note: a machine said started by one is dialled
// as it is laid.
#[tokio::test]
async fn a_note_laid_under_a_line_or_taken_from_under_it_names_the_line_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "the file's one line, as it is first read").await;
    let bare = tern.write();

    written(dir.path(), "moorage-link:tern\n# tern started 1\n");
    let under = tokio::time::timeout(PATIENCE, tern.afresh(bare)).await;
    let noted = tern.write();
    written(dir.path(), "moorage-link:tern\n");
    let gone = tokio::time::timeout(PATIENCE, tern.afresh(noted)).await;

    assert!(
        under.is_ok() && gone.is_ok(),
        "a note laid under tern's line names tern afresh, and so does that note taken \
         away: {under:?} {gone:?}"
    );
}

// Two lines that say one way under two notes are no word of which
// note is that way's, so it has none.
#[tokio::test]
async fn a_line_said_twice_under_two_notes_is_named_afresh_as_one_with_no_note() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let twice = "moorage-link:tern\n# tern stopped\nmoorage-link:tern\n# tern started 1\n";
    written(dir.path(), twice);
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "tern, which two lines of the file say").await;
    let was = tern.write();

    written(dir.path(), &format!("{twice}moorage-link:osprey\n"));
    let afresh = tokio::time::timeout(PATIENCE, tern.afresh(was)).await;

    assert!(
        afresh.is_ok(),
        "neither note under tern's two lines changed, and no read in {PATIENCE:?} named \
         tern afresh as a line was added: a way two notes speak for has no note"
    );
}

// A file of SSH links may name a line's machine on the line under
// it. That line is the machine's name, read once as its line is
// dialled, and says nothing of whether it runs.
#[tokio::test]
async fn a_naming_line_under_a_line_of_an_ssh_file_is_no_note() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tern = "mycelium@192.0.2.5\n# mycelium@192.0.2.5 is named tern\n";
    written(dir.path(), tern);
    let filed = Filed {
        listed: Vec::new(),
        file: Vec::new(),
        ssh_file: Some(SshFile {
            files: vec![dir.path().join("vias")],
            options: Vec::new(),
            command: "mycelium".to_owned(),
        }),
        every: AN_HOUR,
    };
    let mut found = filed.found();
    let (_, named) = next(&mut found, "the file's one destination").await;
    let was = named.write();

    written(dir.path(), &format!("{tern}mycelium@192.0.2.6\n"));
    let afresh = tokio::time::timeout(PATIENCE, named.afresh(was)).await;

    assert!(
        afresh.is_ok(),
        "a destination was added to a file of SSH links, and no read in {PATIENCE:?} \
         named afresh the line whose naming line stood under it"
    );
}

// A node's own file of the machines it started says each machine's
// name and when on a comment above its way, so the comment straight
// under a way is the next machine's. It says neither started nor
// stopped, and is no note of the way above it.
#[tokio::test]
async fn a_comment_under_a_line_that_says_neither_started_nor_stopped_is_no_note() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, skiff) = (
        "# tern 100\nmoorage-link:tern\n",
        "# skiff 200\nmoorage-link:skiff\n",
    );
    written(dir.path(), &format!("{tern}{skiff}"));
    let mut found = followed(dir.path());
    let (_, named) = next(&mut found, "tern, the file's first way").await;
    let _skiff = next(&mut found, "skiff, the file's second way").await;
    let was = named.write();

    written(
        dir.path(),
        &format!("# tern 300\nmoorage-link:tern\n{skiff}"),
    );
    let afresh = tokio::time::timeout(PATIENCE, named.afresh(was)).await;

    assert!(
        afresh.is_ok(),
        "the comment above tern's way changed and the one under it stood, and no read in \
         {PATIENCE:?} named tern afresh: a comment that says neither `started` nor \
         `stopped` is no note of the way above it"
    );
}

// A vias file keeps a stopped machine's line, with a note under it
// that says so. Each line of the file was named afresh, and so
// dialled, at every change to any line of it: fifty-five stopped
// lines, each a tunnel begun to a machine that isn't there.
#[tokio::test]
async fn a_line_with_a_note_under_it_is_named_afresh_by_that_note_alone() {
    // Proves a line whose note stands is named as it was while its
    // file changes around it, and afresh once its own note changes,
    // while a line with no note under it is named afresh by either.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tern, skiff) = (
        "moorage-link:tern\n# tern stopped\n",
        "moorage-link:skiff\n",
    );
    written(dir.path(), &format!("{tern}{skiff}"));
    let mut found = followed(dir.path());
    let (_, noted) = next(&mut found, "tern, the file's first line").await;
    let (_, bare) = next(&mut found, "skiff, the file's second line").await;
    let (was, bare_was) = (noted.write(), bare.write());

    written(dir.path(), &format!("{tern}{skiff}moorage-link:osprey\n"));
    let around = tokio::time::timeout(PATIENCE, bare.afresh(bare_was)).await;
    let (stood, bare_then) = (noted.write(), bare.write());
    let started = "moorage-link:tern\n# tern started 2\n";
    written(
        dir.path(),
        &format!("{started}{skiff}moorage-link:osprey\n"),
    );
    let own = tokio::time::timeout(PATIENCE, noted.afresh(was)).await;
    let beside = tokio::time::timeout(PATIENCE, bare.afresh(bare_then)).await;

    assert!(
        around.is_ok(),
        "skiff's line has no note under it, and no read in {PATIENCE:?} named it afresh \
         as a line was added to its file"
    );
    assert_eq!(
        stood, was,
        "tern's note stood while a line was added to its file, so tern is named as it was"
    );
    assert!(
        own.is_ok() && beside.is_ok(),
        "tern's own note changed, which names tern afresh, and skiff with it as its \
         file's text changed: {own:?} {beside:?}"
    );
}

/// Four lines of a vias file: tern's noted stopped, osprey's noted
/// started, gull's under a comment with the word elsewhere than after
/// its machine's name, and skiff's with nothing under it.
const NOTED: &str = "moorage-link:tern\n# tern stopped\nmoorage-link:osprey\n# osprey started 1\n\
                     moorage-link:gull\n# gull was stopped\nmoorage-link:skiff\n";

// A node that starts dials every line of its links file. A stopped
// machine's line kept there under a note that says so was dialled
// with the rest: a tunnel begun to a machine that isn't there, for
// each such line at each start.
#[tokio::test]
async fn a_line_whose_note_says_stopped_is_found_noted_stopped_until_that_note_changes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), NOTED);
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "tern, the file's first line").await;
    let (_, osprey) = next(&mut found, "osprey, the file's second line").await;
    let (_, gull) = next(&mut found, "gull, the file's third line").await;
    let (_, skiff) = next(&mut found, "skiff, the file's last line").await;
    let as_found = [&tern, &osprey, &gull, &skiff].map(Named::noted_stopped);
    let was = tern.write();

    written(dir.path(), &NOTED.replace("tern stopped", "tern started 2"));
    let afresh = tokio::time::timeout(PATIENCE, tern.afresh(was)).await;

    assert_eq!(
        as_found,
        [true, false, false, false],
        "of tern, osprey, gull and skiff only tern's note has `stopped` after its name"
    );
    assert!(
        afresh.is_ok(),
        "tern's note changed, and no read in {PATIENCE:?} named tern afresh"
    );
    assert!(
        !tern.noted_stopped(),
        "tern's note says it started, so tern is noted stopped no longer"
    );
}

// A file of fifty stopped lines said of each, at each start of its
// node, that it was dialled now.
#[tokio::test]
async fn the_lines_a_read_finds_noted_stopped_are_counted_in_one_line_and_none_said_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), &NOTED.replace("# gull was", "# gull"));
    let mut found = followed(dir.path());
    for awaited in ["tern", "osprey", "gull", "skiff"] {
        next(&mut found, awaited).await;
    }

    let file = dir.path().join("vias");
    let now = |way: &str| {
        format!(
            "the links file {} names moorage-link {way}, dialled now",
            file.display()
        )
    };
    let counted = format!(
        "the links file {} notes 2 of the ways it names as stopped, so each is left \
         undialled until the note under its line changes, a take names its machine or \
         that machine's start is said",
        file.display()
    );
    assert_eq!(
        crate::lines::said_holding("the links file"),
        [now("osprey"), now("skiff"), counted],
        "osprey and skiff are said as dialled, and tern and gull in one line that counts them"
    );
}

// A machine that stops has its link drop, and its way dialled once
// to hear it is stopped. Minutes on its note comes to say so, which
// named its line afresh: a second dial to hear the same.
#[tokio::test]
async fn a_note_that_comes_to_say_stopped_or_says_it_in_other_words_names_no_line_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let noted = |note: &str| format!("moorage-link:tern\n# tern {note}\nmoorage-link:skiff\n");
    written(dir.path(), &noted("started 1"));
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "tern, the file's first line").await;
    let (_, bare) = next(&mut found, "skiff, the file's second line").await;
    let (was, bare_was) = (tern.write(), bare.write());

    written(dir.path(), &noted("stopped"));
    let stop = tokio::time::timeout(PATIENCE, bare.afresh(bare_was)).await;
    let (at_the_stop, bare_then) = (tern.write(), bare.write());
    written(dir.path(), &noted("stopped 7"));
    let tail = tokio::time::timeout(PATIENCE, bare.afresh(bare_then)).await;
    let after_its_tail = tern.write();
    written(dir.path(), &noted("started 8"));
    let start = tokio::time::timeout(PATIENCE, tern.afresh(was)).await;

    assert!(
        stop.is_ok() && tail.is_ok(),
        "skiff's line has no note, and no read in {PATIENCE:?} named it afresh as tern's \
         note changed: {stop:?} {tail:?}"
    );
    assert_eq!(
        (at_the_stop, after_its_tail),
        (was, was),
        "tern's note came to say stopped, then said it with another word after: neither \
         names tern afresh"
    );
    assert!(
        start.is_ok(),
        "tern's note says it started, and no read in {PATIENCE:?} named tern afresh"
    );
}

// A file written in place can be read half written, so a line is
// taken out only once two reads by the clock, a beat apart, don't
// name it. Two reads a change wakes may fall inside one write.
#[tokio::test]
async fn a_read_a_change_wakes_takes_no_line_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    let (_, tern) = next(&mut found, "the file's one line, as it is first read").await;

    written(dir.path(), "moorage-link:osprey\n");
    let (first, _) = next(&mut found, "osprey, in a file that lost tern's line").await;
    written(dir.path(), "moorage-link:osprey\nmoorage-link:skiff\n");
    let (second, _) = next(&mut found, "skiff, in a file that lacks tern's line still").await;
    written(
        dir.path(),
        "moorage-link:osprey\nmoorage-link:skiff\nmoorage-link:gull\n",
    );
    let (third, _) = next(&mut found, "gull, by a read after the two that missed tern").await;
    // Asked once and not waited on: the two reads that could have
    // ended tern's link are both past, since a later one dialled gull.
    let ended = tokio::time::timeout(Duration::ZERO, tern.unnamed()).await;

    assert_eq!(
        (first.as_str(), second.as_str(), third.as_str()),
        (
            "moorage-link osprey",
            "moorage-link skiff",
            "moorage-link gull"
        ),
        "each change is read as it comes, so three reads found tern's line gone"
    );
    assert!(
        ended.is_err(),
        "reads a change woke found tern's line gone, and its link was ended for them by \
         the time a later one dialled gull: only two reads by the clock take a line out"
    );
}

// A last line no newline ends may be a longer one caught part-way,
// so it is dialled only once two reads by the clock find it the
// same, which two reads a change wakes are not.
#[tokio::test]
async fn a_read_a_change_wakes_dials_no_last_line_without_its_newline() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    written(dir.path(), "moorage-link:tern\n");
    let mut found = followed(dir.path());
    next(&mut found, "the file's one line, as it is first read").await;

    written(
        dir.path(),
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:skiff",
    );
    let (first, _) = next(&mut found, "osprey, a whole line over one cut short").await;
    written(
        dir.path(),
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:gull\nmoorage-link:skiff",
    );
    let (second, _) = next(&mut found, "gull, a whole line over the same cut one").await;
    written(
        dir.path(),
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:gull\nmoorage-link:heron\n\
         moorage-link:skiff",
    );
    let (third, _) = next(&mut found, "heron, a whole line over that cut one still").await;

    assert_eq!(
        (first.as_str(), second.as_str(), third.as_str()),
        (
            "moorage-link osprey",
            "moorage-link gull",
            "moorage-link heron"
        ),
        "each whole line added is dialled as the file changes, and nothing between them: \
         two reads a change woke found the last line the same with no newline, and a \
         dial of it for them would come ahead of heron's, where only two reads by the \
         clock settle it"
    );
}

/// Writes `said` aside and moves it in whole as the file `named`
/// in `dir`.
fn laid(dir: &Path, named: &str, said: &str) {
    let aside = dir.join(format!("{named}.new"));
    std::fs::write(&aside, said).expect("written");
    std::fs::rename(&aside, dir.join(named)).expect("moved in");
}

// Two files of programs are followed as one: a line both come to
// name is dialled once, for the file that named it first, and its
// link goes on for as long as either names it, ending once neither
// does. So a file a node writes itself may name a machine ahead of
// the file another writer keeps, and that writer's line, come
// later, lays no second link to it.
#[tokio::test]
async fn a_line_two_files_of_programs_name_is_dialled_once_and_ends_with_the_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    laid(dir.path(), "vias", "moorage-link:tern\n");
    laid(dir.path(), "started", "moorage-link:osprey\n");
    let files = vec![dir.path().join("vias"), dir.path().join("started")];
    let (sender, mut found) = mpsc::unbounded_channel();
    let (reading, every) = (super::Reading::Programs, Duration::from_millis(10));
    super::follow(files, reading, every, super::Dialled::default(), sender);
    let (first, _) = next(&mut found, "tern, the first file's line").await;
    let (second, osprey) = next(&mut found, "osprey, the second file's line").await;

    laid(
        dir.path(),
        "vias",
        "moorage-link:tern\nmoorage-link:osprey\nmoorage-link:gull\n",
    );
    let (third, _) = next(&mut found, "gull, added beside a line named already").await;
    assert_eq!(
        (first.as_str(), second.as_str(), third.as_str()),
        (
            "moorage-link tern",
            "moorage-link osprey",
            "moorage-link gull"
        ),
        "osprey, which both files name now, is dialled once"
    );

    laid(dir.path(), "started", "");
    let ended = tokio::time::timeout(Duration::from_millis(500), osprey.unnamed()).await;
    assert!(
        ended.is_err(),
        "the file that dialled osprey names it no longer and the other does: its link goes on"
    );

    laid(dir.path(), "vias", "moorage-link:tern\nmoorage-link:gull\n");
    let ended = tokio::time::timeout(PATIENCE, osprey.unnamed()).await;
    assert!(
        ended.is_ok(),
        "neither file names osprey, and its link didn't end in {PATIENCE:?}"
    );
}
