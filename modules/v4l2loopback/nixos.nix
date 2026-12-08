# The loopback camera module, for a relay that reads a camera and hands its
# frames on through a camera other programs can open. Whichever module makes
# a loopback imports it, and takes v4l2loopback-ctl from its package, so the
# module loaded and the program making its cameras are the same build.
#
# Nothing says which program has a loopback camera open: a relay hears only
# that a reader came or went. So for each camera in holders, a service
# watches its node, and on every open and close writes the programs holding
# it to /run/camera-holders/<file> for a shell to watch, one name a line and
# empty while none does or the camera is down, and the node it is to
# .devices/<file> beside it. A camera PipeWire offers is held by PipeWire
# for whoever reads it there, so the machine daemon finds those in
# PipeWire's registry by that node. The folder lasts the boot, since a shell's
# watch on it would be lost with it.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.v4l2loopback;
  holders = pkgs.callPackage ./holders/package.nix { };
  holdersDir = "/run/camera-holders";
  # Whether the module loaded is the build its package holds (is-current.sh),
  # a unit's script rather than a command, since nothing runs it by hand.
  isCurrent = pkgs.writeShellScript "v4l2loopback-is-current" (builtins.readFile ./is-current.sh);
  cameraUnits = lib.unique (lib.mapAttrsToList (_: camera: camera.unit) cfg.holders);
