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
  # too, as is one declaring there any other setting the harness reads
  # from that file alone (harness-own-alone.nix). Which settings count
  # as declared, and the refusal's words, are judged of that file's own
  # functions, at no machine's cost; that the module asks them is
  # judged of one machine declaring every such setting.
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
      ownAlone = import ./harness-own-alone.nix { inherit lib; };
      moved = {
        xdg.configHome = "/srv/kestrel";
      };
      # Every setting the harness reads from the home's own config alone,
      # declared at once and each turned off: an empty list, a null and
      # a false each cross the module system here and nothing else is
      # declared, so a module that dropped them before it judged would
      # build the machine it should refuse.
      every = {
        workplace = {
          hidden = [ ];
          changeHost = null;
          tokenCommand = null;
          modelProxy = null;
          nestPrograms = [ ];
          changeHostToken = null;
          room = null;
          publicCommits = null;
        };
        fence.repositoryHomes = [ ];
        work.nodeWordFrees = false;
      };
      everyName = map ownAlone.name ownAlone.rows;
      everyElsewhere = map (check: check.message) (refused (sectionsWith moved every));
      # Which of them a machine's settings declare, by the names its
      # refusal would say: each turned on, and a null, a false and an
      # empty list among them, which the home's own config would take as
      # the setting turned off, and a section, or the sections, that are no set, which would take
      # every key under them and are named in the keys' place, `rows`
      # saying how many settings that counts.
      declares = [
        {
          what = "every one of them";
          settings.sections = every;
          names = everyName;
        }
        {
          what = "a change host alone";
          settings.sections.workplace.changeHost = "changes.shoal.example";
          names = [ "sections.workplace.changeHost" ];
        }
        {
          what = "a key's command";
          settings.sections.workplace.tokenCommand = [
            "skiff"
            "print-key"
          ];
          names = [ "sections.workplace.tokenCommand" ];
        }
        {
          what = "a hidden place";
          settings.sections.workplace.hidden = [ { home = ".local/state/tideline/"; } ];
          names = [ "sections.workplace.hidden" ];
        }
        {
          what = "a repository home";
          settings.sections.fence.repositoryHomes = [ "/srv/shoal" ];
          names = [ "sections.fence.repositoryHomes" ];
        }
        {
          what = "a node's word of true";
          settings.sections.work.nodeWordFrees = true;
          names = [ "sections.work.nodeWordFrees" ];
        }
        {
          what = "a key's command of null";
          settings.sections.workplace.tokenCommand = null;
          names = [ "sections.workplace.tokenCommand" ];
        }
        {
          what = "a soak's base alone";
          settings.sections.workplace.modelProxy = "https://models.tideline.example/apis";
          names = [ "sections.workplace.modelProxy" ];
        }
        {
          what = "a nest's programs";
          settings.sections.workplace.nestPrograms = [
            { bin = "skiff"; }
            {
              bin = "run";
              numbered = "ternPart";
            }
          ];
          names = [ "sections.workplace.nestPrograms" ];
        }
        {
          what = "how a token is asked";
          settings.sections.workplace.changeHostToken = {
            command = [
              "skiff"
              "token"
            ];
            variables = {
              token = "TIDE_TOKEN";
              host = "TIDE_HOST";
            };
          };
          names = [ "sections.workplace.changeHostToken" ];
        }
        {
          what = "a cloud machine's layout";
          settings.sections.workplace.room = {
            root = "/atoll";
            store = "reef.git";
          };
          names = [ "sections.workplace.room" ];
        }
        {
          what = "no list for commits bound for a public remote";
          settings.sections.workplace.publicCommits = null;
          names = [ "sections.workplace.publicCommits" ];
        }
        {
          what = "an empty list of a nest's programs";
          settings.sections.workplace.nestPrograms = [ ];
          names = [ "sections.workplace.nestPrograms" ];
        }
        {
          what = "an empty list of hidden places";
          settings.sections.workplace.hidden = [ ];
          names = [ "sections.workplace.hidden" ];
        }
        {
          what = "an empty list of repository homes";
          settings.sections.fence.repositoryHomes = [ ];
          names = [ "sections.fence.repositoryHomes" ];
        }
        {
          what = "a node's word of false";
          settings.sections.work.nodeWordFrees = false;
          names = [ "sections.work.nodeWordFrees" ];
        }
        {
          what = "a work section of null";
          settings.sections.work = null;
          names = [ "sections.work as no set" ];
          rows = 1;
        }
        {
          what = "a workplace section that is a list";
          settings.sections.workplace = [ ];
          names = [ "sections.workplace as no set" ];
          rows = 8;
        }
        {
          what = "another setting of the workplace";
          settings.sections.workplace.ownMachine = "tern";
          names = [ ];
        }
        {
          what = "another section";
          settings.sections.quest-workflow.budgetWhenCapped = "a-budget";
          names = [ ];
        }
        {
          what = "sections that are a list";
          settings.sections = [ ];
          names = [ "sections as no set" ];
          rows = builtins.length ownAlone.rows;
        }
        {
          what = "nothing";
          settings = { };
          names = [ ];
        }
      ];
      misdeclared = lib.filter (
        case:
        ownAlone.names case.settings != case.names
        || builtins.length (ownAlone.declared case.settings) != case.rows or (builtins.length case.names)
      ) declares;
      # Each of those machines is refused with its config home moved
      # where it declares any, and never at the home's own.
      refusedAt =
        configHome: case:
        ownAlone.refuses {
          inherit (case) settings;
          inherit configHome;
          ownConfigHome = "/home/osprey/.config";
        };
      misrefused = lib.filter (
        case: refusedAt "/srv/kestrel" case != (case.names != [ ]) || refusedAt "/home/osprey/.config/" case
      ) declares;
      # The refusal whole, which says what the home's own file goes on
      # saying and no word of what a value would do: for every setting,
      # so each row's words are held in the list's order, and for a
      # section that is no set, named in the place of a key nobody wrote.
      worded = [
        {
          what = "every one of them";
          settings.sections = every;
          wanted = "jitsusama.pi.harness.settings declares sections.workplace.hidden, sections.workplace.changeHost, sections.workplace.tokenCommand, sections.workplace.modelProxy, sections.workplace.nestPrograms, sections.workplace.changeHostToken, sections.workplace.room, sections.workplace.publicCommits, sections.fence.repositoryHomes, sections.work.nodeWordFrees, which the harness reads from /home/osprey/.config/pi/agentic-harness.pi/config.json alone, and xdg.configHome is /srv/kestrel, where these settings are written. Nothing would read them there, so that file, as an earlier switch or a hand left it, and not this machine's settings, would go on saying the places hidden from fenced commands; the host a fence's token is minted for; the command a host resolves its key by; the base a real-model soak sends its requests to; the programs a fence's nest runs outside its Landlock; how a fence's token is asked for and handed on; where a cloud machine keeps what its sessions share; the list commits bound for a public remote are read against; the repository homes kept read-only outside the home folder; whether a node's word frees a tree outright. Leave xdg.configHome at /home/osprey/.config on this machine, or declare none of them and lay what each is to say in that file by hand, outside the fence.";
        }
        {
          what = "a work section of null";
          settings.sections.work = null;
          wanted = "jitsusama.pi.harness.settings declares sections.work as no set, which the harness reads from /home/osprey/.config/pi/agentic-harness.pi/config.json alone, and xdg.configHome is /srv/kestrel, where these settings are written. Nothing would read them there, so that file, as an earlier switch or a hand left it, and not this machine's settings, would go on saying whether a node's word frees a tree outright. Leave xdg.configHome at /home/osprey/.config on this machine, or declare none of them and lay what each is to say in that file by hand, outside the fence.";
        }
      ];
      wordsOf =
        case:
        ownAlone.refusal {
          inherit (case) settings;
          configHome = "/srv/kestrel";
          ownConfigHome = "/home/osprey/.config";
        };
      misworded = lib.filter (case: wordsOf case != case.wanted) worded;
      # Which config homes are the home's own: a closing stroke aside,
      # and no other spelling.
      homes = [
        {
          configHome = "/home/osprey/.config";
          own = true;
        }
        {
          configHome = "/home/osprey/.config/";
          own = true;
        }
        {
          configHome = "/home/osprey/.config//";
          own = true;
        }
        {
          configHome = "/home/osprey/.configs";
          own = false;
        }
        {
          configHome = "/home/osprey";
          own = false;
        }
        {
          configHome = "/srv/kestrel";
          own = false;
        }
      ];
      mishomed = lib.filter (
        case: ownAlone.atOwn case.configHome "/home/osprey/.config" != case.own
      ) homes;
      # What the module is wanted to say of the machine that declares
      # them all with its config home moved.
      everyWanted = ownAlone.refusal {
        settings.sections = every;
        configHome = "/srv/kestrel";
        ownConfigHome = "${atHome.home.homeDirectory}/.config";
      };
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
      # Every such setting declared in shape at the home's own config
      # home, spelt with a closing stroke, so a module that compared the
      # two spellings itself would refuse it, and another setting with
      # the config home moved: both build. A machine at the home's own
      # as it is spelt unasked is `said`, refused once, for its shape.
      atHome = sectionsWith (
        { config, ... }:
        {
          xdg.configHome = "${config.home.homeDirectory}/.config/";
        }
      ) every;
      otherElsewhere = declaringWith moved { ownMachine = "tern"; };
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
    assert lib.assertMsg (misdeclared == [ ])
      "The settings the harness reads from the home's own config alone are counted wrongly for a machine that declares: ${
        lib.concatMapStringsSep "; " (
          case:
          "${case.what} (wanted [${lib.concatStringsSep ", " case.names}], named [${lib.concatStringsSep ", " (ownAlone.names case.settings)}], counting ${toString (builtins.length (ownAlone.declared case.settings))} settings where ${
            toString (case.rows or (builtins.length case.names))
          } were wanted)"
        ) misdeclared
      }. Mend `declaredBy` or `rows` in modules/pi/harness-own-alone.nix.";
    assert lib.assertMsg (misrefused == [ ])
      "A machine is refused, or built, against what it declares of the settings the harness reads from the home's own config alone, where it declares: ${
        lib.concatMapStringsSep "; " (
          case:
          "${case.what} (with its config home moved wanted ${
            lib.boolToString (case.names != [ ])
          }, refused ${lib.boolToString (refusedAt "/srv/kestrel" case)}; at the home's own wanted false, refused ${lib.boolToString (refusedAt "/home/osprey/.config/" case)})"
        ) misrefused
      }. Mend `refuses` in modules/pi/harness-own-alone.nix.";
    assert lib.assertMsg (misworded == [ ])
      "A machine with its config home moved is refused in other words than wanted, where it declares: ${
        lib.concatMapStringsSep "; " (case: "${case.what} (said \"${wordsOf case}\")") misworded
      }. Mend `refusal` or a row's `says` in modules/pi/harness-own-alone.nix, or the words wanted here.";
    assert lib.assertMsg (mishomed == [ ])
      "A config home is taken wrongly as the home's own /home/osprey/.config, or as another: ${
        lib.concatMapStringsSep "; " (
          case: "${case.configHome} (wanted ${lib.boolToString case.own})"
        ) mishomed
      }. Mend `atOwn` in modules/pi/harness-own-alone.nix.";
    assert lib.assertMsg (everyElsewhere == [ everyWanted ])
      "A machine declaring every setting the harness reads from the home's own config alone, each turned off, with its config home elsewhere isn't refused once in harness-own-alone.nix's words for them all: wanted \"${everyWanted}\", said [${
        lib.concatMapStringsSep ", " (said: "\"${said}\"") everyElsewhere
      }]. Mend the second assertion in modules/pi/harness-settings.nix, which is to hand `refuses` and `refusal` the machine's settings and both config homes, untouched.";

    holds "pi-harness-hides-only-rows-it-reads"
      "A machine declaring a hidden place out of shape builds (${toString (builtins.length said)} refusals, wanted one naming the shape), or one naming its list under a slipped key isn't told that slip's mend (${toString (builtins.length slipSaid)} refusals, wanted one ending by it), or one declaring every setting the harness reads from the home's own config alone at its own config home, spelt with a closing stroke, is refused (${toString (builtins.length (refused atHome))}), or one declaring another setting with its config home elsewhere is (${toString (builtins.length (refused otherElsewhere))}), or one declaring none is (${toString (builtins.length (refused (account workstation)))}). Mend the two assertions in modules/pi/harness-settings.nix, whose first ends by hidden.mend of the settings and whose second says harness-own-alone.nix's refusal."
      (
        builtins.length said == 1
        && lib.hasInfix "a list of at most 16 rows" (lib.head said)
        && lib.hasSuffix "Declare sections.workplace.hidden in that shape, or leave it out." (lib.head said)
        && builtins.length slipSaid == 1
        && lib.hasSuffix "Name the list hidden, spelt so, in sections.workplace." (lib.head slipSaid)
        && refused atHome == [ ]
        && refused otherElsewhere == [ ]
        && refused (account workstation) == [ ]
      );
}
