//! Where each module, role or hardware lives, by its module system and
//! name (`nixosModules.slices`), read from the lists the flake gives them
//! in. Since 17 December each list is a file beside `flake.nix`, which
//! reads it (`homeModules = import ./home-modules.nix {`), so a module
//! listed reaches only the checks that read its list; until then each
//! was lines of `flake.nix` itself, and a head cut before then is still
//! asked of, so both are read.

use std::collections::BTreeMap;
use std::path::Path;

/// The folder each module, role or hardware lives in, by its module
/// system and name, as `flake`, the text of `flake.nix`, lists them:
/// in a file it reads from beside it, which `read` gives by its path
/// from the root, or in its own lines. A list in a file `read` doesn't
/// give places none of its modules, so each test naming one is named
/// for any change (`owned`), too often rather than never: a line of
/// the flake Nix never evaluates, as one after a `#` further along it,
/// can ask for a file that isn't there.
pub fn folders(flake: &str, read: impl Fn(&str) -> Option<String>) -> BTreeMap<String, String> {
    let mut system = None;
    let mut found = BTreeMap::new();
    for line in flake.lines().map(str::trim) {
        if let Some((name, file)) = beside(line) {
            let list = read(file).unwrap_or_default();
            found.extend(list.lines().filter_map(|line| listed(name, line.trim())));
            // What the flake hands the file is no line of the list.
            system = None;
        } else if let Some(name) = line.strip_suffix(" = {")
            && name.ends_with("Modules")
        {
            system = Some(name);
        } else if let Some(system) = system {
            found.extend(listed(system, line));
        }
    }
    found
}

/// Which of the files the owners are read from `read` doesn't give,
/// each by its path from the root, so `needs` says which it lacked:
/// `checks.nix`, `flake.nix` and each list the flake reads from beside
/// it.
pub fn unread(read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let flake = read("flake.nix").unwrap_or_default();
    let lists = flake.lines().filter_map(|line| beside(line.trim()));
    ["checks.nix", "flake.nix"]
        .into_iter()
        .chain(lists.map(|(_, file)| file))
        .filter(|file| read(file).is_none())
        .map(str::to_owned)
        .collect()
}

/// The module system `line` gives a list for and the file beside the
/// flake it reads the list from, as `homeModules = import
/// ./home-modules.nix {`, or nothing where it reads none: a line that
/// is a comment reads no file, and a file is beside the flake only by
/// its bare name, so no line sends the reading into a folder or out of
/// the checkout.
fn beside(line: &str) -> Option<(&str, &str)> {
    let (name, rest) = line.split_once(" = import ./")?;
    let file = rest.split([' ', ';']).next()?;
    let nix = Path::new(file).extension().is_some_and(|it| it == "nix");
    let read = !name.starts_with('#') && !file.contains('/');
    (read && name.ends_with("Modules") && nix).then_some((name, file))
}

