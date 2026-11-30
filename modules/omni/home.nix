# omni, one command over every command of ours, each reached by the part
# of Omnipotus that holds it, the noun it acts on and an action
# (docs/commands.md, One Command). Its table is core's own, built in, so
# there's nothing for a machine to set yet.
{ lib, pkgs, ... }:
let
  omni = pkgs.callPackage ./package.nix { };
  # The programs reached only through omni, on its own PATH and never the
  # account's, so their bare names aren't a second way in to learn. A
  # program a timer or another program runs is run there by its store
  # path, which this doesn't touch.
  behind = [ (pkgs.callPackage ../necromass/package.nix { }) ];
in
{
  home.packages = [
    (pkgs.symlinkJoin {
      name = "omni-${omni.version}";
      paths = [ omni ];
      nativeBuildInputs = [ pkgs.makeWrapper ];
      postBuild = ''
        wrapProgram $out/bin/omni --prefix PATH : ${lib.makeBinPath behind}
      '';
      inherit (omni) meta;
    })
  ];
}
