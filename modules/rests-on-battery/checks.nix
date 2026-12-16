# The checks of the units that rest on battery, which checks.nix gathers
# with every other folder's; its opening comment says what each kind of
# check proves. That a run due off the charger is skipped and its timer
# keeps its beat is systemd's own, read on a laptop off its charger.
{
  bareNixos,
  exampleLaptop,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
onLinux {
  # The look a unit with a bound is asked by lets it start on the charger,
  # and off it only once it has rested its bound on batteries over half
  # between them, or over the charge it is given, a device's own left
  # out; a start let go rests the bound again, or by the unit's own file
  # every start goes until the unit writes it; and a look that can't tell
  # lets the start go, naming the
  # unit: asked wrongly, told nothing of the power, reading no battery
  # past its bound, or kept from its file (rests-on-battery-check.sh, a
  # stand-in saying where the power comes from).
  a-resting-unit-starts-past-its-bound =
    pkgs.runCommandLocal "a-resting-unit-starts-past-its-bound" { }
      ''
        ${pkgs.bash}/bin/bash ${./rests-on-battery-check.sh} ${./rests-on-battery.sh}
        touch $out
      '';

  # Each unit an account names gets a drop-in beside its service that
  # systemd itself reads as the condition meant: ConditionACPower for one
  # with no bound, and for one with a bound the look, asked as it reads
  # its words, of the look's own file or the unit's and of the charge
  # it needs where it names one, each line in a section systemd reads it in. An account
  # naming none gets no drop-in, a file or a charge named with no bound,
  # a timer's name and a service's whole name are each refused, a
  # template's is not, and a laptop's account can name them
  # (drop-ins-check.sh).
  a-named-unit-rests-off-the-charger =
    let
      naming =
        units:
        (bareNixos [
          self.nixosModules.workstation
          {
            home-manager.users.someone = {
              imports = [ self.homeModules.rests-on-battery ];
              jitsusama.rests-on-battery.units = units;
            };
          }
        ]).config.home-manager.users.someone.xdg.configFile;
      files = naming {
        tidy = { };
        fold.longestHours = 72;
        repack = {
          longestHours = 1;
          ran = "%S/night-shift/repack.done";
          overCharge = 0;
        };
      };
      # The module alone, with stand-ins for the two options of an
      # account's it sets, since what it writes for no unit and what it
      # refuses need no machine.
      alone =
        units:
        (lib.evalModules {
          modules = [
            self.homeModules.rests-on-battery
            {
              options.assertions = lib.mkOption { type = lib.types.listOf lib.types.unspecified; };
              options.xdg.configFile = lib.mkOption { type = lib.types.attrsOf lib.types.unspecified; };
              config._module.args = { inherit pkgs; };
              config.jitsusama.rests-on-battery.units = units;
            }
          ];
        }).config;
      refused = units: toString (lib.count (held: !held.assertion) (alone units).assertions);
      dropIn = name: "systemd/user/${name}.service.d/rests-on-battery.conf";
      isDropIn = lib.hasSuffix "/rests-on-battery.conf";
      written = lib.filter isDropIn (lib.attrNames files);
      none = lib.filter isDropIn (lib.attrNames (alone { }).xdg.configFile);
      onLaptop = exampleLaptop.config.home-manager.users.joel.jitsusama ? rests-on-battery;
    in
    pkgs.runCommandLocal "a-named-unit-rests-off-the-charger"
      {
        nativeBuildInputs = [
          pkgs.gnugrep
          pkgs.systemd
        ];
      }
      ''
        bash ${./drop-ins-check.sh} ${
          lib.escapeShellArgs [
            (lib.concatStringsSep " " written)
            (lib.concatMapStringsSep " " dropIn [
              "fold"
              "repack"
              "tidy"
            ])
            (lib.concatStringsSep " " none)
            (if onLaptop then "1" else "0")
            files.${dropIn "tidy"}.source
            files.${dropIn "fold"}.source
            files.${dropIn "repack"}.source
            (lib.concatMapStringsSep " " refused [
              { tidy.ran = "%S/tidy.done"; }
              { tidy.overCharge = 50; }
              { "tidy.timer" = { }; }
              { "tidy.service" = { }; }
              { "tidy@".longestHours = 1; }
            ])
          ]
        }
        touch $out
      '';
}