/// What `line` of the list for `system` lists, by `system` and its name,
/// and the folder it lives in, or nothing where it lists no file under
/// `modules/`, `roles/` or `hardware/`.
fn listed(system: &str, line: &str) -> Option<(String, String)> {
    let (name, rest) = line.split_once(" = ")?;
    let path = rest.trim_start_matches("moduleFrom ").strip_prefix("./")?;
    let mut parts = path.split('/');
    match (parts.next(), parts.next()) {
        (Some(kind @ ("modules" | "roles" | "hardware")), Some(folder)) => {
            Some((format!("{system}.{name}"), format!("{kind}/{folder}")))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list as each stood in `flake.nix` until 17 December.
    const WITHIN: &str = "
      homeModules = {
        zsh = ./modules/zsh/home.nix;
        base = moduleFrom ./roles/base/home.nix { inherit (self) homeModules; };
      };
      darwinModules = {
        fonts = ./modules/fonts/system.nix;
        graphical = moduleFrom ./roles/graphical/darwin.nix {
          inherit (self) darwinModules homeModules;
        };
        zsh = ./modules/zsh/system.nix;
      };
      checks = import ./checks.nix;
    ";

    /// The same lists, each read from a file beside the flake, after one
    /// still in the flake's own lines.
    const BESIDE: &str = "
      darwinModules = {
        fonts = ./modules/fonts/system.nix;
      };
      homeModules = import ./home-modules.nix {
        inherit
          self
          moduleFrom
          ;
      };
      nixosModules = import ./nixos-modules.nix { inherit self moduleFrom; };
      lib.nodeStartsWrittenIn = ./modules/gcp-node/node-starts.sh;
      # darwinModules = import ./darwin-modules.nix { inherit self; };
      otherModules = import ./../elsewhere/other-modules.nix { };
      checks = import ./checks.nix;
    ";

    const HOME: &str = "
    { self, moduleFrom }:
    {
      slices = ./modules/slices/home.nix;
      base = moduleFrom ./roles/base/home.nix { inherit (self) homeModules; };
    }
    ";

    const NIXOS: &str = "
    { self, moduleFrom }:
    {
      graphical = moduleFrom ./roles/graphical/nixos.nix {
        inherit (self) nixosModules;
      };
      memory = ./modules/memory/nixos.nix;
      mycelium-built-from = moduleFrom ./modules/mycelium-built-from/nixos.nix {
        commit = self.rev or null;
      };
      slices = ./modules/slices/nixos.nix;
      dell-xps-14-da14260 = ./hardware/dell-xps-14-da14260/nixos.nix;
    }
    ";

    fn lists(file: &str) -> Option<String> {
        match file {
            "home-modules.nix" => Some(HOME.to_owned()),
            "nixos-modules.nix" => Some(NIXOS.to_owned()),
            _ => None,
        }
    }

    #[test]
    fn the_flake_names_each_folder_by_its_module_system() {
        let folders = folders(WITHIN, |_| None);
        assert_eq!(folders["darwinModules.zsh"], "modules/zsh");
        assert_eq!(folders["homeModules.zsh"], "modules/zsh");
        assert_eq!(folders["darwinModules.fonts"], "modules/fonts");
        assert_eq!(folders["darwinModules.graphical"], "roles/graphical");
        assert_eq!(folders["homeModules.base"], "roles/base");
        assert_eq!(folders.len(), 5, "checks.nix is no module: {folders:?}");
    }

    #[test]
    fn a_list_the_flake_reads_from_beside_it_names_its_folders() {
        let folders = folders(BESIDE, lists);
        let named: Vec<(&str, &str)> = folders
            .iter()
            .map(|(name, folder)| (name.as_str(), folder.as_str()))
            .collect();
        assert_eq!(
            named,
            [
                ("darwinModules.fonts", "modules/fonts"),
                ("homeModules.base", "roles/base"),
                ("homeModules.slices", "modules/slices"),
                (
                    "nixosModules.dell-xps-14-da14260",
                    "hardware/dell-xps-14-da14260"
                ),
                ("nixosModules.graphical", "roles/graphical"),
                ("nixosModules.memory", "modules/memory"),
                (
                    "nixosModules.mycelium-built-from",
                    "modules/mycelium-built-from"
                ),
                ("nixosModules.slices", "modules/slices"),
            ],
            "what the flake hands a list's file, a value a line gives its module, a \
             path the flake names after the lists, a list in a comment and a file \
             that isn't beside the flake are no modules"
        );
    }

    #[test]
    fn a_list_that_cant_be_read_places_none_of_its_modules() {
        let only_home = |file: &str| lists(file).filter(|_| file == "home-modules.nix");
        let folders = folders(BESIDE, only_home);
        assert!(
            folders.contains_key("homeModules.slices")
                && !folders.keys().any(|name| name.starts_with("nixosModules.")),
            "a list that went unread placed a module, or kept the one read from \
             being placed: {folders:?}"
        );
        let with_flake = |file: &str| match file {
            "flake.nix" => Some(BESIDE.to_owned()),
            _ => only_home(file),
        };
        assert_eq!(
            unread(with_flake),
            ["checks.nix", "nixos-modules.nix"],
            "the files that went unread weren't each named"
        );
    }
}
