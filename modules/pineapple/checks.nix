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
  # here, each line opening with the file the fault is read in, rather than a stop on
  # everything being read on a machine as given where it wasn't, or owed
  # where it was refused. An ending mycelium gains fails here only where
  # it ends with a status pineapple reads as another's or as the
  # client's own on words it can't read, or ends 0 in the word of a
  # keep; with a status of its own it is read as any status unnamed
  # is, a give that failed where it may have landed. Two endings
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
  # statuses and a word of their own and are read by names of their
  # own and only against each other, so a real move, or a name changed
  # in the reading's `real`, changes none of them: each case
  # (stop-endings-cases.nix) names every line the reading must give and
  # no more, and the cases that read wrongly are counted, the first
  # three said by name with what each gave, before anything is said of
  # the lock. It holds core's own
  # lock: a machine running a mycelium ahead of this lock is asked by a
  # pineapple with every check here green. And it weighs one tree: a
  # lock's move and a constant's, each passing in its own change, can
  # still meet on main, so `merge-net ready` builds it at what a head
  # lands as (tools/merge-net/at-the-merge.txt); a merge ready wasn't
  # asked of, or was asked of on a Mac, is shown only by a run on main.
  pineapple-reads-an-ending-as-its-node-gives-it =
    let
      inherit (import ./stop-endings.nix { inherit lib; }) reading shorts;
      read = file: if builtins.pathExists file then builtins.readFile file else null;
      locked = shorts {
        node = read "${self.inputs.mycelium}/src/stop_kept.rs";
        reader = read ./src/pause/carry/node.rs;
      };
      misread = import ./stop-endings-cases.nix { inherit lib reading; };
      # A reading broken whole misreads nearly every case alike, so the
      # first three are shown and the rest counted.
      wrong = lib.attrNames misread;
    in
    holds "pineapple-reads-an-ending-as-its-node-gives-it" (
      if misread != { } then
        "stop-endings.nix no longer reads the stand-ins as its cases say"
        + " (stop-endings-cases.nix), ${toString (lib.length wrong)} of them"
        + lib.optionalString (lib.length wrong > 3) ", the first three shown"
        + ": "
        + lib.concatStringsSep "; " (
          map (
            name:
            "${name} gave ${builtins.toJSON misread.${name}.gave},"
            + " not ${builtins.toJSON misread.${name}.must}"
          ) (lib.take 3 wrong)
        )
        + ". The stand-ins end in statuses and by names of their own, so the reading or a"
        + " case changed, or the Nix or nixpkgs that evaluates them, not an ending, and what"
        + " the reading says of the lock and the tree is withheld until they agree."
      else
        lib.concatStringsSep " " [
          (
            "Pineapple and the mycelium core locks no longer agree on how an ask to keep a"
            + " stop ends, or can no longer be read as agreeing, so a stop on everything"
            + " could be read wrongly on a machine whose node keeps it. Each line opens with"
            + " the file it reads the fault in, which is not always the one that moved: "
            + lib.concatStringsSep "; " locked
            + "."
          )
          (
            "Read what changed in mycelium's src/stop_kept.rs, where anything did, before"
            + " mending: a line says what parted, not what the node meant by it."
          )
          (
            "Where node.rs is said to hold `/*`, write that comment as line comments, and a"
            + " `/*` in a string or a line comment so the two characters don't meet;"
            + " stop-endings.nix is not changed for it. Mend that first and read the check"
            + " again, since a comment so written may be all that another line here says."
          )
          (
            "Where node.rs holds a constant as one status and the node ends its ending with"
            + " another, or reads a keep by one word where the node says another, bring the"
            + " constant in modules/pineapple/src/pause/carry/node.rs to the node's, and its"
            + " cases with it, unless `client` of `real` in modules/pineapple/stop-endings.nix"
            + " names the constant."
          )
          (
            "A constant `client` names reads two things, its ending and how a mycelium here"
            + " that reads no act in what it is asked ends, so it never follows its ending to"
            + " another status. Where it is said to hold other than such a mycelium ends, put"
            + " it back; only where mycelium's src/main.rs came to end otherwise on words it"
            + " can't read does node.rs follow that, and the number `client` gives with it,"
            + " and never to a status mycelium ends any failure with: there, as where"
            + " stop-endings.nix is said to name such a status in `client`, the lock is not"
            + " taken."
            + " Where its ending left that status, give the ending a constant of its own in"
            + " node.rs, read as the old one is, and pair that in `decided` in the old one's"
            + " place, before anything else is paired. An ending said to end with a status"
            + " held by a constant `client` names is read as nothing asked here. Where"
            + " `decided` pairs that constant with no ending and the node means nothing asked"
            + " by the ending said, pair the two in `decided`. Where `decided` pairs the"
            + " constant with an ending still at that status, leave that pair: what is said"
            + " below of a gained ending that shares a status is what to follow. Otherwise"
            + " node.rs's reading of an answer has to change, or the lock not be taken."
          )
          (
            "Where the node gives no status for an ending, find what became of it there. If"
            + " it stands under another name and means what it meant, change its name in"
            + " `real`, its pair in `decided` or `keep` or `unknown` or `drop`, and bring its"
            + " constant to its status where that moved too, unless `client` names it; a"
            + " renamed keep shows as no status and no word for it, beside another ending that"
            + " ends 0 in the keep's word. If the node has it no longer, take its constant and"
            + " what reads it from node.rs, and its pair from `decided`; a constant `client`"
            + " names stays, with what reads it, and only its pair goes. A keep, an unknown or"
            + " a drop that is gone has no constant to take, and what stop-endings.nix asks of"
            + " it has to change. If it was split in two, or its status went to an ending that"
            + " means something else, node.rs's reading of an answer has to change first, or"
            + " the lock not be taken."
          )
          (
            "Otherwise, where a keep ends other than 0, an ending came to share a status or"
            + " a keep's word, or one ending is given two statuses or a keep two words,"
            + " node.rs's reading of an answer has to change, or the lock not be taken. Where"
            + " a gained ending shares a status and means what the ending paired with that"
            + " status means, node.rs reads it rightly as it is: it is stop-endings.nix, which"
            + " pairs a constant with one ending, that has to change, and its cases. Where the"
            + " ending said to share a status is the drop under a new name, which only a line"
            + " saying the node gives no status for the drop shows, change `drop` in `real`,"
            + " since a drop's status is not held."
          )
          "Where an ending came to a status mycelium ends any failure with, don't take the lock."
          (
            "Where node.rs gained an i32 constant paired with no ending, pair a status with"
            + " its ending in `decided`, name in `client`, with its number, one that reads"
            + " only how a mycelium here that reads no act in what it is asked ends, and keep"
            + " one that is no status out of that file."
          )
          (
            "Where node.rs is said to give a status's constant no value, find what became"
            + " of the constant before writing anything. Where it was renamed, rename its key"
            + " in `decided`, and in `client` where that names it. Where node.rs tells that"
            + " status from the others no longer, by the constant, by another name or by a"
            + " bare number, take its pair from `decided`; one `client` names goes from"
            + " `client` too only where pineapple means to read that status apart no longer,"
            + " and is otherwise put back with what read it. Where node.rs still tells the"
            + " status apart, by a bare number or by a name or a type the reading doesn't"
            + " see, do as said next: the status goes back into a constant node.rs decides"
            + " by. Where the declarations went to another file of pineapple's, change the"
            + " path modules/pineapple/checks.nix reads the reader by and the name"
            + " stop-endings.nix and its cases say it by. A constant nothing in node.rs reads"
            + " is never written back."
          )
          (
            "Otherwise, and where node.rs is said to give a constant more than one value,"
            + " or to spell an `i32` declaration in a line no status is read from, or to"
            + " hold a `const` or `static` with no `=` between it and the next `//` or its"
            + " line's end, write each status"
            + " there once, on a line of its own, as `const NAME: i32 = N;`, N a plain"
            + " number, or as a constant,"
            + " under a name of its own, of such names alone, and none in a static, and keep"
            + " an `i32` that is no status out of that file; where it is `KEPT` that has no"
            + " value or two, write the word once, on a line of its own, as"
            + " `const KEPT: &str = \"WORD\";`, WORD small"
            + " letters, digits and hyphens after a letter. A line said to hold a mark a"
            + " screen may not show is typed again whole, since it may read as written"
            + " rightly already, as is `KEPT`'s line where it is said to have no value and"
            + " reads rightly. A declaration of no status said to have no such `=` is"
            + " written through its `=` on that line, no comment between; a comment or a"
            + " string said so for words it holds is worded otherwise; a raw borrow said so"
            + " that is of no path and ends no block is written so that a semicolon, a comma"
            + " or a closing bracket follows its name on its line. Change what stop-endings.nix"
            + " reads, and add its case to stop-endings-cases.nix, only where rustfmt laid a"
            + " declaration out in a shape it doesn't read, as it folds a list that grew by a"
            + " declared name or a long type over lines, and the declaration holds nothing"
            + " else the reading wouldn't take, or where a line said to hold such a keyword"
            + " declares no constant or static of the file's own, as a trait's constant, a"
            + " generic's or a raw borrow that is of a path or ends a block, and can be written"
            + " no other way."
          )
          (
            "Where the node is said to open no one `impl Ended` block, to hold a line no"
            + " arm can be read from, to give a keep a status and no word, to hold no `fn"
            + " status` or `fn word` there or name one on more lines than one or on a line no"
            + " function is read from, not to follow one's opening with `match self {`, or to"
            + " hold one whose match is not read as closed, and the text was renamed, moved or"
            + " reshaped with nothing changed in how an ask ends, change what stop-endings.nix"
            + " reads, and the path where the block went to another file, and add its case;"
            + " where it ends an ask in a way no reading should pass, leave the lock untaken."
            + " A `fn status` that came to give other than a `u8` is such a way: the program"
            + " may then end with another number than its arm gives, so what a status is read"
            + " from has to change first."
          )
          (
            "The block's name, its two functions' and `KEPT` are the reading's own and the"
            + " stand-ins share them: where one of those was renamed and stop-endings.nix is"
            + " changed to read it, rename it in stop-endings-cases.nix's stand-ins and lines"
            + " as well, or every case reads wrongly."
          )
          (
            "Where a file is missing, it moved, or the lock went back to a mycelium from"
            + " before the act, which has no src/stop_kept.rs. The lock went back only where"
            + " the check mycelium-takes-its-callers-words refuses `stops keep` as well;"
            + " otherwise the file moved. Where it moved, change the path"
            + " modules/pineapple/checks.nix reads it by and the name stop-endings.nix and its"
            + " cases say it by. Where the lock went back, no status is misread, since a"
            + " mycelium from before the act ends an ask of the act 64, which pineapple reads"
            + " as nothing asked; but read node.rs's header on a mycelium gone back while a"
            + " node holds a copy before that lock is taken. This check has nothing to hold"
            + " there, and comes off with that move and back with the act."
          )
          (
            "Where stop-endings.nix is said to read by names that give an ending more than"
            + " one place, `real` is wrong and neither file: the keep and the unknown are two"
            + " endings, and the drop is neither, nor one paired with a status. A constant for"
            + " the keep or the unknown is paired in `decided` beside its place."
          )
          "A name changed in `real` changes no case: the stand-ins go by names of their own."
        ]
    ) (locked == [ ] && misread == { });
  # Each copy of a stop pineapple hands a node is one the mycelium core
  # locks takes as a stop's record. A node's client refuses a record
  # holding a field no room keeps, or one of another shape, before it
  # asks its node, and pineapple's own cases ask a stand-in that takes
  # anything: so a copy that gained a field, or a lock moving to a
  # mycelium that keeps fewer, would have every room refuse every stop
  # with all else here green. kept-copies.jsonl holds a copy a line,
  # and is held from both sides: a case of pineapple's
  # (src/pause/carry/node/tests/copies.rs) makes each from the records
  # its own makers give and fails where they aren't the file's lines;
  # here the locked client is handed each line for real, where no
  # node listens (takes-each-kept-copy.sh), after the carrier's words
  # for a room in a realm, which kept-copies-words.txt holds and the same
  # case holds to the carrier, and must read it and go on to ask. The
  # words for a machine in no realm are shown to no client. What
  # hands them is held first (holds-what-takes-each-kept-copy.sh): on
  # stand-ins for the client that end each way it reads, one that
  # outlasts its time and one that isn't there among them, and on the
  # locked client itself with copies it refuses before its node, each
  # of which must be named.
  # It holds core's own lock: a room running a mycelium ahead of or
  # behind it is asked by a pineapple with this green. It holds what
  # the client reads: the node here, asked next, may refuse an ask its
  # client took, and so may the room's. It holds a copy's size by the
  # cut of its words alone: one reaching more than a record has room
  # for is refused, and is in no line. And it weighs
  # one tree: a copy's change and a lock's move, each passing in its
  # own change, can still meet on main, where this runs the locked
  # program and so waits for the net's run there.
  pineapple-hands-a-node-copies-its-client-takes =
    let
      locked = self.inputs.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
    in
    pkgs.runCommandLocal "pineapple-hands-a-node-copies-its-client-takes" { } ''
      bash ${./holds-what-takes-each-kept-copy.sh} ${./takes-each-kept-copy.sh} \
        ${lib.getExe locked} ${./kept-copies-words.txt} ${./kept-copies.jsonl}
      touch $out
    '';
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
