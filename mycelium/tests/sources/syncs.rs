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

use super::uncommented;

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
