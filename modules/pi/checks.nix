# The checks of pi, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
args@{
  account,
  bareNixos,
  holds,
  lib,
  macWorkstation,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
# The hosts' own checks change with host.nix alone, the hosted pi's with
# hosted-pi.nix and host-patches alone, the harness's settings check with
# harness-settings.nix alone, the timers' checks and the log rewrite's with
# timers/ alone, a failed unit's saying with unit-pain/ alone, a journal
# line's with journal-pain/ alone, and the windowed pi's with
# windowed-pi/ alone, so they sit beside them.
import ./host-checks.nix args
// import ./hosted-pi-checks.nix args
// import ./harness-settings-checks.nix args
// import ./harness-swap/checks.nix args
// import ./timers/checks.nix args
// import ./timers/compressed-logs-checks.nix args
// import ./journal-pain/checks.nix args
// import ./unit-pain/checks.nix args
// import ./windowed-pi/checks.nix args
// {
  # pi's folder, its session logs among what it holds, is the account's
  # alone, set as the account is switched to, on every machine with pi.
  pi-keeps-its-folder-private =
    let
      home = account workstation;
      mac = account macWorkstation;
      keeps = account: account.home.activation.piKeepsItsFolderPrivate.data or "";
      closes = script: lib.hasInfix "chmod 0700" script && lib.hasInfix "/.pi/agent/sessions" script;
    in
    holds "pi-keeps-its-folder-private"
      "pi's folder or its session logs' folder is left readable by other accounts on a machine with pi."
      (closes (keeps home) && closes (keeps mac));

  # pi-carry is on the account's path on every machine with pi, running the
  # harness's own program with the store's node, for mycelium carry.
  pi-carry-is-on-the-path =
    let
      carries = home: lib.any (package: lib.getName package == "pi-carry") home.home.packages;
    in
    holds "pi-carry-is-on-the-path"
      "pi-carry, which mycelium carry runs, isn't on the path of an account with pi."
      (carries (account workstation) && carries (account macWorkstation));

  # gitleaks is among the account's packages on every machine with pi,
  # which the system lays in its own profile: a session's carry reads
  # each file never added with it before the file goes
  # (harness/lib/internal/carry/credential-files.ts), takes it from that
  # profile alone, and leaves every such file where it lies on a
  # machine that has none there.
  gitleaks-is-on-the-path =
    let
      reads = home: lib.any (package: lib.getName package == "gitleaks") home.home.packages;
    in
    holds "gitleaks-is-on-the-path"
      "gitleaks, which a session's carry reads a file never added with, isn't among the packages of an account with pi."
      (reads (account workstation) && reads (account macWorkstation));

  # A pi started from a shell compiles into pi's state, never the
  # temporary folder a fenced command can write, since node runs what it
  # reads back from there outside the fence. That the fence holds pi's
  # state read-only is the harness's to prove, in its fence's tests. The
  # user manager is given none, since the node takes no word from a pi
  # host given NODE_COMPILE_CACHE, and every host is a user unit.
  pi-compiles-in-its-state =
    let
      home = account workstation;
      mac = account macWorkstation;
      inState =
        account:
        let
          folder = account.home.sessionVariables.NODE_COMPILE_CACHE or "";
        in
        lib.hasPrefix "${account.xdg.stateHome}/pi/agentic-harness.pi/" folder
        && !(lib.hasPrefix "/tmp/" folder);
    in
    holds "pi-compiles-in-its-state"
      "A pi from a shell keeps node's compiled-code cache outside pi's state, or a pi host is given one."
      (inState home && inState mac && !(home.systemd.user.sessionVariables ? NODE_COMPILE_CACHE));

  # The launcher's AI actions are served on a socket systemd holds beside
  # the other daemons', named as daemons are, restarted by a switch, left
  # to rest once idle, in the background, only where the harness is
  # installed; a Mac gets none.
  pi-serves-the-launchers-agent-actions =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-verbs;
      socket = home.systemd.user.sockets.pi-verbs;
      first = value: lib.head (lib.toList value);
    in
    holds "pi-serves-the-launchers-agent-actions"
      "The launcher's AI actions aren't served on daemons/pi-verbs.sock held by systemd for the login alone, aren't named pi-verbs, outlive a switch, are started again after a rest, run outside background.slice or a node off the PATH, fail where the harness isn't installed, or reach a Mac."
      (
        socket.Socket.ListenStream == "%t/daemons/pi-verbs.sock"
        && socket.Socket.SocketMode == "0600"
        && lib.elem "sockets.target" socket.Install.WantedBy
        && service.Unit.Requires == [ "pi-verbs.socket" ]
        && service.Unit.X-SwitchMethod == "restart"
        && service.Service.Slice == "background.slice"
        && service.Service.Restart == "on-failure"
        && lib.hasPrefix "@" (first service.Service.ExecStart)
        && lib.hasSuffix "/bin/pi-verbs pi-verbs serve" (first service.Service.ExecStart)
        && lib.any (package: lib.getName package == "pi-verbs") home.home.packages
        && lib.hasSuffix "/scripts/pi-verbs.ts" (first service.Unit.ConditionPathExists)
        && lib.hasSuffix "/scripts/pi-verbs.ts" (first socket.Unit.ConditionPathExists)
        && !(mac.systemd.user.services ? pi-verbs)
        && !(mac.systemd.user.sockets ? pi-verbs)
      );

  # The account's own notes for pi are the two standards core keeps, on
  # a Linux machine and a Mac alike: the declared text is the file for
  # writing to Joel, whole, then a blank line and the file for what a
  # change is held to, whole, and each file is its standard as it was
  # handed over, by its hash, so an edit to either fails here until
  # its pin moves with it, and a join that leaves one out fails here
  # whatever the pins say. The first file ends in one newline and no
  # more, so one blank line and no other stands between the two. A
  # machine that says notes of its own has them first, a blank line
  # after them however many blank lines they begin or end with, and
  # the standards whole after that; notes of blank lines alone are
  # none, and notes that name a store path keep it as something the
  # text needs, in what a switch lays and in what a repository is
  # given. A repository built on core is given the same text, for a
  # machine with no such account. The file is written over what stands
  # there, and the step that keeps a hand's notes
  # (pi-keeps-the-notes-a-hand-laid runs it) is handed the declared
  # file, after the switch's checks and before its links. It proves
  # what a switch lays, not that a pi reads the file or heeds it.
  pi-s-own-notes-are-the-kept-standards =
    let
      notes = home: home.home.file.".pi/agent/AGENTS.md";
      keeps = home: home.home.activation.piKeepsNotesLaidByHand;
      speaking = builtins.readFile ./speaking-to-joel.txt;
      held = builtins.readFile ./repository-standard.txt;
      kept = speaking + "\n" + held;
      # A machine's own notes, which name a file of the store, and
      # whether a text needs that file: equal texts can differ in it.
      own = "Source lives under ~/src here.\nRead ${./keeps-notes.sh} first.";
      named = builtins.unsafeDiscardStringContext "${./keeps-notes.sh}";
      needs = text: builtins.getContext text ? ${named};
      # The account of `machine` saying `said` as its own notes.
      saying =
        machine: said:
        account (
          machine.extendModules {
            modules = [ { home-manager.users.someone.jitsusama.pi.notes = said; } ];
          }
        );
      ownAccount = saying workstation own;
      # What the keeping step is handed: the program the other check
      # runs, the account's notes file and the file the switch declares.
      handed =
        home:
        builtins.unsafeDiscardStringContext "${./keeps-notes.sh} \\\n  ${lib.escapeShellArg "${home.home.homeDirectory}/.pi/agent/AGENTS.md"} \\\n  ${lib.escapeShellArg (notes home).source}\n";
      # A switch that lays `text` whole, over what stands there, having
      # first run the keeping step on the file it declares, once its
      # checks have passed and before its links are laid.
      lays =
        home: text:
        (notes home).text == text
        && (notes home).force
        && lib.hasSuffix (handed home) (builtins.unsafeDiscardStringContext (keeps home).data)
        && (keeps home).before == [ "linkGeneration" ]
        && (keeps home).after == [ "writeBoundary" ];
    in
    holds "pi-s-own-notes-are-the-kept-standards"
      "The account's own notes for pi, on a Linux machine or a Mac, aren't the standard for writing to Joel as speaking-to-joel.txt keeps it and, a blank line after it, what a change is held to as repository-standard.txt keeps it, with a machine's own notes first and one blank line between where it says any; or speaking-to-joel.txt ends in no newline or in more than one, so the two aren't one blank line apart; or a machine's notes that name a store path lose it; or core.lib.piNotes gives a repository built on core another text; or they aren't written over a file a hand laid there, with the keeping step handed the declared file between the switch's checks and its links; or one of the two files is no longer the one handed over, by its hash."
      (
        lays (account workstation) kept
        && lays (account macWorkstation) kept
        && lays ownAccount (own + "\n\n" + kept)
        && needs (notes ownAccount).text
        && lays (saying macWorkstation (own + "\n")) (own + "\n\n" + kept)
        && lays (saying workstation ("\n\n" + own + "\n\n\n")) (own + "\n\n" + kept)
        && lays (saying macWorkstation "\n \n") kept
        && self.lib.piNotes "" == kept
        && self.lib.piNotes ("\n" + own + "\n\n") == own + "\n\n" + kept
        && needs (self.lib.piNotes ("\n" + own + "\n\n"))
        && lib.hasSuffix "\n" speaking
        && !lib.hasSuffix "\n\n" speaking
        && lib.hasPrefix "## Speaking to Joel\n" speaking
        &&
          builtins.hashString "sha256" speaking
          == "a9d766641492733ea8623f9cda615b80675d55005e02f2f8676d9e33e10f4795"
        && lib.hasPrefix "## The Repository's Standard\n\nHold every change to " held
        &&
          builtins.hashString "sha256" held
          == "606c6c89169805b53af9a68e2742cb03f3ce272e2d94a1465963a300d6aee584"
      );

  # The step a switch runs before it lays pi's declared notes, run over
  # each thing it can meet there: a file a hand wrote is moved beside
  # itself, the earlier one numbered, and a line says where it went and
  # the option that takes it; no file, the declared bytes and a link are
  # left alone with nothing said. It runs the program, not a switch.
  pi-keeps-the-notes-a-hand-laid = pkgs.runCommandLocal "pi-keeps-the-notes-a-hand-laid" { } ''
    ${lib.getExe pkgs.bash} ${./tests/pi-keeps-the-notes-a-hand-laid.sh} ${./keeps-notes.sh}
    touch $out
  '';

  # pi's theme is the machine's: its text, its code and its thinking levels
  # are the theme's colours, and every colour it names is one pi reads.
  pi-wears-the-theme =
    let
      home = account workstation;
      theme = builtins.fromJSON home.home.file.".pi/agent/themes/jitsusama.json".text;
      colours = lib.attrValues theme.colors ++ lib.attrValues theme.export;
    in
    holds "pi-wears-the-theme" "pi's theme isn't the machine's, or names a colour pi can't read." (
      theme.colors.text == home.jitsusama.theme.colours.text
      && theme.colors.syntaxString == home.jitsusama.theme.syntax.string.colour
      && theme.colors.thinkingMax == home.jitsusama.theme.colours.alert
      && lib.all (colour: builtins.match "#[0-9a-fA-F]{6}" colour != null) colours
    );

  # A session wanting Joel rings pi's low bell, struck twice, in the shell
  # of a machine with pi, rather than the theme's high message, and an
  # answer he didn't wait for that bell struck once, each by the key the
  # shell reads it under, in the options it is handed. A machine that
  # silences the bell hears nothing for an answer either, having asked
  # for no sound from a session. pi comes
  # with a workstation and the shell with a screen, so the machine is both.
  a-want-rings-low =
    let
      machine = [
        self.nixosModules.workstation
        self.nixosModules.graphical
      ];
      home = account (bareNixos machine);
      silent = account (
        bareNixos (
          machine
          ++ [
            { home-manager.sharedModules = [ { jitsusama.quickshell.sounds.wants = null; } ]; }
          ]
        )
      );
      # Whether the shell is handed `sound` under `key`, both read as
      # plain words: a match is refused a string that names a store path.
      plain = builtins.unsafeDiscardStringContext;
      handed =
        home: key: sound:
        lib.hasInfix ''"${key}":"${plain sound}"'' (
          plain home.xdg.configFile."quickshell/Options.qml".text
        );
    in
    holds "a-want-rings-low"
      "The shell of a machine with pi plays something other than pi's want sound when a session wants Joel, or than pi's answer sound for an answer he didn't wait for, or is handed either under another key; or a machine that silences the bell still hears an answer."
      (
        toString home.jitsusama.quickshell.sounds.wants == home.jitsusama.pi.chime.want
        && toString home.jitsusama.quickshell.sounds.answered == home.jitsusama.pi.chime.answer
        && handed home "wants" home.jitsusama.pi.chime.want
        && handed home "answered" home.jitsusama.pi.chime.answer
        && silent.jitsusama.quickshell.sounds.answered == null
        && handed silent "answered" ""
      );

  # pi's settings file gets the settings declared for it at every switch,
  # core's and a machine's own, and keeps every key pi wrote there; a file
  # that isn't JSON is left alone and the switch says so; and a file already
  # holding them isn't written again.
  pi-keeps-its-own-settings =
    let
      home = account workstation;
      program = lib.getExe (
        import ./settings.nix {
          inherit pkgs;
          inherit (home.jitsusama.pi) settings;
        }
      );
      # As a machine adds its own, such as the model it starts with, and
      # one core never declares, which goes once the machine drops it.
      machines = lib.getExe (
        import ./settings.nix {
          inherit pkgs;
          settings = home.jitsusama.pi.settings // {
            defaultModel = "a-model";
            aMachinesOwn = "here";
          };
        }
      );
      # The same program as the workstation builds it: the workstation is
      # always Linux, and a check run on a Mac builds the one it runs for
      # the Mac, at another path.
      activated = lib.getExe (
        import ./settings.nix {
          inherit (workstation) pkgs;
          inherit (home.jitsusama.pi) settings;
        }
      );
    in
    assert lib.assertMsg (lib.hasInfix (builtins.unsafeDiscardStringContext activated) (
      builtins.unsafeDiscardStringContext home.home.activation.piTakesCoresSettings.data
    )) "pi's activation doesn't run the settings program the check tests.";
    pkgs.runCommandLocal "pi-keeps-its-own-settings" { nativeBuildInputs = [ pkgs.jq ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/pi-keeps-its-own-settings.sh} ${program} ${machines}
      touch $out
    '';

  # pi-claude starts pi on the plan alone: the provider, Sonnet unless told
  # otherwise, off the mesh unless the machine joins a further realm for the
  # plan, and nothing that would bill an API instead; and an account gets it.
  pi-claude-keeps-to-the-plan =
    let
      home = account workstation;
      # Claude Code as pi-claude starts it, writing down how.
      claude = pkgs.writeShellScriptBin "claude" ''
        printf 'arg %s\n' "$@" >> "$SAID"
        env | sed 's/^/env /' >> "$SAID"
      '';
      # The plan's model as an account has it.
      inherit (home.jitsusama.pi.claude) model;
      program = lib.getExe (import ./claude { inherit pkgs claude model; });
      onOwnLogin = lib.getExe (
        import ./claude {
          inherit pkgs claude model;
          ownLogin = true;
        }
      );
      inOther = lib.getExe (
        import ./claude {
          inherit pkgs claude model;
          realm = "other";
          homeRealm = "home";
        }
      );
      # An account naming pi-claude's realm, with or without joining it.
      naming =
        joins:
        account (
          workstation.extendModules {
            modules = [
              {
                home-manager.users.someone.jitsusama = {
                  mycelium.realm = "home";
                  mycelium.alsoJoins = lib.optionalAttrs joins { other = { }; };
                  pi.claude.realm = "other";
                };
              }
            ];
          }
        );
      refused =
        home:
        lib.any (
          check: !check.assertion && lib.hasInfix "jitsusama.pi.claude.realm" check.message
        ) home.assertions;
    in
    assert lib.assertMsg (lib.any (
      package: lib.getName package == "pi-claude"
    ) home.home.packages) "An account with pi doesn't get pi-claude.";
    assert lib.assertMsg (
      refused (naming false) && !refused (naming true)
    ) "pi-claude's realm isn't held to a further realm the machine joins.";
    pkgs.runCommandLocal "pi-claude-keeps-to-the-plan" { } ''
      ${lib.getExe pkgs.bash} ${./tests/pi-claude-keeps-to-the-plan.sh} ${program} \
        ${lib.getExe claude} ${onOwnLogin} ${inOther}
      touch $out
    '';

  # A used-up Claude plan limit is said plainly, by the provider as it is
  # patched: which limit, when it resets, and that nothing went to extra
  # usage, in words pi never retries.
  pi-says-when-the-plan-runs-out = pkgs.runCommandLocal "pi-says-when-the-plan-runs-out" { } ''
    ${lib.getExe pkgs.nodejs} --experimental-strip-types --no-warnings \
      ${./tests/pi-says-when-the-plan-runs-out.mjs} ${import ./claude/provider.nix { inherit pkgs; }}
    touch $out
  '';

  # pi-ask's digest says what's true on the machine as each question starts,
  # from the machine's own files alone, leaving out what it doesn't have.
  pi-ask-knows-the-machine = pkgs.runCommandLocal "pi-ask-knows-the-machine" { } ''
    ${lib.getExe pkgs.nodejs} --experimental-strip-types --no-warnings \
      ${./tests/pi-ask-knows-the-machine.mjs} ${./ask-digest.ts}
    touch $out
  '';

  # pi-ask's one tool lists the launcher's places and actions and runs one,
  # passing on what was done, or that a disruptive one waits for Return.
  pi-ask-runs-the-launcher = pkgs.runCommandLocal "pi-ask-runs-the-launcher" { } ''
    ${lib.getExe pkgs.nodejs} --experimental-strip-types --no-warnings \
      ${./tests/pi-ask-runs-the-launcher.mjs} ${./ask-launcher.ts}
    touch $out
  '';

  # The patched provider starts Claude Code to ask for its login once for any
  # number of asks within a minute, and asks again while it isn't logged in.
  pi-asks-claude-code-its-login-once =
    pkgs.runCommandLocal "pi-asks-claude-code-its-login-once" { }
      ''
        ${lib.getExe pkgs.nodejs} --experimental-transform-types --no-warnings \
          ${./tests/pi-asks-claude-code-its-login-once.mjs} ${
            import ./claude/provider.nix { inherit pkgs; }
          }
        touch $out
      '';

  # The patched provider hands pi a call to one of pi's tools that isn't
  # loaded, for pi to answer as not found, and a broken relayed stream says
  # what broke it.
  pi-answers-a-tool-it-has-not-loaded =
    pkgs.runCommandLocal "pi-answers-a-tool-it-has-not-loaded" { }
      ''
        ${lib.getExe pkgs.nodejs} --experimental-transform-types --no-warnings \
          ${./tests/pi-answers-a-tool-it-has-not-loaded.mjs} ${
            import ./claude/provider.nix { inherit pkgs; }
          }
        touch $out
      '';

  # Off the Claude plan pi starts on Opus 5.5 at high thinking, on Linux and
  # on a Mac: the settings every switch writes into pi's file say so.
  pi-starts-on-opus =
    let
      starts =
        home:
        let
          inherit (home.jitsusama.pi) settings;
        in
        settings.defaultProvider == "anthropic"
        && settings.defaultModel == "claude-opus-5-5"
        && settings.defaultThinkingLevel == "high";
    in
    holds "pi-starts-on-opus"
      "pi off the Claude plan doesn't start on anthropic/claude-opus-5-5 at high thinking."
      (starts (account workstation) && starts (account macWorkstation));

  # pi starts without a warning that the harness's codemode took the
  # built-in's place: the settings turn the built-in off, on Linux and on a
  # Mac.
  pi-leaves-out-the-built-in-codemode =
    let
      leaves = home: home.jitsusama.pi.settings.extensions == [ "-builtin:codemode" ];
    in
    holds "pi-leaves-out-the-built-in-codemode"
      "pi's settings don't turn off the built-in codemode, so pi warns of it at every start."
      (leaves (account workstation) && leaves (account macWorkstation));

  # pi tells mycelium what its sessions start with in each realm: plain pi
  # at home, pi-claude in the plan's realm, plain pi alone on a machine on
  # the plan, and nothing for a machine in no realm.
  pi-says-what-starts-its-sessions =
    let
      agents =
        settings:
        (account (
          workstation.extendModules {
            modules = [ { home-manager.users.someone.jitsusama = settings; } ];
          }
        )).jitsusama.mycelium.agents;
    in
    holds "pi-says-what-starts-its-sessions"
      "pi doesn't tell mycelium plain pi at home and pi-claude in the plan's realm, tells pi-claude on the plan, or tells a machine in no realm anything."
      (
        agents {
          mycelium.realm = "home";
          mycelium.alsoJoins.other = { };
          pi.claude.realm = "other";
        } == {
          home = "pi";
          other = "pi-claude";
        }
        &&
          agents {
            mycelium.realm = "personal";
            pi.plan = "claude";
          } == {
            personal = "pi";
          }
        && agents { } == { }
      );

  # pi's package list is declared: core's two on every machine, in order, and
  # a machine's own after them rather than in their place.
  pi-loads-its-packages =
    let
      own = "git:github.com/someone/their.pi";
      plain = account workstation;
      added = account (
        workstation.extendModules {
          modules = [ { home-manager.users.someone.jitsusama.pi.packages = [ own ]; } ];
        }
      );
      core = [
        "git:github.com/Jitsusama/agentic-harness.pi"
        "git:github.com/Jitsusama/neovim.pi"
      ];
      # pi is given each as pi-packages' link to its current release.
      linked =
        home: map (source: "${home.jitsusama.pi-packages.root}/${lib.removePrefix "git:" source}/current");
    in
    holds "pi-loads-its-packages"
      "pi's package list isn't core's two, a machine's package replaced them, or pi is given a git source to update in place rather than its current link."
      (
        plain.jitsusama.pi.packages == core
        && plain.jitsusama.pi.settings.packages == linked plain core
        && lib.take 2 added.jitsusama.pi.settings.packages == linked added core
        && lib.elem (lib.head (linked added [ own ])) added.jitsusama.pi.settings.packages
      );

  # pi-spawner builds with its tests run (spawner/tests/spawner.rs): what a
  # command says and how it ends passed on, its folder and variables kept,
  # a group of its own, a failure to start said, a drop honoured, every
  # group killed once pi goes but a kept one, and `keeps` answered.
  pi-spawner-starts-commands-for-pi = pkgs.callPackage ./spawner/package.nix { };

  # clippy finds nothing in pi-spawner, its tests included.
  pi-spawner-passes-clippy = passesClippy "pi-spawner-passes-clippy" (
    pkgs.callPackage ./spawner/package.nix { }
  );
}
# Checks a Mac can't evaluate or build: they run the Linux workstation's own
# programs and units, read pipewire, which a Mac has none of, or look
# for a file of a source built for Linux as they build.
// onLinux {
  # A pi started from a shell on Linux browses in Chromium, as a hosted one
  # does (host.nix says why), unless the machine names its own browser; a
  # Mac, whose Chrome no such policy enrols, is left alone. Linux's alone,
  # since it names Linux's Chromium.
  pi-browses-in-chromium =
    let
      browser = home: home.home.sessionVariables.CHROME_PATH or null;
      own = account (
        workstation.extendModules {
          modules = [ { home-manager.users.someone.home.sessionVariables.CHROME_PATH = "/own/chrome"; } ];
        }
      );
    in
    holds "pi-browses-in-chromium"
      "A pi from a shell on Linux browses in Google Chrome rather than Chromium, a machine can't name its own browser, or a Mac's pi is given one."
      (
        browser (account workstation) == lib.getExe pkgs.chromium
        && browser own == "/own/chrome"
        && browser (account macWorkstation) == null
      );

  # pi's status line tells a folder and git as the prompt does: by the
  # prompt's root markers, the prompt's git-engine, and the theme's marks,
  # each by the name the harness reads it under.
  pi-tells-where-as-the-prompt-does =
    let
      home = account workstation;
      where = builtins.fromJSON (
        builtins.unsafeDiscardStringContext
          home.xdg.configFile."pi/agentic-harness.pi/status-line/where.json".text
      );
      inherit (home.jitsusama.theme) marks;
      engine = lib.getExe (pkgs.callPackage ../git-engine/package.nix { });
    in
    holds "pi-tells-where-as-the-prompt-does"
      "pi's status line tells the folder or git by something other than the prompt's roots, engine and marks."
      (
        where.roots == home.jitsusama.prompt.roots
        && where.engine == builtins.unsafeDiscardStringContext engine
        &&
          where.marks == {
            branch = marks.branch.glyph;
            more = marks.more.glyph;
            complete = marks.complete.glyph;
            active = marks.active.glyph;
            pending = marks.pending.glyph;
            thinking = marks.thinking.glyph;
          }
      );

  # The account's ding rings for seconds, loud, as the harness plays it,
  # and the shell's want sound rings loud, both low; its answer sound is
  # as low and the softer of the two.
  pi-rings-low =
    let
      home = account workstation;
      sound =
        pkgs.writeText "sound.json"
          home.xdg.configFile."pi/agentic-harness.pi/done-chime-widget/sound.json".text;
    in
    pkgs.runCommand "pi-rings-low"
      {
        nativeBuildInputs = [
          pkgs.jq
          pkgs.sox
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/pi-rings-low.sh} ${sound} ${home.jitsusama.pi.chime.want} ${home.jitsusama.pi.chime.answer}
        touch $out
      '';

  # pi-ask starts pi for the Ask row with nothing loaded but the machine's
  # extensions, on the machine's plan and model: pi's own by default, with
  # its quick model, or pi-claude's; started as a user service starts it, it
  # puts the machine's folders first on pi's PATH, and starts the pi the
  # machine names or the one it was started beside, never one in those
  # folders; and an account gets it.
  pi-ask-answers-on-the-machines-plan =
    let
      home = account workstation;
      # The pi-ask of an account on a machine that names its pi.
      named =
        program:
        account (
          workstation.extendModules {
            modules = [ { home-manager.users.someone.jitsusama.pi.program = program; } ];
          }
        );
      naming = named "/a/machines/pi";
      ofAccount = lib.getExe (
        lib.findFirst (package: lib.getName package == "pi-ask") null naming.home.packages
      );
      # pi-claude as pi-ask starts it, writing down how.
      piClaude = pkgs.writeShellScriptBin "pi-claude" ''
        { echo "started pi-claude"; printf 'arg %s\n' "$@"; } > "$SAID"
      '';
      asking =
        ask:
        lib.getExe (
          import ./ask.nix {
            inherit
              pkgs
              lib
              piClaude
              ask
              ;
          }
        );
      # A pi in a folder the machine puts ahead for what its extensions
      # run, and one the machine names by its path, each saying it started.
      # The folder's writes to a file of its own, which no other start
      # wipes, so one start of it by the way shows however the run ends.
      inFolder = pkgs.writeShellScriptBin "pi" ''
        echo "started the folder's pi" >> "$SAID.folder"
      '';
      itsOwn = pkgs.writeShellScriptBin "pi" ''
        { echo "started the named pi"; printf 'arg %s\n' "$@"; } > "$SAID"
      '';
      # The workstation's defaults, with a machine's extensions.
      machines = home.jitsusama.pi.ask // {
        extensions = [
          "/extensions/a-proxy"
          "/extensions/another"
        ];
        path = [
          "${inFolder}/bin"
          "/folders/another"
        ];
      };
      onPi = asking machines;
      onNamed = lib.getExe (
        import ./ask.nix {
          inherit pkgs lib piClaude;
          ask = machines;
          program = lib.getExe itsOwn;
        }
      );
      onClaude = asking {
        plan = "claude";
        model = "claude-code/claude-haiku-4-5-20251001";
        extensions = [ ];
        path = [ ];
        person = null;
      };
    in
    assert lib.assertMsg (lib.any (
      package: lib.getName package == "pi-ask"
    ) home.home.packages) "An account with pi doesn't get pi-ask.";
    assert lib.assertMsg (
      home.jitsusama.pi.ask.plan == "pi"
    ) "pi-ask's plan isn't pi's own by default.";
    assert lib.assertMsg (
      !(builtins.tryEval (named "pi").jitsusama.pi.program).success
    ) "A machine may name its pi by a bare name, which the PATH would answer.";
    pkgs.runCommandLocal "pi-ask-answers-on-the-machines-plan" { } ''
      ${lib.getExe pkgs.bash} ${./tests/pi-ask-answers-on-the-machines-plan.sh} \
        ${onPi} ${onClaude} ${lib.getExe piClaude} ${inFolder}/bin ${onNamed} \
        ${ofAccount}
      touch $out
    '';

  # A run Joel typed rings with what chime.nix names, in the file the
  # harness's done-chime-widget reads, on Linux alone: the store's pw-play
  # and a ding, and no voice, since Joel kept only the bell on 9 November.
  # It names the shell's Do Not Disturb file, under the runtime folder,
  # which holds the ring while it's on. A Mac rings with its own sound, so
  # it gets no file.
  pi-rings-when-a-run-is-done =
    let
      home = account workstation;
      mac = account macWorkstation;
      file = "pi/agentic-harness.pi/done-chime-widget/sound.json";
      sound = builtins.fromJSON (builtins.unsafeDiscardStringContext home.xdg.configFile.${file}.text);
      store = path: builtins.unsafeDiscardStringContext path;
    in
    holds "pi-rings-when-a-run-is-done"
      "pi's ring names no ding or quiet file, another player, a voice, or reaches a Mac."
      (
        lib.hasPrefix builtins.storeDir sound.ding
        && sound.player == store (lib.getExe' pkgs.pipewire "pw-play")
        && (sound.quiet or null) == "quiet"
        && !(sound ? voice)
        && !(sound ? want)
        && !(mac.xdg.configFile ? ${file})
      );

  # A machine on the Claude plan has one pi, on it: the provider is an
  # extension pi finds by itself, pi starts on it and on Sonnet, Claude Code
  # is the one it drives, and there is no pi-claude beside it. The Ask row
  # follows, on the machine's own login. A work machine has none of this.
  # The plan's model is said once, so naming another moves both pis to it.
  # The provider's file is looked for as the check builds and never as
  # it's evaluated: a built path read at evaluation is built there,
  # inside the first evaluation of the tree's checks on a store that
  # lacks it.
  pi-runs-on-the-machines-plan =
    let
      onClaude = account (
        workstation.extendModules {
          modules = [ { home-manager.users.someone.jitsusama.pi.plan = "claude"; } ];
        }
      );
      onPi = account workstation;
      onAnother = account (
        workstation.extendModules {
          modules = [
            {
              home-manager.users.someone.jitsusama.pi = {
                plan = "claude";
                claude.model = "a-model";
              };
            }
          ];
        }
      );
      names = home: map lib.getName home.home.packages;
      extension = ".pi/agent/extensions/claude-code";
      message = "A machine's pi isn't on the plan it names, or a work machine's pi changed.";
      planned =
        onClaude.home.file ? ${extension}
        && onClaude.jitsusama.pi.settings.defaultProvider == "claude-code"
        && onClaude.jitsusama.pi.settings.defaultModel == "claude-sonnet-5"
        && onAnother.jitsusama.pi.settings.defaultModel == "a-model"
        && onClaude.home.sessionVariables ? PI_CLAUDE_CODE_COMMAND
        && !(lib.elem "pi-claude" (names onClaude))
        && onClaude.jitsusama.pi.ask.plan == "claude"
        && !(onPi.home.file ? ${extension})
        && onPi.jitsusama.pi.settings.defaultProvider != "claude-code"
        && lib.elem "pi-claude" (names onPi)
        && onPi.jitsusama.pi.ask.plan == "pi";
    in
    if planned then
      pkgs.runCommandLocal "pi-runs-on-the-machines-plan" { } ''
        test -f ${onClaude.home.file.${extension}.source}/index.ts || {
          echo ${lib.escapeShellArg message}
          exit 1
        }
        touch $out
      ''
    else
      holds "pi-runs-on-the-machines-plan" message false;
}
