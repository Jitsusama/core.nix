# The harness whole, as one folder of the store a pi loads by `-e`: this
# repository's harness folder with its production dependencies installed
# from its own pnpm-lock.yaml, the commit and the time it was read at said
# inside it, its extensions built into few files that its manifest names
# in place of their source, and what pi's loader would keep of it made
# ahead. It is for a
# machine that takes its harness as a built path rather than from a
# checkout: such a machine, given a path, a commit and its time by
# somebody else, can work out from a main it reads for itself the path
# this file gives for them, with nothing built (the flake's
# `lib.harnessAt`, README.md), and take only a path that is the same. A
# recipe kept anywhere else, or one given a hash at build time, gives a
# path no machine can check from this repository alone. It carries one
# command, `bin/own-pain`, which runs the harness's count of a machine's
# own pains on the node it was built with, for a program with no session
# to say its pain by.
#
# Only sqlite3 runs a build: its native module, against the node pi runs,
# from the SQLite source it carries. Every other install script stays
# off, as the harness's pnpm-workspace.yaml says.
{
  pkgs,
  # The commit of this repository the harness is said to be of, forty
  # letters, which a machine's node reads from the build to say what its
  # sessions start under; or null, and the build says none.
  commit,
  # That commit's time in seconds, which a node holds a build's age by;
  # or null, and the build says none.
  committed,
}:
# Both become words of the build's script and of the path's name, and a
# machine's node reads both from the build, so they are held to what
# they are said to be before anything is made of them.
assert commit == null || builtins.isString commit && builtins.match "[0-9a-f]{40}" commit != null;
assert committed == null || builtins.isInt committed && committed >= 0;
let
  inherit (pkgs) lib;
  harness = ../../../harness;
  pnpm = pkgs.pnpm_12;
  # The node pi runs on, so the native module's ABI is the one that loads
  # it. A pi on another major needs this moved with it.
  nodejs = pkgs.nodejs_22;
  nodeSources = pkgs.srcOnly nodejs;
  # pi built on that node, whose jiti turns the harness ahead and whose
  # start the build's own check reads.
  pi = pkgs.pi-coding-agent.override {
    buildNpmPackage = pkgs.buildNpmPackage.override { inherit nodejs; };
  };
  piFolder = "lib/node_modules/pi-monorepo";
  jiti = "${piFolder}/node_modules/jiti";
  # The bundler that builds the extensions, from nixpkgs rather than the
  # harness's own development dependencies, which this build never
  # installs: so the dependencies' fetch is as it was, and what is
  # built moves with nixpkgs alone.
  rolldown = "${pkgs.rolldown}/lib/node_modules/rolldown";

  # The three files pnpm chooses packages by, and nothing else of the
  # harness, so the dependencies are fetched again only when one moves.
  chosenBy = map (name: harness + "/${name}") [
    "package.json"
    "pnpm-lock.yaml"
    "pnpm-workspace.yaml"
  ];
  installFlags = [ "--prod" ];
  fetcherVersion = 5;
  # All the fetch is decided by, in the dependencies' name: those files,
  # the pnpm that reads them, how it is asked and the nixpkgs whose
  # fetcher asks. Nix asks for a fetch's hash only where no path of its
  # name and hash is in the store, so under one name a lockfile could
  # move and the build would go on with the packages of the lockfile
  # before. Named for what it was fetched by, a move of any of them is a
  # fetch whose hash must match. The whole of package.json is among
  # them, though most of its lines choose no package: a fetch too many
  # costs a minute, and a line left out would be the stale path again.
  # Each file goes in under its name, so no bytes moved from the end of
  # one to the start of the next leave the name as it was.
  chosen = builtins.substring 0 16 (
    builtins.hashString "sha256" (
      lib.concatMapStrings (file: "${baseNameOf file}\n${builtins.readFile file}\n") chosenBy
      + pnpm.version
      + toString installFlags
      + toString fetcherVersion
      + lib.version
    )
  );

  # What a machine with no person's sign-ins leaves out of the harness:
  # its own tests, and the skills and the tool that would have a session
  # look for a sign-in of its own to Slack or Google, which such a
  # machine reaches through its gateway alone. pi loads the folder by
  # `-e`, which takes no package filter, so they are left out of the
  # folder, and out of the source, so a change to the tests alone builds
  # nothing here. One of them renamed stops the evaluation, by its name.
  leftOut = [
    "tests"
    "skills/slack-guide"
    "extensions/google-workspace-integration"
    "skills/google-workspace-guide"
  ];
  named = commit != null;
  # The name another package imports the harness's modules by.
  importedAs = (builtins.fromJSON (builtins.readFile (harness + "/package.json"))).name;
  # Keeps node from warning, on every run of a script of the harness's,
  # that its package doesn't say which kind of module it holds.
  quiet = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";
