# Where the machine sums its calls up, for the account's call transcripts
# (home.nix): its hardware's module says, since only that knows whether its
# graphics can hold the summarizer's model, about 16 GB through OpenVINO.
# With none, calls are written down but not summed up, and the model's
# 15 GB is never fetched.
#
# A machine that sums them up also makes the model's room for it, as
# root, since the account can't. The model loads only into memory that
# is free (modules/dictation's ask.rs), and on 15 December 2026 the
# laptop's free memory had reached the model's size in one hour of the
# 72 before, while the groups an account may ask for their idle cache
# held less than the model between them, however they were asked. The
# rest of the machine's cache sits in the system's groups and in none,
# which only root may ask. So a socket the machine's administrators may
# connect to starts, for each connection, the program that asks the
# whole machine for its idle cache a step at a time
# (modules/dictation/src/bin/call-transcripts/room.rs says how, and what
# it keeps from the asking). It takes nothing from whoever connects but
# the connection: the model whose room it makes is the one named here,
# so nothing an account passes reaches root. The most a connection can
# do is cost the machine its idle cache once in ten minutes: a round's
# time is kept as its first ask is made, one making runs at a time, and
# connections past systemd's limit are slowed, the socket left taking
# them. An account that connects every ten minutes costs the machine
# that cache each time and no more; the summarizer, turned back for
# another's round, asks its own groups as it did before this.
#
# The smaller model (summarizer-smaller.nix) has a socket of its own,
# whose making is sized by it. On that same day its first try on the
# laptop's daemon waited: 909 MiB was free and the groups its account
# may ask held 3,434 MiB idle, against the 6,234 MiB it loads into, with
# 28 GiB of cache on the machine. A round at the larger's socket would
# have made its room at over twice the cache it needs. The two sockets
# keep one round's time between them, so the machine still gives its
# idle cache once in ten minutes, whichever model it was for. Each
# runs one making at a time, and one of each may run together: each
# ends where its own room is free, so the two free no more than the
# larger's room and a step.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.call-transcripts;
  dictation = pkgs.callPackage ../dictation/package.nix { };
  # Kept across both services' runs, so one round's time holds the
  # next, whichever model's it was.
  state = "summarizer-room";
  # The socket named `name` that asks for the room of the model in
  # `model`, and the service each connection to it starts.
  room =
    {
      name,
      model,
      whose,
    }:
    {
      sockets.${name} = {
        description = "Asks the machine to make ${whose} room";
        wantedBy = [ "sockets.target" ];
        socketConfig = {
          # home.nix names each to the account's service.
          ListenStream = "/run/${name}.sock";
          Accept = true;
          # One making at a time: a second asker is hung up on, and asks its
          # account's own groups as on a machine with no such socket.
          MaxConnections = 1;
          # A flood of connections meets systemd's limit on polling first,
          # 150 in two seconds, which pauses the socket till they pass; its
          # limit on activations, 200, which would fail the socket until it
          # was started again, is then never reached.
          SocketMode = "0660";
          SocketGroup = "wheel";
        };
      };
      services."${name}@" = {
        description = "Makes ${whose} room out of the machine's idle cache";
        serviceConfig = {
          ExecStart = "${dictation}/bin/call-transcripts room ${model} /run/${state}/asked";
          # What it says to whoever connected is the whole of what they get,
          # and what they say is never read.
          StandardInput = "socket";
          StandardOutput = "socket";
          StandardError = "journal";
          RuntimeDirectory = state;
          RuntimeDirectoryPreserve = true;
          # A round is twice the room's steps at the most, each an ask and a
          # second's pause; one still going after this is ended.
          RuntimeMaxSec = 600;
          # The asker does the reclaim itself, behind everything else.
          Nice = 10;
          # It reads the kernel's counts and writes one file under the
          # tree of groups, as root, and needs nothing else of the machine.
          CapabilityBoundingSet = "";
          NoNewPrivileges = true;
          PrivateNetwork = true;
          PrivateTmp = true;
          ProtectHome = true;
          ProtectSystem = "strict";
          ProtectKernelModules = true;
          ProtectKernelLogs = true;
          ProtectClock = true;
          RestrictAddressFamilies = "AF_UNIX";
          RestrictNamespaces = true;
          RestrictRealtime = true;
          LockPersonality = true;
          SystemCallArchitectures = "native";
        };
      };
    };
in
{
  options.jitsusama.call-transcripts.summarizerDevice = lib.mkOption {
    type = lib.types.nullOr lib.types.str;
    default = null;
    example = "GPU";
    description = ''
      The OpenVINO device calls are summed up on, or null where none can
      run the summarizer's model, which leaves each call written down with
      no summary.
    '';
  };

  options.jitsusama.call-transcripts.summarizerModel = lib.mkOption {
    type = lib.types.path;
    default = pkgs.callPackage ./summarizer.nix { };
    defaultText = lib.literalExpression "pkgs.callPackage ./summarizer.nix { }";
    description = ''
      The folder of the summarizer's model (summarizer.nix), whose room
      the machine makes and which home.nix gives the account's service
      from here. Its size is the room's, with a gibibyte to spare. Only
      read where summarizerDevice names a device.
    '';
  };

  options.jitsusama.call-transcripts.summarizerSmallerModel = lib.mkOption {
    type = lib.types.path;
    default = pkgs.callPackage ./summarizer-smaller.nix { };
    defaultText = lib.literalExpression "pkgs.callPackage ./summarizer-smaller.nix { }";
    description = ''
      The folder of the summarizer's smaller model
      (summarizer-smaller.nix), whose room the machine makes at a socket
      of its own and which home.nix gives the account's service from
      here. Only read where summarizerDevice names a device.
    '';
  };

  config = lib.mkIf (cfg.summarizerDevice != null) {
    systemd = lib.mkMerge [
      (room {
        name = "summarizer-room";
        model = cfg.summarizerModel;
        whose = "the call summarizer's";
      })
      (room {
        name = "summarizer-room-smaller";
        model = cfg.summarizerSmallerModel;
        whose = "the call summarizer's smaller model's";
      })
    ];
  };
}
