# The checks of sense-reader, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
# The reader is started by a systemd timer and builds only on Linux.
onLinux {
  # The reader's tests run as it builds, against a stand-in mycelium and
  # stand-in programs: a host is read once for every realm wanting of it,
  # its programs handed every unit wanted of it, and each node handed
  # only what its own cells want; a later program
  # reads what the earlier said and its fields are kept over theirs; a
  # program that ended neither 0 nor 1, or ran past its time, says nothing
  # and is stopped with all it started; a host is read no sooner than its
  # seconds; its credential reaches its programs alone, and nothing of
  # the reader's own credentials reaches them or mycelium; a node that
  # doesn't answer is never read as wanting nothing, and one mycelium's
  # own first words say gave no answer, asked what its cells sense,
  # ends a round no shorter while the next still comes within five
  # minutes of its first silence, as a node that is starting gives
  # none, though never where mycelium was stopped or ended other than
  # as it ends a plain failure, said those words further on than it
  # opens with them, or the reader isn't told how far apart its rounds
  # come or can't read or keep when the silence began, however long a
  # round ran; a host whose programs each ended saying what they ask
  # isn't answering is given the same time, as a daemon starting
  # answers nothing, counted anew once some of it is read, and none
  # where a program ended any other way; a node that doesn't take
  # what was found always ends its round short; told how often its
  # rounds are made, it says to each node how it stands as the source's
  # receptor, a refusal said once and the round no shorter for it; and
  # the built command ends as its help says a round of each kind does.
  sense-reader-reads-what-cells-sense = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in the reader, its tests included.
  sense-reader-passes-clippy = passesClippy "sense-reader-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # The units that make a reader's rounds start at login in an order
  # systemd keeps: its stand, its rounds and their timer, as a Linux
  # account opening a change to its cells' senses lays them, read by
  # systemd's verify beside the manager's own units
  # (../readers/ordered.sh).
  sense-reader-s-units-start-in-an-order-systemd-keeps =
    let
      home = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.jitsusama.mycelium = {
            realm = "personal";
            senses.open = [ "changes/git.example/jsama" ];
          };
        }
      ]);
      unit = name: home.xdg.configFile."systemd/user/${name}".source;
    in
    pkgs.runCommandLocal "sense-reader-s-units-start-in-an-order-systemd-keeps"
      { nativeBuildInputs = [ pkgs.systemd ]; }
      ''
        bash ${../readers/ordered.sh} ${
          lib.escapeShellArgs [
            "${pkgs.systemd}/example/systemd/user"
            (unit "sense-reader-changes-stands.service")
            (unit "sense-reader-changes.service")
            (unit "sense-reader-changes.timer")
          ]
        }
        touch $out
      '';
}
