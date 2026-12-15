# The kit each of a machine's nodes is given, and by what path. A realm's
# kit is one folder in the store; a node is given it either by that folder
# or, where the system lays one, by a link to it that only root repoints.
# It changes only when what a kit is built as, or where a node finds it,
# does, apart from which tools a realm's kit holds (home.nix's `shared`).
{
  config,
  lib,
  pkgs,
  osConfig,
  isLinux,
  # When the kits' sources were made (home.nix's `kitMade`), or null.
  made,
  # The tools of each realm's kit, by realm.
  tools,
}:
let
  # A realm's kit as one folder, its `bin` the node puts first on the path
  # of each session and run it starts, after the login profile, so no
  # start-up file hides a tool. Its store path names its version, which
  # each machine record carries. A realm with no tools has none.
  folders = lib.mapAttrs (
    realm: paths:
    pkgs.buildEnv {
      name = "mycelium-kit-${realm}";
      inherit paths;
      pathsToLink = [ "/bin" ];
      postBuild = lib.optionalString (made != null) ''
        echo ${toString made} > $out/made
      '';
    }
  ) (lib.filterAttrs (_: paths: paths != [ ]) tools);
  # Where the links to the kits lie among the account's packages, which
  # the system links by its `environment.pathsToLink` (nixos.nix).
  under = "share/mycelium";
  # Whether the system lays the account's packages where only root
  # writes, the links among them: a Linux system told to link its
  # accounts' packages, which a home that can't ask its system never
  # counts on. A Mac's node is given the folder: nothing here has read
  # how its /etc is walked, and a kit refused is a kit no session finds.
  linked =
    isLinux
    && (osConfig.home-manager.useUserPackages or false)
    && lib.elem "/${under}" (osConfig.environment.pathsToLink or [ ]);
  # The path the system lays a realm's link at, every folder and link on
  # its way root's alone, as the node asks of a kit's way before it
  # carries it.
  link = realm: "/etc/profiles/per-user/${config.home.username}/${under}/kits/${realm}";
  # The links, one for each kit, as a package of the account's where the
  # system lays them.
  packages = lib.optional (linked && folders != { }) (
    pkgs.linkFarm "mycelium-kits" (
      lib.mapAttrsToList (realm: folder: {
        name = "${under}/kits/${realm}";
        path = folder;
      }) folders
    )
  );
in
{
  inherit packages;
  # The words that give a realm's node its kit, none for a realm with no
  # tools. A session a node holds is told its kit by the path the node
  # was given, and no switch starts a Linux node again (units.nix), so a
  # node given the folder holds its sessions to the tools of the day it
  # started. Given the link, which the switch repoints and no word of the
  # node names a version by, what it holds finds the kit laid since. A
  # run and the machine's record keep the folder the node checked as it
  # started.
  args =
    realm:
    lib.optionals (folders ? ${realm}) [
      "--kit"
      (if linked then link realm else "${folders.${realm}}")
    ];
  # What a node whose WORDS name a kit by a link alone must root itself
  # as it starts (units.nix's `holds`): the links' package, which leads to
  # each kit's folder in the store, so the folder the node checked stays
  # the one its runs and record name, whatever generation the link leads
  # to since. A node whose words name no link roots nothing more.
  behind =
    words:
    lib.optionals (lib.any (realm: lib.elem (link realm) words) (lib.attrNames folders)) (
      map (links: "${links}") packages
    );
}
