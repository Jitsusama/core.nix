# model-relay carries the agents' model requests to their one origin over a
# few long-lived HTTP/2 connections, rather than one connection for each
# request in flight (src/lib.rs says why: on a ten-megabit uplink, ninety
# flows each lose about a segment in five).
#
# The origin is a machine's to name, in jitsusama.model-relay.origin; until
# one is named nothing is installed, and pi reaches its origin directly.
#
# pi finds the relay through PI_PROXY_RELAY, a folder in the runtime folder
# holding agents.sock. A pi sends a request there only while no turn a
# person typed is under way in it, which pi says in $XDG_RUNTIME_DIR/pi/typed
# for the shaper: a typed turn goes directly, so the shaper still lifts it
# ahead of the agents, which it couldn't once the request was among the
# relay's. A pi that finds no socket there, or one nothing answers, or a 421
# from a relay still naming an origin the machine no longer does, connects
# directly, as before. Those rules are pi's own, held where its fetch is
# wrapped for the proxy; nothing here can make a pi keep them.
#
# Beside agents.sock, lend.sock answers a client of the account's that has
# no way to the origin but the relay, such as the node's lend carrying a
# cloud room's requests, which can't follow a 421 direct. There, where pi
# would be sent direct, the request goes once more alone on a connection
# of its own, and failing that it's a 502, for the client's own retry.
#
# The relay trusts the public roots built into it, so an origin whose
# certificate chains to a private root isn't reached: each request is
# answered as a 421, which sends pi direct, and the journal says why. A
# request the origin resets before its answer begins, saying its stream was
# refused or a protocol error, goes once more, on another connection, and
# the one that reset it takes no more; so does one left out of a goodbye
# saying nothing was wrong, as a drain before a deploy or a connection's
# rotation is, or a protocol error, as that promises the origin did nothing
# with it. Reset or
# left out again the same way, lost on its path when sent again, or with no
# other connection to go on, it's the relay's own 421, so pi sends it direct
# at once. Reset or said goodbye to saying anything else, first or again,
# it's a 502, for pi's own retry. It never stands down from the origin as a
# whole: each request it can't carry goes direct alone, so a failing burst
# never sends every agent past it at once.
#
# The relay runs in background.slice, which the shaper sends in the agents'
# lane, though it names the relay's own unit apart and sends what it carries
# as best effort, ahead of agents' uploads (modules/shaper/shaper.nft says
# why). Its connections are the account's own, so they ride the work VPN as
# pi's did. It holds no credential: each request's own goes as it came.
# A fence keeps the runtime folder from what it runs, so a fenced command
# can't reach the socket, and the folder mustn't be bound into one: it is a
# way to the origin with whatever key the asker holds. A unit of the account
# kept off the network with PrivateNetwork still sees the runtime folder,
# so it can reach the origin through the socket, though with no key of its
# own the origin answers it nothing.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.model-relay;
  package = pkgs.callPackage ./package.nix { };
  folder = "model-relay";
  # How long a stopped relay waits on the answers it streams before it
  # cuts them, in seconds. The stop timeout gives it this and ten more:
  # five for those it sends direct to finish their 421 (its source's
  # SAYS_GO_DIRECT_WITHIN, which the check reads), five to spare, so
  # it leaves on its own and says its counts rather than being killed.
  drainsWithin = 80;
  # How many connections it keeps to the origin: the most it takes, not
  # its own default of four. Over the work VPN, where a lost packet costs
  # a long round trip, one connection carries only so much at once, and
  # bodies sharing it arrive late enough for the origin to reset them.
  # Measured on 26 November with twenty requests of 50 KiB each: over
  # one connection they took 10 to 17 s and some were reset, over four
  # 7 to 9 s, and over ten 3 to 4 s with none reset.
  connections = 16;
  # What it serves with, started or handed over to: a reload runs the new
  # build with these, so whatever flags a switch changes come with it.
  # The new build is started by the old one, so it keeps the old one's
  # sandbox and environment: a switch that changes any other setting of
  # the service takes hold only once the relay is restarted.
  # systemctl is how it asks which process runs its unit's reload, the one
  # asker it takes a hand-over from; its unit is named here, as the account
  # could move it into another unit's cgroup.
  flags = [
    "--systemctl"
    config.systemd.user.systemctlPath
    "--unit"
    "model-relay-agents.service"
    "--coding"
    (if cfg.codesBodies then "on" else "off")
    "--connections"
    (toString connections)
  ]
  # While the machine sends near its line's limit, agents' requests are
  # paced under a ceiling and the person's go first, so the agents don't
  # crowd the rest of the house off the line.
  ++ lib.optionals cfg.agentsYieldWhenFull [
    "--line"
    "card"
  ]
  ++ [
    "--drain-within"
    (toString drainsWithin)
    "--origin"
    cfg.origin
  ];
  # Where it's asked to hand over, bound into its sandbox, which hides the
  # runtime folder, so the reload, run in the same sandbox, reaches it.
  control = "%t/${folder}/control.sock";
