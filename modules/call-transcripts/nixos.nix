# Where the machine sums its calls up, for the account's call transcripts
# (home.nix): its hardware's module says, since only that knows whether its
# graphics can hold the summarizer's model, some 7 GB through OpenVINO
# for the one named unless a machine names another. With none, calls
# are written down but not summed up, and the model's 6 GB is never
# fetched.
#
# The model is Gemma 4 E4B (summarizer-smaller.nix) unless the machine
# names another. The one it was first, Gemma 4 26B (summarizer.nix),
# picks the better lines and died mid-answer four loads of four on
# the XPS 14 on 15 December 2026, twice loaded into its whole measured
# room, of a fault in the graphics driver nobody has explained; that
# evening E4B summed a call up there in 82 seconds, Joel's programs
# stalled 233 millionths of a second across it. A machine that can run
# the larger names it as summarizerModel, and may name the smaller
# beside it for the calls the larger has no memory for or fails.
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
# And a room is begun, root's or the account's own, only with the
# least memory free the machine names here, one figure given to both
# programs (summarizerLeastFree says what it was measured on and what
# it costs; modules/dictation's ask.rs holds the makings to it), and
# only where the memory free and the share of the idle cache the
# machine names come to the model (summarizerIdleCounted, given both
# the same way), and only where the memory free and the file cache
# the whole machine ranks inactive cover what the load may draw
# (summarizerLoadCovered, given both the same way too). And a room's
# asks, root's or the account's own, end once they have cost what
# the user touches a wait for memory past the most the machine names
# (summarizerMostWaited, given both the same way as well).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.call-transcripts;
  dictation = pkgs.callPackage ../dictation/package.nix { };
  # Kept across the service's runs, so one round's time holds the next.
  state = "summarizer-room";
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
    default = pkgs.callPackage ./summarizer-smaller.nix { };
    defaultText = lib.literalExpression "pkgs.callPackage ./summarizer-smaller.nix { }";
    description = ''
      The folder of the summarizer's model, Gemma 4 E4B unless another
      is named (summarizer-smaller.nix), whose room the machine makes
      and which home.nix gives the account's service from here. Its
      size is the room's, with a gibibyte to spare: 6.2 GB and so a
      room of 7.1 GiB for the one named here. Only read where
      summarizerDevice names a device.
    '';
  };

  options.jitsusama.call-transcripts.summarizerSmallerModel = lib.mkOption {
    type = lib.types.nullOr lib.types.path;
    default = null;
    description = ''
      The folder of a smaller model for the calls summarizerModel's has
      no memory for or fails, or null for none. Only for a machine
      that names a larger model as summarizerModel (summarizer.nix's,
      say), beside which summarizer-smaller.nix's is the one to name
      here: a machine that names summarizerModel and none here has no
      smaller to turn to. The machine makes no room for it: it asks
      its own account's groups (barred-smaller.nix).
    '';
  };

  options.jitsusama.call-transcripts.summarizerLeastFree = lib.mkOption {
    type = lib.types.ints.unsigned;
    default = 1340;
    description = ''
      The least memory free, in MiB, with which the summarizer's room
      is begun, by root or by the account's own asks: with less, the
      making is turned back having asked for nothing, and the summary
      waits until a look, every five minutes, finds as much. Of four
      makings by hand on the XPS 14 up to 17 December 2026, the two
      begun with 630 and 682 MiB free stalled Joel's programs 17,704
      and 181,927 millionths of a second, and the two begun with 1340
      and 1707 MiB 1473 and 397; why isn't known, so the figure is the
      lesser of the two that cost him nothing, and wrong if a call's
      summary is still owed hours on with every look turned back for
      it. 0 holds no making back. home.nix gives the account's service
      the figure from here.
    '';
  };

  options.jitsusama.call-transcripts.summarizerIdleCounted = lib.mkOption {
    type = lib.types.ints.between 0 100;
    default = 80;
    description = ''
      How much of the idle cache above the floors a making of the
      summarizer's room is counted on to free, in hundredths: a room is
      begun, by root or by the account's own asks, only where the
      memory free and that share of the idle cache come to the model,
      and is otherwise turned back having asked for nothing, to be
      looked at again in five minutes. On the XPS 14 on 17 December
      2026 a making by hand begun with 1395 MiB free and 5761 MiB idle,
      where the model takes 6234, spent its asks 74 MiB short, loaded
      nothing, wrote 316 MiB to the swap and stalled Joel's programs
      11,584 millionths of a second; at four fifths it asks for
      nothing. The share is fitted to that one making: in the other
      four whose lines are kept the memory free rose by 98, 92, 80 and
      75 hundredths of the idle cache counted, so it's a margin and no
      measure, and wrong if makings it turns back would have loaded and
      cost him little, which a making by hand told 100 shows, since
      one turned back never runs. 100 counts on all of it, as before
      this. home.nix gives the account's service the figure from here.
    '';
  };

  options.jitsusama.call-transcripts.summarizerLoadCovered = lib.mkOption {
    type = lib.types.ints.unsigned;
    default = 8282;
    description = ''
      What the memory free and the file cache the whole machine ranks
      inactive must come to together, in MiB, for the summarizer's
      room to be begun, by root or by the account's own asks: with
      less, the making is turned back having asked for nothing, and
      the summary waits until a look, every five minutes, finds as
      much. The two are MemFree of /proc/meminfo and the line
      inactive_file of the memory.stat at the root of the tree of
      groups. The figure is the most a load of summarizerModel's
      default may draw: its 6234 MiB in memory no group is charged
      for, and the 2048 its group may hold of its own file under its
      bar (barred.nix); a machine that names another model names its
      own. On the XPS 14 on 17 December 2026 a making by hand begun
      with 2361 MiB free and 3960 inactive, which the least free and
      the share both let begin, had its room made whole and its load
      then took the kernel's Normal zone to 67 MiB, three over its
      least, and stalled Joel's programs 66,234 millionths of a
      second; one begun with 1991 free and 8896 inactive stalled them
      1101. It's a guard until the load lets its own file's pages go
      as it reads, and goes when that is live and one making under it
      has been read. It's read on that one making and known wrong on
      two others: it turns back one that loaded and stalled him 1473
      (1340 free and 5606 inactive), and it lets begin one whose
      room came up 74 MiB short and stalled him 11,584 (1395 free
      and 8605 inactive). What it costs is later
      summaries: of 163 looks five minutes apart that day the least
      free alone let 49 begin, and with this 36. A summary owed six
      hours with this the one refusing is the sign to set 0, which
      holds no making back. home.nix gives the account's service the
      figure from here.
    '';
  };

  options.jitsusama.call-transcripts.summarizerMostWaited = lib.mkOption {
    type = lib.types.ints.unsigned;
    default = 2000;
    description = ''
      The most that what the user touches may wait for memory across
      one round of asks for the summarizer's room, in millionths of a
      second: the asks, root's or the account's own, end once it has
      waited longer since they began, and the room is left as they
      left it, loaded into where the model's size has come free and
      otherwise looked at again in half an hour, as any room its asks
      left short. Where root's round leaves the model's size free and
      its step to spare not, the account's own groups are asked for no
      more, so one round's bound is a look's; only where the memory
      free has fallen under the model's size since do the account's
      asks follow, held to the figure anew, and at 0 they follow as
      they did. Each group is held to its own count, so one that ends
      as a user logs out hides no other's rise, and one made in a
      round, as at a log-in, counts all it has waited. The wait is the kernel's own count of how long some
      task waited for memory (the some line's total of memory.pressure)
      in app.slice and session.slice, the programs opened and the
      desktop, of the account for its own asks and of every user for
      root's; it's read before each ask but the first, so it ends a
      round after a wait is paid and prevents none. On a kernel that
      keeps no such count the asks are held to none, and the journal
      says so. The figure rests on no making it ended: on the XPS 14
      on 18 December 2026 Joel's programs waited 2410 in an hour of
      work with no making, 968 in its worst minute, and 424 in the
      minute of the room and load of the first summary a call's end
      made under the guards above, begun with 3047 MiB free; the one
      making by hand begun under the least free whose asks alone were
      read, on the 17th with 700 MiB free, cost them 1038. It's wrong
      if it ends makings for waits that weren't theirs, since what
      else runs makes those groups wait too: each room's line in the
      journal says the wait across its asks, which is its measure,
      and a summary a day's rounds keep ending for is the sign to
      raise it or set 0, which holds the asks to none. home.nix gives
      the account's service the figure from here.
    '';
  };

  config = lib.mkIf (cfg.summarizerDevice != null) {
    systemd.sockets.summarizer-room = {
      description = "Asks the machine to make the call summarizer's room";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        # home.nix names this to the account's service as SUMMARIZER_ROOM.
        ListenStream = "/run/summarizer-room.sock";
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

    systemd.services."summarizer-room@" = {
      description = "Makes the call summarizer's room out of the machine's idle cache";
      serviceConfig = {
        ExecStart = "${dictation}/bin/call-transcripts room ${cfg.summarizerModel} /run/${state}/asked";
        # The least memory free a making begins with, the share of
        # the idle cache it's counted on to free, what its load must
        # be covered by and the most its asks may cost what the user
        # touches, as the account's service is told them (home.nix).
        Environment = [
          "SUMMARIZER_LEAST_FREE=${toString cfg.summarizerLeastFree}"
          "SUMMARIZER_IDLE_COUNTED=${toString cfg.summarizerIdleCounted}"
          "SUMMARIZER_LOAD_COVERED=${toString cfg.summarizerLoadCovered}"
          "SUMMARIZER_MOST_WAITED=${toString cfg.summarizerMostWaited}"
        ];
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
}
