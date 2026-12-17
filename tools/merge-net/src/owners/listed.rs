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
/// from the root, or in its own lines. Nothing where it reads a list
/// from a file `read` doesn't give, so a list that went unread names
/// no test's folders as though it were empty.
pub fn folders(
    flake: &str,
    read: impl Fn(&str) -> Option<String>,
) -> Option<BTreeMap<String, String>> {
    let mut system = None;
    let mut found = BTreeMap::new();
    for line in flake.lines().map(str::trim) {
        if let Some((name, file)) = beside(line) {
            let list = read(file)?;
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
    Some(found)
}

/// The module system `line` gives a list for and the file beside the
/// flake it reads the list from, as `homeModules = import
/// ./home-modules.nix {`, or nothing where it reads none.
fn beside(line: &str) -> Option<(&str, &str)> {
    let (name, rest) = line.split_once(" = import ./")?;
    let file = rest.split([' ', ';']).next()?;
    let nix = Path::new(file).extension().is_some_and(|it| it == "nix");
    (name.ends_with("Modules") && nix).then_some((name, file))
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

    /// The same lists, each read from a file beside the flake.
    const BESIDE: &str = "
      homeModules = import ./home-modules.nix {
        inherit
          self
          moduleFrom
          ;
      };
      nixosModules = import ./nixos-modules.nix { inherit self moduleFrom; };
      lib.nodeStartsWrittenIn = ./modules/gcp-node/node-starts.sh;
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
        let folders = folders(WITHIN, |_| None).expect("a flake that reads no file went unread");
        assert_eq!(folders["darwinModules.zsh"], "modules/zsh");
        assert_eq!(folders["homeModules.zsh"], "modules/zsh");
        assert_eq!(folders["darwinModules.fonts"], "modules/fonts");
        assert_eq!(folders["darwinModules.graphical"], "roles/graphical");
        assert_eq!(folders["homeModules.base"], "roles/base");
        assert_eq!(folders.len(), 5, "checks.nix is no module: {folders:?}");
    }

    #[test]
    fn a_list_the_flake_reads_from_beside_it_names_its_folders() {
        let folders = folders(BESIDE, lists).expect("the lists were given and went unread");
        let named: Vec<(&str, &str)> = folders
            .iter()
            .map(|(name, folder)| (name.as_str(), folder.as_str()))
            .collect();
        assert_eq!(
            named,
            [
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
            "what the flake hands a list's file, a value a line gives its module and a \
             path the flake names after the lists are no modules"
        );
    }

    #[test]
    fn a_list_that_cant_be_read_leaves_the_folders_unsaid() {
        let only_home = |file: &str| lists(file).filter(|_| file == "home-modules.nix");
        assert_eq!(
            folders(BESIDE, only_home),
            None,
            "a list that went unread was taken as listing nothing"
        );
    }
}
