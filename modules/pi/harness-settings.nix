# The settings a machine declares for the harness, merged into the config
# file the harness keeps beside pi's at every switch. The harness writes that
# file itself, as its settings change, and a person edits it by hand, so it
# is merged as pi's own settings are (settings.nix) rather than linked.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama.pi.harness) settings;
  hidden = import ./harness-hidden.nix { inherit lib; };
  # Whether this machine declares a place it hides of its own.
  namesHidden = (settings.sections.workplace.hidden or [ ]) != [ ];
  ownConfigHome = "${config.home.homeDirectory}/.config";
in
{
  options.jitsusama.pi.harness.settings = lib.mkOption {
    type = lib.types.submodule { freeformType = (pkgs.formats.json { }).type; };
    default = { };
    example = {
      sections.quest-workflow.budgetWhenCapped = "a-budget";
    };
    description = ''
      Settings merged into the harness's own config file at every switch, as
      `jitsusama.pi.settings` is into pi's: each wins over what the harness
      or a person wrote there, and every other key is kept. Nothing is
      written while none is declared, and a setting taken out of here stays
      in the file until it is taken out there too. The values sit in the
      store, readable by every account, so none may be a secret.

      `sections.workplace.hidden`, the places this machine hides from fenced
      commands of its own, fails the build where it isn't in the shape the
      harness reads, since the harness runs nothing fenced on a machine
      whose rows it can't read. The harness reads them from
      `~/.config/pi/agentic-harness.pi/config.json` alone, the one file its
      fence keeps from every command, so the build fails too where they are
      declared and `xdg.configHome` is anywhere else.

      The build judges a row's shape alone. The harness also refuses, on
      the machine, a row that ends in "/" where the disk holds a file, or
      ends in none where it holds a folder, and a file that isn't JSON or
      holds nothing, whether or not it names a row: a slip made
      there by hand stops fenced work until the file is mended. It refuses
      too a config reached through a link that leads nowhere, or, where a
      config is there, out of the home's `.config` or on through a second
      link, rows or none: the config is made a plain file in plain folders
      under the home's own `.config`, or taken away from where the link
      leads.

      A declared list is the file's list from the next switch, whole: a row
      added to the file by hand leaves at the first switch that declares any
      list, so a machine that declares rows declares every one of them. Only
      a generation that declares no list leaves the file's as it was, so
      going back to one doesn't take a refused row out: declare the row
      mended, or an empty list, or mend the file itself outside the fence.

      They hide a place from the harness's fenced commands and file tools
      alone. A command a secret ask releases reads the harness's published
      list and `jitsusama.passwords.alsoHidden`, so a place to be kept from
      both is named in both. The `pi-fence` program core builds is core's
      own harness, so it reads these rows from the core that first holds
      them; the harness a session's pi loads is installed apart, and reads
      them once the one installed does.
    '';
  };

  config = {
    # A machine whose rows the harness can't read runs nothing fenced
    # (harness-hidden.nix), so rows out of shape stop here, at the build.
    assertions = [
      {
        assertion = hidden.shaped settings;
        message = "jitsusama.pi.harness.settings isn't in the shape the harness reads its hidden places from: sections.workplace, spelt so and in sections, where hidden, spelt so, is ${hidden.rule}. The harness would run nothing fenced on this machine. ${hidden.mend settings}";
      }
      {
        assertion = !namesHidden || config.xdg.configHome == ownConfigHome;
        message = "jitsusama.pi.harness.settings names places for this machine to hide, which the harness reads from ${ownConfigHome}/pi/agentic-harness.pi/config.json alone, and xdg.configHome is ${config.xdg.configHome}, where these settings are written. Nothing would read them, so nothing would be hidden. Leave xdg.configHome at ${ownConfigHome} on this machine, or declare no hidden place.";
      }
    ];

    # A file left not JSON is said and skipped rather than stopping the rest
    # of the switch, since a person edits it by hand.
    home.activation.piHarnessTakesItsSettings = lib.mkIf (settings != { }) (
      lib.hm.dag.entryAfter [ "writeBoundary" ] ''
        run ${
          lib.getExe (
            import ./settings.nix {
              inherit pkgs settings;
              forgets = false;
            }
          )
        } ${lib.escapeShellArg "${config.xdg.configHome}/pi/agentic-harness.pi/config.json"} || :
      ''
    );
  };
}
