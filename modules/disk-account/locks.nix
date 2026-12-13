# Where the daemon's lock parts from the guard's, for the check that
# holds the two together (checks.nix). The daemon links the guard as a
# crate and resolves it by a lock of its own, so the guard's code can
# run in the daemon over other crates than the guard's own suite ran
# with. These are functions of what two locks hold, and not of two
# files, so the check holds them to small locks that are apart as
# well as to the tree's two, which agree.
{ lib }:
let
  # What a lock holds a crate at: its checksum, its source where it's
  # of no registry, and neither where it's a folder.
  held = crate: crate.checksum or crate.source or "a folder's path";
  key = crate: "${crate.name} ${crate.version} ${held crate}";
  said = crate: "${crate.name}@${crate.version}";

  # The crate a line of a lock's `dependencies` names there: a name,
  # with its version where the lock holds two of it, and its source
  # where two share a version. A line that names none is a lock cargo
  # refuses, which the daemon's own build says.
  named =
    packages: asked:
    let
      words = lib.splitString " " asked;
      given = nth: lib.length words > nth;
    in
    lib.filter (
      crate:
      crate.name == lib.head words
      && (!given 1 || crate.version == lib.elemAt words 1)
      && (!given 2 || "(${crate.source or ""})" == lib.elemAt words 2)
    ) packages;
  needs = packages: crate: lib.concatMap (named packages) (crate.dependencies or [ ]);

  # Every crate `from` links in a lock, itself first.
  linked =
    packages: from:
    let
      found = crate: {
        key = key crate;
        inherit crate;
      };
    in
    map (entry: entry.crate) (
      lib.genericClosure {
        startSet = map found (lib.filter (crate: crate.name == from) packages);
        operator = entry: map found (needs packages entry.crate);
      }
    );

  # What parts one crate of the daemon's lock from the guard's, in
  # words. It's the guard's where that lock holds it at the same
  # version, checksum or source, and it needs nothing here that it
  # doesn't there: a feature on in the daemon alone can bring a crate
  # more, and a requirement that takes two majors can pick the other
  # one, each of which is a need the guard's lock lacks.
  parted =
    ours: guards: crate:
    let
      theirs = lib.filter (other: other.name == crate.name) guards;
      same = lib.filter (other: key other == key crate) theirs;
      there = map key (lib.concatMap (needs guards) same);
      # A need the guard's lock holds no such crate for is parted
      # itself, and said once there, not by each crate that needs it.
      more = lib.filter (
        need: !lib.elem (key need) there && lib.any (other: key other == key need) guards
      ) (needs ours crate);
      # A version both locks hold is apart by what it's held at alone,
      # so that is said, which naming the version twice wouldn't.
      told =
        one:
        if lib.any (other: other.version == crate.version) theirs then
          "${said one} held at ${held one}"
        else
          said one;
    in
    if same != [ ] then
      map (need: "${said crate} needs ${said need}, which it doesn't in the guard's lock") more
    else if theirs == [ ] then
      [ "${said crate} (the guard's lock holds none)" ]
    else
      [ "${told crate} (the guard's ${lib.concatMapStringsSep " and " told theirs})" ];
in
{
  # Each way the guard's code is resolved in `ours`, the daemon's
  # lock, that it isn't in `guards`, the guard's own: every crate
  # `disk-guard` links there, itself among them, against the guard's
  # lock. What only the daemon links is passed over, and so is what
  # only the guard's suite does, which the walk never reaches. A lock
  # that links no `serde_json` through the guard is told as apart: it
  # is the crate that shapes every number the account answers, so a
  # walk that didn't reach it read nothing.
  apart =
    ours: guards:
    let
      reached = linked ours "disk-guard";
    in
    if !lib.any (crate: crate.name == "serde_json") reached then
      [ "disk-guard links no serde_json in the daemon's lock, so nothing was held" ]
    else
      lib.concatMap (parted ours guards) reached;

  # Each feature of `serde_json` a manifest of `manifests` asks for,
  # by its crate's name. A lock names no feature, and cargo builds one
  # `serde_json` for the daemon with every feature any crate in it
  # asks: one asked by a crate only the daemon links would have the
  # guard's code write a number another way there, and one asked for
  # a crate's cases would have them run the guard's code as no
  # machine does. A crate asks it under its own name or another, as
  # `package` then says.
  featured =
    manifests:
    let
      # Each table of a manifest that asks crates: for the crate, for
      # its cases and its build, and the same for one target alone.
      tables =
        manifest:
        lib.concatMap (within: [
          (within.dependencies or { })
          (within.dev-dependencies or { })
          (within.build-dependencies or { })
        ]) ([ manifest ] ++ lib.attrValues (manifest.target or { }));
      asks =
        crate: name: asked:
        let
          how = if lib.isAttrs asked then asked else { };
          features = how.features or [ ];
        in
        lib.optional (
          (how.package or name) == "serde_json" && features != [ ]
        ) "${crate} asks serde_json with ${lib.concatStringsSep ", " features}";
      asked =
        crate: manifest:
        lib.concatLists (lib.concatMap (lib.mapAttrsToList (asks crate)) (tables manifest));
    in
    lib.concatLists (lib.mapAttrsToList asked manifests);
}
