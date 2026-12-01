//! What's wrong with the list as a commit lays it out, for the check that
//! holds every commit to the readers' rule. It reads with the readers' own
//! parser, so no file passes the check that a reader then refuses: on
//! 30 November the check's first form parsed with Python's, which takes
//! `NaN` and a lone surrogate's escape where `serde_json` refuses both, so a
//! file could merge that left the whole list unread.

use crate::{FILE, held_in, is_test_file};

/// What's wrong with `folder`'s files, by name and as they read, its note
/// left out, and with the one file, `one`, as it reads where it stands: a
/// line for each file the readers refuse ([`held_in`]), and one for the one
/// file where it isn't a list, or stands beside a test's file at all. The
/// readers read the folder alone once it holds one, so an entry left in the
/// one file is held by none, and a one file left holding none would take
/// the net's next listing back to it once the folder empties.
#[must_use]
pub fn wrong(
    folder: &[(String, Result<String, String>)],
    one: Option<&Result<String, String>>,
) -> Vec<String> {
    let mut said = Vec::new();
    for (name, read) in folder.iter().filter(|(name, _)| name != "README.md") {
        let refused = match read {
            Ok(body) => held_in(name, body).err(),
            Err(why) => Some(format!("{name} {why}")),
        };
        said.extend(refused);
    }
    let tested = folder.iter().any(|(name, _)| is_test_file(name));
    match one {
        Some(_) if tested => said.push(format!(
            "{FILE} stands beside the folder's files, which readers read alone: its entries move \
             into the folder in the commit that takes it away"
        )),
        Some(Ok(body)) if serde_json::from_str::<Vec<serde_json::Value>>(body).is_err() => {
            said.push(format!("{FILE} isn't a list of entries"));
        }
        Some(Err(why)) => said.push(format!("{FILE} {why}")),
        _ => {}
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(files: &[(&str, &str)]) -> Vec<(String, Result<String, String>)> {
        files
            .iter()
            .map(|(name, body)| ((*name).to_owned(), Ok((*body).to_owned())))
            .collect()
    }

    const NOTE: (&str, &str) = ("README.md", "# The list");
    const A: (&str, &str) = ("vm-a.json", r#"[{"test": "vm-a"}]"#);

    #[test]
    fn a_list_the_readers_read_whole_passes() {
        let old = Ok(r#"[{"test": "vm-old"}]"#.to_owned());
        for (folder, one) in [
            (read(&[NOTE, A]), None),
            (read(&[NOTE]), Some(&old)),
            (read(&[NOTE]), None),
            (read(&[]), Some(&old)),
        ] {
            assert_eq!(
                wrong(&folder, one),
                Vec::<String>::new(),
                "{folder:?} {one:?}"
            );
        }
    }

    #[test]
    fn each_file_the_readers_refuse_is_named() {
        let folder = [
            (".vm-h.json", r#"[{"test": ".vm-h"}]"#),
            ("vm+j.json", r#"[{"test": "vm+j"}]"#),
            ("vm-b.json", r#"[{"test": "vm-c"}]"#),
            ("vm-d.json", "[]"),
            ("vm-e.json", "{"),
            ("vm-f.json", r#"{"test": "vm-f"}"#),
            ("vm-g.json", r#"[{"subtests": []}]"#),
            ("vm-k.json", r#"[{"test": "vm-k", "at": NaN}]"#),
            ("vm-l.json", r#"[{"test": "vm-l", "reason": "\ud800"}]"#),
            ("vm-i", "[]"),
        ];
        let mut folder = read(&folder);
        folder.push(("vm-m.json".to_owned(), Err("isn't UTF-8 text".to_owned())));
        let said = wrong(&folder, None);
        for (named, why) in [
            (".vm-h.json", "isn't named for a test"),
            ("vm+j.json", "isn't named for a test"),
            ("vm-b.json", "holds an entry for \"vm-c\", not vm-b"),
            ("vm-d.json", "holds no entry"),
            ("vm-e.json", "isn't a list"),
            ("vm-f.json", "isn't a list"),
            ("vm-g.json", "holds an entry for null, not vm-g"),
            ("vm-k.json", "isn't a list"),
            ("vm-l.json", "isn't a list"),
            ("vm-i", "isn't named for a test"),
            ("vm-m.json", "isn't UTF-8 text"),
        ] {
            assert!(
                said.iter()
                    .any(|line| line.contains(&format!("{named} {why}"))),
                "{named} wasn't named for what's wrong with it: {said:?}"
            );
        }
        assert_eq!(
            said.len(),
            11,
            "a file was named twice, or one passed over: {said:?}"
        );
    }

    #[test]
    fn the_one_file_beside_a_tests_file_is_named_whatever_it_holds() {
        for body in ["[]", r#"[{"test": "vm-old"}]"#, "{"] {
            let said = wrong(&read(&[NOTE, A]), Some(&Ok(body.to_owned())));
            assert_eq!(said.len(), 1, "{body}: {said:?}");
            assert!(
                said[0].starts_with(&format!("{FILE} stands beside")),
                "{body}: {said:?}"
            );
        }
    }

    #[test]
    fn the_one_file_alone_must_read_as_a_list() {
        for (body, why) in [
            ("{", "isn't a list"),
            (r#"{"test": "vm-old"}"#, "isn't a list"),
        ] {
            let said = wrong(&read(&[NOTE]), Some(&Ok(body.to_owned())));
            assert_eq!(said, [format!("{FILE} {why} of entries")], "{body}");
        }
        let unread = Err("isn't UTF-8 text".to_owned());
        assert_eq!(
            wrong(&read(&[]), Some(&unread)),
            [format!("{FILE} isn't UTF-8 text")],
            "the one file that didn't read wasn't named with why"
        );
    }
}
