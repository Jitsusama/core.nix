# The harness whole, as one folder of the store a pi loads by `-e`: this
# repository's harness folder with its production dependencies installed
# from its own pnpm-lock.yaml, the commit and the time it was read at said
# inside it, and what pi's loader would keep of it made ahead. It is for a
# machine that takes its harness as a built path rather than from a
# checkout: such a machine, given a path and a commit by somebody else,
# can work out the path this file gives at that commit with nothing built
# (`nix eval` of the flake's `packages.x86_64-linux.harness.outPath`) and
# take only a path that is the same. A recipe kept anywhere else, or one
# given a hash at build time, gives a path no machine can check from this
# repository alone.
#
# Only sqlite3 runs a build: its native module, against the node pi runs,
# from the SQLite source it carries. Every other install script stays
# off, as the harness's pnpm-workspace.yaml says.
{
  pkgs,
  # The commit of this repository the flake was read at, forty letters,
  # which a machine's node reads from the build to say what its sessions
  # start under.
  commit,
  # That commit's time in seconds, which a node holds a build's age by.
  committed,
}:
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
  jiti = "lib/node_modules/pi-monorepo/node_modules/jiti";

  # The three files pnpm chooses packages by, and nothing else of the
  # harness, so the dependencies are fetched again only when one moves.
  chosenBy = map (name: harness + "/${name}") [
    "package.json"
    "pnpm-lock.yaml"
    "pnpm-workspace.yaml"
  ];
  # Those files and the pnpm that reads them, in the dependencies' name.
  # Nix asks for a fetch's hash only where no path of its name and hash is
  # in the store, so under one name a lockfile could move and the build
  # would go on with the packages of the lockfile before. Named for what
  # it was fetched by, a moved lockfile is a fetch whose hash must match.
  chosen = builtins.substring 0 8 (
    builtins.hashString "sha256" (lib.concatMapStrings builtins.readFile chosenBy + pnpm.version)
  );
  installFlags = [ "--prod" ];

  # What a machine with no person's sign-ins leaves out of the harness:
  # its own tests and tooling, and the skills and the tool that would
  # have a session look for a sign-in of its own to Slack or Google,
  # which such a machine reaches through its gateway alone. pi loads the
  # folder by `-e`, which takes no package filter, so they are left out
  # of the folder.
  leftOut = [
    "tests"
    ".github"
    "skills/slack-guide"
    "extensions/google-workspace-integration"
    "skills/google-workspace-guide"
  ];
in
pkgs.stdenv.mkDerivation (_finalAttrs: {
  pname = "agentic-harness-pi";
  version = "0.1.0-${builtins.substring 0 8 commit}";

  # The harness's folder alone, by its content, so the build moves with
  # the harness and the commit and with nothing else of the repository.
  src = builtins.path {
    path = harness;
    name = "agentic-harness-source";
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
    inherit pnpm;
    fetcherVersion = 5;
    # Follows the three files above and pnpm, not the commit. A build
    # that fails on it says the hash it got, which goes here.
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
  # the commit, its time and the program that makes the harness ahead by
  # what Nix gives them.
  installPhase = ''
    runHook preInstall
    rm -rf ${lib.escapeShellArgs leftOut}
    cp -r . "$out"
    mkdir -p "$out/share/agentic-harness"
    printf '%s\n' ${lib.escapeShellArg commit} >"$out/share/agentic-harness/commit"
    printf '%s\n' ${toString committed} >"$out/share/agentic-harness/revision"
    ${lib.getExe nodejs} ${./made-ahead.mjs} ${pi}/${jiti} "$out" "$out/.jiti"
    runHook postInstall
  '';

  passthru = { inherit nodejs pi; };

  # Proves, before any machine takes the path, what a session there would
  # otherwise find out: that the build names a whole commit and a time,
  # that the native module loads under pi's node, that nothing left out
  # is still there, and that what was made ahead is what pi looks for.
  # For the last, the control comes first: started with this harness and
  # an empty temporary folder, pi keeps there what it turns, so a pi that
  # loads no harness for these words, or keeps what it turns elsewhere,
  # fails here rather than passing by writing nothing. Then, started on a
  # copy of what was made ahead with every file of it dated long ago, pi
  # writes no file there, so a jiti that names or marks its files another
  # way fails this build rather than every start turning the harness
  # again, unsaid. Each pi is bounded: one a harness holds open ends the
  # build.
  doInstallCheck = true;
  # Kept in Nix because it's the build's own install check, run in its
  # phases against $out with the build's node and pi.
  installCheckPhase = ''
    runHook preInstallCheck
    said=$out/share/agentic-harness
    if ! grep -qxE '[0-9a-f]{40}' "$said/commit" || [ "$(wc -l <"$said/commit")" != 1 ]; then
      echo "the harness names no commit it was built from" >&2
      exit 1
    fi
    if ! grep -qxE '[0-9]+' "$said/revision" || [ "$(wc -l <"$said/revision")" != 1 ]; then
      echo "the harness names no time of the commit it was built from" >&2
      exit 1
    fi
    ${lib.getExe nodejs} -e "require('$out/node_modules/sqlite3')"
    for gone in ${lib.escapeShellArgs leftOut}; do
      if [ -e "$out/$gone" ]; then
        echo "the harness still holds $gone" >&2
        exit 1
      fi
    done
    mkdir -p cold/home cold/tmp warm/home warm/tmp
    HOME=$PWD/cold/home TMPDIR=$PWD/cold/tmp PI_SKIP_VERSION_CHECK=1 \
      timeout -k 10 300 ${pi}/bin/pi --offline -e "$out" --help >/dev/null
    if [ -z "$(ls -A cold/tmp/jiti 2>/dev/null)" ]; then
      echo "pi, started with the harness and an empty temporary folder, kept nothing in its jiti folder, so nothing here can tell whether it reads what was made ahead" >&2
      exit 1
    fi
    cp -rT --no-preserve=mode "$out/.jiti" warm/tmp/jiti
    find warm/tmp/jiti -exec touch -d 1980-01-01 {} +
    HOME=$PWD/warm/home TMPDIR=$PWD/warm/tmp PI_SKIP_VERSION_CHECK=1 \
      timeout -k 10 300 ${pi}/bin/pi --offline -e "$out" --help >/dev/null
    written=$(find warm/tmp/jiti -type f -newermt 1981-01-01)
    if [ -n "$written" ]; then
      echo "pi wrote these files though what was made ahead for its loader lay in its jiti folder, each one not made ahead or made as its loader doesn't take:" >&2
      echo "$written" >&2
      exit 1
    fi
    runHook postInstallCheck
  '';
})
