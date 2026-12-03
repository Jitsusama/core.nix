# omni, one command over every command of ours, each reached by the part
# of Omnipotus that holds it, the noun it acts on and an action
# (docs/commands.md, One Command). Its table is core's own, built in, so
# there's nothing for a machine to set yet.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  omni = pkgs.callPackage ./package.nix { };
  behind = lib.makeBinPath config.jitsusama.omni.behind;
in
{
  # The programs reached only through omni: on its own PATH and never the
  # account's, so their bare names aren't a second way in to learn. Each
  # module that has one names it here, so omni reaches it only where that
  # module is imported; elsewhere omni says no program has its name, rather
  # than run one answering for something the machine doesn't do. A program
  # a timer or another program runs is run there by its store path, which
  # this doesn't touch.
  options.jitsusama.omni.behind = lib.mkOption {
    type = lib.types.listOf lib.types.package;
    default = [ ];
    internal = true;
    description = "Programs on omni's own PATH alone, each named by its module.";
  };

  # omni is wrapped only when something is behind it, so a machine with
  # nothing there runs the program as built, with no wrapper to read past.
  config.home.packages = [
    (
      if config.jitsusama.omni.behind == [ ] then
        omni
      else
        pkgs.symlinkJoin {
          name = "omni-${omni.version}";
          paths = [ omni ];
          nativeBuildInputs = [ pkgs.makeWrapper ];
          postBuild = ''
            wrapProgram $out/bin/omni --prefix PATH : ${behind}
          '';
          inherit (omni) meta;
        }
    )
    (pkgs.callPackage ./completion.nix { })
  ];
}
