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
  # The places this machine declares it hides of its own.
  rows = settings.sections.workplace.hidden or [ ];
  namesHidden = rows != [ ];
  # What the harness reads from the home's own config alone, and what
  # is asked of it for this machine (harness-own-alone.nix), which
  # judges and words the refusal whole.
  ownAlone = import ./harness-own-alone.nix { inherit lib; };
  ownAloneAsked = {
    inherit settings;
    inherit (config.xdg) configHome;
    ownConfigHome = "${config.home.homeDirectory}/.config";
  };
  file = "${config.xdg.configHome}/pi/agentic-harness.pi/config.json";
  # Whether the file is one config holding the declared list, whole.
  took = "length == 1 and .[0].sections.workplace.hidden == $rows";
  unlaid = "pi-harness: ${file} doesn't hold the places this machine declares it hides of its own (${toString (builtins.length rows)}) after its settings were laid, so the harness would hide none of them, or run nothing fenced, and the switch ends as failed, its other steps done. Mend the file by hand, outside the fence, where pi-settings said above that it isn't one JSON object, make it a plain file where pi-settings said it is a link, or see that this account can write it and its folder, then switch again.";
  # The entry that asks whether the file holds the rows.
  holds = "piHarnessHoldsItsRows";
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
      in the file until it is taken out there too, but for an entry of a
      list still declared, which leaves with it, since a declared list is
      the file's list whole. The values sit in the store, readable by every
      account, so none may be a secret.

      `sections.workplace.hidden`, the places this machine hides from fenced
      commands of its own, fails the build where it isn't in the shape the
      harness reads, since the harness runs nothing fenced on a machine
      whose rows it can't read. The harness reads them from
      `~/.config/pi/agentic-harness.pi/config.json` alone, the one file its
      fence keeps from every command, so the build fails too where they are
      declared and `xdg.configHome` is anywhere else, its closing strokes
      aside. The same holds for
      `sections.workplace.changeHost`, `sections.workplace.tokenCommand`,
      `sections.workplace.modelProxy`, `sections.workplace.nestPrograms`,
      `sections.workplace.changeHostToken`, `sections.workplace.room`,
      `sections.workplace.publicCommits`,
      `sections.fence.repositoryHomes` and `sections.work.nodeWordFrees`:
      the host a fence's token is minted for, the command a host's key is
      resolved by, the base a real-model soak sends its requests to, the
      programs a fence's nest runs outside its Landlock, how a fence's
      token is asked for and handed on, where a cloud machine keeps what
      its sessions share, the list commits bound for a public remote are
      read against, the repository homes kept
      read-only outside the home folder and whether a node's word frees a
      tree outright, which the harness reads from that file alone too.
      Each counts as declared where it is there at all, a null or an empty
      list included, since either turns a setting off only where it is
      read; and a section declared as anything but a set declares every
      one of its own, as `sections` declared so declares them all, each
      named as no set in the refusal. A machine whose config home is
      elsewhere declares
      none of them, and what each is to say is laid in that file by hand,
      outside the fence.

      The build judges a row's shape alone. The harness also refuses, on
      the machine, a row the disk doesn't bear out: one that ends in "/"
      where the disk holds a file, or ends in none where it holds a folder;
      one whose place is a link, whatever it leads to, so a link that is
      meant is named by where it leads; and one spelt in another case, or
      with its marks composed otherwise, than the disk spells its place,
      as a Mac's volume lets it be. It refuses a file that isn't JSON or
      holds nothing, whether or not it names a row: a slip made there by
      hand stops fenced work until the file is mended. It refuses too a
      config reached through a link that leads nowhere, or, where a config
      is there, out of the home's `.config`, on through a second link, or
      back out of a folder its target names, rows or none: the config is
      made a plain file in plain folders under the home's own `.config`,
      or taken away from where the link leads, and the link with it, since
      the next switch of a machine that declares settings may write the
      config there again. A config that is itself a link is left as it
      is by a switch, which says so, rather than made a plain file
      holding what the link led to with nobody having read it; a link
      that leads nowhere holds nothing to read, so a switch lays the
      plain file in its place.

      A folder a row names is made before a fenced command runs where a
      command could write there, which is below a hidden folder of the
      home's top and outside every read-only path, so that none can lay a
      file or a link in its place first. It is made only where each folder
      above it stands, none of them a link. A file
      a row names is never made: a fenced command that makes a folder or a
      link at its place stops fenced work until that is taken away outside
      the fence, and what the row's program writes through such a link
      before the rows are next read lands where the link leads, which the
      command that laid it reads. A link at a folder above a row's place
      is not looked for, since a person's own may stand there, so a row is
      safest named where every folder above it already stands.

      A declared list is the file's list from the next switch, whole: a row
      added to the file by hand leaves at the first switch that declares any
      list, so a machine that declares rows declares every one of them. Only
      a generation that declares no list leaves the file's as it was, so
      going back to one doesn't take a refused row out: declare the row
      mended, or an empty list, or mend the file itself outside the fence.
      A switch of a machine that declares rows ends as failed, saying so,
      where the file doesn't hold them once its settings are laid, as where
      the file isn't one JSON object or can't be written, rather than end
      as done with a place left shown. It is asked after every other step
      of the account's switch, so none of them is lost to it, and fails
      so at each switch and boot until the file is mended.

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
        assertion = !ownAlone.refuses ownAloneAsked;
        message = ownAlone.refusal ownAloneAsked;
      }
    ];

    # A file left not one JSON object, or a link, is said and skipped
    # rather than stopping the rest of the switch, since a person edits
    # it by hand.
    home.activation.piHarnessTakesItsSettings = lib.mkIf (settings != { }) (
      lib.hm.dag.entryAfter [ "writeBoundary" ] ''
        run ${
          lib.getExe (
            import ./settings.nix {
              inherit pkgs settings;
              forgets = false;
              leavesLinks = true;
            }
          )
        } ${lib.escapeShellArg file} || :
      ''
    );

    # Where this machine declares places it hides, a file that doesn't hold
    # them once its settings are laid fails the switch, said: the harness
    # would hide none of them, or run nothing fenced, and a switch ending
    # as done would say neither. Home Manager runs its entries as one
    # script that ends at the first to fail, so this one is sorted after
    # every other, and its stop loses none of them. Kept in Nix as a
    # splice of the file and the rows.
    home.activation.${holds} = lib.mkIf namesHidden (
      lib.hm.dag.entryAfter (lib.remove holds (lib.attrNames config.home.activation)) ''
        run ${lib.getExe pkgs.jq} -se --argjson rows ${lib.escapeShellArg (builtins.toJSON rows)} ${lib.escapeShellArg took} ${lib.escapeShellArg file} > /dev/null 2>&1 || {
          errorEcho ${lib.escapeShellArg unlaid}
          exit 1
        }
      ''
    );
  };
}
