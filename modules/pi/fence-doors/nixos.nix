# The doors a machine lays into pi's agent fence, said once for the whole
# machine: each a name a fenced command finds in its emptied runtime
# folder and the folder under /run, root's own, where a unit of root's
# keeps a relay's socket (harness/lib/internal/fence/fence-doors.ts says
# what a door is, and fence-machine-doors.ts how the file is weighed).
#
# The harness reads them from one file, /etc/pi-sandbox/fence-doors.json,
# and a file has one writer: until 18 December 2026 the one module that
# laid a door wrote the file itself, so a second door on the same machine
# was two definitions of one file, which no build takes. Here each module
# that keeps a relay names its own door, the module system merges them,
# and the file is written from them all.
#
# It is written only where a door is named, so a machine with none has
# no file, as before, and one whose doors are written by something else
# keeps that writer. The harness refuses the whole file for one entry it
# can't take and lays no door at all, saying so only in a session's own
# log, so what it would refuse by the shape of a name or a folder is
# refused here first, at the build. That is not all it refuses: a name
# the fence lays or keeps out itself, and a folder that holds a socket
# it keeps out, are the harness's alone to say, since a second list of
# them here would be one that falls behind, and whether a folder is
# there and root's alone is the machine's to keep and the harness's to
# weigh, each time a fence is laid.
#
# The names of the person's own runtime folder a machine lets through the
# fence, a daemon's socket that the person's account keeps there, are
# written the same way, from each module that keeps such a daemon, as
# /etc/pi-sandbox/fence-through.json
# (harness/lib/internal/fence/fence-machine-through.ts weighs it). Laid
# by the module that keeps the daemon, a name comes in the same system
# as the daemon that judges its callers, never ahead of it.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  doors = config.jitsusama.pi.fenceDoors;
  through = lib.unique (lib.sort lib.lessThan config.jitsusama.pi.fenceThrough);
  # A door's name as the harness takes one: one path part, begun by a
  # letter or a digit.
  named = name: builtins.match "[A-Za-z0-9][A-Za-z0-9._-]{0,63}" name != null;
  # A folder as the harness takes one by its words: absolute and in its
  # plainest form under /run, with no comma, which landrun splits a rule
  # at, and in no account's runtime folder, where an account's own
  # command could put a socket.
  plain =
    folder:
    builtins.match "/run(/[A-Za-z0-9_+@-][A-Za-z0-9._+@-]*)+" folder != null
    && builtins.match "/run/user(/.*)?" folder == null;
  # A name within the runtime folder as the harness takes one: parts
  # joined by single slashes, each begun by a letter or a digit, so
  # never absolute, never `..` and never hidden. Each part's shape is
  # read from the harness's own line for it, so the two can't part, and
  # a harness that words the line otherwise fails the build here.
  part =
    let
      line = lib.findFirst (lib.hasPrefix "const PART = /^") null (
        lib.splitString "\n" (
          builtins.readFile ../../../harness/lib/internal/fence/fence-machine-through.ts
        )
      );
      shape = if line == null then null else builtins.match "const PART = /\\^(.*)\\$/u;" line;
    in
    if shape == null then
      throw "fence-machine-through.ts no longer says a part's shape as `const PART = /^...$/u;`"
    else
      builtins.head shape;
  within = name: lib.all (one: builtins.match part one != null) (lib.splitString "/" name);
in
{
  options.jitsusama.pi.fenceThrough = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "daemons/net.sock" ];
    description = ''
      The names within the person's own runtime folder this machine lets
      through pi's agent fence: each a socket or a folder a daemon of the
      person's account keeps there, which a fenced command then reaches.
      Each module that keeps such a daemon names its own, and they are
      written together as `/etc/pi-sandbox/fence-through.json`. Only the
      ordinary fence takes one. The fence lets a name through whole, so
      what a fenced caller may do there is the daemon's to judge.
    '';
  };

  options.jitsusama.pi.fenceDoors = lib.mkOption {
    type = lib.types.attrsOf lib.types.str;
    default = { };
    example = {
      relay = "/run/relay-door";
    };
    description = ''
      The doors this machine lays into pi's agent fence: each name is where
      a fenced command finds the door in its runtime folder, and its value
      the folder under `/run`, root's and writable by root alone, where a
      relay's socket stands. Each module that keeps a relay names its own,
      and they are written together as `/etc/pi-sandbox/fence-doors.json`.
      Only the ordinary fence takes one: never a language server's, the
      strict fence or the nest. What the relay behind a door answers is
      that module's to say, and to bound.
    '';
  };

  config = lib.mkMerge [
    (lib.mkIf (through != [ ]) {
      assertions = map (name: {
        assertion = within name;
        message = "jitsusama.pi.fenceThrough holds ${builtins.toJSON name}: a name is parts joined by single slashes, each begun by a letter or a digit and of at most 64 letters, digits, dots, underscores and hyphens, or the harness refuses every name of the machine. A name the fence lays, keeps out or holds as pi's own is refused by the harness alone.";
      }) through;

      # A copy, as the doors' file is, and for the same reasons.
      environment.etc."pi-sandbox/fence-through.json" = {
        source = pkgs.writeText "fence-through.json" (builtins.toJSON { inherit through; });
        mode = "0644";
      };
    })
    (lib.mkIf (doors != { }) {
      assertions = lib.mapAttrsToList (name: folder: {
        assertion = named name && plain folder;
        message = "jitsusama.pi.fenceDoors.${builtins.toJSON name} = ${builtins.toJSON folder}: a door's name is one path part begun by a letter or a digit, and its folder a plain path under /run in no account's runtime folder, or the harness refuses every door of the machine. A name of that shape that the fence itself lays or keeps out, and a folder that holds a socket it keeps out, are refused by the harness alone.";
      }) doors;

      # A copy, mode 0644, since the harness refuses a link. Given as a
      # file and not as text, which the module system joins line after
      # line: a second writer of the file then fails the build, where two
      # texts made one file no reader takes, and every door went unsaid.
      environment.etc."pi-sandbox/fence-doors.json" = {
        source = pkgs.writeText "fence-doors.json" (builtins.toJSON { inherit doors; });
        mode = "0644";
      };
    })
  ];
}
