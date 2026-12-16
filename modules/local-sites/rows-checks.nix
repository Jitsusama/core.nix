# The checks of what a switch does with the home's rows, which local-sites'
# checks.nix gathers beside its own: what it refuses of the rows a machine
# declares for its live sites, and that the home's own step ends it only
# for a fault of the machine's own, never for what sessions write; and, read
# from the config the same switch writes, that a machine with a desktop
# keeps a word to prove a browser by.
# The first is apart since it evaluates a machine of its own, one whose rows
# are wrong, where the rest share the machines checks.nix evaluates.
{
  account,
  holds,
  # An account on a machine in a realm, which checks.nix evaluates once and
  # hands here: the rows core declares, which nothing here refuses.
  inRealm,
  lib,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # The least and the most the server takes as a feed's `silent`, read
  # from where it refuses any other (src/config.rs), as the numbers there
  # are written, so the module is held to the server's bounds and not to
  # a copy of them here.
  silentWithin =
    let
      written = "SILENT_WITHIN: RangeInclusive<u64> = ([0-9_]+)\\.\\.=([0-9_]+);";
      code = builtins.readFile ./src/config.rs;
      found = lib.filter builtins.isList (builtins.split written code);
      count = digits: lib.toInt (lib.replaceStrings [ "_" ] [ "" ] digits);
    in
    if found == [ ] then
      throw "rows-checks.nix finds no SILENT_WITHIN written as a range in src/config.rs"
    else
      map count (lib.head found);
  least = lib.head silentWithin;
  most = lib.last silentWithin;
  # The unit home.nix declares to build the home, found by what it starts,
  # so the remedy the step says is held to that unit's name as declared and
  # not to a copy of the words.
  homeUnit =
    let
      builds = unit: lib.hasInfix "/home.py " (toString (unit.Service.ExecStart or ""));
      found = lib.attrNames (lib.filterAttrs (_: builds) inRealm.systemd.user.services);
    in
    if lib.length found == 1 then
      lib.head found
    else
      throw "rows-checks.nix finds ${toString (lib.length found)} units that run home.py, not one";
  # A feed of a made-up daemon, giving it `silent` milliseconds.
  timed = silent: {
    socket = "daemons/finch.sock";
    kinds.machine = { };
    inherit silent;
  };

  # One machine declared wrongly every way these checks read: its rows, and
  # the time two of its feeds name.
  planted = account (
    workstation.extendModules {
      modules = [
        {
          home-manager.users.someone = {
            imports = [ self.homeModules.local-sites ];
            jitsusama.local-sites = {
              feeds = {
                least = timed least;
                most = timed most;
                under = timed (least - 1);
                over = timed (most + 1);
              };
              mounts = {
                "../up" = pkgs.emptyDirectory;
                wren = pkgs.emptyDirectory;
              };
              rows = {
                "../up" = {
                  name = "Up";
                  what = "A site named off the sites.";
                };
                wren = {
                  name = "";
                  what = "A site with no name.";
                };
                # One of core's own, its name taken away.
                system.name = lib.mkForce "";
              };
            };
          };
        }
      ];
    }
  );
in
{
  # What a switch refuses of a declared row before the home's builder would,
  # as the machine switches (faults.py's ours and unlisted): a row with no name
  # and one whose path leads off the sites, each said with its rows, and
  # neither said of the rows core declares. One machine is evaluated for both.
  local-sites-refuses-a-row-the-home-would =
    let
      # What the home module says refusing, in words holding `infix`, or nothing.
      refusal =
        infix: of:
        (lib.findFirst (check: !check.assertion && lib.hasInfix infix check.message) {
          message = "nothing";
        } of.assertions).message;
      nameless = refusal "sites with no name" planted;
      astray = refusal "lead off the sites" planted;
      ofCore = map (infix: refusal infix inRealm) [
        "sites with no name"
        "lead off the sites"
      ];
    in
    holds "local-sites-refuses-a-row-the-home-would"
      (lib.concatStrings [
        "A switch doesn't refuse the declared rows the home's builder would, and those alone: "
        "of the rows with no name it says ${nameless}; of the row off the sites, ${astray}; "
        "and of the rows core declares, ${toString ofCore}."
      ])
      (
        lib.hasInfix "sites with no name: system wren;" nameless
        && lib.hasInfix "lead off the sites: ../up;" astray
        && lib.all (said: said == "nothing") ofCore
      );
}
# The step below is a Linux machine's, naming that system's Python, so it
# runs, and its check builds, only there.
// onLinux {
  # The home's step at a switch, run as home-manager runs its steps, under
  # `set -eu`. On a record that can't be opened, which is what sessions
  # write, the builder says whether the last build stays or a first home
  # is built without the record, the step says the same in a line of its
  # own with the command that builds the home again once that is mended,
  # which starts the unit found above, and the step after it still runs. So
  # it does where a folder stands in the documents in the way of a file of
  # the home's own, which the builder says stays until what is in its way is
  # moved, and where the documents aren't the account's to write and hold no
  # home, of which the step says that none is built yet. On a sound record
  # the step says no such line and the builder's own reaches the switch's
  # output. On a builder that ends 1, which is the machine's own fault, the
  # switch ends there, as it does on the real builder with rows declared
  # wrongly, with no sources to build from, or refused a write by a limit
  # of the machine's, whose line of the home's is the last the step says.
  # The step is the one a machine in a realm switches by, its documents
  # moved into the build's own folder, where a record can be planted
  # (tests/home-lets-a-switch-go-on.sh).
  local-sites-home-lets-a-switch-go-on =
    pkgs.runCommandLocal "local-sites-home-lets-a-switch-go-on"
      {
        step = inRealm.home.activation.localSitesHome.data;
        documents = inRealm.jitsusama.local-sites.documents;
        passAsFile = [ "step" ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/home-lets-a-switch-go-on.sh} "$stepPath" "$documents" \
          ${homeUnit}
        touch $out
      '';
}
# One more, of what a switch refuses, sits here and not beside the feeds'
# own checks because it reads the machine planted above, which costs it
# no evaluation of its own.
// {
  # The time a feed names for its daemon (home.nix's `silent`), held to the
  # bounds the server refuses outside of as it starts, which are read from
  # its code above: a machine naming the least or the most is taken at its
  # word, one a millisecond under or over is refused as it is evaluated,
  # and core names none, so every feed it declares reaches the server's
  # config with a `silent` of null, which the server reads as its own five
  # seconds. The config is read as the module writes it for the unit, from
  # the text its file is made of, so nothing is built to read it.
  local-sites-holds-a-feeds-time-to-the-servers-bounds =
    let
      named = planted.jitsusama.local-sites.feeds;
      taken = name: builtins.tryEval named.${name}.silent;
      served = inRealm.xdg.configFile."local-sites/local-sites.json".source.text;
      written = (builtins.fromJSON (builtins.unsafeDiscardStringContext served)).feeds;
      unnamed = lib.filterAttrs (_: feed: feed ? silent && feed.silent == null) written;
      found = builtins.toJSON {
        bounds = silentWithin;
        within = map taken [
          "least"
          "most"
        ];
        outside = map taken [
          "under"
          "over"
        ];
        notNull = lib.attrNames (removeAttrs written (lib.attrNames unnamed));
      };
    in
    holds "local-sites-holds-a-feeds-time-to-the-servers-bounds"
      (lib.concatStrings [
        "The module doesn't hold a feed's silent to the bounds the server reads it within, or "
        "core's own feeds don't each reach the server's config with a silent of null: ${found}."
      ])
      (
        (taken "least").value == least
        && (taken "most").value == most
        && !(taken "under").success
        && !(taken "over").success
        && written != { }
        && unnamed == written
      );

  # On Linux the server's config names the folder it keeps its word in,
  # under the account's home by name, and the program that opens an address
  # in his browser, and the desktop hands the link sites-prove: to the
  # server's prover over that same config. Without any of the three a
  # page's acts are as open as the server's port again, and nothing else
  # would say so.
  local-sites-proves-a-browser-where-a-desktop-hands-links =
    let
      served = inRealm.xdg.configFile."local-sites/local-sites.json".source.text;
      written = builtins.fromJSON (builtins.unsafeDiscardStringContext served);
      entry = inRealm.xdg.desktopEntries.local-sites-prove or { };
      runs = builtins.unsafeDiscardStringContext (entry.exec or "");
      found = builtins.toJSON {
        proof = written.proof or null;
        opener = written.opener or null;
        inherit runs;
        opens = entry.mimeType or [ ];
      };
    in
    holds "local-sites-proves-a-browser-where-a-desktop-hands-links"
      (lib.concatStrings [
        "The server's config doesn't name the word's folder under the home and an opener, "
        "or the desktop doesn't hand sites-prove: to the server's prover: ${found}."
      ])
      (
        (written.proof or null) == "${inRealm.home.homeDirectory}/.local/state/local-sites-word"
        && lib.hasSuffix "/bin/xdg-open" (written.opener or "")
        && lib.hasInfix "/bin/local-sites --config " runs
        && lib.hasSuffix " prove %u" runs
        && (entry.mimeType or [ ]) == [ "x-scheme-handler/sites-prove" ]
      );
}
