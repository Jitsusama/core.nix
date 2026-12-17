# The calls call-transcripts owes a summary, summed up by the model
# that has the memory. No call is held here, which call-transcripts.nix
# does: five calls are left in Joel's folder written down with no
# summary, as a daemon stopped while their summaries waited leaves
# them, and the daemon is started as the service starts it, with a
# stand-in for the larger model's program and one for the smaller's
# (stand-in-summarizer.py), since a VM can run neither model. Each
# stand-in holds its first answer until the test lets it go, and ends
# as a model short of memory does while a file says so, so the test
# says which model has room as each call's turn comes.
#
# The daemon must take the five up by itself, the longest ended first.
# The first is summed up by the larger model. The second finds it
# short, having asked for no cache, and must be summed up at once by
# the smaller, its summary saying so, the smaller's program given a
# cache folder of its own and told of no room root makes, which is
# the larger's. The third finds the larger with room again
# and must be its own, since a look that asked for nothing keeps no
# call from looking. The fourth finds the larger's asks for cache
# spent and must be the smaller's. The fifth, within the half hour
# that round is followed by none, must not start the larger at all,
# and with the smaller short must wait, the journal saying so and no
# notice, which comes only once a call has rested for memory half an
# hour (summarizer.rs's cases hold that).
# The tests are call-summaries-vm-test.py, which pytest runs inside the
# driver.
{ self, pkgs }:
let
  dictation = pkgs.callPackage ../../../modules/dictation/package.nix { };
  barred = pkgs.callPackage ../../../modules/call-transcripts/barred.nix { };
  barredSmaller = pkgs.callPackage ../../../modules/call-transcripts/barred-smaller.nix { };
  notices = pkgs.writeShellApplication {
    name = "stand-in-notices";
    text = ''
      exec ${
        pkgs.python3.withPackages (python: [ python.dbus-fast ])
      }/bin/python3 ${../../stand-ins/stand-in-notices.py} "$@"
    '';
  };
  # A stand-in for a model's program that keeps what it notes in the
  # folder of Joel's it's named for.
  standIn =
    folder:
    pkgs.writeShellScript "stand-in-summarizer-${folder}" ''
      exec ${pkgs.python3}/bin/python3 ${./stand-in-summarizer.py} "$HOME/${folder}"
    '';
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "call-summaries";

  nodes.machine = {
    imports = [ "${self}/modules/pipewire/nixos.nix" ];
    users.users.joel.isNormalUser = true;
    environment.systemPackages = [
      dictation
      notices
      # gdbus, which the daemon hears logind's PrepareForSleep with.
      pkgs.glib.bin
      pkgs.libnotify
      pkgs.socat
    ];
  };

  values =
    _:
    pkgs.writeText "call-summaries-values.json" (
      builtins.toJSON {
        # The speech model's folder, which the daemon is given and, with
        # no call on, never loads.
        model = pkgs.callPackage ../../../modules/dictation/parakeet.nix { };
        # Each run as the service runs a model's program: in a group of
        # its own, held to a soft bar, the smaller's with its own cache.
        larger = "${barred "${standIn "larger"}"}";
        smaller = "${barredSmaller "${standIn "smaller"}"}";
      }
    );

  tests = ./call-summaries-vm-test.py;
}
