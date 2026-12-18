# The network VM tests' checks, which checks.nix gathers with every other
# folder's; README.md beside this says what each test proves.
{
  self,
  onLinux,
  vmHostPkgs,
  ...
}:
let
  pkgs = vmHostPkgs;
in
onLinux {
  # Joining Wi-Fi is the kernel, wifid, wpa_supplicant and networkd
  # together, and what it leaves of other programs' routing only shows
  # once it has. Each area is a machine of its own, so they run side by
  # side (tests/vm/network/wifi.nix).
  vm-wifi-joins = import ./wifi.nix {
    inherit self pkgs;
    area = "joins";
  };
  vm-wifi-holds-on = import ./wifi.nix {
    inherit self pkgs;
    area = "holds-on";
  };
  vm-wifi-joins-when-asked = import ./wifi.nix {
    inherit self pkgs;
    area = "joins-when-asked";
  };
  vm-wifi-moves = import ./wifi.nix {
    inherit self pkgs;
    area = "moves";
  };
  # What an account's services make of the network coming late, changing
  # and networkd restarting shows only with both managers running.
  vm-network-revives-units = import ./network-revive.nix { inherit self pkgs; };
  # What systemd makes of the switch's password, kept from every account
  # and the reader starting signed out without it, shows only on a booted
  # machine reaching a stand-in switch.
  vm-net-reads-the-switch = import ./net-switch.nix { inherit self pkgs; };
  # Whether chrony hears the network's server, and sets the clock past it
  # when it never answers, shows only on a network that names one.
  vm-clock-keeps-time = import ./clock.nix { inherit self pkgs; };
  # Whether mDNS gets through the firewall, and only on a trusted network,
  # shows only with machines on a network asking each other.
  vm-machines-find-each-other-at-home = import ./mdns.nix { inherit self pkgs; };
  # Whether the name service keeps a family's addresses that resolved left
  # out shows only with a neighbour whose other family answers first.
  vm-names-give-ipv4-when-ipv6-answers-first = import ./name-service.nix {
    inherit self pkgs;
  };
  # Which of CAKE's tins a slice's traffic reaches shows only with the
  # account's manager making the slices and packets crossing a real link.
  vm-the-network-keeps-its-order = import ./shaper.nix { inherit self pkgs; };
  # Whether the shaper finds a connection's rate, and keeps a ping near its
  # own delay under a full upload, shows only with a real queue filling.
  vm-the-connection-stays-quick = import ./shaper-rate.nix { inherit self pkgs; };
  # Whether the shaper takes back a queue a router hides by sharing it flow
  # by flow shows only with real TCP filling a real fq_codel.
  vm-a-hidden-queue-is-taken-back = import ./shaper-owned.nix { inherit self pkgs; };
  # Whether the shaper's queues drop a call's packets while the connection
  # is full both ways shows only with real flows filling real CAKEs.
  vm-a-call-keeps-its-packets = import ./shaper-call.nix { inherit self pkgs; };
  # Whether agents' downloads keep to their cap together, a git fetch's
  # among them, while a call comes down beside them whole, shows only with
  # real TCP through a real policer and a router's real queue.
  vm-agents-downloads-keep-to-their-cap = import ./shaper-cap.nix { inherit self pkgs; };
  # Whether the VPN's next socket leaves from a port that goes the quick
  # way shows only with real NAT, conntrack and a router that splits by
  # source port.
  vm-the-vpn-takes-the-quick-way = import ./shaper-pin.nix { inherit self pkgs; };
  # Whether another machine's reports hold the shaper's upload, and stop
  # holding it, shows only with the reporter run as a system service
  # and its datagrams crossing a real network to the shaper's firewall.
  vm-the-house-holds-the-upload = import ./house.nix { inherit self pkgs; };
  # Whether the firewall finds the control group of a packet's socket, both ways, and
  # the reader reads it with the groups hidden from nft, shows only on a booted
  # machine with an account's manager making the groups.
  vm-the-slice-tally-counts-a-unit = import ./slice-tally.nix { inherit self pkgs; };
}
