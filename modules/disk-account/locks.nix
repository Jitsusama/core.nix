# Where the daemon's lock parts from the guard's, for the check that
# holds the two together (checks.nix). The daemon links the guard as a
# crate and resolves it by a lock of its own, so the guard's code can
# run in the daemon over other crates than the guard's own suite ran
# with. `apart` and `featured` are functions of what locks and
# manifests hold, and not of files, so the check holds them to small
# ones that are apart as well as to the tree's, which agree.
{ lib }:
let
  # What a lock holds a crate at: its checksum, its source where it's
  # of no registry, and neither where it's a folder.
  held = crate: crate.checksum or crate.source or "a folder's path";
  key = crate: "${crate.name} ${crate.version} ${held crate}";
  said = crate: "${crate.name}@${crate.version}";

  # A source as a line of `dependencies` writes it: without what
  # follows a `#`, the commit a git source was resolved to.
  plain = source: lib.head (lib.splitString "#" source);

  # The crates a line of a lock's `dependencies` names there: a name,
  # with its version where the lock holds two of it, and its source in
  # brackets where two share a version. A folder has no source to
  # write, so where a folder and a fetched crate share a version the
  # line of two words is the folder's.
  named =
    packages: asked:
    let
      words = lib.splitString " " asked;
      given = nth: lib.length words > nth;
      found = lib.filter (
        crate:
        crate.name == lib.head words
        && (!given 1 || crate.version == lib.elemAt words 1)
        && (!given 2 || "(${plain (crate.source or "")})" == lib.elemAt words 2)
      ) packages;
      folders = lib.filter (crate: !(crate ? source)) found;
    in
    if given 1 && !given 2 && folders != [ ] then folders else found;
  needs = packages: crate: lib.concatMap (named packages) (crate.dependencies or [ ]);

  # Every crate `from` links in `ours`, itself first, each with the
  # crate the walk came to it by. Below a crate `guards` doesn't hold
  # as it is here, every need is that crate's own to bring, so the
  # walk stops there: the crate is said once, and not all beneath it.
  linked =
    ours: guards: from:
    let
      found = by: crate: {
        key = key crate;
        inherit crate by;
      };
      known = crate: lib.any (other: key other == key crate) guards;
    in
    lib.genericClosure {
      startSet = map (found null) (lib.filter (crate: crate.name == from) ours);
      operator =
        entry: lib.optionals (known entry.crate) (map (found entry.crate) (needs ours entry.crate));
    };

  # What parts one crate of the daemon's lock from the guard's, in
  # words. It's the guard's where that lock holds it at the same
  # version, checksum or source, and it needs nothing here that it
  # doesn't there: a feature on in the daemon alone can bring a crate
  # more, and a requirement that takes two majors can pick the other
  # one, each of which is a need the guard's lock lacks. A crate the
  # lock says is replaced is built from another, which no line of
  # `dependencies` names, so it's apart whatever it's held at.
  parted =
    ours: guards:
    { crate, by, ... }:
    let
      theirs = lib.filter (other: other.name == crate.name) guards;
      same = lib.filter (other: key other == key crate) theirs;
      there = map key (lib.concatMap (needs guards) same);
      # A need the guard's lock holds no such crate for is parted
      # itself, and said once there, not by each crate that needs it.
      more = lib.filter (
        need: !lib.elem (key need) there && lib.any (other: key other == key need) guards
      ) (needs ours crate);
      # A line the walk can't follow to one crate would leave what is
      # behind it unheld, so it's said and not passed over.
      unnamed = lib.filter (line: lib.length (named ours line) != 1) (crate.dependencies or [ ]);
      # A version both locks hold is apart by what it's held at alone,
      # so that is said, which naming the version twice wouldn't.
      told =
        one:
        if lib.any (other: other.version == crate.version) theirs then
          "${said one} held at ${held one}"
        else
          said one;
      needed = lib.optionalString (by != null) ", which ${said by} needs here";
      lost = line: "${said crate} needs \"${line}\", which names no one crate of the daemon's lock";
      lacked = need: "${said crate} needs ${said need}, which it doesn't in the guard's lock";
    in
    if crate ? replace then
      [ "${said crate} is replaced in the daemon's lock, by a crate no rule here follows" ]
    else if same != [ ] then
      map lost unnamed ++ map lacked more
    else if theirs == [ ] then
      [ "${said crate}${needed} (the guard's lock holds none)" ]
    else
      [ "${told crate} (the guard's ${lib.concatMapStringsSep " and " told theirs})" ];

  # The tables of `manifest` that ask crates for what is built, and
  # with `cases` those for the crate's own cases too, each for every
  # target and for one alone. A build script's crates are resolved
  # apart from what is linked, so their table is none of these.
  tables =
    cases: manifest:
    let
      built = within: within.dependencies or { };
      tried = within: within.dev-dependencies or { };
      each = [ manifest ] ++ lib.attrValues (manifest.target or { });
    in
    map built each ++ lib.optionals cases (map tried each);
