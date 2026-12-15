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
  # the option names for a row the harness refuses. A machine declaring
  # rows has its switch fail where the file doesn't hold them after, by
  # an entry of its own sorted after every other, so the stop loses none
  # of them: the two entries are run as they are laid, over a config the
  # test names, with stand-ins for the two words Home Manager gives them,
  # under its `set`, and with this system's builds of the two programs
  # they name, since the workstation is always Linux.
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
          leavesLinks = true;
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
          leavesLinks = true;
        }
      );
      activated = lib.getExe (
        import ./settings.nix {
          inherit (workstation) pkgs;
          inherit settings;
          forgets = false;
          leavesLinks = true;
        }
      );
      entries = home.home.activation;
      script = entries.piHarnessTakesItsSettings.data or "";
      asked = entries.${holds}.data or "";
      holds = "piHarnessHoldsItsRows";
      others = lib.remove holds (lib.attrNames entries);
      # The entries the stop isn't sorted after, and those sorted after it.
      unawaited = lib.subtractLists (entries.${holds}.after or [ ]) others;
      later = lib.filter (name: lib.elem holds entries.${name}.after) others;
      laid = pkgs.writeText "pi-harness-takes-its-settings-laid.sh" (
        ''
          set -eu
          run() { "$@"; }
          errorEcho() { echo "$@" >&2; }
        ''
        +
          lib.replaceStrings
            [
              "/home/someone${file}"
              (builtins.unsafeDiscardStringContext activated)
              (builtins.unsafeDiscardStringContext (lib.getExe workstation.pkgs.jq))
            ]
            [
              "\"$1\""
              program
              (lib.getExe pkgs.jq)
            ]
            (builtins.unsafeDiscardStringContext (script + asked))
      );
      rowless =
        (account (
          workstation.extendModules {
            modules = [
              {
                home-manager.users.someone.jitsusama.pi.harness.settings.sections.quest-workflow.budgetWhenCapped =
                  "a-budget";
              }
            ];
          }
        )).home.activation;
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
    assert lib.assertMsg
      (
        lib.hasInfix "|| :" script
        && lib.hasInfix "/home/someone${file}" script
        && lib.hasInfix "/home/someone${file}" asked
        && lib.hasInfix "exit 1" asked
      )
      "A harness config left not JSON would stop the rest of the switch before it is asked whether it holds the machine's rows, or the activation names another file than the check runs it over. Keep the settings program's failure skipped in modules/pi/harness-settings.nix, and the file it is given the home's own.";
    assert lib.assertMsg
      (unawaited == [ ] && later == [ ] && (entries.${holds}.before or [ "" ]) == [ ])
      "A switch failing over its harness config would lose a step of the account's switch: Home Manager runs its entries as one script that ends at the first to fail, and ${holds} ${
        if unawaited != [ ] then
          "isn't sorted after ${toString unawaited}"
        else
          "is sorted before another (${toString later}), by that entry's word or its own"
      }. Sort it after every other entry in modules/pi/harness-settings.nix, and sort none after it.";
    assert lib.assertMsg (mac.home.activation ? ${holds})
      "A Mac declaring places it hides isn't asked whether its harness config holds them after its switch. Lay ${holds} on a Mac too in modules/pi/harness-settings.nix.";
    assert lib.assertMsg
      (lib.hasInfix "|| :" (rowless.piHarnessTakesItsSettings.data or "") && !(rowless ? ${holds}))
      "A machine declaring settings and no hidden place has its switch stopped by its harness config, or isn't given the settings program. Ask whether the rows took only where rows are declared, in modules/pi/harness-settings.nix.";
    assert lib.assertMsg (
      !(account workstation).home.activation ? piHarnessTakesItsSettings
    ) "A machine declaring no harness settings still has its config written.";
    pkgs.runCommandLocal "pi-harness-takes-its-settings" { nativeBuildInputs = [ pkgs.jq ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/pi-harness-takes-its-settings.sh} ${program} ${emptied} ${laid}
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
  # too, as is one declaring there the change host, the key's command or
  # the node's word freeing a tree, which the harness reads from that file
  # alone as well.
  pi-harness-hides-only-rows-it-reads =
    let
      hidden = import ./harness-hidden.nix { inherit lib; };
      cases = lib.importJSON ../../harness/tests/lib/internal/workplace/hidden-cases.json;
      declared = case: case.config or { sections = { inherit (case) workplace; }; };
      parted = lib.filter (case: hidden.shaped (declared case) != (case.built or case.read)) cases;
      sectionsWith =
        more: sections:
        account (
          workstation.extendModules {
            modules = [
              { home-manager.users.someone.jitsusama.pi.harness.settings = { inherit sections; }; }
              { home-manager.users.someone = more; }
            ];
          }
        );
      declaringWith = more: workplace: sectionsWith more { inherit workplace; };
      declaring = declaringWith { };
      elsewhere = map (check: check.message) (
        refused (
          declaringWith moved {
            hidden = [ { home = ".local/state/tideline/"; } ];
          }
        )
      );
      # The change host and the key's command are read from the home's own
      # config alone as well, so each is held to the same home.
      keyed = {
        changeHost = "changes.shoal.example";
        tokenCommand = [
          "skiff"
          "print-key"
        ];
      };
      moved = {
        xdg.configHome = "/srv/kestrel";
      };
      keyedElsewhere = map (check: check.message) (refused (declaringWith moved keyed));
      # Each setting read so, declared alone with the config home moved,
      # by the one name its refusal says: a null among them, which the
      # home's own config would take as the setting turned off.
      alone = {
        "sections.workplace.changeHost" = {
          workplace.changeHost = keyed.changeHost;
        };
        "sections.workplace.tokenCommand" = {
          workplace.tokenCommand = null;
        };
        "sections.work.nodeWordFrees" = {
          work.nodeWordFrees = true;
        };
      };
      unsaidAlone = lib.filter (
        name:
        let
          said = map (check: check.message) (refused (sectionsWith moved alone.${name}));
        in
        builtins.length said != 1
        || !lib.hasInfix "declares ${name}, which the harness reads" (lib.head said)
      ) (lib.attrNames alone);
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
        {
          settings = [ ];
          mend = "Declare the settings as a set.";
        }
        {
          settings.version = "one";
          mend = "Declare version as a number, or leave it out.";
        }
        {
          settings.sections = [ ];
          mend = "Declare sections as a set, each section a name in it.";
        }
        {
          settings.sections.workplace = [ ];
          mend = "Declare sections.workplace as a set of its keys.";
        }
        # Two slips at once are said by the mend of the one `unshaped`
        # asks after first, so a person mends them in its order.
        {
          settings = {
            version = "one";
            sections.Workplace.hidden = [ ];
          };
          mend = "Declare version as a number, or leave it out.";
        }
        {
          settings = {
            sections.workplace.Hidden = [ ];
            workplace.hidden = [ { home = ".local/state/tideline/"; } ];
          };
          mend = "Name the list hidden, spelt so, in sections.workplace.";
        }
      ];
      mismended = lib.filter (case: hidden.mend case.settings != case.mend) mends;
      said = map (check: check.message) (
        refused (declaring {
          hidden = [ { home = "/var/lib/tideline/"; } ];
        })
      );
      # A way of failing whose mend no fixed sentence of the module's ends
      # with, so the module's refusal is held to the mend of the way it failed.
      slipSaid = map (check: check.message) (
        refused (declaring {
          Hidden = [ ];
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
      "A machine declaring a hidden place out of shape builds (${toString (builtins.length said)} refusals, wanted one naming the shape), or one naming its list under a slipped key isn't told that slip's mend (${toString (builtins.length slipSaid)} refusals, wanted one ending by it), or one declaring its places with its config home elsewhere does (${toString (builtins.length elsewhere)}, wanted one naming xdg.configHome), or its refusal doesn't name the setting and what goes unhidden, or one declaring its change host and its key's command there does, or isn't told what each would do without (${toString (builtins.length keyedElsewhere)} refusals, wanted one naming both), or one declaring one such setting alone there isn't refused by that setting's name (${lib.concatStringsSep ", " unsaidAlone}), or one declaring its places in shape, those settings at its own config home, an empty list of places or another setting with its config home elsewhere, or none, is refused. Mend the two assertions in modules/pi/harness-settings.nix, whose first ends by hidden.mend of the settings."
      (
        builtins.length said == 1
        && lib.hasInfix "a list of at most 16 rows" (lib.head said)
        && lib.hasSuffix "Declare sections.workplace.hidden in that shape, or leave it out." (lib.head said)
        && builtins.length slipSaid == 1
        && lib.hasSuffix "Name the list hidden, spelt so, in sections.workplace." (lib.head slipSaid)
        && builtins.length elsewhere == 1
        && lib.hasInfix "xdg.configHome is /srv/kestrel" (lib.head elsewhere)
        && lib.hasInfix "declares sections.workplace.hidden, which the harness reads" (lib.head elsewhere)
        && lib.hasInfix "left it: none of these places would be hidden. Leave" (lib.head elsewhere)
        && builtins.length keyedElsewhere == 1
        && lib.hasInfix "declares sections.workplace.changeHost, sections.workplace.tokenCommand, which" (
          lib.head keyedElsewhere
        )
        && lib.hasInfix "left it: no fence token would be minted for this change host; no host would resolve its key by this command. Leave" (
          lib.head keyedElsewhere
        )
        && unsaidAlone == [ ]
        && refused (declaring keyed) == [ ]
        && refused (sectionsWith { } { work.nodeWordFrees = true; }) == [ ]
        && refused (declaringWith moved { hidden = [ ]; }) == [ ]
        && refused (declaringWith moved { ownMachine = "tern"; }) == [ ]
        &&
          refused (declaring {
            hidden = [ { home = ".local/state/tideline/"; } ];
          }) == [ ]
        && refused (account workstation) == [ ]
      );
}
