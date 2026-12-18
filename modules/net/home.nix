# net reads the whole home network, every device and how they link, from
# each vendor's own source (src/main.rs says how). Its daemon reads the
# eero daemon's record and the cable modem's status pages once a minute and
# keeps $XDG_RUNTIME_DIR/net/network.json, the record every view of net
# reads (tests/network.json is its shape), and keeps a day of the figures
# that swing in $XDG_STATE_HOME/net/day.jsonl. It serves the record, a
# record a device, link, source, concern and console away, and Home's rows for
# the launcher, on its socket in the runtime folder, in the daemon interface every daemon speaks
# (docs/daemons.md), so a page or the launcher watches what moves rather
# than reading the file. It listens on nothing else, and its rounds' only
# requests are plain reads on the home network, so it's background work,
# in background.slice, behind everything Joel uses; its one kind of write,
# a Home row's act on the thermostat or the TV, is a few small HomeKit or
# remote messages, which wait on the device far more than on the CPU. Away
# from home the modem doesn't answer, and the record says so.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  net = pkgs.callPackage ./package.nix { };
  # The launcher's vocabulary, which Home's ready rows are said in; none
  # where the shell isn't imported, and then it makes no rows.
  launcher = config.jitsusama.quickshell.launcher or null;
  worded = lib.optionals (launcher != null) [
    "--words"
    (pkgs.writeText "words.json" (builtins.toJSON launcher.words))
  ];
in
{
  home.packages = [ net ];

  # So a pi session asked about the house reads and works it through net,
  # as the launcher's Home does, and keeps the door's unlocking the
  # person's.
  home.file.".pi/agent/skills/home/SKILL.md".source = ./SKILL.md;

  systemd.user.services.net = {
    Unit = {
      Description = "Keeps the whole home network's record for net's views";
      After = [
        "network-online.target"
        # Its socket is systemd's, handed to it as it starts.
        "net.socket"
      ];
      Requires = [ "net.socket" ];
      # Restarted after a switch reloads the units, it comes back as the
      # new one.
      X-SwitchMethod = "restart";
    };
    Service = {
      Slice = "background.slice";
      # Run by its name, so ps -ef reads net rather than a store path
      # (docs/daemons.md, Shown).
      ExecStart = lib.concatStringsSep " " (
        [
          "@${lib.getExe net}"
          "net"
          "daemon"
        ]
        ++ worded
      );
      Restart = "on-failure";
      RestartSec = 60;
    };
    Install.WantedBy = [ "default.target" ];
  };

  # Its socket, held by systemd whether or not the daemon runs, so a page
  # asking while it starts, or starts again, waits on it rather than
  # finding no socket; asking starts it, should it have stopped.
  systemd.user.sockets.net = {
    Unit.Description = "Where the shell and the sites ask net's daemon";
    Socket = {
      ListenStream = "%t/daemons/net.sock";
      SocketMode = "0600";
      DirectoryMode = "0700";
    };
    Install.WantedBy = [ "sockets.target" ];
  };
}