in
{
  options.jitsusama.model-relay.origin = lib.mkOption {
    # A host and maybe a port alone, as the relay itself reads an origin;
    # none of systemd's % or $ expansions can be in one.
    type = lib.types.nullOr (lib.types.strMatching "https://[A-Za-z0-9.-]+(:[0-9]{1,5})?/?");
    default = null;
    example = "https://models.example";
    description = ''
      The https origin pi's model requests go to, which the relay forwards
      to and nothing else: a request naming any other host is refused.
    '';
  };

  options.jitsusama.model-relay.codesBodies = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = ''
      Whether the relay codes a plain JSON body with zstd before it goes
      up, as pi codes its own; the node's lend sends its bodies plain. Set
      false, every body goes as it came. While it serves, it can be told
      either way with no restart, for a test's on and off hours:
      `systemctl --user kill --kill-whom=main -s SIGUSR1
      model-relay-agents.service` sends every body as it came, SIGUSR2
      codes them again, and its journal says each change. A build from
      before either signal was heard has no word for them and is ended by
      one, cutting every answer in hand, so flip only a relay whose journal
      said at its start that it "starts coding" or "starts sending". A
      switch's hand-over keeps what it was told while this setting stays as
      it was; a changed setting, a restart, or a start after it left idle
      begins as this says, and says which.
    '';
  };

  options.jitsusama.model-relay.agentsYieldWhenFull = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = ''
      Whether agents' requests yield to the machine's uplink while it's
      full, read from the card the default route leaves by: past 9.5
      Mbit/s going up, they're paced to 4 Mbit/s together, each held a
      minute at most, and a request the person waits on goes at once. The
      card counts everything it sends, the local network's traffic too,
      and on a full-tunnel VPN the default route may be the tunnel's, so
      set false on a machine whose card isn't its uplink, or whose uplink
      is far faster than a house's, and nothing waits.
    '';
  };

  config = lib.mkIf (cfg.origin != null && pkgs.stdenv.hostPlatform.isLinux) {
    # Every unit and every pi takes this from the user manager, as it
    # starts; a pi already running keeps reaching its origin directly.
    systemd.user.sessionVariables.PI_PROXY_RELAY = "\${XDG_RUNTIME_DIR}/${folder}";

    systemd.user.sockets.model-relay-agents = {
      Unit.Description = "Where the agents' model requests are relayed from";
      # Only the account may ask.
      Socket = {
        ListenStream = "%t/${folder}/agents.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
        # A socket left with nothing behind it would be asked and refuse;
        # one removed is passed by, and pi connects directly.
        RemoveOnStop = true;
        FileDescriptorName = "agents";
      };
      Install.WantedBy = [ "sockets.target" ];
    };

    systemd.user.sockets.model-relay-lend = {
      Unit.Description = "Where requests that can't go direct are relayed from";
      Socket = {
        ListenStream = "%t/${folder}/lend.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
        RemoveOnStop = true;
        # The relay tells it from pi's by this name, which its source's
        # LEND holds.
        FileDescriptorName = "lend";
        Service = "model-relay-agents.service";
      };
      Install.WantedBy = [ "sockets.target" ];
    };

    # Only the reload asks here, as the relay's own new build. Any process
    # of the account's that sees the runtime folder could connect, even one
    # kept off the network, so the relay takes an ask only from the process
    # its user manager says runs the unit's reload, which nothing else can
    # be; being in the unit's cgroup proves nothing, as the account may move
    # its own processes there.
    systemd.user.sockets.model-relay-control = {
      Unit.Description = "Where the model relay is asked to hand over to a new build";
      Socket = {
        ListenStream = control;
        SocketMode = "0600";
        DirectoryMode = "0700";
        RemoveOnStop = true;
        # The relay tells it from pi's by this name, which its source's
        # CONTROL holds.
        FileDescriptorName = "control";
        Service = "model-relay-agents.service";
      };
      Install.WantedBy = [ "sockets.target" ];
    };

    systemd.user.services.model-relay-agents = {
      Unit = {
        Description = "Relays the agents' model requests over a few shared connections";
        Requires = [
          "model-relay-agents.socket"
          "model-relay-lend.socket"
          "model-relay-control.socket"
        ];
        After = [
          "model-relay-agents.socket"
          "model-relay-lend.socket"
          "model-relay-control.socket"
        ];
        # A restart lets each answer the relay is streaming, each a turn
        # some agent is taking, end first, sending every new request direct
        # meanwhile, and cuts one still going after drainsWithin. A second
        # SIGTERM cuts them at once: systemctl --user kill model-relay-agents
        # sends one, while a second stop or restart sends none, joining the
        # stop already going. A shutdown, or a logout where the account
        # doesn't linger, gives it only the user manager's own stop timeout,
        # 5 s under this repository's systemd module, so a busy relay is
        # killed mid-drain, with what it cuts and its last counts unsaid. A
        # lingering account's logout leaves it running. A restart sends a
        # busy machine's agents past the relay for as long as its longest
        # answer, so a switch reloads it instead, and the reload hands it
        # over to the new build, which starts beside it on the same sockets:
        # it then takes no more connections and leaves once those it holds
        # have answered, sending none direct. A new build that doesn't say
        # it listens within 30 s is stopped, and the old one carries on.
        X-SwitchMethod = "reload";
      };
      Service = {
        # Each is handed it, whichever started it.
        Sockets = [
          "model-relay-agents.socket"
          "model-relay-lend.socket"
          "model-relay-control.socket"
        ];
        ExecStart = lib.escapeShellArgs ([ (lib.getExe package) ] ++ flags);
        # The new build, run as the reload, asks the running one to hand
        # over to it; where it's refused, or the relay can't be asked, the
        # relay keeps its build and the reload passes saying why, since a
        # failed reload fails the switch.
        ExecReload = lib.escapeShellArgs (
          [
            (lib.getExe package)
            "--hand-over"
            control
          ]
          ++ flags
        );
        # The relay handing over makes the new build the main process, and
        # only it may say so.
        NotifyAccess = "main";
        # A reload is held to the start timeout, and the new build has 30 s
        # (its source's READY_WITHIN) to say it listens, and the ask five
        # more (ASKED_WITHIN) to arrive.
        TimeoutStartSec = 60;
        TimeoutStopSec = drainsWithin + 10;
        # The agents' lane, never app.slice, where it would ride Joel's.
        Slice = "background.slice";
        Restart = "on-failure";
        # It holds every agent's key while it carries a request, so it sees
        # no more of the machine than reaching the origin needs: no home,
        # no shared /tmp, nothing written, no capability, no namespace of
        # its own making. A user manager takes these by putting it in a
        # user namespace of its own, so a kernel refusing unprivileged ones
        # fails the unit, and its socket, after a few tries, refuses pi, who
        # then goes direct. Its sockets come from systemd, so of the runtime
        # folder it hides it sees only systemd's folder and its own control
        # socket, for the reload to ask on. In systemd's folder it needs the
        # notify socket, to say a build it hands over to is the main process
        # now, and the user manager's own socket, to ask it which process
        # runs the reload; the rest of the folder comes with them, read-only.
        # The two are bound as their folder, never one by one: a bound file
        # keeps the inode it found as the relay started, and the user
        # manager, re-executed at every switch, makes its socket anew, so a
        # relay bound to the file reached a socket nothing listened on and
        # refused each switch's hand-over. The folder is bound read-only,
        # which still lets the relay connect and send to its sockets but not
        # unlink, replace or add anything in it, as two file binds, mount
        # points, never could either. The user manager's socket lets the
        # relay ask the manager for anything the account may, such as a unit
        # of its own outside this sandbox; that is taken for now, as the
        # relay already runs as the account with every agent's key, until a
        # checker outside the sandbox asks in its place. The control socket
        # may be missing, as on the first switch to a build with it, if the
        # reload runs before its socket starts; the reload then says nothing
        # answers there and to restart the relay, leaving it on the build it
        # runs, rather than failing to set up its sandbox.
        ProtectSystem = "strict";
        ProtectHome = "tmpfs";
        BindReadOnlyPaths = [ "%t/systemd" ];
        BindPaths = [ "-${control}" ];
        PrivateTmp = true;
        CapabilityBoundingSet = "";
        RestrictNamespaces = true;
        SystemCallFilter = "@system-service";
        UMask = "0077";
        RestrictRealtime = true;
        NoNewPrivileges = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
        ];
        SystemCallArchitectures = "native";
      };
    };
  };
}
