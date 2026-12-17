//! Which file a path names. A path's first part may name a folder Nix
//! built (a mount), which is served whole at `/<name>/`; anything else is
//! the documents sessions write. A folder answers with its `index.html`,
//! and one named without its last slash is sent to it with one, so its
//! page's relative links resolve: to the steps that found it, so the
//! place is on this host however the path was asked. Nothing outside a
//! root is reached: a `..`, a hidden name (a writer's half-made
//! `.now.XXXX`), or a link in the documents leading out of them is
//! refused, as the server before this one refused it.
//!
//! A mount is the whole of its site but for one file: its `homes.json`,
//! where the things it's home to are listed for every other site to link
//! to. Those change with the site's data, which Nix never builds, so a
//! writer of their own (Code's is the repos daemon) puts them into the
//! documents under the site's name, and a mount without its own is
//! answered with those.
//!
//! On the acting name (door.rs) only what Nix built is found: a mount's
//! own files, and nothing of the documents, a mount's homes there among
//! them, so that no document shares an origin with a page served there.

use std::path::{Path, PathBuf};

use crate::config::Config;

/// The one file a mount may be answered with from the documents.
const HOMES: &str = "homes.json";

/// What a path found.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// A file to send.
    File(PathBuf),
    /// A folder named without its last slash, sent here instead.
    Folder(String),
    /// Nothing is there.
    Missing,
    /// A path reaching out of its root, or one no file may have.
    Refused,
}

/// Finds the file `path`, a request's path without its query, names.
pub fn find(config: &Config, path: &str) -> Found {
    among(config, path, false).unwrap_or(Found::Missing)
}

/// Finds the file `path` names among what Nix built alone, as the acting
/// name serves, or none where it names anything else: a document, the
/// home, or a mount's homes kept in the documents.
pub fn find_built(config: &Config, path: &str) -> Option<Found> {
    among(config, path, true)
}

/// What `path` finds, or none where `built` says to look only in what
/// Nix built and the path leads into the documents.
fn among(config: &Config, path: &str, built: bool) -> Option<Found> {
    let Some(decoded) = decoded(path) else {
        return Some(Found::Refused);
    };
    let parts: Vec<&str> = decoded.split('/').filter(|part| !part.is_empty()).collect();
    if parts
        .iter()
        .any(|part| part.starts_with('.') || part.contains('\\') || part.contains('\0'))
    {
        return Some(Found::Refused);
    }
    let (root, rest, guarded) = match parts.split_first() {
        Some((first, rest)) if config.mounts.contains_key(*first) => {
            let mount = config.mounts[*first].as_path();
            if *rest == [HOMES] && !mount.join(HOMES).is_file() {
                (config.documents.as_path(), &parts[..], true)
            } else {
                (mount, rest, false)
            }
        }
        _ => (config.documents.as_path(), &parts[..], true),
    };
    // Only what is found in the documents is guarded, so on the acting
    // name the guarded are exactly what is never served.
    if built && guarded {
        return None;
    }
    let named: PathBuf = rest.iter().collect();
    let mut file = root.join(named);
    if file.is_dir() {
        if !decoded.ends_with('/') {
            return Some(Found::Folder(sent_to(&parts)));
        }
        file.push("index.html");
    }
    if !file.is_file() {
        return Some(Found::Missing);
    }
    // A mount is a store path Nix built, which links into other store
    // paths as it likes; only the documents, which sessions write, are
    // held to their own folder.
    if guarded && !within(&file, root) {
        return Some(Found::Refused);
    }
    Some(Found::File(file))
}

/// Where a folder found by `parts` is sent: each step escaped, under
/// one slash, and one after the last. The path as asked may open `//`,
/// which a browser reads as another host's.
fn sent_to(parts: &[&str]) -> String {
    let mut to = String::from("/");
    for part in parts {
        for byte in part.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                to.push(char::from(byte));
            } else {
                to.push('%');
                to.extend(format!("{byte:02X}").chars());
            }
        }
        to.push('/');
    }
    to
}

