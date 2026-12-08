//! A survey narrowed to some folders: the config with only the sources
//! that could offer something there, so a clear or a look at a few trees
//! starts in seconds rather than after a walk of everything.

use crate::config::{Config, Source};
use std::fs;
use std::path::PathBuf;

/// The config with only the sources that could offer something inside
/// one of `folders`: those lying inside one, or holding one. A clear
/// surveys only these, so it starts in seconds rather than after a walk
/// of everything. A source that offers from no folder of its own stays.
pub fn within(config: &Config, folders: &[PathBuf]) -> Config {
    let touches = |source: &Source| {
        let paths = source.under();
        paths.is_empty()
            || paths.iter().any(|path| {
                let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
                folders
                    .iter()
                    .any(|folder| folder.starts_with(&path) || path.starts_with(folder))
            })
    };
    let mut scoped = config.clone();
    scoped.sources.retain(|_, source| touches(source));
    scoped
}

/// The config with only the sources that could offer something lying
/// inside one of `folders`: those `within` keeps that walk roots for
/// builds or list a store's roots, and, of those offering from a folder of
/// their own, as a cache or a temp folder does, only one lying wholly
/// inside one. A tree's end surveys only these, walked within the tree.
pub fn inside(config: &Config, folders: &[PathBuf]) -> Config {
    let mut scoped = within(config, folders);
    scoped.sources.retain(|_, source| match source {
        Source::Cargo { .. }
        | Source::Installs { .. }
        | Source::StoreRoots { .. }
        | Source::Finished { .. } => true,
        _ => source.under().iter().all(|path| {
            let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
            folders.iter().any(|folder| path.starts_with(folder))
        }),
    });
    scoped
}
