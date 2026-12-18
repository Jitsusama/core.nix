# What more than one of the folder's checks uses: stand-ins, the shell as the
# account gets it, and the harnesses that run the shell offscreen or on niri.
# Each place's file takes what it needs of these by name, as do the reader's,
# mpv's, Inkscape's and Spotify's launcher checks, which import it with the
# arguments every folder's checks get.
# Long because its harnesses, the shell offscreen and the shell on niri, are
# each made of the one reading here of the account's shell and its stand-ins,
# which a file apiece would have to be handed whole.
{
  account,
  bareNixos,
  graphical,
  lib,
  pkgs,
  self,
  shellFolderLint,
  ...
}:
let
  # What each file the checks copy imports of the shell's own (imports.nix).
  imports = import ./imports.nix;
  # A path under modules/quickshell, as an import in a file in folder names it.
  # One climbing out of the folder keeps its leading .., so it names no file
  # there rather than stopping evaluation.
  under =
    folder: path:
    lib.concatStringsSep "/" (
      lib.foldl' (
        kept: part:
        if part == ".." && kept != [ ] && lib.last kept != ".." then lib.init kept else kept ++ [ part ]
      ) [ ] (lib.filter (part: part != "" && part != ".") (lib.splitString "/" "${folder}/${path}"))
    );
  # Each import a QML or JavaScript file placed at file in the shell's
  # folder names, as written and as the shell's folder places it.
  importsOf =
    source: file:
    lib.concatMap (
      line:
      let
        named = builtins.match "[[:space:]]*[.]?import[[:space:]]+\"([^\"]+)\".*" line;
      in
      if named == null then
        [ ]
      else
        [
          {
            written = lib.head named;
            placed = under (dirOf file) (lib.head named);
          }
        ]
    ) (lib.splitString "\n" (builtins.readFile source));
  # What a QML or JavaScript file placed at file in the shell's folder
  # imports of the shell's own, as its source says.
  importingFrom = source: file: lib.unique (map (named: named.placed) (importsOf source file));
  # What one of the shell's own files imports of the shell's own.
  importing = file: importingFrom (../. + "/${file}") file;
  # Every file the walk from files reaches through the table, each once,
  # sorted.
  everyWith =
    table: files:
    let
      bring =
        seen: file:
        if lib.elem file seen then seen else lib.foldl' bring (seen ++ [ file ]) (table.${file} or [ ]);
    in
    lib.sort lib.lessThan (lib.foldl' bring [ ] files);
  # Of the files a walk reached, those whose imports aren't what the table
  # says, in whatever order its row lists them.
  wrongIn =
    table:
    lib.filter (
      file:
      (lib.hasSuffix ".qml" file || lib.hasSuffix ".js" file)
      && file != "Options.qml"
      && lib.sort lib.lessThan (importing file) != lib.sort lib.lessThan (table.${file} or [ ])
    );
  # The files the walk from files reaches whose imports aren't what the
  # table says, which copiedWith refuses.
  wrongWith = table: files: wrongIn table (everyWith table files);
  # Copies each file a check names into the folder it runs in, where the
  # shell's folder holds it, with everything it imports, once each. A file
  # whose imports aren't what imports.nix says, in whatever order its row
  # lists them, fails the check instead, naming what differs, so the table
  # can't drift from the files. The launcher's words.json is the one its
  # places' files join to (launcher/words.nix), as the shell reads it.
  # Options.qml, which the account's configuration writes, is a stand-in
  # holding only whether reports are on, and they're off, as on a machine
  # that hasn't chosen, for a check whose files say a line by it
  # (Presented.rowShown), that no card is drawn as a notice comes, as on
  # a machine with the margin's cat (pieces/Waiting.qml reads it), and a
  # name for the
  # program that copies a look's whole file out, which no check here runs
  # (Now.qml's wholeCopier; the real one is run through its doors by a
  # check of its own, which also holds the account's Options to it). The
  # table is given, so a check can give it another
  # (core.nix's a-check-copies-what-each-file-imports).
  copiedWith =
    table: files:
    let
      every = everyWith table files;
      wrong = wrongIn table every;
      folders = lib.unique (lib.filter (folder: folder != ".") (map dirOf every));
      words = (import ../launcher/words.nix).file;
      options = singleton "Options.qml" ''
        readonly property bool reports: false
        readonly property string lookWhole: "/stood/bin/look-whole"
        readonly property var notices: ({ cards: false })
      '';
      source =
        file:
        if file == "launcher/words.json" then
          words
        else if file == "Options.qml" then
          options
        else
          ../. + "/${file}";
    in
    if wrong == [ ] then
      lib.concatStringsSep "\n" (
        lib.optional (folders != [ ]) "mkdir -p ${lib.concatStringsSep " " folders}"
        ++ map (file: "cp ${source file} ${file}") every
      )
    else
      ''
        # Named in full, since a program's check that fails here lives in another folder.
        echo "modules/quickshell/checks/imports.nix doesn't say what these import:" \
          "${lib.concatStringsSep ", " wrong}" \
          "(under modules/quickshell; make each one's row there list what it imports)" >&2
        exit 1
      '';
  copied = copiedWith imports;
  # The shell's files a program's step in the launcher is drawn from, as
  # Applications.qml holds it, for the reader's, mpv's and Inkscape's
  # checks. imports.nix sees only a file's import lines, so a type taken
  # from its own folder or through `import qs` is named here by hand, as
  # Applications.qml takes Provider, ReadyRows and its three parts beside it
  # (ApplicationsPlaying, ApplicationsRecents and ApplicationsWindows), and
  # a program's own file takes Listed and Words. What each imports comes with it, guarded.
  programRoots = [
    "Copied.qml"
    "Daemon.qml"
    "Files.qml"
    "Options.qml"
    "Words.qml"
    "launcher/Applications.qml"
    "launcher/ApplicationsPlaying.qml"
    "launcher/ApplicationsRecents.qml"
    "launcher/ApplicationsWindows.qml"
    "launcher/Listed.qml"
    "launcher/Provider.qml"
    "launcher/ReadyRows.qml"
    "launcher/Recents.qml"
    "launcher/words.json"
  ];
  # Copies a program's step in the launcher: the roots, then the program's
  # own files, by where the shell's folder holds each, with every shell file
  # they import and what that imports, guarded as copied guards it, so an
  # import added to Reader.js comes with it, as it does when the account's
  # shell is made. An import the shell's folder doesn't hold as a file, nor
  # the program, fails the check instead, naming the file, the import as
  # written and what to do for its kind: a missing file, a folder, one
  # above the shell's folder, or one written from the root. So does an own
  # file given by anything but its plain place there, which would be copied
  # elsewhere. The table and the roots are given, so a check can give it
  # others: Spotify's, whose files nothing reaches through Applications.qml,
  # and core.nix's a-check-copies-what-each-file-imports.
  programStepWith =
    table: roots: own:
    let
      placed = lib.attrNames own;
      found = lib.concatLists (
        lib.mapAttrsToList (file: source: map (one: one // { inherit file; }) (importsOf source file)) own
      );
      shells = lib.filter (file: !(lib.elem file placed)) (lib.unique (map (one: one.placed) found));
      climbs = file: lib.elem ".." (lib.splitString "/" file);
      # The program's own files given by anything but their plain place in
      # the shell's folder (none climbing, none from the root, no . or
      # empty part), which would be copied elsewhere than where it is said.
      outside = lib.filter (file: climbs file || under "." file != file) placed;
      rooted = one: lib.hasPrefix "/" one.written;
      # Why the shell's folder can't give a check what an import names, and
      # what can be done instead, or null when it can. A file above the
      # shell's folder can't be given even as the program's own.
      unheld =
        file:
        let
          path = ../. + "/${file}";
        in
        if climbs file then
          "above modules/quickshell, where a check can't be given a file; move it in"
        else if !(builtins.pathExists path) then
          "not in modules/quickshell; fix the import, or add it to the program's own files as ${file}"
        else if builtins.readFileType path != "regular" then
          "a folder; import a JavaScript file by name, or a type through qs with its file in programRoots (modules/quickshell/checks/helpers.nix)"
        else
          null;
      strays = lib.filter (
        one: rooted one || climbs one.placed || !(lib.elem one.placed placed) && unheld one.placed != null
      ) found;
      why =
        one:
        if rooted one then
          "written from the root, where a check can't be given a file; write it from this file"
        else
          unheld one.placed;
      said = one: "the program's file at ${one.file} imports \"${one.written}\": ${why one}";
      saidOutside =
        file:
        "the program's own file given as \"${file}\": not its plain place in modules/quickshell; give it as that place, as launcher/Reader.js";
      folders = lib.unique (lib.filter (folder: folder != ".") (map dirOf placed));
    in
    if strays == [ ] && outside == [ ] then
      lib.concatStringsSep "\n" (
        [ (copiedWith table (lib.unique (roots ++ shells))) ]
        ++ lib.optional (folders != [ ]) "mkdir -p ${lib.escapeShellArgs folders}"
        ++ lib.mapAttrsToList (file: source: "cp ${source} ${lib.escapeShellArg file}") own
      )
    else
      ''
        echo "A program's own files can't be given to the check as they are:" >&2
        ${lib.concatMapStrings (file: "echo ${lib.escapeShellArg (saidOutside file)} >&2\n") outside}
        ${lib.concatMapStrings (one: "echo ${lib.escapeShellArg (said one)} >&2\n") strays}
        exit 1
      '';
  programStep = programStepWith imports programRoots;
  # Runs a test that times itself in Qt's engine, in a fresh process each
  # time, until one is fast enough. How fast the engine runs the same code
  # differs from one process to the next by as much as half, while a
  # slower search slows every process, so the fastest of five is what's
  # judged (tests/lib/qml-in-time.sh).
  timedQml = file: ''
    ${shellFolderLint}
    ${lib.getExe pkgs.bash} ${../../../tests/lib/qml-in-time.sh} ${pkgs.qt6.qtdeclarative} ${file}
  '';
  # A stand-in for one of the shell's singletons, holding only what a check
  # needs of it.
  singleton =
    name: body:
    pkgs.writeText name ''
      pragma Singleton
      import Quickshell
      import QtQuick
      Singleton { ${body} }
    '';
  # Quickshell's runner, the one the account's shell runs on.
  qs = lib.getExe' graphical.pkgs.quickshell "qs";
  # The daemon Machine's answers come from, run over a check's own /proc.
  machine = pkgs.callPackage ../../machine/package.nix { };
  programs = pkgs.callPackage ../../programs/package.nix { };
  # The daemon For You's looks come from, watching the looks folder.
  toDo = pkgs.callPackage ../../to-do/package.nix { };
  # The daemon the launcher's windows come from, hearing a check's own niri.
  windows = pkgs.callPackage ../../windows/package.nix { };
  # Every QML file the shell and the modules beside it draw, its tests left
  # out, each by its name under modules/ and its path to read: a module's
  # surface is drawn in the theme as the shell's own are. They're taken by a
  # fileset's filter for QML, which names no other file of modules/, so
  # changed-checks keeps no folder's checks.nix for the checks reading them.
  everyShellFile =
    map
      (path: {
        name = lib.removePrefix "./" (lib.path.removePrefix ../../. path);
        inherit path;
      })
      (
        lib.filter (path: !(lib.hasInfix "/tests/" (toString path))) (
          lib.fileset.toList (lib.fileset.fileFilter (file: file.hasExt "qml") ../../.)
        )
      );
  # The launcher's maths, a QML module the shell imports as Maths
  # (maths/package.nix), and where Qt finds it.
  mathsModules = "${pkgs.callPackage ../maths/package.nix { }}/lib/qt-6/qml";
  # Fonts for a shell drawn offscreen, which needs none of its own.
  noFonts = pkgs.makeFontsConf { fontDirectories = [ ]; };
  # The account's shell as it gets it, laid out in qs, with Slack's rows and
  # the greeter beside it, for a check to read every file of.
  shellAsGiven =
    let
      files =
        lib.filterAttrs (name: _: lib.hasPrefix "quickshell/" name)
          (account graphical).xdg.configFile;
    in
    ''
      ${lib.concatLines (
        lib.mapAttrsToList (name: file: ''
          mkdir -p "$(dirname ${lib.escapeShellArg name})"
          cp ${file.source} ${lib.escapeShellArg name}
        '') files
      )}
      mv quickshell qs
      # Slack's conversation's row and a message's, Now's Slack piece and
      # what its program row says are installed only where a machine brings
      # Slack, as no example does, so they're read here as if one had.
      mkdir -p qs/launcher qs/pieces
      cp ${../../slack/SlackConversation.qml} qs/SlackConversation.qml
      cp ${../../slack/SlackMessage.qml} qs/SlackMessage.qml
      cp ${../../slack/SlackMessage.js} qs/SlackMessage.js
      cp ${../../slack/SlackRows.qml} qs/SlackRows.qml
      cp ${../../slack/SlackUnreads.qml} qs/SlackUnreads.qml
      cp ${../../slack/SlackUnreads.js} qs/SlackUnreads.js
      cp ${../../slack/SlackReadThere.js} qs/SlackReadThere.js
      cp ${../../slack/NewSlack.qml} qs/pieces/slack.qml
      cp ${../../slack/SlackProgram.qml} qs/launcher/slack-program.qml
      # The VMs come with a workstation's libvirt, which the account here
      # isn't, so its provider and what it imports are read as if it were.
      cp ${../../libvirt/Machines.qml} qs/launcher/vms.qml
      cp ${../../libvirt/Machines.js} qs/launcher/Machines.js
      # What the receptors caught comes with a workstation's to-do daemon,
      # which the account here isn't, so it's read as if it were.
      cp ${../../to-do/Caught.qml} qs/launcher/caught.qml
      cp ${../../to-do/Caught.js} qs/launcher/Caught.js
      # The record of open work's row comes only where its page is laid,
      # which the account here doesn't, so it's read as if it were.
      cp ${../../open-quests/OpenWork.qml} qs/launcher/open-work.qml
      # Neovim's and Chrome's acts are installed only where a machine brings
      # Neovim or Chrome, as the graphical example doesn't, so they're read
      # here as if one had.
      cp ${../../neovim/NeovimProgram.qml} qs/launcher/neovim.qml
      cp ${../../neovim/NeovimOpening.js} qs/launcher/NeovimOpening.js
      cp ${../../neovim/Neovim.js} qs/launcher/Neovim.js
      cp ${../../chrome/ChromeProgram.qml} qs/launcher/chrome.qml
      cp ${../../chrome/ChromeDownloads.js} qs/launcher/ChromeDownloads.js
      cp ${../../chrome/Tabs.qml} qs/launcher/tabs.qml
      # The greeter runs beside the account's files, as greetd's module lays
      # them out, with what it's built with standing in.
      cp ${
        pkgs.replaceVars ../../greetd/greeter.qml {
          accounts = builtins.toJSON [
            {
              name = "someone";
              called = "Someone";
            }
          ];
          session = builtins.toJSON [ "niri-session" ];
          analyze = "systemd-analyze";
        }
      } qs/greeter.qml
    '';

  # The account's shell on its real niri, with its own configuration,
  # nested in a headless sway in the sandbox rather than in a machine
  # (tests/lib/nested-niri.sh): a command run against it, which starts the
  # shell from the folder its root is in, as quickshell, and logs to logs.
  # The account says what its shell does, as the desktop test's does, and
  # counts as away after so many seconds of nothing typed or moved. Its
  # notices daemon serves the bus beside it, started as its unit would be
  # (modules/quickshell/tests/notices-beside.sh), logging to logs.
  shellOnNiri =
    {
      name,
      away,
      command,
      # The shell's root file, or null for the account's whole shell.
      root ? null,
      # What more the command runs, besides niri, the shell and a bus.
      inputs ? [ ],
      # What more the account's shell is given, as a stand-in for a program.
      shell ? { },
      # What more its configuration holds, each file by its path there, as
      # what a provider given to the shell reads beside it.
      beside ? { },
      # The screen's size, as 2880x1800, or null for nested-niri.sh's own.
      size ? null,
    }:
    let
      home = account (bareNixos [
        self.nixosModules.graphical
        {
          home-manager.users.someone.jitsusama.quickshell = lib.mkMerge [
            {
              reports = true;
              notices.away = away;
              # The cases on niri hold the arrival line's cards, which a
              # machine set to show them still draws (`notices.reach`), so
              # their shells are set so unless a check says otherwise.
              notices.reach = lib.mkDefault "urgent";
              # And they press Super+N for the list of notices, which a
              # machine set to it still opens (`notices.opens`); the
              # letter it opens otherwise is held offscreen and in the
              # desktop's VM (tests/now-moment.qml, tests/letters.qml).
              notices.opens = lib.mkDefault "list";
              # A caret that holds still, as the desktop test's does, so a
              # launcher left still draws nothing.
              caret.fade = 0;
            }
            shell
          ];
        }
      ]);
      # The shell, niri's configuration, and the theme the shell reads its
      # colours from. A loaded builder can stall the shell past niri's
      # repeat delay between a key's press and its release, and Qt then
      # repeats the key: one k moved a list's cursor two lines. No check
      # here holds a key, so none repeats.
      given =
        lib.filterAttrs (
          name: _:
          lib.any (folder: lib.hasPrefix folder name) [
            "quickshell/"
            "niri/"
            "jitsusama/"
          ]
        ) home.xdg.configFile
        // {
          "niri/keyboard.kdl".source = pkgs.writeText "keyboard.kdl" ''
            input {
                keyboard {
                    repeat-delay 60000
                }
            }
          '';
        }
        // lib.mapAttrs (_: source: { inherit source; }) beside;
      inherit (pkgs) mesa;
      # A setting of the account's shell unit, by its name: the last assignment of it in
      # its Environment, as systemd takes the last, each entry's words split at its spaces.
      # systemd also reads quotes, escapes, tabs, newlines and % specifiers, and resets the
      # list at an empty entry, so an entry holding any of them fails the evaluation rather
      # than being misread. So does a setting the unit no longer sets, or unsets, which systemd does
      # last, by its bare name or by the very assignment taken, the two ways systemd.exec(5)
      # says remove it. Only the settings named below are carried; the unit's others aren't.
      unitSets =
        setting:
        let
          asked = "${setting}=";
          unit = home.systemd.user.services.quickshell.Service;
          given = lib.toList (unit.Environment or [ ]);
          unsetting = lib.toList (unit.UnsetEnvironment or [ ]);
          misread =
            entry:
            entry == ""
            || lib.any (mark: lib.hasInfix mark entry) [
              "\""
              "'"
              "\\"
              "\t"
              "\n"
              "%"
            ];
          unread = lib.findFirst misread null (given ++ unsetting);
          words = lib.concatMap (lib.splitString " ");
          said = lib.findFirst (lib.hasPrefix asked) null (lib.reverseList (words given));
          unsets = words unsetting;
        in
        if unread != null then
          throw "The shell's unit has an entry unitSets can't read: ${builtins.toJSON unread}."
        else if said == null then
          throw "The shell's unit no longer sets ${setting}."
        else if lib.elem setting unsets || lib.elem said unsets then
          throw "The shell's unit unsets ${setting}, so the checks can't run with it set."
        else
          lib.removePrefix asked said;
    in
    pkgs.runCommandLocal name
      {
        nativeBuildInputs = [
          graphical.config.programs.niri.package
          graphical.pkgs.quickshell
          pkgs.dbus
          pkgs.sway-unwrapped
        ]
        ++ inputs;
        LANG = "C.UTF-8";
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = graphical.config.fonts.packages; };
        # niri and Qt draw in software, as the desktop's machine does.
        __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
        LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
        GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
        LIBGL_ALWAYS_SOFTWARE = 1;
        QT_QPA_PLATFORM = "wayland";
        QT_QUICK_BACKEND = "software";
        # What the machine's niri gives the session it starts
        # (modules/niri's on-demand-when-asked.patch), set here since the
        # shell starts beside this niri rather than under it.
        NIRI_ON_DEMAND_WHEN_ASKED = 1;
        # And the surfaces the account's niri unit draws once on their
        # screen (modules/niri's fixed-to-output.patch), the margin cat's,
        # read from the unit, so the cat is drawn here as it is there.
        NIRI_FIXED_TO_OUTPUT =
          let
            asked = "Environment=NIRI_FIXED_TO_OUTPUT=";
            unit = home.xdg.configFile."systemd/user/niri.service.d/fixed-to-output.conf".text;
          in
          lib.removePrefix asked (lib.findFirst (lib.hasPrefix asked) "" (lib.splitString "\n" unit));
        # Never taking a window for hidden however late niri's frame callback, as the shell's
        # unit has it (home.nix, its reason there): the one of the unit's settings carried,
        # since it decides when Qt draws. With Qt's default of 100 ms, a loaded
        # builder's niri answered late, and Qt stopped drawing a window, then drew it again as
        # the answer came: the margin cat drew a frame beside each of the launcher's while held
        # under it, 3 to 8 in five of 66 runs, though Joel's shell never does (2026-11-22).
        QT_WAYLAND_FRAME_CALLBACK_TIMEOUT = unitSets "QT_WAYLAND_FRAME_CALLBACK_TIMEOUT";
        NOTICES_DAEMON = home.systemd.user.services.notices.Service.ExecStart;
        NOTICES_LOG = "logs/notices.log";
        # The step a switch runs before it restarts the shell, as the
        # account's activation says it, for a restart to start warm.
        QUICKSHELL_STARTS_WARM = home.home.activation.quickshellStartsWarm.data;
      }
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD XDG_STATE_HOME=$PWD/state
        export XDG_RUNTIME_DIR=$(mktemp -d)
        ${lib.concatLines (
          lib.mapAttrsToList (name: file: "install -D -m 644 ${file.source} ${lib.escapeShellArg name}") given
        )}
        ${lib.optionalString (root != null) "install -m 644 ${root} quickshell/shell.qml"}
        ${lib.optionalString (size != null) "export NESTED_SIZE=${size}"}
        ${lib.getExe pkgs.bash} ${../../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          ${lib.getExe pkgs.bash} ${../tests/notices-beside.sh} ${command}
        touch $out
      '';

  # What a chord runs, as the account's niri binds it, word by word: niri in
  # a window reads keys through its own keymap, and no keyboard here types
  # into it, so a check runs the bind's own command.
  spawnedBy =
    chord:
    let
      bind = lib.findFirst (
        bind: bind.chord == chord
      ) (throw "Nothing is bound to ${chord}.") (account graphical).jitsusama.niri.binds;
      spawned = builtins.match "spawn (.*);" bind.action;
    in
    assert spawned != null;
    lib.filter (word: word != "" && word != " ") (lib.splitString "\"" (lib.head spawned));

  # The account's notices alone on niri (modules/quickshell/tests/notices.qml):
  # a script run against them, given the shell's folder, the logs, the wait for
  # what the shell says (tests/lib/shell-says.sh) and what more it's given.
  noticesOnNiri =
    {
      name,
      away,
      script,
      given ? [ ],
    }:
    shellOnNiri {
      inherit name away;
      root = ../tests/notices.qml;
      inputs = [
        pkgs.jq
        pkgs.libnotify
      ];
      command = "${lib.getExe pkgs.bash} ${script} quickshell logs ${../../../tests/lib/shell-says.sh} ${lib.escapeShellArgs given}";
    };

  # The account's whole shell on niri, its launcher typed into through
  # wtype, with a file of tests run through pytest against it
  # (modules/quickshell/tests/launcher_on_niri.py starts the shell and types).
  #
  # A long file runs in parts side by side, each on a shell of its own: `parts`
  # names the case each part after the first starts at, and `every` the cases
  # each part runs last (modules/quickshell/tests/cases_in_parts.py). The check
  # is then the parts together, so it fails as any part does. On 13 November the
  # launcher's 100 cases took 357 to 549 s in one run, the longest build on the
  # merge path, built 44 times in 12 hours. `helpers` are modules of its own the
  # file imports, put beside it; one given none builds as it did before them.
  launcherOnNiri =
    {
      name,
      tests,
      helpers ? [ ],
      given ? [ ],
      inputs ? [ ],
      shell ? { },
      beside ? { },
      parts ? [ ],
      every ? [ ],
    }:
    let
      python = pkgs.python3.withPackages (python: [ python.pytest ]);
      # Each helper beside the tests, as a line after the tests' own, so a
      # check given none builds as it did before helpers were given.
      installed = lib.concatMapStrings (
        helper: "\ninstall -D -m 644 ${helper} $out/${baseNameOf helper}"
      ) helpers;
      checked = pkgs.runCommandLocal "${name}-tests" { } ''
        install -D -m 644 ${../tests/launcher_on_niri.py} $out/launcher_on_niri.py
        install -D -m 644 ${../tests/cases_in_parts.py} $out/cases_in_parts.py
        install -D -m 644 ${tests} $out/${baseNameOf tests}${installed}
      '';
      # Each part's bounds: the case it starts at, and the next part's.
      bounds = lib.zipListsWith (from: until: { inherit from until; }) ([ "" ] ++ parts) (
        parts ++ [ "" ]
      );
      run = launcherRun {
        inherit
          tests
          given
          inputs
          shell
          beside
          checked
          python
          every
          ;
      };
      part = number: bound: run "${name}-part-${toString number}" bound;
      ran = lib.imap1 part bounds;
    in
    if parts == [ ] then
      run name {
        from = "";
        until = "";
      }
    else
      pkgs.linkFarm name (
        map (done: {
          inherit (done) name;
          path = done;
        }) ran
      );

  # One run of launcherOnNiri's file, or of a part of it.
  launcherRun =
    {
      tests,
      given,
      inputs,
      shell,
      beside,
      checked,
      python,
      every,
    }:
    runName:
    { from, until }:
    shellOnNiri {
      name = runName;
      inherit shell beside;
      # Away only after an hour, since nobody types here but the check.
      away = 3600;
      # foot gives the launcher windows to find, drawn without a GPU,
      # notify-send the notices something to hold, and grim niri's screen
      # to check an opening's presented time against.
      inputs = [
        pkgs.foot
        pkgs.grim
        pkgs.libnotify
        pkgs.wl-clipboard
        pkgs.wtype
      ]
      # And what a file of tests has niri find besides, as a program its
      # cases have the shell start.
      ++ inputs;
      command = lib.escapeShellArgs (
        [
          "env"
          "SHELL_FOLDER=quickshell"
          "LOGS=logs"
          "TAKE_NOTICES=${lib.escapeShellArgs (spawnedBy "Super+N")}"
          "PYTHONPATH=${checked}"
          # Machine's answers come from its daemon, as the account's do.
          "MACHINE=${lib.getExe machine}"
          # And the words it says Machine's rows in, as the account's has.
          "MACHINE_WORDS=${(import ../launcher/words.nix).file}"
          # The windows come from theirs, hearing the nested niri, and the
          # screens' rows in the words the account's has too.
          "WINDOWS=${lib.getExe windows}"
          "WINDOWS_WORDS=${(import ../launcher/words.nix).file}"
          # And Programs' rows from the programs daemon, over the entries
          # here, given no program's lists, since none has any here.
          "PROGRAMS=${lib.getExe programs}"
          "PROGRAMS_SOURCES=${pkgs.writeText "no-sources.json" "[]"}"
          # And For You's looks from the to-do daemon, as the account's do.
          "TO_DO=${lib.getExe toDo}"
        ]
        # What a file of tests is given besides, as a program it runs.
        ++ given
        # And the part of it this run takes.
        ++ [
          "CASES_FROM=${from}"
          "CASES_UNTIL=${until}"
          "CASES_EVERY=${lib.concatStringsSep " " every}"
        ]
        ++ [
          (lib.getExe python)
          "-m"
          "pytest"
          "-p"
          "no:cacheprovider"
          "-p"
          "cases_in_parts"
          "-v"
          # Each case's time, which the parts are balanced by.
          "--durations=0"
          "${checked}/${baseNameOf tests}"
        ]
      );
    };

  # Now itself in Quickshell, offscreen, `test` its shell.qml, with the
  # margin's pieces, the agents' waiting list, the weather and the calendar
  # stood in, and Location.qml's own, reading whereabouts over its socket.
  # `before` readies the home a case needs, before the shell starts, and
  # `after` reads what the shell said, in said.log, once it has passed.
  nowShown =
    {
      name,
      test,
      before ? "",
      after ? "",
    }:
    let
      facts = singleton "Facts.qml" ''
        property var all: []
      '';
      waiting = singleton "WaitingOnYou.qml" ''
        property var items: []
        // Whether the items are a whole read, as a case says.
        property bool heardNow: false
        property var now: []
        property var later: []
        property var foremost: null
        function titled(each) { return each.title; }
        function identity(each) { return each.title; }
        function said(each) { return [each.title, each.why, each.ready].join(" "); }
        function questOf(each) { return ""; }
        function windowOf(each) { return null; }
        // His words on the items, as a case reads them: each one's how,
        // "back" where he took a put-off back, and its title.
        property var worded: []
        function settle(each, how) { worded = worded.concat([[how, each.title]]); }
        function takeBack(each) { worded = worded.concat([["back", each.title]]); }
        signal unfound(var each)
        signal unkept(var each, string how)
        // His clears and those he took back, read with his other words,
        // and the to-dos History lists as cleared. Each can be cleared
        // but those a case names, by title, as given no way to.
        property var cleared: []
        property var unclearable: []
        function clearAsk(each, how) {
          return unclearable.includes(each.title) ? null : { ask: "act" };
        }
        function clear(each, how) { worded = worded.concat([[how, each.title]]); }
        signal uncleared(var each, string how, string code)
        function go(each) {}
        property var asked: []
        property var settled: ({})
        // The to-dos sessions on other machines say that he said done,
        // each with where his done stands, as a case sets them.
        property var afarDone: []
        property var titles: ({})
        // The session behind each item, by its title, as a test sets it.
        property var sessionOf: ({})
        function session(each) { return sessionOf[each.title] ?? null; }
        function watched(each) { return true; }
        // What one he never answered asks otherwise than when it first
        // asked, which none here does.
        function changedOf(each) { return null; }
        // What one not ready waits for, in its owner's words where it says
        // them (`when`); how it is known done, which none here says; and
        // how each quest's owner stands, of which none here is known.
        function waitsFor(each) { return each.when ? { words: each.when } : null; }
        function doneBy(each) { return null; }
        property var owners: ({})
        // What the index says of a quest a look names, which holds none here.
        function ownerOf(quest) { return null; }
      '';
      # Where an item is done names its session, and For You lists
      # the sessions wanting Joel and those to reopen.
      sessions = ../tests/stand-ins/now-sessions.qml;
      # A look For You opens is opened through niri, which nothing here
      # does: what it was asked to run is kept, each by its words, for a
      # case that reads which file an Open opened. The window with the keys
      # is the one the case names.
      niri = singleton "Niri.qml" ''
        property var focused: null
        property var spawned: []
        function spawn(command) { spawned = spawned.concat([command]); }
      '';
      # Now says a minute turned for the opening test, which these don't
      # read; without it, a minute turning mid-case threw before the time
      # was marked stale.
      report = singleton "Report.qml" "function say(text) {}";
      # Now's Desktop row holds the notices unread, as the notices
      # daemon serves them (tests/lib/NoticesDaemon.qml stands it in), and
      # For You counts a critical one among what waits while no card says
      # it.
      notices = ../tests/stand-ins/now-notices.qml;
      # The margin's Notices piece (pieces/Waiting.qml) is the shell's own,
      # among what's on in Now, so what it reads beside the notices is
      # stood in: nothing held on purpose, and no chord that opens them.
      quiet = singleton "Quiet.qml" "property bool on: false";
      shortcuts = singleton "Shortcuts.qml" "property var actions: []";
      whereabouts = pkgs.callPackage ../whereabouts/package.nix { };
    in
    pkgs.runCommandLocal name { } ''
      mkdir launcher pieces
      ${copied [
        "Daemon.qml"
        "ForYouHolds.qml"
        "Location.qml"
        "Options.qml"
        "Timekeeping.qml"
        "Words.qml"
        "launcher/Explainer.qml"
        "launcher/ForYouClears.js"
        "launcher/Letter.qml"
        "launcher/LetterPile.qml"
        "launcher/NoticeAsks.qml"
        "launcher/Now.qml"
        "launcher/PastNotices.qml"
        "launcher/Provider.qml"
        "launcher/Reached.js"
        "launcher/ReadyRows.qml"
        "launcher/words.json"
        "pieces/Piece.qml"
        "pieces/Waiting.qml"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${test} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/NoticesDaemon.qml} NoticesDaemon.qml
      cp ${../../../tests/lib/LooksDaemon.qml} LooksDaemon.qml
      cp ${../../../tests/lib/Watch.js} Watch.js
      cp ${facts} Facts.qml
      cp ${waiting} WaitingOnYou.qml
      cp ${sessions} Sessions.qml
      cp ${niri} Niri.qml
      cp ${report} Report.qml
      cp ${notices} Notices.qml
      cp ${quiet} Quiet.qml
      cp ${shortcuts} Shortcuts.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR
      mkdir -p $XDG_RUNTIME_DIR/whereabouts $XDG_RUNTIME_DIR/daemons root/etc
      ln -s /etc/zoneinfo/America/Halifax root/etc/localtime
      echo '{"v":2,"latitude":12.3457,"longitude":-98.7654,"accuracy":26000,'\
      '"when":1790000000,"place":"Kelpwater, Westmark","zone":"America/Toronto",'\
      '"country":"Canada","source":"wifi"}' \
        > $XDG_RUNTIME_DIR/whereabouts/here.json
      ${lib.getExe whereabouts} $XDG_RUNTIME_DIR/daemons/location.sock root \
        $XDG_RUNTIME_DIR/whereabouts/here.json $TMPDIR/pin.json $TMPDIR/moved.json \
        --words ${(import ../launcher/words.nix).file} &
      export FONTCONFIG_FILE=${noFonts}
      ${before}
      ${shellFolderLint}
      ${
        if after == "" then
          "timeout 60 ${qs} -p shell.qml"
        else
          ''
            timeout 60 ${qs} -p shell.qml > said.log 2>&1 || { cat said.log; exit 1; }
            cat said.log
            ${after}
          ''
      }
      touch $out
    '';

  # The key language's commands by their whole names, each with whether it
  # changes things, ends something or starts something, and whether it is
  # asked before it's done, as the shell's Options.commands holds them.
  languageCommands = pkgs.writeText "commands.json" (
    builtins.toJSON (
      lib.mapAttrs'
        (
          _: about:
          lib.nameValuePair about.command {
            changes = about.changes or false;
            ends = about.ends or false;
            starts = about.starts or false;
            costly = about.costly or false;
          }
        )
        (
          lib.filterAttrs (_: about: about ? command)
            (builtins.fromTOML (builtins.readFile ../../keys/language.toml)).acts
        )
    )
  );
in
{
  inherit
    languageCommands
    copied
    copiedWith
    wrongWith
    programRoots
    programStep
    programStepWith
    timedQml
    singleton
    qs
    machine
    programs
    windows
    everyShellFile
    mathsModules
    noFonts
    shellAsGiven
    shellOnNiri
    spawnedBy
    noticesOnNiri
    launcherOnNiri
    nowShown
    ;
}
