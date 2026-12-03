# The checks of elsewhere, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  compilesForMacos,
  holds,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
{
  # clippy finds nothing in elsewhere, its tests included. It's held on
  # every system, since elsewhere runs on Macs too, and a Mac's cargo
  # clippy, run without core's lints, passed what Linux's check refused.
  elsewhere-passes-clippy = passesClippy "elsewhere-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
// onLinux {
  # clippy reads elsewhere, its tests included, as macOS would compile it,
  # from Linux, where every merge's checks build: a lint that only a Mac's
  # code trips fails the gate with no Mac to ask.
  elsewhere-compiles-for-macos = compilesForMacos "elsewhere-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );

  # elsewhere's tests run as it builds, against a stand-in realm: a job's
  # placement prefers the machines already holding its quest, a job
  # mycelium places far goes by the quest's handover and mycelium's run,
  # never ssh or rsync, starts in the quest's scratch and runs in a copy
  # of its tracked files alone, those under a folder a share keeps home
  # included, made within it as a far strict fence allows, after its kind's
  # setup, and brings back what the kind names as plain files within the
  # job's folder;
  # the far job's code is its own, and a bring-back that falls short says
  # whether another try can help; a job placed here, on a machine it may
  # not send to or with no quest named stays, unless --there; one placed
  # on a machine it may send to that can't be sent, or that mycelium
  # doesn't run far, ends saying why and is never made here; a program its
  # kind doesn't allow is refused before anything runs. The far line runs
  # under dash, the strictest sh a far machine may have.
  elsewhere-goes-where-mycelium-places-it = pkgs.callPackage ./package.nix { };

  # The machines and kinds a machine repository declares reach elsewhere's
  # settings in the words the program reads, an account that declares
  # none still has it on its path, sending nothing, and a scratch elsewhere
  # would refuse fails the build.
  elsewhere-reads-what-a-machine-declares =
    let
      declared = account (bareNixos [
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.elsewhere ];
            jitsusama.elsewhere = {
              machines = [ "far" ];
              kinds.model-check = {
                programs = [ "tla-rs" ];
                setup = "PATH=/far/bin:$PATH";
                bringsBack = [ "states" ];
                needs = [ "system=darwin" ];
                lasts = "30m";
              };
              kinds.lint.programs = [ "cargo" ];
            };
          };
        }
      ]);
      none = account (bareNixos [
        { home-manager.users.someone.imports = [ self.homeModules.elsewhere ]; }
      ]);
      scratched =
        scratch:
        account (bareNixos [
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.elsewhere ];
              jitsusama.elsewhere.scratch = scratch;
            };
          }
        ]);
      apart = account (bareNixos [
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.elsewhere ];
            jitsusama.elsewhere.realm = "apart";
          };
        }
      ]);
      taken = scratch: (builtins.tryEval (read (scratched scratch)).scratch).success;
      read = machine: builtins.fromJSON machine.xdg.configFile."elsewhere/settings.json".text;
      settings = read declared;
      check = settings.kinds.model-check;
    in
    holds "elsewhere-reads-what-a-machine-declares"
      "A machine's declared machines or kinds don't reach elsewhere's settings as it reads them, an account declaring none sends somewhere or lacks the program, the ledgers it reads aren't where mycelium keeps the realm's, or a scratch elsewhere refuses builds."
      (
        settings.machines == [ "far" ]
        && settings.scratch == ".elsewhere-runs"
        && check.programs == [ "tla-rs" ]
        && check.copies == "folder"
        && check.brings_back == [ "states" ]
        && check.needs == [ "system=darwin" ]
        && check.lasts == "30m"
        && settings.kinds.lint.needs == [ ]
        && settings.kinds.lint.lasts == null
        && pkgs.lib.hasPrefix "PATH=/far/bin" check.setup
        && (read none).machines == [ ]
        && (read none).kinds == { }
        && pkgs.lib.hasSuffix "/.local/state/mycelium/shared" (read none).ledgers
        && pkgs.lib.hasSuffix "/.local/state/mycelium/apart/shared" (read apart).ledgers
        && pkgs.lib.any (package: package.pname or "" == "elsewhere") none.home.packages
        && pkgs.lib.all taken [
          ".runs"
          "..."
          "..x"
        ]
        && !pkgs.lib.any taken [
          "runs"
          "handover"
          "."
          ".."
          ".a/b"
          "../x"
          "..x/y"
        ]
      );
}
