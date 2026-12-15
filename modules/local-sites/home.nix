# Joel's local sites: the mocks, tours and records made just for him, served
# from ~/.local/share/jitsusama/sites on this machine alone, so none goes
# to a host other people reach. Its root holds a home page listing each
# site, and each site is a folder under it, reached at
# http://sites.localhost:8484/<site>/ (a browser sends any .localhost name
# to the machine itself). The sites are what sessions write, so they're
# state, never a Nix value; only the server and the home's builder are
# declared. Long because each live site's mount, row and feed are declared
# here together, so what the home says of a site is built beside it.
#
# The server is local-sites (src/main.rs says how), which serves the
# documents, the folders a module mounts at their own paths, and a live
# feed at /feed/<name> from each daemon a module declares, with the kinds
# and fields a page may read of it, so the server enforces what a page
# never sees. It answers only its own names on loopback and opens a feed
# only to its own pages. Under one name more, live.localhost, it serves
# the mounts and the feeds alone, never a document or the home, so a page
# there shares its origin with nothing a session wrote. Only such a page
# may ask a feed to act, and only an act the feed names (acts); no feed
# here names one yet. A browser can't say another page's origin, but any
# process on this machine that reaches the port can, so an act is as open
# as the port is.
#
# The home is built from sites.json, a row per site, which sessions write:
# home/home.py writes the list, its llms.txt and Markdown twin, and each
# page's strip, and copies the home's own styles in beside them; its
# keys and switch come from the kit, as every site's do. It runs whenever
# sites.json changes and at every switch, so a changed builder reaches
# the home without anyone running it. A live site's row is declared
# here beside its mount instead (rows), so what the home says of it is
# built with it; it stands in for any row sites.json still has at its
# path.
#
# A live site is built by Nix from its TypeScript on the kit (site.nix
# says how) and mounted here with the feed it watches. system/ is the
# first: how the whole system stands, watched live from the system
# daemon's socket; network/ draws the home network, watched live from
# net's (modules/net). Their sources are modules/system/site and
# modules/net/site, declared here rather than in their daemons' modules,
# so a machine with a daemon and no local sites still evaluates.
#
# mycelium/ is watched live from the machine's mycelium node: the realm's
# map (modules/mycelium/site), whose opened cell says what the cell is for
# and the plans it keeps. A machine in no realm has no node to read, so it
# has no map.
#
# disk/ accounts for every gigabyte on a disk, watched live from the
# disk-account daemon (modules/disk-guard/site). Its mount, row and feed are
# declared in disk.nix, which this imports, on every machine that imports
# the sites, as the network page's are here: one where the daemon's socket
# isn't there has the page all the same, and the page says so.
#
# code/ draws every repository on the disk, watched live from the repos
# daemon (modules/repos), and the cells at work in them from the node. Its
# homes.json, where each repository and tree is home on it, changes with
# the disk, so the daemon writes it into the documents as it reads, which
# answer for the mount (modules/repos/src/homes.rs). A machine without
# repos has none of it.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.local-sites;
  local-sites = pkgs.callPackage ./package.nix { };
  sites = import ./site.nix { inherit lib pkgs; };
  # The theme's web kit (modules/theme/web), which every site's page and the
  # home read from the one copy the sites share.
  webKit = config.xdg.dataFile."jitsusama/web".source;
  documents = "${config.xdg.dataHome}/jitsusama/sites";
  # Where the sites are: what the server listens on and names itself by,
  # and what a program that asks is told (address), so the two can't part.
  host = "sites.localhost";
  port = 8484;
  # The acting name: apart from the names below, so that nothing a session
  # writes is ever served under it.
  acting = "live.localhost";
  # Loopback, under the names a browser sends there by itself.
  served = pkgs.writeText "local-sites.json" (
    builtins.toJSON {
      listen = "127.0.0.1:${toString port}";
      names = [
        host
        "localhost"
        "127.0.0.1"
      ];
      inherit acting documents;
      inherit (cfg) mounts feeds;
    }
  );
  # What the home says of a live site, as a row of sites.json says it.
  row = lib.types.submodule {
    options = {
      name = lib.mkOption {
        type = lib.types.str;
        description = "The site's name, as the home lists it.";
      };
      what = lib.mkOption {
        type = lib.types.str;
        description = "What the site shows, in a sentence.";
      };
      asks = lib.mkOption {
        type = lib.types.str;
        default = "";
        description = "What the site asks of Joel, if anything.";
      };
      homes = lib.mkOption {
        type = lib.types.listOf (lib.types.either lib.types.str (lib.types.attrsOf lib.types.str));
        default = [ ];
        description = ''
          The kinds of thing the site is home to, each a kind's name or a kind
          with its address pattern, as a row of sites.json says them.
        '';
      };
    };
  };
  # Each declared row as home.py reads it: an app, growing, and live. Its
  # strip is the one its build writes, so the home writes none. The home
  # writes every row it lists into rows.json, these as declared, for the
  # homes' readers (system's, the web-design skill's, Code's). System's and
  # Code's read it first and sites.json only without it, and its live rows
  # stay in sites.json too, so rolling this back means taking rows.json
  # away as well, or they keep reading the last rows it wrote. A session's
  # edit to a live row there no longer reaches the home, since the
  # declaration stands in for it.
  declared = pkgs.writeText "local-sites-rows.json" (
    builtins.toJSON {
      sites = lib.mapAttrsToList (
        path: row:
        row
        // {
          path = "${path}/";
          kind = "app";
          when = "live";
        }
      ) cfg.rows;
    }
  );
  kind = lib.types.submodule {
    options = {
      fields = lib.mkOption {
        type = lib.types.nullOr (lib.types.listOf lib.types.str);
        default = null;
        description = ''
          The only fields of the kind's records a page is shown, besides
          the key, and the only ones the daemon is asked for; null shows
          them all.
        '';
      };
      deep = lib.mkOption {
        type = lib.types.nullOr (lib.types.listOf lib.types.str);
        default = null;
        description = ''
          Fields the daemon is asked to say deep, so a change inside one
          says only what moved in it, as the mycelium node's `deep` does.
        '';
      };
      latest = lib.mkOption {
        type = lib.types.nullOr lib.types.ints.positive;
        default = null;
        description = ''
          How many of the kind's records, the latest heard, the daemon is
          asked to keep a page told of, as the mycelium node's `latest`
          does; null asks for every one. A daemon that doesn't know it
          sends every one anyway.
        '';
      };
    };
  };
  feed = lib.types.submodule {
    options = {
      socket = lib.mkOption {
        type = lib.types.str;
        example = "daemons/net.sock";
        description = ''
          The daemon's socket, absolute or under the user's runtime folder.
        '';
      };
      kinds = lib.mkOption {
        type = lib.types.attrsOf kind;
        description = ''
          The kinds a page may read, by name; a kind not named here is
          refused, so a feed shows no more than its module declared.
        '';
      };
      silent = lib.mkOption {
        type = lib.types.nullOr (lib.types.ints.between 500 120000);
        default = null;
        example = 15000;
        description = ''
          How long, in milliseconds, the daemon may keep a try of the
          server's watch waiting, to connect and then again for its first
          answer, before the feed's pages are told so; null leaves the
          server's own five seconds. It is for a daemon timed past those
          on a machine. The bounds are the server's own (src/config.rs),
          which refuses a time outside them as it starts.
        '';
      };
      acts = lib.mkOption {
        type = lib.types.listOf (
          lib.types.enum [
            "pause"
            "resume"
            "wake"
            "park"
            "stop"
            "close"
            "talk"
          ]
        );
        default = [ ];
        description = ''
          The acts a page may ask the feed's daemon to do to a session, named
          by its address: each of these but talk as the steer of its name,
          and talk as words said to it. The server writes each as a steer
          from Joel (src/act.rs), so a feed naming any lets a page steer his
          sessions as he does. Only a page on the acting name,
          http://${acting}:${toString port}, may ask one, since no document is
          served there; a page on any other name is refused, as is every
          act on a feed that names none.
        '';
      };
    };
  };
  root = "%h/.local/share/jitsusama/sites";
  realm = config.jitsusama.mycelium.realm or null;
  # Rows naming a site nothing is mounted at.
  unmounted = lib.attrNames (removeAttrs cfg.rows (lib.attrNames cfg.mounts));

  # The sites' ask row refuses a choice or act posing as one of the
  # launcher's acts on a look by core's own names for them (kit/ask.ts), so
  # a machine renaming one would let a page offer what For You refuses.
  lookActs = import ./look-acts.nix;
  # Words as the shell's Words.qml reads them: as words.json writes them,
  # by toJSON, which writes a set with an outPath or __toString as that,
  # whether it's a thing or its id. A store path's context, which fromJSON
  # refuses, says nothing of a word, so it goes.
  asRead = words: builtins.fromJSON (builtins.unsafeDiscardStringContext (builtins.toJSON words));
  coreWords = asRead (import ../quickshell/launcher/words.nix).value;
  # The file Words.qml reads, as this machine writes it; none where it has
  # no launcher, whose words are then no one's.
  wordsFile = config.xdg.configFile."quickshell/launcher/words.json" or null;
  # Whether the file is made from its text, as the launcher writes it: a
  # source given in its place wins over the text, which then says words
  # the launcher never reads. Such a source isn't read, since reading it
  # would build it while the machine is evaluated, so it's refused below.
  # Home-manager makes a text's source with writeTextFile, which carries the
  # text; were it not to, every machine with the launcher's words would be
  # refused, not let through, which local-sites-refuses-renamed-look-acts
  # holds.
  fromText =
    wordsFile.text or null != null
    && lib.isAttrs wordsFile.source
    && (wordsFile.source.text or null) == wordsFile.text;
  unreadWords = wordsFile != null && !fromText;
  # The machine's words as the file holds them, even where a machine writes
  # that text itself.
  machineWords =
    if fromText then
      builtins.fromJSON (builtins.unsafeDiscardStringContext wordsFile.text)
    else
      coreWords;
  # A thing's id as Words.qml keys it, made a string: a list of one id is
  # that id; no act's id holds a comma or is empty, or reads as an object,
  # so no other id can be one.
  keyOf =
    id:
    if builtins.isString id then
      id
    else if builtins.isList id && builtins.length id == 1 then
      keyOf (builtins.head id)
    else
      null;
  # A word's name as Words.qml names it: by the last thing of its id, so a
  # rename appended after core's own still counts, null where that thing
  # names none.
  nameIn =
    words: id:
    let
      things = words.things or [ ];
      thing = lib.findFirst (thing: keyOf (thing.id or null) == id) null (
        lib.reverseList (if builtins.isList things then things else [ ])
      );
    in
    if thing == null then id else thing.name or null;
  # A name as the refusal writes it, one that isn't words as JSON writes it.
  shownIn =
    words: id:
    let
      name = nameIn words id;
    in
    if name == null then
      "no name"
    else if builtins.isString name then
      name
    else
      builtins.toJSON name;
  renamedActs = lib.filter (id: nameIn machineWords id != nameIn coreWords id) lookActs;
  # Rows whose path isn't plain steps, which the home's builder refuses
  # (home/faults.py's ours), named here so the switch never gets that far.
  step = "[A-Za-z0-9_~-][A-Za-z0-9._~-]*";
  astray = lib.filter (path: builtins.match "${step}(/${step})*" path == null) (
    lib.attrNames cfg.rows
  );
  # Rows with no name, which the builder refuses as well (home/faults.py's
  # unlisted), named here for the same reason.
  nameless = lib.attrNames (lib.filterAttrs (_: row: row.name == "") cfg.rows);
  # Kinds two declared sites are home to, patterns the homes' readers would
  # drop, and kinds one site gives two patterns, each of which takes links
  # away (rows-homes.nix says how).
  declaredHomes = import ./rows-homes.nix { inherit lib; } cfg.rows;
  roots = config.jitsusama.repos.roots or null;
  # Whether the map reaches every cell of the realm (modules/mycelium/site/
  # map-check.sh): the map's live-page test, pointed at the page this
  # machine serves, for a reader such as the hourly card to count with
  # --json (map-check.nix).
  mapCheck = import ./map-check.nix { inherit lib pkgs; };
  # The home's folder whole, since its builder reads the page and styles
  # there, and imports what is beside it.
  homeSource = "${import ./home-source.nix}";
  python = lib.getExe pkgs.python3;
  # The builder and what it is handed: the home's folder, the documents, the
  # theme and the rows declared.
  builder = [
    "${homeSource}/home.py"
    homeSource
    "${config.xdg.dataHome}/jitsusama/sites"
    "${webKit}/theme.css"
    "${declared}"
  ];
  build = lib.escapeShellArgs ([ python ] ++ builder);
  # What runs the builder as the machine switches, and decides by how it
  # ends whether the switch goes on.
  atASwitch = lib.escapeShellArgs (
    [
      python
      "${homeSource}/at-a-switch.py"
    ]
    ++ builder
  );
