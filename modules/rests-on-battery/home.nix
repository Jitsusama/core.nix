# Timed work that isn't the person's own rests while the machine is on
# battery, since a battery is the person's. A machine names the units:
#
#   jitsusama.rests-on-battery.units = {
#     tidy = { };
#     repack = {
#       longestHours = 72;
#       ran = "%S/night-shift/repack.done";
#     };
#   };
#
# and each one's service is given a drop-in beside its unit, wherever the
# unit comes from: this account's own, the machine's, or one a program
# writes into the account's units. A unit naming no `longestHours` gets
# systemd's own ConditionACPower=true, which costs nothing: a run that
# falls due off the charger is skipped, not failed, and its timer keeps
# its beat, counting from the tick it skipped (systemd's timer.c takes the
# later of the unit's last start and the timer's last tick). One naming
# `longestHours` is asked by a look before each start instead
# (rests-on-battery.sh), which lets it run off the charger once it has
# rested that long, on a battery over half, or over the charge it names
# as `overCharge`.
#
# The condition is the service's, so it skips every start off the charger,
# one by hand or by another unit as much as its timer's. A unit something
# starts and then waits on is never named here: its own program says when
# it may rest.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama.rests-on-battery) units;
  look = pkgs.writeShellApplication {
    name = "rests-on-battery";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.systemd
    ];
    text = builtins.readFile ./rests-on-battery.sh;
  };
  # The file whose age says how long a unit has rested: the one it names,
  # or one the look keeps for it and touches at each run it lets go. %N
  # is the unit's name as systemd has it, so each instance of a template
  # named `tidy@` keeps a file, and is told of, by its own name.
  asked = unit: if unit.ran != null then "--ran ${unit.ran}" else "--let-go %S/rests-on-battery/%N";
  # A name ending as a unit's kind does names no service, so its drop-in
  # would lie beside nothing.
  kinds = [
    ".automount"
    ".device"
    ".mount"
    ".path"
    ".scope"
    ".service"
    ".slice"
    ".socket"
    ".swap"
    ".target"
    ".timer"
  ];
  dropIn =
    unit:
    if unit.longestHours == null then
      ''
        # Rests off the charger (jitsusama.rests-on-battery.units).
        [Unit]
        ConditionACPower=true
      ''
    else
      ''
        # Rests off the charger, ${toString unit.longestHours} hours at most
        # (jitsusama.rests-on-battery.units).
        [Service]
        ExecCondition=${lib.getExe look} %N ${
          toString (unit.longestHours * 3600)
        } ${asked unit}${charge unit}
      '';
  # The charge a unit names, as the look's last word; one naming none
  # says none, and the look takes half.
  charge = unit: lib.optionalString (unit.overCharge != null) " ${toString unit.overCharge}";
in
{
  options.jitsusama.rests-on-battery.units = lib.mkOption {
    description = ''
      The timed units that rest while the machine is off the charger, each
      by the name of the service its timer starts, without `.service`.

      What a skipped run costs: it is never made up. The timer keeps its
      beat, so the first run is the first that falls due on the charger,
      and whatever the unit keeps fresh is by then as old as the time off
      the charger, plus one beat. A timer set `Persistent` catches up on
      nothing either, since the tick was made and its start skipped. A
      start by hand off the charger is skipped too, in silence but for
      `systemctl status`, so name only work nobody asks for and waits on.
      A machine with no battery is always on its charger.

      Only a unit of the account's own manager rests: a name no such
      service has, a misspelt one or the machine's own unit, is given a
      drop-in nothing reads, and nothing says so here, so a machine's
      check holds the names to its timers.
    '';
    example = {
      tidy = { };
      repack.longestHours = 72;
    };
    default = { };
    type = lib.types.attrsOf (
      lib.types.submodule {
        options = {
          longestHours = lib.mkOption {
            description = ''
              How long the unit rests off the charger at most, in hours, for
              one whose work must not wait for as long as a laptop is
              opened only on battery. Once it has rested this long, the
              next run due on a battery over `overCharge` goes, and it
              rests the same again; at that charge or under it waits for
              the charger whatever its rest. Null rests it for as long as
              the machine is off the charger.
            '';
            type = lib.types.nullOr lib.types.ints.positive;
            default = null;
            example = 72;
          };
          ran = lib.mkOption {
            description = ''
              A file the unit's own program writes as a run of its work
              ends well, for a unit whose start can end well having done
              nothing; systemd's specifiers are read, so `%S` is the
              account's state folder. The rest is then counted from that
              file's time, and every run due past it goes until the file
              is written again. Null counts from the last run the look
              let go, on the charger or off it, whatever that run did,
              in a file the look keeps in the account's state folder; a
              unit that may not write there is never seen to have run.
              It means nothing without `longestHours`.
            '';
            type = lib.types.nullOr (lib.types.strMatching "[^[:space:]\"'\\;]+");
            default = null;
            example = "%S/night-shift/repack.done";
          };
          overCharge = lib.mkOption {
            description = ''
              The charge, in percent, the machine's batteries must be over
              between them for a run past `longestHours` to go off the
              charger. Null is half, the look's own, for work heavy
              enough to wait for the charger on a battery running low. 0
              lets it go at any charge, a battery read as empty among
              them, for a light unit other work depends on, which a floor
              would stop for as long as a low battery is all the machine
              has. A unit counting from `ran` whose work keeps failing
              starts at every beat while the charge allows, so at 0 it
              does until the battery is spent. It means nothing without
              `longestHours`.
            '';
            type = lib.types.nullOr (lib.types.ints.between 0 99);
            default = null;
            example = 0;
          };
        };
      }
    );
  };

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    assertions =
      lib.mapAttrsToList (name: unit: {
        assertion = unit.ran == null || unit.longestHours != null;
        message = "rests-on-battery: ${name} names the file its runs write but no longestHours, so nothing reads it: give it longestHours or drop ran";
      }) units
      ++ lib.mapAttrsToList (name: unit: {
        assertion = unit.overCharge == null || unit.longestHours != null;
        message = "rests-on-battery: ${name} names the charge a run past its bound needs but no longestHours, so nothing reads it: give it longestHours or drop overCharge";
      }) units
      # A drop-in's folder is named for the unit, and the look is told the
      # name on a command line systemd reads.
      ++ lib.mapAttrsToList (name: _: {
        assertion =
          builtins.match "[A-Za-z0-9:_.@-]+" name != null && !lib.any (kind: lib.hasSuffix kind name) kinds;
        message = "rests-on-battery: ${name} isn't a service's name without its .service, as the timer that starts it or another unit's name is not";
      }) units;

    xdg.configFile = lib.mapAttrs' (
      name: unit:
      lib.nameValuePair "systemd/user/${name}.service.d/rests-on-battery.conf" {
        text = dropIn unit;
      }
    ) units;
  };
}