in
pkgs.stdenv.mkDerivation (_finalAttrs: {
  pname = "agentic-harness-pi";
  version = "0.1.0-${if named then builtins.substring 0 8 commit else "unnamed"}";

  # The harness's folder alone, less what is left out, by its content,
  # so the build moves with the harness, the commit and its time and
  # with nothing else of the repository. A `.jiti` folder is left out
  # too, should one ever be committed: the build makes its own from the
  # source, and would take one found there for files already made, so
  # code nobody read as source would run in its place. A `built` folder
  # is left out for the same reason: the build makes its own, and one a
  # trial of the bundler left in a checkout is in no commit, so with it
  # a tree with changes would build another harness than its commit does.
  src = lib.fileset.toSource {
    root = harness;
    fileset = lib.fileset.difference harness (
      lib.fileset.unions (
        map (name: lib.fileset.maybeMissing (harness + "/${name}")) [
          ".jiti"
          "built"
        ]
        ++ map (name: harness + "/${name}") leftOut
      )
    );
  };

  pnpmInstallFlags = installFlags;
  pnpmDeps = pkgs.fetchPnpmDeps {
    # The fetch is named for its pname alone.
    pname = "agentic-harness-pi-${chosen}";
    version = "0.1.0";
    src = lib.fileset.toSource {
      root = harness;
      fileset = lib.fileset.unions chosenBy;
    };
    pnpmInstallFlags = installFlags;
    inherit pnpm fetcherVersion;
    # Follows what the fetch is named for above, not the commit. A
    # build that fails on it says the hash it got, which goes here.
    hash = "sha256-6HLevjjYb7L5VdTZtJL2CYLTOz7wUT3cJEd9frLZKuk=";
  };

  # Each package in the build's own node_modules, not a store outside it,
  # so what is copied to $out is whole.
  env.pnpm_config_enable_global_virtual_store = "false";

  nativeBuildInputs = [
    nodejs
    pkgs.node-gyp
    pkgs.pnpmConfigHook
    pnpm
    pkgs.python3
    pkgs.removeReferencesTo
  ];

  # Kept in Nix because it's the derivation's own build phase, run by
  # stdenv between its hooks, with the node sources it names.
  buildPhase = ''
    runHook preBuild
    pushd node_modules/.pnpm/sqlite3@*/node_modules/sqlite3
    node-gyp rebuild --nodedir=${nodeSources}
    # Only the module bindings loads is kept, so nothing of the build's
    # tools or node's sources is in the closure.
    mv build/Release/node_sqlite3.node .
    rm -rf build
    mkdir -p build/Release
    mv node_sqlite3.node build/Release/
    remove-references-to -t ${nodeSources} build/Release/node_sqlite3.node
    popd
    runHook postBuild
  '';

  # Kept in Nix because it's the derivation's own install phase, naming
  # the commit, its time and the programs that build the extensions and
  # make the harness ahead by what Nix gives them. The extensions are
  # built first, so what is made ahead holds the built files too.
  installPhase = ''
    runHook preInstall
    cp -r . "$out"
    mkdir -p "$out/share/agentic-harness"
    ${lib.optionalString named ''
      printf '%s\n' ${lib.escapeShellArg commit} >"$out/share/agentic-harness/commit"
    ''}
    ${lib.optionalString (committed != null) ''
      printf '%s\n' ${toString committed} >"$out/share/agentic-harness/revision"
    ''}
    ${lib.getExe nodejs} ${./bundled.mjs} ${rolldown} "$out"
    ${lib.getExe nodejs} ${./made-ahead.mjs} ${pi}/${jiti} "$out" "$out/.jiti"
    # The one command a program with no session says its own pain by,
    # on the node the harness was built with: such a program has no
    # PATH that holds a node, and a machine's link to its harness is the
    # only name of it that stays as takes change.
    mkdir -p "$out/bin"
    printf '%s\n' '#!${pkgs.runtimeShell}' \
      "exec ${lib.getExe nodejs} ${quiet} $out/scripts/own-pain.ts \"\$@\"" \
      >"$out/bin/own-pain"
    chmod +x "$out/bin/own-pain"
    runHook postInstall
  '';

  passthru = {
    inherit
      nodejs
      pi
      pnpm
      rolldown
      ;
    # The manifest the source has, which names the extensions' source
    # where the built one names what was built, for a check that holds
    # the two to each other under another pi.
    sourceManifest = harness + "/package.json";
  };

  # Proves, before any machine takes the path, what a session there would
  # otherwise find out: that the build names a whole commit and a time
  # where it was given them, that the native module loads under pi's
  # node, that its own-pain command runs the count, that nothing left
  # out is there, that pi loads every extension
  # of it, that the built extensions register with pi what their source
  # does, that neither they nor their source is turned again by pi's
  # loader, that each name the manifest exports loads under pi's loader
  # with the names its source hands on, each the kind of thing its source
  # hands on, that every built file loads there once the extensions have, and that what
  # was made ahead is what pi looks for. For the
  # last, the control comes first: started with this harness and an
  # empty temporary folder, pi keeps there what it turns, so a pi that
  # loads no harness for these words, or keeps what it turns elsewhere,
  # fails here rather than passing by writing nothing. Then, started on
  # a copy of what was made ahead with every file of it dated long ago,
  # pi writes no file there, so a jiti that names or marks its files
  # another way fails this build rather than every start turning the
  # harness again, unsaid. pi ends 0 with an extension it could not load
  # and says so, which is read from what it said. Each pi is bounded:
  # one a harness holds open ends the build, saying so.
  #
  # It refuses a .gitattributes anywhere in the harness as well. A
  # machine and the builder read a commit as the archive its host makes
  # of it, which leaves out what such a file marks `export-ignore` and
  # rewrites what it marks `export-subst`, while a gate reads the
  # checkout, which does neither: with one, an extension could pass
  # every gate and be missing from what the machines run.
  doInstallCheck = true;
  # Kept in Nix because it's the build's own install check, run in its
  # phases against $out with the build's node and pi.
  installCheckPhase = ''
    runHook preInstallCheck
    said=$out/share/agentic-harness
    ${lib.optionalString named ''
      if ! grep -qxE '[0-9a-f]{40}' "$said/commit" || [ "$(wc -l <"$said/commit")" != 1 ]; then
        echo "the harness names no commit it was built from" >&2
        exit 1
      fi
    ''}
    ${lib.optionalString (committed != null) ''
      if ! grep -qxE '[0-9]+' "$said/revision" || [ "$(wc -l <"$said/revision")" != 1 ]; then
        echo "the harness names no time of the commit it was built from" >&2
        exit 1
      fi
    ''}
    ${lib.getExe nodejs} -e "require('$out/node_modules/sqlite3')"
    # Said and read back under the build's own folder, so nothing of it
    # is left in what a machine takes: a command that ran nothing, or
    # dropped its words, would end 0 as well.
    HOME=$PWD "$out/bin/own-pain" met failed harness-build "The build said a pain" \
      >/dev/null || true
    if ! HOME=$PWD "$out/bin/own-pain" | grep -q "programs said 1 of their own"; then
      echo "the harness's own-pain command doesn't keep a pain said to its count" >&2
      exit 1
    fi
    for gone in ${lib.escapeShellArgs leftOut}; do
      if [ -e "$out/$gone" ]; then
        echo "the harness still holds $gone" >&2
        exit 1
      fi
    done
    marked=$(find "$out" -name node_modules -prune -o -name .gitattributes -print)
    if [ -n "$marked" ]; then
      echo "the harness holds a .gitattributes, by which a commit's archive and its checkout can differ:" >&2
      echo "$marked" >&2
      exit 1
    fi
    # starts WHICH: pi on the harness with WHICH's home and temporary
    # folder, bounded, failing where it ends badly or loaded less than
    # all of it.
    starts() {
      local ended=0
      HOME=$PWD/$1/home TMPDIR=$PWD/$1/tmp PI_SKIP_VERSION_CHECK=1 \
        timeout -k 10 300 ${pi}/bin/pi --offline -e "$out" --help >"$1/said" 2>"$1/errors" || ended=$?
      if [ "$ended" != 0 ]; then
        echo "pi, started $1 with the harness, ended $ended (124 is five minutes passed), saying:" >&2
        tail -n 20 "$1/errors" >&2
        exit 1
      fi
      if grep -F 'Failed to load extension' "$1/errors" >&2; then
        echo "pi, started $1 with the harness, could not load all of it" >&2
        exit 1
      fi
    }
    # The control: this pi, given an extension that can't load, still
    # ends 0 and still says so in these words on this stream. Without
    # it a pi that came to say it another way would pass every start
    # below whatever it loaded.
    mkdir -p control/home control/tmp
    printf 'export default function () {\n  throw new Error("the control");\n}\n' >control/broken.ts
    HOME=$PWD/control/home TMPDIR=$PWD/control/tmp PI_SKIP_VERSION_CHECK=1 \
      timeout -k 10 300 ${pi}/bin/pi --offline -e "$PWD/control/broken.ts" --help \
      >control/said 2>control/errors || true
    if ! grep -q -F 'Failed to load extension' control/errors; then
      echo "pi, given an extension that can't load, no longer says «Failed to load extension» on its errors, so nothing here can tell whether it loaded the harness; it said:" >&2
      tail -n 20 control/errors >&2
      exit 1
    fi
    mkdir -p cold/home cold/tmp warm/home warm/tmp
    starts cold
    if [ -z "$(ls -A cold/tmp/jiti 2>/dev/null)" ]; then
      echo "pi, started with the harness and an empty temporary folder, kept nothing in its jiti folder, so nothing here can tell whether it reads what was made ahead" >&2
      exit 1
    fi
    cp -rT --no-preserve=mode "$out/.jiti" warm/tmp/jiti
    find warm/tmp/jiti -exec touch -d 1980-01-01 {} +
    starts warm
    written=$(find warm/tmp/jiti -type f -newermt 1981-01-01)
    if [ -n "$written" ]; then
      echo "pi wrote these files though what was made ahead for its loader lay in its jiti folder, each one not made ahead or made as its loader doesn't take:" >&2
      echo "$written" >&2
      exit 1
    fi
    # The built extensions register what their source does, under the
    # manifest the source has, which still lies in the build's own
    # folder, and on the warm start's folders, where neither load may
    # turn a file again: the source is still made ahead, whole, for the
    # pis started on it by path.
    ${lib.getExe pkgs.bash} ${./built-registers-as-source.sh} ${lib.getExe nodejs} \
      ${./registered.mjs} ${pi}/${piFolder} "$out" "$PWD/package.json" "$PWD/warm"
    # Each name the manifest exports, imported by the harness's name as
    # another package's extension imports it, from a folder that names
    # the harness as a machine's does: pi loads the one extension that
    # imports them all and then every built file by its path, and says
    # how many of each it held.
    mkdir -p named
    ln -s "$out" named/${lib.escapeShellArg importedAs}
    exported=0
    HOME=$PWD/warm/home TMPDIR=$PWD/warm/tmp PI_SKIP_VERSION_CHECK=1 \
      NODE_PATH=$PWD/named HARNESS_EXPORTED_OF=$out \
      timeout -k 10 300 ${pi}/bin/pi --offline --no-extensions -e ${./exported-load.ts} --help \
      >exported.said 2>exported.errors || exported=$?
    if [ "$exported" != 0 ] ||
      ! grep -qE '^harness-exported-load: [1-9][0-9]* names load as their source does, and [1-9][0-9]* built files load$' exported.errors; then
      echo "the names the harness exports and its built files did not all load under pi's loader (ended $exported; 124 is five minutes passed), saying:" >&2
      tail -n 20 exported.errors >&2
      exit 1
    fi
    runHook postInstallCheck
  '';
})
