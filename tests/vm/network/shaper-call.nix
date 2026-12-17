# Runs the shaper's one-way controller on a client whose router shares a
# 45 Mbit/s download and a 15 Mbit/s upload flow by flow under fq_codel,
# as the eero does, and fills both: the account's jobs download and upload
# without end, and an app downloads beside them, as a page does. Meanwhile
# an app holds two calls both ways, one to a media server's port, which the
# shaper puts in the video tin, and one to 443, which it takes for a page's
# QUIC and sends best effort. While a call is on, the call to 443 goes in
# the video tin too, and the shaper holds the download under the line it's
# told, so it queues in its CAKE rather than the router's. Each call loses
# at most a hundredth of its datagrams coming down, counted from the server
# to the client's input hook, a bar the router alone missed about one run in
# fifty, so the shaper's hold on the download is what meets it; the
# socket's own overflow, which a starved builder causes, is
# only printed, though a builder's stall before the hook still counts. With
# the upload held low and the app uploading beside its video call, the
# shaper drops at most a hundredth of the call going up. The tests are
# shaper-call-vm-test.py, run through pytest.
{ self, pkgs }:
let
  inherit (pkgs) lib;
  # The server is past the router at a public address, a documentation
  # one, as the shaper counts only what waits to go past this network.
  server = "203.0.113.3";
  router = "203.0.113.2";
  public = address: {
    addresses = lib.mkForce [
      {
        inherit address;
        prefixLength = 24;
      }
    ];
  };
  serve = script: {
    wantedBy = [ "multi-user.target" ];
    inherit script;
  };
  # One iperf3 server per call, as each serves one test at a time.
  call = port: serve "exec ${lib.getExe pkgs.iperf3} --server --port ${toString port}";
  # Stands in for an account's calls-heard, which follows PipeWire, which
  # the client hasn't got: it says on while /run/call-is-on is there, each
  # second, in the runtime folder of an account other than root's, as the
  # real one does, closed to others as a real one is, so a shaper that
  # can't read that folder hears no call (calls-heard-stand-in.sh).
  callsHeard = {
    wantedBy = [ "multi-user.target" ];
    before = [ "shaper.service" ];
    serviceConfig = {
      User = "nobody";
      RuntimeDirectory = "user/65534";
      RuntimeDirectoryMode = "0700";
    };
    path = [ pkgs.coreutils ];
    script = "exec ${lib.getExe pkgs.bash} ${./calls-heard-stand-in.sh} /run/user/65534";
  };
  # Each machine counts the call handshakes it receives, so a lost one is
  # placed going up or coming down.
  handshakes = {
    family = "inet";
    content = builtins.readFile ./shaper-call-handshakes.nft;
  };
  # Each machine counts each call's own datagrams as it meets them, so a
  # call's loss is placed on its path.
  path = {
    family = "inet";
    content = builtins.readFile ./shaper-call-path.nft;
  };
  # Room in a call's sockets for seconds of its datagrams, which the calls
  # ask for with iperf3's --window: a reader starved of the builder's CPU
  # for a fraction of a second overflowed the default, 212,992 bytes, and
  # those datagrams read as lost coming down though every queue passed
  # them, 376 on 20 November with the shaper stopped.
  room = {
    "net.core.rmem_max" = 4194304;
    "net.core.wmem_max" = 4194304;
  };
  # The router's address on the client's side, by which the client's
  # shaper knows the network.
  routerMac = "52:54:00:12:01:12";
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "shaper-call";
  # What the shaper's VM tests share of their rigs, imported by name.
  extraPythonPackages = python: [ (pkgs.callPackage ./shaper-rig.nix { } python) ];

  nodes.client = {
    imports = [
      self.nixosModules.slices
      self.nixosModules.shaper
    ];
    virtualisation.vlans = [ 1 ];
    # A full connection both ways is sixty Mbit/s through CAKE, an IFB
    # and nftables: on one core the machine falls behind and drops what
    # arrives before any queue sees it, which a laptop never does.
    virtualisation.cores = 4;
    networking.useDHCP = false;
    networking.defaultGateway = {
      address = "192.168.1.2";
      interface = "eth1";
    };
    jitsusama.shaper.controller = "one-way";
    # The line's download, under which a call is given room, declared at
    # its slowest busy hour as the option asks, under the router's 45
    # Mbit/s. The room, nine tenths of 37.5, sits a quarter under the
    # router's line, so this test proves the room's wiring, not that nine
    # tenths is far enough under a true line to keep its queue empty: no
    # test proves that margin, which rests on ROOM's reasoning in room.rs
    # (call fills round 1's F3, F9 and F12, and round 2's F1).
    # The download was 90 Mbit/s, declared 75, until 16 December: a
    # builder starved of CPU carried 76 at best on 24 November (#4228),
    # and 64 of the room's 67.5 on 12 December, so the loads never filled
    # the room and no call was made. Halved, the room asks 33.75 of a
    # builder that carried 64. The calls stay at their own rates, so two
    # take a ninth of the download where they took an eighteenth: the
    # room is proven at that share, and the claim, a hundredth lost at
    # most, is unchanged. The upload stays 15 Mbit/s, which no starved
    # run fell short of, and undeclared, so the controller finds it.
    jitsusama.shaper.networks.${routerMac}.down = 37500;
    systemd.services.shaper.environment.SHAPER_HOSTS = server;
    systemd.services.calls-heard = callsHeard;
    systemd.services.shaper-record.environment.SHAPER_REFLECTORS = server;
    users.users.alice = {
      isNormalUser = true;
      linger = true;
    };
    environment.systemPackages = [ pkgs.iperf3 ];
    # The handshake replies that reached the client, beside the server's
    # count of the connects it heard.
    networking.nftables.tables.handshakes = handshakes;
    networking.nftables.tables.path = path;
    boot.kernel.sysctl = room;
  };

  nodes.router = {
    virtualisation.vlans = [
      1
      2
    ];
    virtualisation.cores = 2;
    networking.useDHCP = false;
    networking.firewall.enable = false;
    boot.kernel.sysctl."net.ipv4.ip_forward" = 1;
    networking.nftables.enable = true;
    networking.nftables.tables.path = path;
    networking.interfaces.eth2.ipv4 = public router;
    networking.interfaces.eth1.macAddress = routerMac;
    # The connection: 45 Mbit/s down to the client on eth1, 15 up to the
    # server on eth2, each shared flow by flow.
    systemd.services.connection = {
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      path = [ pkgs.iproute2 ];
      serviceConfig.Type = "oneshot";
      serviceConfig.RemainAfterExit = true;
      script = ''
        line() {
          tc qdisc replace dev "$1" root handle 1: htb default 1
          tc class replace dev "$1" parent 1: classid 1:1 htb rate "$2"
          tc qdisc replace dev "$1" parent 1:1 handle 10: fq_codel
        }
        line eth1 45mbit
        line eth2 15mbit
      '';
    };
  };

  nodes.server = {
    virtualisation.vlans = [ 2 ];
    virtualisation.cores = 2;
    networking.useDHCP = false;
    networking.firewall.enable = false;
    networking.interfaces.eth1.ipv4 = public server // {
      routes = [
        {
          address = "192.168.1.0";
          prefixLength = 24;
          via = router;
        }
      ];
    };
    # Uploads go to 5201; whoever connects to 5202 takes zeros until they
    # hang up; and the calls are served on 5301 and 443.
    systemd.services.sink = serve ''
      exec ${lib.getExe pkgs.socat} -u TCP-LISTEN:5201,fork,reuseaddr OPEN:/dev/null
    '';
    systemd.services.source = serve ''
      exec ${lib.getExe pkgs.socat} -U TCP-LISTEN:5202,fork,reuseaddr \
        'EXEC:${pkgs.coreutils}/bin/cat /dev/zero'
    '';
    systemd.services.media-call = call 5301;
    systemd.services.page-call = call 443;
    # Whether a call's handshake reached the server, so a lost one going up
    # is told from one lost coming down.
    networking.nftables.enable = true;
    networking.nftables.tables.handshakes = handshakes;
    networking.nftables.tables.path = path;
    boot.kernel.sysctl = room;
  };

  tests = ./shaper-call-vm-test.py;
}