in
{
  options.jitsusama.v4l2loopback = {
    package = lib.mkOption {
      type = lib.types.package;
      readOnly = true;
      # A relay stops writing while it waits for its next reader, and the
      # module would hand that reader the last frame written, the end of the
      # session before; and it keeps the frame interval Chromium asks for,
      # 10000/300000, which PipeWire misreads, so it refuses the camera to a
      # reader of at most 30 fps. Written here; each patch says why.
      default = config.boot.kernelPackages.v4l2loopback.overrideAttrs (old: {
        patches = old.patches or [ ] ++ [
          ./reader-starts-after-newest.patch
          ./rate-in-lowest-terms.patch
        ];
      });
      defaultText = lib.literalMD "the kernel's `v4l2loopback`, patched";
      description = "The module, built for the kernel, with `v4l2loopback-ctl` in its `bin`.";
    };
    holders = lib.mkOption {
      type = lib.types.attrsOf (
        lib.types.submodule (
          { name, ... }:
          {
            options = {
              file = lib.mkOption {
                # One plain name, never a path, and never hidden, since the
                # shell and the light skip a dotted one. Its claim in
                # .claimed/ is a tmpfiles line, which nixpkgs quotes with no
                # escaping and tmpfiles reads %s in, so a quote, a backslash,
                # a % or a line end would claim some other name.
                type = lib.types.strMatching "[^./'\\%\n][^/'\\%\n]*";
                default = name;
                defaultText = lib.literalMD "the camera's name in `holders`";
                example = "MX Brio 705 for Business";
                description = ''
                  The holders file's name in /run/camera-holders, which the
                  shell, the desk light and desk-facts know the camera by:
                  a USB camera's own name, where its loopback stands in for
                  it, so it reads as it did before it was shared.
                '';
              };
              device = lib.mkOption {
                type = lib.types.str;
                description = "The camera's node, or a file naming it.";
              };
              comesAndGoes = lib.mkOption {
                type = lib.types.bool;
                default = false;
                description = ''
                  Whether the camera is there only while something is
                  plugged in, as a USB camera's loopback is. Its file is
                  then removed as its service stops, rather than emptied,
                  and the shell lists it only while the file is there, as
                  it does a USB camera's; otherwise the shell lists it
                  always.
                '';
              };
              unit = lib.mkOption {
                type = lib.types.str;
                description = "The service that makes the camera, whose life this one shares.";
              };
              card = lib.mkOption {
                type = lib.types.nullOr lib.types.str;
                default = null;
                description = ''
                  The loopback's name, so a node number another camera has
                  been given since isn't taken for this one. Null for any.
                '';
              };
              sensor = lib.mkOption {
                type = lib.types.nullOr lib.types.str;
                default = null;
                example = "i2c-OVTI08F4:00";
                description = ''
                  The I2C device of the sensor the camera is relayed from, as
                  /sys/bus/i2c/devices names it, for desk-facts to say what it
                  is, which way it faces and whether it's powered, which it
                  reads without opening the camera. Null where there's none.
                '';
              };
              ignoreUnits = lib.mkOption {
                # Only a service or a scope holds processes of its own, so a
                # slice, or anything else, is refused here rather than
                # quietly leaving nobody out. A person's manager, a session's
                # scope and init.scope are refused here too, as the watch
                # refuses them, so a machine that names one never builds.
                type = lib.types.listOf (
                  lib.types.addCheck (lib.types.strMatching "[^/]+\\.(service|scope)") (
                    unit: builtins.match "(user@|session-).*|init\\.scope" unit == null
                  )
                );
                default = [ ];
                description = ''
                  System services or scopes whose processes are left out,
                  such as the relay's that fills the camera. By unit rather
                  than by name, since a program can take any name but can't
                  join a system unit; a person's own unit of the same name
                  doesn't count, nor does a slice. A person's manager
                  (user@UID.service), a session's scope and init.scope hold
                  everything their people run, so they're refused here, as
                  the watch refuses them.
                '';
              };
            };
          }
        )
      );
      default = { };
      example = lib.literalExpression ''
        {
          camera = {
            device = "/run/camera/device";
            unit = "camera.service";
            card = "Built-in Camera";
            ignoreUnits = [ "camera.service" ];
          };
        }
      '';
      description = ''
        Loopback cameras to say the holders of, each in
        /run/camera-holders/<file>.
      '';
    };
  };

  config = {
    # Only where a camera is relayed, since a module that relays a camera
    # only on some machines still imports this on all of them.
    boot.extraModulePackages = lib.mkIf (cfg.holders != { }) [ cfg.package ];
    # Each relay makes the loopback it needs, so the module makes none.
    boot.extraModprobeConfig = lib.mkIf (cfg.holders != { }) ''
      options v4l2loopback devices=0
    '';

    # The files' folder lasts the boot, so a shell watching it keeps its
    # watch however often a camera's service starts again. USB cameras'
    # holders (../usb-camera-holders) share it, so it's set by name, which
    # the two modules' settings merge on. Each loopback's file name is
    # claimed in .claimed/ from boot, whether or not its camera is there
    # yet, so a USB camera called the same, as a second camera of the model
    # a relay shares, writes beside it rather than over it.
    systemd.tmpfiles.settings = lib.mkIf (cfg.holders != { }) {
      camera-holders = {
        ${holdersDir}.d = {
          mode = "0755";
          user = "root";
          group = "root";
        };
        "${holdersDir}/.claimed".d = {
          mode = "0755";
          user = "root";
          group = "root";
        };
      }
      // lib.mapAttrs' (
        _: camera:
        lib.nameValuePair "${holdersDir}/.claimed/${camera.file}" {
          f = {
            mode = "0644";
            user = "root";
            group = "root";
          };
        }
      ) cfg.holders;
    };

    systemd.services = {
      # Its command names the package, so a switch that changes the module
      # runs it again, and says then whether the module loaded is still the
      # old one.
      v4l2loopback-is-current = lib.mkIf (cfg.holders != { }) {
        description = "Says whether the loopback cameras' module loaded is this system's";
        # It runs at boot and at a switch that changes the module, after the
        # cameras' services, since the module is loaded as they start. Each
        # start of one, its own restarts included, runs it again (below), so
        # an old build loaded after a switch is said too.
        wantedBy = [ "multi-user.target" ];
        after = cameraUnits;
        # A switch, each camera's start and a relay starting again can ask
        # for more than systemd's five starts in ten seconds, and the start
        # refused would say this failed and leave the camera unchecked; a run
        # takes milliseconds, so it may start as often as it's asked.
        startLimitIntervalSec = 0;
        path = [
          pkgs.findutils
          pkgs.kmod
        ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = "${isCurrent} ${cfg.package}";
          # A switch that restarts both this and a camera's service restarts
          # this twice in a second, the camera's start asking again while the
          # switch's run goes. The run the second restart stops is ended by
          # its TERM, which systemd counts clean for every type but a oneshot,
          # and would say this failed though the run after it passed. A TERM
          # from anything else counts clean too, a run that compared nothing
          # then reading as finished, which systemd can't tell apart; it stays
          # TERM alone, since the script's own failures are exit codes.
          SuccessExitStatus = "SIGTERM";
        };
      };
    }
    // lib.mapAttrs' (
      name: camera:
      let
        output = "${holdersDir}/${camera.file}";
        # Runs a command only once the run ended well, as a stop it was
        # asked for does, since then the unit won't start it again. A run
        # that failed is started again, and its next run begins meaning
        # what its file says (holders/src/main.rs's watch), so a read that
        # fails as it starts keeps a camera held said held; emptied here,
        # the camera would read as off from the failure until a read worked.
        # systemd gives the result in SERVICE_RESULT; $$ is a $ it leaves.
        onceEndedWell =
          command:
          lib.escapeShellArgs (
            [
              "${pkgs.runtimeShell}"
              "-c"
              ''test "$$SERVICE_RESULT" != success || exec "$$@"''
              "once-ended-well"
            ]
            ++ command
          );
      in
      lib.nameValuePair "${name}-holders" {
        description = "Says which programs have ${name} open";
        # It starts once the camera's service has made the loopback, and
        # stops and starts with it, since a start may name another one.
        bindsTo = [ camera.unit ];
        after = [ camera.unit ];
        wantedBy = [ camera.unit ];
        # A failed run's file still names whoever held the camera, so the
        # unit never gives up starting it again, which would leave that
        # said for the rest of the boot; the restarts back off instead.
        startLimitIntervalSec = 0;
        serviceConfig = {
          ExecStart = lib.escapeShellArgs (
            [ (lib.getExe holders) ]
            ++ lib.optionals (camera.card != null) [
              "--card"
              camera.card
            ]
            ++ lib.concatMap (unit: [
              "--ignore-unit"
              unit
            ]) camera.ignoreUnits
            ++ [
              camera.device
              output
            ]
          );
          # The driver check runs again each time this starts, which is
          # each time its camera's service does, its own restarts and a
          # reload's included: a oneshot that stays active isn't run again
          # by a unit wanting it. Not waited on, since the check is ordered
          # after the camera, and with root's rights whoever this runs as;
          # a check that couldn't be asked keeps the camera's start.
          ExecStartPost = [
            "-+${config.systemd.package}/bin/systemctl restart --no-block v4l2loopback-is-current.service"
          ];
          # Stopped with its camera, it may not get to say nobody itself,
          # nor take back the node it said the camera was; for a camera
          # that comes and goes, its file goes too, to say it's gone. A run
          # that failed, killed or crashed, keeps both until its next run
          # says them again, since a camera held is never said to be off.
          # One killed by a stop it was asked for, past its stop timeout,
          # keeps them too, though nothing starts it again; it says nobody
          # within milliseconds of being asked, so that's left as it is.
          ExecStopPost = [
            (onceEndedWell (
              if camera.comesAndGoes then
                [
                  "${pkgs.coreutils}/bin/rm"
                  "-f"
                  output
                ]
              else
                [
                  "${pkgs.coreutils}/bin/truncate"
                  "-s"
                  "0"
                  output
                ]
            ))
            (onceEndedWell [
              "${pkgs.coreutils}/bin/rm"
              "-f"
              "${holdersDir}/.devices/${camera.file}"
            ])
          ];
          # One that keeps failing waits longer each time, up to a minute,
          # as a USB camera's watch does.
          Restart = "on-failure";
          RestartSec = 1;
          RestartSteps = 4;
          RestartMaxDelaySec = "1min";
          # It lists every process's open files, which takes reading past
          # their owners' permissions and root's ptrace reading. Root is
          # still root, so everything else it could reach is closed off: it
          # writes only in its folder, and it can't trace, load, tune or
          # talk to anything.
          CapabilityBoundingSet = [
            "CAP_DAC_READ_SEARCH"
            "CAP_SYS_PTRACE"
          ];
          NoNewPrivileges = true;
          PrivateNetwork = true;
          PrivateTmp = true;
          ProtectSystem = "strict";
          ProtectHome = "read-only";
          ProtectKernelTunables = true;
          ProtectKernelModules = true;
          ProtectKernelLogs = true;
          ProtectControlGroups = true;
          ProtectClock = true;
          ProtectHostname = true;
          RestrictAddressFamilies = "none";
          RestrictNamespaces = true;
          RestrictRealtime = true;
          RestrictSUIDSGID = true;
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          SystemCallArchitectures = "native";
          SystemCallFilter = [
            "@system-service"
            "~@privileged @resources"
          ];
          ReadWritePaths = [ holdersDir ];
        };
      }
    ) cfg.holders;
  };
}
