# The checks of local-sites, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
args@{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
let
  sites = import ./site.nix { inherit lib pkgs; };

  # The theme's own web kit, as a machine writes it, which the checks that
  # read pages live (live-checks.nix) build on; the -holds checks build on
  # an empty one.
  webKit = (account workstation).xdg.dataFile."jitsusama/web".source;

  # An account on a machine in a realm. Its feeds are what the live checks
  # (live-checks.nix) hand their servers, and what its node's feed passes of
  # a forage is what forage-feed-passes-only-what-the-map-reads holds to the
  # map, on every system. Each call of bareNixos evaluates a whole system, so
  # every check here and there shares this one.
  inRealm = account (bareNixos [
    self.nixosModules.workstation
    {
      home-manager.users.someone = {
        imports = [ self.homeModules.local-sites ];
        jitsusama.mycelium.realm = "harbour";
      };
    }
  ]);

  # Each field a page's code reads off a record at its top, which is one
  # it names after `record`: `text(record, "purpose")` or
  # `record["btrfs"]`. A field of something inside a record is read off
  # another name, and isn't one a feed declares.
  readOffARecord =
    let
      read = ''\(record, "([a-z_]+)"\)|record\["([a-z_]+)"]'';
    in
    code:
    lib.concatMap (lib.filter builtins.isString) (
      lib.filter builtins.isList (builtins.split read code)
    );

  # A check that passes where `problems` is empty, and otherwise fails
  # saying each, a line a problem. What it weighs is all evaluated, so it
  # builds on every system.
  saysEach =
    name: problems:
    pkgs.runCommandLocal name { } (
      if problems == [ ] then
        "touch $out"
      else
        ''
          printf '%s\n' ${lib.escapeShellArgs problems}
          exit 1
        ''
    );

  # A check that the node's feed, as a machine in a realm declares it,
  # passes every field the map reads off a record of `kind` and no other.
  # The map reads a kind so held in one file of modules/mycelium/site,
  # `reader`, which reads no other record. A record's key is always passed.
  nodeFeedPassesWhatTheMapReads =
    kind: reader:
    let
      passed = inRealm.jitsusama.local-sites.feeds.node.kinds.${kind}.fields;
      read = lib.unique (readOffARecord (builtins.readFile (../mycelium/site + "/${reader}")));
      dropped = lib.subtractLists ([ "key" ] ++ passed) read;
      unread = lib.subtractLists read passed;
      named = lib.concatStringsSep ", ";
    in
    saysEach "${kind}-feed-passes-only-what-the-map-reads" (
      lib.optional (read == [ ]) "no field read off a ${kind} record was found in ${reader}"
      ++ lib.optional (dropped != [ ]) "the map reads ${named dropped} of a ${kind}, which its feed drops"
      ++ lib.optional (
        unread != [ ]
      ) "the node's feed passes ${named unread} of a ${kind}, which the map doesn't read"
    );

  # What the disk's feed passes of a disk-account record, as a machine
  # declares it, and what it holds back (disk-fields.nix).
  diskPassed = inRealm.jitsusama.local-sites.feeds.disk.kinds.disk-account.fields;
  diskHeldBack = (import ./disk-fields.nix).heldBack;

  # The machines' page, built as the server serves it, on plain looks.
  plainLooks = {
    dark = {
      background = "black";
      person = "white";
    };
    light = {
      background = "white";
      person = "black";
    };
  };
  systemSite = sites.localSite {
    name = "system";
    src = ../system/site;
    webKit = pkgs.emptyDirectory;
    tint = "person";
    looks = plainLooks;
  };

  # The machines' page as one not yet redrawn is built: its own way home
  # taken off its mark's line whole, since such a page draws none and the
  # strip is its one link home, so the build writes the strip over it, which
  # the strip's checks read. It stands in for a page still wearing the
  # first head, whichever those are as each is redrawn, and goes with the
  # strip once none is left.
  stripSource = pkgs.runCommandLocal "system-site-without-its-way-home" { } ''
    cp -r ${../system/site} $out
    chmod -R u+w $out
    sed -i 's|<a class="way-home" href="../">[^<]*</a>||' $out/index.html
    # Said so it can fail: a status turned by ! alone never stops a build.
    if grep -q 'href="../"' $out/index.html; then
      echo "the page still links home: its way home no longer reads as this takes it off" >&2
      exit 1
    fi
    grep -q 'class="way-keys"' $out/index.html
  '';
  stripSite = sites.localSite {
    name = "system";
    src = stripSource;
    webKit = pkgs.emptyDirectory;
    tint = "person";
    looks = plainLooks;
  };

  # The home's builder run over a test's cases, by the Python a machine
  # builds its home with, on the folder it builds it from, and then
  # whatever else the cases are handed.
  homeBuilds =
    {
      name,
      cases,
      handed ? [ ],
    }:
    pkgs.runCommandLocal name { } ''
      ${lib.getExe pkgs.bash} ${cases} ${
        lib.escapeShellArgs (
          [
            (lib.getExe pkgs.python3)
            ./home
          ]
          ++ handed
        )
      }
      touch $out
    '';
in
# The ask row's checks change with the kit's ask.ts and the launcher's look
# code alone, so they sit beside it.
import ./ask-checks.nix args
# The checks reading a live page in headless Chromium change with each
# page's tests and tests/live_page.py, so they sit beside it, on this
# file's realm, sites and web kit.
// import ./live-checks.nix (
  args
  // {
    inherit inRealm sites webKit;
  }
)
# What a switch refuses of the declared rows is read off a machine evaluated
# for it alone, so it sits apart, on this file's account in a realm.
// import ./rows-checks.nix (args // { inherit inRealm; })
# What the home's builder does with a fault and with its copies runs on a
# stand-in for a disk, and the two share their cases' groundwork, so they
# sit beside it.
// import ./home-checks.nix { inherit homeBuilds; }
// {
  # The kit typechecks and its tests pass as it builds (kit/tests).
  local-sites-kit-holds = sites.kit;

  # The system page typechecks on the kit and builds, its tests passing
  # (modules/system/site/tests). Its page's theme is no part of what it
  # proves, so it's built on an empty one, its looks plain black and white.
  system-site-holds = systemSite;

  # Every live page opens with the strip localSite writes, once, after its
  # skip link, saying only that it's an app, and reads the theme from the
  # sites' one copy with no kit/ of its own; and a page that carries its own
  # strip, reads no theme from that copy, or whose styles read a kit/ of
  # their own, fails its build, saying so; and so does a sheet esbuild
  # refuses, warns on or crashes on, or a sheet or a script keeping a
  # comment, saying which; and the sheets a site, the kit and the theme
  # build reach a page without their comments, and a site's scripts without
  # one marked to stay
  # (tests/each-live-page-opens-with-the-strip.sh).
  each-live-page-opens-with-the-strip =
    pkgs.runCommandLocal "each-live-page-opens-with-the-strip" { }
      ''
        ${lib.getExe pkgs.bash} ${./tests/each-live-page-opens-with-the-strip.sh} ${
          lib.escapeShellArgs [
            "${stripSite}"
            ./site.sh
            (lib.getExe' pkgs.typescript "tsc")
            (lib.getExe pkgs.nodejs)
            (lib.getExe pkgs.esbuild)
            ../theme/web/bare-sheet.sh
            ./kept-comments.sh
            "${./kit}"
            "${stripSource}"
            "system"
            "${sites.kit}/kit"
            "${webKit}"
          ]
        }
        touch $out
      '';

  # Every live page off the waiting list opens with the kit's head as
  # sites.md writes it: one header holding its first heading, its parts in
  # their order and nothing else, the one "?" that shows its list of keys
  # itself, an eyebrow of two phrases, only the standing line's status
  # live, no line of keys or switch in it, and the kit's head.css linked; a page still waiting passes until it keeps to the head,
  # then fails until it's taken off, and no page joins the list; every page
  # a machine in a realm mounts is judged; and the gate passes sites.md's own
  # head and names each way a page strays from it (tests/heads.py,
  # tests/heads-test.py). Its pages and waiting list are in heads.nix.
  heads-are-the-kits = import ./heads.nix {
    inherit lib pkgs;
    inherit (inRealm.jitsusama.local-sites) mounts;
  };

  # The disk's page typechecks on the kit and builds, its tests passing
  # (modules/disk-guard/site/tests), on the same plain looks. Among them
  # the page reads and draws the record the disk-account daemon's own
  # suite tells, from the one file both read, and reads the same account
  # from that record trimmed to the fields the feed passes, as a machine
  # declares it, which is handed in here as the live test is handed it.
  disk-site-holds = sites.localSite {
    name = "disk";
    src = ../disk-guard/site;
    webKit = pkgs.emptyDirectory;
    tint = "voice";
    env.DISK_KINDS = builtins.toJSON inRealm.jitsusama.local-sites.feeds.disk.kinds;
    looks = {
      dark = {
        background = "black";
        voice = "white";
      };
      light = {
        background = "white";
        voice = "black";
      };
    };
  };

  # The node's feed passes every field the map reads off a forage record,
  # and no other, as a machine in a realm declares it: a field the feed
  # dropped would leave an opened cell without its purpose or its plans
  # live, where the map's own tests hand it records whole and can't see it,
  # and a field the map doesn't read is one more of a quest's words on a
  # feed any page here can open. The map reads a forage's record in one
  # file, modules/mycelium/site/forage.ts, which reads no other record. A
  # record's key is always passed.
  forage-feed-passes-only-what-the-map-reads = nodeFeedPassesWhatTheMapReads "forage" "forage.ts";

  # The node's feed passes every field the map reads off a network's
  # record, and no other: its name, which an address opens the map on it
  # by, its title, its cells and the one that leads it. A field the feed
  # dropped would leave the map opened on a network with no cell of its
  # own, live, where the map's own tests hand it records whole and can't
  # see it; and a network's record says more than the map draws, its
  # machines and its builders among it, which no page is passed. The map
  # reads it in one file, modules/mycelium/site/network.ts.
  network-feed-passes-only-what-the-map-reads = nodeFeedPassesWhatTheMapReads "network" "network.ts";

  # The disk's feed decides each field the disk-account daemon's record
  # has at its top, once: it passes the field (`fields`, as a machine
  # declares the feed) or holds it back (`heldBack`), both in
  # disk-fields.nix. What the record has is each field the guard's list of
  # its answer's fields names as told, a line's first word where its
  # second isn't `untold`, as the daemon's suite reads that list
  # (modules/disk-account/src/serve/tests/tells.rs), and each field of the
  # record as the daemon's suite has it served, where what the daemon adds
  # as it serves is too (modules/disk-guard/site/tests/daemons-record.json).
  # So a field the daemon comes to tell at a record's top is on no
  # reader's feed, and fails here, until someone names it in one of the
  # lists; and neither list names a field no record has. Each line of the
  # guard's list is cut to its top name, since the server trims by that
  # alone: a field the daemon comes to tell inside one the feed passes
  # fails nothing here and is on the feed, where the daemon's own table
  # (modules/disk-account/src/serve/told.rs) is still the only gate. A
  # record's key is in neither list: every feed passes it.
  disk-feed-decides-each-field-the-daemon-tells =
    let
      lists = "modules/local-sites/disk-fields.nix";
      listed = lib.pipe ../disk-guard/tests/guard/account_fields.txt [
        builtins.readFile
        (lib.splitString "\n")
        (lib.filter (line: line != "" && !lib.hasPrefix "#" line && !lib.hasSuffix " untold" line))
        (map (line: lib.head (lib.splitString " " line)))
        (map (line: lib.head (lib.splitString "." (lib.head (lib.splitString "[" line)))))
        lib.unique
      ];
      served = lib.attrNames (lib.importJSON ../disk-guard/site/tests/daemons-record.json);
      told = lib.remove "key" (lib.unique (listed ++ served));
      named = lib.concatStringsSep ", ";
      either = diskPassed ++ diskHeldBack;
      undecided = lib.subtractLists either told;
      twice = lib.intersectLists diskPassed diskHeldBack;
      untold = lib.subtractLists ([ "key" ] ++ told);
    in
    saysEach "disk-feed-decides-each-field-the-daemon-tells" (
      lib.optional (listed == [ ]) (
        "no field told was found in the guard's list, "
        + "modules/disk-guard/tests/guard/account_fields.txt"
      )
      ++ lib.optional (undecided != [ ]) (
        "the disk-account daemon's record tells ${named undecided}, which the disk's feed "
        + "neither passes nor holds back: name each in fields or in heldBack, in ${lists}"
      )
      ++ lib.optional (twice != [ ]) (
        "the disk's feed both passes and holds back ${named twice}: "
        + "name each in fields or in heldBack, not both, in ${lists}"
      )
      ++ lib.optional (untold diskPassed != [ ]) (
        "the disk's feed passes ${named (untold diskPassed)}, which the disk-account daemon's "
        + "record doesn't tell: take each out of fields, in ${lists}"
      )
      ++ lib.optional (untold diskHeldBack != [ ]) (
        "the disk's feed holds back ${named (untold diskHeldBack)}, which the disk-account "
        + "daemon's record doesn't tell: take each out of heldBack, in ${lists}"
      )
      ++ lib.optional (lib.elem "key" either) (
        "the disk's feed names key, which every feed passes whatever it declares: "
        + "take it out of ${lists}"
      )
    );

  # The disk's feed passes each field the disk's page reads off a record
  # at its top (modules/disk-guard/site/model.ts and kept.ts) and no other,
  # as a machine declares it: nothing the page draws goes missing live,
  # and no field at a record's top reaches the feed's other readers for
  # no page's sake. Inside a field it passes the feed keeps nothing back,
  # so what the daemon tells there that no part of the page reads is on
  # the feed all the same. This finds a read by how the page's code
  # spells one off `record`; that a field read any other way is passed
  # too is a case of the page's own to hold, over the daemon's record
  # trimmed to these fields (modules/disk-guard/site/tests/daemon.test.ts).
  # A record's key is always passed.
  disk-feed-passes-what-its-page-reads-and-no-more =
    let
      read = lib.unique (
        lib.concatMap (file: readOffARecord (builtins.readFile file)) [
          ../disk-guard/site/model.ts
          ../disk-guard/site/kept.ts
        ]
      );
      named = lib.concatStringsSep ", ";
      dropped = lib.subtractLists diskPassed read;
      unread = lib.subtractLists read diskPassed;
    in
    saysEach "disk-feed-passes-what-its-page-reads-and-no-more" (
      lib.optional (read == [ ]) "no field read off a disk-account record was found in the page"
      ++ lib.optional (dropped != [ ]) (
        "the disk's page reads ${named dropped}, which its feed drops: name each in fields, "
        + "in modules/local-sites/disk-fields.nix"
      )
      ++ lib.optional (unread != [ ]) (
        "the disk's feed passes ${named unread}, which its page reads nowhere in model.ts or "
        + "kept.ts: hold each back, in modules/local-sites/disk-fields.nix"
      )
    );

  # The day the disk's page is tried on
  # (modules/disk-guard/site/tests/disk-account.json) says each kind of
  # root for what the machine's module declares a kind for, and holds the
  # class that module names for the Nix store
  # (modules/disk-guard/nixos.nix). The page calls six kinds by fewer
  # words, each matched by that sentence, and opens the class of that
  # name on what keeps the store, and its tests hold both to the day
  # (modules/disk-guard/site/tests/inside.test.ts, outline.test.ts). So a
  # sentence reworded in the module, or the class renamed, fails here
  # until the day says it after, and then fails the page's tests until
  # the page does: neither can move and leave the page's words behind
  # unseen. A kind the day tells with no sentence is the guard's own,
  # which the module declares nothing for. All of it is evaluated, so it
  # builds on every system.
  disk-day-says-what-the-machine-declares =
    let
      inherit (workstation.config.jitsusama.disk-guard.settings) account;
      told = lib.importJSON ../disk-guard/site/tests/disk-account.json;
      day = lib.head told.kinds.disk-account;
      declared = lib.mapAttrsToList (_: kind: kind.for or null) (
        lib.filterAttrs (_: kind: kind != null) account.store.holders
      );
      said = lib.filter (what: what != null) (map (kind: kind.for or null) day.store.kinds);
      store = "Nix store";
    in
    saysEach "disk-day-says-what-the-machine-declares" (
      map (
        what:
        "the day's store has a kind for \"${what}\", which modules/disk-guard/nixos.nix "
        + "declares no kind for: say it in modules/disk-guard/site/tests/disk-account.json as "
        + "the module does, then in SHORTER of modules/disk-guard/site/inside.ts"
      ) (lib.subtractLists declared said)
      ++ lib.optional (said == [ ]) (
        "the day's store says what no kind is for, so nothing holds the page's shorter names "
        + "to modules/disk-guard/nixos.nix"
      )
      ++
        lib.optional (!(account.classes ? ${store} && lib.any (class: class.name == store) day.classes))
          (
            "the machine's module or the day has no class named ${store}, which the page opens "
            + "on what keeps the store: NIX_STORE, in modules/disk-guard/site/outline.ts"
          )
    );

  # The network page typechecks on the kit and builds, its tests passing
  # (modules/net/site/tests), on the same plain theme as the system page's.
  network-site-holds = sites.localSite {
    name = "network";
    src = ../net/site;
    webKit = pkgs.emptyDirectory;
    tint = "machine";
    looks = {
      dark = {
        background = "black";
        machine = "white";
      };
      light = {
        background = "white";
        machine = "black";
      };
    };
  };

  # The home page typechecks on the kit and builds, its tests passing, on the plain looks.
  home-site-holds = sites.localSite {
    name = "home";
    src = ../net/home-site;
    webKit = pkgs.emptyDirectory;
    tint = "person";
    looks = plainLooks;
  };

  # The mycelium map typechecks on the kit and builds, its tests passing
  # (modules/mycelium/site/tests), on the same plain looks.
  mycelium-site-holds = sites.localSite {
    name = "mycelium";
    src = ../mycelium/site;
    webKit = pkgs.emptyDirectory;
    tint = "program";
    looks = {
      dark = {
        background = "black";
        program = "white";
      };
      light = {
        background = "white";
        program = "black";
      };
    };
  };

  # The code page typechecks on the kit and builds, its tests passing
  # (modules/repos/site/tests), on the same plain theme as the system page's.
  code-site-holds = sites.localSite {
    name = "code";
    src = ../repos/site;
    webKit = pkgs.emptyDirectory;
    tint = "success";
    looks = {
      dark = {
        background = "black";
        success = "white";
      };
      light = {
        background = "white";
        success = "black";
      };
    };
  };

  # The home's builder lists each site from its row, settled ones apart,
  # puts each row Nix declares in its recorded row's place, says each row in
  # rows.json as written, strips each page that asks, names documents with
  # scripts of their own, each address quoted, draws its mark in each look's
  # tint or the other's where one is missing, takes both from the theme it's
  # handed rather than a kit/ among the documents, leaves out and says a tint
  # or ground that isn't a colour, leaves out a recorded row whose path leads
  # off the sites, said once and counted, and fails on a declared one, lists
  # a proposal with what's to try, has a bed for every kind it has a word
  # for, and changes nothing on a second run
  # (tests/home-builds-from-its-rows.sh).
  home-builds-from-its-rows = homeBuilds {
    name = "home-builds-from-its-rows";
    cases = ./tests/home-builds-from-its-rows.sh;
  };

  # A row of sites.json the builder can't read is left out alone, said on
  # standard error, by its path or its place and why, and counted in the
  # home's own line, while every other row is built; a page that can't take
  # its strip is said and passed over; a record whose rows are all bad, or
  # that can't be opened, keeps the last build where one stands and builds a
  # first home without it where none does, saying which in one line and
  # ending by the code a switch goes on past; a bad row a declared row stands
  # in for goes unsaid, and a bad declared row fails the build, but for one
  # only a link in the sites' folder makes so, which is listed and said; a
  # record that holds no list of sites, or nests past what Python parses,
  # keeps the last build and ends 0; and what stands in the sites' folder in
  # the way of a file of the home's own is said in the home's words and
  # passed over, the build ending by that code and saying last that it stays
  # so, and what builds it again (tests/home-builds-past-a-bad-row.sh).
  home-builds-past-a-bad-row = homeBuilds {
    name = "home-builds-past-a-bad-row";
    cases = ./tests/home-builds-past-a-bad-row.sh;
  };

  # What a switch refuses in the declared rows' homes (rows-homes.nix), read
  # in evaluation alone, so the rules cost no machine of their own.
  local-sites-rows-homes-read-as-readers-do =
    let
      homes = import ./rows-homes.nix { inherit lib; };
      machines = {
        kind = "machine";
        address = "#machine={name}";
      };
      # The rows core declares, a row giving its kind both ways, and one
      # writing its pattern from the sites' root, all of which stand.
      standing = homes {
        system.homes = [
          "machine"
          machines
        ];
        code.homes = [
          "repository"
          "tree"
        ];
        network.homes = [ ];
        health.homes = [
          {
            kind = "part";
            address = "health/#part={name}";
          }
        ];
      };
      # A second site home to machines, and a dropped pattern beside them,
      # which claims nothing and so isn't a second home.
      twice = homes {
        system.homes = [ machines ];
        network.homes = [ "machine" ];
        health.homes = [
          {
            kind = "machine";
            address = "#m";
          }
        ];
      };
      # Every way a pattern is dropped: no name, no fragment, another page,
      # each byte that could break a link or markup, one that isn't visible
      # ASCII, no kind and no address.
      dropped = homes {
        network.homes =
          map
            (address: {
              kind = "device";
              inherit address;
            })
            [
              "#device"
              "device={name}"
              "system/#device={name}"
              "#device=<{name}>"
              "#device=\\{name}"
              "#device=\"{name}"
              "#device=`{name}"
              "#device={name} x"
              "#device={name}é"
              "#device=\t{name}"
            ]
          ++ [
            { address = "#device={name}"; }
            { kind = "device"; }
          ];
      };
      # A row giving one kind three patterns, of which the readers keep the
      # first alone, named once in their order, and a pattern the readers
      # drop anyway, which leaves the first standing. Another kind's pattern
      # between them hides none, nor does the kind given by name; the first
      # given again, from the page or from the sites' root, draws the same
      # links and is no second; and a dropped pattern ahead of a kept one is
      # no first.
      again = homes {
        code.homes = [
          {
            kind = "tree";
            address = "#tree={name}";
          }
          {
            kind = "tree";
            address = "code/#tree={name}";
          }
        ];
        network.homes = [
          {
            kind = "device";
            address = "#d";
          }
          {
            kind = "device";
            address = "#device={name}";
          }
        ];
        system.homes = [
          machines
          {
            kind = "part";
            address = "#part={name}";
          }
          "machine"
          {
            kind = "machine";
            address = "#host={name}";
          }
          {
            kind = "machine";
            address = "#m";
          }
          {
            kind = "machine";
            address = "system/#machine={name}";
          }
          machines
          {
            kind = "machine";
            address = "#third={name}";
          }
        ];
      };
      # What the switch says of each, so its words are read as well.
      droppedSaid = [
        ''network's device, "#device"''
        ''network's device, "device={name}"''
        ''network's device, "system/#device={name}"''
        ''network's device, "#device=<{name}>"''
        ''network's device, "#device=\\{name}"''
        ''network's device, "#device=\"{name}"''
        ''network's device, "#device=`{name}"''
        ''network's device, "#device={name} x"''
        ''network's device, "#device={name}é"''
        ''network's device, "#device=\t{name}"''
        ''network's pattern with no kind, "#device={name}"''
        "network's device, with no address"
      ];
      found = builtins.toJSON {
        inherit
          standing
          twice
          dropped
          again
          ;
      };
    in
    holds "local-sites-rows-homes-read-as-readers-do"
      "The declared rows' homes aren't refused as their readers would read them: ${found}."
      (
        standing == {
          homedTwice = [ ];
          dropped = [ ];
          patternedTwice = [ ];
        }
        && twice.homedTwice == [ "machine (network, system)" ]
        && twice.dropped == [ ''health's machine, "#m"'' ]
        && dropped.dropped == droppedSaid
        && dropped.homedTwice == [ ]
        &&
          again.patternedTwice == [
            ''system's machine, "#machine={name}", "#host={name}" and "#third={name}"''
          ]
        &&
          again.dropped == [
            ''network's device, "#d"''
            ''system's machine, "#m"''
          ]
        && again.homedTwice == [ ]
        && twice.patternedTwice == [ ]
        && dropped.patternedTwice == [ ]
      );
}
# The server is a Linux user service, and builds only there.
// onLinux {
  # Its tests run as it builds, the server started as its unit starts it
  # beside a stand-in daemon (tests/serve.rs): the documents and a mount
  # served, a file the browser holds answered by its tag alone and one
  # written since sent again, a stranger's name and a stranger's page
  # refused, two pages sharing one watch on the daemon and each told every
  # change trimmed to what the feed shows, an act refused before it reaches
  # the daemon, the acting name serving only what Nix built with its
  # framing forbidden,
  # an act refused to a page on a plain name and on a feed naming none,
  # each act a page on the acting name asks sent as the steer the server
  # writes, a second for a session refused while the first waits, one
  # never sent told from one sent and unanswered,
  # a daemon that isn't there said broken with why, and an
  # outage whose reason changes said again to each page, once a reason and
  # since its first break, with a page that joins told it as it then stands,
  # a reason that changes again inside ten seconds held back, and a daemon
  # that takes the connection in silence said broken once, no sooner than
  # its feed's time from that try, until it answers, where one that answered
  # or hung up inside it never is, a socket that takes no connection said so
  # as soon, a break soon after a moment live said since the outage's first,
  # a server given no thread for its clock ending in words, and one given
  # none for a connection, a watch or an ask saying so and serving on.
  local-sites-serves-its-sites = pkgs.callPackage ./package.nix { };
  # mycelium-map-check says the last reading's answer, and when, then that
  # it's looking again, before a stand-in for its browser test opens; it
  # keeps each answer whole for the next run, says nothing on the way as
  # JSON, hands pytest a test in a folder of its own, never the Nix
  # store, which pytest would list whole first, and refuses an answer for
  # another layout than the one it asks, for none, or that is no reading,
  # as text and as JSON (tests/map-check-answers-soon.sh).
  mycelium-map-check-answers-soon =
    let
      # Stands in for pytest and the browser: says what was beside the test
      # and what had been said on the way before it was opened, then answers,
      # for the layout by talk unless MAP_CHECK_BY names another, or with
      # MAP_CHECK_SAYS whole where a test sets it, so an answer that names
      # no layout, or is no reading at all, can be given too.
      slowly = pkgs.writeShellScript "slow-map-test" ''
        test=''${*: -1}
        ls -A "''${test%/*}" > "$MAP_CHECK_BESIDE"
        cat "$MAP_CHECK_ERR" > "$MAP_CHECK_BEFORE"
        if [[ -n ''${MAP_CHECK_SAYS:-} ]]; then
          printf '%s' "$MAP_CHECK_SAYS" > "$MAP_CHECK_SAID"
        else
          printf '%s%s%s' '{"at":"2026-01-02T14:09:54.139Z","by":"' "''${MAP_CHECK_BY:-talk}" \
            '","cells":3,"count":0,"failures":[]}' > "$MAP_CHECK_SAID"
        fi
      '';
      check = import ./map-check.nix {
        inherit lib pkgs;
        python = "${slowly}";
        test = "${./tests/live_page.py}";
        livePage = "${./tests}";
      };
    in
    pkgs.runCommandLocal "mycelium-map-check-answers-soon" { nativeBuildInputs = [ pkgs.jq ]; } ''
      ${lib.getExe pkgs.bash} ${./tests/map-check-answers-soon.sh} ${lib.getExe check}
      touch $out
    '';
  # clippy finds nothing in the server, its tests included.
  local-sites-passes-clippy = passesClippy "local-sites-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # The machines' page, laid out as a folder that stands alone, loads
  # nothing from outside it and holds no link to the sites' home: as it
  # ships, redrawn, with no way home on its mark's line, and as one not yet
  # redrawn (stripSource), with no strip. A site that still loads something
  # from outside, or links home under any name and however the address to
  # the folder above is written, fails its build, saying which file and
  # address. A link to another of the sites stays, as do the
  # ways out the modules draw, which lead where the host serving the folder
  # says (tests/a-live-site-stands-alone-as-a-folder.sh, and standalone.sh's
  # header for what it doesn't read). Its web kit is the Linux workstation's,
  # so it builds only here too.
  a-live-site-stands-alone-as-a-folder =
    let
      # Built on the real web kit, as a folder that leaves would be, so the
      # one it carries in is the theme's own.
      onTheKit =
        src:
        sites.localSite {
          name = "system";
          inherit src webKit;
          tint = "person";
        };
      site = onTheKit stripSource;
      redrawn = onTheKit ../system/site;
    in
    pkgs.runCommandLocal "a-live-site-stands-alone-as-a-folder" { } ''
      ${lib.getExe pkgs.bash} ${./tests/a-live-site-stands-alone-as-a-folder.sh} ${
        lib.escapeShellArgs [
          "${sites.standalone {
            name = "system";
            inherit site;
          }}"
          sites.standaloneScript
          "${site}"
          "${sites.kit}/kit"
          "${site.webKit}"
          "${sites.standalone {
            name = "system";
            site = redrawn;
          }}"
        ]
      }
      touch $out
    '';
}
