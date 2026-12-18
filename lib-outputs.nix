# What a repository built on core calls: the `lib` outputs flake.nix
# gives, each `core.lib.<name>`, which that file reads from this one and
# hands what they are built from. Until 17 December 2026 they were lines
# of flake.nix, which they had brought to 9 lines under the 800 a code
# file may reach. Every check reads this file as it reads flake.nix,
# since the checks' names are read through `self.lib`
# (mycelium/checks.nix), so an output added still reaches every check
# (docs/decisions/0014-lib-outputs-beside-the-flake.md). An output is
# given here by its name, under a comment saying what a repository does
# with it, and none may read `self.checks` or `self.legacyPackages`,
# which would have every check read every folder's checks.
{
  self,
  moduleFrom,
  mycelium,
  nixpkgs,
  sticks,
}:
{
  # The harness whole as this flake's harness folder and recipe build it,
  # said to be of the commit and the time given. A machine handed a
  # harness's path with a commit and a time asks this of a main it read
  # for itself, and takes the path only where this gives the same one
  # (modules/pi/harness-whole/README.md): the folder and the recipe are
  # then that main's, whatever the one who handed it over holds.
  harnessAt =
    { commit, committed }:
    import ./modules/pi/harness-whole/package.nix {
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      inherit commit committed;
    };

  # A machine's guide, for its own repository to offer as `nix run
  # .#guide`: the stick's image and the machine's payload built in, so
  # writing its stick on a host needs nothing more than plugging one in.
  guide =
    {
      # The machine's configuration, nixosSystem's config.
      config,
      # Its YubiKeys by the names the person knows them by.
      yubikeys,
      # The account the person signs in with, when it has no greeter
      # to name it.
      account ? null,
      # The system the stick is written from: an x86-64 Linux machine,
      # or a Mac, as aarch64-darwin. The stick and what it installs are
      # the machine's own system either way, so a Mac takes them from a
      # cache or a Linux builder (docs/recovering.md says why not its own).
      host ? "x86_64-linux",
      # Apple's restore images for the stick to carry, each `{ url,
      # hash }` from Apple's list of them, so it can put macOS back on a
      # Mac with Apple silicon (`guide revive`). Each is tens of
      # gigabytes, built where the stick is and written with it.
      appleRestores ? [ ],
    }:
    let
      system = config.nixpkgs.hostPlatform.system;
      linux = nixpkgs.legacyPackages.${system};
      pkgs = nixpkgs.legacyPackages.${host};
      guide = pkgs.callPackage ./modules/guide/package.nix { };
      payload = linux.callPackage ./modules/guide/payload.nix { } {
        inherit config yubikeys account;
      };
      plain = sticks.${system} or (throw "core.nix has no stick for ${system}");
      stick' =
        if appleRestores == [ ] then
          plain
        else
          plain.extendModules {
            modules = [
              {
                jitsusama.stick.appleRestores = map (linux.callPackage ./modules/guide/apple-restore.nix
                  { }
                ) appleRestores;
              }
            ];
          };
      image = "${stick'.config.system.build.image}/${stick'.config.image.filePath}";
    in
    pkgs.runCommand "guide-${config.networking.hostName}"
      {
        nativeBuildInputs = [ pkgs.makeBinaryWrapper ];
        meta.mainProgram = "guide";
      }
      ''
        makeBinaryWrapper ${pkgs.lib.getExe guide} $out/bin/guide --add-flags "host ${image} --install ${payload}"
      '';

  # The mycelium this repository holds, for core's checks and for a
  # repository built on core, in the shape a flake given as an input
  # has: `"${core.lib.mycelium}/src/main.rs"` is a file of its source,
  # `core.lib.mycelium.packages.${system}.default` its command.
  inherit mycelium;

  # That mycelium as the build of this commit of core, for a machine
  # to name for its nodes (`jitsusama.mycelium.nodeFrom`) from a core
  # it pins for them alone: each command says the commit's time and
  # name, which a take reads, and is the very build core's checks ran.
  # Named from the core a machine builds on, its nodes would start
  # again at every pin of core.
  myceliumNamed = mycelium.named {
    revision = self.lastModified;
    commit = self.rev or null;
  };

  # How a repository built on core holds its Rust to clippy as core does:
  # `(core.lib.clippy pkgs).passes { name = ...; package = ...; }` is a
  # check that the package passes, with its lints and core's settings.
  clippy = pkgs: pkgs.callPackage ./modules/clippy/clippy.nix { };

  # How a repository built on core builds pi as a windowed session runs
  # it, with core's windowed patches: `core.lib.windowedPi pkgs` is that
  # pi, built from the pi pkgs gives.
  windowedPi = pkgs: import ./modules/pi/windowed-pi { inherit pkgs; };

  # What every pi of an account reads before any project's own notes,
  # for a repository built on core to lay on a machine with no account
  # homeModules.pi lays it in, as one its provider made:
  # `core.lib.piNotes ""` is the text, the standards core keeps for
  # writing to Joel and for what a change is held to, and
  # `core.lib.piNotes own` has that machine's own notes first
  # (modules/pi/notes.nix). pi reads it at `~/.pi/agent/AGENTS.md`, in
  # the home of the account that runs it, from whatever that repository
  # lays it with: core lays it nowhere but in homeModules.pi. Notes
  # said as `own` end in the Nix store, as does any file they name by
  # path, whole, and every account of the machine reads it, so they
  # hold and name nothing secret. The text needs what those notes
  # name, so it is laid by something that takes such a text, as
  # `pkgs.writeText` does; `builtins.toFile` takes one that names a
  # file by path and refuses one that names a package.
  piNotes = import ./modules/pi/notes.nix { inherit (nixpkgs) lib; };

  # How a repository built on core gives the machines its provider makes
  # for mycelium the keeper of the keys their sshd lets in:
  # `core.lib.nodeKeys pkgs` is node-keys, built with the pkgs the made
  # machine is, which that machine runs as root before sshd starts
  # (modules/node-keys/src/lib.rs says what it lets in).
  nodeKeys = pkgs: pkgs.callPackage ./modules/node-keys/package.nix { };

  # How a repository built on core puts the image its provider's
  # machines boot in its cloud project: `core.lib.gcpImage pkgs {
  # prefix, landedAs }` is gcp-image, told what every image's name
  # starts with and the field its log names a landed commit by
  # (modules/gcp-image/src/lib.rs says how it sends one).
  gcpImage = pkgs: settings: pkgs.callPackage ./modules/gcp-image/program.nix settings;

  # How it names and publishes that image, given the NixOS `machine`
  # the image is of and the same `prefix`: the image, its `hashes`,
  # its `name` and `publish`, the three as gcp-image's run lines read
  # them (modules/gcp-image/image.nix).
  gcpImagePublished = import ./modules/gcp-image/image.nix;

  # How the machine holding its provider's account hands the steps that
  # need it to sessions elsewhere: `core.lib.gcpProviderActs pkgs {
  # project, actsAs, imagePrefix, imagesBucket, carryBucket,
  # stateFolder, landedAs, ... }` is gcp-provider-act, whose verbs
  # sign, make and join an image, lay the data snapshot, sign carried
  # objects and read the provider's state, each an act that machine
  # declares (modules/gcp-provider/acts/acts.sh says what each takes).
  # An image is signed for and made only by hashes one of the keys in
  # `hashesSigners` signed, read from `hashesBucket`, which a machine
  # given `gcpImage` names.
  gcpProviderActs = pkgs: settings: pkgs.callPackage ./modules/gcp-provider/acts/package.nix settings;

  # How it starts the node on such a machine: `core.lib.nodeStarts pkgs
  # { mycelium, guards, feeds }` is mycelium-node, which the machine's
  # mycelium account runs, told the mycelium it becomes, the network
  # its node guards by name, or none, and where each feed its lender
  # sends is written (modules/gcp-node/node-starts.nix); and
  # `nodeStartsWrittenIn` is the script it is built from, for a test
  # outside core that runs its text against a mycelium of its own.
  nodeStarts =
    pkgs: settings: import ./modules/gcp-node/node-starts.nix ({ inherit pkgs; } // settings);
  nodeStartsWrittenIn = ./modules/gcp-node/node-starts.sh;

  # How such a machine makes a store key of its own and trusts the
  # keys a list names, for a repository whose machines aren't given
  # nixosModules.gcp-node: `core.lib.ownStoreKey { pkgs, nix,
  # systemctl, mark, trusted, dropped, signed, signers }` gives the
  # units a made machine runs and the lines its nix.conf includes
  # (modules/gcp-node/store/own-key.nix). A line of the list is
  # taken only where one of `signers` signed it, by the program
  # `core.lib.storeKeyLineSigner pkgs` gives the one machine that
  # holds a signer's secret half (modules/gcp-node/store/line-signer.nix).
  ownStoreKey = import ./modules/gcp-node/store/own-key.nix;
  storeKeyLineSigner = pkgs: import ./modules/gcp-node/store/line-signer.nix { inherit pkgs; };

  # When the kit such a machine's node is given says it was made:
  # `core.lib.kitMade [ input ... ]` is the newest date among the
  # locked sources its programs are built from, in seconds, refused
  # where none says a date (modules/gcp-node/kit-made.nix).
  kitMade = sources: import ./modules/gcp-node/kit-made.nix { inherit sources; };

  # How a repository built on core reads what the provider of cloud
  # machines is written to make, to hold it to a table of its own, as
  # a price for each machine type and kind of disk: the files
  # homeModules.gcp-provider's program is built from.
  gcpProviderWrittenIn = [
    ./modules/gcp-provider/provider.sh
    ./modules/gcp-provider/keep.sh
    ./modules/gcp-provider/list.sh
    ./modules/gcp-provider/api.sh
    ./modules/gcp-provider/package.nix
  ];

  # How a repository built on core holds work of its own back while a
  # call is on, as core's units do: `lib.getExe (core.lib.aCallIsOn pkgs)`
  # is a-call-is-on, built with the pkgs the machine is, which exits 0
  # while one is on, 1 while none is and 69 when it can't tell
  # (modules/calls/src/main.rs says what a call is, and what `--here`
  # leaves out).
  aCallIsOn = pkgs: pkgs.callPackage ./modules/calls/package.nix { };

  # How a repository built on core gives its own dev shell core's cargo
  # for agents, put ahead of cargo itself in the shell's packages:
  # `core.lib.cargoForAgents pkgs`, built with the pkgs the shell is. An
  # agent's cargo there then goes through `nix-offload cargo` as it does
  # in core's shell (modules/nix-offload/cargo.sh says what it does, and
  # a person's cargo is as it was). With pkgs' cargo alone, an agent's
  # build in that repository compiled where it was asked, whatever the
  # machine said of sending its builds away. The cargo it stands ahead
  # of is pkgs' own: a shell whose cargo is another, a toolchain's say,
  # names it with `(core.lib.cargoForAgents pkgs).override { cargo = it; }`,
  # or a person's cargo and an agent's light one would be pkgs' there.
  cargoForAgents = pkgs: pkgs.callPackage ./modules/nix-offload/cargo.nix { };

  # How a repository built on core runs git's own clean-up from a unit
  # of its own, on a machine the night's job doesn't fit
  # (homeModules.git-upkeep), as one a provider made:
  # `lib.getExe (core.lib.gitUpkeep pkgs)` is git-upkeep, built with the
  # pkgs the machine is. The command alone comes with it: the unit
  # that runs it gives the bounds the home module gave its own, on
  # its time, its memory and what it runs beside, and names as roots
  # to keep only those where no fenced command can write a clone's
  # config, which git reads, and no root to name inside one of them,
  # which the module refuses and the command doesn't.
  # modules/git-upkeep/README.md says which roots those are.
  gitUpkeep = pkgs: pkgs.callPackage ./modules/git-upkeep/package.nix { };

  # What `pi-carry brings` says of a folder, for a repository built on
  # core whose unit believes that command by the harness's own line and
  # end: the text of the three files that word it. `says` words each
  # line (harness/lib/internal/carry/brings.ts), `ends` names each end
  # (help.ts) and `folder` reads the folder asked of (start-folder.ts).
  # A check there holds the lines its unit believes to these, so core
  # wording one anew fails there rather than keeping every session.
  # And what a session's presence says its own carry leaves, which
  # such a unit reads of each session: `leaves` names each word
  # (older-files.ts) and `presence` the field they are said in
  # (harness/lib/mesh/presence-carry.ts).
  carryBrings = {
    says = builtins.readFile ./harness/lib/internal/carry/brings.ts;
    ends = builtins.readFile ./harness/lib/internal/carry/help.ts;
    folder = builtins.readFile ./harness/lib/internal/carry/start-folder.ts;
    leaves = builtins.readFile ./harness/lib/internal/carry/older-files.ts;
    presence = builtins.readFile ./harness/lib/mesh/presence-carry.ts;
  };

  # The terminal kit's crate, for a repository built on core whose
  # commands take their shape from it: its Rust package lays this folder
  # beside its own crate, whose Cargo.toml names the kit by a path beside
  # it as core's commands do (docs/commands.md). It's the crate's
  # manifest and source alone, a folder of its own in the store, so a
  # package built on it is built again only when the kit changes, not
  # with every commit of core's, and nothing else of core's source is
  # read through it.
  terminalKit = "${nixpkgs.lib.fileset.toSource {
    root = ./modules/terminal-kit;
    fileset = nixpkgs.lib.fileset.unions [
      ./modules/terminal-kit/Cargo.toml
      ./modules/terminal-kit/src
    ];
  }}";

  # The shell's source, for a repository built on core whose own piece
  # of the shell is linted beside core's, laid out as an account's shell
  # has them, and whose check reads the keys the shell and the
  # compositor bind. `folder` is the shell's folder whole, since its
  # files import each other by name: a lint is handed it to read
  # beside, and of what it holds only the files named here are held
  # to where they lie, the rest being core's to move. Each other name
  # is the one file such a check has read, five in that folder and two
  # beside it: `qmldir` is the script that writes a folder's module
  # list for a lint, and `binds` is the compositor's binds as a file,
  # for a program that reads its text, where the option
  # `jitsusama.niri.binds` is their value.
  shellSource = {
    folder = ./modules/quickshell;
    daemon = ./modules/quickshell/Daemon.qml;
    sessions = ./modules/quickshell/Sessions.qml;
    piece = ./modules/quickshell/pieces/Piece.qml;
    queryKeys = ./modules/quickshell/QueryKeys.js;
    qmldir = ./modules/quickshell/tests/qmldir.sh;
    personSource = ./modules/people/PersonSource.qml;
    binds = ./modules/niri/binds.nix;
  };

  # The shell's key clock, the one module of its own the daemon
  # imports, for such a lint to read its types by:
  # `"${core.lib.keyTimes pkgs}/lib/qt-6/qml"`, built on the Qt of the
  # pkgs given, and on Linux alone. It is for a lint and no shell: the
  # shell loads the one built with its own Qt
  # (modules/quickshell/nixos.nix).
  keyTimes = pkgs: pkgs.callPackage ./modules/quickshell/key-times/package.nix { };

  # qmllint printing every message it counts toward its exit, which
  # its own report can leave out (tests/lib/qmllint-counted.sh), with
  # the flags and files its caller hands it and none of core's own:
  # `lib.getExe (core.lib.qmllintCounted pkgs)`.
  qmllintCounted = pkgs: pkgs.callPackage ./tests/lib/qmllint-counted.nix { };

  # How a repository built on core holds a spend feed of its own to the
  # contract every feed's lines keep: `lib.getExe (core.lib.spendWatch
  # pkgs)` is spend-watch, whose `contract check FILE` reads a feed's
  # lines and fails on one out of it (modules/spend-watch/contract).
  # It is the command homeModules.spend-watch runs, on Linux alone.
  spendWatch = pkgs: pkgs.callPackage ./modules/spend-watch/package.nix { };

  # The program that empties a machine of its sessions, for a unit of
  # the machine's own that runs it: `lib.getExe (core.lib.emptiesAMachine
  # pkgs)` is mycelium-empties-a-machine, which asks whatever
  # `mycelium` is on the path of what runs it and brings none of its
  # own (modules/mycelium/empties/README.md), on Linux alone.
  emptiesAMachine = pkgs: pkgs.callPackage ./modules/mycelium/empties/package.nix { };

  # Three files of core's a check outside core reads the text of, to
  # hold what a machine declares to what core is written to do: the
  # script the Linux builder's room job runs, which a machine's job is
  # held to word for word; the measure that files a stale list of
  # machines, read for the key it files it under; and the shaper's
  # lanes, read for whether a node's tunnels have a class of their own.
  # Each is a file of its own in the store when read as a string.
  builderRoomWrittenIn = ./modules/linux-builder/room.sh;
  staleListMeasureWrittenIn = ./modules/cadence/src/hour/measures/listed.rs;
  shaperLanesWrittenIn = ./modules/shaper/src/lanes.rs;

  # How a repository built on core holds its docs to naming only what
  # exists, as core does: `core.lib.docsNameWhatExists pkgs { src = ./.;
  # exempt = [ ... ]; }` is a check that fails on a link or a backticked
  # path from one of its top folders that names nothing. Given
  # `descriptions = "check-descriptions";` too, the folder it says what
  # its checks prove in, a path one of those names is held the same way.
  docsNameWhatExists = pkgs: pkgs.callPackage ./tests/repository/docs-name-what-exists.nix { };

  # How a repository built on core says what each of its checks proves
  # as core does, a file for each check so that two changes meet only in
  # the same check's: `(core.lib.checkDescriptions pkgs { folder =
  # ./check-descriptions; }).descriptions` is each file's sentence by
  # its check's name, for a check's `meta.description`, and
  # `core.lib.everyCheckIsDescribed pkgs { folder = ./check-descriptions;
  # named = [ ... ]; }` is a check that fails on a check with no file, a
  # file naming no check and a file that isn't a description, each
  # fault by its file and line. Given `clauseALine = true;` it holds
  # each sentence to a clause a line, so two changes to one description
  # meet only in the same clause or the one beside it
  # (tests/repository/descriptions.nix says what else it takes).
  checkDescriptions =
    pkgs: (import ./tests/repository/descriptions.nix { inherit (pkgs) lib; }).folder;
  everyCheckIsDescribed =
    pkgs:
    pkgs.callPackage (import ./tests/repository/descriptions.nix { inherit (pkgs) lib; }).check { };

  # How a repository built on core holds its code comments to naming only
  # what exists, as core does: `core.lib.commentsNameWhatExists pkgs { src
  # = ./.; waiting = [ ... ]; }` is a check that fails on a comment naming
  # a path from one of its top folders that names nothing, but those it
  # waits with, each `file path`, and on a line listed more often than found.
  commentsNameWhatExists = pkgs: pkgs.callPackage ./tests/rules/comments-name-what-exists.nix { };

  # How a repository built on core holds a count ruled a ratchet, as core
  # does: `core.lib.noChangeRaisesAHeldCount pkgs { src = ./.; held = {
  # duplicated-lines = 2075; }; }` is a check that fails on a code-health
  # count above the figure it's held at, and says one fallen under it.
  noChangeRaisesAHeldCount =
    pkgs: pkgs.callPackage ./tests/rules/no-change-raises-a-held-count.nix { };

  # Core's own held figures and the day each was set, `{ held; setOn; }`,
  # for a reader of core's hourly code-health figures to hold core where
  # its no-change-raises-a-held-count check does, refused unless each
  # figure has its day (tests/rules/held-counts-name-their-days.nix).
  heldCounts = import ./tests/rules/held-counts-name-their-days.nix (
    import ./tests/rules/held-counts.nix
  );

  # The file those figures are kept in, by its path from core's top,
  # for a reader that is told a checkout of core and reads the figures
  # there as they stand, where `heldCounts` gives them as they stood at
  # the core a machine was built from.
  heldCountsLieIn = "tests/rules/held-counts.nix";

  # How a repository built on core holds every folder to saying what it
  # holds, as core does: `core.lib.everyFolderSaysWhatItHolds pkgs { src =
  # ./.; waiting = [ ... ]; }` is a check that fails on a folder with no
  # note, and on a waiting one that has its note or is gone.
  everyFolderSaysWhatItHolds =
    pkgs: pkgs.callPackage ./tests/repository/every-folder-says-what-it-holds.nix { };

  # How a repository built on core holds every long file and crowded folder
  # to saying why, as core does: `core.lib.everyLongFileSaysWhy pkgs { src =
  # ./.; waiting = [ ... ]; }` is a check that fails on a code file past 800
  # lines or a folder of more than 40 entries that doesn't say why it stays
  # whole, and on a waiting one that's split, says why or is gone.
  everyLongFileSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-long-file-says-why.nix { };

  # How a repository built on core keeps its programs out of Nix strings, as
  # core does: `core.lib.programsLiveInTheirOwnFiles pkgs { src = ./.;
  # waiting = { ... }; }` is a check that fails on a file holding more shell,
  # QML, Python or JavaScript past five lines in its strings than it waits
  # with, and on one holding fewer until its count is lowered.
  programsLiveInTheirOwnFiles =
    pkgs: pkgs.callPackage ./tests/rules/programs-live-in-their-own-files.nix { };

  # How a repository built on core keeps its tests waiting on events, as core
  # does: `core.lib.everyFixedWaitSaysWhy pkgs { src = ./.; waiting = { ... };
  # }` is a check that fails on a test file holding more sleeps that neither
  # poll nor say what passes while they wait than it waits with, and on one
  # holding fewer until its count is lowered.
  everyFixedWaitSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-fixed-wait-says-why.nix { };

  # How a repository built on core keeps a failed file read from passing as
  # nothing, as core does: `core.lib.everyFailedReadSaysWhy pkgs { src =
  # ./.; waiting = { ... }; }` is a check that fails on a file holding more
  # Rust reads that turn their error into a default without saying why
  # than it waits with, and on one holding fewer until its count is lowered.
  everyFailedReadSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-failed-read-says-why.nix { };

  # How a repository built on core keeps its failing assertions saying what
  # was wrong, as core does: `core.lib.everyAssertSaysWhatWasWrong pkgs { src
  # = ./.; waiting = { ... }; }` is a check that fails on a file holding more
  # Rust `assert!`s or Python non-comparison asserts without a message than
  # it waits with, and on one holding fewer until its count is lowered.
  everyAssertSaysWhatWasWrong =
    pkgs: pkgs.callPackage ./tests/rules/every-assert-says-what-was-wrong.nix { };

  # How a repository built on core keeps a test that can't run from passing,
  # as core does: `core.lib.everyTestRunsOrFails pkgs { src = ./.; waiting =
  # { ... }; }` is a check that fails on a test file holding more skips than
  # it waits with, and on one holding fewer until its count is lowered.
  everyTestRunsOrFails = pkgs: pkgs.callPackage ./tests/rules/every-test-runs-or-fails.nix { };

  # How a repository built on core keeps each lint suppression saying why, as
  # core does: `core.lib.everySuppressionSaysWhy pkgs { src = ./.; waiting =
  # { ... }; }` is a check that fails on a file holding more `# noqa`s, `#
  # type: ignore`s, shellcheck or qmllint disables without a reason than it
  # waits with, and on one holding fewer until its count is lowered.
  everySuppressionSaysWhy = pkgs: pkgs.callPackage ./tests/rules/every-suppression-says-why.nix { };

  # How a repository built on core holds its shell scripts to shellcheck's
  # optional checks that find faults, as core does:
  # `core.lib.everyScriptMeetsShellcheckAtItsStrictest pkgs { src = ./.;
  # waiting = { ... }; }` is a check that fails on a script holding more
  # findings than it waits with, and on one holding fewer until its count is
  # lowered.
  everyScriptMeetsShellcheckAtItsStrictest =
    pkgs: pkgs.callPackage ./tests/rules/every-script-meets-shellcheck-at-its-strictest.nix { };

  # How a repository built on core keeps its shell from reading a file as it
  # was before a reload, as core does:
  # `core.lib.everyReadAfterAReloadWaitsForIt pkgs { src = ./.; waiting = {
  # ... }; }` is a check that fails on a QML or JavaScript file holding more
  # reads of a FileView taken right after its reload, with nothing waiting
  # for that reload's load, than it waits with, and on one holding fewer
  # until its count is lowered.
  everyReadAfterAReloadWaitsForIt =
    pkgs: pkgs.callPackage ./tests/rules/every-read-after-a-reload-waits-for-it.nix { };

  # How a repository built on core keeps each function in its test code
  # once, as core does: `core.lib.everyTestFunctionLivesOnce pkgs { src =
  # ./.; waiting = { ... }; }` is a check that fails on a test file holding
  # more functions copied from another than it waits with, and on one
  # holding fewer until its count is lowered.
  everyTestFunctionLivesOnce =
    pkgs: pkgs.callPackage ./tests/rules/every-test-function-lives-once.nix { };

  # How a repository built on core keeps each Cargo.lock agreeing with its
  # crates' manifests, as core does: `core.lib.everyLockAgreesWithItsManifests
  # pkgs { src = ./.; waiting = [ ... ]; }` is a check that fails on a lock
  # missing a dependency a manifest gained, or holding one it dropped, and on
  # a waiting lock once it agrees.
  everyLockAgreesWithItsManifests =
    pkgs: pkgs.callPackage ./tests/rules/every-lock-agrees-with-its-manifests.nix { };

  # How a repository built on core keeps each folder's scripts finding what
  # they import when one changes alone, as core does:
  # `core.lib.everyScriptFindsWhatItImports pkgs { src = ...; excludes = ...;
  # mypy = ...; }` is a check that hands the mypy its treefmt runs each
  # folder's scripts alone, and fails on a folder whose scripts mypy fails
  # then.
  everyScriptFindsWhatItImports =
    pkgs: pkgs.callPackage ./tests/rules/every-script-finds-what-it-imports.nix { };

  # How a repository built on core holds its daemons to docs/daemons.md's
  # convention, as core does: `core.lib.daemonsAgree pkgs { src = ./.; home
  # = ...; waiting = { ... }; }` is a check that fails on a daemon the
  # account runs from the repository's crates breaking a point of it it
  # doesn't wait on, and on one waiting on a point it keeps.
  daemonsAgree = pkgs: pkgs.callPackage ./tests/rules/daemons-agree.nix { };

  # How a repository built on core holds its commands to docs/commands.md's
  # convention, as core does: `core.lib.commandsAgree pkgs { src = ./.;
  # commands = { ... }; waiting = { ... }; }` is a check that fails on a
  # command the repository's crates or script wrappers build breaking a
  # point of it it doesn't wait on, and on one waiting on a point it keeps; each command on the
  # terminal kit is given built, to be run for its help. Given `machine = ...;` too, one of the
  # repository's own, each option its units start a command with is held to that help.
  commandsAgree = pkgs: pkgs.callPackage ./tests/rules/commands-agree.nix { };

  # How a repository built on core holds its names to core's glossary:
  # `core.lib.namesSayTheGlossary pkgs { names = ...; otherSenses = ...;
  # waiting = ...; }` is a check that no name says a name the glossary
  # replaces, but those it keeps, each with why.
  namesSayTheGlossary = pkgs: pkgs.callPackage ./tests/repository/names.nix { };

  # How a machine repository holds its modules to being its owner's, so one
  # any machine could use is seen to belong here: `core.lib.everyModuleSaysWhoseItIs
  # pkgs { src = ./.; names = [ ... ]; whose = ...; waiting = { ... }; }` is a
  # check that fails on a module whose opening names nothing of its owner's
  # by the names given, but those it waits with, and on one waiting to say
  # that says, or that's gone.
  everyModuleSaysWhoseItIs =
    pkgs: pkgs.callPackage ./tests/rules/every-module-says-whose-it-is.nix { };

  # How a repository built on core holds itself to reading core by these
  # outputs: `core.lib.coreIsReadByItsOutputs pkgs { src = ./.; inputs = [
  # "core" ]; waiting = { ... }; }` is a check that fails on a file of Nix
  # holding more lines that follow the input with a path into core's source
  # than it waits with, and on one holding fewer until its count is lowered.
  coreIsReadByItsOutputs = pkgs: pkgs.callPackage ./tests/rules/core-is-read-by-its-outputs.nix { };

  # How a repository built on core keeps a rule's waiting list as core
  # does, a folder of a file an entry (tests/rules/waiting.nix), which
  # code-health counts where it's named for one of the two rules above:
  # `(core.lib.waitingLists pkgs).points ./every-module-says-whose-it-is-waiting`
  # is the set the rule takes, and `.counts` and `.list` read the other kinds.
  waitingLists = pkgs: import ./tests/rules/waiting.nix { inherit (pkgs) lib; };

  # What VM tests' scripts share, for a repository built on core to give
  # its own: `extraPythonPackages = core.lib.vmHelpers pkgs;` lets a
  # script import vm_helpers, and core's linters read its types.
  vmHelpers = pkgs: python: [ (pkgs.callPackage ./tests/lib/vm-helpers.nix { } python) ];

  # How a repository built on core writes a VM test as a file of pytest
  # tests, as core's are: `core.lib.pytestVmTest pkgs { name = ...; tests =
  # ./tests.py; nodes = { ... }; }` is that test, and
  # tests/lib/pytest-vm-test.nix says what else it takes. The driver's
  # own check of the test's types is left off, as for core's, whose
  # linters hold the tests to them (`treefmtModules`).
  pytestVmTest = pkgs: import ./tests/lib/pytest-vm-test.nix { inherit pkgs; };

  # The least machine of each class, as one module, which core's checks
  # add a module to, for a repository built on core to check its own
  # modules the same way: it calls `nixosSystem` or `darwinSystem` with
  # the bare module and its own, and `core.lib.evaluates pkgs name
  # machine` is a check that the machine evaluates and no module warns.
  # The bare modules are for checks only, never a machine's base.
  bareNixosModule = moduleFrom ./tests/lib/bare-nixos.nix { inherit self; };
  bareDarwinModule = moduleFrom ./tests/lib/bare-darwin.nix { inherit self; };
  evaluates = pkgs: pkgs.callPackage ./tests/lib/evaluates.nix { };
}