in
{
  # Every live site wears the theme's web kit, and the disk's page is
  # declared in a file of its own.
  imports = [
    ../theme/home.nix
    ./disk.nix
  ];

  options.jitsusama.local-sites.address = lib.mkOption {
    type = lib.types.str;
    default = "http://${host}:${toString port}/";
    readOnly = true;
    description = ''
      Where a browser on this machine finds the sites, each at
      <address><name>/, for a program that opens one to be told rather
      than to write the server's name and port a second time.
    '';
  };

  options.jitsusama.local-sites.documents = lib.mkOption {
    type = lib.types.str;
    default = documents;
    readOnly = true;
    description = ''
      The folder the documents are served from, each a folder of its own
      at <address><name>/, for a program that lays one to be told rather
      than to write the folder's name a second time.
    '';
  };

  options.jitsusama.local-sites.feeds = lib.mkOption {
    type = lib.types.attrsOf feed;
    default = { };
    description = ''
      The daemons a page may read live, each at /feed/<name>, with the
      kinds and fields of each it may read. The server passes only hello,
      get, list, watch, unwatch and health, and, from a page on the acting
      name alone, an act the feed names in its acts.
    '';
  };

  options.jitsusama.local-sites.rows = lib.mkOption {
    type = lib.types.attrsOf row;
    default = { };
    description = ''
      What the home says of each live site, by the name it's mounted at,
      in place of a row of sites.json at its path.
    '';
  };

  options.jitsusama.local-sites.mounts = lib.mkOption {
    type = lib.types.attrsOf lib.types.path;
    default = { };
    description = ''
      Folders Nix built, each served at /<name>/ ahead of the documents,
      as a live site's pages are.
    '';
  };

  config.jitsusama.local-sites = {
    mounts = {
      local-sites = sites.shared webKit;
      system = sites.localSite {
        name = "system";
        src = ../system/site;
        inherit webKit;
        # Its emphasis, as its styles mark it, in the person's rose: gold
        # says only that something is worth a look there.
        tint = "person";
      };
      network = sites.localSite {
        name = "network";
        src = ../net/site;
        inherit webKit;
        # Everything on its map is a machine, so it wears their hue too.
        tint = "machine";
      };
      # The house's own devices, each as itself with its controls, read from
      # the same daemon as the network page (modules/net/home-site).
      home = sites.localSite {
        name = "home";
        src = ../net/home-site;
        inherit webKit;
        # The house is where he lives, so it wears the person's rose; gold
        # keeps its one meaning, and heat and cold are drawn on a dial alone.
        tint = "person";
      };
    }
    // lib.optionalAttrs (realm != null) {
      # The realm drawn as a map, live from its node (modules/mycelium/site).
      mycelium = sites.localSite {
        name = "mycelium";
        src = ../mycelium/site;
        inherit webKit;
        # Its mark, in the hue the theme gives what programs are.
        tint = "program";
      };
    }
    // lib.optionalAttrs (roots != null) {
      # Every repository on the disk as a grove, live from the repos daemon
      # (modules/repos/site). Its trees are leaves, so it wears the hue the
      # theme gives what's well and growing.
      code = sites.localSite {
        name = "code";
        src = ../repos/site;
        inherit webKit;
        tint = "success";
      };
    };
    # What the home says of each mount, a row beside it, so a site's row
    # is there exactly when the site is.
    rows = {
      system = {
        name = "Your machines, now";
        what = lib.concatStrings [
          "Every machine you have as one outline: each machine at hand with what it "
          "carries and the room it has left, and the cloud's at work, idle and out of "
          "reach, each opened in place to its figures."
        ];
        asks = lib.concatStrings [
          "Step through the rows with j and k and open one with Return; say whether "
          "the first screen tells you what is at work, what is idle and what asks."
        ];
        # Each machine's address on the page, which every other site links to:
        # opened there, its cursor starts on that machine.
        homes = [
          {
            kind = "machine";
            address = "#machine={name}";
          }
        ];
      };
      network = {
        name = "Your home network, now";
        what = lib.concatStrings [
          "Your home network as a house, floor by floor: every device on the Wi-Fi "
          "point it hangs from, what is worth a look, and each one's way out to the "
          "internet, hop by hop."
        ];
        asks = lib.concatStrings [
          "Open a floor, then this machine, to trace its way out to the internet; "
          "say what you'd want it to show."
        ];
      };
      home = {
        name = "Your home, now";
        what = lib.concatStrings [
          "Each device in the house as itself, a thermostat's dial and a TV's "
          "screen, with its controls where they stand and the line that changes each."
        ];
        asks = lib.concatStrings [
          "Open the thermostat, then its mode, and say whether each line is the one "
          "you'd type; nothing on the page changes a device."
        ];
      };
    }
    // lib.optionalAttrs (realm != null) {
      mycelium = {
        name = "Your mycelium, now";
        what = lib.concatStrings [
          "A live map of every cell at work for you, each set where its talk puts "
          "it, with a line for each pair that talks and each making; a cell opens "
          "to what it is for and how far its plans have come."
        ];
        asks = "Keep it open a while; say what you'd want to see that it doesn't show.";
        # Each cell's address on the map, which every other site links a
        # cell to: opened there, the map goes in to it. The map reads a cell's
        # whole link there too, mycelium:cell/<ADDRESS>@<machine>, as its
        # address alone.
        homes = [
          {
            kind = "cell";
            address = "#cell={name}";
          }
        ];
      };
    }
    // lib.optionalAttrs (roots != null) {
      code = {
        name = "Code";
        what = lib.concatStrings [
          "Every repository on this machine drawn as a tree, its worktrees as leaves "
          "coloured by when each was last written, with its open pull requests and "
          "the agents at work in each, moving the moment git writes."
        ];
        asks = "Press ? for its keys; say whether it reads at a glance.";
        homes = [
          "repository"
          "tree"
        ];
      };
    };
    feeds = {
      # The system daemon's summary, its parts and their things, the
      # machines and the builders they send builds to (modules/system), each
      # told whole: a page shows all of each. A kind the daemon keeps but
      # this doesn't name never reaches a page.
      system = {
        socket = "daemons/system.sock";
        kinds = {
          summary = { };
          part = { };
          machine = { };
          builder = { };
        };
      };
      # net's devices, the links between them, the sources it read them from,
      # the internet, the concerns worth a look and the game consoles away
      # (modules/net/src/serve.rs), each told whole but a console away, of
      # which the page reads only its name and when it was last on. The
      # upload's use, which net reads only while it's watched, isn't the
      # page's to ask for.
      net = {
        socket = "daemons/net.sock";
        kinds = {
          device = { };
          link = { };
          source = { };
          internet = { };
          concern = { };
          away.fields = [
            "id"
            "name"
            "since"
          ];
        };
      };
    }
    // lib.optionalAttrs (realm != null) {
      # The realm's node on this machine. The map reads, of each forage,
      # only its cell, the purpose its quest states, the documents it keeps
      # (each one's kind, title and steps ticked and open) and its lineage,
      # for who started it or what it split from: the four fields its
      # forage.ts reads, and no other is passed
      # (forage-feed-passes-only-what-the-map-reads), so what a quest waits
      # on its person for, and the needs a cell serves and relies on, reach
      # no page. It reads its cells whole, as `mycelium networks` draws
      # them; of each machine only what its foot and its outline say; and
      # the balance service's latest reading whole, for each machine's
      # share of the work. Of each tie between two cells, when they last
      # talked, how much each said this hour and today, and how strong it
      # stood then, never what was said, of what kind or where it went. Of
      # each feeding, which receptor fed which cell and when, never the
      # change itself or what kind it was. Of each builder the machine
      # sends its builds to, the map reads how it stands and what it
      # builds, never its host: its `said` is the node's reason, which
      # names the way it's reached (a jump host, a proxy) but never an
      # address. The map draws its cells by their talk, and a receptor's
      # line to each cell that listens by the `networks` each cell's own
      # record lists. Of a network's own record it reads only what opens
      # it on one, as the launcher's link asks: its name, its title, its
      # cells and the one that leads it, the four fields its network.ts
      # reads (network-feed-passes-only-what-the-map-reads), never its
      # machines, its builders or its counts. No page reads a message, a
      # question waiting or a hold any more, and none of those is passed.
      node = {
        socket = "mycelium/${realm}.sock";
        kinds = {
          forage.fields = [
            "cell"
            "purpose"
            "documents"
            "lineage"
          ];
          cell = { };
          machine.fields = [
            "name"
            "state"
            "model_name"
            "os"
            "system"
            "cpu"
            "memory"
            "disk"
            "disk_free"
            "disk_band"
            "power"
            "room"
            "declared"
            "measured_at"
          ];
          balance = { };
          builder.fields = [
            "name"
            "state"
            "systems"
            "jobs"
            "lent"
            "said"
          ];
          tie.fields = [
            "heard"
            "hour"
            "today"
            "strength"
          ];
          fed.fields = [
            "receptor"
            "cell"
            "at"
          ];
          network.fields = [
            "name"
            "title"
            "cells"
            "lead"
          ];
        };
      };
    }
    // lib.optionalAttrs (roots != null) {
      # The repos daemon's reading, repositories, checkouts, trees and
      # changes (modules/repos/src/feed.rs), each told whole: Code draws all
      # of each, and none holds more than git's heads and GitHub's checks.
      # Its using records say how many processes work in each folder and
      # what they take, never which.
      repos = {
        socket = "daemons/repos.sock";
        kinds = {
          reading = { };
          repository = { };
          checkout = { };
          tree = { };
          change = { };
          using = { };
        };
      };
    };
  };

  config.systemd.user.paths = {
    local-sites-home = {
      Unit.Description = "Watches the sites' record for the home";
      Path.PathChanged = "${root}/sites.json";
      Install.WantedBy = [ "paths.target" ];
    };
  };

  config.home.packages = lib.optional (realm != null) mapCheck;

  # The config the unit serves, where its help's example reads it, so
  # what it serves can be read without finding its path in the store.
  config.xdg.configFile."local-sites/local-sites.json".source = served;

  config.assertions = [
    # A machine renaming the launcher's acts on a look (renamedActs above).
    # A words file local-sites can't read, as a source given in its text's
    # place, could rename them unseen (fromText above).
    {
      assertion = !unreadWords;
      message = lib.concatStrings [
        "the launcher's words.json is given as a source, which local-sites can't read "
        "to hold the launcher's acts on a look to core's names: write it as text"
      ];
    }
    {
      assertion = renamedActs == [ ];
      message = lib.concatStrings [
        "the launcher's words.json, as jitsusama.quickshell.launcher.words or the machine "
        "writes it, renames the launcher's acts on a look ("
        (lib.concatMapStringsSep ", " (
          id: "${id} from ${shownIn coreWords id} to ${shownIn machineWords id}"
        ) renamedActs)
        "), which the sites' ask row knows only by core's names, "
        "so a page would offer a choice For You refuses: keep core's names for them"
      ];
    }
    # A row the home lists with nothing mounted at its path would send Joel
    # to a page that isn't there.
    {
      assertion = unmounted == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows names sites with no mount: ${toString unmounted}; "
        "remove them from jitsusama.local-sites.rows too"
      ];
    }
    {
      assertion = astray == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows names sites by paths that lead off the sites: "
        "${toString astray}; name each by plain steps of letters, digits and -._~, "
        "none starting with a dot"
      ];
    }
    {
      assertion = nameless == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows names sites with no name: ${toString nameless}; "
        "give each the name the home lists it by"
      ];
    }
    {
      assertion = declaredHomes.homedTwice == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows names more than one site as home to a kind: "
        "${lib.concatStringsSep "; " declaredHomes.homedTwice}; let one site be each kind's home"
      ];
    }
    {
      assertion = declaredHomes.dropped == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows gives patterns the homes' readers drop: "
        "${lib.concatStringsSep "; " declaredHomes.dropped}; give each a kind and an "
        "address that is a fragment (#) on its own page holding {name}, in plain bytes"
      ];
    }
    {
      assertion = declaredHomes.patternedTwice == [ ];
      message = lib.concatStrings [
        "jitsusama.local-sites.rows gives a kind more than one pattern on one site: "
        "${lib.concatStringsSep "; " declaredHomes.patternedTwice}; keep one, since the "
        "homes' readers take the first and never draw the others' links (lib.mkForce "
        "replaces the homes a site already declares rather than adding to them)"
      ];
    }
  ];

  # A switch builds the home too, since a changed builder or page changes
  # no file the path unit watches. A run that changes nothing writes nothing.
  # One that keeps the last build for a record it can't open, or can read no
  # row of, says so and fails by a code of its own, the builder's RECORD.
  # So does one that builds a first home without the record, there being
  # no last build to keep, or that lists a declared row past a link in the
  # documents leading to a file of the home's own, or that passes over a
  # file of its own the documents won't take, or finds the documents barred
  # to this account with a file to change. The service below fails with it.
  # The switch goes on past that code alone, saying in a line of its own that
  # the last home still serves, that none is built yet, or that one was built
  # past what the builder said, and that `systemctl --user start
  # local-sites-home` builds it again once what the builder said is mended,
  # since home-manager ends at the first step that fails, and the steps after
  # this one, its units' reload among them, shouldn't wait on what sessions
  # write. The path unit builds only when the record changes, which moving
  # what is in a file's way never does, so the command is the remedy said.
  # Any other failure of the builder's is the machine's own, its disk's or
  # its limits' among them (home/laying.py), and ends the switch here, the
  # builder's own line for it said and, last, that the switch is to be run
  # again once that is mended (home/at-a-switch.py).
  config.home.activation.localSitesHome = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
    run ${atASwitch}
  '';

  config.systemd.user.services = {
    local-sites-home = {
      Unit.Description = "Builds the home of Joel's local sites from its record";
      Service = {
        Type = "oneshot";
        ExecStart = build;
        # A build that TERM or HUP stops takes its copy away, says in one
        # line that it was stopped and ends by that signal (home/laying.py's
        # stopped), which is the unit stopped and no failure of the build's.
        # A oneshot counts no signal as a clean end unless the unit names it.
        SuccessExitStatus = "SIGTERM SIGHUP";
        Slice = "background.slice";
      };
    };

    local-sites = {
      Unit.Description = "Serves Joel's local sites, on loopback only";
      Service = {
        ExecStartPre = "${lib.getExe' pkgs.coreutils "mkdir"} -p ${root}";
        # Its command line says its name, as a daemon's does (docs/daemons.md).
        ExecStart = "@${lib.getExe local-sites} local-sites --config ${served}";
        # Whatever Joel runs comes first; a page waits a moment at most.
        Slice = "background.slice";
        Restart = "on-failure";
        RestartSec = "5s";
      };
      Install.WantedBy = [ "default.target" ];
    };
  }
  // lib.optionalAttrs (roots != null) {
    # The daemon holds the record and hears the disk move, so it writes
    # Code's homes as it reads rather than anything reading every repository
    # again to write them. They're the code site's, which is declared here,
    # so here is where the daemon is told where they go.
    repos.Service.Environment = [ ''"REPOS_HOMES=${documents}/code/homes.json"'' ];
  };
}
