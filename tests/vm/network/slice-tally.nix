# Runs the slice tally on a client beside a server on one network. A unit of an
# account's manager, in its agents' slice and as deep as an agent's session is, fetches
# from the server and from a program on the client itself, and the test reads what the
# tally's reader then says of the unit and of its slice, as an account that holds no
# privilege. The server's two sources stand in for the internet, and the client's own
# for a relay beside the session. The test is slice-tally-vm-test.py, run through
# pytest.
{ self, pkgs }:
let
  inherit (pkgs) lib;
  # Sends `bytes` of nothing to whoever connects to `port`. The listener comes first,
  # so each connection forks a head of its own.
  source = port: bytes: {
    wantedBy = [ "multi-user.target" ];
    script = ''
      exec ${lib.getExe pkgs.socat} -U TCP-LISTEN:${toString port},fork,reuseaddr \
        'EXEC:${pkgs.coreutils}/bin/head -c ${toString bytes} /dev/zero'
    '';
  };
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "slice-tally";

  nodes.client = {
    imports = [ self.nixosModules.slice-tally ];
    # The account whose manager runs the unit, by the number the test names its
    # slice with, and one that only reads.
    users.users.alice = {
      isNormalUser = true;
      uid = 1000;
      linger = true;
    };
    users.users.bob.isNormalUser = true;
    systemd.services.beside = source 5203 1000000;
    environment.systemPackages = [
      pkgs.jq
      pkgs.socat
    ];
  };

  nodes.server = {
    networking.firewall.enable = false;
    systemd.services.source = source 5202 10000000;
  };

  tests = ./slice-tally-vm-test.py;
}
