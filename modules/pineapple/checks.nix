# The checks of pineapple, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
onLinux {
  # Its tests run as it builds: every saying in sayings.json, the real
  # messages of 13 November and 20 October among them, is judged the safe
  # word, a resume, an ask to stop or a near miss (no tag, a quote, talked
  # about, a joke, a bot) as the table says, and reaches what its words
  # and the place it was said in name, or everything, said so; and Slack's
  # answers become messages, oldest first, a bot's told apart, with the
  # thread each is in, and a stop's record is written whole and once; and
  # pineapple, Joel's own command, lists the stops standing, refuses a
  # resume where pi says it runs, and otherwise marks what a scope names
  # resumed, which clears its thread's reply; and pineapple serve serves
  # a live stop and alert as rows in the launcher's words, writes a shadow
  # one down only, and refuses a press from anything but Joel's shell;
  # and pineapple stop all, refused under pi, stops everything, refusing
  # agents' starts, stopping their timers and freezing their work but
  # never Joel's, here and on each machine running a session, until a
  # resume undoes exactly that.
  pineapple-judges-each-saying = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in pineapple, its tests included.
  pineapple-passes-clippy = passesClippy "pineapple-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The statuses pineapple decides what became of a stop by, and the word
  # it takes a keep by, are those the mycelium core locks ends
  # `stops keep` with, each read from the line of code that declares it
  # (stop-endings.nix), so a lock moving to a mycelium that renumbered an
  # ending or reworded a keep, or pineapple's constants drifting, fails
  # here, naming the file that fell short and how, rather than a stop on
  # everything being read on a machine as given where it wasn't, or owed
  # where it was refused. An ending mycelium gains fails here only where
  # it ends with a status pineapple reads as another's, or ends 0 in the
  # word of a keep; with a status of its own it is read as any status
  # unnamed is, a give that failed where it may have landed. Two endings
  # pineapple names that come to one status fail, whether or not its
  # constants followed them. A line of either match that no arm can be
  # read from fails too, a word that is no one plain word and a status
  # led by a nought among them, as does a constant or a static of the
  # reader's whose type spells `i32` that no status is read from, one
  # holding a name the reader doesn't declare as a number among them,
  # so an ending, or a status so declared, in a shape the reading
  # doesn't know isn't passed unseen. An ending pineapple names that
  # came to a status mycelium ends any failure with fails. The same
  # reading is shown on stand-ins for both places, which end in
  # statuses and a word of their own and are read only against each
  # other, so a real move changes none of them: each case
  # (stop-endings-cases.nix) names every line the reading must give and
  # no more, and a case that reads wrongly is said by name with what it
  # gave, before anything is said of the lock. It holds core's own
  # lock: a machine running a mycelium ahead of this lock is asked by a
  # pineapple with every check here green. And it weighs one tree: a
  # lock's move and a constant's, each passing in its own change, can
  # still meet on main, where only a run on main shows it.
  pineapple-reads-an-ending-as-its-node-gives-it =
    let
      inherit (import ./stop-endings.nix { inherit lib; }) shorts;
      read = file: if builtins.pathExists file then builtins.readFile file else null;
      locked = shorts {
        node = read "${self.inputs.mycelium}/src/stop_kept.rs";
        reader = read ./src/pause/carry/node.rs;
      };
      misread = import ./stop-endings-cases.nix { inherit lib shorts; };
    in
    holds "pineapple-reads-an-ending-as-its-node-gives-it" (
      if misread != { } then
        "stop-endings.nix no longer reads its stand-ins as it must: "
        + lib.concatStringsSep "; " (
          lib.mapAttrsToList (
            name: case: "${name} gave ${builtins.toJSON case.gave}, not ${builtins.toJSON case.must}"
          ) misread
        )
        + ". The stand-ins end in statuses of their own, so the reading changed, not an ending,"
        + " and what it reads of the lock and the tree says nothing until it is mended."
      else
        "Pineapple and the mycelium core locks no longer agree on how an ask to keep a stop"
        + " ends, so a stop on everything would be read wrongly on a machine whose node keeps"
        + " it. Each line names the file that fell short, which is not always the one that"
        + " moved: "
        + lib.concatStringsSep "; " locked
        + ". Where a status a constant holds moved, bring the constant in"
        + " modules/pineapple/src/pause/carry/node.rs to the node's, and its cases with it."
        + " Where one line says the node gives no status for an ending and another that an"
        + " ending of another name ends with the status its constant holds, the node renamed"
        + " it: change its name in `decided` of modules/pineapple/stop-endings.nix, or for a"
        + " keep or the unknown, which no constant holds, the name stop-endings.nix asks of"
        + " it by, and nothing in node.rs. Where the node has the ending under no name, take"
        + " its constant and what reads it from node.rs, and its pair from `decided`; where"
        + " it is the unknown, change what stop-endings.nix asks of it. Otherwise, where a"
        + " keep's status or word moved, or an ending came to share a status or a keep's"
        + " word, node.rs's reading of an answer has to change, or the lock not be taken."
        + " Where an ending came to a status mycelium ends any failure with, the lock is not"
        + " to be taken. Where node.rs gained an i32 constant paired with no ending, pair a"
        + " status with its ending in `decided`, and keep one that is no status out of that"
        + " file. Where node.rs is said to give a constant no value or more than one, or to"
        + " declare an `i32` in a line no status is read from, write each status there once"
        + " as `const NAME: i32 = N;`, N a plain number, or as a constant, under a name of"
        + " its own, of such names alone, and none in a static; change what stop-endings.nix"
        + " reads, and add its case to stop-endings-cases.nix, only where rustfmt laid out"
        + " anew a declaration that says what it said. Where a line of the node's is said"
        + " as one no arm can be read from, or its `fn status` or `fn word` as not read, and"
        + " it was reshaped with nothing changed, change what stop-endings.nix reads and add"
        + " its case; where it ends an ask in a way no reading should pass, leave the lock"
        + " untaken. A `fn status` that came to give other than a `u8` is such a way: the"
        + " program may then end with another number than its arm gives, so what a status"
        + " is read from has to change first. Where a file moved, change the path"
        + " modules/pineapple/checks.nix reads it by and the name stop-endings.nix and its"
        + " cases say it by."
    ) (locked == [ ] && misread == { });
  # pineapple-slack starts at login, reads pi's Slack sign-in from the
  # keyring as slack-unreads does, comes back as the new one after a
  # switch and after it fails, runs in the background slice, reads as its
  # own name in ps, runs live, and takes its row in For You with it as it
  # stops.
  pineapple-slack-starts-with-the-sign-in =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple-slack;
      waiting = "${home.xdg.stateHome}/mission/waiting/pineapple.json";
    in
    holds "pineapple-slack-starts-with-the-sign-in"
      "pineapple-slack lacks its login start, keyring, switch restart, restart, slice, name, --live, row or row cleanup."
      (
        lib.elem "default.target" unit.Install.WantedBy
        && !(home.systemd.user.paths ? pineapple-slack)
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList unit.Service.Environment)
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        # As home-manager takes ExecStart, each start is listed.
        && lib.any (lib.hasSuffix "/bin/pineapple-slack pineapple-slack run --live") (
          lib.toList unit.Service.ExecStart
        )
        # The program is handed the file its stop removes.
        && lib.elem ''"SAFE_WORD_WAITING=${waiting}"'' (lib.toList unit.Service.Environment)
        && lib.hasInfix "/bin/rm -f " unit.Service.ExecStopPost
        && lib.all (row: lib.hasInfix row unit.Service.ExecStopPost) [
          waiting
          "${dirOf waiting}/.writing/${baseNameOf waiting}"
        ]
      );
  # pineapple-github starts at login, reads Joel's GitHub sign-in through
  # gh, comes back as the new one after a switch and after it fails, runs
  # in the background slice, reads as its own name in ps, and runs live,
  # where only a repository's own stop Joel (src/github.rs).
  pineapple-github-starts-with-the-sign-in =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple-github;
    in
    holds "pineapple-github-starts-with-the-sign-in"
      "pineapple-github lacks its login start, sign-in, switch restart, restart, slice, name or --live."
      (
        lib.elem "default.target" unit.Install.WantedBy
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList unit.Service.Environment)
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && lib.any (lib.hasSuffix "/bin/pineapple-github pineapple-github run --live") (
          lib.toList unit.Service.ExecStart
        )
      );
  # Each other site a machine names is read by its own pineapple-NAME,
  # the GitHub reader searching the repositories named for what Joel
  # opened, with that site's sign-in, started as GitHub's is; none is read
  # unless named, and a name GitHub's or Slack's reader has is refused.
  pineapple-reads-each-site-named =
    let
      withSites =
        sites:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              { jitsusama.pineapple.sites = sites; }
            ];
          }
        ]);
      code = {
        origin = "https://code.example.com/api/v3";
        authoredBy = "joel@example.com";
        login = "joel.example";
        repos = [
          "example/shop"
          "example/other"
        ];
        signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
      };
      home = withSites { inherit code; };
      unit = home.systemd.user.services.pineapple-code;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      live =
        (withSites {
          code = code // {
            live = true;
          };
        }).systemd.user.services.pineapple-code;
      liveCommand = lib.concatStringsSep " " (lib.toList live.Service.ExecStart);
      readers = home: lib.filter (lib.hasPrefix "pineapple-") (lib.attrNames home.systemd.user.services);
      refused = home: lib.any (check: !check.assertion) home.assertions;
    in
    holds "pineapple-reads-each-site-named"
      "A named site lacks its reader, search, sign-in, start or shadow, one said live isn't, one is read unnamed, or a taken name or more than 20 repositories pass."
      (
        lib.hasSuffix (
          "/bin/pineapple-github pineapple-code run --origin https://code.example.com/api/v3"
          + " --site code --authored-by joel@example.com --login joel.example"
          + " --repo example/shop --repo example/other"
        ) command
        && lib.hasSuffix ", in shadow" unit.Unit.Description
        && lib.hasInfix " pineapple-code run --live --origin " liveCommand
        && !(lib.hasInfix "in shadow" live.Unit.Description)
        && lib.elem "SIGN_IN_KEYRING=${code.signIn}" (lib.toList unit.Service.Environment)
        && lib.elem "default.target" unit.Install.WantedBy
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && !(refused home)
        &&
          readers (withSites { }) == [
            "pineapple-github"
            "pineapple-slack"
          ]
        && refused (withSites {
          github = code;
        })
        && refused (withSites {
          code = code // {
            repos = map (n: "example/repo${toString n}") (lib.range 1 21);
          };
        })
      );
  # A machine naming a tool gateway hears Slack through it with a second
  # reader, started as Slack's is but only ever in shadow, keeping its
  # own state and telling For You in a file there that nothing reads,
  # while the keyring's reader stays pineapple-slack; and a machine naming
  # none has no such reader.
  pineapple-slack-hears-a-gateway-in-shadow =
    let
      withGateway =
        gateway:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              { jitsusama.pineapple.gateway = gateway; }
            ];
          }
        ]);
      signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
      at = url: withGateway { inherit url signIn; };
      home = at "https://gateway.example.com/mcp";
      unit = home.systemd.user.services.pineapple-slack-gateway;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      percent = (at "https://gateway.example.com/mcp?x=a%2Fb").systemd.user.services;
      encoded = lib.concatStringsSep " " (lib.toList percent.pineapple-slack-gateway.Service.ExecStart);
      refused = (at "http://gateway.example.com/mcp").assertions;
      keyring = home.systemd.user.services.pineapple-slack;
    in
    holds "pineapple-slack-hears-a-gateway-in-shadow"
      "The gateway's reader lacks its command, shadow or start, moves the state its sign-in reads, mangles a URL's %, takes plain http, runs unnamed, or takes the keyring's reader's place."
      (
        lib.hasInfix (
          "/bin/pineapple-slack pineapple-slack-gateway run"
          + " --gateway https://gateway.example.com/mcp --gateway-sign-in /nix/store/"
        ) command
        && !(lib.hasInfix "--live" command)
        && lib.hasSuffix ", in shadow" unit.Unit.Description
        && (unit.Service.Environment or [ ]) == [ ]
        && lib.hasInfix "mcp?x=a%%2Fb" encoded
        && lib.any (said: !said.assertion && lib.hasInfix "gateway.url" said.message) refused
        && lib.elem "default.target" unit.Install.WantedBy
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && !((withGateway null).systemd.user.services ? pineapple-slack-gateway)
        && !(lib.hasInfix "--gateway" (lib.concatStringsSep " " (lib.toList keyring.Service.ExecStart)))
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList keyring.Service.Environment)
      );
  # A machine saying its gateway's reader is live runs it as pineapple-slack
  # in the keyring's reader's place: live, given the gateway and its
  # sign-in, not the keyring, still handed and still taking away its row in
  # For You; and no shadow runs beside it.
  pineapple-slack-goes-live-through-a-gateway =
    let
      at =
        url:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              {
                jitsusama.pineapple.gateway = {
                  inherit url;
                  signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
                  live = true;
                };
              }
            ];
          }
        ]);
      home = at "https://gateway.example.com/mcp";
      percent = (at "https://gateway.example.com/mcp?x=a%2Fb").systemd.user.services;
      encoded = lib.concatStringsSep " " (lib.toList percent.pineapple-slack.Service.ExecStart);
      services = home.systemd.user.services;
      unit = services.pineapple-slack;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      environment = lib.toList unit.Service.Environment;
      waiting = "${home.xdg.stateHome}/mission/waiting/pineapple.json";
    in
    holds "pineapple-slack-goes-live-through-a-gateway"
      "pineapple-slack over a live gateway lacks --live, the gateway or its row, mangles a URL's %, is given more than its row, or runs beside a shadow."
      (
        lib.hasInfix (
          "/bin/pineapple-slack pineapple-slack run --live"
          + " --gateway https://gateway.example.com/mcp --gateway-sign-in /nix/store/"
        ) command
        && lib.hasInfix "mcp?x=a%%2Fb" encoded
        && environment == [ ''"SAFE_WORD_WAITING=${waiting}"'' ]
        && lib.hasInfix waiting unit.Service.ExecStopPost
        && lib.hasSuffix ", through a tool gateway" unit.Unit.Description
        && lib.elem "default.target" unit.Install.WantedBy
        && !(services ? pineapple-slack-gateway)
      );
  # pineapple, the daemon showing stops in the launcher, is started at
  # login for its socket, which systemd holds where the launcher looks,
  # knocks with notify-send, and reads its words from the launcher's
  # vocabulary; and its Pause All Agents has a plan naming systemctl,
  # mycelium and the agents' timers, keeping the compile cache.
  pineapple-serves-the-launcher-from-its-socket =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple;
      socket = home.systemd.user.sockets.pineapple;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      # Read for its shape only, so the store paths it names needn't build.
      pause = builtins.fromJSON (
        builtins.unsafeDiscardStringContext home.xdg.configFile."pineapple/pause.json".text
      );
    in
    holds "pineapple-serves-the-launcher-from-its-socket"
      "pineapple lacks its socket, login start, serve command, notice, words or pause plan."
      (
        socket.Socket.ListenStream == "%t/daemons/pineapple.sock"
        && lib.elem "pineapple.socket" unit.Unit.Requires
        && lib.elem "default.target" unit.Install.WantedBy
        && lib.hasInfix "/bin/pineapple pineapple serve --socket" command
        && lib.hasInfix "/bin/notify-send" command
        && lib.hasInfix "words.json" command
        && lib.hasSuffix "/bin/systemctl" pause.systemctl
        && lib.hasSuffix "/bin/mycelium" pause.mycelium
        && lib.elem "cadence*.timer" pause.timers
        && lib.elem "sccache.service" pause.keep
        && lib.elem "merge-net.service" pause.keep
        && builtins.isList pause.realms
      );
}