/// What a file is, by its name, as a browser is told it.
pub fn kind_of(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("txt") => "text/plain; charset=utf-8",
        Some("md") => "text/markdown; charset=utf-8",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn within(file: &Path, root: &Path) -> bool {
    match (file.canonicalize(), root.canonicalize()) {
        (Ok(file), Ok(root)) => file.starts_with(root),
        _ => false,
    }
}

/// A path with its percent escapes read, or none where one is broken or
/// what it spells isn't UTF-8.
fn decoded(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            let pair = bytes.get(at + 1..at + 3)?;
            let pair = std::str::from_utf8(pair).ok()?;
            out.push(u8::from_str_radix(pair, 16).ok()?);
            at += 3;
        } else {
            out.push(byte);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use super::*;

    struct Folders {
        config: Config,
        top: PathBuf,
    }

    impl Drop for Folders {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.top);
        }
    }

    fn folders(name: &str) -> Folders {
        let top =
            std::env::temp_dir().join(format!("local-sites-files-{name}-{}", std::process::id()));
        let documents = top.join("sites");
        let kit = top.join("kit");
        let code = top.join("code");
        for folder in [
            documents.join("mycelium"),
            documents.join("code"),
            kit.clone(),
            code.clone(),
        ] {
            fs::create_dir_all(folder).expect("a folder");
        }
        // A live site's homes, written beside its old record in the
        // documents, where its mount holds neither.
        fs::write(documents.join("code/homes.json"), "written").expect("its homes");
        fs::write(documents.join("code/repos.json"), "old").expect("its old record");
        fs::write(code.join("index.html"), "grove").expect("its page");
        fs::write(documents.join("mycelium/index.html"), "map").expect("a page");
        fs::write(documents.join("mycelium/.now.x1"), "half").expect("a half-made file");
        fs::write(top.join("secret"), "no").expect("a file outside");
        fs::write(kit.join("theme.css"), "roles").expect("the kit");
        let config = Config {
            listen: "127.0.0.1:8484".parse().expect("an address"),
            names: vec!["localhost".to_owned()],
            acting: None,
            documents,
            mounts: BTreeMap::from([("kit".to_owned(), kit), ("code".to_owned(), code)]),
            feeds: BTreeMap::new(),
            proof: None,
            opener: None,
        };
        Folders { config, top }
    }

    #[test]
    fn a_folder_answers_with_its_index_and_a_mount_with_its_own_file() {
        let folders = folders("index");
        let documents = &folders.config.documents;
        assert_eq!(
            find(&folders.config, "/mycelium/"),
            Found::File(documents.join("mycelium/index.html"))
        );
        assert_eq!(
            find(&folders.config, "/kit/theme.css"),
            Found::File(folders.top.join("kit/theme.css"))
        );
    }

    #[test]
    fn a_mount_without_its_homes_answers_with_the_documents_ones() {
        let folders = folders("homes");
        assert_eq!(
            find(&folders.config, "/code/homes.json"),
            Found::File(folders.config.documents.join("code/homes.json"))
        );
    }

    #[test]
    fn a_mounts_homes_in_the_documents_leading_out_are_refused() {
        // The mount's homes come from the documents, which sessions write,
        // so they're held to the documents as any other file there is.
        let folders = folders("homes-out");
        let homes = folders.config.documents.join("code/homes.json");
        fs::remove_file(&homes).expect("its homes gone");
        std::os::unix::fs::symlink(folders.top.join("secret"), homes).expect("a link");
        assert_eq!(
            find(&folders.config, "/code/homes.json"),
            Found::Refused,
            "a mount's homes reached outside the documents"
        );
    }

    #[test]
    fn a_mount_holding_its_own_homes_answers_with_them() {
        let folders = folders("own-homes");
        fs::write(folders.top.join("code/homes.json"), "built").expect("its own homes");
        assert_eq!(
            find(&folders.config, "/code/homes.json"),
            Found::File(folders.top.join("code/homes.json"))
        );
    }

    #[test]
    fn a_mount_without_any_other_file_is_missing_it() {
        let folders = folders("mount-missing");
        assert_eq!(
            find(&folders.config, "/code/repos.json"),
            Found::Missing,
            "a mount fell back to the documents for a file other than its homes"
        );
    }

    #[test]
    fn a_folder_without_its_slash_is_sent_to_it() {
        let folders = folders("slash");
        assert_eq!(
            find(&folders.config, "/mycelium"),
            Found::Folder("/mycelium/".to_owned())
        );
    }

    #[test]
    fn a_folder_is_sent_to_on_this_host_however_its_path_was_asked() {
        let folders = folders("host");
        fs::create_dir_all(folders.config.documents.join("tide pool")).expect("a folder");
        // A browser reads a place that opens `//` as another host's.
        for (asked, to) in [
            ("//mycelium", "/mycelium/"),
            ("/%2fmycelium", "/mycelium/"),
            ("//code", "/code/"),
            ("/tide%20pool", "/tide%20pool/"),
        ] {
            assert_eq!(
                find(&folders.config, asked),
                Found::Folder(to.to_owned()),
                "{asked}"
            );
        }
    }

    #[test]
    fn nothing_there_is_missing() {
        let folders = folders("missing");
        assert_eq!(find(&folders.config, "/mycelium/now.json"), Found::Missing);
    }

    #[test]
    fn a_way_out_or_a_hidden_name_is_refused() {
        let folders = folders("out");
        assert_eq!(find(&folders.config, "/../secret"), Found::Refused);
        assert_eq!(
            find(&folders.config, "/%2e%2e/secret"),
            Found::Refused,
            "escaped"
        );
        assert_eq!(find(&folders.config, "/mycelium/.now.x1"), Found::Refused);
        assert_eq!(
            find(&folders.config, "/mycelium/%zz"),
            Found::Refused,
            "a broken escape"
        );
    }

    #[test]
    fn a_link_in_the_documents_leading_out_is_refused() {
        let folders = folders("link");
        let link = folders.config.documents.join("out");
        std::os::unix::fs::symlink(folders.top.join("secret"), link).expect("a link");
        assert_eq!(find(&folders.config, "/out"), Found::Refused);
    }

    #[test]
    fn a_file_is_told_by_its_name() {
        assert_eq!(
            kind_of(Path::new("site.js")),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(kind_of(Path::new("fonts/face.woff2")), "font/woff2");
        assert_eq!(kind_of(Path::new("blob")), "application/octet-stream");
    }

    #[test]
    fn only_what_nix_built_is_found_for_the_acting_name() {
        let folders = folders("built");
        assert_eq!(
            find_built(&folders.config, "/kit/theme.css"),
            Some(Found::File(folders.top.join("kit/theme.css"))),
            "a mount's own file"
        );
        assert_eq!(
            find_built(&folders.config, "/code/"),
            Some(Found::File(folders.top.join("code/index.html"))),
            "a mount's page"
        );
        assert_eq!(
            find_built(&folders.config, "/code"),
            Some(Found::Folder("/code/".to_owned())),
            "a mount named without its slash"
        );
        assert_eq!(
            find_built(&folders.config, "/code/repos.json"),
            Some(Found::Missing),
            "what a mount doesn't hold is missing, not looked for elsewhere"
        );
        assert_eq!(
            find_built(&folders.config, "/kit/.hidden"),
            Some(Found::Refused),
            "a hidden name in a mount is refused as on any name"
        );
        for document in [
            "/",
            "/mycelium/",
            "/mycelium",
            "/mycelium/index.html",
            "/nothing",
        ] {
            assert_eq!(
                find_built(&folders.config, document),
                None,
                "{document} is the documents', which the acting name never serves"
            );
        }
        assert_eq!(
            find_built(&folders.config, "/code/homes.json"),
            None,
            "a mount's homes kept in the documents are a document too"
        );
        fs::write(folders.top.join("code/homes.json"), "built").expect("its own homes");
        assert_eq!(
            find_built(&folders.config, "/code/homes.json"),
            Some(Found::File(folders.top.join("code/homes.json"))),
            "and a mount's own homes are its own"
        );
    }
}
