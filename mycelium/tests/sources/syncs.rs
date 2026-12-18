//! No folder is synced for a name renamed into it, and a file renamed
//! into its place is synced once more under the name it bears.
//!
//! A folder's sync writes down every name renamed into the folder
//! since its file system last committed, whoever renamed it, and a
//! file among them whose bytes its writer never synced comes back
//! empty where the machine stops before the next commit. A file's own
//! sync, made under the name a rename gave it, keeps that name and
//! harms no file beside it. No stand-in stops a machine between a
//! sync and a commit, which is why these are held in the source.
//!
//! What is read is text. A sync of what was opened only to be synced
//! is a statement, as far as its `;` or a brace, that opens a file by
//! `File::open(` and syncs it, or a call of `fsync(`: a folder is
//! synced no other way here, and a file written is synced through
//! what it was written by. One opened in a statement and synced in
//! the next is not seen.

use super::{before_its_tests, body_of, sources_before_their_tests, src, uncommented};

/// Each source that syncs what it opened only to sync, with how many
/// times it may and what it syncs so. A folder among them is synced
/// for a name taken out of it, which leaves no file to sync, or takes
/// no name but those its own writer synced before their rename. A
/// source comes in only with what it syncs said beside it.
const OPENED_TO_SYNC: [(&str, usize, &str); 4] = [
    (
        "lasting.rs",
        1,
        "a file, under the name a rename gave it or it was made by",
    ),
    (
        "node/braked.rs",
        1,
        "the folder a mark was lifted from: a name taken out leaves no file to sync",
    ),
    (
        "node/stops.rs",
        2,
        "an agents' machine's stops folder, as a record is kept and as one is dropped: it takes \
         only records this writer synced before their rename, and a drop leaves no file to sync",
    ),
    (
        "share/aside.rs",
        1,
        "a file, copied where a rename can't cross to",
    ),
];

/// Each source that syncs a file by the name it stands under, the
/// first of [`OPENED_TO_SYNC`], with how many times: once for each
/// file it puts in place by a rename, or finds standing unsynced.
const SYNCED_AS_NAMED: [(&str, usize); 4] = [
    ("carry/settle.rs", 1),
    ("node/braked.rs", 1),
    ("node/own_file.rs", 1),
    ("place/records.rs", 2),
];

/// The code of the source `file` that runs, none where it isn't there.
fn runs(file: &str) -> String {
    let text = std::fs::read_to_string(src().join(file)).unwrap_or_default();
    uncommented(&before_its_tests(&text))
}

/// How many statements of `code` sync what they opened only to sync.
fn opened_to_sync(code: &str) -> usize {
    let code = uncommented(code);
    code.split([';', '{', '}'])
        .filter(|stated| {
            let opened = stated.contains("File::open(");
            let synced = stated.contains(".sync_all()") || stated.contains(".sync_data()");
            (opened && synced) || stated.contains("fsync(")
        })
        .count()
}

#[test]
fn a_sync_of_what_was_opened_only_to_be_synced_is_told_by_its_statement() {
    let code = "fs::File::open(folder).and_then(|folder| folder.sync_all());\n\
                // rustix::fs::fsync(&folder);\n\
                let synced = rustix::fs::fsync(&folder);\n\
                let mut file = fs::File::create(&aside)?;\n\
                file.sync_all()?;\n\
                std::fs::File::open(links)?\n    .sync_data()\n}\n\
                fn read() { let file = fs::File::open(file)?; }\n\
                fn written() { new.sync_all() }";
    assert_eq!(
        opened_to_sync(code),
        3,
        "one opened and synced in a statement, over lines too, and a call of fsync; no \
         comment, no file synced through what wrote it, and none opened only to be read"
    );
}

#[test]
fn no_source_syncs_what_it_opened_only_to_sync_but_those_that_say_what_and_why() {
    let src = src();
    let mut found: Vec<(String, usize)> = sources_before_their_tests()
        .into_iter()
        .map(|(path, code)| {
            let file = path.strip_prefix(&src).expect("under src");
            (file.display().to_string(), opened_to_sync(&code))
        })
        .filter(|(_, syncs)| *syncs > 0)
        .collect();
    found.sort();
    let held: Vec<(String, usize)> = OPENED_TO_SYNC
        .iter()
        .map(|(file, syncs, _)| ((*file).to_owned(), *syncs))
        .collect();
    assert_eq!(
        found, held,
        "a folder synced empties each file another writer renamed into it unsynced, where \
         the machine stops before the next commit: a file put in place by a rename is synced \
         by `lasting::named`, and a folder only where this list says why"
    );
}

#[test]
fn a_file_renamed_into_its_place_is_synced_once_more_under_its_name() {
    for (file, times) in SYNCED_AS_NAMED {
        assert_eq!(
            runs(file).matches("lasting::named(").count(),
            times,
            "{file}: a name a rename gave is absent after a stop unless its file is synced \
             once more under it"
        );
    }
    let ground = runs("bulk/ground.rs");
    let renamed = body_of(&ground, "\n    pub fn rename(&self, from: &str, to: &str)");
    assert!(
        renamed.contains("rustix::fs::openat(&self.0, to,") && renamed.contains(".sync_all()"),
        "a part landed is opened by its new name within its folder, through no link, and \
         synced: {renamed}"
    );
}
