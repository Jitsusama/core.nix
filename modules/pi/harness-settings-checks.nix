# The check of the harness's declared settings, which pi's checks.nix gathers
# beside its own, kept apart since it changes with harness-settings.nix and
# nothing else.
{
  account,
  bareDarwin,
  holds,
  lib,
  pkgs,
  self,
  workstation,
  ...
}:
{
  # The harness's config gets the settings a machine declares for it at
  # every switch, beside what the harness and a person wrote there, and
  # keeps no record of them, so a setting dropped from the declaration
  # stays; a machine declaring none has its file left alone. A declared
  # list is the file's list after, whole, so a row a hand added leaves,
  # and declaring an empty list takes every row out, which is the mend
  # the option names for a row the harness refuses.
  pi-harness-takes-its-settings =
    let
      settings.sections = {
        quest-workflow.budgetWhenCapped = "a-budget";
        workplace.hidden = [ { home = ".local/state/tideline/"; } ];
      };
      emptied = lib.getExe (
        import ./settings.nix {
          inherit pkgs;
          settings.sections.workplace.hidden = [ ];
          forgets = false;
        }
      );
      home = account (
        workstation.extendModules {
          modules = [ { home-manager.users.someone.jitsusama.pi.harness = { inherit settings; }; } ];
        }
      );
      program = lib.getExe (
        import ./settings.nix {
          inherit pkgs settings;
          forgets = false;
        }
      );
      activated = lib.getExe (
        import ./settings.nix {
          inherit (workstation) pkgs;
          inherit settings;
          forgets = false;
        }
      );
      script = home.home.activation.piHarnessTakesItsSettings.data or "";
      # A Mac builds its own program, so only the file it names is held.
      mac = account (bareDarwin [
        self.darwinModules.workstation
        { home-manager.users.someone.jitsusama.pi.harness = { inherit settings; }; }
      ]);
      macScript = mac.home.activation.piHarnessTakesItsSettings.data or "";
      file = "/.config/pi/agentic-harness.pi/config.json";
    in
    assert lib.assertMsg (
      lib.hasInfix (builtins.unsafeDiscardStringContext activated) script && lib.hasInfix file script
    ) "The harness's activation doesn't run the settings program over its config file.";
    assert lib.assertMsg (
      lib.hasInfix "pi-settings" macScript && lib.hasInfix "/Users/someone${file}" macScript
    ) "A Mac's activation doesn't run the settings program over the harness's config file.";
    assert lib.assertMsg (lib.hasInfix "|| :" script)
      "A harness config left not JSON would stop the rest of the switch.";
    assert lib.assertMsg (
      !(account workstation).home.activation ? piHarnessTakesItsSettings
    ) "A machine declaring no harness settings still has its config written.";
    pkgs.runCommandLocal "pi-harness-takes-its-settings" { nativeBuildInputs = [ pkgs.jq ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/pi-harness-takes-its-settings.sh} ${program} ${emptied}
      touch $out
    '';

  # The harness runs nothing fenced on a machine whose own hidden places
  # it can't read, so a machine declaring them out of shape fails its
  # build rather than reaching that. The cases are the harness's own,
  # which its reader is held to as well, so the two can't part unseen;
  # one that names what it is `built` as is a case Nix can't judge as the
  # harness does, and passes here to be refused there. A case holds a
  # `workplace` section, or a whole `config` where what it shows lies
  # outside one. The rows are read from the home's own config alone, so
  # a machine declaring them with its config home elsewhere is refused
  # too.
  pi-harness-hides-only-rows-it-reads =
    let
      hidden = import ./harness-hidden.nix { inherit lib; };
      cases = lib.importJSON ../../harness/tests/lib/internal/workplace/hidden-cases.json;
      declared = case: case.config or { sections = { inherit (case) workplace; }; };
      parted = lib.filter (case: hidden.shaped (declared case) != (case.built or case.read)) cases;
      declaringWith =
        more: workplace:
        account (
          workstation.extendModules {
            modules = [
              { home-manager.users.someone.jitsusama.pi.harness.settings.sections = { inherit workplace; }; }
              { home-manager.users.someone = more; }
            ];
          }
        );
      declaring = declaringWith { };
      elsewhere = map (check: check.message) (
        refused (
          declaringWith { xdg.configHome = "/srv/kestrel"; } {
            hidden = [ { home = ".local/state/tideline/"; } ];
          }
        )
      );
      refused = home: lib.filter (check: !check.assertion) home.assertions;
      # Each way the settings fail the shape, and the mend said for it.
      mends = [
        {
          settings.sections.Workplace.hidden = [ ];
          mend = "Name the section workplace, spelt so, in sections.";
        }
        {
          settings.Sections.workplace.hidden = [ ];
          mend = "Name the key that holds the sections sections, spelt so.";
        }
        {
          settings.sections.workplace.Hidden = [ ];
          mend = "Name the list hidden, spelt so, in sections.workplace.";
        }
        {
          settings.sections.workplace.hidden = [ { home = "/var/lib/tideline/"; } ];
          mend = "Declare sections.workplace.hidden in that shape, or leave it out.";
        }
        {
          settings.workplace.hidden = [ { home = ".local/state/tideline/"; } ];
          mend = "Move workplace into sections, where the harness reads it, or take it away.";
        }
      ];
      mismended = lib.filter (case: hidden.mend case.settings != case.mend) mends;
      said = map (check: check.message) (
        refused (declaring {
          hidden = [ { home = "/var/lib/tideline/"; } ];
        })
      );
    in
    assert lib.assertMsg (parted == [ ])
      "Nix and the harness part on whether a machine's hidden places are read, where it declares: ${
        lib.concatMapStringsSep "; " (case: case.what) parted
      }.";
    assert lib.assertMsg
      (cases != [ ] && lib.any (case: case.read) cases && lib.any (case: !case.read) cases)
      "The harness's cases of hidden places hold none read, or none refused, so they hold Nix to nothing.";
    assert lib.assertMsg (mismended == [ ])
      "A build refusing a machine's hidden places says another mend than the way they failed asks for: ${
        lib.concatMapStringsSep "; " (
          case: "wanted \"${case.mend}\", said \"${hidden.mend case.settings}\""
        ) mismended
      }. Mend `unshaped` in modules/pi/harness-hidden.nix.";

    holds "pi-harness-hides-only-rows-it-reads"
      "A machine declaring a hidden place out of shape builds (${toString (builtins.length said)} refusals, wanted one naming the shape), or one declaring its places with its config home elsewhere does (${toString (builtins.length elsewhere)}, wanted one naming xdg.configHome), or one declaring its places in shape, or none, is refused."
      (
        builtins.length said == 1
        && lib.hasInfix "a list of at most 16 rows" (lib.head said)
        && lib.hasSuffix "Declare sections.workplace.hidden in that shape, or leave it out." (lib.head said)
        && builtins.length elsewhere == 1
        && lib.hasInfix "xdg.configHome is /srv/kestrel" (lib.head elsewhere)
        && refused (declaringWith { xdg.configHome = "/srv/kestrel"; } { ownMachine = "tern"; }) == [ ]
        &&
          refused (declaring {
            hidden = [ { home = ".local/state/tideline/"; } ];
          }) == [ ]
        && refused (account workstation) == [ ]
      );
}
