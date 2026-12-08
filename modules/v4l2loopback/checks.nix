# The checks of v4l2loopback, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # A camera's options, read from the module's own, so what's checked is
  # what a machine setting one meets.
  camera =
    (bareNixos [ self.nixosModules.v4l2loopback ])
    .options.jitsusama.v4l2loopback.holders.type.getSubOptions
      [ ];
  # Whether a machine setting a camera's option to `value` builds, as a
  # module setting it would: a refused value throws as it's merged, which
  # tryEval sees.
  setTo =
    option: value:
    (builtins.tryEval (
      builtins.deepSeq
        (lib.evalModules {
          modules = [
            {
              options.${option} = lib.mkOption { inherit (camera.${option}) type; };
              config.${option} = value;
            }
          ];
        }).config.${option}
        true
    )).success;
  # Whether a machine naming `unit` builds.
  takes = unit: setTo "ignoreUnits" [ unit ];
  # A person's manager, a session's scope and init.scope hold everything
  # their people run, a slice holds no process of its own, and a path is
  # no unit's name.
  refused = [
    "user@1000.service"
    "session-3.scope"
    "init.scope"
    "a.slice"
    "a/b.service"
  ];
  # A relay's own service or scope, and a system service whose name only
  # starts like a person's manager.
  kept = [
    "camera.service"
    "v4l2-relayd.service"
    "run-u12.scope"
    "user-runtime-dir@1000.service"
  ];
  wronglyTaken = lib.filter takes refused;
  wronglyRefused = lib.filter (unit: !takes unit) kept;
  misread = lib.concatStringsSep "; " (
    lib.optional (wronglyTaken != [ ]) "takes ${lib.concatStringsSep ", " wronglyTaken}"
    ++ lib.optional (wronglyRefused != [ ]) "refuses ${lib.concatStringsSep ", " wronglyRefused}"
  );
  # A holders file's name is one plain name: never a path, which would
  # write elsewhere, nor hidden, which the shell and the light skip, and
  # with none of what nixpkgs leaves unescaped in its claim's tmpfiles line.
  # A camera's own name, spaces and all, and a node's name are taken.
  plainFile = file: setTo "file" file;
  filesRefused = [
    "a/b"
    ".hidden"
    "it's"
    "50%"
    "a\\b"
    "a\nb"
    ""
  ];
  filesKept = [
    "MX Brio 705 for Business"
    "camera"
    "video0"
    "a.b"
  ];
  filesWronglyTaken = lib.filter plainFile filesRefused;
  filesWronglyRefused = lib.filter (file: !plainFile file) filesKept;
  fileMisread = lib.concatStringsSep "; " (
    lib.optional (filesWronglyTaken != [ ])
      "takes ${lib.concatMapStringsSep ", " builtins.toJSON filesWronglyTaken}"
    ++
      lib.optional (filesWronglyRefused != [ ])
        "refuses ${lib.concatMapStringsSep ", " builtins.toJSON filesWronglyRefused}"
  );
  # A machine with one loopback camera, so the module makes the driver's
  # check.
  withACamera = bareNixos [
    self.nixosModules.v4l2loopback
    {
      jitsusama.v4l2loopback.holders.camera = {
        device = "/dev/video9";
        unit = "camera.service";
      };
    }
  ];
  isCurrent = withACamera.config.systemd.services.v4l2loopback-is-current;
in
# The watch is built for Linux alone, where its cameras are.
onLinux {
  # A machine naming a unit that holds everyone, a person's manager, a
  # session's scope or init.scope, never builds, nor one naming a slice or a
  # path, while a relay's own service or scope does. The watch refuses the
  # same at its start, but only this says a machine never gets that far.
  a-camera-watch-refuses-a-unit-holding-everyone =
    holds "a-camera-watch-refuses-a-unit-holding-everyone" "A camera watch's ignoreUnits ${misread}"
      (wronglyTaken == [ ] && wronglyRefused == [ ]);

  # A machine naming a loopback's holders file with a slash, a leading dot,
  # a quote, a backslash, a % or a line end, or naming it nothing, never
  # builds, while a camera's own name, spaces and all, does. Only the
  # option's type keeps such a name out, so only this shows it does.
  a-camera-watch-refuses-a-file-that-isnt-a-plain-name =
    holds "a-camera-watch-refuses-a-file-that-isnt-a-plain-name" "A holders file ${fileMisread}"
      (filesWronglyTaken == [ ] && filesWronglyRefused == [ ]);

  # The driver's check starts at a switch, at each camera's start and at
  # each start of a camera's relay, which can pass systemd's five starts in
  # ten seconds; a start refused says it failed and leaves the camera
  # unchecked. Only the unit's setting lifts the limit, and a VM's burst
  # would race the cases around it, so this shows it's there.
  v4l2loopback-is-current-starts-whenever-asked =
    holds "v4l2loopback-is-current-starts-whenever-asked"
      "The loopback driver's check keeps systemd's start limit, so a burst of starts fails it."
      ((isCurrent.unitConfig.StartLimitIntervalSec or null) == "0");

  # The camera watch's tests, which run as it builds. Over a sysfs of its
  # own, a USB camera's holder is named only while one of its streaming
  # interfaces has a nonzero alternate setting, its file is named for the
  # camera, made a plain file name, and goes when its node does or the
  # watch is stopped; a name is one printable line, a wrapper's named for
  # what it wraps, and only a system unit a process's cgroup is in is
  # ignored, never a person's own unit of the same name. While
  # it streams, it's said every ten seconds with the frames uvcvideo
  # counted over the stretch. What takes real holders is
  # vm-loopback-says-who-holds-it's.
  usb-camera-holders-follow-the-stream = pkgs.callPackage ./holders/package.nix { };

  # clippy finds nothing in the cameras' holders watcher, its tests included.
  v4l2loopback-holders-passes-clippy = passesClippy "v4l2loopback-holders-passes-clippy" (
    pkgs.callPackage ./holders/package.nix { }
  );
}
