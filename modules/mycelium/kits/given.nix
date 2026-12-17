# The kit each of a machine's nodes is given, and by what path. A realm's
# kit is one folder in the store; a node is given it either by that folder
# or, where the system lays one, by a link to it that only root repoints.
# It changes only when what a kit is built as, or where a node finds it,
# does, apart from which tools a realm's kit holds (../home.nix's `shared`).
{
  config,
  lib,
  pkgs,
  osConfig,
  # When the kits' sources were made (../home.nix's `kitMade`), or null.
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
  # the system links by its `environment.pathsToLink` (../system.nix).
  under = "share/mycelium";
  # Whether the system lays the account's packages where only root
  # writes, the links among them: a system told to link its accounts'
  # packages, which a home that can't ask its system never counts on.
  # A Mac's is one as a Linux machine's is: nix-darwin lays an account's
  # packages by the same list, and the way to them there, read on a Mac
  # on 2026-12-16, is /etc, a link of root's to /private/etc, then
  # folders of root's that no other writes down to a link of root's
  # through /etc/static into the store.
  linked =
    (osConfig.home-manager.useUserPackages or false)
    && lib.elem "/${under}" (osConfig.environment.pathsToLink or [ ]);
  # The folder the system lays what a home puts under `under` at, every
  # folder and link on its way root's alone, or null where it lays none.
  laid = if linked then "/etc/profiles/per-user/${config.home.username}/${under}" else null;
  # The path the system lays a realm's link at, as the node asks of a
  # kit's way before it carries it.
  link = realm: "${laid}/kits/${realm}";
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
  inherit laid packages;
  # The words that give a realm's node its kit, none for a realm with no
  # tools. A session a node holds is told its kit by the path the node
  # was given, and no switch starts a Linux node again (../units.nix), so a
  # node given the folder holds its sessions to the tools of the day it
  # started. Given the link, which the switch repoints and no word of the
  # node names a version by, what it holds finds the kit laid since. A
  # run and the machine's record keep the folder the node checked as it
  # started. A Mac's node is started again by any switch that moves a
  # word of it, and the kit's folder moves with every tool in it, the
  # command core builds among them: given the folder, a Mac's node
  # started again at each switch that brought a change to that command,
  # though its own build was another and hadn't moved.
  args =
    realm:
    lib.optionals (folders ? ${realm}) [
      "--kit"
      (if linked then link realm else "${folders.${realm}}")
    ];
  # The link a node whose WORDS name its kit by one is given it by, or
  # null for a node given a folder or no kit. No word of such a node
  # names the folder it checked as it started, which its runs and its
  # record go on naming whatever the link leads to since, so its service
  # roots that folder as the node starts (../units.nix, roots-its-kit.sh).
  # The root names what the link leads to then and no package of this
  # generation: a file naming the links' package would move with every
  # kit, and the step that roots it with it, a word of the node's unit.
  followed =
    words:
    if !linked then
      null
    else
      lib.findFirst (path: lib.elem path words) null (map link (lib.attrNames folders));
}
