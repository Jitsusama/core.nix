# The account a machine's node runs as does the acts the machine names as
# root, by the words its declaration hands the node, with no password, and
# reaches no other unit that way (modules/mycelium/acts); an act that
# says the account does it itself runs as that account, says what it
# wrote to whoever asked and is ended once it outlasts its seconds, and
# one of those that says it only reads writes no file that lasts and
# sees no network, and one that reaches a host is handed its one word,
# sees of the account's home only what it names and is joined to that
# host's port 443 and to nothing else, and one that is fed reads its
# asker's input within that fence while any other reads none, and one
# that writes a folder of that home keeps what it wrote there and
# nothing beside it, and reads what a command outside the fence said
# for it, or never runs where that command failed, or where a link
# stands at that folder or on the way to it. No node runs here:
# the account runs the declared words itself, as the node would. The
# tests are named-acts-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "named-acts";

  nodes.machine = {
    imports = [ self.nixosModules.mycelium ];
    users.users.someone.isNormalUser = true;
    users.users.other.isNormalUser = true;
    jitsusama.mycelium = {
      account = "someone";
      acts = {
        # Leaves a file only root could, a new one each time it runs.
        marks-the-machine = {
          command = [
            "${pkgs.coreutils}/bin/mktemp"
            "/run/acted.XXXXXX"
          ];
          says = "leaves a mark only root could";
        };
        # Leaves a mark of its own and then fails, so a failure told is
        # the act's and not a refusal to run it.
        fails = {
          command = [
            "${pkgs.writeShellScript "marks-and-fails" "${pkgs.coreutils}/bin/mktemp /run/failed.XXXXXX\nexit 3"}"
          ];
          says = "leaves a mark and fails";
        };
        # Says who runs it, which the account does itself.
        says-who-runs-it = {
          as = "account";
          command = [
            "${pkgs.coreutils}/bin/id"
            "--user"
            "--name"
          ];
          says = "says who runs it";
        };
        # Never ends in the test's time by itself, so the machine ends it.
        outlasts-its-seconds = {
          as = "account";
          command = [
            "${pkgs.coreutils}/bin/sleep"
            "600"
          ];
          says = "sleeps ten minutes";
          lasts = 1;
        };
        # Says it only reads, and tries not to: a file in the account's
        # home, one in /tmp, and then names each network it sees.
        tries-to-write = {
          as = "account";
          reads = true;
          command = [ "${pkgs.writeShellScript "tries-to-write" (builtins.readFile ./named-acts-tries.sh)}" ];
          says = "tries to write and names its networks";
        };
        # Takes one word, reaches one host and sees one folder of the
        # account's home, and tries for more of each.
        reaches-one-host = {
          as = "account";
          takes.https = [ "pages.example" ];
          reaches = [ "pages.example" ];
          sees = [ "seen" ];
          command = [
            "${pkgs.writeShellScript "tries-to-reach" (builtins.readFile ./named-acts-reaches.sh)}"
          ];
          says = "says what it sees and which hosts it is joined to";
        };
        # Counts the bytes it reads: fed, behind the fence of one that
        # reaches a host, and beside it one that is fed nothing.
        counts-its-input = {
          as = "account";
          takes.input = 1024;
          reaches = [ "pages.example" ];
          command = [
            "${pkgs.coreutils}/bin/wc"
            "--bytes"
          ];
          says = "counts the bytes it is fed";
        };
        counts-no-input = {
          as = "account";
          command = [
            "${pkgs.coreutils}/bin/wc"
            "--bytes"
          ];
          says = "counts the bytes it reads, which are none";
        };
        # Reaches one host, is fed, writes one folder of the account's
        # home, which is not there yet, and is told two things: what a
        # file its fence hides says, and how many bytes the command
        # that told it could read of what the act is fed.
        keeps-a-record = {
          as = "account";
          takes.input = 1024;
          reaches = [ "pages.example" ];
          writes = [ "kept/records" ];
          told = {
            WHAT_HOME_HIDES = [
              "${pkgs.coreutils}/bin/cat"
              "/home/someone/hidden"
            ];
            WHAT_IT_WAS_FED = [
              "${pkgs.coreutils}/bin/wc"
              "--bytes"
            ];
          };
          command = [
            "${pkgs.writeShellScript "keeps-a-record" (builtins.readFile ./named-acts-writes.sh)}"
          ];
          says = "says what it was told and fed, and adds a line to its record";
        };
        # Is told by a command that fails, so says nothing.
        is-told-nothing = {
          as = "account";
          reaches = [ "pages.example" ];
          told.NOTHING = [ "${pkgs.coreutils}/bin/false" ];
          command = [
            "${pkgs.coreutils}/bin/echo"
            "ran"
          ];
          says = "says it ran, which it never does";
        };
      };
    };
    # The host the last act reaches and one it doesn't, both this
    # machine, which answers on port 443 with one page, in plain words:
    # the way out reads none of what it carries.
    networking.hosts."127.0.0.1" = [
      "pages.example"
      "other.example"
    ];
    systemd.services.pages = {
      wantedBy = [ "multi-user.target" ];
      serviceConfig.ExecStart = "${pkgs.python3.interpreter} -m http.server 443 --bind 127.0.0.1 --directory ${pkgs.writeTextDir "said" "a page\n"}";
    };
    # What that act may see of the account's home, and what it may not.
    systemd.tmpfiles.rules = [
      "d /home/someone/seen 0755 someone users -"
      "f /home/someone/seen/word 0644 someone users - kept\\n"
      "f /home/someone/hidden 0644 someone users - unseen\\n"
    ];
    # A unit no act names, which the account must not start.
    systemd.services.not-an-act.serviceConfig = {
      Type = "oneshot";
      ExecStart = "${pkgs.coreutils}/bin/touch /run/not-an-act";
    };
  };

  tests = ./named-acts-vm-test.py;
  # Each act's words as the node is told them.
  values =
    { nodes }:
    pkgs.writeText "named-acts-values.json" (
      builtins.toJSON (pkgs.lib.mapAttrs (_: act: act.runs) nodes.machine.jitsusama.mycelium.actsDeclared)
    );
}
