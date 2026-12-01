//! The net's quarantine on core's main, read as every reader of it reads it
//! (modules/quarantine-list), so the hour counts what the net holds: the
//! files of its folder, one for each test, once it holds one, and the one
//! file it was only while it holds none. A file the net would refuse, or
//! one that doesn't show or parse, leaves the list unread, as the one file
//! broken did, rather than read short, and says why.

use serde_json::Value;

/// The list on `main` as one JSON list, read with `git`, an empty one where
/// main keeps none, or none where it doesn't read.
pub(super) fn on(git: quarantine_list::Git, main: &str) -> Option<String> {
    match quarantine_list::read(git, main) {
        Ok(entries) => Some(Value::Array(entries.unwrap_or_default()).to_string()),
        Err(why) => {
            eprintln!("cadence: main's quarantine list doesn't read: {why}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quarantine_list::stand_in::shown;

    // Where the list is kept and which files are refused is
    // quarantine-list's, tested there; what's the hour's is the list as one
    // JSON list, and a list that doesn't read as none rather than empty.
    #[test]
    fn mains_list_is_one_list_or_none_where_it_doesnt_read() {
        let a = (
            "tools/merge-net/quarantine/vm-a.json",
            r#"[{"test": "vm-a"}]"#,
        );
        assert_eq!(
            on(&shown(&[a]), "main").as_deref(),
            Some(r#"[{"test":"vm-a"}]"#),
            "main's folder wasn't read as one list"
        );
        assert_eq!(
            on(&shown(&[]), "main").as_deref(),
            Some("[]"),
            "a main keeping no list didn't read as an empty one"
        );
        let refused = ("tools/merge-net/quarantine/vm-b.json", "[]");
        assert_eq!(
            on(&shown(&[a, refused]), "main"),
            None,
            "a list holding a file the net refuses read as one"
        );
    }
}
