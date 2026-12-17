# Runs the shaper on a client whose router shares a 90 Mbit/s download
# flow by flow under fq_codel, as the eero does, and while a call is on
# holds agents' downloads to their cap together, from its start and after
# a restart: a call coming down an empty line passes the CAKE by, loses
# nothing and waits no longer than with the cap switched off, a fetch of a
# git repository from the account's background slice, as a heavy
# checkout's prefetch makes, is held near the cap while the call comes down beside it, and
# with the cap's switch file there, or with no call on, the account's
# jobs download past it.
# The tests are shaper-cap-vm-test.py, run through pytest.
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
  # Stands in for an account's calls-heard, as shaper-call.nix's does
  # (calls-heard-stand-in.sh); the tests raise its call's flag, since the
  # cap holds only while a call may be on, and lower it for the case
  # without one.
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
  # Room in a call's sockets for seconds of its datagrams, as shaper-call.nix
  # gives, so a reader starved of the builder's CPU doesn't read as loss.
  room = {
    "net.core.rmem_max" = 4194304;
    "net.core.wmem_max" = 4194304;
  };
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "shaper-cap";
  # What the shaper's VM tests share of their rigs, imported by name.
  extraPythonPackages = python: [ (pkgs.callPackage ./shaper-rig.nix { } python) ];

  nodes.client = {
    imports = [
      self.nixosModules.slices
      self.nixosModules.shaper
    ];
    virtualisation.vlans = [ 1 ];
    # Ninety Mbit/s through an IFB and nftables falls behind on one core.
    virtualisation.cores = 4;
    networking.useDHCP = false;
    networking.defaultGateway = {
      address = "192.168.1.2";
      interface = "eth1";
    };
    jitsusama.shaper.controller = "one-way";
    systemd.services.shaper.environment.SHAPER_HOSTS = server;
    systemd.services.calls-heard = callsHeard;
    systemd.services.shaper-record.environment.SHAPER_REFLECTORS = server;
    users.users.alice = {
      isNormalUser = true;
      linger = true;
    };
    environment.systemPackages = [
      pkgs.git
      pkgs.iperf3
    ];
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
    networking.interfaces.eth2.ipv4 = public router;
    # The connection's download, 90 Mbit/s to the client on eth1, shared
    # flow by flow.
    systemd.services.connection = {
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      path = [ pkgs.iproute2 ];
      serviceConfig.Type = "oneshot";
      serviceConfig.RemainAfterExit = true;
      script = ''
        tc qdisc replace dev eth1 root handle 1: htb default 1
        tc class replace dev eth1 parent 1: classid 1:1 htb rate 90mbit
        tc qdisc replace dev eth1 parent 1:1 handle 10: fq_codel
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
    # Whoever connects to 5202 takes zeros until they hang up, and the
    # call is served on 5301. The jobs open eight at once, past socat's
    # default backlog of five: on 7 December the kernel sent SYN cookies
    # then, and one flow waited 18 minutes for zeros, as a last ACK the
    # full queue dropped would leave it.
    systemd.services.source = serve ''
      exec ${lib.getExe pkgs.socat} -U TCP-LISTEN:5202,fork,reuseaddr,backlog=64 \
        'EXEC:${pkgs.coreutils}/bin/cat /dev/zero'
    '';
    systemd.services.media-call = serve ''
      exec ${lib.getExe pkgs.iperf3} --server --port 5301
    '';
    # A repository whose one commit holds 40 MB that no pack compresses,
    # served over git's own protocol, as a fetch of a heavy checkout's
    # brings a pack of hundreds of MB over the VPN (git-repository.sh).
    systemd.services.repository = {
      wantedBy = [ "multi-user.target" ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        StateDirectory = "git";
      };
      path = [
        pkgs.coreutils
        pkgs.git
      ];
      script = "exec ${lib.getExe pkgs.bash} ${./git-repository.sh} /var/lib/git/wharf";
    };
    systemd.services.git-daemon = {
      wantedBy = [ "multi-user.target" ];
      after = [ "repository.service" ];
      requires = [ "repository.service" ];
      script = ''
        exec ${lib.getExe pkgs.git} daemon --reuseaddr --export-all \
          --base-path=/var/lib/git /var/lib/git
      '';
    };
  };

  tests = ./shaper-cap-vm-test.py;
}
