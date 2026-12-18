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
{
  config,
  lib,
  pkgs,
  ...
}:
let
  doors = config.jitsusama.pi.fenceDoors;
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
in
{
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

  config = lib.mkIf (doors != { }) {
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
  };
}