in
{
  # Each way the guard's code is resolved in `ours`, the daemon's
  # lock, that it isn't in `guards`, the guard's own: every crate
  # `disk-guard` links there, itself among them, against the guard's
  # lock. It holds one way: what the guard's lock has more, for its
  # suite, parts nothing. What only the daemon links is passed over,
  # and so is what only the guard's suite does, which the walk never
  # reaches. A lock that links no `serde_json` through the guard is
  # told as apart: it is the crate that shapes every number the
  # account answers, so a walk that didn't reach it read nothing.
  apart =
    ours: guards:
    let
      reached = linked ours guards "disk-guard";
    in
    if !lib.any (entry: entry.crate.name == "serde_json") reached then
      [
        (
          "disk-guard links no serde_json in the daemon's lock, so nothing was held: the walk "
          + "starts at the crate of that name, which was renamed or no longer asks it"
        )
      ]
    else
      lib.concatMap (parted ours guards) reached;

  # Each crate of the tree the manifest in `folder` links by `path`,
  # itself first, as its folder and its manifest: with `cases`, what
  # its own cases link too. This is the read cargo makes, so a crate
  # is found where it is and not by its name.
  reached =
    cases: folder:
    let
      found = folder: {
        key = toString folder;
        inherit folder;
        manifest = lib.importTOML (folder + "/Cargo.toml");
      };
      # Only the first crate's cases are built, so only its table for
      # them is followed.
      first = toString folder;
      paths =
        entry:
        lib.concatMap (
          table:
          map (asked: entry.folder + "/${asked.path}") (
            lib.filter (asked: lib.isAttrs asked && asked ? path) (lib.attrValues table)
          )
        ) (tables (cases && entry.key == first) entry.manifest);
    in
    lib.genericClosure {
      startSet = [ (found folder) ];
      operator = entry: map found (paths entry);
    };

  # Each feature of `serde_json` a manifest turns on that the guard's
  # own may not, by its crate. A lock names no feature, and cargo
  # builds one `serde_json` into the daemon with every feature a crate
  # linked there asks: one asked by a crate only the daemon links
  # would have the guard's code write a number another way there.
  # `alone` are those crates' manifests, by what each is said as, and
  # `root` is the one whose cases are built too, whose table for them
  # is read as well: its cases run the guard's code. `shared` are the
  # crates the guard's code links too. What those ask on a line is
  # built into both, but a feature of their own that turns one of
  # `serde_json`'s on is on wherever something asks it, which may be
  # the daemon alone, so it's refused in each. A crate asks it under
  # its own name or another, as `package` then says, and a line that
  # takes it from a workspace says no feature here to read.
  featured =
    {
      root,
      alone,
      shared ? { },
    }:
    let
      asked =
        lines: crate: manifest:
        let
          every = lib.concatMap lib.attrsToList (tables (crate == root) manifest);
          how = line: if lib.isAttrs line.value then line.value else { };
          ours = lib.filter (line: ((how line).package or line.name) == "serde_json") every;
          on = line: (how line).features or [ ];
          # A member of the manifest's own `features` turns one of a
          # crate's on as `name/feature`, or `name?/feature`.
          turns =
            member:
            let
              plainly = lib.replaceStrings [ "?/" ] [ "/" ] member;
            in
            lib.any (line: lib.hasPrefix "${line.name}/" plainly) ours;
          turned = lib.concatLists (
            lib.mapAttrsToList (
              feature: members:
              map (
                member:
                "${crate} turns serde_json's ${lib.last (lib.splitString "/" member)} on "
                + "by its feature ${feature}"
              ) (lib.filter turns members)
            ) (manifest.features or { })
          );
        in
        lib.optionals lines (
          lib.concatMap (
            line:
            lib.optional (on line != [ ]) (
              "${crate} asks serde_json with " + lib.concatStringsSep ", " (on line)
            )
            ++ lib.optional ((how line).workspace or false
            ) "${crate} takes serde_json as a workspace says it, whose features aren't read"
          ) ours
        )
        ++ turned;
      lone = lib.mapAttrsToList (asked true) alone;
      both = lib.mapAttrsToList (asked false) shared;
    in
    lib.concatLists (lone ++ both);
}
