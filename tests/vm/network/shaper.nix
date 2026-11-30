# Runs the shaper on a client whose connection goes through a router to a server,
# and reads from CAKE's own counts which tin each kind of traffic went to,
# both ways: the account's jobs, the work Joel waits on at a terminal, the
# system's builds, a guest it forwards for, an app's page and its call,
# Tuple's daemon, names and the shaper's pings. Traffic to the router,
# on the client's own network, goes by unslowed. When the default route
# moves to the client's other link, the queues move with it; when that link is
# unplugged and plugged back in, as a dock's adapter is, it's shaped afresh;
# and when an administrator stops the shaper, with no password, it takes
# them all away. Inside a WireGuard VPN
# to the server, named as a machine names its VPN, the same classes reach
# the VPN's own CAKEs, sending and receiving, and the VPN's own packets go
# in a lane of their own on the connection, even carrying only bulk, beside
# which bulk gets at least a fifth while bulk inside runs too. Bulk that sets no
# DSCP of its own leaves marked CS1, which Wi-Fi sends as background. A typed
# turn's model calls go as video, a few on one connection, but what it marks
# CS1, what it sends or receives past its meter and all it sends once a call
# starts don't. The
# tests are shaper-vm-test.py, run through pytest.
{ self, pkgs }:
let
  inherit (pkgs) lib;
  server = "192.168.2.3";
  # Stands in for an account's calls-heard, which follows PipeWire, which
  # the client hasn't got: it says on while /run/call-is-on is there, each
  # second, in the runtime folder of an account other than root's, as the
  # real one does, closed to others as a real one is, so a shaper that
  # can't read that folder hears no call.
  callsHeard = {
    wantedBy = [ "multi-user.target" ];
    before = [ "shaper.service" ];
    serviceConfig = {
      User = "nobody";
      RuntimeDirectory = "user/65534";
      RuntimeDirectoryMode = "0700";
    };
    path = [ pkgs.coreutils ];
    script = ''
      while true; do
        if test -e /run/call-is-on; then said=on; else said=off; fi
        echo "$said" > /run/user/65534/calls-heard.new
        mv -f /run/user/65534/calls-heard.new /run/user/65534/calls-heard
        sleep 1
      done
    '';
  };
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "shaper";

  nodes.client = {
    imports = [
      self.nixosModules.slices
      self.nixosModules.shaper
    ];
    virtualisation.vlans = [
      1
      3
    ];
    networking.useDHCP = false;
    networking.defaultGateway = {
      address = "192.168.1.2";
      interface = "eth1";
    };
    # The test's only distant host is the server.
    systemd.services.shaper.environment.SHAPER_HOSTS = server;
    jitsusama.shaper.controller = "one-way";
    systemd.services.shaper-record.environment.SHAPER_REFLECTORS = server;
    # Nothing limits this connection's download, which then goes straight
    # in; the tests count each class's downloads in its IFB's CAKE.
    systemd.services.shaper.environment.SHAPER_TURN_DOWNLOAD = "1";
    jitsusama.shaper.vpns = [ "wg0" ];
    systemd.services.calls-heard = callsHeard;
    users.users.alice = {
      isNormalUser = true;
      linger = true;
    };
    # An administrator, who starts and stops the shaper with no password.
    users.users.bob = {
      isNormalUser = true;
      extraGroups = [ "wheel" ];
    };
    # The client's VPN runs in userspace on a tun device, as a VPN's daemon
    # does, so its packets on the connection are the daemon's own rather
    # than carrying the socket of whoever sent what they hold. socat sends
    # as a program marking its own socket CS1 does.
    environment.systemPackages = [
      pkgs.jq
      pkgs.socat
      pkgs.wireguard-go
      pkgs.wireguard-tools
    ];
  };

  nodes.router = {
    virtualisation.vlans = [
      1
      2
      3
    ];
    networking.useDHCP = false;
    networking.firewall.enable = false;
    boot.kernel.sysctl."net.ipv4.ip_forward" = 1;
  };

  nodes.server = {
    virtualisation.vlans = [ 2 ];
    # nftables counts the DSCP what arrives carries.
    environment.systemPackages = [
      pkgs.nftables
      pkgs.wireguard-tools
    ];
    networking.useDHCP = false;
    networking.firewall.enable = false;
    networking.interfaces.eth1.ipv4.routes = [
      {
        address = "192.168.1.0";
        prefixLength = 24;
        via = "192.168.2.2";
      }
      {
        address = "192.168.3.0";
        prefixLength = 24;
        via = "192.168.2.2";
      }
    ];
    # Takes what's sent to 5201, and sends 10 MB to whoever connects to 5202.
    systemd.services.sink = {
      wantedBy = [ "multi-user.target" ];
      script = "exec ${lib.getExe pkgs.socat} -u TCP-LISTEN:5201,fork,reuseaddr OPEN:/dev/null";
    };
    systemd.services.source = {
      wantedBy = [ "multi-user.target" ];
      # The listener comes first, so each connection forks its own head;
      # socat opens its first address first, and with the command there
      # one head served the first download and every later one read EOF.
      script = ''
        exec ${lib.getExe pkgs.socat} -U TCP-LISTEN:5202,fork,reuseaddr \
          'EXEC:${pkgs.coreutils}/bin/head -c 10000000 /dev/zero'
      '';
    };
    # And 32 MiB to whoever connects to 5203, twice what a typed turn's
    # connection may receive as video (shaper.nft's chain typed).
    systemd.services.large-source = {
      wantedBy = [ "multi-user.target" ];
      script = ''
        exec ${lib.getExe pkgs.socat} -U TCP-LISTEN:5203,fork,reuseaddr \
          'EXEC:${pkgs.coreutils}/bin/head -c 33554432 /dev/zero'
      '';
    };
  };

  tests = ./shaper-vm-test.py;
}
